# Connecting to a game

[Documentation](../README.md) › [Client](../client.md)

**What this is.** Hosts, connection loss and recovery. **Normative.** **For** players and client developers.

**In short.** A lost connection starts a retry. The banner tells you what the client knows. Only the host can say whether you still have your seat.

## Hosts

The renderer never touches a socket. It talks to a `DuelHost`:

- Desktop `host::install` starts the bundled `baylee-engine-local` through
  `host::process::ProcessHost`. The local session produces the same protobuf
  seat envelopes as a hosted table. The embedded adapter serves mobile and browser builds.
- `NetworkHost` (`src/net.rs`) is a websocket to the gateway's
  `/games/{id}/ws`, drained into the same `HostMessage` stream.

Both decode with the same function, so solo play is a real test of the wire
format rather than a shortcut around it. The binary picks between them on
whether it was handed a `SeatTicket`: `BAYLEE_GAME` + `BAYLEE_SEAT_TOKEN` in
the environment; a browser is handed none. A ticket
that will not connect is a hard stop, not a quiet fall back to solo play —
somebody is waiting at that table.

A third host plays a replay: `ReplayHost` (`src/replay/host.rs`), see
`replay.md` §"Replays".

New ordinary and practice tables disable automatic loop detection. The Create
table sheet's Adjust box (under *Starting rules*) offers Off, break once
(house rule), or draw on a mandatory endless loop under the caption *Loops*,
with localized explanations and keyboard stops. The
setting follows the same room configuration and readiness rules online and
offline. The local engine selects the static policy once; restart and local
replay select the policy in the record. A desktop restart is reconstructed in
its worker; its hash is checked before any state is published or kept file is
opened for writing. Legacy fixtures and certified challenge presets retain
their explicit policy.

Desktop games start `baylee-engine-local` (with the `.exe` suffix on Windows)
from the renderer's installation or active update generation. The client and
engine check the build, variant, rules, AI, protocol and view in a bounded
handshake before transmitting a preset or saved game over their private pipes.
A missing or incompatible engine interrupts local play. Presets and tapes
retain JSON. Pipe schema 4 sends a whole `ViewFrame` snapshot to the renderer
and to each external seat so the table facts and that seat's own role
survive the positional wire codec. Resume input is bounded by the existing
256 MiB tape limit plus 1 MiB metadata, ordinary messages by 16 MiB, and record
prefixes stream in 1 MiB pieces. The renderer's accumulated record shares that
256 MiB bound, so a productive worker cannot grow the parent's copy without
limit. The UI queues at most eight commands and one
unconsumed response; overflow interrupts the game instead of losing an action.

On local tables with three or more seats, `Session::watch_after_loss`
keeps normal batching while the local player is in the game. Once that
player is out, the host yields after each house answer. The desktop
supervisor allows 150 ms between those ongoing views, cancellable on
exit, so two remaining house players cannot finish in a single frame.
The same seat keeps its original projection throughout.

The parent measures startup, unresponsive work and resident memory through
`baylee-worker`, outside the rules kernel. Thinking and renderer backpressure
are idle, not engine work. Dropping the host cancels without blocking a frame;
the supervisor kills and reaps its own child. A separate child input reader
observes owner-pipe EOF even if rules work hangs. The parent supervisor appends
new record chunks to the kept file and skips the verified prefix on resume.
Only the parent opens the settings store. Forced exit can leave multiple complete gzip members, which
the existing record reader accepts. This is process containment, not a sandbox
or a hard OS memory reservation. Local replay jobs use the same owned subprocess
and budgets, streaming bounded tape lines without opening the settings store.
Cancelling or replacing a projection terminates its worker even inside a stuck
rules call; partial results are discarded. A phone runs
the local game on a thread and a browser on the one thread a page has: neither
can start a second process.

`HostMessage::Interrupted` is a technical closure, with localized words and no
winner, loss, recent-game verdict or deck statistic. Before the first snapshot
the arrival screen offers its error exit; once seated the finish sheet explains
the interruption. Administrative closure remains separately identified.

### When the socket goes away

The client keeps the last board on screen while the seat reconnects.
`NetworkHost::redial` requests a new single-use ticket, then queues
`ResumeGame` and the seat's `SeatMind`. An attach supplies the current
projection even when the sequence in `ResumeGame` is already current.
The link stays `Connecting` until the client decodes a view on that socket.
Opening the socket or receiving a clock reply cannot release the old controls.

The old socket may have delivered the last move without returning its
acknowledgement. Discard outstanding local answers, one-shot seat settings
and unfinished batches and mana plans. No action crosses the reconnect in
either the renderer queue or the transport queue. The server sends the
current question again if the player still needs to answer. Protected ranked
seats retain Central's separate certified proposal journal and acquire
replacement bindings through the account worker.

For an ordinary playing seat, ten seconds without traffic prompts one
`ClockProbe`. Another ten seconds without a reply or other traffic closes
the transport and starts the usual retry schedule. The first view on a new
socket has a separate 40 s deadline covering the gateway's 30 s engine wait.
Spectators send no probes. See also [app suspension](../mobile/session.md#returning-to-a-hosted-game).

- **`DuelHost::link()`** reports `Down` when the retry schedule may dial.
  `Connecting` prevents parallel attempts. A socket error can end a dial
  even on platforms that send no subsequent close event. `Local` and `Up`
  settle the schedule. `RankedHold` leaves recovery to Central. `Closed`
  and `Refused{table}` are final and the bar explains why.
- **`Retry`** (`baylee-client-core/src/reconnect.rs`) starts at 0.5 s,
  doubling to a 15 s cap. The table's reconnect window can extend the usual
  twelve attempts. A foreground transition can advance the next attempt
  without resetting the count, the delay for subsequent attempts or the
  record of ticket refusals.
- **`keep_the_table_connected`** runs only in `Opening` and `Playing`.
  A finished game can close its socket without causing another dial.

The banner is drawn from `link()` every frame, **not** through
`Duel::last_error` — that field clears in `Duel::submit`, a call a
disconnected player cannot make, so the words would have outlived the
disconnection they described. It is a `Phrase` on `Duel`, so the decision
stays where a test can read it and the words stay in the overlay, which is the
only thing that knows the language.

#### What the banner may claim, and why it cannot count

The player can see how long the connection has been down. They cannot
see the exact moment the house takes the chair. Keep the banner in the
future tense. Attaching again hands the seat back even after a stand-in
has started answering.

Read the window from `GameStatic::reconnect_secs`. A missing static
frame means unknown. A frame with no deadline, or a zero window, means
the seat is held indefinitely. An ordinary gateway room accepts 10 to
3600 seconds. The configured default starts at 180 seconds, independent
of the decision clock ([clock settings](../../crates/baylee-gateway/src/clock.rs)).

- `Retry::brief` changes the wording after 8 s or at the end of the
  finite window, whichever comes first. Unknown and indefinite windows
  keep the short message. Count time in both `Down` and `Connecting`,
  since one slow attempt can spend the whole interval.
- [`Retry::exhausted`](../../crates/baylee-client-core/src/reconnect.rs)
  always requires at least twelve attempts. Unknown and indefinite
  windows add no deadline. For a finite window, wait the larger of the
  window and 300 s, plus 300 s for a possible server restart. If the
  table is known gone or four tickets were refused, only the window
  itself applies alongside the twelve attempts.
- On exhaustion report `DuelReport::Unreachable` once. A refused ticket
  on every attempt gives the sign-in message. Otherwise say the table
  cannot be reached. Keep `DuelReport::Failed` for a rejected action
  so a misclick cannot take someone out of a game.
