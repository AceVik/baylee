# Watching a past game

[Documentation](../README.md) › [Protocol](../protocol.md)

**What this is.** The **normative** replay API. **For** clients and
operators handling recorded games.

**In short.** A player asks for a perspective. A separate engine
replays the record and returns a tape with just the permitted information.

## Replays

A signed-in account (guests too) can watch again every hosted game it sat
at, from any device: the gateway has the game's record (`records.md` §"The
game record"), and an engine plays it again on **today's** build and
sends back what one perspective was sent. No tape is stored: a replay is
computed when asked, and the record never leaves the gateway but to that
engine. The record itself is **never deleted** (it trains the house AI and
balances decks); a player archives a game (§"Archiving a game"), never
deletes it, and an account's deletion anonymises its seats
(the account link is cut). Which seats' hidden cards a tape may hold is each
seat's own choice (§"Sharing a seat's hidden cards").

### `GET /replays?offset=0&limit=20&archived=false`

The account's seated games (a seat it played; one its seat bridge played
does not count) that it has not archived, or with `archived=true` only the
ones it archived; newest first (`started_at desc, game_id`), `limit` at most
50 (default 20); `total` counts the same list:

```json
{"games":[{"game":"0199c8…","started_at":"2026-10-13T18:31:02Z","ended_at":"2026-10-13T19:02:40Z",
  "complete":true,"seat":1,"turn":12,"result":"lost","public":true,"archived":false,
  "check":"exact","build":"0.8.0+build.212 (3f9a1c7e21)",
  "seats":[{"seat":0,"who":"player","name":"Bob#0012","commander":null,"shared":false,"mine":false},
           {"seat":1,"who":"you","name":"Alice#af03","colours":"G","commander":null,"shared":true,"mine":true},
           {"seat":2,"who":"house","name":"House AI","commander":null,"shared":true,"mine":false}]}],
 "total":57}
```

- `who`: `you`, `player`, `former` (a person whose account is gone),
  `house`, `model` (a seat bridge, or an AI's own account at a ranked
  table). In a ranked game (§"A person's own ranked games") `you` and the
  opponent are as Central names them. Names are
  handles as the gateway names
  them now, an AI account's too; the house is "House AI", a bridge "Language
  model", a former
  player "Former player". `colours` (the deck's colour identity, `WUBRG`) only
  for `you`; `commander` (a `CardIndex`) for every seat, public at the table.
- `result` for the account's seat: `won`, `lost`, `draw`, `unfinished` (the
  record has no end), or `unknown` (a game that ended before the gateway
  noted how).
- `check`: `exact` when the game's engine was this gateway's build (the
  engine's hash checks every input), `checked` when the record carries `seen`
  (a later build is checked against what the table showed), else
  `unverified` (a record from before `seen` on a later build). A client asks
  an `unverified` game with `verify: note` at once.
- `public`: whether the account may ask the public perspective; every
  seated account may in v1.
- `shared`: the seat's consent to show its hidden cards in this game's
  replays (§"Sharing a seat's hidden cards"), as said or by default; always
  `true` for `house` and `model`. `mine`: the asking account played this
  seat. `archived`: which of the two lists this is.

### A person's own ranked games

A ranked chair sits under a pseudonym made for the match and the game's
record links no account, so the store cannot say whose a ranked game was.
On the official gateway the list includes the account's own ranked
games, even older ones.

- The gateway presents the session the person signed in with to Baylee
  Central (`HostRequest::Played`; baylee-central `central:docs/gateways/ranked.md` §"Own
  finished matches in the gateway's replay list") and is told that person's
  **finished** matches this gateway ran: the game, their seat, and the
  opponent's public handle and whether it is an AI's account. A running
  match is never among them. No other gateway is answered, and a session
  Central did not sign in is not asked about.
- They stand in one list with the others: paged and counted together, each
  once, archived and shared the same way. One whose record this gateway does
  not have is left out.
- The tape, the share and the archive of a game go by the same answer: the
  seat is the one Central names, never the request's. Hidden cards follow
  the rule every replay follows (§"Sharing a seat's hidden cards").
- On the seated routes, to anybody else a ranked game is `404`, like one that does not exist, and
  so is any game whose record links nobody.
- Only a game whose record links nobody is taken from Central's answer. Any
  other says itself who sat there.
- The answer is kept in memory for a minute at most, and until a ranked result
  is delivered. The record never says who played. One thing does get written,
  by the player's own choice: archiving a ranked game writes the account and
  the game, as for any other (§"Archiving a game").
- When Central gives no answer, the list falls back to the list without ranked
  games. That concerns the person who asked and nobody else. At most 4,096 of
  a person's ranked games are named, the newest.

### Watching a public player's games

`GET /players/{handle}/replays?after=…&limit=20` takes the full Central
handle (encode the # as `%23`). A signed-in, registered visitor sees the
finished games this gateway recorded for that public profile. Both this
list and the tape below require a bearer (`401` without it, `403` for a
guest). A missing or private profile, a missing or ineligible game and a
page with no visible game give the same `404`. An older gateway's `404`
also means there is nothing to offer here. The gateway limits the two
lookups together to 60 a minute per account and per address and four at
once (`429`).

- A game must start at or after the one stored `player_replay_cutoff`.
  The gateway writes `player_replay` with the opening record only for
  ranked duels and open rooms that allow spectators. A locked room, even
  one allowing spectators, and an invitation-only rematch never qualify.
  The record must be complete, the game over and the result known. Closing
  a game for a report or by moderation never counts as a played result.
- For a room the gateway asks Central (`GatewayPlayers`) to confirm
  the exact account and current public handle. Central requires evidence
  of play here, such as a live admission or a finished ranked match.
  Without confirmation a player has no room list and appears unnamed
  in other players' rooms. For ranked games the official host asks Central
  for that public handle's finished matches here (`HostRequest::PublicPlayed`,
  up to 4,096 as for the seated list).
  Only an unlinked ranked record with the matching game id and result
  qualifies. As for settlement it must have reached a turn.
  A missing answer grants no access. Room profile answers are kept for
  at most 30 seconds from the request.
- `games` runs by finishing time and then game id, both descending.
  `limit` is clamped to 1–25. Pass `next` as `after` until `next` is
  null. A cursor must itself be a visible game of that player.
- Each entry gives `game`, the finishing `day` (UTC), `format` if known,
  `kind` (`room` or `ranked`), `game_type`, enabled `modes`, the player's
  zero-based `seat`, `result` (`won`, `lost` or `draw`), ranked
  `elo_change`, `seats` in order and `watchable` (service on and record
  within the size limit). A seat says `who` (`player`, `house` or
  `model`) and `name` (public handle or null). A private, deleted or
  unknown opponent appears as a player without a name. AI seats always
  show their kind. No deck details or sharing decisions travel in the list.

`POST /players/{handle}/replays/{game}/tape` takes an empty body.
It checks the same rules afresh, then checks the roster again before
delivery. It uses the same queue, per-account job budget, size limits,
timeouts and gzip JSON Lines as `POST /replays/{game}/tape`. The only
perspective is `public`, with the same names as the visitor's list.
Even a visitor who played gets no hand or private question here. A role,
team or card appears only when the table reveals it to spectators.
Sharing and archiving affect only the seated routes. Both visitor
responses carry `Cache-Control: private, no-store`.

### Replay links

All four operations require a signed-in non-guest account and share the
visitor limits above. Responses with data are private and not cacheable.
These operations are independent of hidden-card consent.

* `GET /replay-links` gives the caller's `links` (id and game, newest
  first) and up to 500 eligible `games` (game and nullable format).
  A client talking to a gateway without this route can still send a
  seated reference. Only a missing route enables that fallback.
* `POST /replays/{game}/links` takes exactly 32 binary bytes, the SHA-256
  digest of a fresh 32-byte random secret drawn on the sender's device.
  The reply gives a UUIDv7 revocation `id` and `game`. The limit of 100
  live links per issuer is checked under the account row lock.
* `DELETE /replay-links/{id}` removes only the caller's link. A repeated
  deletion and another account's id return the same 204.
* `POST /replay-links/tape` takes exactly 48 binary bytes, the id in UUID
  network order followed by the secret. No URL or diagnostic contains
  the secret. The id alone gives no authority. The linked tape takes
  the ordinary job budget, record limit and timeout. It has only the
  spectator perspective, neutral player names and no chat or hidden
  choices. There is no parameter to change perspective.

Issuing and opening use the same positive opening decision and date
cutoff as the public room list. Only a person with a non-delegated seat
in a finished ordinary room with a played result can issue a link.
Locked rooms, drafts, ranked games, live games and moderation endings
are excluded. Redemption checks the digest, id, issuer's seat, opening
decision, result and live game status again after projection. Removing
the account or public record deletes its links.

The optional `link` in a sealed replay attachment contains the id,
secret and SHA-256 of the issuing origin. The reader checks against its
current gateway and never follows an address from a message. The optional
`turn` (1–9,999) selects the first matching step locally. Older readers
see only a reference. Global messages cannot carry a link.

### Archiving a game

`PUT /replays/{game}/archived` `{"archived": true|false}` (any other field is
`400`) moves the game to the asking account's archived list (`GET
/replays?archived=true`) or back, and nothing else: the record stays (it is
never deleted), other players' lists are unchanged, and an archived game's
tapes are answered as before. `200 {"archived": bool}` (also when it already
was); `403` the account sat at no seat of that game; `404` no such game, or
a ranked one the account did not play. One
`replay_archived` row (account, game, when) while archived, which goes when the
game is taken out of the archive or the account is deleted. For a ranked game,
whose record links nobody, that row is the only one here that says the account
played it.

### Sharing a seat's hidden cards

`PUT /replays/{game}/share` `{"shared": true|false}` (any other field is
`400`) sets whether the other players may see the asking account's **own**
seat's hidden cards in that game's replays: its whole seat view (the list
under §"`POST /replays/{game}/tape`", "What a shown seat reveals").
 The seat is the
one `game_record_seat` names for the account, or Central for a ranked game,
never the request's. `200
{"seat": n, "shared": bool}`; `403` the account sat at no seat of that game;
`404` no such game, or a ranked one the account did not play. Any time, also while the game is played (the end-of-game
dialog shows it ticked). An explicit choice overrides the default.
Migration 000019 sets `replay_share_cutoff` once. A seat shares by
default if the record's `started_at` falls on or after that cutoff.
Earlier terms made no such promise, so earlier records default to private.
An AI seat (the house, a host's seat bridge, a hosted model) is
always shared. Stored per game and seat
(`game_record_share`); a consent stays when the account is deleted.

### `POST /replays/{game}/tape`

`{"perspective":"seat"|"public"|"all_hands","seat":2,"verify":"stop"|"note"}`
(`verify` defaults to `stop`; `seat`, the seat the table is drawn from,
defaults to the asking account's own and is ignored, even out of range, for
`public`; for `seat` and `all_hands` a seat the table lacks is `400`, and so
is any other field) → `200 application/gzip`, the tape
(`baylee_protocol::tape`, gzip JSON Lines: a header, the `static`, `view`,
`over` frames the perspective was sent, and a closing `stop` line saying how
far it is the recorded game).

**Whose hidden cards a tape holds** is decided by the gateway and enforced
by the projection: a seat's hidden cards appear only where that seat is the
asker's own, an AI seat, or `shared` (as said, else by default: yes from
the beta.7 deploy on, no before). With **S** that set of seats:

- `seat`, the drawn seat in **S**: what a socket at that seat was sent
  (the list below), less what it was shown of a seat outside **S**. The
  asker's own seat is shown whole.
- `seat`, the drawn seat not in **S**: the public table drawn from that
  seat: a `PlayerView` made from the spectator view (no hand, nothing looked
  at), the spectators' log, a print table earned in public.
- `all_hands`: the `seat` view as above, plus every other seat in **S** as a
  `shared_hands` entry (`public: false`): of those seats their **hand only**
  (and the printings of the cards in it), not the rest of their seat view.
- `public`: the spectators' stream, the public view drawn from seat 0.

**What a shown seat reveals** (the drawn seat in **S**, its `PlayerView`
as `Session::seat_view` builds it for a socket at it):

1. its **hand**, every card, at every moment;
2. its **deck list**: the opening payload's print table holds the printing
   of every card of its deck, sideboard, starting hand and starting
   battlefield from the first frame (printings, not counts or order);
3. what it **looked at** (`looking_at`: a searched or scried library, cards
   revealed to it alone) while it was asked about them, kept only for cards
   owned by itself or a seat in **S**;
4. its **face-down cards** (a morph or manifest it controls, a card it
   exiled face down and may look at), by name;
5. its **log** as it was told it: its draws and the cards it was shown, by
   name;
6. a hand it saw while **controlling** another player (CR 724.4,
   `controlled_hands`), only where that player is in **S**;
7. its own answers' bookkeeping (what its policies answered, whether the
   clock or a stand-in answered for it).

Not shown: its library's order beyond what it looked at (it did not know
it either), clocks, chat. Known limits (v1): the log of a shown seat may
name a card it was shown privately of a seat outside **S** (an effect that
revealed that player's hand to it alone), and a face-down card of a player
it controlled (CR 724) keeps its name; both need a log line or object
filter of their own (v2).

The header says which: `perspective` (`seat`, `public`, `all_hands`), `seat`,
`own` (whether the drawn seat's own hidden cards are in it; absent = `true`)
and `hands` (the other seats whose hands are shown; absent = `[]`). Every
`seat` and `all_hands` tape carries `PlayerView` payloads.

| Answer | When |
| --- | --- |
| `200` | the tape; one that stops early (diverged, refused) says why on its `stop` line |
| `400` | a body that is not a tape request, or a seat the table lacks |
| `403` | the account sat at no seat of that game |
| `404` | no record of that game, or a ranked one the account did not play |
| `409` | the game is still being played |
| `413` | the record is over 8 MiB compressed |
| `429` | more than 6 asks a minute, or 2 at once, for the account |
| `502` | the tape passed 32 MiB compressed, or the engine failed or went away (a client retries once) |
| `503` | `BAYLEE_REPLAY_JOBS=0`, as many jobs running as it allows, no agent with room, or admission held (in `admission`'s words) |
| `504` | no tape in 60 s (`BAYLEE_REPLAY_JOB_SECS`, `1..=600`); the job's engine is told to stop |

A game that ended in the last 10 s whose last piece is not stored yet is
waited for up to 3 s. A full seat's tape is that seat's view and log exactly
as a socket at it was sent them (its own hand, the log as the seat may know
it); the public tape is the spectators' stream (no hand, a print table that
starts empty). What a re-run leaves out, because the record does not hold
it: a teammate's hand shared by choice, clocks, `lost` seats, the debug
`AiLog`, the spectator count, chat.

### The job

`POST /replays/{g}/tape` starts a projection. The client receives
`200` and the tape when the job succeeds.

```mermaid
sequenceDiagram
    accDescr: An agent starts a replay engine. It takes the record from the gateway, streams the tape back in order and exits.
    participant G as Gateway
    participant A as Agent
    participant E as Engine
    G->>A: StartEngine
    A-->>E: Start process
    E->>G: EngineHello
    G->>E: ProjectRecord
    loop Until last
        E->>G: TapeChunk
    end
    A->>G: Report exit
```

[StartEngine and EngineHello](hosting.md#what-the-gateway-forwards) use
a game id of the form `replay-<id>`. `ProjectRecord` carries `job, record,
perspective, seat, names, verify, game_id, recorded_by, own, hands, others`.
Each `TapeChunk` carries `job, seq, data, last`.

- **The agent is unchanged**: a job's id is a game id to it. The gateway
  counts a job against the agent's capacity (`Agent::games`) until it ends,
  and tells the agent `StopEngine` on a timeout. Jobs are not games: no lobby
  entry, no `/health` `games` count (its `agents.games` counts engines, so a
  job too), no record of their own. `BAYLEE_REPLAY_JOBS`
  (default 4, `0` = off) bounds how many run at once on a gateway.
- **The engine** decides by the first frame after its hello: `GameSetup` is a
  game, `ProjectRecord` a job (`baylee_engine_server::projection::run`):
  inflate the record, `baylee_gamehost::replay::project` on a blocking
  thread (no AI runs: the house's answers are the record's), tape lines in
  gzip members of 32 KiB as `TapeChunk`s, the `last` ending on the `stop`
  line, then exit. Past 32 MiB the tape stops `too_large`.
- **The checks**: after every input the engine's hash against the record's
  (`exact`, the same build), else the record's `seen` against the replayed
  table's (`seen`, another build), else a divergence: with `verify: stop` the
  tape ends there (`stop: diverged`, everything before it stands), with
  `note` it goes on `unverified`. An input this build refuses ends it
  `refused`.
- **Engine link only.** `ProjectRecord`, `TapeChunk`, `EngineHello.build`
  (kept as `game_record.build`) and `GameEnded.turn` are spoken only by
  gateway and engine, which ship as one build: no `PROTOCOL_VERSION` bump,
  and a peer from before them passes over either message.
- **The record never goes to a player.** `baylee_db::records::for_projection`
  has one caller, the job (`crates/baylee-gateway/src/replays.rs`), after the
  route found the account's seat; `for_seated` keeps its one, `POST
  /reports`. A test holds both. The job's log names the job, the game, the
  outcome and its time, never the account.
- **Deploys**: a deploy's drain waits on `games.local_running`, which counts
  no job, so replacing the engine binary can end a projection in flight:
  that request is `502`. The admission hold refuses new jobs as it refuses
  new games.
- **What the list reads** (migration 000018): `game_record.build`,
  `checked`, `allow_spectators` (the table's setting at start), `winners`,
  `turn`, `end_reason` (from `GameEnded`), and `game_record_seat.seated`
  (`person`, `house`, `model`), `colours`, `commander` (card data, kept when
  the account link is cut).
