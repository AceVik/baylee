# From loading to the first turn

[Documentation](../README.md) › [Client](../client.md)

**What this is.** The cover, preparation and opening hands. **Normative.** **For** players and client developers.

**In short.** Decide what to keep while others look at their hands. The table opens together. Keep local preparation separate from the host’s decision to begin.

### Everyone decides their opening hand at once

Before turn 1 every seat is asked its keep-or-mulligan, and then its bottom
cards, at the same time, and turn 1 begins when the last seat has kept (a
house rule over CR 103.5's turn order; the engine's mulligan says so). The
view carries it from `VIEW_VERSION` 32: `PlayerView::deciding` is the seats
still deciding, empty from turn 1 on, and while it is not empty `awaiting` is
per view — this seat while it decides, nobody once it has kept — and
`decision_remaining_ms` is this seat's own remainder or nothing
(docs/protocol/clocks.md §"How long a seat has left (view version 25)").
Three readers follow.

- **Who the table waits on is one predicate.** `board::is_awaited(view,
  player)` reads `deciding` while it is not empty and `awaiting` otherwise.
  The mat's rim (`Standing::Asked`, through `SeatPod::is_awaited`) and the
  seat bar's caret both call it, so before turn 1 every seat still deciding
  glows and wears the caret at once. Read off `awaiting` alone, a seat that
  had kept saw a table waiting on nobody.
- **A seat that has kept is told who it waits on.** A host sends each seat
  only its own question and `flush_outbox` drops the interaction once the
  answer is sent, so from its keep until turn 1 a seat holds no question and
  the shelf stood empty over a hand it could not play yet.
  `Prompt::after_keeping` reads the view instead: "Waiting for {name}" for
  one seat, "Waiting for {n} players" for several (the carets say which).
  `Duel::headline` is the one chain — the cast chooser, else the question,
  else this — that the ledge draws and the overlay rebuilds on.
- **The clock needed nothing.** `DecisionClock::sync` already counts only
  when `awaiting` is this seat, which in the window is this seat's own
  question; a seat that has kept is shown no other seat's clock, because with
  several running a bare number would not say whose it is.

Two readers of `awaiting` are left alone on purpose: the stack panel's
"waiting for" line, because the panel is only drawn over a non-empty stack
and there is none before turn 1, and `compute_owed_plan`, because no payment
window opens before turn 1 either. Against the house offline none of this is
visible: the house keeps for its chair before the first view is sent, so the
wait only appears at a table of two or more players.

### The table opens for everyone at once

A networked table does not start until every seat has drawn it
(docs/protocol/seat-socket.md §"The curtain: prepare together, enter
together"). The client's half:

- **It prepares the lineup behind the cover.** The room, local deck and
  Ranked handover let the client start layout and load art early. The
  validated local room (including one-click duels) and a Ranked pairing
  with both identities can appear before the first engine view. Other
  provisional seats wait for the authoritative list before reveal. The
  client gives optional profile, deck and picture reads up to one second
  after receiving seats. A failure keeps the ordinary fallback. A late
  reply can update the existing slots without restarting the entrance.
- **It leaves five seconds to read.** The lineup dissolves in as one group.
  Five seconds of reading time start after that entrance. For a fresh network
  game, the client can signal readiness after 3.5 seconds and the server's
  1.5-second lead covers the rest. Local games, early curtain messages and
  rescheduled starts share the earliest departure time. The portal flight
  follows. Errors and cancellation remain available without this wait.
  If a late network seat sees an open curtain and its own decision clock
  already running before its first ready, it resumes with a short dissolve
  instead of replaying the opening.

- **It says so after rendering.** `arrival::prepare` calls `DuelHost::ready`
  after fonts, visible card textures, GPU images/meshes and render pipelines
  are prepared (`Duel::ready_sent`). A fresh `Static` before the table opens
  invalidates the previous acknowledgement. `poll_host` retains first-view
  acknowledgement only for an embedding with no renderer. The table's own
  shaders come to the renderer one a frame (`pipelines.rs`): a browser and
  macOS translate every shader that became due within the frame, and a dozen
  at once stopped the picture. Where only pipelines are missing and their
  number has stood still for 15 seconds, the table opens without them and the
  log names them (`arrival::Stalled`).
- **It enters on server time.** `ClockProbe` estimates the server clock;
  `TableLoading` schedules the shared portal after all human seats are ready.
  `Opening` draws the covered table and holds input throughout the flight.
- **It holds, and does not drop.** Before `HostMessage::Curtain` the engine
  reads nothing a seat sends, so `flush_outbox` keeps the outbox until the
  curtain arrives (`Duel::curtain_up`) and sends it on that frame. The outbox
  is not empty that early: `run_autopilot` sends the standing ability orders
  as soon as there is a view. No question arrives before the curtain, so a
  player has nothing to answer until then.
- **It never closes again.** `curtain_up` is cleared only by the
  `Duel::default()` a new game starts from. A reconnect or a lag resync
  leaves it set.

`LocalHost` sends `Curtain` last in its first batch: one seat, nobody else
loading, no clock.

### Prepared startup and table entrances

`arrival.rs` owns a persistent full-screen cover across lobby/table camera
handoff. Startup waits for all nine shipped fonts, terminal results of the
initial saved-gateway probes and optional auth-config request, and renderer
preparation of the login behind it. A failed gateway probe is a terminal result:
the login can show that gateway as unavailable and still offer offline play.
Auth configuration has the same bounded timeout as the gateway probes.

On macOS an AppKit panel draws the sky, mountains, logo and renderer
milestones while Metal warms up. The login cover carries the same theme
through gateway and scene preparation, with a shortcut hint. Real events
advance the indicators. The music waits for the visible window and the
first submission callback, with a recovery timeout for an occluded drawable.
The login reveal starts only once the native cover has stepped aside.
The orbit opens, the landscape appears from the edges and the logo moves
to the measured position and size of the login mark. Reduced motion fades
the stationary logo away before revealing the form.

For a game, the cover appears on the frame that grants a seat. The actual table
renders beneath it in `DuelPhase::Opening`; required opening art must either
arrive or produce its established constructed-face fallback. GPU image/mesh
preparation and pipeline completion are acknowledged from `RenderApp`, tagged
with a scene generation and checked across three submitted frames. Only then
is `SeatReady` sent. Server timing and the strict multiplayer barrier are
specified in `docs/protocol/seat-socket.md` under “The curtain: prepare together, enter together”.

The original `loading.wesl` draws a suspended brass instrument, etched rings,
converging particles and three readiness lights. The shared portal accelerates
into that centre and reveals the already rendered destination. The particles
are placed once a frame on the CPU (`client-core::passage`), which also tells
every column and row of the picture which of them it can show. The same UI
material briefly covers the roster during its entrance and exit so every
slot fades together. This needs no extra render target or blur.
It stops drawing after entry. Reduced motion keeps the artwork still and uses
a fade over the same synchronized interval. Text is in the regular EN/DE phrase
catalogue. A preparation failure offers return to the lobby; Escape works
throughout preparation. The ordinary short-request veil remains debounced.

The table cover introduces the whole seated roster. The viewer stays on the
left of the instrument. Up to four players fit on each side. When the roster
changes, compare at most 128 placements in order of fewest split teams, most
balanced columns and then seat order. An unassigned player counts as a side
of their own. Seven against one can spill across the instrument, so each
player keeps their team label and colour on both sides. The display uses
the table's public seat roster, Central's public player standings and portraits
when available, and deck names and formats published by the waiting room.
Ranked shows both seats' match-scoped deck titles and exact standings
from Central. Only the local seat can use its queue preview while waiting.
The cover and hover card receive no opponent deck lists or card identities.
Portraits, ratings and deck information can settle while the cover is
up. None is required for entry. Own render readiness and the confirmed total
are shown separately, with the shared departure countdown once scheduled.

The `dev-control` `/state` response includes `loading` with destination,
milestone, ready/total, monotonic departure, progress and error, allowing
screenshots to be matched to actual preparation rather than a guessed delay.
The offline `POST /seed` preview accepts `arrival_preview: "seats:12132000"`
with optional `arrival_names` and `arrival_teams` arrays. Team numbers run
from one to eight and zero denotes an independent seat. Release the held
cover with `arrival_preview: "clear"` before waiting for a settled screen.

**A pin does not hold an image in its store**. The cover pins
every image and mesh it waits on with a strong handle, and that stops a drop,
not `Assets::remove`. A table opened at a phone's size sat on *"Der letzte
Feinschliff"* for ever (3 of 4 starts at 844 × 390, either scale factor):
its slab widens from 40.2 to 46.2 once the phone's layout settles, the felt
was recut under the cover, and the recut *removed* its old vein image. The
render world dropped the `GpuImage` with it, and the acknowledgement waited
for an image that no longer existed — resizing could not help. The recut now
only replaces the handle (the old points go with their last handle), and
`prepare` stops waiting on an image the store no longer holds
(`Prepared::forget_the_gone`), so no later removal can hold a cover up.
