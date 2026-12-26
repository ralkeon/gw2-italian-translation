//! POST /want: the texts the players' games show with no translation yet, as (text ID, hash of the
//! English, seed). Never the text itself: it is read from our own Gw2.dat with the seed, so nobody can
//! have an invented text translated for everyone.
//!
//! Kept in a database of its own next to the main one (`requests.db`): the main one is exported to the
//! public every night. A seed is what a player's Text Translator received from the game: `state` stays 0
//! until it is tried on the text.
//!
//! gw2it-server requests import --requests requests.db --seeds seeds.db
//! gw2it-server requests check  --requests requests.db --seeds seeds.db --texts gw2dat_en.db --db gw2it.db --queue queue.txt
//!
//! The hourly job on the server: `import` lends the players' seeds to seeds.db (synced = 0; the shared
//! pool's own always win), gw2dat opens the texts, `check` keeps the seeds that gave the very English the
//! player saw (its hash), takes the others out with what they opened, and puts the texts to translate at
//! the head of the agents' queue.

use std::{collections::HashSet, fs, time::Duration};

use rusqlite::{Connection, OptionalExtension, params};
use serde_json::{Value, json};
use xxhash_rust::xxh3::xxh3_64;

/// Texts per request.
pub const MAX: usize = 200;
/// No new text is taken beyond these: the game has about 800,000.
const ROWS_MAX: i64 = 1_000_000;
/// Different seeds kept for one text (one is right; the others are errors or inventions).
const SEEDS_MAX: i64 = 5;

pub const SCHEMA: &str = "
CREATE TABLE IF NOT EXISTS requests (
    id    INTEGER NOT NULL,
    hash  TEXT    NOT NULL,             -- XXH3-64 of the English, 16 hex digits
    asked INTEGER NOT NULL DEFAULT 1,   -- how many installations asked
    first INTEGER NOT NULL,             -- unix ms
    last  INTEGER NOT NULL,
    state INTEGER NOT NULL DEFAULT 0,   -- 0 waiting, 1 queued for the agents, 2 translated, 3 nothing to do
    PRIMARY KEY (id, hash)
) WITHOUT ROWID;
CREATE TABLE IF NOT EXISTS seeds (
    id    INTEGER NOT NULL,
    seed  INTEGER NOT NULL,             -- the u64 as i64, as in Text Translator's seeds.db
    first INTEGER NOT NULL,
    state INTEGER NOT NULL DEFAULT 0,   -- 0 not tried, 1 opens the text, 2 does not
    PRIMARY KEY (id, seed)
) WITHOUT ROWID;";

pub fn open(path: &str) -> rusqlite::Result<Connection> {
    let con = Connection::open(path)?;
    con.busy_timeout(Duration::from_secs(5))?;
    con.execute_batch("PRAGMA journal_mode = WAL; PRAGMA synchronous = NORMAL;")?;
    con.execute_batch(SCHEMA)?;
    Ok(con)
}

/// A text asked for: [id, hash, seed or null, again]. `again`: this installation asked for it before,
/// without the seed. None if malformed.
fn valid(row: &Value) -> Option<(u32, &str, Option<i64>, bool)> {
    let [id, hash, seed, again] = row.as_array()?.as_slice() else { return None };
    let id = u32::try_from(id.as_u64()?).ok()?;
    let hash = hash.as_str().filter(|h| hex(h))?;
    let seed = match seed {
        Value::Null => None,
        s => Some(u64::from_str_radix(s.as_str().filter(|s| hex(s))?, 16).ok()? as i64),
    };
    Some((id, hash, seed, again.as_bool()?))
}

fn hex(s: &str) -> bool {
    s.len() == 16 && s.bytes().all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b))
}

/// Those of `rows` with no translation in the main database `db`.
pub fn missing<'a>(db: &Connection, rows: &'a [Value]) -> rusqlite::Result<Vec<(u32, &'a str, Option<i64>, bool)>> {
    let mut known = db.prepare_cached("SELECT 1 FROM translations WHERE id = ?1 AND hash = ?2")?;
    let mut out = Vec::new();
    for row in rows.iter().filter_map(valid) {
        if known.query_row(params![row.0, row.1], |_| Ok(())).optional()?.is_none() {
            out.push(row);
        }
    }
    Ok(out)
}

/// Keeps the texts asked for. Returns {new, seeds}: the texts and the seeds not known before.
pub fn keep(con: &mut Connection, rows: &[(u32, &str, Option<i64>, bool)], now: i64) -> rusqlite::Result<Value> {
    let tx = con.transaction()?;
    let (mut new, mut seeds) = (0, 0);
    {
        let mut again_stmt = tx.prepare_cached(
            "UPDATE requests SET asked = asked + ?3, last = ?4 WHERE id = ?1 AND hash = ?2",
        )?;
        let mut new_stmt = tx.prepare_cached(
            "INSERT INTO requests (id, hash, first, last) SELECT ?1, ?2, ?3, ?3 WHERE (SELECT count(*) FROM requests) < ?4",
        )?;
        let mut seed_stmt = tx.prepare_cached(
            "INSERT OR IGNORE INTO seeds (id, seed, first)
             SELECT ?1, ?2, ?3 WHERE (SELECT count(*) FROM seeds WHERE id = ?1) < ?4",
        )?;
        for &(id, hash, seed, again) in rows {
            let known = again_stmt.execute(params![id, hash, i64::from(!again), now])? > 0;
            if !known {
                let added = new_stmt.execute(params![id, hash, now, ROWS_MAX])?;
                new += added;
                if added == 0 {
                    continue;
                }
            }
            if let Some(seed) = seed {
                seeds += seed_stmt.execute(params![id, seed, now, SEEDS_MAX])?;
            }
        }
    }
    tx.commit()?;
    Ok(json!({ "new": new, "seeds": seeds }))
}

/// A request still not readable after this long is given up (an old English, an invented one).
const GIVE_UP_MS: i64 = 14 * 86_400_000;

/// Lends to `pool` (Text Translator's seeds.db layout) a seed not tried yet for each text it has none for.
pub fn import(con: &Connection, pool: &mut Connection) -> rusqlite::Result<usize> {
    let mut stmt = con.prepare("SELECT id, seed FROM seeds WHERE state = 0 ORDER BY id, first")?;
    let rows: Vec<(u32, i64)> = stmt.query_map([], |r| Ok((r.get(0)?, r.get(1)?)))?.collect::<rusqlite::Result<_>>()?;
    let tx = pool.transaction()?;
    let mut n = 0;
    for (id, seed) in rows {
        n += tx.execute("INSERT OR IGNORE INTO seeds (id, synced, seed) VALUES (?1, 0, ?2)", params![id, seed])?;
    }
    tx.commit()?;
    Ok(n)
}

/// After gw2dat: which requests can be read now. Returns the IDs to translate, the most asked first.
pub fn check(con: &mut Connection, pool: &Connection, texts: &Connection, db: &Connection, now: i64) -> rusqlite::Result<Vec<u32>> {
    let tx = con.transaction()?;
    let mut queue = Vec::new();
    {
        let rows: Vec<(u32, String, i64, i64)> = tx
            .prepare("SELECT id, hash, state, first FROM requests WHERE state < 2 ORDER BY asked DESC, first")?
            .query_map([], |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?, r.get(3)?)))?
            .collect::<rusqlite::Result<_>>()?;
        // The hashes asked for each ID: a player on another game version asks for another English.
        let asked: HashSet<(u32, &str)> = rows.iter().map(|r| (r.0, r.1.as_str())).collect();
        let hash_of = |id: u32| -> rusqlite::Result<Option<String>> {
            let en: Option<String> = texts.query_row("SELECT en FROM texts WHERE key = ?1", [id], |r| r.get(0)).optional()?;
            Ok(en.map(|en| format!("{:016x}", xxh3_64(en.as_bytes()))))
        };
        // The seeds lent by `import`: right when they give an English a player asked for.
        let lent: Vec<(u32, i64)> = pool
            .prepare("SELECT id, seed FROM seeds WHERE synced = 0")?
            .query_map([], |r| Ok((r.get(0)?, r.get(1)?)))?
            .collect::<rusqlite::Result<_>>()?;
        for (id, seed) in lent {
            let good = hash_of(id)?.is_some_and(|h| asked.contains(&(id, h.as_str())))
                || tx.query_row("SELECT 1 FROM seeds WHERE id = ?1 AND seed = ?2 AND state = 1", params![id, seed], |_| Ok(())).optional()?.is_some();
            tx.execute("UPDATE seeds SET state = ?3 WHERE id = ?1 AND seed = ?2", params![id, seed, if good { 1 } else { 2 }])?;
            if !good {
                pool.execute("DELETE FROM seeds WHERE id = ?1 AND synced = 0", [id])?;
                texts.execute("DELETE FROM texts WHERE key = ?1 AND how = 'seed'", [id])?;
            }
        }
        for (id, hash, state, first) in &rows {
            let made = db.query_row("SELECT 1 FROM translations WHERE id = ?1 AND hash = ?2", params![id, hash], |_| Ok(())).optional()?.is_some();
            let new = if made {
                2
            } else if hash_of(*id)?.as_ref() == Some(hash) {
                queue.push(*id);
                1
            } else if now - first > GIVE_UP_MS {
                3
            } else {
                *state
            };
            if new != *state {
                tx.execute("UPDATE requests SET state = ?3 WHERE id = ?1 AND hash = ?2", params![id, hash, new])?;
            }
        }
    }
    tx.commit()?;
    Ok(queue)
}

/// The command `requests` (see the top of this file).
pub fn command(what: &str, mut option: impl FnMut(&str) -> String, now: i64) -> Result<String, String> {
    let e = |e: rusqlite::Error| e.to_string();
    let plain = |path: String| -> Result<Connection, String> {
        let con = Connection::open_with_flags(&path, rusqlite::OpenFlags::SQLITE_OPEN_READ_WRITE).map_err(|e| format!("{path}: {e}"))?;
        con.busy_timeout(Duration::from_secs(30)).map_err(|e| e.to_string())?;
        Ok(con)
    };
    let mut con = open(&option("--requests")).map_err(e)?;
    let mut pool = plain(option("--seeds"))?;
    if what == "import" {
        return Ok(format!("requests: {} seeds of players to try", import(&con, &mut pool).map_err(e)?));
    }
    let (texts, db) = (plain(option("--texts"))?, plain(option("--db"))?);
    let queue = option("--queue");
    let ids = check(&mut con, &pool, &texts, &db, now).map_err(e)?;
    // At the head of the queue, once each.
    let old = fs::read_to_string(&queue).unwrap_or_default();
    let mut seen = HashSet::new();
    let ours = ids.iter().map(u32::to_string);
    let lines: Vec<String> = ours.chain(old.lines().map(|l| l.trim().to_owned())).filter(|l| !l.is_empty() && seen.insert(l.clone())).collect();
    let text = lines.iter().map(|l| format!("{l}\n")).collect::<String>();
    if text != old {
        let tmp = format!("{queue}.tmp");
        fs::write(&tmp, text).and_then(|()| fs::rename(&tmp, &queue)).map_err(|e| format!("{queue}: {e}"))?;
    }
    let waiting: i64 = con.query_row("SELECT count(*) FROM requests WHERE state = 0", [], |r| r.get(0)).map_err(e)?;
    Ok(format!("requests: {} to translate, {waiting} not readable yet", ids.len()))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn what_players_ask_for() {
        let db = Connection::open_in_memory().unwrap();
        db.execute_batch("CREATE TABLE translations (id INTEGER, hash TEXT); INSERT INTO translations VALUES (1, '00000000000000aa');").unwrap();
        let mut con = open(":memory:").unwrap();
        let (a, b) = ("00000000000000aa", "00000000000000bb");
        let rows = [
            json!([1, a, null, false]),               // translated already
            json!([1, b, null, false]),               // its English changed: wanted
            json!([2, a, "ffffffffffffffff", false]), // with its seed
            json!([3, "xyz", null, false]),           // malformed
            json!([4, a, "12", false]),               // malformed seed
        ];
        let kept = missing(&db, &rows).unwrap();
        assert_eq!(kept, [(1, b, None, false), (2, a, Some(-1), false)]);
        assert_eq!(keep(&mut con, &kept, 10).unwrap(), json!({ "new": 2, "seeds": 1 }));
        // The same installation, now with the seed: not counted twice. Another one: counted.
        assert_eq!(keep(&mut con, &[(1, b, Some(7), true)], 20).unwrap(), json!({ "new": 0, "seeds": 1 }));
        assert_eq!(keep(&mut con, &[(2, a, Some(-1), false)], 30).unwrap(), json!({ "new": 0, "seeds": 0 }));
        let asked = |id: u32| -> (i64, i64) { con.query_row("SELECT asked, last FROM requests WHERE id = ?1", [id], |r| Ok((r.get(0)?, r.get(1)?))).unwrap() };
        assert_eq!((asked(1), asked(2)), ((1, 20), (2, 30)));
        // Invented seeds for one text stop at SEEDS_MAX.
        for s in 100..120 {
            keep(&mut con, &[(2, a, Some(s), true)], 40).unwrap();
        }
        let n: i64 = con.query_row("SELECT count(*) FROM seeds WHERE id = 2", [], |r| r.get(0)).unwrap();
        assert_eq!(n, SEEDS_MAX);
    }

    #[test]
    fn a_seed_counts_only_if_it_gives_the_english_asked_for() {
        let hash = |en: &str| format!("{:016x}", xxh3_64(en.as_bytes()));
        let mut con = open(":memory:").unwrap();
        let (sword, axe, bow) = (hash("Sword"), hash("Axe"), hash("Bow"));
        // 1 right seed, 2 a wrong one that opens noise, 3 one that opens nothing, 4 known to the pool, 5 translated since.
        let rows = [(1, &*sword, Some(11), false), (2, &*axe, Some(22), false), (3, &*bow, Some(33), false), (4, &*axe, Some(44), false), (5, &*bow, None, false)];
        keep(&mut con, &rows, 1000).unwrap();
        keep(&mut con, &[(4, &*axe, None, false)], 1001).unwrap();
        let mut pool = Connection::open_in_memory().unwrap();
        pool.execute_batch("CREATE TABLE seeds (id INTEGER PRIMARY KEY, synced INTEGER, seed INTEGER); INSERT INTO seeds VALUES (4, 1, 40);").unwrap();
        assert_eq!(import(&con, &mut pool).unwrap(), 3);
        let texts = Connection::open_in_memory().unwrap();
        texts.execute_batch("CREATE TABLE texts (key INTEGER PRIMARY KEY, en TEXT, how TEXT);
            INSERT INTO texts VALUES (1, 'Sword', 'seed'), (2, 'Noise', 'seed'), (4, 'Axe', 'seed'), (5, 'Bow', 'plain');").unwrap();
        let db = Connection::open_in_memory().unwrap();
        db.execute_batch(&format!("CREATE TABLE translations (id INTEGER, hash TEXT); INSERT INTO translations VALUES (5, '{bow}');")).unwrap();
        // The most asked first.
        assert_eq!(check(&mut con, &pool, &texts, &db, 2000).unwrap(), [4, 1]);
        let states = |q: &str| -> Vec<(u32, i64)> { con.prepare(q).unwrap().query_map([], |r| Ok((r.get(0)?, r.get(1)?))).unwrap().map(Result::unwrap).collect() };
        assert_eq!(states("SELECT id, state FROM requests ORDER BY id"), [(1, 1), (2, 0), (3, 0), (4, 1), (5, 2)]);
        assert_eq!(states("SELECT id, state FROM seeds ORDER BY id"), [(1, 1), (2, 2), (3, 2), (4, 0)]);
        let left: Vec<u32> = pool.prepare("SELECT id FROM seeds ORDER BY id").unwrap().query_map([], |r| r.get(0)).unwrap().map(Result::unwrap).collect();
        assert_eq!(left, [1, 4]);
        let noise: i64 = texts.query_row("SELECT count(*) FROM texts WHERE key = 2", [], |r| r.get(0)).unwrap();
        assert_eq!(noise, 0);
        // What stays unreadable is given up in the end.
        check(&mut con, &pool, &texts, &db, 2000 + GIVE_UP_MS).unwrap();
        let n: i64 = con.query_row("SELECT count(*) FROM requests WHERE state = 3", [], |r| r.get(0)).unwrap();
        assert_eq!(n, 2);
    }
}
