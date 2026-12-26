//! The texts the game showed here that have no translation yet: their IDs go to the project's server
//! (sync.rs, POST /want), which has them translated; the Italian comes back with a later sync.
//!
//! For each one: the text ID, the hash of its English and, for the texts the game keeps encrypted, its
//! seed from Text Translator's seeds.db (read only: we never write in its files). Never the text: the
//! server reads it from its own copy of the game's files. A text goes once, and once more if its seed
//! was not there the first time.

use std::{
    collections::HashMap,
    path::Path,
    sync::{LazyLock, Mutex},
    time::Duration,
};

use rusqlite::{Connection, OpenFlags, OptionalExtension, params};
use serde_json::{Value, json};

use crate::{markup, store};

/// Texts per request (the server's limit).
pub const MAX: usize = 200;

pub const SCHEMA: &str = "
    CREATE TABLE IF NOT EXISTS asked (
        id   INTEGER NOT NULL,
        hash INTEGER NOT NULL,
        seed INTEGER NOT NULL,  -- 1 sent with its seed, 0 without
        at   INTEGER NOT NULL,  -- unix ms
        PRIMARY KEY (id, hash)
    ) WITHOUT ROWID;";

pub struct Want {
    id: u32,
    hash: i64,
    seed: Option<i64>,
    again: bool,
}

impl Want {
    pub fn json(&self) -> Value {
        json!([self.id, format!("{:016x}", self.hash as u64), self.seed.map(|s| format!("{:016x}", s as u64)), self.again])
    }
}

/// Whether a text is worth asking for: words, and not what Text Translator shows in place of a text
/// it could not open yet, `((id))`.
fn worth(en: &str) -> bool {
    !(en.starts_with("((") && en.ends_with("))")) && en != "[null]" && markup::prepare(en).is_some()
}

/// The next texts to ask for, the last shown first. `seeds`: Text Translator's seeds.db; when it cannot
/// be read (another version, not there) the texts go without a seed.
pub fn next(con: &Connection, seeds: &Path) -> rusqlite::Result<Vec<Want>> {
    let seeds = open_seeds(seeds);
    let mut seed_of = seeds.as_ref().and_then(|s| s.prepare("SELECT seed FROM seeds WHERE id = ?1").ok());
    let mut stmt = con.prepare_cached(
        "SELECT s.id, s.hash, s.en, a.id IS NOT NULL FROM strings s LEFT JOIN asked a ON a.id = s.id AND a.hash = s.hash
         WHERE coalesce(a.seed, 0) = 0
           AND NOT EXISTS (SELECT 1 FROM translations t WHERE t.id = s.id AND t.hash = s.hash)
         ORDER BY s.last_seen DESC",
    )?;
    let mut rows = stmt.query([])?;
    let mut out = Vec::new();
    while out.len() < MAX
        && let Some(r) = rows.next()?
    {
        let (id, hash, again): (u32, i64, bool) = (r.get(0)?, r.get(1)?, r.get(3)?);
        let seed: Option<i64> = seed_of.as_mut().and_then(|s| s.query_row([id], |r| r.get(0)).optional().ok().flatten());
        if (again && seed.is_none()) || !worth(r.get_ref(2)?.as_str()?) {
            continue;
        }
        out.push(Want { id, hash, seed, again });
    }
    Ok(out)
}

fn open_seeds(path: &Path) -> Option<Connection> {
    static WARNED: LazyLock<Mutex<HashMap<String, ()>>> = LazyLock::new(Mutex::default);
    let open = || -> rusqlite::Result<Connection> {
        let con = Connection::open_with_flags(path, OpenFlags::SQLITE_OPEN_READ_ONLY | OpenFlags::SQLITE_OPEN_NO_MUTEX)?;
        con.busy_timeout(Duration::from_secs(2))?;
        con.prepare("SELECT seed FROM seeds WHERE id = ?1")?;
        Ok(con)
    };
    open()
        .inspect_err(|e| {
            let e = e.to_string();
            if WARNED.lock().is_ok_and(|mut w| w.insert(e.clone(), ()).is_none()) {
                log::warn!("Text Translator's seeds not read: {e}");
            }
        })
        .ok()
}

/// The server has them.
pub fn sent(con: &mut Connection, wants: &[Want]) -> rusqlite::Result<()> {
    let tx = con.transaction()?;
    for w in wants {
        tx.prepare_cached("INSERT OR REPLACE INTO asked (id, hash, seed, at) VALUES (?1, ?2, ?3, ?4)")?
            .execute(params![w.id, w.hash, w.seed.is_some(), store::now_ms()])?;
    }
    tx.commit()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn asks_once_and_again_with_the_seed() {
        let dir = std::env::temp_dir().join(format!("gw2it-want-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let file = dir.join("seeds.db");
        let _ = std::fs::remove_file(&file);
        let mut con = Connection::open_in_memory().unwrap();
        con.execute_batch(store::SCHEMA).unwrap();
        con.execute_batch(SCHEMA).unwrap();
        con.execute_batch(
            "INSERT INTO strings VALUES (1, 1, 'Sword', 0, 5, 1), (2, 2, 'Shield', 0, 4, 1), (3, 3, '((3))', 0, 3, 1),
                                        (4, 4, '%str1% %str2%', 0, 2, 1), (5, -1, 'Axe', 0, 1, 1);
             INSERT INTO translations VALUES (1, 1, 'Spada', 'auto', 'cloud:x', 10);",
        )
        .unwrap();
        // No seeds.db: without seeds. The translated one, the placeholder and the one with no words stay out.
        let wants = next(&con, &file).unwrap();
        let sent_rows: Vec<Value> = wants.iter().map(Want::json).collect();
        assert_eq!(sent_rows, [json!([2, "0000000000000002", null, false]), json!([5, "ffffffffffffffff", null, false])]);
        sent(&mut con, &wants).unwrap();
        assert!(next(&con, &file).unwrap().is_empty());
        // The seed of one arrives: that one once more, then never again.
        let seeds = Connection::open(&file).unwrap();
        seeds.execute_batch("CREATE TABLE seeds (id INTEGER PRIMARY KEY, synced INTEGER, seed INTEGER); INSERT INTO seeds VALUES (5, 1, -2);").unwrap();
        let wants = next(&con, &file).unwrap();
        assert_eq!(wants.iter().map(Want::json).collect::<Vec<_>>(), [json!([5, "ffffffffffffffff", "fffffffffffffffe", true])]);
        sent(&mut con, &wants).unwrap();
        assert!(next(&con, &file).unwrap().is_empty());
        drop(seeds);
        let _ = std::fs::remove_dir_all(&dir);
    }
}
