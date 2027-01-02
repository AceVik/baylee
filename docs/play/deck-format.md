# Importing and exporting decks

[Documentation](../README.md) › Decks

**What this is.** The deck file and link formats Baylee reads and writes.
**For** developers adding an importer, exporter or deck source.

**In short.** A document contains sections of card rows. The client handles
the document format. The deck builder and gateway use the same
[row parser](../../crates/baylee-core/src/deckrow.rs).

The client passes documents to [the format library](../../crates/baylee-deckio/src/lib.rs)
through `baylee-client-core/src/deckbuilder/transfer.rs`. The dialogs live
in `baylee-client/src/buildui/transfer.rs`.

`baylee-deckio` is pure: it links `baylee-core`, `serde`, `serde_json`,
`serde-saphyr` and `thiserror`, builds for `wasm32-unknown-unknown`, knows no
renderer and opens no connection. The client supplies pasted, dropped or
explicitly downloaded text. It receives a string for the player to copy
or save. **The gateway never sees a document and never fetches a third party on
a caller's behalf** (`docs/privacy.md`; #270 by analogy): the deck the player
then saves is an ordinary `POST /decks` of rows.

## The row

```
1 Lightning Bolt
1 Lightning Bolt (M11) 149 [de] *F* scryfall=e3285e6a-8c1d-4c9f-9a3f-2f0a4d2f0a4d
```

- `(SET) number` = set code + collector number; `[xx]` = language;
  `scryfall=` = printing UUID; `# …` = a note (at most 500 characters).
- Finish markers: `*F*` foil, `*E*` etched, `*H*` holographic, `*G*` glitter,
  `*S*` galaxy, `*N*` non-foil.
- A count is 1 to 1,000,000.

Everything after the name is optional and the groups narrow independently: a
row may say only "the German one", only "foil", or nothing at all. **A row
that names nothing is the old form** — `4 Lightning Bolt` — and still means
what it always meant, which is why every deck saved before printings existed
loads unchanged.

The groups may come in any order, because none of them can be mistaken for
another and insisting on an order would only make hand-written lists fail.
Two rules keep a card name from being eaten:

- a bare number is a collector number **only** when a set code stands in front
  of it, so `1 Borrowing 100,000 Arrows` keeps its arrows;
- a parenthesis is a set code only when it holds three to five alphanumerics,
  so `Erase (Not the Urza's Legacy One)` keeps its parenthetical.

Writing is the inverse of reading: `Display` on a row produces a string that
parses back to the same row, and the default finish is not written, so a row
that said `*N*` comes back plain and means the same thing.

## Cards nobody can play yet

A row may name any real card, also one this build cannot play. The deck is
read, saved, exported and shared like any other. Three kinds of name are told
apart:

| Name | In a deck | At a table |
|---|---|---|
| a card played in full | yes | yes |
| a card with no script, or only part of one | yes, marked red | no: the refusal names the deck and every such card |
| no card at all, or one no deck may hold (ante, planes, schemes) | no: the row is listed for correction | no |

What a card is may change with an update, and what is stored does not: the row
keeps the English name, and the same name means the playable card from the day
it is written. Every door to a game asks again
(`baylee_cards::decks::unplayable`), so a deck cannot pass one check and fail
the next. The names and facts of the cards with no script are in
[the table of cards with no file](../cards/card-identity.md#cards-with-no-file).

Cards that lie in decks are written first, and the client says so once on a
screen wherever a player meets such a card: on its hover and large card, in the
report of an import, on the deck's page and where the deck is turned away. It
says nothing of the kind of a card that stays out. Which cards those are, the
gateway counts from the decks it stores and from what the clients say of the
encrypted ones ([wanted cards](../protocol/orders.md#wanted-cards)).

## One document, four formats

Every format reads into, and writes from, one `Document`:

| Field | Meaning |
|---|---|
| `version` | `1` (`baylee_deckio::VERSION`); a reader refuses any other |
| `name`, `format` | the deck's name and format, both optional |
| `cards[]` | one entry per row: `zone` (`main`, `side`, `commander`, `maybe`; default `main`), `count`, `name`, `set`, `collector_number`, `lang`, `finish`, `scryfall_id`, `note` |

A commander is one entry in `zone: commander`; the stored deck (rows plus a
list of commander names) keeps its commander among the main rows, and
`Document::stored` / `Document::from_stored` translate between the two, so a
commander is neither lost nor counted twice. Every card entry must survive a
round trip through the row grammar, or the document is refused and the
refusal names the entry.

| Format | Key | File | Lossless | Reads | Writes |
|---|---|---|---|---|---|
| Baylee text | `baylee` | `.txt` | no | the row grammar with zone prefixes and `# name:` / `# format:` headers | the same, starting `# baylee deck export v1` |
| JSON | `json` | `.json` | **yes** | the document above | the document above, pretty, nulls written |
| YAML | `yaml` | `.yaml` | **yes** | the document above | the document above |
| Moxfield text | `moxfield` | `.txt` | no | Moxfield's text export (below) | text Moxfield's importer reads |

### Baylee text

```
# baylee deck export v1
# name: Aminatou's Blink
# format: commander
CMD: 1 Aminatou, the Fateshifter (C18) 37
1 Lightning Bolt (M11) 149 [de] *F*
SB: 1 Karakas (EMA) 240 [de]
MB: 1 Brainstorm
```

Prefixes: none = main, `SB:` sideboard, `CMD:` commander, `MB:` maybeboard. The text reader also takes section headers
(`Deck`, `Sideboard`, `Commander`, `Maybeboard`, …; any case, a trailing `:`
or a leading `//`), `4x` counts, Arena's `About` / `Name …` lines, and blank
lines; a line it cannot read is skipped and listed in the report, never
silently dropped.

What it cannot write: a collector number without a set code (the grammar
reads a bare number as part of the name). Everything else is in the row.

### JSON

```json
{
  "version": 1,
  "name": "Aminatou's Blink",
  "format": "commander",
  "cards": [
    { "zone": "commander", "count": 1, "name": "Aminatou, the Fateshifter",
      "set": "C18", "collector_number": "37", "lang": null, "finish": null,
      "scryfall_id": null, "note": null },
    { "zone": "main", "count": 1, "name": "Lightning Bolt", "set": "M11",
      "collector_number": "149", "lang": "de", "finish": "foil",
      "scryfall_id": "e3285e6a-8c1d-4c9f-9a3f-2f0a4d2f0a4d", "note": null }
  ]
}
```

### YAML

The same document (a missing key takes its default; the writer writes every
key, `null` included):

```yaml
version: 1
name: Aminatou's Blink
cards:
- zone: commander
  count: 1
  name: Aminatou, the Fateshifter
  set: C18
  collector_number: '37'
- count: 1
  name: Lightning Bolt
  finish: foil
```

The YAML parser is `serde-saphyr` (maintained, pure Rust; `serde_yaml` is
archived and `serde_yml` carries RUSTSEC-2025-0068). Its default budget
refuses alias bombs.

### Finishes in JSON and YAML

The wire words are `baylee_deckio`'s own, so the files do not change if
`baylee_core::preset::Finish` is renamed; case is ignored on reading.

| `Finish` | Word | Text marker |
|---|---|---|
| `Normal` | `nonfoil` | `*N*` (not written) |
| `Foil` | `foil` | `*F*` |
| `Etched` | `etched` | `*E*` |
| `Holographic` | `holographic` | `*H*` |
| `Glitter` | `glitter` | `*G*` |
| `Galaxy` | `galaxy` | `*S*` |

`null` (or a missing key) means the row names no finish. `nonfoil` is read as
the same thing, because the row grammar does not write the default.

## Moxfield

Moxfield has no public API and stands behind bot protection, so Baylee never
fetches `moxfield.com`: no proxy, no borrowed user agent, not from the client
and not from the gateway. Moxfield support is its **text export**, read and
written. A test reads a real export (`crates/baylee-deckio/tests/fixtures/`:
129 rows, a `SIDEBOARD:` split, double-faced names, `*F*`, collector numbers
such as `196p`, `DDR-7` and `250`).

```
1 Archangel Avacyn / Avacyn, the Purifier (SOI) 5
1 Sol Ring (40K) 245 *F*

SIDEBOARD:
1 Pyroblast (ICE) 213
```

- **Double-faced names**: Moxfield writes `A / B`; Baylee's (and Scryfall's)
  whole name is `A // B`. A lone ` / ` in a name is read as ` // `, and the
  writer turns ` // ` back into ` / `. The builder resolves a whole name
  through the pool's `alt_names`, and writes the whole name for every
  double-faced card.
- **Zones**: the reader follows `SIDEBOARD:`, `COMMANDER:` and `MAYBEBOARD:`
  headers (and the other text headers above). The writer puts commanders in a
  `COMMANDER:` block first, then a blank line, then the main deck, then
  `SIDEBOARD:`. Moxfield's own export has no commander block in the sample we
  hold; that its importer reads one is **unverified**.
- **What Moxfield text cannot hold, and the export therefore leaves out and
  says so**: the deck's name, languages, Scryfall ids, notes, the maybeboard,
  a collector number without a set, and the finishes Moxfield has no marker
  for (holographic, glitter, galaxy: written as plain rows). An export never
  claims a finish it did not write; `Written::losses` lists every kind with
  its row count, and the dialog shows it.

### A pasted link

A Moxfield deck link (`https://moxfield.com/decks/<id>`, with or without the
scheme or `www.`) is recognised and answered with an instruction, in the
player's language (`Phrase::ImportMoxfieldLink`): open the deck on Moxfield →
*More* → *Export* → *Copy for Moxfield*, and paste that.

The desktop client also accepts **public GitHub text files**. Paste
`https://github.com/owner/repository/blob/main/decks/list.txt` or the
equivalent raw.githubusercontent.com link. Choose **Load file** to read
the public export. A single branch name or commit is supported, with
ASCII path components and no credentials, query, port or fragment.
The source builds a fresh GitHub Contents API URL. One bounded GET goes
directly to that endpoint. Redirects and proxies are disabled. The client
rejects HTML (including embedded tags and comments), embedded URLs,
unsafe control characters, invalid UTF-8 and
responses over 256 KiB. A valid file enters the normal paste flow. The
player can review it locally, request an AI reading or dismiss the dialog.
Changing or closing the import invalidates the response.

Any other `http(s)`
link is answered with "Baylee cannot read decks from <host>. Export the deck
there as a text list and paste the list here", and never fetched.

The recogniser is a registry (`baylee_deckio::source`): a `Source` looks at a
link and answers either `Answer::Instruction(…)` (what the player must do) or
`Answer::Fetch(FetchPlan)` (an allowlisted endpoint). Only a source can
construct a plan. The gateway takes no part in either.

## Detection

`baylee_deckio::import` answers a pasted text in this order:

1. over 256 KiB: refused;
2. a known deck link: its source's answer;
3. any other `http(s)://` link: refused, not fetched;
4. each format *sniffs* the text (`No`, `Plain`, `Likely`, `Certain`) and the
   highest wins, ties going to the earlier of JSON, YAML, Baylee text,
   Moxfield text. JSON is certain on a leading `{`; YAML on `---` or a first
   line of `version:`; Baylee text on its magic line, likely with zone
   prefixes; Moxfield text likely on a header, `4x` counts or ` / ` names. A
   plain list is Baylee text, which reads Moxfield's plain rows the same way.

The dialog says which format it read the text as before anything is taken.

## Limits

| Limit | Value |
|---|---|
| Pasted or read text | 256 KiB (`MAX_DOCUMENT_BYTES`) |
| Rows (entries) | 1,000 (`MAX_ROWS`) |
| A card or deck name | 200 characters, no control characters |
| A count | 1,000,000 (`deckrow::MAX_COUNT`) |
| A note | 500 characters (`deckrow::MAX_NOTE`) |

The text readers stop at the first row past the limit rather than build a
longer list first; every reader's document is then refused over it.

## Import into the builder

A text reaches the import dialog from the clipboard (the Paste button or
`Ctrl/Cmd+V`), as a file chosen in the system's dialog (*Choose file…*, on a
desktop and in the browser) or, on a desktop, as a file dropped on the window
while the dialog is open (`filepick::read` for both: whatever the file is called, never
more than one byte past the document limit is read, and a file too large is
refused in the words of a paste too large; a file that holds a zero byte is no
text and is said to be none, `Stage::NotText`). Pasting never starts a fetch.

The text readers also recognize trailing `[Foil]`, `(Foil)`, `[Etched]`
and `(Etched)` markers before notes. A bare card name such as Foil stays
a name. An AI reading may be discarded to return to the original text
without another download. Editing rows prevents a pending AI result from
replacing those changes.

**A read deck is reviewed before it is taken** (owner, 4.12.2026;
`client-core::deckbuilder::transfer::review`, drawn by
`buildui/transfer/import.rs`). The rows stand in the dialog under the
headings of their lists, as the builder's own rows with the builder's own
card preview, and the player may still change them:

- a row's count (`− n +`), its list (main deck, sideboard; a maybeboard row
  can be moved into the deck), the commander (the crown, on a card that may
  lead), and `×`, which removes the row;
- **a name the pool does not know** is marked, never dropped silently. Where
  a pool card's name is one or two letters away (case, accents and a curly
  apostrophe ignored) the row offers it, "Did you mean …?", and one press
  takes it; the row's magnifier opens the search to answer the name with any
  other card. The count, the list and the note stay; the printing does not,
  because it was another card's;
- the search box is the builder's own query language over the pool; outside
  a replacement a found card is added to the list (the main deck, or the
  sideboard), onto the row that already holds it there;
- three filters (all rows, unknown names, placeholders), the text as it was
  pasted, the deck's name, and Reset, which puts the list back as it was
  read.

With a deck in the builder the player chooses between **a new deck** (the
default: the import replaces the deck in the builder with a new, unsaved
deck, and a saved deck stays as it is) and **adding the rows to the deck in
the builder** (`Review::merge`: its name, format and commander stay, and a
commander the file names leads only a deck that has none).

Taking the import asks first when it would lose something
(`Review::asking`): names the pool still does not know are **left out** of
the deck, and unsaved changes in the builder are replaced by a new deck.
The report then lists the names left out, so nothing is dropped unseen and
the deck that arrives is saveable. Before the pool has arrived no name is
known to be unknown: the rows wait, and the names resolve when it does.

Each row is held as written — printing, language, finish and note — and
resolved against the pool through the builder's one path (`hold_rows` →
`resolve_pending`), the same one a loaded deck takes. A name matches a pool
card's English name, any of its `alt_names` (localised names and Scryfall's
whole double-faced name) or `foreign_names`, then its English name ignoring
case, and last a **flavor name** (`flavor_names`: the in-world name a
Universes Beyond or Secret Lair print carries, `1 Volcano of Roku's Island
(TLE) 61` is Valakut, the Molten Pinnacle), exactly or ignoring case. A row
read through a flavor name takes the card's English name and drops the set,
number and id it gave, which name the flavor print, so the builder shows the
card's own name and printing; the report adds "Read as a flavor name:
Volcano of Roku's Island → Valakut, the Molten Pinnacle". A flavor name more
than one card prints (`shared_flavor_names`, or two rows carrying it) names
neither: it is left out like an unknown name and listed apart, "Left out, a
flavor name of more than one card". The report
lists rows and copies read, lines skipped, names left out, rows that named
no printing (the default printing) or no language (the account's), a
maybeboard the builder does not keep, and a commander that is not a legal
leader.

Which printing a game then shows is `baylee_cards::decks::DeckCard::chosen`:
the row's Scryfall id, language and finish, each falling back to the
registry's reference printing. A set and collector number without an id are
kept in the row and shown by the builder, but not yet resolved to an id when
the deck is stored — the chain below is still the design target for that
step.

### Resolution chain (design target)

`scryfall=` → set+number → exact name → fuzzy name → user's default print
preference → newest printing; language defaults to account setting.
Unknown/missing fields never fail the import; they resolve to defaults and
are listed in the import report.
