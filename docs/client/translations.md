# Translations

[Documentation](../README.md) › Client

**What this is.** How to translate interface messages. **For** contributors
changing the client or the feedback service.

**In short.** English defines the messages and their arguments. Supply each
one in every language. The catalogue supplies card text in the printing’s
language.

Use Project Fluent files under `crates/baylee-client-core/locales/<lang>/`
(`interface`, `replay`, `chat` and `server`) or
`web/feedback/locales/<lang>/feedback.ftl`. See the [client](../client.md)
and [feedback service](../feedback.md).

## Adding a language

1. Add the code to `Lang` (`crates/baylee-client-core/src/i18n/lang.rs`) and
   to the web UI's language list.
2. Copy `locales/en/` to `locales/<code>/` and translate the values. Keep
   the same fragment paths, every message id, every `{ $name }` argument and every selector's
   `*[other]` default; add the plural categories the language has (CLDR:
   Polish and Russian have `one`, `few`, `many`; Japanese, Korean and Chinese
   only `other`).
3. A font that draws the script, its licence recorded in `docs/legal.md`.
4. `cargo test -p baylee-client-core i18n::` and the web UI's tests.

## East Asian text

The picker has two small permanent subsets for the language names. The
active interface loads a separate Noto Sans JP, KR, SC or TC subset. The
kit enables Bevy's `complex_script_segmentation` for word boundaries in
Chinese and Japanese, including their language names in other locales. The
table and lobby use the same Bevy text collection. The test
`hud::scripts::tests::all_translated_cjk_glyphs_are_available_in_the_selected_face`
names any missing character and its fragment or type dictionary row. These are interface subsets,
so uncommon characters in player names or external card text can still
need additional coverage.

To extend a subset, use the corresponding variable TTF linked from
[the font
review](../history/2026-12-legal.md#cjk-interface-fonts-12-december-2026).
Collect the locale’s characters at U+2000 and above from its Fluent files
and matching `data/type-names.tsv` values (`ja`, `ko`, `zhs` or `zht`) in a
UTF-8 text file, plus U+3001–301E, U+FF01–FF5E and, for Japanese,
U+3041–30FF. Run `hb-subset` with
`--text-file=<file> --variations=wght=500 --no-hinting` and
`--output-file=assets/fonts/NotoSans-<code>.ttf` from the client crate. The
Han picker subset uses SC for 日本語简体中文繁體 and the Hangul subset uses KR for
한국어. Keep the licence alongside the files. To add only the characters the
coverage test names, start from the shipped subset's own set:
`--unicodes="$(fc-query --format='%{charset}' <shipped file>)"` with
`--text+=<the new characters>` and the options above. Without the
`--text+=` this rebuilds each shipped file byte for byte from the version
2.004 sources (checked 18.12.2026).

## Rules for every language

- **Magic's own terms are the official ones of that language**, as its
  printed cards and Comprehensive Rules spell them: a player who reads cards
  in German reads the same words at our table. Look a term up in German card
  text in the catalog (`cards.lang = 'de'`), not from memory.
- **Words the language's players already say in English stay English**:
  Replay, Chat, Lobby, Deck, Sideboard, Mulligan, Commander, Gateway, Server,
  Client, Update, Screenshot, Feedback, Link, Token (a language model's),
  Account. Translating them reads as a machine's work.
- Address the player as the language does in games (German: *du*).
- Pauses are an en dash with spaces (` – `), quotes are the language's own
  (German „…“ and ‚…‘), the apostrophe is ’.
- A plural is a selector on the count (`{ $count -> [one] … *[other] … }`),
  never a bracket (`Karte(n)`).
- Keep the length near the English one: labels sit on buttons and tabs
  sized for it.

When reviewing a translation, check the whole action and its consequences,
not just each word: a report's device identifier links reports from the same
device, a deck import may replace unsaved work, and a card entering tapped
is not an instruction to tap it. Avoid literal English sentence structure,
unexplained development terms and redundant wording. Keep consent, privacy,
game rules and plural distinctions explicit even where a shorter label fits.
Use the surrounding feature's established name consistently; for example, a
Tower expedition is an *Expedition* in German, while its equipment is
*Ausrüstung*. Some technical and game terms intentionally remain English,
as listed above.

## German

| English | German | Note |
|---|---|---|
| replay | Replay, Replays | not *Wiederholung* |
| record (a game's) | Aufzeichnung | |
| account | Account | not *Konto* |
| password | Passwort | not *Kennwort* |
| report (bug) | Bericht | *einen Bericht senden* |
| reporter (of a report) | Verfasser | not *Melder* |
| seat | Platz | a chair at the table; *seat bridge* is the program, Seat-Bridge |
| seat agent | Seat-Agent, Seat-Agenten | the program that hosts model seats, as Seat-Bridge |
| room | Raum | a waiting room in the lobby |
| game | Partie, Spiel | |
| duel | Duell | |
| draw (result) | Unentschieden | *Unentschieden anbieten*, not *Remis* |
| token (Magic) | Spielstein | |
| token (language model) | Token, Tokens | |
| counter | Marke | `+1/+1-Marke`, *Giftmarken* |
| stack | Stapel | |
| battlefield | Spielfeld | card text says *ins Spiel* / *im Spiel* |
| library | Bibliothek | |
| graveyard | Friedhof | |
| exile | Exil | |
| command zone | Kommandozone | |
| commander | Commander | the format and the card; German printings since 2024 (before: *Kommandeur*) |
| step | Segment | *Versorgungssegment*, *Ziehsegment*, *Angreifer-deklarieren-Segment*, *Blocker-deklarieren-Segment*, *Kampfschadensegment*, *Endsegment*, *Aufräumsegment* |
| phase | Phase | *Hauptphase*, *Kampfphase* |
| turn | Zug | |
| priority | Priorität | |
| spell | Zauberspruch | |
| instant, sorcery | Spontanzauber, Hexerei | |
| permanent | Permanent, Permanents | *das Permanent*; German printings since 2024 (before: *bleibende Karte*) |
| mana value | Manabetrag | not *Manawert* |
| pile (Fact or Fiction) | Haufen | *Stapel* is the stack |
| crew, miracle | Bemannen, Mirakulum | |
| reveal | offen vorzeigen | *aufdecken* is turning a card face up |
| game log | Protokoll | *Log* only as the chat tab's name |
| badge | Abzeichen | *Marke* is a counter |
| handle (`Name#0012`) | Handle | |
| retry | Erneut versuchen | *Erneut* only on a very narrow button |
| verify (a chat key) | verifizieren | as Signal and WhatsApp say; *bestätigen* is confirm |
| safety number | Sicherheitsnummer | |
| key names | Shift, Enter, Leertaste | as printed on German keyboards' help pages: Shift, not *Umschalt* |
| banding | Bündnis | *ein Bündnis bilden*, as printed |
| host (a person), game server | Gastgeber, Spielserver | |
| computer | Rechner | |
| button | Button | |
| deck history | Historie | *Verlauf* is the chat's history |
| report form | Berichtsformular | |
| step (the phase rail's stops) | Schritt | the rail holds phases too; a rules step is still *-segment* |
| a card named in a fixed message | its English name | the message cannot know the printing's language |
| ability | Fähigkeit | *ausgelöste*, *aktivierte*, *Manafähigkeit* |
| tap, untap | tappen, enttappen | |
| scry, mill | Hellsicht, millen | |
| life | Lebenspunkte | |
| opponent | Gegner | |
| replacement effect | Ersatzeffekt | |
| draw (a card) | eine Karte ziehen | distinct from an *Unentschieden* |
| copy (of a card) | Exemplar | distinguish it from copying an effect |
| expedition | Expedition | Tower's run; its equipment is *Ausrüstung* |
| deck list | Deckliste | one word in German |
