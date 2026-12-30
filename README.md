# Italian Translation: Guild Wars 2 in italiano

*([English below](#italian-translation-guild-wars-2-in-italian))*

**Traduzione italiana di Guild Wars 2 (GW2)**: un addon per [Nexus](https://raidcore.gg/Nexus) che
mostra in italiano i testi del gioco (dialoghi, missioni, oggetti, abilità, interfaccia), attraverso
l'addon [Text Translator](https://github.com/ideka/text-translator-public) di Ideka.

**Guarda com'è in gioco** (video di 11 minuti: creazione del personaggio, filmato iniziale e prima missione):

<a href="https://youtu.be/4TZ0hGUKLI0"><img src="https://i.ytimg.com/vi/4TZ0hGUKLI0/maxresdefault.jpg" alt="Video: Guild Wars 2 in italiano" width="480"></a>

[![Supportami su Ko-fi](docs/kofi-button.svg)](https://ko-fi.com/P6V52AYPG7)

## Perché ho usato l'AI

Sì, questa traduzione è fatta con l'intelligenza artificiale, e preferisco dirlo subito.

Ho un lavoro da dipendente, otto ore al giorno durante la settimana, e a questo progetto dedico il
tempo libero che resta. Una traduzione ufficiale in italiano non c'è e, per quanto mi piacerebbe, non
credo che arriverà. Le traduzioni che avevo provato prima di cominciare erano fatte anch'esse con
l'AI, ma almeno a me ricordavano più un traduttore automatico, tipo Google Translate: utili per capire
il senso, meno per godersi la storia. Volevo provare a fare qualcosa di più curato, ma farlo a mano, o
pagare qualcuno per farlo, richiedeva tempo, soldi e competenze da traduttore che non ho. L'AI mi ha permesso di
provarci lo stesso.

È stato comunque un lavoro lungo e complesso. Ho cominciato a fare delle prove di traduzione a maggio
2026, ma non mi convincevano del tutto: esistevano già altri addon con un'idea simile e io non riuscivo
a integrare bene la traduzione nel gioco, cosa a cui tenevo molto. Così, dopo poco, ho messo da parte
l'idea. A ottobre Nike mi ha parlato del suo progetto e mi ha fatto conoscere Text Translator di Ideka,
che era davvero simile a quello che volevo realizzare: non un riquadro in overlay sulla finestra di
gioco, ma i testi tradotti direttamente al posto di quelli originali. Ho deciso quindi di contribuire al
suo progetto,
[Local Translator](https://github.com/NikeGipple/gw2-nexus-local-translator).

Allo stesso tempo, però, avevo anche altre idee, e l'uso dell'AI mi sembrava qualcosa da approfondire,
anche per facilitare e accelerare il lavoro. Così ho scelto di dedicarmi a un progetto separato: avevo
bisogno di provare spesso cose nuove, a volte ripartendo da capo, e non volevo che i miei test
rovinassero il lavoro di Nike o lo costringessero a ricominciare. I nostri progetti partono da due
visioni differenti, entrambe valide, e mirano allo stesso risultato: lui non voleva una traduzione
affidata solo all'AI e dava molto valore alla revisione a mano, con l'aiuto della community; io volevo
esplorare sempre di più la strada dell'AI.

Dopo un mese di lavoro, di prove ed errori, ho cominciato a vedere i risultati che volevo e delle
traduzioni degne di un prodotto finito. Il 18 novembre è partita finalmente la mia nuova traduzione, tra
correzioni in corsa e continui aggiustamenti. A fine dicembre 2026 erano tradotti tutti i testi di gioco
che abbiamo potuto leggere. Ora la traduzione si aggiorna in automatico, sia quando escono nuove
versioni del gioco sia quando diventano leggibili altri testi.

### Quindi è tutto perfetto e non ci saranno errori?

Qualche errore ci sarà ancora, ma succede anche alle traduzioni ufficiali. Un esempio: in
[un evento di Queensdale](https://wiki.guildwars2.com/wiki/Defend_the_beehives_from_hungry_bears)
bisogna difendere le arnie dagli orsi affamati, e quelli che riescono a mangiare abbastanza miele
diventano "Stuffed Bear", cioè orsi sazi. Ma "stuffed bear" in inglese è anche l'orsacchiotto di peluche, e così in
tedesco e in spagnolo sono diventati orsi di peluche, e in francese orsi impagliati! C'era cascata
anche questa traduzione, finché non me ne sono accorto giocando: ora sono "Orsi Sazi". Tradurre
centinaia di migliaia di testi senza vederli nel gioco è difficile per chiunque, quindi se trovi un
errore, segnalamelo aprendo una [issue su GitHub](https://github.com/ralkeon/gw2-italian-translation/issues)!

> [!IMPORTANT]
> **⚠️ CON GLI ALTRI GIOCATORI USA SEMPRE I NOMI IN INGLESE**
>
> In chat, nelle richieste di aiuto, nelle discussioni, nelle segnalazioni e quando cerchi su wiki
> o guide, **non usare i nomi tradotti**: la maggior parte dei giocatori, anche italiani, conosce
> solo quelli inglesi, e wiki e guide sono in inglese.
>
> **Assegna in Nexus un tasto a Show Translated Text** (Text Translator): premilo per vedere al volo
> il nome originale in inglese, ripremilo per tornare all'italiano. L'addon intanto
> continua a ricevere le traduzioni.

> [!WARNING]
> **Testi che non si aggiornano?** Se un testo resta in inglese anche dopo che è stato tradotto, o se
> premendo il tasto di Show Translated Text alcuni testi non tornano in inglese (o non tornano in
> italiano), spegni **Pause Refreshes**: Nexus → opzioni dell'addon **Text Translator** (di Ideka)
> → casella **Pause Refreshes**. Con i refresh in pausa il gioco non ridisegna i testi già a
> schermo, che quindi non cambiano finché non li riapri.

## Disclaimer

Italian Translation è un progetto amatoriale non ufficiale. Non è affiliato né approvato
da ArenaNet, NCSoft o Guild Wars 2. Guild Wars 2, i suoi testi e i nomi e loghi collegati sono
marchi e proprietà dei rispettivi titolari. Funziona come addon di Nexus sopra Text Translator e non modifica nessun file del
gioco. Le traduzioni sono prodotte automaticamente da agenti di traduzione basati su intelligenza
artificiale e possono contenere errori. Usalo a tuo rischio.

*Ad ArenaNet:* se vedete qualcosa che non va bene e che deve essere rimosso o modificato,
contattatemi (basta aprire una issue su questo repository) e me ne occuperò io.

## Requisiti

- **Guild Wars 2** con la lingua del gioco in **inglese**: i testi vengono tradotti partendo
  dall'inglese.
- **[Nexus](https://raidcore.gg/Nexus)** di Raidcore, il gestore di addon.
- **[Text Translator](https://github.com/ideka/text-translator-public)** di Ideka, l'addon su cui si basa questa traduzione.

> **⚠️ Text Translator va scaricato a parte.** Senza, Italian Translation non funziona. Non si trova nella
> libreria di Nexus e **non viene scaricato in automatico**, nemmeno se installi Italian Translation da Nexus:
> prendi `text_translator.dll` dalla [pagina delle release su GitHub](https://github.com/ideka/text-translator-public/releases/latest).

Non servono chiavi né account.

## Installazione

1. Installa Nexus.
2. Scarica `text_translator.dll` dalla [pagina delle release di Text Translator](https://github.com/ideka/text-translator-public/releases/latest)
   e copiala in `Guild Wars 2/addons/`.
3. Installa Italian Translation in uno di questi due modi:
   - **da Nexus:** avvia il gioco, apri la finestra degli addon di Nexus, cerca **Italian Translation** nella
     libreria e installalo;
   - **a mano:** scarica `italian_translation.dll` dalla [pagina delle release](https://github.com/ralkeon/gw2-italian-translation/releases/latest),
     copiala in `Guild Wars 2/addons/` e avvia il gioco.
4. Nella finestra degli addon di Nexus attiva **Text Translator** e **Italian Translation** (se non lo sono già).

Al primo avvio l'addon installa da solo il suo modulo (con un [piccolo programma](#il-programma-di-supporto)) in Text Translator e lo sceglie come modulo
attivo. Dopo qualche secondo i testi compaiono in italiano.

Se i testi restano in inglese:
- riavvia il gioco una volta (o scegli **Italian Translation** tra i moduli di Text Translator);
- nelle opzioni di Text Translator controlla che **Show Translated Text** sia attivo e
  **Pause Refreshes** spento: con i refresh in pausa le nuove traduzioni si applicano solo con un
  refresh manuale. Spegnendo Show Translated Text (anche con il tasto assegnato in Nexus) il gioco
  torna in inglese, ma l'addon continua a ricevere le traduzioni in background;
- potrebbe esserci un problema temporaneo nel servizio.

## Nomi in italiano o in inglese

Italian Translation traduce **tutto in italiano**, anche i nomi di abilità, tratti, specializzazioni,
luoghi, fazioni, boon e condition (Berserker Fantasma, Arco del Leone, Forza, Legione delle Ceneri), con
le traduzioni ufficiali di Guild Wars 1 dove esistono. Nei testi più nuovi qualche nome può restare in
inglese per un po', finché la traduzione completa non è pronta.

**Preferisci una versione ibrida**, con i testi in italiano ma i boon e i nomi propri in inglese, come li
usano molti giocatori? Ti consiglio
[Local Translator](https://github.com/NikeGipple/gw2-nexus-local-translator) di Nike. Anche il suo è un
modulo di Text Translator: si usa al posto di Italian Translation, scegliendolo tra i moduli.

## Dati inviati e privacy

L'addon si collega a un server gestito dall'autore (Ralkeon) per scaricare le traduzioni. Quando il gioco
mostra un testo che non ha ancora una traduzione, l'addon lo segnala in automatico al server, così viene
tradotto e l'italiano arriva con una sincronizzazione successiva. **Il collegamento e le segnalazioni sono
attivi dall'installazione**; si spengono quando vuoi.

- **Cosa viene inviato:** per ogni testo senza traduzione, il suo numero identificativo, l'impronta (hash)
  dell'originale inglese e, se c'è, il dato tecnico che Text Translator salva sul tuo PC per quel testo. Il testo
  non viene inviato. A ogni collegamento, una chiave casuale assegnata a questa installazione
  e il punto a cui sono arrivate le traduzioni scaricate.
- **Cosa non viene inviato:** chat, dati dell'account o del personaggio, chiavi API.
- **Quando:** poco dopo l'avvio del gioco e poi ogni pochi minuti, mentre giochi. Ogni testo si segnala una volta,
  al massimo due se il dato tecnico arriva dopo.
- **Chi li riceve e a cosa servono:** solo il server dell'autore, solo per fare le traduzioni nuove. Le
  segnalazioni non vengono condivise con nessuno. Come ogni sito, il server vede l'indirizzo IP di chi si
  collega; i registri degli accessi si cancellano dopo circa due settimane.
- **Come si spegne:** Nexus → opzioni di **Italian Translation** → **Dati e connessione**.
  - **Segnala i testi non ancora tradotti** spento: ricevi ancora le traduzioni, ma i testi nuovi che incontri
    non vengono segnalati e possono restare più a lungo in inglese.
  - **Scarica le traduzioni dal server del progetto** spento: l'addon non si collega più. Le traduzioni già
    scaricate restano, ma non ne arrivano di nuove.

L'addon controlla anche se c'è una nuova versione su GitHub, attraverso Nexus.

## Il programma di supporto

L'addon installa un piccolo programma, `gw2it_shim.exe`, in
`Guild Wars 2/addons/text_translator/modules/italian_translation/`. Lo avvia Text Translator e serve solo a
passare i testi tra Text Translator e Italian Translation, sul tuo PC: non si collega a internet.

## Stato del progetto

Italian Translation è un progetto che porto avanti nel tempo libero. Proverò a tenerlo aggiornato
e a sistemare i problemi che mi segnalate, ma a volte ci vorrà un po' di tempo prima di una
risposta o di una nuova versione: grazie per la pazienza!

Se l'addon ti piace e vuoi darmi una mano a tenerlo in piedi, puoi offrirmi un caffè su
[Ko-fi](https://ko-fi.com/P6V52AYPG7).

## Ringraziamenti

- **Sotti**, che sempre mi supporta (o sopporta?)
- **Betty**
- **Gli amici** che mi accompagnano tra "cenette e necrologi"
- **I miei bei "sunshine"**
- **Ideka**, autore di [Text Translator](https://github.com/ideka/text-translator-public), l'addon su
  cui si basa Italian Translation: senza, i testi in italiano non potrebbero comparire nel gioco.
- **Un ringraziamento speciale a Nike**, ideatore di
  [Local Translator](https://github.com/NikeGipple/gw2-nexus-local-translator) e vero punto di
  riferimento per chi sogna Guild Wars 2 in italiano. È stato lui a farmi scoprire Text Translator e a
  farmi tornare la voglia di riprendere un progetto che avevo abbandonato: senza di lui, oggi questo
  addon probabilmente non esisterebbe. La passione, la cura e la pazienza che mette nel suo lavoro sono
  un esempio, e parte del suo glossario vive anche in questa traduzione. Grazie, Nike!
- **Tutta la community di Local Translator**, che con generosità dedica tempo ed energie a portare
  Tyria nella nostra lingua.

## Licenza

- **Addon (DLL e codice)**: tutti i diritti riservati. Puoi usarlo gratis così com'è, citando Ralkeon e
  questa repository se lo usi in un tuo progetto. Puoi anche ridistribuire la DLL ufficiale (dalla 0.4.8 in poi),
  per esempio su un sito o in un gestore di addon: gratis, senza modificarla e citando Ralkeon con un link a questa
  repository. Non puoi pubblicare il codice né versioni modificate.
- **Traduzioni e glossario**: [CC BY-NC-SA 4.0](https://creativecommons.org/licenses/by-nc-sa/4.0/deed.it),
  citando "Italian Translation by Ralkeon" con un link a questa repository. Parte del glossario viene, con
  modifiche, da [GW2 Nexus Local Translator](https://github.com/NikeGipple/gw2-nexus-local-translator) di
  Nike, pubblicato con la stessa licenza: cita anche quello.

Dettagli in [LICENSE](LICENSE).

---

# Italian Translation: Guild Wars 2 in Italian

**Italian translation of Guild Wars 2 (GW2)**: an addon for [Nexus](https://raidcore.gg/Nexus) that
shows the game's texts in Italian (dialogues, quests, items, skills, interface), through Ideka's
[Text Translator](https://github.com/ideka/text-translator-public) addon.

**See it in game** (11-minute video, in Italian: character creation, opening cinematic and first mission):

<a href="https://youtu.be/4TZ0hGUKLI0"><img src="https://i.ytimg.com/vi/4TZ0hGUKLI0/maxresdefault.jpg" alt="Video: Guild Wars 2 in Italian" width="480"></a>

[![Support me on Ko-fi](docs/kofi-button.svg)](https://ko-fi.com/P6V52AYPG7)

## Why I used AI

Yes, this translation is made with artificial intelligence, and I would rather say so right away.

I have a full-time job, eight hours a day during the week, and this project gets the free time that is
left. There is no official Italian translation and, much as I would love one, I don't think it will
come. The translations I had tried before starting were made with AI too, but to me at least they felt
more like a machine translator such as Google Translate: useful to get the meaning, less so to enjoy
the story. I wanted to try to make something more polished, but doing it by hand, or paying someone to
do it, took time, money and translation skills I don't have. AI let me try anyway.

It was still a long and complex job. I started running some translation tests in May 2026, but they did
not fully convince me: other addons with a similar idea already existed, and I could not integrate the
translation well into the game, which mattered a lot to me. So, before long, I put the idea aside. In
October Nike told me about his project and introduced me to Ideka's Text Translator, which was really
close to what I wanted to build: not an overlay box on top of the game window, but the translated texts
directly in place of the original ones. So I decided to contribute to his project,
[Local Translator](https://github.com/NikeGipple/gw2-nexus-local-translator).

At the same time, though, I had other ideas too, and using AI seemed worth exploring further, also as a
way to make the work easier and faster. That is why I chose to work on a separate project: I needed to
try new things often, sometimes starting over, and I did not want my tests to damage Nike's work or
force him to start again. Our projects start from two different visions, both valid, and aim for the
same result: he did not want a translation left to AI alone and cared a lot about reviewing by hand,
with the community's help; I wanted to explore the AI road further and further.

After a month of work, of trial and error, I began to see the results I wanted and translations worthy
of a finished product. On 18 November my new translation finally started, with fixes along the way and
constant tuning. By the end of December 2026 all the game texts we were able to read had been
translated. The translation now updates automatically, both when new versions of the game come out and
when more texts become readable.

### So is everything perfect, with no mistakes?

There will still be some mistakes, but that happens to official translations too. One example: in
[an event in Queensdale](https://wiki.guildwars2.com/wiki/Defend_the_beehives_from_hungry_bears) you
defend the beehives from hungry bears, and the ones that manage to eat enough honey become "Stuffed
Bears", meaning full bears. But a "stuffed bear" is also a teddy bear, so in German and Spanish they
became plush bears, and in French taxidermied ones! This translation fell for it too, until I noticed
it while playing: now they are "Orsi Sazi" (full bears). Translating hundreds of thousands of texts
without seeing them in the game is hard for anyone, so if you find a mistake,
please let me know by opening a [GitHub issue](https://github.com/ralkeon/gw2-italian-translation/issues)!

> [!IMPORTANT]
> **⚠️ WITH OTHER PLAYERS, ALWAYS USE THE ENGLISH NAMES**
>
> In chat, when asking for help, in discussions, in reports and when you search the wiki or guides,
> **do not use the translated names**: most players, Italians included, only know the English ones, and
> the wiki and guides are in English.
>
> **Assign a key to Show Translated Text in Nexus** (Text Translator): press it to see the original
> English name on the fly, press it again to go back to Italian. The addon keeps
> receiving translations in the meantime.

> [!WARNING]
> **Texts not updating?** If a text stays in English even after it has been translated, or if some
> texts do not go back to English (or to Italian) when you press the Show Translated Text key, turn off
> **Pause Refreshes**: Nexus → options of the **Text Translator** addon (by Ideka) → **Pause Refreshes**
> checkbox. While refreshes are paused the game does not redraw the texts already on screen, so they do
> not change until you open them again.

## Disclaimer

Italian Translation is an unofficial, fan-made project. It is not affiliated with or
endorsed by ArenaNet, NCSoft or Guild Wars 2. Guild Wars 2, its texts and related names and logos are
trademarks and property of their respective owners.
It runs as a Nexus addon on top of Text Translator and does not modify any game file. The
translations are produced automatically by AI translation agents and may contain errors. Use at
your own risk.

*To ArenaNet:* if you see anything here that is a problem and should be removed or changed,
please contact me (an issue on this repository is fine) and I will take care of it.

## Requirements

- **Guild Wars 2** with the game language set to **English**: the texts are translated from English.
- **[Nexus](https://raidcore.gg/Nexus)** by Raidcore, the addon manager.
- **[Text Translator](https://github.com/ideka/text-translator-public)** by Ideka, the addon this translation is built on.

> **⚠️ Text Translator must be downloaded separately.** Italian Translation does not work without it. It is not
> in the Nexus library and **it is not downloaded automatically**, not even if you install Italian Translation
> from Nexus: get `text_translator.dll` from its [releases page on GitHub](https://github.com/ideka/text-translator-public/releases/latest).

No keys or accounts are needed.

## Installation

1. Install Nexus.
2. Download `text_translator.dll` from the [Text Translator releases page](https://github.com/ideka/text-translator-public/releases/latest)
   and copy it into `Guild Wars 2/addons/`.
3. Install Italian Translation in one of these two ways:
   - **from Nexus:** start the game, open the Nexus addons window, look for **Italian Translation** in the library
     and install it;
   - **by hand:** download `italian_translation.dll` from the [releases page](https://github.com/ralkeon/gw2-italian-translation/releases/latest),
     copy it into `Guild Wars 2/addons/` and start the game.
4. In the Nexus addons window enable **Text Translator** and **Italian Translation** (if they are not enabled already).

On first start the addon installs its own module (with a [small program](#the-helper-program)) in Text Translator and selects it as the active
module. After a few seconds the texts appear in Italian.

If the texts stay in English:
- restart the game once (or select **Italian Translation** among the Text Translator modules);
- in the Text Translator options check that **Show Translated Text** is on and **Pause Refreshes** is
  off: while refreshes are paused, new translations are applied only with a manual refresh. Turning off
  Show Translated Text (also with the key assigned in Nexus) brings the game back to English, but the
  addon keeps receiving translations in the background;
- there may be a temporary problem with the service.

## Names in Italian or in English

Italian Translation puts **everything in Italian**, including the names of skills, traits,
specializations, places, factions, boons and conditions (Phantasmal Berserker = Berserker Fantasma,
Lion's Arch = Arco del Leone, Might = Forza, Ash Legion = Legione delle Ceneri), with the official Guild
Wars 1 translations where they exist. In the newest texts some names may stay in English for a while,
until the full translation is ready.

**Would you rather have a hybrid version**, with Italian texts but boons and proper names in English, as
many players use them? I recommend Nike's
[Local Translator](https://github.com/NikeGipple/gw2-nexus-local-translator). It is a Text Translator
module too: you use it instead of Italian Translation, by selecting it among the modules.

## Data sent and privacy

The addon connects to a server run by the author (Ralkeon) to download the translations. When the game shows
a text that has no translation yet, the addon automatically reports it to the server, so it gets translated
and the Italian arrives with a later sync. **The connection and the reports are on by default**; you can turn
them off at any time.

- **What is sent:** for each text with no translation, its identifier, a fingerprint (hash) of the English
  original and, when there is one, the technical data Text Translator stores on your PC for that text. The text
  itself is not sent. With every connection, a random key given to this installation and how far the
  downloaded translations have got.
- **What is not sent:** chat, account or character details, API keys.
- **When:** shortly after the game starts and then every few minutes while you play. Each text is reported once,
  or twice at most if the technical data arrives later.
- **Who receives it and why:** only the author's server, only to make new translations. The reports are not
  shared with anyone. Like any website, the server sees the IP address of whoever connects; its access logs are
  deleted after about two weeks.
- **How to turn it off:** Nexus → options of **Italian Translation** → **Dati e connessione** (Data and connection).
  - **Segnala i testi non ancora tradotti** (Report texts not translated yet) off: you still receive
    translations, but the new texts you come across are not reported and may stay in English for longer.
  - **Scarica le traduzioni dal server del progetto** (Download translations from the project's server) off: the
    addon no longer connects. The translations already downloaded stay, but no new ones arrive.

The addon also checks for new versions on GitHub, through Nexus.

## The helper program

The addon installs a small program, `gw2it_shim.exe`, in
`Guild Wars 2/addons/text_translator/modules/italian_translation/`. Text Translator starts it, and all it does is
pass the texts between Text Translator and Italian Translation on your PC: it does not connect to the internet.

## Project status

Italian Translation is a project I work on in my free time. I will try to keep it up to date and to fix
the problems you report, but sometimes it will take a while before a reply or a new version: thank you
for your patience!

If you like the addon and want to help me keep it going, you can buy me a coffee on
[Ko-fi](https://ko-fi.com/P6V52AYPG7).

## Thanks

- **Sotti**, who always supports me (or puts up with me?)
- **Betty**
- **The friends** who keep me company between "cosy dinners and obituaries"
- **My lovely "sunshines"**
- **Ideka**, author of [Text Translator](https://github.com/ideka/text-translator-public), the addon
  Italian Translation is built on: without it, the Italian texts could not appear in the game.
- **A special thank you to Nike**, creator of
  [Local Translator](https://github.com/NikeGipple/gw2-nexus-local-translator) and a true point of
  reference for anyone who dreams of Guild Wars 2 in Italian. He is the one who showed me Text
  Translator and made me want to pick up a project I had abandoned: without him, this addon would
  probably not exist today. The passion, care and patience he puts into his work are an example, and
  part of his glossary lives on in this translation too. Thank you, Nike!
- **The whole Local Translator community**, who generously give their time and energy to bring Tyria
  into our language.

## License

- **Addon (DLL and code)**: all rights reserved. You can use it for free as it is, crediting Ralkeon and
  this repository if you use it in your own project. You can also redistribute the official DLL (version 0.4.8 and
  later), for example on a website or in an addon manager: free of charge, unmodified, and crediting Ralkeon with a
  link to this repository. You may not publish the source code or modified versions.
- **Translations and glossary**: [CC BY-NC-SA 4.0](https://creativecommons.org/licenses/by-nc-sa/4.0/),
  crediting "Italian Translation by Ralkeon" with a link to this repository. Part of the glossary comes,
  with changes, from [GW2 Nexus Local Translator](https://github.com/NikeGipple/gw2-nexus-local-translator)
  by Nike, released under the same license: credit it too.

Details in [LICENSE](LICENSE).
