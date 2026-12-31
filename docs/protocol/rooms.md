# Rooms and drafts

[Documentation](../README.md) › [Protocol](../protocol.md)

**What this is.** The **normative** setup and start rules.
**For** lobby clients, hosts and drafters.

**In short.** The host chooses the game and fills the chairs. Keep a
player's ready state separate from permission to start the table.

## Booster drafts

`GET /lobby/draft` returns the open tables and the caller's own seat.
`POST /lobby/draft` takes one command and answers with that same projection.
Both require the ordinary session bearer (including guests), check account
standing and terms and return `Cache-Control: private, no-store`. The caller
can belong to one draft at a time. A reconnect uses GET with the same account.
The draft survives a dropped socket or a sign-in on another device. It lives
in gateway memory only, for two hours while waiting or twelve hours from
creation once started. **A gateway restart ends every draft**, with its packs,
picks, decks and standings: `GET /lobby/draft` then has no `current`, and each
command and the standings of the old `id` answer 404. A client that knew the
draft and did not leave it tells its player that it is gone. A running duel
follows the usual game recovery rules, but no longer counts for anything.

The shared JSON records are in `baylee_cards::draft`. Commands use an
externally tagged object, for example
`{"Create":{"name":"Friday","seats":4,"source":{"Baylee":{"set":null}}}}`.

| Command | Accepted fields and effect |
|---|---|
| `Create` | `name`, `seats` (2 through 8 for Sealed, otherwise 2, 4, 6 or 8), `source` and optionally `password`. The gateway validates and shuffles independently before publishing the table. |
| `Join` | `id` and optionally `password` or `invite`. Take a free seat in a waiting draft. |
| `Start` | `id`. Only the host can start. The house fills empty chairs. |
| `Leave` | `id`. A waiting host hands the table to the next player. After dealing the house takes the chair for the remainder of the draft. Leaving a draft does not concede a running duel. |
| `Act` | `id`, `action`. Send `{"Pick":{"round":1,"pick":1,"index":0}}` with the current one-based booster and pick and zero-based card position. During construction send `{"Submit":{"main":[…]}}` with one card index per copy, or `"AutoBuild"` to register the suggestion. |
| `Play` | `id`, `round` from the current pairing. Both people must accept. A house opponent plays immediately. |

Only offer `Sealed` and `Chaos` where `GET /lobby/draft/sets` names them
in `products`. Neither is available if that field is absent. Both use
complete sets with full-size boosters (at least twelve cards).
`Sealed` takes one `set`. Each chair receives its six boosters directly
in its private pool and starts in `Building` with an empty pack and pick
zero. An odd pod has as many rounds as chairs. Each chair skips one round
with no opponent and no result. In standings this is a skipped match with
the number of chairs as its opponent index.
`Chaos` takes `sets`, three distinct codes in opening order. Omit it or
send null for a server draw without replacement. The room's product names
the three codes. Each round deals the same set to every chair. This leaves
the six small boosters of `Edition` code `CHAOS` unchanged.

`Baylee` takes an optional set code and `Cube` takes `cards`, English names
or counted rows, 45 copies per seat minimum and 1,000 copies maximum.
Both deal three boosters of 15 per seat. `Edition` takes `set` (DRK, FEM
or CHAOS) and deals six boosters of eight per seat. `Booster` takes `set`
and deals the boosters that set was sold in: three per seat, or six where a
booster holds fewer than twelve cards. The gateway refuses it with 400 unless every card
those boosters can hold is playable in its build and not blocked. A gateway
from before the list of sets below refuses `Booster` as an invalid request. The request limit is
64 KiB. Up to 128 pods can be held concurrently, up to 64
of them opened by guests. Each account can make 60
requests in ten seconds. Creating a draft and launching a game each use the
normal game allowance.

`GET /lobby/draft/sets` lists every set with a booster made for drafting,
newest first (`DraftSets`): code, name, release day, the kind and size of its booster, what
one booster holds, how many cards are `missing` in this gateway's build (the
first 40 by name) and which cards are `replaced` because no table can play them
as printed. `faces` names up to five of its cards to show the set by, one of
each colour where it has them; gateways from before it send none. A set
without missing cards is opened with `Booster`, the others
with `Baylee` where `baylee` says so. The answer also names the whole time of a
pick and of deck construction. `GET /lobby/draft/{id}/standings` gives a
participant the round robin (`DraftStandings`): every chair, best first, with
its match in every round. No release up to 0.4.4 has drafts, so its gateway answers
404 to `GET /lobby/draft` itself. A gateway that has drafts but answers 404 to
these two routes is a build from before them: a client then offers Baylee packs
of every card, the two editions and cubes, and shows no standings.

A draft has a room's door (§"Rooms"): open, or locked with a `password`, which
is kept, checked and counted the same way and gives way to an invite of the
caller to this draft. `DraftLobby.doors` is `true` where a draft takes both. A
gateway of 0.5.0 does not send it; it knows neither field and refuses a command
that has one with 400, so it never opens a table its host wanted locked.

`DraftLobby.rooms` gives the identifier, name, size and handles in seating
order, in `locked` whether joining needs a password, and in `product` what the
table opens. A cube's product names no card.
Only a participant receives `current`, including `room` and `host`.
After the deal, `current.view` carries only that chair's pack, pool and main
deck beside the basic lands, progress and ready flags. No request chooses
a chair or supplies a shuffle seed. Every round of packs has a seed of its own
from the operating system, so a pack says nothing about those of later rounds. Each pick allows 60 seconds and deck
construction 600. The next observation after expiry has the house answer
outstanding decisions and gives a new step its full time. Unused picks form
the sideboard. Only the five ordinary basic lands can be added freely.

After registration each chair plays every other chair once. `current.round`
is the one-based match round, independent of the booster number.
`opponent` names a zero-based seat. `waiting` means a player is awaiting
confirmation or other matches. After 120 seconds without confirmation the
first player may press Play again for a house substitute. Each pairing runs
at most once. Once the first match has started, unclaimed pairings stop
holding up the round after four minutes. All running games must finish before
the next round. The last round ends with `done`.

A missing player does not hold up a round. While the opponent is at the table
the house sits in after the reconnect window and the match goes on to its end.
A match nobody is at, which an engine would keep for a day, ends after ten
minutes: everybody who has been away from it that long has lost it (`away` in
the standings), a house opponent has won, and the gateway tells the engine
`SeatDetached { left: true }` for them, which closes the game. The ten minutes
count from the moment the seat's last socket went, or from the start of the
game if none ever came, and coming back starts them anew.

The standings order chairs by matches won, then by fewer lost, then by drawn.
Equal results share a `place` (1, 2, 2, 4), and a chair that has not played
stands below every one that has. A match is one game. `Drawn` also stands for a
game that ended without the engine naming a winner. `Skipped` is a match the
round went on without: two house players, or a pairing nobody claimed.

The gateway checks both registered decks against current blocks, checks
participation under the lobby lock and orders an ordinary engine without
spectators. Only a seated participant receives a draft `game_id`. Each
requests a fresh seat token via `POST /lobby/games/{id}/seat`. A failed
engine order leaves the pairing available to retry.

## Rooms

A table with more than two chairs is a **room**, and the whole of it is
arranged before anyone plays. `POST /lobby/games` with `seats: 2..=8` opens
one; the host takes the first chair and every other chair starts open. `name`
is what the table is called in the list, and may be empty — the listing then
falls back to the host's display name. Eight is `GamePreset::validate`'s own
bound, so a room the gateway opens is never one the engine would then refuse
to build.

`password` locks the room: a non-empty one, of at most 128 bytes (a longer one
is `400`), is stored as a SHA-256 hash and
every `POST …/join` has to carry it or get a `403` — checked before anything
else about the room, so a stranger with the wrong password cannot learn how
full it is. Argon2 guards an account; this guards a table for an evening and
is checked on every join, which is a different trade. The listing says only
`"locked": true`.

Wrong passwords are counted over five minutes, for rooms and drafts together:
eight by one account at one table, 32 from one address at all tables (this
machine has no such count), 96 at one table from everybody. Past any of them
the answer is `429` `too many attempts`, to the right password as well, until
the oldest are five minutes old. An invite opens the table all the same. Seven
friends behind one connection may each mistype four times.

`GET /lobby/games` describes a room completely, because deciding whether to sit
down means seeing what is already at the table. It answers **one page**:

```json
{ "games": [ … ], "total": 31, "offset": 8, "limit": 8 }
```

`q` matches a table's name and its host's display name, case-insensitively and
anywhere in either; `waiting_only` drops the games already being played;
`offset` and `limit` (25 by default, 100 at most) cut the page out. `total` is
what the search matched, not what the page holds — a pager with no idea how
many there are is a Next button that has to be pressed to find out it does
nothing.

The **order is fixed and total**: waiting rooms first, then newest first, then
by id. Games live in a `HashMap`, and paging an unordered collection hands out
some rows twice and never shows others — which no single page ever looks wrong
enough to reveal.

One game in that page reads:

```json
{ "id": "…", "name": "Kitchen table", "host": "vesper", "yours": false,
  "state": "waiting", "locked": false, "startable": true, "rematch": false,
  "seats": [ { "seat": 0, "kind": "human", "ai": null, "taken": true,
               "player": "vesper", "guest": false, "you": false, "host": true,
               "deck": "Mono-Green", "ready": true },
             { "seat": 1, "kind": "ai", "ai": "sharp", "taken": false,
               "player": null, "you": false, "host": false,
               "deck": "", "ready": true } ] }
```

A running table (`"state": "playing"`) also says `"running_secs"`: how long it
has been going, in seconds as of this answer, counted from the moment its
seats were decided and its engine ordered (`LobbyGame::started_at`); a waiting
room says `null`. A span rather than the start instant, so a client with a
wrong clock still shows the right number. Additive: a client that predates it
ignores it, one that meets a gateway without it shows no duration. The client
writes it beside "playing" in whole minutes (`12 min`, `1 h 5 min`).

Never an account id — a `player` is a handle (`Alice#af03`), and `you` / `yours` answer
"is that me" without the listing having to carry anyone's account. `kind` is
`"human"` or `"ai"`, and `ai` names a difficulty from `AIProfile::NAMED`
(`novice`, `casual`, `steady`, `sharp`, `expert`, `seer`; the last reads the other chairs' hidden
cards and a client labels it unfair); one that does not exist is a `400` rather than a
quiet default, because a table that plays at another level than it advertises
is worse than one that says no.

Two authorities, and they do not overlap. The **host** arranges the table —
`POST …/seats/{seat}` with `kind`, `ai` and `team` — but not a chair someone is
sitting in (`409`). Every **player** sets exactly one thing, the deck they
themselves will play, through the same route with `deck_id`; a deck that is not
theirs is a `403`, and so is any attempt to arrange a seat that is not their
own.

### Teams and sides

**Sides are the host's**, and that is why `team` sits with `kind` rather than
with `deck_id`: a side is the format, and a format the people at the table can
change between them is not one — a player who could pick their own would pick
the winning one. Teams are numbered from 1, `0` puts a chair back on its own
side, and the listing carries `"team"` per seat (`null` for a chair playing for
itself, which is every chair at a table with no teams on it). Moving a chair to
another side clears that chair's `ready`, exactly as swapping its deck does:
it is not the game they said yes to. A team need not be balanced — 3v2 is a
table — and the one arrangement refused is everyone on the same team, which
`POST …/start` answers with a `409` because `GamePreset::validate` refuses it
and the lobby refuses exactly what the engine would.

**Two-Headed Giant** is opt-in. The host sets
`setup.two_headed_giant: true` through the room configuration route.
The room needs exactly four chairs and `starting_life` of 30 for Constructed
or 60 for Commander. A per-seat life override is invalid. Switching into
the mode assigns teams 1, 1, 2, 2. Subsequent edits retain the host's teams
and starting requires two pairs. Switching out clears team assignments.
Ordinary teams keep separate turns and life. A rematch retains the variant.
Online and offline hosts set `HouseRules.two_headed_giant` and leave each
seat's life unset so the engine supplies the team total. A commander in an
AI deck cannot change the room's selected variant.

The [Wizards format rules](https://magic.wizards.com/en/formats/two-headed-giant)
allow Commander teammates to build independently. Constructed rooms use
[Magic Tournament Rules 8.4 and 9.5](https://media.wizards.com/ContentResources/WPN/MTG_MTR_2026_Feb27_EN.pdf#page=40).
Teammates playing the same format cannot both include the same nonbasic
card. Constructed also excludes sideboards and Erayo, Soratami Ascendant.
When both teammates are ready, the entire room sees a `team_overlap`
warning on the affected seats. It includes no card identities or counts.
A casual room can proceed. A room with an explicit ban
list checks every deck including the house's and rejects a violation at
start with 409, without identifying another player's cards.

Participants see an optional `team_names` object in the ordinary room listing,
including while playing. Its `labels` array starts with team one. A missing
or empty entry uses the localized number. The seated host of a waiting room
may send `POST /lobby/games/{id}/team-name` with
`{"team":2,"name":"Ravens","revision":4}`. A blank name resets the label.
Names use NFC, collapsed spaces and at most 24 characters. Control and
direction marks and case-insensitive duplicates are refused. Membership
changes and renames advance this revision. An empty team loses its name.
An outdated edit or absent team receives 409. Labels live only in the
room's memory and leave seat consent, readiness and all engine data alone.
Older gateways omit the object. A host may then label teams in memory for
their own view without sending a command.

The rules half is in `docs/engine-internals.md`: an opponent is a *side*, not a
seat, so teammates cannot be attacked, are not "each opponent", and are not
stopped by hexproof; and the game ends when one side is left standing, with
`GameEnded.winners` carrying the whole winning team rather than the one seat
that survived.

### Ready and start

**Starting takes two statements by two people.** `POST …/ready {ready}` is a
player saying they are ready, and only ever about their own chair — a `409` if
they have no deck yet, and reset by the host putting a different deck in that
chair, because a deck they have not seen is not one they said yes to. An AI
chair needs none of this: it is ready as soon as it is configured, and one the
host gave no deck plays the house deck. `POST …/start` is the host's go, a
`403` for anyone else and a `409` while any chair is not ready; `startable` on
the listing is that same condition, published so a player can see who
everyone is waiting for.

Choosing a deck alone cannot start a game. Players can inspect a
deck before they commit to playing it.

`POST …/host {seat}` hands the room to whoever is sitting in that chair — by
seat rather than by name, which is the one handle that stays unambiguous when
two players share a display name. `403` for anyone but the host, `409` for an
empty chair.

`POST …/leave` frees a chair, and a room outlives its host: it passes to the
player who **joined earliest** — arrival order, not seat order, because chairs
are taken in whatever order people pick them — and only a room with nobody
left in it is closed.

**A seat token is not always usable yet.** `mode:"ai"` and a join both order an
engine before answering, so the socket can be opened at once — it simply waits
(up to 30 s) for that engine to attach before the first frame arrives. That
readiness is *sticky*, and has to be: with a warm engine binary the attach
happens within a few milliseconds of the order, well before the player who
placed it has finished dialling, and a socket that could only be told as it
happened would sit out the whole timeout waiting for something that had
already arrived. An
`"open"` table orders nothing: it holds the seat and waits for a second player,
and a socket opened against it is accepted and then closed with nothing on it,
because there is no game yet to describe. The host of an open table has to wait
for its `state` to turn `"playing"`, which is what the lobby feed below is for.

## Configurable waiting rooms (protocol 5)

Protocol 5 adds the optional `HouseRules.free_mulligans` count (0–7), in JSON
presets and protobuf field 8. When absent, `mulligan_free_first` still supplies
the old 0/1 count. All participants must upgrade together: an older engine
would silently ignore an explicit count.

Open-room creation and joins accept an empty `deck_id`; a deck is required
before readiness. `POST /lobby/games/{id}/configure` takes `name`, `chairs`,
`password` (null preserves, empty removes), and `setup` (`starting_life`,
`free_mulligans`, optional `loop_policy`, per-seat `life` and `permanents`). Only the current host may
change these while waiting. Changes validate atomically, cannot remove an
occupied chair, and invalidate human readiness when gameplay settings change.
Starting cards are bounded registry-resolved permanents, never dev commands.
Listings expose setup and each seat's deck format, never the password.
A seated client's live listing query follows the room id, independent of search
pagination. Existing join-order host succession applies unchanged.

**Seating before play.** Joining without a seat takes the first free human
chair. The listing gives participants in ordinary waiting rooms a `places`
object. Its `locked` bit mask starts with P1 in bit zero. Commands use
zero-based seat numbers and the displayed revision. The gateway resolves
the caller from the authenticated account while holding the lobby lock.
Each chair participates in at most one offer. Only the participants and
the host see it. Leaving a room clears the departing player's lock.

`choose` exchanges with an open chair or the house immediately. Another
person must first `accept` or `cancel`. The sender can withdraw. The host
may `lock`, `unlock` or `place` (move and lock the source at its destination).
External bridges, hosted orders and rematch reservations are seat-bound.
When either chair has an individual setup, the host decides `keep`,
`follow`, `copy_from` or `copy_to` before the exchange can commit. The host
may also `swap_setup` without moving anyone. An exchange keeps teams at
the chairs and moves grants, decks and join order with the players.
Exchanges and setup changes reset human readiness. A pending setup choice
blocks Start. Changes in the table arrangement invalidate stale decisions.

New ordinary tables use loop policy `Off`. A host may explicitly select
`RunOnceThenBreak` (the existing house rule) or `CompRulesDraw` while waiting.
The optional setup field preserves the underlying preset when absent; it never
rewrites legacy records or frozen challenge packages. The resolved preset chooses
`standard` for Off and `standard-loops` for either enabled policy. An unavailable
artifact does not fall back to another policy. The older numeric protobuf
`HouseRules.loop_policy` retains 0 = break and 1 = draw, adds 2 = Off, and refuses
unknown numbers. Missing numeric fields retain their legacy meaning.

## Game types

`RoomSetup.game_type` and `HouseRules.game_type` carry the same optional
specialized rules. Both omit the field when unset. For an ordinary game,
`GameType::resolve` reads the existing chair count, team assignments and
`two_headed_giant` flag. `GameType::rules` in core gives the seat counts
and compatible modes and decks. A type's public settings belong to that
type. A secret assignment has no field in the preset. The administrator's
separate envelope carries the Traitor roles. It never gives an administrator
access to an unrevealed team or a binding.

The engine accepts `"game_type":"Star"` for five individual seats. Only
the two opposite seats are opponents. Several survivors can win at once
([Star](../engine-internals.md#star)). The game result can name an
explicit set of seats and `GameEnded.winners` already carries that list.

The value `{"Traitor":{}}` is for four to eight individual
seats. [Traitor](../engine-internals.md#traitor) deals the roles from the
game seed. The public preset carries only the host's life and truce settings.

Use `"game_type":{"Archenemy":{}}` for one player against two or three
allies, without schemes. The optional `boss` is a zero-based chair and
defaults to 0. The optional `boss_life` and `ally_life` accept 1 to 999.
Their defaults are twice the format's life and the format's life per ally.
This also applies to Commander decks. All table modes can be combined.
View 122 carries `table.archenemy` in the same fourth slot as the other
specialized payloads. Its `boss`, `active_members`, `primary` and
`ally_primary` are public. The active primary declares attacks. The
other side's primary declares blocks. The Giant field `active_partner`
stays empty. Hosting and replay require engine link 6.

Use `"game_type":{"Emperor":{"range":"wide"}}` for
[Emperor](../play/emperor.md). It requires six seats. Omitting `range`
defaults to `wide`. Only `official` requires the Comprehensive Rules draw
policy and the card inventory. In view 121 the public `table.emperor` gives
`limited`, each seat's reach and eligible neighbours, the current defender
and the seats that drew. While `choosing_defender` is true the attacker
chooses between two neighbours with `ChoosePlayer`. Deployment is a granted
activated ability followed by `ChooseTargets`.

View 120 introduced the same frames and patches for Star and Traitor. A specialized
table carries `table` with its type, winners and, for Traitor, the Baron,
rounds of truce left, the revealed Traitor (if any) and whether life is
shared. Only the live player's projection has `my_role`. Watching,
administrator access and replay perspectives never grant it. Only once
`game_end` is set does `table.final_traitor` name the dealt Traitor to
everyone. Together with the Baron this identifies every role, including
in the last replay frame. Ordinary frames keep their existing encoding.
View 121 adds `ForcedTraitor` to distinguish the expiring action from
the private reveal. Holds and yields cannot pass it for the player.

For [Hidden teams](../engine-internals.md#hidden-teams) send
`{"HiddenTeams":{"sizes":[2,2,2],"top_cards":10}}` on a six-seat table.
The two to eight positive sizes must sum to the number of chairs.
`top_cards` defaults to 10 and accepts 1 through 65535. Seats carry no
team assignments. Any deck format, life total, common deck and supported
table modes can be combined with the deal.

View 121 also adds `table.division`. The public settings, revealed team numbers
(from 1 in the order of the sizes) and the pairs allowed to share hands
are the same for every lens. The host subtracts all revealed seats from
the sizes, including seats that have left. If only one team has places
left, those players can also exchange hands with their plain teammates
through `ShareHand`. This grants no other team rights. A player who leaves
cannot exchange hands. No frame or log gives the remaining count or
signals a new binding. Even all-hands replay shows the full deal only
in the final position. Live AI reasoning is withheld on these tables.

`GET /info` lists `game_types`. After creating a casual room, configure
its setup. Send `X-Baylee-Game-Types: Star,Traitor,HiddenTeams,Emperor,Archenemy` on room requests and
`game_types=Star,Traitor,HiddenTeams,Emperor,Archenemy` on seat and watch sockets, naming only the
types the client can read. A missing list means ordinary games only.
The gateway refuses an unsupported table before sending a frame. The
standard engine pack (revision 4) must support the type even on recovery and replay.
The LAN and offline links check the view version before opening a table.
Ranked, Tower, challenges, adventure and the older protobuf preset remain
ordinary-only.

## Table modes

`RoomSetup.modes` is what a host switched on beside the game type.
The switches can be combined wherever the game type allows them. Every
hosted type allows five basic lands and a common deck. Only Emperor
with official range refuses Planechase pending verification of CR 801.18.
A table without modes omits the field.

| Field | Mode |
| --- | --- |
| `planechase.sets` | [Planechase](../play/planechase.md) with one planar deck for the table, shuffled from the planes of these sets: at least one, each once. `First2009` is the one there is. |
| `five_lands` | Each player starts with one of each basic land on the battlefield, apart from their deck. |
| `same_deck` | Each player shuffles a separate copy of the host's list. |

Same deck works with any supported game type and its other modes. In
the waiting room only the host chooses a deck. Seated players receive
`shared_deck` with the main rows, commander names and sideboard, stripped
of notes and without collection or folder data. Changing that choice
clears readiness. On succession the new host must choose again. A rematch
keeps the shared list everyone saw, even if the host edited the saved deck.
Each seat keeps its own sleeve and playmat.
Each seat's whole `GameStaticMsg` includes `shared_list`, the registered
card indices in the three zones before shuffling, so a bridge also knows
the list on reconnect. Other games omit it. No shuffle seed or library
order is sent.

- **Which switches to offer.** `GET /info` gives `table_modes` in the same
  shape as `setup.modes`, with all supported switches on and all supported
  sets listed. An absent field means none. Check the chosen subset with
  `TableModes::supports`. The table list and the waiting room carry
  `setup.modes`. A change resets readiness. A rematch keeps the switches.
- **A gateway from before a mode drops it** and sends the room back without it.
  A client compares that answer with what it asked for. For the same reason a
  field a build does not know is no error, and a set it does not know reads as
  `Unknown`, which no table starts with: a client reads the whole table list at
  once, and one newer table in it must not cost the rest.
- **A room cannot name the cards.** The game's preset carries the modes as
  `HouseRules.modes` and the planar deck beside them as
  `HouseRules.planar_deck`, sorted, so a record holds the exact deck and a later
  build that has more planes replays it. The engine shuffles it, and its order
  is in no view, log line or fork.
- **A ranked duel plays no mode**: the preset is refused
  (`PresetError::RankedWithModes`), and `HouseRules::is_ranked` says no.
- **The engine has to know them.** One whose link revision is below
  `TABLE_MODES_LINK` (5) gets no such setup, resumed game or replay job.
  Tower and the lab have fixed rules. Local, LAN and ordinary gateway
  tables all resolve the switches through `decks::apply_room_setup`.
  The five lands enter untapped before mulligans, in addition to the
  permanents named for each seat. Each head of a Giant gets its own five.

## A mixed table

Ordinarily the host's deck names the format a waiting table goes by
(the listing's per-seat `format`). Players see a warning before joining
and in the room when their deck format differs. A mismatch alone never
refuses a chair. The Create-table sheet's Mixed template sets `setup.format`
to `"mixed"` (`baylee_core::preset::TableFormat`). It suppresses these
mismatch notices and allows Commander, Highlander and freeform decks side by
side. The separate `deck_warning` check still reports violations within each
deck's own format unless the host explicitly sets a format via `…/list`.

- **What the game runs as.** Nothing in the rules changes. The game is built as
  every room's is: each seat's commanders go to the command zone
  (`SeatSpec::commanders`, whatever the format), `GamePreset::format` is read
  off the decks as before (Commander if any deck names a commander, which the
  engine uses only for a default life every room overrides), and every seat
  starts at the room's explicit `starting_life` and free mulligans, or its own
  per-seat `life`. The Mixed template opens at 20, the basic game's life
  (CR 103.4), because no one format's number is the table's; the host can
  Adjust it, or give a commander deck its 40 as that seat's own life.
- **Which decks it takes.** The gateway validates deck rows on save and
  loads them again for the game. Format warnings alone allow play.
  An explicitly selected list and gateway card blocks still apply.
- **The wire.** Additive: `setup.format` is written only when it is not the
  default (`"host"`), so a room that never chose one serializes as before, and
  an unknown word reads as `"host"` (`#[serde(other)]`) rather than refusing
  the host's edit. No `PROTOCOL_VERSION` or `VIEW_VERSION` change: the engine
  never sees it. An older client lists a mixed table as the host's format and
  warns as before; an older host's edit (which drops the field) turns the room
  back into a host-format room.

## Starting-card cosmetics and counters (protocol 6)

`RoomSeatSetup.permanents` stays an ordered string list, now using the existing
single-copy deck-row suffix syntax without its leading count. Each line may
carry a printing UUID, set, collector number, language and finish. The room UI
shows independent badges rather than a delimiter-separated input.
`RoomSeatSetup.counters` is an optional parallel list of counter lists, one per
permanent, each entry `{kind, amount}`. Removing a copy removes its counter list.

The gateway resolves and validates the complete draft atomically. At start it
appends the chosen print to the preset print table and seeds counter placements
in `HouseRules.starting_counters` (`seat`, `permanent`, `counters`). Protocol 6
adds the corresponding protobuf messages. Old peers are rejected rather than
silently discarding starting counters. The engine validates placement bounds
and counter kinds, then applies the amounts before the opening procedure.

The host's occupied seat is ready once it has a deck and a seat token. Guest
readiness remains explicit. Listings and Start use the same predicate, including
a rematch's reserved-seat check; host succession automatically transfers this
readiness behavior to the new host.
