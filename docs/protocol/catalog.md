# Card text, printings and pictures

[Documentation](../README.md) › [Protocol](../protocol.md)

**What this is.** The **normative** catalog and image routes.
**For** deck builders, clients and gateway operators.

**In short.** Use the pool for the cards a deck may hold, the catalog for text
and a printing for a particular picture or translation.

## Printings (which art the client draws)

Rules identity and *presentation* identity are two different things, and a
deck may legitimately hold the same card in several printings — three Islands
from three sets, one of them foil. So a card reference on the wire is a pair:

- `card_index` — the rules identity. The engine reads this and nothing else.
- `print_ref` — an index into a per-game print table. **The engine never
  interprets it**; it copies it onto the object at setup and carries it
  through every zone change, so the client is told exactly which of the
  duplicate cards it is looking at.

The table travels in `GameStatic.prints`: `scryfall_id`, `lang` and `finish`
per entry, which is everything the client needs to key the Scryfall CDN. It is
sent **per seat**, and an entry the seat has not earned is `None` — the table
is shared by the whole game and deduplicated per card, so a seat handed all of
it would be handed every decklist at the table. A seat knows its own deck's
printings from the start and earns the rest by seeing the cards; the host tells
it the printings earned, ahead of the view that needs them (`views.md` §"Views as patches (view 90, protocol 42)"). The
hole keeps the index, because the index *is* the `PrintRef`. The path end to
end is

```
DeckEntry { card, print }        (preset, per copy in the deck)
  → CardRef { index, print }     (engine, on the object)
    → CardIdentity { index, print, face }   (view, per seat)
      → GameStatic.prints[print]            (what to actually draw)
```

`baylee-gamehost`'s view tests follow one deck entry along that path,
including through a zone change, because a printing that silently reset to
entry 0 would be invisible in every other test — the game would play
perfectly and show the wrong art.

## Card text (`GET /catalog/text`)

For a signed-in session only, like `/art` and
`GET /catalog/search`: `Authorization: Bearer`, asked before anything else,
and 401 without one. The catalog is Scryfall's data, and Scryfall's terms
say "You may not simply repackage, republish, or proxy Scryfall data"; a
route anyone could call served it to whoever asked. A free account is
enough, a guest's included ("end-users should be able to access card data
anonymously or with free accounts"). A client that is not signed in asks
Scryfall itself (`docs/client.md`), and has the English Oracle compiled in.

```
GET /catalog/text?lang=de&oracle_ids=<uuid>,<uuid>,…   by card
GET /catalog/text?lang=de&ids=<uuid>,<uuid>,…          by printing
```

The first 500 ids are read and the rest are ignored. A malformed id is
dropped, not answered with an error, because one bad cast would cost the
whole batch its text. `lang`
defaults to `en`. Asked with neither list, the gateway answers `[]`. The
answer is a JSON array of `baylee_cardtext::CardTextEntry`, whose field
names are pinned in that crate. It is the one type both ends link:

```json
[{"scryfall_id": "…", "oracle_id": "…", "lang": "de", "layout": "normal",
  "faces": [{"name": "Gedankenstein", "english_name": "Mind Stone",
             "type_line": "Artifact", "mana_cost": "{2}",
             "oracle_text": "{T}: Erzeuge {C}.\n…",
             "printed": "{T}: Erzeuge {C}.\n…"}]}]
```

**Text is a property of the card, not of a printing.** Asked by card, the
gateway answers one entry per card it knows. Its names, type lines and
`faces` come from one printing, the *served* one, so a card face is never
drawn from two. Which printing that is gets decided by
`baylee_cardtext::pick` over all of the card's printings in `lang`, the same
rule a client applies to what Scryfall tells it when there is no gateway:

- a printing that is really translated (not `NULL`, not the Oracle's own
  words);
- preferably one whose every face lines up with the Oracle and none of whose
  placed lines `baylee_cardtext::verify` refuses;
- then one whose every face lines up;
- then the newest;
- then a tie-break that does not depend on row order.

**The client's language first, English last.** Beside the served
printing, `candidates` carries the card's
other printings in `lang`, newest first, each with a text no earlier one
has (a printing that translated nothing is not one), at most
`MAX_CANDIDATES` (6) of them and `MAX_CANDIDATE_BYTES` (4 KiB) of their
text per card, cut a whole printing at a time. Each is
`{"scryfall_id", "layout", "printed": [face, …]}`, `printed` as a face's is.
It is absent when empty: under `en`, and where nothing was translated.

A client draws a row (one Oracle line of one face) from **one printing
where one suffices**: the first of the served printing and then the
candidates in order whose every line of that face aligns and verifies.
Only when no single printing yields every line of the face is each line
taken from the first of them that yields that line. The English Oracle
line is drawn only where none of them does. So a card printed in German
reads German wherever any German printing of it pairs with the line, and a
face that one printing covers is never read from two. The rule is
`baylee_cardtext::localized_lines`; the hover face still shows the served
printing's whole text.

`printed` is that printing's text exactly as Scryfall has it, the input
`baylee_cardtext::align` takes. **It is always the asked language and never
English.** It is `null`:

- under `en`, where the Oracle is drawn and a promo's own wording
  (`TAP: ADD G`) never is;
- on a face that printing left untranslated;
- on every face when no printing of the card translated anything.

In the last case the newest printing in the language still supplies the
name, and without one the newest English printing does, so `lang` is `en`.
`oracle_text` is what to draw for the whole face: `printed`, else the English
Oracle. The English Oracle a row is aligned against is not on the wire. The
client has it compiled in (`baylee_cards::oracle`), and it is the text the
line table was computed from. Aligning against a catalog's copy of it after
an errata would move rows.

A card the catalog lacks is not answered. The client asks Scryfall about
that card (one card at a time, at the pace of its offline door), even while
the gateway answers the rest, and draws the compiled Oracle until then.

**By printing** is kept for clients that predate `oracle_ids`. Each id is
answered with its card's entry under the id that was asked for, so an old
client gets the same choice. That is the one answer in which an entry names
two printings: `scryfall_id` is the one asked for, while `lang`, `layout`
and the faces are the served printing's. A printing the catalog lacks is
omitted. The gateway must not fetch a missing entry on request because
that would make it a proxy.

`oracle_id`, `layout` and `printed` were added with `oracle_ids`, with serde
defaults, and `candidates` the same way. A new client reads an
old gateway's answer, and an old client, which refuses no unknown field,
reads a new one. An old gateway refuses
`oracle_ids` alone with a 400 (it requires `ids`), and a new client takes
that as no answer.

### How long an answer is held

A gateway holds the pool's text in memory, one copy per language: `/pool`'s
whole answer, serialized once, and each pool card's `/catalog/text` entry. A
card outside the pool is read from Postgres on every request. Only the
languages in the catalog's `languages` table are held. Any other `lang` is
answered in English, which is also what the catalog would have picked for
it, so a client cannot make a gateway hold a copy per code it made up.
`/pool`'s `lang` then says `en`.

The copy is keyed on the catalog's data stamp, `catalog_meta.data_version`.
`baylee-catalog ingest` moves it when it starts and again when it finishes,
never per batch. Every request reads the stamp, one primary-key lookup, and
a language held at a different stamp is read again: once, however many
requests arrive together. After the start stamp the gateway may hold a
catalog the ingest has half rewritten, where every card has valid text but
not yet its final pick. The end stamp replaces it.

Anything else that writes `cards` or `card_faces` goes unseen until the
stamp moves: a hand-run `UPDATE`, a restore. Move it by hand or restart
the gateway. By hand means the statement `Catalog::bump_data_version`
runs, because a catalog no ingest has stamped yet has no row to update:

```sql
INSERT INTO catalog_meta (key, value) VALUES ('data_version', '1')
ON CONFLICT (key) DO UPDATE
SET value = (catalog_meta.value::bigint + 1)::text;
```

A row added to `languages` needs the restart.

**Scaling out.** No gateway writes cards into the catalog, so every
writer is one of those above, and every gateway on the same database reads
an ingest on its next request. See `crates/baylee-gateway/src/texts.rs`.

## Pool facts (`GET /pool/facts`)

What a client filters a pool card by beyond its text: what each format says
about it, and the sets and rarities it was printed in. For a signed-in session
only, a guest's included, like `/pool`.

```
GET /pool/facts              the whole table
GET /pool/facts?have=<version>   304 with no body while that is the table
```

```json
{"version": "b768281be93d5f67",
 "formats": ["commander", "modern", "vintage"],
 "sets": [{"code": "m21", "name": "Core Set 2021"},
          {"code": "lea", "name": "Limited Edition Alpha"}],
 "verdicts": ["bnr", "lll"],
 "cards": [[42, 1, 2, 9], [97, 0, 10]]}
```

`baylee_cardtext::PoolFactsBody` is the one type both ends link, pinned there.

- `version` is 16 hex digits of a SHA-256 of the rest of the answer. A hash and
  not the catalog's stamp, because the stamp goes back when a catalog is
  restored and two gateways on two catalogs can hold the same one.
- `formats` are Scryfall's keys, sorted, as the catalog stores them. They follow
  the feed: a new format needs no release of anything. From 0.5.0 on
  `highlander` is among them where `vintage` is: European Highlander, which no
  feed has, with the council's list as this gateway holds it
  (`docs/play/banlists-and-formats.md` §"European Highlander"). A reader without
  that column takes Vintage's verdict and the bans it was built with.
- `sets` are the sets the pool was printed in, newest first.
- `verdicts` are the distinct verdict strings, one letter per format in
  `formats` order: `l` legal, `b` banned, `r` restricted, `n` not legal, `-`
  nothing stored. Each stands for a few dozen cards, which is the point.
- `cards` holds one row per pool card the catalog knows, ascending by registry
  index (a `/pool` row's `index`): `[index, place in verdicts, printing…]`. A
  printing is a place in `sets` times 8 plus a rarity: 0 `common`, 1 `uncommon`,
  2 `rare`, 3 `special`, 4 `mythic`, 5 `bonus`, 7 none stored. Each `(set,
  rarity)` pair is listed once, whatever the languages and reprints behind it.

In the example card 42 is legal in all three formats, rare in `m21` (`0 × 8 +
2`) and uncommon in `lea` (`1 × 8 + 1`); card 97 is banned in Commander, not
legal in Modern, restricted in Vintage, and rare in `lea`.

**A card the table lacks has no row**, and that is not a card with no verdicts:
a client answers nothing about it, a term and its negation alike. A card with
printings and no stored verdict has a row of `-`.

Without a filled catalog, or while the catalog cannot be read, the answer is
`200` with an empty table (`version` empty, every list empty), for the reason
`/pool` serves the registry alone. A client takes that as having no table and
says these filters are not available. An older gateway answers `404`, which a
client takes the same way. An empty table is no reason to keep a deck out of
the ranked queue (`ranked.md` §"Checking a deck before the queue"). A table
that is filled while the gateway runs is served with the next question,
without a restart.

The table is built once per catalog stamp and kept as its bytes, read again as
§"How long an answer is held" describes; it does not depend on the language.
`crates/baylee-gateway/src/poolfacts.rs` has the mechanism. A verdict is a
card's, merged over its printings (`docs/play/banlists-and-formats.md`). What
the table leaves out of a printing is deliberate: [the Scryfall
rules](../legal/images.md).

`PROTOCOL_VERSION` does not move: this is a new HTTP route, and an older client
never asks it.

## Card art (`GET /art/…`)

The gateway mirrors printing images on disk, and the route is a **mirror of
Scryfall's own path shape** so a client swaps one base URL and changes nothing
else:

`GET /art/{size}/{face}/{a}/{b}/{scryfall_id}.jpg`

- `size` is `small`, `normal` or `art_crop`.
- `face` is `front`, `back` or `backs`.
- `a` and `b` are the first two characters of the id.

`a` and `b` are redundant — they are derivable from the id — and are
**checked** rather than ignored, so one printing cannot end up cached under two
names. Anything else is a 404 before a request leaves for the origin.

`backs` is the one value in the middle that is not a face, and it is there
because the route has a segment there and a card **back** has no face. It is
the *shelf* Scryfall keeps backs on — a separate host, `backs.scryfall.io`,
addressed by size and id with nothing between them — so the mirror translates
`/art/normal/backs/0/a/{id}.jpg` into `https://backs.scryfall.io/normal/0/a/{id}.jpg`
and caches it beside the printings. Note that `back` and `backs` are different
things and both are real: `back` is the second side of a double-faced
*printing* and comes off the ordinary shelf. The client's half is
`baylee_client_core::images::back_url_at` and `BACKS_SEGMENT`; when it talks to
the CDN directly it uses Scryfall's own shape and skips the segment entirely.

This is the contract between `baylee_client_core::images::image_url`, which
builds these URLs, and `baylee-gateway`'s `art.rs`, which answers them. The two
crates cannot see each other — the gateway has no client dependency, and it
must not gain one — so **each side tests the shape against this section**
rather than against a shared constant.

Four properties are load-bearing:

- **It serves this gateway's players and nobody else.** Scryfall
  welcomes a cache for one's own players and forbids republishing or proxying
  its data, and an open route in Scryfall's own path shape was a public mirror
  in all but name. So `/art` wants the same `Authorization: Bearer` session as
  every other route that serves a player (a guest session counts,
  too), and asks for it before it reads the path: without one the
  answer is 401 and nothing leaves for the origin. The client sends the
  session **to this route only**, never to `cards.scryfall.io` or
  `backs.scryfall.io` (`crates/baylee-client-table/src/artreader.rs`, pinned by a
  test there), and never in a query string, where it would land in logs.
  **A browser does not use the mirror at all:** bevy's web asset reader
  cannot send a header, so a wasm build's art base is Scryfall's CDN at
  compile time (`baylee_client_core::images::art_base`), which has no rate
  limit for images, and the browser's cache covers the repeats.
- **It is a cache keyed by an id, never a proxy.** The only thing a caller may
  name is a printing id; the origin URL is rebuilt from the fixed shape above,
  so there is nothing to point at another host with.
- **One rate limiter for the whole gateway**, not one per game: ten requests a
  second by our own courtesy ([the Scryfall rules](../legal/images.md): Scryfall's image hosts have no
  limit), and four tables starting at once must not leave at four times that. Inside it each account has a share of its own,
  300 trips to the origin a minute (half the gateway's), so one player cannot
  spend all of it; what the mirror already holds costs nothing, and a spent
  share answers 429. Per account and not per session, since a session is one
  sign-in away.
- **`Cache-Control: private` for a year, and `Access-Control-Allow-Origin:
  *`.** A printing's art never changes, because the id *is* the version, so a
  client may keep it for good; `private`, because a proxy or CDN on the way
  would otherwise hand one player's copy to anyone who asks. `*` is what every
  route here answers: the session rides in a header, never in a cookie, and
  no `Allow-Credentials` is ever sent beside it.

### What a client's disk cache makes of this

A desktop client's background fill never asks this route: it goes straight to
Scryfall's image hosts (`docs/client.md`, "The cache fills itself"). A client
files a picture by its path below the base, so the mirror's path shape above is
also what lets a draw from here find the copy the fill brought from Scryfall,
and `images::art_path` is where the back's two shapes are made one.

### Warming a table

When a game is created the gateway walks the preset's whole print table and
fetches it in the background. This is the one thing only the gateway may do: it
builds the `GamePreset`, so it legitimately knows every deck at the table,
while a *seat* knows its own printings and earns the rest by seeing the cards
(see "Printings" above). Warming in a client would therefore hand a player
their opponent's decklist. Warming here hands nobody anything — a client still
learns a printing only when the rules let it, and only then asks for the
picture, which is by then already local.

`BAYLEE_ART_PATH` names the directory and `off` disables the mirror entirely,
which is a real mode and not a degraded one: a gateway behind a CDN has no use
for a second copy, and the test suite must never reach the network. With the
mirror off, `/art` answers 404 and a client falls back to fetching from
Scryfall itself.

## The builder's pool and printings

`/pool` is the deck builder's card list. It answers a signed-in session
only, as `/pool/facts`, `/printings`, `/catalog/text` and `/art` do: its rows carry
the catalog's text and names, which are Scryfall's data, and one rule for
every route that answers such data is simpler than an exception. A guest's
session is enough. The client fetches it once a session and forgets it at
sign-out; offline play builds from its own registry and asks nobody.
Each row carries the registry `index` (the rules identity a saved deck line
resolves to), the printed characteristics, and `coverage`
(`implemented` / `generated` / `partial` / `unimplemented`) with the author's
`note`. The first two are played in full; the other two are in no game, and a
builder that offered one as though it played would be lying. `name`,
`type_line` and `oracle_text` come from the catalog when the gateway has one,
in the language `lang` asks for, falling back field by field to English;
`english_name` never does, because that is what a deck row is written with.
`has_text` says whether rules text was available at all. The pool is sent
whole and filtered in the client; `total` counts its rows and `pool_hash`
names the build's playable cards.

**The pool holds every real card, not only the playable ones** (from 0.6.1).
A card this build has no script for is a row like any other, with its type,
cost, colours, text and picture from `crates/cards/data/unbuilt.tsv`
(`baylee_cards::unbuilt`), and says `coverage: "unimplemented"`. To a client
from before 0.6.1 that is a stub: it hides them from a search, and keeps them
in a deck. `never` is added when the card will not come: `dexterity`,
`subgame`, `unset` (a card from a set that is not for sanctioned play) or
`digital` (never printed on paper). Cards played for ante are in no row
anywhere. Left out are also cards no deck holds (planes, schemes, vanguards,
conspiracies, attractions) and the rebalanced doubles `A-…` of a card.

`keeps_unplayable: true` says that `POST /decks` takes a deck with such cards
(`docs/play/deck-format.md` §"Cards nobody can play yet"). A gateway from
before 0.6.1 does not say it and refuses the deck. A newer client then shows
the missing cards from its own table, keeps them in the editor, and tells the
player this server cannot store them, instead of losing them.

A row whose card's printed mana abilities name some kind of mana carries
`produces`, those kinds as `WUBRGC` letters in that order (WG-4,
`baylee_cards::produces`): `"G"` for a Forest, `"WU"` for a land with the
Plains and Island types, `"C"` for a Sol Ring. It is what the words say,
whatever the ability costs or does beside the mana, and what only a game
can answer (a Command Tower's commanders, a chosen colour) is left out
rather than guessed. Absent for every other card.

Each row also carries `oracle_id` and `alt_names`: the card's other names in
the served language and English, and, for a card with two faces, its whole
`A // B` spelling. That is what lets the builder show **one row per card** and
still find it when a player types the name on the card in their hand:
searching printings instead would list the same card once per set it appeared
in, which is the wrong answer to "do I own this". A search matches the
client's language and English and no other, so a name in any other language
goes to `foreign_names`, which a pasted deck line is read against and no search
is. Both are omitted when empty.

A row whose card has printings under a **flavor name** — Scryfall's
`flavor_name`, the in-world name a Universes Beyond or Secret Lair print
carries instead of the card's own (TLE 61 is Valakut, the Molten Pinnacle,
printed as "Volcano of Roku's Island") — carries it in `flavor_names`, and one
that another card prints too in `shared_flavor_names`. Both come from the
catalog (`Catalog::flavor_names`), are omitted when empty, and are only a way
*in*: a search finds the card by either, a pasted deck line resolves to it
through `flavor_names` alone and only after every real name has been asked,
and the row keeps its Oracle name and the registry's own printing; a line
typed by flavor name takes the card's own name and does not carry the flavor
print (its set, number and id are dropped). A flavor name
that folds (`catalog_norm`) to any card's Oracle name is no alias and is not
sent, so an alias never shadows a real name; sharing is decided over the
whole catalog, because the other card may be one the pool lacks. A gateway
with no catalog, and an offline client, have none.

The whole spelling is there **without a catalog**, because it comes off the
registry rather than out of an ingest — the same reason `POST /decks` takes
that spelling either way, and the two had drifted apart: the route accepted
`Agadeem's Awakening // Agadeem, the Undercrypt` while the search box could
not find it, which only shows up when somebody uses both halves. One string
also answers the **back** face, because the builder's search is a substring
match: a player who knows that card as the land it becomes types "Agadeem,
the Undercrypt" and finds it, and nothing has to carry that name separately.
A search may do this where a deck row may not — a row has to *resolve* to one
card, so `Demonic Tutor` stays Demonic Tutor there
(`docs/cards/card-identity.md`), while a search *offers*, and showing every
card that prints a name is what a search is for.

Two more flags say what is on a card's **sides**, and they are two because
they are two questions. `has_back_image` is whether Scryfall serves a second
picture for the printing this pool pinned — what the preview and the hover
overlay need, because the URL they would otherwise build answers 404.
`double_faced` is CR 712.1, "a Magic card face on one side and either a Magic
card face or half of an oversized card face on the other. (It does not have a
Magic card back.)", in three kinds: nonmodal, modal and meld. That is what the
builder's `is:dfc` filter means, and it is a claim about the printed card
rather than about what a client can draw. Both are omitted when false.

They differ by the **meld** cards, which are double-faced and have no back
image, because Scryfall keeps a meld back as a card of its own rather than as
a face — 110 against 108 in this pool. One field answered both until it was
found to be neither: it was `def.faces.len() > 1`, a count of what the build
compiled, and it said yes to nine Adventures and two Splits, which print both
halves on one piece of card. Read off the printing's `image_uris` now, and not
off the layout, because an Adventure *can* be printed double-faced and the
layout would then be wrong in the other direction.

`GET /printings?card=<registry index>` is the other half of that trade: the
list stays short by naming cards, and a player who wants a particular piece of
cardboard asks for it. The answer is every printing of that card the catalog
knows — set, collector number, language, rarity, artist, frame effects, and
`finishes`, which is the list `docs/play/deck-format.md`'s `*F*` / `*E*` may
name. Newest set first.

Without a catalog it is **not** an error: the answer carries the one printing
codegen recorded, in English, plain, and `from_catalog:false`. A picker that
had to handle a `503` here would need a second code path for every gateway
without a database; one that always gets at least one printing does not, and
the deck row it writes is the same row either way. A card this build cannot
play answers like any other. A number that is no card a deck may hold is a
`404`.
