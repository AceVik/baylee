# Ranked play across gateways

[Documentation](../README.md) › [Protocol](../protocol.md)

**What this is.** The **normative** ranked admission, play and settlement
contract. **For** clients and ranked hosts.

**In short.** Central pairs the players and relays their traffic. A
host runs the duel. A second host can check the same play. The home
session stays open.

## Gateway-hosted ranked duels

A player keeps their original lobby and social connection. Central matches two
accounts in one format (Standard, Highlander or Commander), chooses a currently
verified host and provides the match binding. The client reaches the
host through [Central's relay](../../crates/baylee-client-table/src/net/replica.rs).
The admission is signed for this match, host and dedicated session.
On the host side, `POST /auth/ranked/login` exchanges the signed
token for a bearer scoped to `/ranked/{match_id}/play` and a relative `renew_in`
interval in seconds. During a long game, the client obtains a fresh signed
admission at that interval and presents it to the same endpoint. The original
seat socket observes the extended session immediately. Ordinary auth, lobby
routes and account endpoints reject this bearer. The home gateway session
and chat remain active throughout the duel.

On that host, `POST /ranked/{match_id}/play` takes its match-scoped bearer and
a JSON object with `format`, `cards`, `sideboard` and `commanders` in the same
row notation as the deck shelf. Each player submits only their own frozen deck.
The client and the primary host preserve the per-copy finish marker when
projecting these rows (`ranked::playable_rows`). Two otherwise identical copies
with different finishes occupy separate print slots. The marker is cosmetic
and does not enter the registration digest or the Elo pool. A row without
a marker still means a plain copy. Notes and free-form printing hints stay
out of the projection.
The host checks legality and computes the registered deck commitment before
asking Central to confirm the caller's account, seat, format and commitment.
Before play it rechecks both decks against one current catalog snapshot,
including commanders and sideboards. A missing verdict or incomplete script
blocks play. A failure at this joint check omits all card details because
either player can trigger it.
It returns `202` while waiting for the second registration. Both players retry
the same request until it returns a normal `200` seat grant. The player then
uses the selected host's seat ticket and game socket. To resume, it uses a fresh
ranked admission and sends `{"game":"<bound game UUID>"}` to the same ranked
play endpoint. The host rechecks the exact assignment, commitment and account
with Central before reissuing the game seat.

A host answers a deck it does not take with `400`, and with nothing else: the
relay hands on only the status, and `400` is the one the client tells apart
from every other failure (`baylee_account::SeatRefusal::Deck`). No game exists
then. The client gives the match back at once, which Central voids without a
rating while that player's seat is unclaimed, and does not ask for a seat in it
again. After the joint check both seats are claimed: such a match runs out at
Central, just as unrated.

### Checking a deck before the queue

A player's home gateway may have no card table, or an old one, and it has no
part in the match. So a missing table keeps no deck out of the queue. (A deck
the home table calls illegal is still not offered on the ranked desk.) The
client decides in this order (`baylee-client`,
`lobby/ranked/native/deck.rs`):

1. What is wrong with the deck by itself (size, copies, commander, colour
   identity, an unfinished card script) is refused at once.
2. The official gateway of the account's Central is asked. Its answer decides.
3. Without an answer the home table counts for what it knows to be broken.
4. A deck nobody could check is queued. The host checks it before a game
   exists.

`POST /ranked/check` takes the body of `/ranked/{match_id}/play` (`format`,
`cards`, `sideboard`, `commanders`), needs no session and keeps nothing of it.
Every gateway answers it from its own table with the host's own check:

```json
{"legal": false, "problems": [{"kind": "banned", "card": 42}],
 "unknown": [], "incomplete": null, "reason": "Sol Ring is banned in ..."}
```

`problems` are those of `docs/play/banlists-and-formats.md` §"Built: the check" in registry
indices, `unknown` the
cards without a verdict, `incomplete` the first card whose rules are not all
there, and `reason` an English sentence for a reader that knows none of them.
`400` is a body that is no ranked deck. `503` is a gateway without a card
table: it cannot tell, which is not a refusal. An address may ask thirty times
a minute, eight checks run at once, and past either the answer is `429`. A
gateway before 0.5.4 answers `404`, which a client takes as no answer.

A gateway offers itself to Central as a match host only while its table has
verdicts for all three ranked formats. While the table is empty its offered
capacity is `0`.

No waiting room is exposed. The host freezes two human seats, both decks and
the preset, binds one PostgreSQL game UUID at Central, and orders at most one
engine. No user owns the table or can configure its rules, delegate a chair,
or start a rematch with the ranked assignment. After both clients finish
loading, a deliberate departure or expired decision clock concedes through
the rules engine. The ranked preset gives every question five minutes
(`HouseRules::ranked`, `RANKED_DECISION_SECS`). At a single host the
engine counts them. Every seat has one free mulligan in every format
(`free_mulligans: 1`). A person playing an AI account sees no clock.
The host asks Central which seats AI accounts hold
(`HostRequest::AiSeats`, bit 0 for seat 0; a Central that does not know the
question refuses it, and every seat stays on the clock), puts the person's
seat on the idle guard (`HouseRules::ranked_with_ai_seats`,
`idle_guard_seats`), and only a question left unanswered for thirty minutes
(`IDLE_GUARD_SECS`) concedes for them. The AI keeps its five minutes. A
dropped connection has a reconnect window of one minute. When both
connections are lost the host waits for recovery, then closes the abandoned
game without awarding either seat a win.

**A ranked clock counts across a reconnect.** For each seat and each question
the host's engine adds up the time on the decision clock (or the idle guard)
and the time on the reconnect window. A player who comes back is on what is
left of the five minutes, and one who goes again is waited for as long as is
left of the minute; `PlayerView::decision_remaining_ms`, `clocks` and `lost`
carry the same numbers. A player who comes back with less than fifteen seconds
has fifteen (`BACK_SECS`), once for a question. The next question starts both
whole. The window still counts from the loss, so a player who was gone before
they were asked is not waited for longer; what they were gone before that
question is not taken from it. While both players are away neither clock runs,
and a restart of the server starts both whole. This is the engine's
(`EngineRunner::clocks`, `driver/allowance.rs`) for a match one host runs;
Central counts the clocks of one that two hosts run together (§"Engine control
for a protected ranked assignment"). At every other table both clocks start
whole after each loss.
The clocks are no input of the engine: the record says what was answered and
who came and went, and replays the same.

**A ranked seat notices a dead connection itself and dials until the match is
over.** A socket can stay open for minutes after its route is gone. Where one
host runs the match the client probes it as it does at any table
(`ClockProbe`, echoed through Central's relay). Two hosts answer no probe:
there the client compares what it was shown with the position in Central's
`SeatStatus`, which comes over another connection, and dials again when a
certified move has not arrived for ten seconds (`Binding::overdue`). A host
that refuses the seat of a running match, for whatever reason, is asked again
with the usual backoff; only before the game does a refusal wait for the
player.

The gateway advertises eligible engine capacity to Central every 20 seconds.
A single PostgreSQL session lock owns ranked launches and recovery in each
gateway schema. Only a completed, authenticated engine record with a valid
terminal turn and winner seats supplies a result. The host retries delivery
across Central failures and gateway restarts. An interrupted launch, failed
loading or aborted engine releases the assignment without charging either
player a loss. A running match is not interrupted by a restart: it is resumed
from its record, as long as the gateway is back within the
five minutes Central waits for a single host. The game-over view on each connected player's seat socket
comes directly from the engine. Central publishes the resulting ratings.

### Friends at a ranked duel

A [named visit](watching.md#watching-a-friend) uses the home sessions of
the player and visitor. The ranked aliases still belong only to the match.
The single host asks Central over its authenticated `POST /v1/native`
connection with `operation: "ranked_watch"`, `match_id`, `game` (both
16-byte ids), `player` (a home `SeatProof`) and `viewer` (another such
proof, or `null` for the offer). Only `{"result":"ranked_watch","allowed":true}`
confirms it. Central must match the host, active assignment, game and seated
player. With a viewer it also checks a current friend outside the seats
and blocks both ways with both players. It returns no opponent identity
or reason. A Central without this operation leaves ranked visits closed.

The host keeps the offer in memory. The public stream has no input to the
match, clocks, journal, settlement or replay. Only seats seal the ranked
log. Two-host play certifies seat projections alone and offers no visit.

### An update and the ranked matches that run

A gateway that replaces itself (`docs/guide/gateway.md`) keeps its ranked
matches. It offers its new engine at once and finishes each running match on
the engine that began it.

- **One gateway.** The restart waits for the end of the match, for a day at
  most (`docs/releasing.md` §"Who else takes it"). Where it is restarted all
  the same, or for any other reason, the match is resumed from its record, as
  above. Both players then have five minutes to come back
  (`RETURN_SECS`), counted from when their engine is ready again and not from
  when the first of them returned, who reads how long the other is waited for.
  Whoever was back and goes again is on the table's own window. A client dials
  for ten minutes at the least (`Retry::RESTART` on top), unless the server
  answers that it has no such table, or refuses the seat four times.
- **Two gateways.** One host of a match may be away for as long as the other
  one is there. So the two must not restart together, and a gateway restarts
  for an update only while the other host of each of its mirrored matches is
  connected. Both decide without speaking to each other: time is cut into
  windows of five minutes, and a hash of the match and the window says which
  of the two hosts has that window (`ranked/turn.rs`). A restart begins only
  in a window's first three minutes. After thirty minutes the gateway stops
  waiting for its turn, and for its partner after a day.
- **What a restart would end or tear.** A match still being set up, one on an
  engine that cannot resume it, one this gateway plays alone, and any other
  game that is not kept hold the restart back. While an update is ready and
  such a game runs, the gateway offers no ranked capacity, so it empties.
- **The same opening, byte for byte.** Both hosts of a match vote on what their
  engines did, and a difference ends it as disputed. So an engine that takes a
  match up again is given the very bytes the first one was: for one gateway
  those in the record's header, for two those in `ranked_run.opening`. Only the
  build that began the match may make them again from the decks. Any other
  gateway without them votes on nothing, not even against the match; its place
  is empty when its lease ends, 45 seconds at most, and the other host leads
  and gets a new second one (`ranked/replicate/inbox.rs`, `table`).
- **A match that cannot go on.** One this gateway played alone is given back
  to Central without a score within seconds when its record or its opening is
  not there, or when the gateway's own agent comes in without its engine. A
  gateway whose agents its operator starts waits 160 seconds for another one
  that has it. Central lets no host give a mirrored match back; without either
  host it ends the match after five minutes.
- **What a returning player is told.** Central ends a match without a score
  when its only host answers `403` with the error `no matching ranked seat` to
  a player who comes back. Those words are part of the protocol, and this
  gateway says them only of a game that is over or gone. A kept game is back before
  anybody is answered. Until this gateway is the ranked host again it says
  `503`; then it gives the chair, also while the game waits for its engine. A
  game Central knows and this gateway has yet to begin is waited for. Where a
  crash cut its start off it is `503`, until the decks are submitted again or
  the match is given back after 90 seconds; the client only asks for its chair
  once Central names a game, so for its players it is the latter. When Central
  refuses the player, that is `401`, `409` or `503`.
- **Recovery requires support on both sides.** For a ranked duel on
  one host the engine needs [link 4](connecting.md#engine-link-revisions)
  or later. The gateway must have kept the opening and the match. Central
  must keep a running match when its host offers another build
  (`central:docs/gateways/ranked.md` §"A host that comes back updated"). Deploy
  that support at Central first. Finish any duel that lacks recovery
  data before updating its gateway.

### Engine control for a protected ranked assignment

On the authenticated engine link, `RankedEngineSetup` selects a dedicated
runner. The two processes require the same logical game UUID, frozen preset,
roster and clean, revision-stamped `StandardLoops` execution identity. The
versioned ranked compatibility key includes the build revision, rule and
feature identities, and card registry. The opening is position zero. Each process initially returns only
its private `RankedEngineVote`.

A `RankedEngineStep` carries the generation, next journal position, command
UUID, source, seat and exact operation bytes. A seat can submit its ordinary
encoded `PlayerAction` or `SeatSetting`. The command carries no session or
seat token. Central's authority can supply a clock ruling bound to the
affected seat's outstanding decision. A stale ruling or an illegal player
choice yields a negative vote at that position. A conflicting retry, journal
gap or invalid commit terminates the execution. The gateway can rebuild it
from the certified prefix. Socket loss and local time passage produce no
autonomous gameplay.

The protected preset allows 300 seconds per question and 60 seconds to
reconnect, and Central counts the same numbers. Central starts the decision clocks after both engines certify
the opening and both admitted clients report their game sockets. Each native
account and the primary report presence every five seconds. A shorter
reconnect clock requires both sources to agree that the seat is away. The
same question keeps its spent decision time and its accumulated away time
through reconnects and the opponent's moves. Both seats can owe different
questions simultaneously. When both leave for 60 seconds, either initial
admission fails to complete within 60 seconds of healthy observation, or two
deadlines expire together, Central closes the match without rating it.

Central pauses elapsed time during an authority outage and refunds time
after the last bilateral heartbeat on recovery. Before ordering a concession
it requires both assigned executors to renew their leases after observing
the deadline. It writes one authority input with the seat, question identity
and reason. Both engines reproduce the concession before settlement. The
native seat status exposes rounded seconds for the two public clocks and
whether they are running.

Each engine binds its evidence to the complete setup and the preceding
evidence with SHA-256. An input adds its identity, source and exact bytes, the
private record produced by the engine, its replay checksum, pending decision,
both seat observations, per-seat decision-clock anchors and actual terminal
outcome. Both human seats may owe an opening decision simultaneously.
Certifying a move requires an independent host vote through Central. These
private votes and the original record remain on the service plane.

`RankedEngineCommit` authorizes release of the staged position and carries
Central's journal commitment. The primary wraps each ordinary player frame in
`RankedSeatProjection`, binding its content to that generation, position and
commitment. Each wrapper travels in the entitled player's `SeatFrame`.
A standby releases no seat frames. During recovery a fresh primary consumes
the original positions under the new generation and commits them silently.
After it catches up, `RankedEngineSnapshot` supplies the requested seat with
its roster, curtain, full projected state, log and current choice. A pending
uncertified position also holds reconnect snapshots. A duplicate commit
produces no second batch of frames. Central settles the independently
attested terminal outcome.

The [two-engine design and replay
evidence](../history/2026-12-30-proposals/ranked-replication.md) describe
the failure domains and the independent deterministic replay test.
