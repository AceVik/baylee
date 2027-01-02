# The lobby

[Documentation](../README.md) › [Protocol](../protocol.md)

**What this is.** The **normative** lobby routes, deck library and feed.
**For** clients and gateway developers.

**In short.** A session gets you into the lobby. A chair grants a seat
in one game. The two sockets have separate tickets.

## From an account to a seat

Opening or joining gives the player a seat token. Use it for a
[one-use ticket](connecting.md#opening-a-socket-tickets). If the chair
is already yours, [reclaim it](seat-socket.md#reclaiming-a-chair).

| Request | Purpose and response |
| --- | --- |
| `GET /info` | **which gateway this is.** `{name?, version, commit, build, built_at, dirty, protocol_version, view_version, source, registration, guests}` |
| `POST /auth/central/login` `{ticket}`: an `admit` ticket Baylee Central issued for this gateway (`docs/central-login.md`) | **sign in.** `{token, expires_at, username, display_name, terms_stale?}`; `403` with `ban` for a banned account |
| `POST /auth/guest` `{display_name?, lang?}` | **play as a guest.** `{token, expires_at, guest, handle}`; `403` when off, `503` when full |
| `POST /auth/logout` | **sign out.** `204`; a guest is deleted with it |
| `DELETE /account` `{}` | **leave for good.** `204`; `403` for a banned account |
| `GET /me` | **who am I.** `{id, email, username, guest, display_name, tag, handle}` |
| `GET /players/{handle}` | **who is that.** `{id, display_name, tag, handle}`, `400` without a `#`, `404` for nobody |
| `GET /decks` | **decks.** `[{id, name, format, cards, sideboard, copies, side_copies, identity, commanders, leaders, signature, unplayable, missing, updated_at, sleeve, playmat}]` |
| `GET /decks/{id}` | **one deck.** `{id, kind, name, format, description, cards:[…], sideboard:[…], commanders:[…], version}` |
| `POST /decks` `{name, cards:["N Card Name"], sideboard, commanders, format?, description?, summary?, sleeve?, playmat?}` | **save a deck.** `{deck_id}`; `403` for a sleeve or mat the caller did not upload |
| `PUT /decks/{id}` — same body, and `versioned?` (default `true`) | **edit one.** `{archived}`: whether this save kept the state it replaced |
| `DELETE /decks/{id}` | **throw one away.** `204` |
| `PUT /cards/wanted` `{cards:[CardIndex]}` ([orders.md](orders.md#wanted-cards)) | **what the decks at Central wait for.** `204`; `403` for a guest |
| `GET /decks/shared` | **what anybody may play.** `[{id, kind, name, format, description, cards, sideboard, commanders, version, copies, identity, leaders, signature, unplayable}]` |
| `POST /decks/{id}/copy` | **take a copy.** `{deck_id}` |
| `GET /decks/{id}/history` | **what it used to be.** `{version, updated_at, delta, card_count, past:[{version, cards, sideboard, commanders, summary, superseded_at, delta, card_count}]}` |
| `GET /decks/{id}/versions/{v}` | **one earlier state.** that state's rows in full, plus `current` |
| `POST /decks/{id}/versions/{v}/revert` | **put one back.** `{version}` — the **new** number |
| `POST /images?kind=sleeve\|playmat`, the image as the raw body | **upload a sleeve or mat.** `{id, kind}`; `403` for a guest |
| `GET /images/{id}` | **fetch one.** the stored JPEG |
| `GET /games/{id}/cosmetics`, `Authorization: Bearer <seat token>` | **what a table wears.** Per-seat optional `sleeve` and `playmat` upload IDs and `event_sleeve` and `event_playmat` metadata |
| `POST /games/{id}/event-look` with the wearer's seat bearer | **present a casual event appearance.** `{"proof":...}` confirms the native player's short-lived Central invitation. A null proof removes the local appearance. |
| `POST /games/{id}/event-art` with the viewer's seat bearer | **read an equipped casual image.** `{seat,kind,offset,cached?,variants?,digest?}` returns authorized rendition metadata, one image page or a verified cache digest. |
| `GET /pool?lang=de` | **the card pool.** `{total, pool_hash, lang, has_text, cards:[…]}` |
| `GET /pool/facts?have=` (`catalog.md` §"Pool facts (GET /pool/facts)") | **what a pool card is filtered by.** `{version, formats, sets, verdicts, cards}`; `304` when `have` is the version |
| `GET /printings?card=42` | **a card's printings.** `{card, english_name, from_catalog, printings:[…]}` |
| `GET /lobby/games?q=&offset=&limit=` | **tables.** `{games:[{id, name, host, yours, state, seats:[…]}], total, offset, limit}` |
| `POST /ws-ticket` `{"socket":"lobby"}` or `{"socket":"seat","game"}` (`connecting.md` §"Opening a socket: tickets") | **a socket ticket.** `{ticket, expires_in}` |
| `GET /lobby/ws?ticket=…&q=&offset=&limit=` (websocket) | **the same, pushed.** that page again, on every lobby change |
| `POST /lobby/games` `{deck_id, mode:"ai"\|"open", seats, name, password?, clock?, ai?}` (`ai`: the house's difficulty for `mode:"ai"`, by `AIProfile::NAMED`; `steady` when absent, `400` when unknown) | **open one.** `{game_id, seat, seat_token}` |
| `POST /lobby/games/{id}/join` `{deck_id, seat?}` | **sit down.** `{game_id, seat, seat_token}` |
| `POST /lobby/games/{id}/seat` | **take the chair you are in.** `{game_id, seat, seat_token}` |
| `POST /lobby/games/{id}/seats/{seat}` `{kind?, ai?, deck_id?, team?}` | **arrange a chair.** the seat |
| `POST /lobby/games/{id}/seating` `{revision,from,to,action}` | **choose or assign a seat.** the caller's listing |
| `POST /lobby/games/{id}/leave` | **stand up.** `204` |
| `POST /lobby/games/{id}/remove` `{seat, player}` (§"The host removes a player") | **remove a player (the host).** the caller's listing |
| `POST /lobby/games/{id}/chairs/{seat}/ticket` (`chairs.md` §"A host's chair for a seat bridge") | **hand a chair to a seat bridge.** `{ticket, expires_in}` |

The public information and sign-in calls need no session. Use
`Authorization: Bearer <token>` for signed requests. See [account
access](accounts.md) and [refusals](connecting.md#refusals) for the
status and `{"error":"…"}` body.

**Playmat composition.** A client can send `baylee-mat-framing: 1`
when reading the table's appearances or an equipped image. A page may too: the
gateway names the header among those it allows. After checking
the seat, a supporting gateway includes the playmat's optional composition
alongside its dimensions and digest. The original wire shape remains
available to clients that omit the header. The same negotiation applies to
the gateway and account transports at Central.

**Event art formats.** An ordinary read still selects the primary image.
For a decoder preferring HEVC, send `variants: true`, `offset: 0` and
neither digest to `event-art`. The response contains only the authorized
primary descriptor `variants.asset` and optional `variants.hevc`. The client
checks the primary against the current chair and selects one descriptor
before requesting any image data. Pin its `digest` on every page and
use `cached` only with that same digest on the first page. The viewer's
seat, wearer's current grant and requested slot are checked on each call.
An old gateway rejects the metadata query with HTTP 422 before serving
any bytes, so the client can use the original primary request. Failed
transfers never trigger a download of the other rendition.

The duel composition locates the focal point in the original artwork. A
protected rectangle can keep significant details in view. Coordinates run
from 0 to 10,000 across each axis starting at the upper left. Up to eight
overrides can use the total seats, the mat owner's team size and the number
of sides. A five-seat, two-team game can therefore use distinct crops for
the team of two and the team of three. The renderer chooses the crop from
the actual seat surface and keeps the artwork's proportions. Unlisted
layouts inherit the duel composition.

## Playing a deck

**Playing a private library deck.** Opening a game, joining one and choosing
a chair's deck accept `submitted_deck` in place of `deck_id` when
`GET /auth/config` advertises `submitted_decks: true`. Its fields are
`name`, `cards`, optional `format`, `sideboard`, `commanders`, `sleeve` and
`playmat`. Card rows use the saved-deck grammar. Providing both sources
returns 400. Empty-seat and deck-reference requests keep their existing
meaning. The destination gateway checks row limits, commander eligibility,
physical printings, local card blocks and its caller's ownership of every
submitted cosmetic. The room keeps the validated snapshot. No gateway
library row is created. Starting a room checks its current card policies
again. A rematch reuses the snapshot played at that table.

**Importing an existing gateway library.** A linked Central session can
read `GET /decks/private-export` to migrate its own gateway rows. The first
request has no parameters. Each page carries the signed-in Central ID, the
local owner, deck ID, a SHA-256 generation, current head revision and one
version's draft and timestamp. The source gateway scopes both queries to the
authenticated owner and reads head and history in one read-only transaction.
For another version of the same deck send `?deck=<id>&version=<last>`.
After the head use `?after=<id>` for the next deck. A JSON null ends the scan.
A rename or an in-place save also changes the generation. The importer
discards partial contents on a generation conflict. One deck has at most
50 historical versions and the head. The client validates every bounded
page and supplies its authenticated origin for cosmetic and copy references.
Each complete deck and its migration marker publish together to the
encrypted account library. A retry skips previously published generations.
The original gateway rows stay available to their owner.

**A card row may be written either way a card is printed.** `1 Sheoldred` and
`1 Sheoldred // The True Scriptures` are the same row: the first is what this
pool calls the card, the second is Scryfall's spelling and what a deck site
exports. A **back** face is refused because the same name can identify
a card in its own right. `Demonic Tutor` must keep meaning Demonic
Tutor. A name is never split.
`Lightning Bolt // Anything` is not a card and is refused like
any other name nobody prints.

**A deck may hold any real card, playable or not** (from 0.6.1).
`baylee_cards::decks::known_by_name` looks a name up in the compiled pool
first and then among the cards this build cannot play. Only a name that is no
such card refuses the deck: `that card exists but no deck here may hold it`
for a real card that is left out on purpose (ante, a plane, a scheme), and
`unknown card`, or `unknown commander` for the commander field, for a name
nobody prints. See
[the lookup](../../crates/baylee-gateway/src/routes/deck_lines.rs) and
[the rules for names and two-faced cards](../cards/card-identity.md).

**No game takes a deck with a card that cannot be played.** Every route that
brings a deck to a room, a game, a duel, a tournament, a challenge or an AI
chair reads it with `routes::tables::loaded_deck`, which answers `409`:

```json
{"error": "the deck “Old Friends” is not ready to play: 2 cards cannot be played yet: Chaos Orb and Shahrazad",
 "unplayable": [{"index": 1234, "name": "Chaos Orb"}, {"index": 2345, "name": "Shahrazad"}]}
```

The sentence names up to eight cards and counts the rest; `unplayable` lists
them all. An older client shows the sentence. The check is made each time from
what this build can play, so a stored deck becomes playable with the update
that brings its last card, and a deck saved by any client is held to it.

### Deck kinds and history

**A deck has a kind, and only one of the three has an owner.** `account` is
a player's own; `preconstructed` is a retail product; `house` is what this
project publishes to be played with. The database holds both halves of that
with a `CHECK` — `(kind = 'account') = (account_id IS NOT NULL)` — so a
house deck cannot acquire an owner and a player's deck cannot lose one, and
`GET /decks` (yours) and `GET /decks/shared` (everyone's) are two questions
rather than one filtered list. `POST /decks/{id}/copy` is how the second
becomes the first: the copy is an ordinary deck of the caller's own, naming
what it came from as `copied_from` plus `copied_version` — the *state* that
was copied, so it still says what it came from after the original has moved
on. A copy starts with the generated card back and is dressed like any
other deck (§"Sleeves and playmats").

**A precon the build no longer plays is withdrawn, not deleted.** The
`preconstructed` decks are synced from the lists the build plays as the
gateway starts (`docs/play/precons.md` §"House decks"). One that leaves
those lists keeps its row with `offered = false`: `GET /decks/shared` no
longer lists it, `POST /decks/{id}/copy` answers **410**, and
`GET /decks/{id}` still reads it, so the copies taken of it still name
what they came from. It comes back as the same deck when the build plays
it again.

**A deck's history is what it no longer holds.** The deck row is the
present and carries `version`; `deck_version` holds only states that have
been left behind, so the two can never disagree about what the deck holds
now — and `GET /decks/{id}/history` therefore returns the past *underneath*
a `version` that is the deck itself. A save that changes no list writes no
version. `POST /decks/{id}/versions/{v}/revert` is **not** a rewind: it
saves version *v*'s lists as a new change, archiving the present exactly as
any other save does, and answers the new number. So a revert is revertible
and nothing in a history is ever rewritten — which is also why
`(deck_id, version)` is a primary key with no `ON CONFLICT`: a racing save
fails loudly rather than quietly writing a second past. A deck keeps its last
50 past states: the save that writes a newer one lets go of the oldest, and
the version numbers go on, so a state gone is `404` and no number comes back.

### A builder session is one entry

The first change writes the entry. The client
auto-saves every edit, and a row per edit would bury the ones worth going back
to, so `PUT /decks/{id}` takes `versioned: false`: the deck is updated where it
stands and no row is written. A session sends the default until an answer says
`archived: true`, and `false` from then on. The row is written *first* so that
nothing has to go right later: whether the session ends in Back, Discard, a
sign-out or a crash, what the deck held before it is already in the history.
What a row holds is only ever read from the deck, in the save's transaction;
no field of a body can put lists into a history, where a revert could fetch them
back past `validate_deck`. A session that changes a list and changes it back
leaves an entry equal to the head; a history is never rewritten to hide one.

**What each save changed (WG-6).** Every `past` row, and the head, carries
`delta: {added, removed, count, printing, finish, language, note}` against
the state before it (`null` on the oldest, which has none) and
`card_count: {main, side}`. Both are computed from the stored rows on each
read by `baylee_core::deckdiff`, the classifier the client's history sheet
draws its rows with, so the line on a version and the rows under it agree:
rows are keyed on the card name per zone, so a foil change is `finish: 1`,
never a card removed and one added. `added` / `removed` count copies (a
count change counts its difference), the other five count changed rows;
`card_count` sums copies, not rows (`cards` / `sideboard` stay row counts).
Additive: a client that predates them ignores both.

`commanders` is a list because of the partner rule (CR 702.124), and the
gateway checks it: at most two, each one a card the rules may seat, and the
pair itself legal under `baylee_cards::decks::may_lead_together`. A `/pool`
row carries `commander` as *eligibility* and no `PartnerKind`, so the
builder can still only name one — the pool row is the thing to widen.

**`GET /decks` says what a player picks a deck by.** `cards` and
`sideboard` count stored *lines*, which is what the store holds: `4 Lightning
Bolt` is one. `copies` and `side_copies` count cards. `identity` is the
deck's colour identity as `WUBRG` letters, empty for colourless: its
commanders' together (CR 903.4) when it has any, else every main-deck card's
it can name, which is the colours the deck plays. `leaders` pictures each
commander, in the order of `commanders`, as `{name, scryfall_id, lang,
finish, has_back_image?}`: the printing its own row names, else the one the
registry references, and `has_back_image` is left out when false. All of it
is read from the rows by `baylee_cards::digest`, which the client's offline
lobby answers the same request with. A row this build cannot parse or name
counts where it can and is skipped otherwise, rather than refusing the list.
An older gateway sends none of these fields, and the client reads their
absence as empty.

**And when it was saved, what of it will not play, and its picture (WG-3).**
`updated_at` is the last save, in unix seconds (the list is ordered by it,
newest first). `unplayable` counts the deck's copies this build cannot play,
sideboard and commanders included: a card with no script or only part of one,
or a name it does not know. `missing` names the first of them by `CardIndex`,
each once and at most eight, the commanders first, so a client can say which
without reading the deck; it is left out when there are none, and by a gateway
before 0.6.1. `signature` is the picture of a deck **without**
commanders, shaped as a `leaders` entry: its most expensive non-land card by
the front face's mana value, the first in the deck's order on a tie, in the
printing its row names; `null` for a deck with commanders (its `leaders` are
its picture) and for one of lands alone. `signature` and every `leaders`
entry carry `artist`, who painted that printing, from the gateway's catalog
(one query for the whole list); it is left out when nobody knows — no
catalog, a catalog that lacks the printing or is down, the offline lobby —
and a client shows a printing's `art_crop` only with its artist credited,
so no `artist` means no art. All four are added fields, read as empty when
absent.

**`GET /decks/shared` says the same (WG-3b).** Each house deck carries
`copies`, `identity`, `leaders`, `signature` and `unplayable`, read by the
same `baylee_cards::digest` and credited by the same one catalog query, so
a house tile pictures its deck by the rule a player's own tile does. Added
fields; an older client ignores them.

### Sleeves and playmats

A deck carries two pictures: the back its cards are seen from, and the mat its
controller plays on. Both are optional, both are `Deck` fields (`sleeve`,
`playmat`) holding the id of an uploaded image, and a deck with neither is the
ordinary case — the client then draws the *generated* back from
`tabletop::card_back`, which is what `docs/legal.md` §2 requires: the printed
back of a Magic card is somebody's trademark, and arithmetic is nobody's.

Uploading is `POST /images?kind=…` with the picture as the raw body — one
field needs no multipart parser — and it takes an account, so filling the disk
takes an account first; a registered one, since a guest's upload is refused
(`accounts.md` §"Playing as a guest"). What comes back is a content
hash, which makes the same picture uploaded twice one file and makes
`GET /images/{id}` cacheable forever. An image is stored at exactly one size
per kind (a sleeve at 488×680, the same pixels as a card face; a mat at
1024×512), re-encoded on the way in rather than served as it arrived — an
upload is otherwise a way to hand every other player at the table an arbitrary
file to decode.

A deck can use only pictures its player uploaded. `POST /decks` and
`PUT /decks/{id}` answer `403` `that picture is not yours` for any
other id. Every seat sees the ids, so knowing one proves nothing.
Players may upload the same picture independently. A missing sleeve
file draws the generated back.

The shape is settled **twice**, on purpose. The client's crop tool
(`client-core::crop`) is where a player chooses which part of their picture is
used, and it sends a rectangle already of the target's shape; the gateway then
centre-crops whatever reaches it before scaling, because `resize_exact` on its
own squashes and not every upload comes through that tool. The two agree by
construction rather than by luck: both derive the width from the height with
the same integer division, so a picture the tool cut is its own centred crop
and the gateway finds nothing to do. Two roundings that merely agreed to
within a pixel would still trim a column off every deliberate framing.

Cosmetics never enter the engine. `GameStatic` is rules data, and what a seat's
cards look like from the back changes no rule, so a client asks the *gateway* —
which already knows every seat's deck — with the seat token it is already
holding. `VIEW_VERSION` is untouched by any of this, and a client that does
not ask simply plays with generated backs.

### The host removes a player

The host of a waiting room may take a seated player's chair back with
`POST /lobby/games/{id}/remove` and
`{"seat":2,"player":"Alice#af03"}`. `player` is the handle the listing gives
for that chair. A chair is only a place, so a player who moved, or left and
was followed by somebody else, is not removed by mistake: `409`.

- **Where.** A room that waits and has a host. Never once the game has
  started, never the host's own chair, never one an AI or a seat bridge
  plays (the host arranges those), and never a ranked match, a Tower run, a
  challenge, an Adventure encounter or a lab table. A draft's matches are
  made running, so they never wait. The listing says it chair by chair:
  `seats[].removable`, only to the host and only when true. A gateway from
  before this call never says it, and a client then offers nothing.
- **What happens** is what happens when the player stands up
  (`LobbyGame::leave`): the chair is open, its seat token is dead, a seat
  bridge they had seated goes with them, and the table's chat ends for them.
  A reserved chair of a rematch room can be freed the same way.
- **What the player is told.** Their own listing, and nobody else's, carries
  `removed` on the table's row, a number a later removal at the same table
  exceeds. It goes when they sit down there again. A client whose player
  waits at that table gives the seat up and says that the host did it. It
  never concludes that from a chair that is merely gone: a listing can be
  older than the seat.
- **No list of people kept out.** They may sit down again. What bounds the
  loop is the limit on chair actions: 30 removals a minute for each host
  (`429`).

### Playing it again

`POST /lobby/games/{id}/rematch` answers the `{game_id, seat, seat_token}` a
join answers — a ticket to a table that is not the one in the path. `403` for
anyone who was not sitting at that table; a game's id was in every player's own
listing while it waited, so it is no secret and cannot be what the check rests
on.

`{id}` is **either end of the pair**: the game that is over, or the room opened
from it. The two people pressing the button are looking at different things —
whoever just finished has the game's id on the screen in front of them, and
whoever went back to the lobby has the room's, the finished game being in
nobody's listing. `409` for anything else, and for a finished **draft match**:
its decks are the pod's and no saved deck stands for them, so a room copied from
it would seat both players with nothing to play. The pod's next round is the way
on.

The route is **idempotent**, and that is the whole of it. The first press opens
a room with the arrangement copied — how many chairs, the sides they play for,
who was in them, which were the AI and at what difficulty, the name and the
password — and writes a pointer to it on the finished game. Every press after
that follows the pointer, so two people pressing at the same moment sit down at
one table instead of at two. A human chair's deck is re-read from the store, so
an edit between games counts; what the finished table played is the fallback,
for a deck deleted since.

Pressing it is also the ready statement, because `said_ready` means "I want to
play" and there is nothing else a button that says *play again* could be saying.
So the room starts itself once every chair is ready. That is not the rule taken
out of `set_seat` above: that one fired when a player picked a deck to look at
it, and this one fires when everyone at the table has asked for another game.
An AI chair is ready as soon as it is configured, so a solo player is one press
from the next game — which is the case that matters most, the game being
repeated having itself been one tap.

Nothing of the finished game travels. The seat token is new (one token names one
game for the whole of its life), the preset is rebuilt from the chairs when the
room starts rather than inherited, and `said_ready` is written only for the
player who actually pressed. The other players learn of the room the ordinary
way: it is a waiting table in their own listing with their chair already in it,
`you: true` — the finished game itself is filtered out of every listing and has
nothing to say. The one thing the pointer does buy is a stay of execution: a
finished game whose room is still waiting outlives its grace period, or the
player who takes a minute longer to press would open a second table.

A copied chair is **reserved, not taken**. It carries the account that had it
and the deck it played, and no seat token, because a token can only be minted
into a reply to the player it belongs to — so a chair is not `ready` until it
has one, and `POST …/ready` from the lobby says the right thing without being
enough. Every other way of taking a chair issues the token in the same breath,
which is why the rule reads as noise everywhere else: a table that started on a
reserved chair would be a table its own player could not open a socket to.

Which is why the listing says `"rematch": true` on such a room. It is the one
thing a client cannot work out for itself: the row looks like any other waiting
table with its chair in it, and the button on it has to be *play again* rather
than *ready*. A client that sent the wrong one would be answered `200` and
would then draw the chair still saying `"ready": false`, which is the truth and
no help at all.

### The lobby feed

`GET /lobby/ws?ticket=<ticket>&q=&offset=&limit=&waiting_only=` is a
websocket carrying **the page that socket asked for**, sent once on connect and
again on every change to the lobby: a table opened or closed, a chair taken,
freed, arranged or readied, a room started, a game ended. The ticket is bought
with the session (`POST /ws-ticket`, `connecting.md` §"Opening a socket:
tickets"), because a browser cannot put a header on a websocket and the
session must not ride in an address; a refused one is a `401` on the upgrade
itself.

The payload is the same object `GET /lobby/games` answers, rendered for *this*
reader — `yours`, `you` and `player` are per-account, so the fan-out is a
notification, and each socket then renders its own page. A subscriber that
falls behind is not replayed: every frame is the whole page, so the newest one
is the only one worth having.

The client sends no application messages. On an unchanged page the
gateway sends only WebSocket pings every 20 seconds. A pong resets the
50-second silence deadline. The deadline also bounds a stalled page
render or socket write. A change of search or page is a **different
subscription**, so the client closes it and dials again with the new query;
that keeps the socket's answer and the HTTP route's answer the same question,
asked over two transports.

A client without a socket polls `GET /lobby/games`.

Every listing, pushed or asked for, also says `agents_available`: whether any
agent is connected, so whether a game can start at all. Without one the lobby
still lists rooms, and creating or starting a game answers `503`; this field
lets a client say so before a player presses anything. A full agent still
counts, because it has room again as soon as a game ends. The feed pushes a
fresh page when the first agent arrives and when the last one leaves, which is
also what a deploy looks like from the lobby: it stops this machine's agent
before it replaces the gateway (`baylee-deploy`, crate baylee-ops). A listing
without the field comes from an older gateway and means `true`. It is an
added field, not a new message, so `PROTOCOL_VERSION` does not move.

A page also carries `version`, the release this gateway runs, and `release`,
a newer one it knows of (absent when it knows none; no gateway looks for one
yet). Both are optional and only a hint: a client older than what it reads
there looks for its own update (`docs/client/update.md` §"Updating"), and
takes nothing about that update from the gateway. The answers of the routes
that change a room carry neither.

Every listing, pushed or asked for, also carries `stats`, the three numbers
of `GET /lobby/stats` below, so the lobby header needs no second request. A
pushed page that would be byte-for-byte the one this socket was sent last is
not sent again. A change to `stats` alone is enough for a new page.
An account's first socket opening or its last closing wakes the lobby
immediately after a quiet second. Further arrivals and departures share
one wake scheduled for the end of that second. Later changes do not
postpone it. This adds up to one second of batching before scheduling,
page rendering and transport. A reader catching up skips queued notices
and renders the current page once.

### How busy it is: `GET /lobby/stats`

`{"players_online": 12, "tables_waiting": 3, "games_running": 4}`, for the
lobby header's gateway pill. Signed-in sessions only (`401` otherwise), as
the listing is: the front door shows no counts. Three numbers and nothing
else — no ids, no names, nothing per table — exact, not rounded, and read
from memory at the moment of asking.

- `players_online` counts each account once across the lobby
  (`/lobby/ws`), social and player seat sockets, together with accounts
  whose seat bridge plays a chair of a running game. As in the activity
  sent to Central, per-match ranked pseudonyms do not add players. A
  person in a ranked duel counts via their own account's sockets.
  `/health` uses the same count. A chair held for a
  player whose connection is gone does not count them
  (`seat-socket.md` §"Leaving, and losing the connection"). Not a count of
  sessions: a session lives twelve hours after its last request, a guest's a
  month, and neither is presence. The gateway reads the lobby socket only to
  notice it closing, so a player who leaves stops counting at once.
- `tables_waiting`: tables waiting for players; `games_running`: games being
  played. A finished table is neither. Counted as `/health` counts its
  `games.waiting` and `games.running`, by the same two functions.
