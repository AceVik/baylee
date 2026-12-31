# Playing through a seat socket

[Documentation](../README.md) › [Protocol](../protocol.md)

**What this is.** The **normative** limits and lifecycle of a connection.
**For** anyone writing a player or hosting a game.

**In short.** Prepare the table before sending ready. A disconnect
leaves the chair available to reclaim. Leaving on purpose gives it up.

## Frame and byte limits

A seat socket has a burst allowance of 512 frames and then 240 frames per
second, counted across game and transport frames. Exceeding the
allowance closes the socket with code 1008. A client that downloads an update
beside a game sends its seat's socket a WebSocket ping a second, which counts
as any frame and which the gateway, or behind Central's relay the gateway
behind it, answers by itself. The lobby, spectator and chat
sockets count their frames the same way. Beneath the frames, every socket a
player opens is read at a pace, in whatever pieces a message comes: a seat's
at 512 KiB a second at most, after 4 MiB at once; the chat's at 256 KiB, after
2 MiB; the Adventure's at 128 KiB, after 256 KiB; the lobby's and a
spectator's, which have nothing to say, at 16 KiB, after 256 KiB. What comes
in one read counts for 256 bytes at least. A client
that sends more is read later and not closed, unless some 4,000 reads in a row
above the pace bring less than that. A seat or an Adventure link
within its own limits never waits, nor does a chat within what it may send at
once. An address may hold 256 players' sockets, beside the 32 of an account
or seat token. Past that the upgrade is refused with `429`.

## The curtain: prepare together, enter together

Protocol **4** separates render readiness, a scheduled entrance and permission
to play. All four messages travel inside the authenticated `SeatFrame`; the
gateway remains an opaque relay and stamps the seat itself.

| Message | Direction | Meaning |
| --- | --- | --- |
| `ClockProbe { client_time_ms, server_time_ms }` | both | echo a monotonic client timestamp with server Unix milliseconds |
| `SeatReady {}` | player → engine | the opening table, required art and render pipelines are prepared |
| `TableLoading { ready, total, enter_at_ms }` | engine → player | human preparation count and shared portal departure; zero cancels departure |
| `Curtain {}` | engine → player | the entrance has finished; play may begin |

`GameSetup` constructs the session. An attach receives statics and its own
`Session::show` snapshot without pumping AI, asking a question or starting a
clock. AI chairs do not participate in the readiness barrier. Actions received
before the curtain are dropped; settings and read-only resynchronization still
work. Readiness counts once per attached human seat.

Each socket estimates server time from the midpoint of its lowest round-trip
clock sample, using a monotonic local clock. A network client defers its
`SeatReady` until it has that estimate. When the last human seat is ready, the
server broadcasts a departure **1,500 ms in the future**. All clients evaluate
the same **1,650 ms** portal flight against that timestamp, rather than starting
an animation when their packet happens to arrive. Network asymmetry and frame
cadence bound the remaining timing error; packets arriving after departure
catch up to the shared phase.

The server keeps the barrier, AI and decision clocks closed for the entire
flight. At the arrival deadline it pumps the game, sends each seat the resulting
view and question, and sends `Curtain` last. Late reconnects receive the current
snapshot and `Curtain` and prepare their own reveal. A socket dropped during
preparation loses its ready bit and cancels any scheduled flight for everyone;
its replacement must prepare again. Cancelled or early timer callbacks cannot
open play.

After **120 seconds** without all human seats being ready, the server reports
an explicit preparation failure and ends the table. It never opens an unready
table on timeout. The client offers a return to the lobby while preparing or
showing a failure. Leaving drops the seat socket, so the remaining players see
the updated readiness rather than starting without it.

The renderer acknowledges preparation after required fonts and opening card
art have loaded (or failed into an existing constructed face), and the render
world has prepared the scene's images and pipelines across three submitted
frames. Speculative deck-art preloads are not a prerequisite. A generation tag
prevents a previous scene's acknowledgement from releasing a new table.
`Opening` renders underneath the opaque cover; only after preparation, flight
and `Curtain` does `Playing` enable input. An embedding with no renderer keeps
the headless first-view acknowledgement.

`LocalHost` and the engine-server's loopback development harness have no remote
barrier or decision clocks; they send `Curtain` with the initial snapshot. The
same client still waits for render readiness and performs its local entrance.

The curtain arrived with protocol 4 without changing the gameplay view
version. [Check the version against the table](connecting.md#which-side-checks-the-protocol).

## Reclaiming a chair

**`POST /lobby/games/{id}/seat` is the way back to a chair you are already
in**, and it is not a join. It names no deck, moves nobody, and changes
nothing another player can see; it asks one question — is this account
sitting here — and answers the same `{game_id, seat, seat_token}` a join
does, so everything downstream of a seat ticket is untouched. It answers in
`waiting` **and** in `playing`, refusing a game that is `over`, a participant
whose participation ended, and unclaimed rematch reservations, because
a running game is when it matters: the gateway keeps only a seat token's
hash, so a client that restarts has lost its ticket for good, `join` then
refuses with "you are already at this table", and the player is left watching
their own table run without them. Everything else about reconnecting was
already built and all of it hung on that one secret — the engine holds the
chair open (`Deadline::StandIn`, `Session::stand_in`, `SeatAttached`) and the
client re-dials on a schedule (`baylee-client-core/src/reconnect.rs`).

A client restarted into an update (`docs/client/restart.md` §"Restarting
into an update") comes back through this route too: it carries the
account's session across the restart and never the seat's token, and
asks for the chair it left before any other
(`gateway/tests/e2e_resume.rs`).

Asking replaces the chair's secret rather than handing out a second one. That
is the right way round: the seat's ticket is whatever was issued last, so a
copy kept by some older client cannot go on answering for a seat its owner
has taken back. The cost is that a player with the table open in two places
keeps only the newer one, which is the same rule a password reset follows.

`GET /lobby/seats` discovers the authenticated account's claimed, resumable
chairs independently of public lobby pagination or search. It answers
`{seats: [{game_id, seat, playing}]}` with at most 32 rows: running games first,
then creation time descending and game ID ascending. It contains no account
names, decks or capabilities. The client accepts at most 16 KiB, canonical UUID
game IDs, seats 0–7 and unique game IDs. After login and deck restoration it
discovers its chairs before asking for a public lobby page. A replacement
device therefore needs only its fresh account authentication; no previous
session, game ID or seat token is needed.

Protocol 36 requires `SeatParticipationEnded` from the authenticated engine
link. The gateway never accepts a client's assertion that participation ended.
An unfinished running participation blocks creating, joining, starting or
rematching another game on that gateway with HTTP 409. A confirmed concession
or elimination releases that player immediately; a house-held chair is also
released when no human remains playing. Other gateways are independent.
Both competing room starts recheck all seated accounts under the lobby lock
immediately before becoming running games. Waiting rooms alone impose no hold.

Each seat socket has its own generation. Ownership checks and engine enqueues
are serialized under the lobby lock: a delayed old attach, action, resync or
disconnect cannot replace or detach the current socket. Terminal participation
cannot acquire or exercise a seat capability again. Already queued final views
may still be delivered to its existing connection.

At a running table of three or more seats, an eliminated player can stay on
their existing socket to watch. It receives the same seat's views, with the
same visibility rules. It grants no other perspective or spectator ticket.
Binary input crossing the engine's `SeatParticipationEnded` in flight still
spends the socket's allowance and is discarded at the gateway. The session,
seat token and socket generation must still be valid. A lost or lagged stream
cannot reconnect or request resynchronization from that terminal seat.
It does not keep a stand-in timer running for an absent last player.
Closing this read-only stream emits no new connection-loss event and
hands no chair to the house. The socket drains pending final views when
the engine finishes or disconnects.
An explicit `/lobby/depart` revokes the active socket and pending admission
before handing a chair to the house. It skips seats already released by
the engine.

A `401` on a signed account request can mean the session has expired.
A seat token grants access only to this chair in this game. Exchange
it for [a ticket](connecting.md#opening-a-socket-tickets) before dialling.

`seat` in the answer is a hint. The table states which chair this is, in the
opening payload, and the client believes the table.

### Leaving, and losing the connection

Closing the application and explicitly leaving a table are different
actions. Window close, macOS Quit, an update restart,
network loss and a crash all preserve the running game's reconnect path.
A waiting room has no engine to hold a chair, so its separate grace period
still applies. The gateway distinguishes these two cases:

**Leaving on purpose.** The explicit table-leave action sends
`POST /lobby/depart` with its session. Application shutdown never sends
this request, including a direct Bevy `World::clear_all` during macOS Quit.
The gateway acts at once (`204` whether or not there was anything to
leave): it stands the account up from every **waiting room** exactly as its
own `POST …/leave` would (`LobbyGame::leave`: the room passes to whoever has
been there longest, or closes when nobody is left; every lobby feed is
pushed the change), and tells the engine of every **running game** it sits
in `SeatDetached { left: true }`. The engine hands the chair to the house at
once if another player's chair is still answered by a player, and otherwise
concedes for every chair the house holds, which ends the game.

**Losing the connection** (window or application close, a restart, a crash,
the network, a lid closed). No departure request is sent, so the gateway waits:

- *Presence* follows the sockets with no grace. Unless a seat bridge
  is playing for the account, `players_online` drops the moment its last
  lobby, social or player seat socket closes. Holding a disconnected
  player's chair does not keep the player online.
  A lobby socket is pinged every 20 s and taken for dead after 50 s without
  a word (a pong counts), so a line that vanished without a FIN is found
  too. The client holds the lobby socket on the table screen and in the
  deck builder (a player changing decks has not left their room).
- *A waiting room* keeps the chair for `BAYLEE_ROOM_GRACE_SECS` (default
  **60 s**, `1..=600`, anything else refuses startup) after the account's
  last socket closed (`departure.rs`). Long enough for a restart into an
  update, which walks back into its room, and a Wi-Fi that dropped; a
  socket opened in between cancels it, and a later closing arms its own.
  When it falls due the player leaves the room as above.
- *A running game* is the engine's (`EngineRunner::clocks`):
  - With **another player at the table** (a chair answered over a socket,
    with its socket open), every seat still here is told at once in the log
    (`LogEvent::ConnectionLost { player, wait_secs }`, "… lost the connection
    – waiting 3:00 for them to reconnect"), and the lost seat, when it is
    asked, is on the reconnect window (`Deadline::StandIn`). When it runs out
    the house plays the chair (`Session::stand_in`) until the player is
    back; their socket returning hands it back (`Session::hand_back`,
    `LogEvent::Returned`). The window is the table's
    `reconnect_window_secs`: what the room named, else
    `BAYLEE_RECONNECT_SECS` on the gateway (default **180 s**,
    `10..=3600`). It counts from the **loss**
    (`Session::reconnect_deadline_ms`; the engine arms the seat's
    `Deadline::StandIn` with what is left of it whenever the seat is asked;
    a ranked duel also counts it across losses, `ranked.md` §"Gateway-hosted
    ranked duels"),
    and every seat still here is shown it live: `PlayerView::lost`
    (`LostSeat { seat, remaining_ms }`, relative to the view like
    `PlayerView::clocks`; `None` while paused) draws a banner over the table,
    "… lost the connection – waiting 2:41", ticking once a second, then "the
    house AI plays for …" once the window is out, gone when they are back.
    The lost player's own client says which of the two it is: the house
    plays after the wait while another player is at the table
    (`Phrase::LinkStandIn`), the game is paused otherwise
    (`Phrase::LinkPaused`).
  - With **nobody else at the table** (only AI chairs, or every other
    player gone too) the game **pauses**: no decision clock, no reconnect
    window, and the house moves nothing, so the table stands at the lost
    player's question (`wait_secs: null`, "the game is paused until they
    reconnect"). The only clock is the table's hold (`Deadline::Hold`,
    `HOLD_SECS` = **24 h**): a day with nobody at the table and the house
    concedes for every absent player, ending the game. A restart of the
    gateway begins that day anew: the game goes on from its record in a new
    engine process.

`docs/client/restart.md` §"Restarting into an update" still holds: the
restarted client asks for its chair again (`POST …/seat`) inside the
window, and a paused game simply goes on.
