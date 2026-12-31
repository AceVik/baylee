# Choosing who plays a chair

[Documentation](../README.md) › [Protocol](../protocol.md)

**What this is.** The **normative** chair, lab and bridge routes.
**For** hosts, seat developers and lab operators.

**In short.** An AI chair can draw from a set of decks. A delegated
chair gives the bridge access to that chair alone.

## Several decks for an AI's chair

A chair no person sits in may hold up to twelve decks; one of them is drawn
at the start (`crates/baylee-gateway/src/lobby/pool.rs`,
`routes/chair_decks.rs`). It holds for the house's chair, a seat bridge's, a
hosted model's, a reserved MCP chair and an open one that is about to be
given to one of them.

| step | call | answer |
| --- | --- | --- |
| name the decks | `POST /lobby/games/{id}/chairs/{seat}/decks` `{"decks":[{"deck_id":"…"} or {"submitted_deck":{…}}]}` | the listing, as the host sees it |
| read them | `GET /lobby/games/{id}/decks` | `{"chairs":[{"seat":1,"decks":[{"deck_id":"…","name":"…","format":"…"}]}],"illegal":[{"deck_id":"…","legality":{…}}],"max":12}` |

- **What is sent replaces what was there.** Two decks or more are a set; one
  is a fixed deck; an empty list gives the chair back what it plays by
  itself: the deck its seat bridge brought or uploaded, else the house's.
  A bridge's deck may be another player's, so it is not held to the list
  here, where the answer would tell the host its cards: the chair is marked
  `off_list`, and the start refuses it.
- **Whose decks:** the host's own, one of `GET /decks/shared` played as it
  stands (never copied into the account), or one the host's private library
  lends (`submitted_deck`, "Playing a private library deck" above). Only the
  host names them, only while the room waits, and not at a ranked, lab,
  Tower, Adventure or challenge table (`409`).
- **Every deck is checked as a single one is**, whatever will be drawn: it
  reads, no card of it is blocked here, its printings are known, and it
  keeps to the room's list. The start checks all of it again for the whole
  set, so whether a table starts never hangs on the draw. It checks beside
  the room and not in its way: a table that changed meanwhile does not start
  (`409`, `the room is no longer ready`). A list changed later marks
  the chair `off_list` when any deck of the set breaks it. The decks of one
  room, those its bridges brought included, hold at most 2 MiB of text
  together (`413`), one body 1 MiB, and an account names decks at most thirty
  times a minute (`429`), as it starts tables, asks for rematches, picks a
  list or a format and hands a room on. A rematch plays each deck as it is
  saved now, and one that grew past the room's 2 MiB as it was.
- **A deck that breaks its own format** is accepted here as it is on a chair
  of its own, and the listing warns of it. `illegal` names those of the
  shared shelf, with the `legality` a row of `GET /decks` has and for the
  host alone, because the shelf's rows do not say. The client does not offer
  them to an AI, except where a sideboard the format has none of is all that
  is against the deck.
- **The draw** is the gateway's, from the system's randomness, each deck as
  likely as the others. It is made once per start, apart from the game's
  seed, which it neither reads nor moves; the engine is ordered with the
  drawn deck and never hears of the others. A start whose engine fails
  gives the chair its set back, and the next one draws again. So does a
  rematch.
- **What is told before the start** is the set and nothing more, because
  nothing more exists: the listing's `deck` holds the names as one line
  (`Goblins / Elves / Merfolk`, cut at 60 characters with `+3` for the
  rest) and `format` the one they share, else `freeform`. `GET …/decks` answers
  whoever sits at the table (`403` otherwise); `deck_id` is `null` for a
  deck its reader could not open. The listing keeps that line while the game
  runs. From the start the table shows of the drawn deck what it shows of
  any: its commanders, its sleeve and its playmat. The record holds the deck
  that was played, as every record does.
- **A gateway restart** keeps a running game's set for its rematch. A gateway
  from before sets, put back in place of this one, does not read the kept row
  of such a game and drops that game; every other row is as it was.
- **A seat bridge** in such a chair is told the line as its deck's `name`,
  with empty lists, while the room waits, so it may say it is ready; from
  the start `GET …/chair` carries the drawn deck. State and deck change
  together. A deck a bridge brings itself, or one it uploads, replaces the
  set only where it would replace a single deck: never one the host chose.
- **An older gateway** answers both with a `404` that has no body. A client
  then draws one deck itself, sends that one, and says that it did. It holds
  that for the room it is in and asks again when the room changes: a proxy
  can answer the same for a newer gateway.

## Lab tables

An unrated table an operator's account arranges whole, for measuring what
plays a seat (the house at a level, a trained net, a language model) against
what plays another (`crates/baylee-gateway/src/lab.rs`,
the orchestrator `baylee-lab`). Only the accounts `BAYLEE_LAB_ACCOUNTS` names
open one (`403` for anybody else).

| step | call | answer |
| --- | --- | --- |
| open it | `POST /lab/tables` `{format, seats:[{pilot:"house", level, deck} or {pilot:"chair", deck}], tag?, mirror_of?, mirrors?, free_mulligans?, starting_life?, decision_timeout_secs?}`, `Authorization: Bearer <session>` | `{game_id, chairs}`: the chairs open for seat bridges |
| hand each chair over | `POST /lobby/games/{id}/chairs/{seat}/ticket`, as [below](#a-hosts-chair-for-a-seat-bridge); the chair already holds its deck, so the bridge's own is not used | |
| start it once every chair is ready | `POST /lobby/games/{id}/start` | the host's listing |
| read how it stands | `GET /lab/tables/{id}` | `{state, tag, winners?, turn?, reason?, seed?}` |

- **Format:** `standard`, `highlander` or `commander`, with ranked's engine
  format, starting life and deck legality, so a win rate measured here
  means what it means live. The rules are ranked's, unrated
  (`ranked_duel` false), with the job's free mulligans (ranked's one when
  absent), starting life and decision clock. A chair whose pilot is gone is
  held 300 s before the house answers for it (ranked: 60 s), so a slow
  start is not measured as the house's play. Two to eight chairs, turn order
  as given, no teams. At least one chair is a seat bridge's: the engine
  plays the house only once a seat that answers over a socket has drawn its
  table, so the house alone is measured offline (`eval4`).
- **Seed:** the gateway draws it when the table is opened. `mirror_of`
  names an earlier lab table of the same host with the same format and the
  same deck in every chair (by its ranked digest), and deals this one from
  its seed: the same deal with the pilots swapped (the engine draws the
  starting player, shuffles and opening hands from the seed, never from who
  answers a chair). The first table declares how many mirrors it will have
  (`mirrors`, 0 to 7); one more, a mirror of a mirror and a mirror of a
  table that declared none are refused. No view or frame carries the seed;
  `GET /lab/tables/{id}` tells it, as a decimal string, only once the first
  table and every declared mirror have ended, so no mirror is dealt from a
  seed its host already knows. Between the games of a pair at most the host
  account and an administrator (through the export) can read the first
  game's record; a pilot holds a seat token for its own game only. The game's record holds it in its header, as every record does.
- **Nobody else:** the table is not listed, its password is a secret nobody
  holds and it takes no spectators. The host sits in no chair, so it may run
  as many tables at once as it may host waiting rooms (8) and open games
  (120 an hour).
- **Memory:** the gateway keeps the last 4096 lab tables' seeds and
  outcomes in memory only; after a restart `GET /lab/tables/{id}` answers
  `404` and a pair is played again.

## A host's chair for a seat bridge

A language model at a table is a seat bridge (`baylee-seat join`) the
host's client starts (`docs/llm-seat.md` §"A language model at your
table"). The host gives the bridge a single chair in the room. The
bridge needs no account (`crates/baylee-gateway/src/chair.rs`).

| step | call | answer |
| --- | --- | --- |
| the host asks for a chair ticket | `POST /lobby/games/{id}/chairs/{seat}/ticket`, `Authorization: Bearer <session>` (`baylee_protocol::chair_ticket_path`) | `{ticket, expires_in}`; `403` for a guest or anybody but the host, `409` for a chair that is not an open person's chair of a waiting room, `404` for no such seat or game, `429` past the limit |
| the bridge sits down on it | `POST /lobby/games/{id}/chairs/{seat}/redeem` `{display_name, deck:{name, cards, sideboard?, commanders?, format?}}`, `Authorization: Bearer <chair ticket>` (`chair_redeem_path`) | `{game_id, seat, seat_token, decide_secs}`; `401` `ticket expired or used` for any refused ticket, `403` when its host no longer hosts the room, `409` for a chair taken meanwhile, `400` for a bad name or deck |
| its mind answered its check | `POST /lobby/games/{id}/chair/ready` `{ready?}`, `Authorization: Bearer <seat token>` | `204`; `403` for a person's chair (they say ready with their session) |
| is the game on | `GET /lobby/games/{id}/chair`, `Authorization: Bearer <seat token>` | `{game_id, seat, state, decide_secs, ready}`; `401` once the token opens nothing (the host took the chair back, or left) |
| give the chair back before the game | `POST /lobby/games/{id}/chair/leave`, `Authorization: Bearer <seat token>` | `204`; `403` for a person's chair |
| send its game's bug report | `POST /lobby/games/{id}/chair/report`, the body `POST /reports` takes, `Authorization: Bearer <seat token>` | `201 {report_id}`; `403` for a person's chair (they report with their session), `400` for a `game_id` of another game or a `local_record`, `409` once the chair has sent one; as `POST /reports` otherwise (`docs/feedback.md`) |

A chair ticket is the same kind of secret as a socket's (`connecting.md`
§"Opening a socket: tickets"), in a store of its own:

- **Random**, 256 bits, kept only as its SHA-256 and looked up by that
  hash, never compared as itself; **in memory only**; at most eight unspent
  per host (the oldest gives way), 65 536 in all.
- **Single use**: spent the moment it is shown, whether or not the chair is
  still there to take. A refused one is `401` with the one sentence, so a
  guess learns nothing from which.
- **Bound** to its room, its chair and its host. A ticket for chair 2 opens
  no chair 3 and no other room's chair 2. It opens its chair only while its
  host still hosts the room: a host who leaves, hands the room on or is
  deleted takes its unspent tickets with it, and the redemption checks
  again.
- **Short-lived**: `BAYLEE_CHAIR_TICKET_SECS`, 120 s by default, any whole
  number of seconds from 1 to 600; anything else refuses startup.
- **Rate-limited**: thirty tickets per host and thirty redemptions per
  address a minute, then `429`.
- **Never logged and never in an address**: the host is handed it in a
  JSON answer, the bridge reads it off its stdin and shows it as
  `Authorization`. `e2e_chair_tickets::no_chair_ticket_reaches_the_log`
  runs the gateway at `debug` and looks.
- **Only a host signed in to an account** may ask for one: a guest is what
  the guest switches exist to bound, and a guest host's bridge still signs
  in as a guest, where the gateway takes guests.
- **Only for a language model.** The delegate's `display_name` must begin
  `LLM-` (`chair::DELEGATE_PREFIX`, `400` otherwise, the ticket not
  spent), so a host cannot seat a person, or a chair called after the house,
  on its word with no account, key or guest seat. The roster carries only
  that name: marking a delegated seat in `SeatIdentity` would be a new field
  the gateway hands the engine (`GameSetup`) and a view change, so the
  prefix is the mark.
- **An operator may switch it off**: `BAYLEE_CHAIR_TICKETS=off` (`off`,
  `0` and `false` shut it, as they shut `BAYLEE_REGISTRATION`) answers both the ask and the redemption `403` `this
  gateway hands no chair to a seat bridge`; a host's client then falls back
  to the guest door, where there is one. A host could otherwise hand its
  ticket to a person, who would sit with no account; the prefix makes that
  person a chair the table reads as a model, and the switch lets an
  operator who wants no such chairs have none.
- **Issued under the check.** The ticket is made while the lobby is held,
  in the same hold that found the caller hosting the room and the chair
  open, so a host leaving cannot fall between the check and the ticket and
  leave one its revocation missed.

**The chair it buys.** The bridge sits as the host's **delegate**: no
account is made, and none sits in the chair (`account_id` stays empty, so
every route that finds "the caller's chair" by account still finds the
host's own). Its deck comes with the redemption and is kept with the chair,
in memory, never as a deck row; it wears no sleeve or mat. The listing
shows the chair `taken`, its `player` the name the bridge sat under and
`delegated_by` the host's handle (`null` on every other chair); the table's
roster calls the seat by that name, so a bridge still finds itself called
what its mind is. The chair is ready only once the bridge says its mind
answered its check (`…/chair/ready`), and that yes is about the model, so
the host rearranging the table does not take it back as it does a person's;
the host still says go by pressing Start. The host takes the chair back by
arranging it (`POST …/seats/{seat}` with a `kind`), which ends its seat
token; a host who leaves the room or deletes its account takes every chair
it handed out with it. A rematch room copies no delegate: the chair waits
open, on its side, for the host to seat another.

#### Reserving a desktop MCP chair

`POST /lobby/games/{id}/chairs/{seat}/mcp`, authenticated with the host's
session bearer, reserves an unoccupied casual waiting chair. The host may
assign a deck ahead of time. The gateway converts a house chair when necessary and
assigns its public `LLM-MCP-Pn` name. The response is the same chair
grant as a ticket redemption. The host's desktop keeps this capability
in memory and uses it for the normal chair and game socket routes. Its
separately approved companion uses a local MCP grant.

The same operator switch and host rate limit apply as for minting chair
tickets. Guests cannot reserve a chair. A seated non-host account first
needs a matching host approval (below). The room starts only after the delegate marks readiness
using the ordinary chair ready route. A waiting MCP chair must have a legal
deck before the gateway accepts readiness.

`GET …/chair` includes `mcp_table` for an MCP seat. It carries the room
preset, clock, format policy, and numbered chairs with team and starting life.
The table projection has no account names or deck lists. The ordinary `deck`
field remains scoped to the bearer. While waiting, `PUT …/chair/mcp-deck`
assigns a submitted deck for this bearer alone and applies the room's ban list
and gateway card blocks. Each card in the main deck, sideboard and command
zone must have Implemented or Generated coverage. Both tiers may be mixed.
An agent may replace its own uploads. Host assignment
before or after pairing protects that deck on both desktop and hosted MCP
chairs. The chair status and waiting room listing mark it with
`mcp_deck_locked: true` (absent when false). The gateway checks again under
the lobby lock and rejects attempts to overwrite a host assignment with 403.
`PUT …/chair/mcp-profile` changes its name and built-in
icon under the gateway-assigned marker. Both changes reset chair readiness.

A waiting MCP chair's bearer can release it via `POST …/chair/leave`,
preserving a host delegate's deck only. During play the same call retires that
bearer and signals the engine that the house can take over. The roster
keeps its original name for disclosure. A restored game retires MCP
capabilities from the previous process incarnation.

#### Offering a local agent to the host

A signed-in participant at a casual waiting table may send
`POST /lobby/games/{id}/chairs/{seat}/mcp-offer` with
`{"action":"offer_mcp"}` or `{"action":"offer_api"}`. One offer fits an
empty or house chair. Only the player and host see its optional
`mcp_offer` in the listing, containing `id` (UUIDv7), `from` (the provider's
zero-based seat), `api` and `approved`. The host sends
`{"action":"approve","id":"…"}` to that same endpoint. Either may send
`{"action":"dismiss","id":"…"}`. These operations return 204. Approval
blocks starting with the previous house model until claimed or dismissed.
Changing host or the offering player leaving clears unclaimed offers.

The approved player claims the chair with `{"offer_id":"…"}` on
`POST …/chairs/{seat}/mcp`. The host's own reservations still take an
empty body. The gateway checks the current room, both parties, seat and
revision under the lobby lock and consumes the offer once. A host-assigned
deck prevents player offers and cancels outstanding ones. To share a deck
with another player's agent, the host may explicitly assign it after the
agent claims the chair. The offering account answers for the delegate (`delegated_by`,
session, reporting, leave). The host can revoke a waiting delegate by
setting the chair kind to `human`. The provider can release it via
`…/chair/leave`. The API flag describes the offered transport. The gateway
does not attest the local program or receive provider credentials.

**Its report.** The bridge has no session, so its language model's bug
report about the game goes on its seat token (`…/chair/report`,
`report::post_chair_report`). It covers this game only (a
`game_id` empty or this one; the gateway files it under this one), with
no `local_record`, once a chair a game (`Delegate::reported`, given back
when the feedback service did not take it), for as long as the room is
in the lobby (an hour after the game ends). The gateway passes it on as
it does a player's, under the pseudonym of the host who answers for the
chair and against the host's budget an hour (64, or `BAYLEE_REPORTS_PER_HOUR`), with this game's record, read
for the chair that played it (`records::for_delegate`: the token's game,
its chair and its host), never another table's.

**What the record says.** `game_record_seat` carries `delegated_by` beside
`account_id` (migration `m20261006_000013_delegated_seats`): a delegate's
seat has no `account_id` and the host's id in `delegated_by`, never both
(`CHECK`). So the record says whose bridge played the seat without saying
the host played it, and the link goes with the host's account as the other
does (`ON DELETE SET NULL`).

`PROTOCOL_VERSION` did not move: these are HTTP routes and additive listing
fields, and no frame changed. A client that asks an older gateway for a
chair ticket is answered `404` and falls back to the guest door where there
is one (`llmseat::door::Doors::answered`).
