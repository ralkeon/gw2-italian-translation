# Italian Translation: Guild Wars 2 in italiano

**Traduzione italiana di Guild Wars 2 (GW2)**: un addon per [Nexus](https://raidcore.gg/Nexus) che
mostra in italiano i testi del gioco (dialoghi, missioni, oggetti, abilità, interfaccia), attraverso
l'addon [Text Translator](https://github.com/ideka/text-translator-public) di Ideka.

**EN** — Guild Wars 2 (GW2) Italian translation addon for Nexus: it shows the game's texts in Italian.

[![Supportami su Ko-fi](docs/kofi-button.svg)](https://ko-fi.com/P6V52AYPG7)

> [!IMPORTANT]
> **⚠️ CON GLI ALTRI GIOCATORI USA SEMPRE I NOMI IN INGLESE**
>
> In chat, nelle richieste di aiuto, nelle discussioni, nelle segnalazioni e quando cerchi su wiki
> o guide, **non usare i nomi tradotti**: la maggior parte dei giocatori, anche italiani, conosce
> solo quelli inglesi, e wiki e guide sono in inglese.
>
> **Assegna in Nexus un tasto a Show Translated Text** (Text Translator): premilo per vedere al volo
> il nome originale in inglese, ripremilo per tornare all'italiano. Vale per entrambe le varianti
> (completa e ibrida); l'addon intanto continua a ricevere le traduzioni.

> [!WARNING]
> **Testi che non si aggiornano?** Se un testo resta in inglese anche dopo che è stato tradotto, o se
> premendo il tasto di Show Translated Text alcuni testi non tornano in inglese (o non tornano in
> italiano), spegni **Pause Refreshes**: Nexus → opzioni dell'addon **Text Translator** (di Ideka)
> → casella **Pause Refreshes**. Con i refresh in pausa il gioco non ridisegna i testi già a
> schermo, che quindi non cambiano finché non li riapri.

## Disclaimer

**EN** — Italian Translation is an unofficial, fan-made project. It is not affiliated with or
endorsed by ArenaNet, NCSoft or Guild Wars 2. Guild Wars 2 and its texts belong to their owners.
It runs as a Nexus addon on top of Text Translator and does not modify any game file. The
translations are produced automatically by AI translation agents and may contain errors. Use at
your own risk.

*To ArenaNet:* if you see anything here that is a problem and should be removed or changed,
please contact me (an issue on this repository is fine) and I will take care of it.

**IT** — Italian Translation è un progetto amatoriale non ufficiale. Non è affiliato né approvato
da ArenaNet, NCSoft o Guild Wars 2. Guild Wars 2 e i suoi testi appartengono ai rispettivi
proprietari. Funziona come addon di Nexus sopra Text Translator e non modifica nessun file del
gioco. Le traduzioni sono prodotte automaticamente da agenti di traduzione basati su intelligenza
artificiale e possono contenere errori. Usalo a tuo rischio.

*Ad ArenaNet:* se vedete qualcosa che non va bene e che deve essere rimosso o modificato,
contattatemi (basta aprire una issue su questo repository) e me ne occuperò io.

## Requisiti

- **Guild Wars 2** con la lingua del gioco in **inglese**: i testi vengono tradotti partendo
  dall'inglese.
- **[Nexus](https://raidcore.gg/Nexus)** di Raidcore, il caricatore di addon.
- **[Text Translator](https://github.com/ideka/text-translator-public)** di Ideka, che non è nella libreria degli addon di Nexus: scarica
  `text_translator.dll` dall'ultima [release](https://github.com/ideka/text-translator-public/releases/latest) e copiala in `Guild Wars 2/addons/`.

Non servono chiavi né account.

## Installazione

1. Installa i requisiti qui sopra e avvia il gioco almeno una volta.
2. Scarica `italian_translation.dll` dall'ultima [release](https://github.com/ralkeon/gw2-italian-translation/releases/latest)
   e copiala in `Guild Wars 2/addons/`.
3. Avvia il gioco e, dalla finestra degli addon di Nexus, attiva **Text Translator** e
   **Italian Translation** (se non lo sono già).

Al primo avvio l'addon installa da solo il suo modulo in Text Translator e lo sceglie come modulo
attivo. Dopo qualche secondo i testi compaiono in italiano.

Se i testi restano in inglese:
- riavvia il gioco una volta (o scegli **Italian Translation** tra i moduli di Text Translator);
- nelle opzioni di Text Translator controlla che **Show Translated Text** sia attivo e
  **Pause Refreshes** spento: con i refresh in pausa le nuove traduzioni si applicano solo con un
  refresh manuale. Spegnendo Show Translated Text (anche con il tasto assegnato in Nexus) il gioco
  torna in inglese, ma l'addon continua a ricevere le traduzioni in background;
- potrebbe esserci un problema temporaneo nel servizio.

## Traduzione completa o ibrida

Si sceglie in Nexus → opzioni di **Italian Translation**:
- **Traduzione completa** (predefinita): sono in italiano anche i nomi di abilità, tratti,
  specializzazioni, luoghi, fazioni, boon e condition (Berserker Fantasma, Arco del Leone, Forza,
  Legione delle Ceneri), con le traduzioni ufficiali di Guild Wars 1 dove esistono. La traduzione
  si completa giorno dopo giorno: nel frattempo i testi non ancora pronti compaiono come
  nella traduzione ibrida;
- **Traduzione ibrida**: questi nomi restano in inglese, come li usa la maggior parte dei
  giocatori italiani e come compaiono nelle guide e sulla wiki.

**Nota:** l'obiettivo principale di questo addon è la traduzione completa, ed è lì che va quasi tutta la
cura. La traduzione ibrida è seguita con meno attenzione e può contenere più errori. Se preferisci
l'ibrida, ti consiglio [Local Translator](https://github.com/NikeGipple/gw2-nexus-local-translator)
di Nike: nasce proprio per la traduzione ibrida e viene rivista a mano di continuo, quindi la sua
qualità dovrebbe essere migliore della nostra.

La scelta ha effetto subito, senza riavviare il gioco.

## Cosa invia l'addon

Quando il gioco mostra un testo che non ha ancora una traduzione, l'addon lo segnala al server del
progetto, così viene tradotto e l'italiano arriva con una sincronizzazione successiva. Invia solo:
- il numero (ID) del testo nei file del gioco e un'impronta (hash) che ne identifica la versione;
- per i testi che il gioco tiene cifrati, la chiave di quel testo, letta da Text Translator.

Non invia il contenuto dei testi, la chat, il nome dell'account o dei personaggi. Come per ogni
richiesta su internet, il server vede l'indirizzo IP.

## Stato del progetto

Italian Translation è un progetto che porto avanti nel tempo libero. Proverò a tenerlo aggiornato
e a sistemare i problemi che mi segnalate, ma a volte ci vorrà un po' di tempo prima di una
risposta o di una nuova versione: grazie per la pazienza!

Se l'addon ti piace e vuoi darmi una mano a tenerlo in piedi, puoi offrirmi un caffè su
[Ko-fi](https://ko-fi.com/P6V52AYPG7).

## Ringraziamenti

Un grazie di cuore a Nike e a tutta la community di
[Local Translator](https://github.com/NikeGipple/gw2-nexus-local-translator) per il lavoro svolto
e per il loro contributo: senza il loro aiuto questo progetto non sarebbe stato possibile.

## Licenza

MIT, vedi [LICENSE](LICENSE).
