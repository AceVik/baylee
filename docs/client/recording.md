# Reading and recording frames

[Documentation](../README.md) › [Client](../client.md)

**What this is.** State observations and capture commands. **Normative.** **For** test authors.

**In short.** Use the state the client received and the draft it shows to explain a picture. Check actual sample times before treating a gap as a rendering fault.

`/state` is deliberately the *client's* answer and not the engine's — the view
it last received, beside the interaction state it built from it. A disagreement
between the two is exactly the class of bug the endpoint exists to show, and
one a screenshot cannot report.

Four of its fields are there because they answer silently. `outbox`,
`mana_run` and `ability_menu` all look exactly like "the key did nothing" — an
action queued but never sent, a mana run that owns the next few keys, an
ability chooser that swallows the keyboard whole. `departing` is the opposite
problem: it counts the cards playing their way off the table, and they are gone
in half a second, so a caller that wants to photograph one has to be told when
to look. It also answers a question no screenshot can — whether the exit path
ran at all — and that is what it was added for. Three runs failed to catch a
graveyard sink before `departing` said, flatly, that the count never left zero;
the cause was that a card going to a pile is never stale in the first place.

`cast_menu` and `cast_answer` are one more of the same, read at its two ends.
The cast chooser swallows the keyboard exactly as the ability sheet does, so
without the first a standing chooser is indistinguishable from a click that
did nothing. The second is the way the player picked, and it travels through a
whole mana run before it is spent — several round trips with nothing on the
screen to say so — which makes it the only way to tell "the evoke was chosen"
from "the engine picked for us again", the distinction `casting.md` §"Which
way to cast it is asked before anything is tapped" exists to make.

`shelves` is the fifth, and it answers a different kind of question again: not
a state that hides, but an *arithmetic* a picture can only ever suggest. A
seat's bar is placed by projecting its mat's ledge corners rather than by a
layout pass, so "the bar is in the wrong place" is a claim about numbers — the
centre the box is hung on, the projected length and depth of that ledge, and
the `ink` the depth has to be able to hold — and the route reports the numbers
the placement was actually made from, in the same logical pixels `/pointer`
takes. A mat's shelf whose `ink` is close to its `depth` is a bar about to stand on
the creature lane behind it. It was added to settle exactly that question: a
duel's bar reported `mid_y` 605.9 over a depth of 49.0, while the screenshot
put the drawn ledge at 560..611 and the bar's ink at 591..620 — so the drawing
follows the model to the pixel, and it is the projection that disagrees with
the mat under it.

`cards` is the sixth, and it exists because of what driving this client
actually costs: **finding a card to click**. It is every card drawn on the
table, with its object, the name the board model gives it, and
`at_x`/`at_y`/`w`/`h` in the same logical pixels `/pointer` takes. `at_x` and
`at_y` are the box's **centre**, not its corner, here and in `buttons`: send
them to `/pointer` as they come. A driver that added half of `w` and `h` to
them clicked beside `Keep` and sat in the mulligan for six minutes. The
box is measured from the transform `glide` has the card at *this* frame, and
through the card's own four corners put through that transform — so a card
mid-flight reports where it is rather than where it is going, and a tapped
permanent reports the wider, shorter box it really covers. The height a card
is drawn at is not part of it: `CARD_LIFT` moves a card 0.14 px at a duel,
which is why aiming at the felt underneath has worked all along. Before this,
a click meant three lookups — the object out of the view, the lane out of the
board, the pixels off a downscaled screenshot — and all three again after the
lane repacked.

`buttons` is the same answer for the HUD's controls: the prompt bar's answers
by name (`Yes`, `No`, `Keep`, `Confirm`, `DeclareNothing`, `Step(1)`) and the
ability and choice rows by index, which is the handle those two carry
themselves because both are rebuilt from the current `LegalActions` when
pressed. A pointer harness needs a button's position the way a keyboard one
needs its action, and reading it back beats measuring it off a screenshot for
the same reason `cards` does. The shelf's switches are in it as `kind: "switch"` with
`on`, and `tooltip` is the bubble that is up, its `lines` and its `rect`, or
`null`.

Browser rows join that same measured list as `kind: "browser-card"`, with the
object slot in `object` and `label`; the search field and decline control use
`kind: "browser-control"` with `Filter` and `Decline` labels. Their centres and
sizes come from the actual computed UI nodes in logical pixels, not from a
second layout model. A mixed battlefield/stack target sheet can cover the table
card, so using that card's `cards` coordinates would click the sheet instead.

## Inspecting a choice

Read the current row coordinates, narrow the list through the measured filter
when needed, and answer with its actual Confirm button.

`browser` reports `open`, `typing`, `filter`, `for_choice` and `dismissible` from
the panel's own model. It distinguishes a key intercepted by text entry from
one reaching the choice; a photograph of the same pinned sheet cannot. Both
these diagnostic additions exist only with the `dev-control` feature and its
loopback runtime opt-in, not in a shipped Client build.

An ability row also says what it reads: `words` (the whole sentence the row
draws, cost and all, or the one-line name of a row the card prints nothing
for; `null` for neither), `head` (the cost column as drawn) and `source`,
where the words came from: `localized` (the player's printing), `oracle` (the
compiled English), `token` or `none` (the CR 305.6 tap, a grant whose
grantor is hidden, a sentence the count guard refused; also a pour pip, which
draws a colour and no words). A prepared cast reports the spell's name and
text and where they came from; a grant its grantor's name and sentence, and
where the sentence came from. All three go through the sheet's own doors,
`cardtext::said`, `abilities::printed_words`, `abilities::prepared_words` and
`abilities::grant_words`, so the field cannot say German while the row draws
English. Before them, "is this row
localised" was a screenshot and a reader of German.

It was built, though, on a claim that turned out to be false — that a yes/no
question has no keyboard answer at all, `docs/dev/observed-faults.md` 36,
since withdrawn. `Y` and `N` answer one. What did not answer was `POST /key
{"name":"Y"}`: the harness spells a letter `KeyY`, and a refused key is a
`200` with an error in it. The field is kept because it earns its place
either way, and the story is kept because the next tool built to get past a
wall is worth asking that question about first.

`sources` is the newest, and it is here because the field beside it was a
number that could refuse nothing. `reachable` is a *count* — how many cards in
hand this client is offering to tap lands for — and when it comes back lower
than the board says it should, the count cannot tell you whether the planner
refused the costs or never saw a land to pay with. Those are two different
faults in two different crates, and on #127 the pair cost three round trips
and four probe arms to separate. `sources` is the list the count is derived
from: one row per permanent the client believes it may tap, with the object,
which action taps it (`Intrinsic` for the engine's CR 305.6 shortcut,
`Ability(n)` for a printed one), the colours it may make and how much. It is
built through `manasources::sources`, the same call `fn reachable` makes, so
the endpoint cannot photograph a list nothing acts on.

It is `null` rather than `[]` when no priority question is standing, and the
difference is the whole point: an empty list is the client saying it has
nothing to tap, and `null` is the client not having been asked. Read beside
`interaction.pending.Priority.legal`, the two answer the question this route
exists for in one read — the engine's enumeration on one side, what this
client made of it on the other, and a shortfall attributable to exactly one
of them.

`armed` and `interaction.assignments` are the last two, and both answer a
question that looks like silence. `armed` is the tap that has been made and
not sent: there is no undo in the engine, so the first tap on anything
irreversible only arms it, and a caller that does not know that reads the
*second* tap as the one that did nothing. `assignments` is the pairs a combat
declaration is being built from, beside the `focus` they are aimed at —
necessary because `selected` is **empty** in both combat modes, an attack and
a block being pairs rather than a set. A caller watching `selected` watches a
whole declaration go together and sees nothing move.

`pay` is the payment's draft while one is drafted ([the payment draft](payment.md)),
`null` otherwise: the slots of the taps the player `chosen`, the
`suggested` ones beside them, the `struck` sources, and how many symbols
are still `open`. A click on a land while a spell is armed changes these
and sends nothing, which a caller watching `outbox` alone would read as a
dead click.

`focus` is combat's own, and `aim` is the same question asked of every mode
that has an answer to it — including the row a dialog's keyboard is standing
on, which `focus` is silent about because `Interaction::combat_focus` returns
`CombatFocus::None` outside the two combat modes. Both are reported rather
than the second in place of the first: `CombatFocus` says whether the thing
aimed at is a defender or an attacker, and `Pick` drops that. Without `aim`,
proving that a key moved the focus inside the zone dialog takes two
screenshots and a pixel diff, which is what it took the once.

### Recording real render frames

A native `dev-control` client can sample its rendered window through Bevy's
`Screenshot` observer. Start it normally, then use the native Rust helper. GIF,
lossless animated WebP, and Baseline H.264 `.mp4` video encoding (`I_PCM` + `P_Skip`)
run locally in pure Rust; neither Python nor an external encoder is required:

```bash
cargo run --profile tools -p baylee-tools -- recording record --duration-ms 3000 --fps 15 --format all --diff
# Or start (with optional "video": true to emit recording.mp4 + recording-step.mp4 on the worker),
# perform a /pointer or /key action, then poll separately:
curl -s -XPOST http://127.0.0.1:28770/recording/start \
  -H 'Content-Type: application/json' -d '{"duration_ms":3000,"fps":15,"video":true}'
curl -s http://127.0.0.1:28770/recording/status
curl -s -XPOST http://127.0.0.1:28770/recording/stop -d '{}'
# The helper also exposes status and stop/cancel:
cargo run --profile tools -p baylee-tools -- recording status
cargo run --profile tools -p baylee-tools -- recording stop --cancel
cargo run --profile tools -p baylee-tools -- recording encode /tmp/baylee-recording-UUID --format all
```

Use the returned `recording.directory` (the platform's temporary directory,
not necessarily `/tmp`). Start answers `starting`, then status shows
`capturing`, `draining`, and finally `complete`, `cancelled`, or `failed`.
Stop answers immediately; poll until draining finishes before encoding.
`record` polls for completion and encodes automatically; Ctrl-C cancels capture
and preserves already saved frames. `--port` selects another loopback port.
A 30-second drain grace period bounds the wait after the requested duration.
`reason` distinguishes duration, manual stop, cancellation, size budget,
resize and failure. As with the other routes, inspect JSON `error` even on
HTTP 200. These three routes require the indicated verb, one loopback Host,
no Origin or Sec-Fetch headers, and at most 1 KiB of strict JSON; unknown
start/stop fields are rejected. The whole harness bounds HTTP heads to 8 KiB,
bodies to 16 KiB, and socket reads/writes have timeouts.

Only one recording runs at once. `duration_ms` is 1–30000, `fps` is 1–60,
and their product may request at most 900 nominal samples. There are two
outstanding permits total, covering renderer readback, the bounded writer
queue, and the PNG currently being written. A frame may contain at most
32 MiB of RGBA8 pixels (4K fits); a run reserves at most 2 GiB of raw pixels
across requests and ends early at that budget. This is a raw-pixel budget,
not an exact PNG disk-size limit. A window resized during readback ends the
capture instead of bypassing the limit. Slow rendering or writing drops
nominal slots with `cadence_missed` or `backpressure` in `gaps`; it never
issues a burst to catch up. Recorder scheduling runs after `Last` and its
deferred commands: an existing screenshot for the primary window (including
an explicit window target from feedback or `/screenshot`) takes priority,
with the recorder's slot counted as `target_busy`. Submission and delivery
markers are tracked separately. A rejected request that was never submitted,
or a delivered readback whose callback was lost, releases its permit and
records `callback_lost`. Each callback checks both the recording UUID and
request entity so a late old callback cannot write into a restarted run.
After a 10-second stall, scheduling stops and status reports the error.
Actually submitted readbacks without confirmed delivery and outstanding
writes keep their permits; if the renderer never responds, restart the client rather
than stacking more readbacks. No PNG encoding, filesystem writes or joins
block the app thread. Readback and background encoding still add GPU, CPU and
I/O overhead and can change observed cadence: record for animation QA, then
measure performance again with recording off. Synthetic helper fixtures prove
conversion and timing bookkeeping only, not gameplay or performance. A stop
or cancel before worker initialization completes produces a zero-frame run
with no capture clock (`started_unix_ms: 0`, `capture_end_us: 0`).

The directory is fresh, UUID-v7 named and owner-only on Unix. It contains
lossless, full-resolution `frame-NNNNNN.png` files, an append-only
`frames.jsonl` ledger of successfully saved samples, and `recording.json`
with final counts, limits, gaps and stop reason. PNGs are renamed into place
before their ledger rows are appended. Cancellation never deletes existing
captures. An interrupted client can leave the initial manifest and a partial
ledger. A write error permanently stops frame writes on that worker, including
frames already queued, so nothing is appended behind a damaged row.
`encode --allow-incomplete` recovers only the valid, newline-terminated prefix
up to the first malformed, partial or invalid-UTF-8 row; it never resumes at
later rows or edits the original ledger. `ledger_recovery` in the preview
report states the recovered row count and ignored bytes. Strict encoding
rejects that corruption and requires the explicit recovery option.
Treat these as sensitive local captures, including any account or card state
visible in the window. Nothing uploads them or sends them to feedback; no
audio or desktop screenshot is recorded. Keep them outside the repository.

**Cadence is real monotonic request time.** `nominal_us` names the requested
FPS slot, `requested_us` the actual screenshot request relative to the run,
`request_frame` the main-world frame, and `virtual_us` the absolute game
clock at that request, with its speed and pause state. `received_us` and
`received_frame` name async readback delivery, **not presentation time**;
`started_unix_ms` supplies the wall-clock anchor. The image is a real rendered
frame, but async capture cannot promise every displayed frame or identify its
exact display timestamp. Pausing or slowing the virtual clock does not slow
the recorder. Use `/timescale` to make a short animation easier to sample.

The helper produces animated WebP (lossless after preview scaling), GIF,
and `contact-sheet.png`, with labels below each sampled tile. Its default
`--cadence real` preserves gaps between actual requests; `nominal` uses slot
times and `virtual` uses game time, refusing a paused/non-increasing timeline.
GIF delays are rounded to 10 ms, WebP to 1 ms; cumulative rounding limits
drift. `preview-CADENCE.json` records the chosen delays and contact-sheet
slots. Agents inspect individual frames and the contact sheet; opening an
animation does not guarantee real-time playback or observation of every frame.
Use the original PNGs and ledger for exact flicker/pixel analysis; preview scaling and GIF palettes can change
pixels. Optional `--diff` writes `differences.csv`: consecutive full-resolution
RGB peak/mean channel deltas, changed-pixel fraction, and real/virtual time gaps.
This is a heuristic for finding frames to inspect, not automatic flicker or
bug proof; legitimate motion also changes pixels. It reads two raw frames at
a time. `--width` (default 640) controls preview size; conversion refuses more
than 64 million preview pixels in memory rather than silently dropping frames.
`--sheet-frames` selects 1–48 evenly spaced tiles (default 12). Metadata and
ledger reads are capped at 1 and 2 MiB; each input PNG is capped at 128 MiB
and 8 million pixels, with a bounded decoder. Filenames, dimensions, slots,
timestamps and paths are validated. Preview outputs are replaced atomically;
a failed individual output leaves its previous complete version intact.

Isolated helper checks (no running client):

```bash
# Coordinate with the shared Cargo owner before running checks:
cargo test -p baylee-tools recording::tests
cargo test -p baylee-client --features dev-control devctl::recording::tests
```
