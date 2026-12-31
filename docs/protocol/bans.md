# Which decks a table accepts

[Documentation](../README.md) › [Protocol](../protocol.md)

**What this is.** The **normative** format and ban list contract.
**For** deck builders and table hosts.

**In short.** A list belongs to a format. Check the submitted deck
against the format the table chose for it.

## Ban lists

What a table holds a deck to (`docs/play/banlists-and-formats.md`). All of it
is for a signed-in session, a guest's included, and it is new routes and
additive fields: `PROTOCOL_VERSION` and `VIEW_VERSION` do not move.

```
GET    /banlists                   the official lists and the caller's own
POST   /banlists                   {name, format, copy_of?, entries?}: a new list
GET    /banlists/{id}              a list and every card on it
PUT    /banlists/{id}              {name?, format?, entries?}: all of it or none
DELETE /banlists/{id}              204
POST   /lobby/games/{id}/list      {rules} or {list_id?, format?}: the host picks
GET    /lobby/games/{id}/list      the table's list (`?format=` of several), for those at the table
```

```json
{"id": "019…", "name": "Kitchen table", "format": "commander", "builtin": false,
 "mine": true, "version": 4, "updated_at": 1793810327, "cards": 1,
 "entries": [{"oracle_id": "…", "status": "banned_as_commander",
              "index": 229, "name": "Sol Ring"}]}
```

`status` is `banned`, `restricted` (one copy) or `banned_as_commander`. A list
keys on the oracle id; `index` is `null` for a card this build has no definition
for, and such a card stays on the list. `baylee_cardtext::{ListBody, ListRow,
ListEntry}` are the shapes both ends link.

A row of `GET /banlists` also carries `indices`, the registry index of each of its
cards this pool holds, sorted, so a client can answer `list:` for every list it may
read from that one answer; a list with none leaves the key out.

**An official list** (`builtin`) is one row per format the feed names, brought in
step with `card_legalities` when the catalog's stamp moves: the pool's cards it bans
or restricts, read by whoever asks, written by nobody. `PUT` answers `403`,
and `DELETE` `404`, because it is nobody's. European Highlander's (`highlander`)
follows its council instead of the feed: the pool's cards the council bans, and
those of the categories it bans. Without a catalog it is the only one.

**An own list** is its owner's alone. A list that is not the caller's and one that
does not exist answer alike, `404 no such list`, on every route, so an id proves
nothing. Nothing on any route says whose a list is; `mine` is "is it yours".
`copy_of` takes an official list or one of the caller's own, and a copy stands on
its own after that. A list holds at most 2000 cards and an account 50 lists; a
name is 1 to 60 characters; a format reads as a key (`freeform` for none).

`version` counts up with the cards and the format, not with a rename, and an
ingest that changes nothing moves nothing.

**A table.** `POST …/list` is the host's. It says which formats the table admits,
whose bans hold for each, and whether they must be kept:

```json
{"rules": {"formats": [{"format": "modern"},
                       {"format": "commander", "bans": "list", "list_id": "019…"},
                       {"format": "pauper", "bans": "none"}],
           "bans": "format", "strict": false}}
```

- `formats`: at most 8, each once. None leaves the table to its setup, as it always
  was: every deck to the format of the host's deck, or at a `mixed` table each to its
  own.
- `bans` (`baylee_cardtext::BansFrom`): `format`, the format's own; `none`, only its
  size and card pool; `list`, what `list_id` says in the place of the format's bans.
  It stands for every format without a `bans` of its own. A format's own list is for
  that format or for `freeform`; the one for all may be any.
- `strict`: a deck that breaks them is turned away. Off, its chair warns and the game
  starts all the same.
- A list is one the host may read, or one the table already has: a room handed on
  with its first host's list stays as it is when the next one changes the rest.

`{list_id?, format?}` is the same from a client before 0.5.0, and never sent beside
`rules` (`400`): a list is one format, strict (absent, the format is the list's; it
must be the list's unless that is `freeform`), a format alone only warns, and neither
takes it all away. A change of any kind takes back every chair's ready. The listing
says, on every row:

```json
"rules": {"format": null, "list": null,
          "terms": {"formats": [{"format": "modern"},
                                {"format": "commander", "bans": "list",
                                 "list": {"builtin": false}}],
                    "bans": "format", "strict": false}}
```

`terms` (`baylee_cardtext::TableTerms`) is all of it; an absent field is left out. A
gateway before 0.5.0 has no `terms` and takes no `rules`: it passes over the field
and takes the table's list away, so a client that finds no `terms` on a row sends the
two old fields. `format` and `list` stay for the clients that read only those:
`format` is the one format admitted and `list`
(`{"builtin": false, "name": null, "version": null, "frozen": false}`) the one list
every deck must keep to. At a table they cannot describe (several formats, a list
that only warns) they are `null`, which such a client reads as a table that takes
every deck, and the gateway tells it at the door where that is not so.

### Choosing a format and checking the deck

**Which format a deck is held to.** The one its player gave it, where the table admits
it; any other deck to the first admitted format whose sizes it has (cards, sideboard,
a commander or none), in the host's order. Its cards and the host's lists decide
nothing here: a deck that moved to another format as a list is edited would tell the
host what is in it. Two-Headed Giant reads every deck as Commander with sixty life and
a Commander deck as `freeform` with thirty.

Anyone who can see the table sees that it has a list and whether it is official,
because deciding to sit down means knowing that. What an own list is called, its
`version` and its cards are for those at the table (`GET …/list`, a `403` for
anyone else); its `id` is for the host alone, to send it again. A room holds its own copy, read again before every check while it
waits: its owner editing the list reaches a waiting room, and deleting the list
or the account leaves the room the copy it last read.

**The check** is `baylee_cards::formats::validate`, against the list and the
format, the gateway's own and the one that counts. It stands at every door a deck
comes through: `POST …/join` (after the password, so a locked room says nothing to
a stranger), `POST …/seats/{seat}`, a seat bridge's own deck as it redeems its chair,
`POST …/ready` and the start. Only a `strict` table turns a deck away there.
Missing catalog verdicts and an unknown shape do not refuse a casual seat.

**Casual format warnings.** A claimed participant in a waiting room can see
`seats[].deck_warning` in the HTTP and socket listings. A clean check omits
the field. The gateway checks the format the deck is held to (above). A
freeform host deck leaves that choice to the other seats. Two-Headed Giant
supplies its variant's additional checks.

```json
{"deck_warning":{"format":"standard","problems":[{"kind":"too_many_copies","card":229,"have":5,"limit":4}],"unchecked":false}}
```

The gateway resolves deck rows and retains the report with the chair.
It checks again on deck selection, room format changes and readiness.
`problems` names only violations, including those in the sideboard and
command zone. `unchecked` signals incomplete catalog or shape coverage
without sending any unchecked card identities. When the entire format
column is unavailable, the response also sets `catalog_missing: true`.
With Emperor's official range, `emperor: true` means a card in the deck,
command zone or sideboard prevents the start. The warning names no card
and applies even when the room allows format violations.

Under a list its host wrote, the public warning holds a deck to the format's
size and pool alone: that list stands in for the format's bans, and what it
says of a deck goes to the deck's player only. Participants see the offending cards in the deck's declared
format or one the player confirmed by selecting a deck or saying ready.
After a host changes formats, the owner immediately sees the new card
details. Other participants see size and leader counts, plus the reasons
in `hidden` once per category. Its possible values are `banned`, `restricted`,
`not_legal`, `too_many_copies`, `outside_identity`, `leader` and `room_list`.
The array is omitted when empty. A private house list can only add
`room_list` to other participants' warnings, regardless of which cards or
how many it affects. `off_list` is `true` only where the table is `strict`
and would turn the chair's deck away.
Observers, unclaimed rematch reservations and running games receive none.

A deck turned away is a `409` that says why, to the player whose deck it is:

```json
{"error": "the deck “Ringed” does not keep to the list “No rings”: Sol Ring",
 "refused": {"list": "No rings", "format": "commander",
             "problems": [{"kind": "list_banned", "card": 229},
                          {"kind": "wrong_size", "have": 60, "need": 100}]}}
```

`kind` is one of `baylee_cardtext::Problem`'s, and the client words it; `error` is
for one that cannot. A seated deck the list later rejects stays in its chair and is
refused at its next ready. At the start a deck that no longer passes loses its
chair's ready and the `409` names the seat and never the cards: the host does not
read another player's deck. A table that only warns starts.

**Frozen.** `POST …/start` writes the version the decks passed onto the game, and
nothing reads its lists for it again: an edit, a deletion or an ingest cannot reach
a running game, whose row says `"frozen": true` and whose `GET …/list` answers that
version. A rematch is a new game and reads the list afresh.

**A deck is never refused for being illegal.** `POST /decks` and `PUT /decks/{id}`
ask only what a game could not be built from: a line that does not read, a card
this pool lacks, 250 cards a list. Copies and who may lead are the format's
questions, and `GET /decks` says how each deck stands in its own format now, so one
that became illegal later is told:

```json
"legality": {"standing": "illegal", "problems": [{"kind": "banned", "card": 229}]}
```

`standing` is `legal`, `illegal` or `unknown` (no catalog, or a format whose shape
this build does not know). A deck of `freeform` has nothing to keep to.

## The formats' lists and their changes (`GET /bans`)

What each paper format takes, bans, restricts or has on trial today, and what
changed since this gateway began to watch. It is for the client's "Ban lists"
page, for the website and for the runner that asks before each game whether a
language model's deck still stands. It needs **no session**, writes nothing and
holds nothing about a person. New with 0.5.0; a gateway before it answers `404`.

```
GET /bans                        everything, about 60 kB
If-None-Match: "<version>"       304 with no body while nothing changed
```

```json
{"version": "b768281be93d5f67",
 "formats": [
   {"key": "highlander", "name": "European Highlander",
    "version": "03d1c8a94e77b2f0",
    "rule": "Cards from every paper set, one copy each except basic lands.",
    "deck": {"cards": 100, "exact": false, "copies": 1, "sideboard": 0},
    "changed": "2026-11-15",
    "source": {"name": "European Highlander Council",
               "url": "https://europeanhighlander.eu/rules/"},
    "read": "2026-12-24", "history_from": "2026-11-15",
    "banned": [{"name": "Ancestral Recall", "index": 229},
               {"name": "Chaos Orb", "group": "dexterity"}],
    "restricted": [],
    "trial": [{"name": "Skullclamp", "index": 4711,
               "since": "2026-11-15", "until": "2027-02-15"}]}],
 "changes": [
   {"format": "highlander", "name": "Skullclamp", "index": 4711,
    "was": "banned", "now": "trial",
    "since": "2026-11-15", "until": "2027-02-15", "seen": "2026-11-15"},
   {"format": "modern", "name": "Example Card",
    "was": "legal", "now": "banned", "seen": "2027-01-20"}]}
```

`baylee_cardtext::BansBody` is the one type both ends link. An absent field is
left out and never `null`; a reader passes over a field it does not know. Every
date is a UTC day, `YYYY-MM-DD`.

| Field | Says |
| --- | --- |
| `version` | 16 hex digits of a hash of the rest, and the `ETag` |
| `formats` | in the order to offer them: `standard`, `pioneer`, `modern`, `legacy`, `vintage`, `pauper`, `commander`, `duel` (Duel Commander), `highlander` (European Highlander), then any other paper format. No digital format, and not Old School, whose verdict hangs on the printing. |
| `name` | the format's English name, for a reader that has no word of its own for `key` |
| `version` (of a format) | the same kind of hash over this format alone: it moves when its rule, a card or a day of it does, and not when it was only read again |
| `rule` | which cards the format takes, in one English sentence of our own, for a reader the list is too long for: "Cards from sets since Eighth Edition (2003), except the banned ones." Standard's names its oldest and newest set and follows the rotation. |
| `deck` | the size of the main deck with its commanders, whether that is the exact size or the least, the copies a card without a text of its own may have, and the most a sideboard holds; left out for a format whose shape this gateway does not check |
| `changed` | the day of the newest change of this format in `changes`: its `since`, else its `seen`; left out while there is none |
| `source` | who the list was read from, by name and address, to be shown with it. `official`, of the same shape, is the format's own page where that is another one. |
| `read` | the day the source was last read and said this; left out until it was read once |
| `history_from` | the first day a change of this format could be seen. **What came before is not known here and is not in `changes`:** a card without `since` or `seen` was on the list on that day already. Left out by a gateway whose catalog was last filled before 0.5.0. |
| `banned`, `restricted`, `trial` | the cards, by English name. `restricted` is one copy a deck. `trial` is legal for now and says until when. |
| `banned_as_commander` | cards a deck may hold and not be led by; left out where there are none. Only `duel` has them. The card feed calls them "restricted" there; it is not one copy a deck. |
| `index` | the registry index `GET /pool` numbers the card by, where this gateway plays it |
| `group` | why the list bans a card where it says so: `dexterity`, `policy` (cards taken out of every format for what they depict) or `category` (ante, Conspiracy, stickers and Attractions). Only `highlander` has them. |
| `changes` | the newest first, at most 200, over all formats |
| `was`, `now` | `legal`, `banned`, `restricted`, `banned_as_commander` or `trial` |
| `since`, `until` | a day **the source itself names**. Neither the card feed nor the council gives one for an ordinary ban, so most changes have none. |
| `seen` | the day this gateway first read the change. Say "seen on", and not "banned since", where `since` is missing. |
| `read_by` | `assistant` where Central's assistant read the page because the gateway's own reader could not. The answer passed the same checks. Left out otherwise. |

A list holds every card its source names, with `index` left out for one this
gateway has no card for, so it is the whole list and not the pool's part of it.
Names, verdicts and days are all it sends: no Scryfall id, picture, text, set or
price ([the Scryfall rules](../legal/images.md)). A card that enters a format with a new set or leaves
it by rotation is no change of a list and is not in `changes`.

The answer is the same for every caller: `Cache-Control: public, max-age=300`,
`Access-Control-Allow-Origin: *`, no cookie read or set. An address (an IPv6
address per /64) has 60 requests a minute, then `429` with `Retry-After`. A
gateway without a card catalog answers `highlander` alone.
