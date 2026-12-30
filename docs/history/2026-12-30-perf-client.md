# Client performance (6 October 2026)

What a frame of the Bevy client costs, where it went, and what was changed.
The owner's report was a MacBook (M1) whose fans spun up with a client that
draws little; the measurements below say why: every screen was bound by the
GPU's fragment work at native Retina resolution, and bevy's default drew as
many frames as the display offered.

## Automatic quality on small devices (13 December 2026)

Android, iOS and the browser track interactive lobby and table frames
separately. A 2.5 s sample below 43 fps enables relief. At least 12 s of
successive samples at 56 fps or above restores the initial choice. Paused
scenes, targets under 60 Hz and one or two frames above 250 ms cannot trigger
relief; from the third in a row such frames count, or a table at three pictures
a second would never get it. Explicit graphics settings take precedence. At the
table this can replace multisampling with FXAA. In the lobby it can skip the
film's extra detail pass. Text and controls keep their normal resolution.

WebKit (Safari, every browser on an iPhone) starts with FXAA (23.12.2026): it
computes a multisampled pixel once per sample, not at the edges alone. A bare
page with one heavy shader at 3840 × 2160 on the M1 Max, median of seven:

| | One sample | Four samples |
|---|---|---|
| WebKit | 15 ms | 58 ms |
| Chrome | 16 ms | 17 ms |

The two-seat table at that size in WebKit ran at 5 pictures a second with four
samples and at 60 with FXAA (load average 40). WebGPU has no two samples: a page
does not offer them, and draws FXAA where they were chosen before.

The small-device card image budget is 96 MiB. Six speculative loads can
run at a time, reduced to two from 72 MiB onward. Visible requests do not
wait in this speculative queue. These are policy thresholds, not measured
frame rates. The optional `render_health` checks are described in
[`dev/e2e.md`](../dev/e2e.md).

## Animated artwork (17 December 2026)

For a 1,800 × 720 opaque mat and a 750 × 1,050 opaque sleeve at 30 Hz,
the decoder pipe previously carried 250.02 MB/s of RGBA. Tightly packed
4:2:0 plus one byte for the matrix and range costs 93.76 MB/s, excluding
the unchanged length prefix. The render world takes the upload batch by
swapping vectors. This avoids another 250.02 MB/s of CPU image clones at
full cadence. The compute path transfers packed planes plus dispatch
metadata to the GPU (about 93.85 MB/s for this pair) and converts to
RGBA there. Its two reusable buffers take about 11.19 MiB for this batch.
On Metal, reading back 24 frames per design from the destination textures
gave 39 differences across 200,016,000 components, all within one level
of the CPU result. A worker still supplies RGBA on devices without compute.

On M1 Max the hardware integration test decoded the six HEVC variants
through the loop boundary (1,920 frames). To repeat on a provisioned
device, set `BAYLEE_E2E_COSMETICS` as described in [client.md](../client.md#animated-event-sleeves-and-playmats)
and run the ignored `actual_hardware_decodes_all_six_pairs_through_the_seam`
test in `baylee-avif`. On Linux run the compiled test binary directly
with the system loader paths. Cargo may set a custom library search path.

On M1 Max an isolated optimized conversion of 100 warm synthetic frames
had median times of 4.55 → 0.98 ms for the mat and 2.74 → 0.60 ms for the
sleeve. These timings cover colour conversion only. A separate comparison
alternated the old and new decoder processes on the same two private
sequences. All 481 consecutive RGBA frames per design matched byte for byte,
including two wraps. Under concurrent workspace builds, the latency of
individual pipe reads varied widely. Use the offline `local_cosmetics`
check in [dev/e2e.md](../dev/e2e.md) for the actual client. Its motion probes
sample only frames written to the render queue.

The two desktop vista loops no longer allocate and upload 49,766,400 bytes
of initial black planes. Each active loop uses eight aligned frame slots,
saving one 12,718,080-byte reference copy. Frame zero seeds both texture
sets from the same slot. The still covers retries until submission succeeds.

## How it was measured

- **Machine.** M1 Max, 64 GB, macOS. Two displays were used on the day and the
  rows say which: a 6K external at 120 Hz (window 1920×1080 logical =
  3840×2160 pixels) and the built-in Liquid Retina at 120 Hz (the window
  clamps to 1708×1032 logical = 3416×2064 pixels). Builds are `--release
  --features dev-control`; the "before" binary is a27c5139.
- **GPU time** comes from Xcode's `xctrace record --template 'Metal System
  Trace' --attach <pid>`, exported as `metal-gpu-intervals` and summed per
  process: *ms/s busy* is GPU time per wall second (what costs power), *ms per
  frame* the same over frames. A GPU that is barely used clocks down, so ms per
  frame rises at low rates; compare ms/s for power. Bevy's
  `RenderDiagnosticsPlugin` records only CPU time on Metal (its own doc), and
  `powermetrics` needs `sudo`, which is password-gated here: neither was used.
- **CPU** is the process's CPU time over wall time (`ps -o cputime`), all
  threads; **energy** is `top`'s energy-impact column, averaged; **RSS** from
  `ps`.
- **Frame time, main-schedule time, entities, systems, allocations per
  frame** from the dev harness's `/perf` (`crates/baylee-client/src/devctl/
  perf.rs`; allocations through a counting global allocator in `dev-control`
  builds only).
- **What a drawing costs and what it shows**: `/hide {"what":"<material>"}`
  takes one kind of drawing away; GPU time is traced with and without it, and
  two screenshots of the same paused frame (`/pause`) are diffed: RMSE in
  8-bit levels and the share of pixels changed by more than 2 and 8 levels. A
  shader variant is compared the same way through `dev-reload` (hot WGSL
  reload): paused, screenshot, swap the source, screenshot, restore,
  screenshot — the restored frame is checked identical to the first, which
  proves the pause holds the picture.
- **Load.** Other sessions compiled on the machine during most runs (load
  average 11–60 on 10 cores). GPU numbers are barely touched by that; CPU
  percentages are, so the A/B pairs that decide something were taken in one
  process, seconds apart.

## Before and after

6K external display, 3840×2160 pixels:

| Screen | Build | Frames/s | GPU ms/frame | GPU busy | CPU | Energy |
|---|---|---|---|---|---|---|
| Front door | before | 32 (GPU-bound) | 30.0 | 111 % | 28 % | 27 |
| Front door | after, active (Medium cap) | 60 | 7.6 | 38 % | 36 % | 35 |
| Lobby | before | 31 (GPU-bound) | 31.0 | 103 % | 28 % | 27 |
| Table, empty board | before | 57 (GPU-bound) | 14.9 | 100 % | 64 % | 62 |
| Table, empty board | after (cap 60) | 60 | 6.2 | 45 % | 56 % | 54 |

Built-in display, 3416×2064 pixels, final build:

| Screen | Build | Frames/s | GPU ms/frame | GPU busy | CPU | Energy | RSS |
|---|---|---|---|---|---|---|---|
| Busy duel (46 permanents) | before | 77 | 10.8 | 84 % | 67 % | 65 | 571 MB |
| Busy duel | after | 56–60 (cap) | 6.4 | 45 % | 50 % | 49 | 490 MB |
| Front door, settled (2 s untouched) | after | 30 | — | — | 18 % | 17 | 357 MB |
| Front door, resting (30 s untouched) | after | 1 | 8 (clocked down) | 1.4 % | 4 % | 4 | 357 MB |
| Lobby, settled | after | 30 | — | — | 17 % | 16 | 450 MB |
| Lobby, resting | after | 1 | — | — | 4 % | 4 | 367 MB |
| Four seats (two busy boards, 1,244 entities) | after | 53–60 (cap) | 6.1 | 42 % | 57 % | 54 | 555 MB |

What is left of the resting front door's 4 % is the score, which plays on.
Startup to the harness answering is 1.2–2.4 s for both builds, and RSS six
seconds after launch about 405 MB for both: neither moved.

Per frame, final build: the front door has 607 entities and 542 systems, the
busy duel 1,041 entities; the main schedules take 0.5 ms (front door) and
1.2 ms (busy duel). Allocations are 1,650 a frame (340 KB) at the front door
and 4,100 (1.9 MB) at the busy duel, mostly bevy's own extraction; at about
50 ns each that is under 1 % of a core, and it was left alone.

## Where the GPU time went (before)

| Drawing | Front door | Table | Taken away, the picture changes |
|---|---|---|---|
| `vista.wesl` (the painted world) | 28 of 30 ms | — | everything (it is the backdrop) |
| `felt.wesl` (mineral cloth) | — | 8.6 of 14.9 ms | the table |
| MSAA 4× → none | — | −0.2 ms (noise) | RMSE 8.6, 6.8 % of pixels > 8 levels |
| sky, cards, card UI, floor light, mats | — | each below noise | — |

## What changed, and what it costs in the picture

| Change | Saved | Look | Pair |
|---|---|---|---|
| vista: terms masked to zero are not computed (clouds above the sky line, lighting only in cloud, mist in its bell, water terms on water, cascades in the falls, fireflies only outside the form and in live cells) | 30.0 → 10.9 ms | RMSE 0.01, max 2 levels: the same | `images/perf-2026-10-06/v-skips.jpg` |
| noise: `hash_cell`, the lattice case of `hash2`, in every value noise | (in the rows above) | bit for bit the same | — |
| felt: rivers and lava drawn only on their seams | 14.9 → 10.1 ms | exact (the mixes keep `colour` where they are zero) | — |
| felt: every vein cell's point from a table built once per cut (`client-core::feltveins`, the shader's own hash and noise) | 10.0 → 5.6 ms | RMSE 0.31, 0.5 % of pixels > 2 levels, none > 8 | `images/perf-2026-10-06/f-lut.jpg` |
| ambient effects Medium (default on an M1): three cloud layers instead of six, one plane of fireflies instead of two — what phones always drew | GPU busy 27 → 23 % at 30 frames | RMSE 1.7, 1.3 % of pixels > 8 levels | `images/perf-2026-10-06/v-medium-high.jpg` |
| frame pacing (`quality.rs`): the table capped at the preset's limit, a menu at 30 after 2 s untouched, resting at 1 frame after 30 s, background windows at the background limit | front door 60 → 30 → 1 frames; see the tables above | a resting menu's world holds still until touched | — |
| main-world schedules on one thread | busy duel CPU 66 → 56 %, 1.9 → 1.3 ms; front door 22 → 18 % | — | — |
| the score renders in blocks of 256 frames (bit-identical, tested) | one second of music 10.9 → 7.4 ms (criterion) | the same samples | — |
| a view object writes only fields that are not their default (VIEW_VERSION 54) | busy four-seat view 67.4 → 35.6 KB, encode 67.8 → 41.6 µs, decode 122.4 → 80.4 µs | — | — |

For reference, what the two costliest ambient pieces show when taken away
entirely (paused, same frame): the vista's clouds cost 6 ms at full detail and
change 12.7 % of the pixels by more than 8 levels
(`images/perf-2026-10-06/v-clouds.jpg`) — kept; its fireflies cost 2.4 ms and
change 0.5 % (`images/perf-2026-10-06/v-flies.jpg`) — the second plane is
High only. Nothing was removed outright.

## The knobs (`client-core::graphics`, `audiomix`)

Per device, in `ClientSettings`; the settings screen has them as rows of the
existing widgets (`quality::controls`), and the screen's redesign binds to
`Knob`, `turn` and `reading`. A device that never chose gets a preset from
its GPU's name, quiet side first (M1 of any size → Medium; a later Max/Ultra
or a discrete card → High; a software rasteriser → Low). A software
rasteriser is also asked only for WebGPU's features and limits, the browser
build's set, where bevy would ask for everything the adapter lists
(`gpu::render_settings`: lavapipe lists one that wgpu cannot turn on, and the
client stopped before its first frame). The adapter is looked up once before
bevy does, and the log says how long that took.

| Knob | Values | Measured cost |
|---|---|---|
| Preset | Low, Medium, High, Ultra, Custom | the rows below together |
| Frame limit | 30, 60, 120, unlimited | the biggest: every frame pays every shader. Front door with its backdrop hidden at 118 frames: CPU 78 %, energy 74; with the backdrop at the 60 cap: CPU 36 %, energy 35 (not one clean A/B) |
| Background limit | 5, 15, 30, 60 | front door at 15 frames: CPU 15 %, energy 14 |
| Frame rate at rest ("Bildrate in Ruhe", 08.10.) | 30, 60; Low/Medium 30, High/Ultra 60; at or above the frame limit the table does not ease | six seats at rest 60 → 30: CPU 57 → 34 %, energy 54 → 33 (`docs/perf-baseline.md`) |
| Ambient effects | Low (still), Medium, High | Medium vs High above; Low not measured separately |
| Edge smoothing | off, FXAA, MSAA 2× (where the chip can), 4× | MSAA 4× vs none: 0.2 ms, within noise (Apple's tile memory resolves it); FXAA not measured |
| VSync | on, adaptive, off | not measured |
| Overall / game sounds volume, silent in background | 0–100 %, on/off | — |

**Render scale** was left out here and came on 29 December 2026 as "Table
resolution": the table's pass draws the scene smaller and lays the interface
over it at full size, and picking goes by the window as before
(§"The phone"). Deliberately not built: **texture quality** (card
art sizes were not examined), **SMAA** (needs the `smaa_luts` feature and its
size, and MSAA is nearly free here), **shadows or lighting** (the table has no
lights at all). Reduced motion stays the account's.

## Not measured, or left alone

- The browser build's size and frame time: not measured this round; nor a
  four-seat table on the old build (only the new one above).
- The audio thread was 3.8 % of a core at the resting front door before the
  block renderer; not re-measured in the app after it (the second round below
  measured it at a table).
- The house AI (`baylee-ai`) never showed in a client profile; only its file
  was split.
- The native seat socket uses tungstenite 0.24, which reads into one fixed
  4 KiB chunk allocated once: the per-read zeroing of a 128 KiB buffer that
  the gateway's newer tungstenite had does not happen here.

## Known risks

- The focused frame cap does not wake on window events (else every pointer
  move would raise the frame rate past it). bevy_winit then redraws a macOS
  live resize only when the cap's timer fires; this was not tried live.
- VIEW_VERSION 54: gateway, engine and clients ship as one build, as always.

## The second round (8 October 2026)

Numbers: `docs/perf-baseline.md` §"The client at rest, second round"; raw rows
and every A/B: `.claude/ux-table/mocks/real/perf2-measures.md`. What the
method gained:

- **Energy beside CPU.** `top -l 2 -s 8 -pid <pid> -stats pid,power`, the
  second sample, over the same window as the CPU reading. GPU ms per second
  stays in the table but reads longer on a GPU that has clocked down, so a
  rate change is judged on CPU and energy, and a shader change on GPU ms/s at
  one fixed rate in one binary.
- **Where allocations come from.** `/allocs {"every":N}` keeps every N-th
  allocation's stack on each thread and `/allocs {}` ranks the sites; build
  with `RUSTFLAGS="-Cforce-unwind-tables=yes -Cforce-frame-pointers=yes"`
  (a separate `CARGO_TARGET_DIR`), or the release profile's stacks stop after
  a few frames. `/perf` reports `main_allocs_per_frame` beside the process's.
- **What marks a resource changed every frame.** A build with
  `--features bevy/track_location` and a system in `Last` printing
  `changed_by()` for the duel, the settings, the texts and every changed
  `Node`/`Text`/`UiTransform`/`Transform`; only the last writer is recorded,
  so fix it and run again until nothing moves at rest. Since the third round
  that system is kept as dev-control's `/changed` (§"The third round").
- **Interleaved rounds.** Before and after alternate on fresh tables, twice,
  so neither has the quiet half of a shared machine.

The audio thread at a table with the music muted was 11 % of the process's
samples before the orchestra learnt to pause (1.5 % after). The browser build
is measured in the baseline (62.9 MB, 15.6 MB brotli); its frame time is not.

## Music v2 (8 October 2026)

_The synthesised score measured here left the client on 22.12.2026; the
recorded soundtrack is `cargo bench ... client` `music/one_second`._

The score was rewritten: 99 recordings at 44,100 Hz instead of 30 at 22,050, looped
sustains, a synthesised lute, more voices at the climax. What it costs, on
the M1 Max:

| Where | Before (`47ea193d4`) | After (`c41/music-v2`) |
|---|---|---|
| criterion, one second of music, stream (the audio thread's path) | 8.0 ms (sanctuary) | front door 4.5–6.6, lobby 8.2, calm table 8.7, tension 13.5, climax 11.5 ms (after the owner's livelier pass; 6.9, 10.3 and 9.7 before it) |
| the app at the resting front door (30 s untouched, unmuted, a fresh settings file): `Tune::next` in `sample <pid> 10` | 3.8 / 3.7 % of a core | 0.6 / 0.8 % of a core |
| the same, process CPU (`top`, 10 s) | 4.7 / 4.7 % | 1.6 / 1.6 % |

Two interleaved passes each (before, after, before, after; the app measured before the livelier pass), release
builds with `dev-control`, other sessions' gates running on the machine.
The old score cost more in the app than its bench (3.8 % against 0.8 %), the
new one the same as its bench; why the old differed was not chased. A table
at tension or climax was benched, not sampled in the app. The bank is
15.6 MB in every build (8.9 MB before); the browser build, not released now,
carries it too.

Round 2 (9 October 2026: the orchestral body, four themes, de-shrilled)
costs more at the loud end: one second of music as the audio thread pulls
it is lobby 6.5, calm table 10.7, tension 15.9, climax 20.5 ms (criterion,
M1 Max): at most 2 % of one core at the climax, about 1 % at rest. Not
sampled in the app this round. The bank is 19.6 MB (133 recordings).
Sampled in the app in the third round (below): the audio thread is 4.3–5.1 %
of a core at a duel at rest and 2.3–2.4 % at the resting front door with the
music playing.

## The third round (9 October 2026)

Numbers: `docs/perf-baseline.md` §"The client's final round before beta.6";
raw rows, `/changed` and `/allocs` before and after:
`.claude/ux-table/mocks/real/perf3-measures.md`. The method is the second
round's, with three tables (two, six and eight seats), arrangement switches
and the music measured where it is heard. What it added:

- **`/changed`.** `{"frames":N}` arms a system in `Last` that walks every
  archetype's components by id for `N` frames and counts the entity-frames
  each component (and resource, which bevy 0.19 keeps as a component) was
  marked changed; `{}` answers. In a build with
  `--features bevy/track_location,bevy/debug` it names every component and,
  for the interface's paint and layout, the transforms, visibility and the
  duel's resources, the last writer's source line; without them the types it
  reads writers for are still named. Only the last writer of a frame is
  recorded, so fix it and look again: this round took eight builds to empty
  the list. What it should show at a table at rest: no `Duel`, `Node` or
  material; a resource that one system writes every frame for itself and no
  change gate reads is noise.
- **A rest test per writer.** Each writer found has a test that runs its
  system twice and asserts the duel (or node, or material) unchanged on the
  second frame; all of them were run against the old code once and failed
  there. `crates/baylee-client-table/src/rest_tests.rs` holds the crate root's.
- **`/allocs` by source line.** A `dist` build names an inlined frame
  without its path, so the old key lumped the main thread under the
  allocator; a sample now keys on its innermost `crates/baylee-*` line.
- **A binary is replaced, never overwritten in place.** `cp` over a
  macOS binary another process has run leaves a stale code signature and the
  next launch is killed (`Killed: 9`); the scripts remove it first.

What it found besides the writers: at rest the process is the renderer.
The main thread is about a quarter of the samples, the four compute-pool
threads a third (bevy's multi-threaded render executor and wgpu creating a
Metal staging buffer for every `queue.write_buffer`: binned mesh instances,
UI nodes, globals), and none of that is this client's code. A shader's
clock is `globals.time`, never a time written into its material: the
hand's cloth (`frontal`) did that and was the one material re-uploaded at
rest. `globals.time` wraps after an hour, so its 7 s and 11 s folds jump
once an hour, as the felt's and the ambience's do.

## Windows (8 October 2026)

The first round on Windows, on the owner's desktop, branch
`c41/windows-opt`.

**Machine.** Ryzen 9 3900X (12 cores), 64 GB, RTX 4070 Ti (driver 617.42,
32.0.16.1742), Windows 11 Pro 26200 in German. Two monitors, both at 150 %:
3840×2160 at 240 Hz (primary; the window maximised is 2560×1369 logical) and
2560×1600 at 120 Hz. With no preference saved the RTX picks **High** (cap
120, rest 60, background 30, MSAA 4×).

**Method.** `release` builds with `dev-control`, started by a PowerShell
script with a scratch `XDG_CONFIG_HOME` (music muted, nothing else set) and
the window in front, untouched unless a row says so. "Before" is
`47ea193d` (main before the icon branch), "after" this branch.

- **Frames** and the frame-time spread from `/perf`.
- **CPU** is the process's CPU time over wall time (all threads; 100 % is
  one core).
- **GPU ms/s** is the process's `\GPU Engine(pid_*)\Running Time` summed
  over its engines, per wall second. It is busy time, not energy: a GPU that
  clocks down at a low rate takes longer per frame, so this column *rises*
  from 30 to 15 frames on the same screen. Compare power instead.
- **Board power** is `nvidia-smi --query-gpu=power.draw` every 250 ms over
  the same interval, given as the rise over the desktop with no Baylee
  running, sampled just before (20.3 W, other programs as they were).
- **RAM** is private bytes, **VRAM** `\GPU Process Memory\Dedicated Usage`.
- A **busy** row moves the pointer every 200 ms; a duel's row is an
  offline game against the house (Play offline → Play the house, keep).
- Startup and the first frame: bevy's `trace_chrome` on a `ci-release`
  build, and full-screen captures every few hundred milliseconds.

### What was found, and what changed

| | Before | After |
|---|---|---|
| Startup: dev harness answers | 4.8–5.1 s (3 launches) | **1.1 s** |
| Startup: what the player sees | a white 1280×720 window from 0.9 s, black and maximised at 4.7 s, the front door at 5.3 s | nothing, then the front door maximised at about 1.5–1.9 s |
| The first frame | 3.7 s, of which `sound::voice_the_cues` 3,707 ms | the cues are synthesised on the compute pool |
| Minimised | 30 frames, 21 % CPU (background limit) | **1** frame, 0–3 % CPU, +0.7 W |
| Menu untouched 30 s, High | 30 frames, +13.6 W, 20–22 % CPU | **15** frames, +5.3–5.5 W, 8–10 % CPU |
| Console window beside the game (release) | yes (a console program) | none; `--console` opens one, the log in it |

The "after" column is the branch's final build, two launches each; its
baseline that hour was 21.1 W.

- **The first frame.** `voice_the_cues` rendered all 37 cue buffers in
  `Startup`, on the main thread. Bevy creates the window visible at its
  default size and maximises it on the first frame, so those seconds stood on
  screen as a white box. The buffers are now one task each on the compute
  pool (`sound::collect_the_voices` fills `Voices`), and the desktop window
  was created hidden and shown on its third frame for this measurement.
  The current `standalone::opening` uses GPU completion to time the reveal
  (see `docs/client.md`). What was left of the first second:
  `RenderPlugin`'s build 0.54 s, the Vulkan surface 0.30 s and the mark
  atlas's bake 0.27 s on the main thread when the font arrives.
- **The console.** A release runtime was a console program, so starting it
  directly opened a console window beside the game (the launcher hid it with
  `CREATE_NO_WINDOW`). It is a windows-subsystem program now, a debug build
  still a console one; `--console` (passed on by the launcher) attaches to
  the parent's console or opens one and points the standard handles at it
  (`baylee_client::console`).
- **Minimised.** winit sends no `Occluded` on Windows (only macOS, iOS, the
  web and Wayland do), so a minimised client was paced as one behind other
  windows. Windows resizes a minimised window to 0×0 (`/health` reads width
  and height 0), and `quality::minimised` reads that as hidden.
- **An idle menu at High** kept its world moving at the background limit.
  `graphics::IDLE_MOVING_FPS` holds it to 15. The same front door untouched
  for 35 s, two interleaved passes:

  | Background pace | Frames | CPU | GPU ms/s (busy) | Board power over idle | GPU clock |
  |---|---|---|---|---|---|
  | 30 (High before) | 30 | 20–22 % | 199–202 | +13.6 W | 1,670–1,720 MHz |
  | 15 (High now) | 15 | 11–15 % | 242–249 | +6.5 W | 427–436 MHz |
  | 5 | 5 | 3–6 % | 145 | +2.2 W | 218–221 MHz |

  The motion at 15 frames was not judged by eye. Low and Medium (an M1, the
  owner's 7840U laptop) already rest at one frame a second and are unchanged.
- **A game's record was not locked on Windows** (not a frame cost, found by
  running the tests here). `records::LiveRecord` opened its file append-only,
  Windows locks only through a handle with read or write-data access, and
  `try_lock` failed in silence, so a second client's `recover` could cut a
  running game's record back. The file is opened for reading as well.
- **The tests on a Windows host.** CI runs them on Linux only. On Windows,
  besides the record, the updater's macOS-bundle fixtures need symlinks
  (skipped there now, which also lets `end_to_end` reach its Windows case),
  two tests split source on `\n` against a `\r\n` checkout, and `userdirs`
  judged a Linux path's absoluteness by the host's rules. All of
  `baylee-client`, `-client-core` and `-update` pass on Windows now.

### Measured and left alone

- **Backend.** Bevy allows every backend and wgpu prefers Vulkan over DX12
  for the same adapter, falling back to DX12 where Vulkan is missing. Forcing
  DX12 (`WGPU_BACKEND=dx12`) against the default, two interleaved passes:

  | | Vulkan | DX12 |
  |---|---|---|
  | Front door at 30 frames: CPU, GPU ms/s | 18–21 %, 258–276 | 19–26 %, 225–235 |
  | Duel busy (≈118 frames): CPU | 93–105 % | 125–147 % |
  | Duel busy: frame time p95 | 9.0–9.3 ms | 14.8–15.3 ms |
  | Duel at rest (60): CPU | 54–56 % | 65 % |
  | Duel: GPU ms/s | 302–313 / 328–330 | 302–305 / 334–336 |
  | Duel: private RAM / VRAM | 1,216 / 906 MB | 1,100–1,146 / 786 MB |

  DX12 costs more CPU at the table and paces worse; the default stays.
  `WGPU_BACKEND` still chooses (the launcher passes the environment on).
- **Frame pacing.** winit 0.30 waits on a high-resolution waitable timer on
  Windows, and the caps hold: 30 frames at p50 33.3 ms, p99 34.1–34.7 ms;
  60 at p50 16.6, p99 17.6–18.0; 120 at p50 8.4 ms.
- **The table's CPU.** The main schedules take 1.15 ms a frame (7 % of a core
  at 60 frames); the rest of a duel's 54 % is rendering and the driver, as
  on the Mac (57 % at 60 frames, §"The client at rest, second round").
- **Memory.** Private bytes 730–860 MB at the front door and about 1.2 GB at
  a duel (working set 340–600 MB); dedicated VRAM 530–640 MB and 790–910 MB.
  Not looked into further this round.
- **"FPS N/A · GPU · CPU · LAT N/A"** in the top right of a screenshot is
  NVIDIA's statistics overlay, not Baylee's: its frame counter does not
  hook this program.
- **"Winit Thread Event Target"**, a 22×22 window at 0,0 that `EnumWindows`
  lists as visible, is winit's message window: `WS_EX_TOOLWINDOW |
  NOACTIVATE | LAYERED | TRANSPARENT`, no taskbar button, no input.
- **AltGr** on the German layout: `@ € { [ ] } \ ~ |` type into a field
  through real key events, and none fires a shortcut (winit drops the left
  Ctrl Windows fakes for AltGr).
- **DPI.** Both monitors are at 150 % here, so a move between different
  scales was not tried; moving the window between the two relays it out
  (2560 → 1707 logical wide) and back.



## bevy 0.20 (13 October 2026)

What the upgrade from bevy 0.19.1 to 0.20.0 (branch `c41/b8-bevy20`, merge
`c1c83328d`) costs or buys, against `origin/main` at `edc246f6e` (0.19).
Both `--release --features dev-control`, silent, an isolated config, no
gateway, M1 Max, built-in display, the same window: 1600×1000 logical at
scale 1 (`BAYLEE_DEV_WINDOW`, `BAYLEE_DEV_SCALE=1`), passive, MSAA ×4, every
frame limit at 60 (`graphics`: `frame_limit`, `background_limit`,
`rest_limit` = `fps60`), so pacing does not decide the comparison at the
table.

**Each build alone, A/B/A.** Two clients side by side cannot be measured on
one window position: the second window covers the first, and wgpu draws
nothing into a window macOS reports occluded (the first attempt read 0.8 GPU
ms a frame for 0.19 that way). So per screen: 0.19, then 0.20, then 0.19
again, each alone, a minute apart; the second 0.19 run (0.19b) is the noise
floor. 30 s of `/perf` and `ps cputime` per run, `top` energy averaged over
the same window, then a 10 s `xctrace` Metal System Trace summed per process
(no password needed). Load is the 1-minute load average during the run, taken
after the 36 orphaned busy-loops of an earlier load test were gone and
outside the release gate; a first series under the gate (load 12–46) is
discarded.

| Screen | Build | Load | Frames/s | Frame p50 / p99 ms | Main schedule p50 / mean ms | Allocs/frame | Entities / systems | CPU | Energy | GPU ms/frame (busy) | RSS |
|---|---|---|---|---|---|---|---|---|---|---|---|
| Front door | 0.19 | 3.4 | 21 | 33.4 / 381 | 0.57 / 0.60 | 1,336 | 677 / 728 | 9 % | 12.5 | 0.08 (0.2 %) | 329 MB |
| Front door | 0.20 | 2.6 | 41 | 16.7 / 19.8 | 0.77 / 0.94 | 1,439 | 732 / 737 | 25 % | 34.2 | 0.12 (0.5 %) | 341 MB |
| Front door | 0.19b | 3.2 | 21 | 33.4 / 129 | 0.86 / 0.99 | 1,337 | 677 / 728 | 13 % | 17.2 | 0.12 (0.3 %) | 327 MB |
| Lobby | 0.19 | 4.2 | 24 | 33.4 / 38.4 | 1.02 / 1.21 | 1,332 | 684 / 728 | 16 % | 19.9 | — (trace empty: window occluded) | 335 MB |
| Lobby | 0.20 | 4.2 | 47 | 16.7 / 19.3 | 0.69 / 0.77 | 1,402 | 739 / 737 | 23 % | 28.3 | 0.06 (0.3 %) | 347 MB |
| Lobby | 0.19b | 4.1 | 23 | 33.3 / 36.0 | 0.68 / 0.87 | 1,333 | 684 / 728 | 12 % | 14.7 | 0.15 (0.4 %) | 334 MB |
| Table, empty board | 0.19 | 6.0 | 60 | 16.7 / 18.8 | 0.88 / 0.90 | 2,354 | 928 / 728 | 33 % | 32.2 | 2.64 (16 %) | 477 MB |
| Table, empty board | 0.20 | 3.7 | 60 | 16.7 / 18.7 | 1.04 / 1.05 | 2,575 | 983 / 737 | 38 % | 36.4 | 2.82 (17 %) | 457 MB |
| Table, empty board | 0.19b | 4.5 | 60 | 16.7 / 18.7 | 0.90 / 0.91 | 2,354 | 928 / 728 | 34 % | 33.2 | 2.49 (15 %) | 440 MB |
| Full duel (40 dealt permanents) | 0.19 | 3.8 | 60 | 16.7 / 17.9 | 1.04 / 1.05 | 2,861 | 1,005 / 728 | 35 % | 34.9 | 2.71 (16 %) | 458 MB |
| Full duel | 0.20 | 5.5 | 60 | 16.7 / 18.9 | 1.14 / 1.15 | 3,378 | 1,060 / 737 | 42 % | 42.7 | 3.04 (18 %) | 475 MB |
| Full duel | 0.19b | 5.4 | 60 | 16.7 / 17.6 | 1.03 / 1.03 | 2,859 | 1,005 / 728 | 36 % | 35.2 | 2.67 (16 %) | 478 MB |

| | 0.19 | 0.20 |
|---|---|---|
| Startup to the first frame (`/health` frame ≥ 1), warm, 4 runs, load 8–10 | 0.33–0.34 s | 0.30–0.31 s |
| The same, first start of a freshly built binary | 3.7 s | 3.4 s |
| Release binary (`dev-control`) | 134.7 MB | 141.9 MB |

**What this says.**

- **At the table 0.20 costs more, and it is not noise.** Both draw 60
  frames with the same frame times, but the main schedules take 10–16 %
  longer a frame (0.88–0.90 → 1.04 ms empty, 1.03–1.04 → 1.14 ms full),
  allocations rise 9 % (empty) and 18 % (full: 2,860 → 3,378 a frame), the
  process's CPU 14 % and 20 % (33–34 → 38 %, 35–36 → 42 %), energy 11 % and
  22 %, and GPU time 10–13 % (2.5–2.6 → 2.8 ms; 2.7 → 3.0 ms a frame). The
  two 0.19 runs agree with each other within 1–3 % on CPU and 6 % on GPU, so
  the 0.20 deltas lie outside the noise floor; the GPU delta only just. 55
  more entities on every screen are bevy's (resources stored as entities,
  retained UI), 9 more systems.
- **Nothing measured got better beyond the noise**, apart from start-up
  (about 30 ms, 10 %, warm and cold alike). RSS is unchanged within its run
  to run spread (±20 MB); the binary is 7 MB (5 %) larger.
- **Front door and lobby rows are not comparable in CPU and energy.** Not a
  cost of 0.20 but of how the harness's window now runs: bevy 0.20 no longer
  activates the app for a window opened unfocused, so the passive 0.20 window
  paces as a background window (60, `background_limit`), while the 0.19 one,
  activated at launch, paces as a settled menu (30). A player's window is
  focused in both and paces alike. Per frame the two are within noise (main
  schedule 0.6–1.0 ms either way, allocations +5–8 %, GPU a tenth of a
  millisecond).
- Not measured: the wasm build's size (no artifact without a `trunk` build,
  which would have loaded the machine during the series) and a clean build's
  compile time (only the 0.19 tree was built from scratch, alongside the
  other build: 57 min under load 150–250, meaningless).

## Ally trigger storms (2026-10-11)

The regression fixture uses real Wartime Protestors and Doubling Season:
Aang and Katara create 3,000 Allies from 1,500 tapped artifacts, producing
3,001 stack objects. Every Ally must finish with exactly two +1/+1 counters
and haste. `rally_stress` checks those outcomes and prints the deterministic
final hash, so dropping work cannot masquerade as an optimization.

Measured on the M1 Max, Rust 1.99, optimized Criterion benches (ten samples,
one second warmup, two seconds measurement):

| Operation | Before | After |
| --- | ---: | ---: |
| Reproject 1,000 objects with individual haste effects | 2.433 ms | 0.520 ms |
| Reproject 3,000 objects with individual haste effects | 22.240 ms | 1.566 ms |
| Build the client board with 1,000 distinct stack targets | 1.133 ms | 0.480 ms |
| Build the client board with 3,000 distinct stack targets | 13.215 ms | 1.428 ms |

The complete 3,000-Ally rally fell from 44,873.6 to 25,608.4 ms after the
trigger and membership changes; its largest action fell from 78.5 to 29.3 ms.
Both runs produced `4c8df3e77e248870`. This comparison starts after the initial
layer-index change, so it does not measure the entire optimization against main.

The layer plan indexes exact-object effects after dependency sorting and
merges their ranks with global effects. Conditional animation retains the
complete type-layer path. Trigger scanning and legal-action enumeration
select relevant effect kinds once per pass. Provenance membership uses the
active effects' existing sorted identities, and view construction inverts
stack references once. Differential tests retain the original linear paths
as independent references, including stale incarnations and phasing.

The native local host serializes synchronous engine work on a dedicated
thread. UI submission and polling never wait for it; replies have bounded
backpressure and carry only new record bytes. A restart waits for a completed
checkpoint, and a house turn that exhausts the session's pump budget keeps
running on the worker. Tests compare actual worker play and record replay
against the synchronous host. The browser still uses its synchronous local
host; the algorithmic and rendering changes apply there too.

The renderer creates entities only for cards inside a row's visible window.
The complete board model remains available for navigation and targeting.
Scroll arrivals take their current pose instead of replaying a zone-entry
animation. Mana decorations iterate the current object's printed abilities
instead of looking that object up repeatedly.

In the captured stress view, a native **debug** client at 1,600 × 938 logical
pixels, scale 2, dropped from 13,119 to 1,293 entities. The measured main-update
p50 fell from 258.2 to 34.9 ms. These are development-build observations during
local development, not release FPS promises or a controlled GPU benchmark.

Reproduce the engine and board benches with:

```sh
cargo bench -p baylee-engine --bench basics -- rally/
cargo bench -p baylee-client-core --features test-support --bench client -- storm/
cargo run -p baylee-gamehost --example rally_stress --profile ci-release -- 1500 /tmp/rally.json
cargo build -p baylee-client --features dev-control
BAYLEE_DEV_CONTROL=28777 BAYLEE_DEV_SNAPSHOT=/tmp/rally.json target/debug/baylee-client
```

`BAYLEE_DEV_SNAPSHOT` is native/dev-control only. It loads `(GameStatic,
PlayerView)` as a read-only spectator host for repeatable renderer profiling.
Use `/window`, `/perf`, `/state`, `/pointer`, `/scroll` and `/screenshot` to
hold the resolution fixed and inspect the live client. The live scroll check
advanced the visible Ally IDs from 1625–1669 to 1825–1869, retaining exactly
45 Ally cards while all 3,001 stack entries stayed in the model.

### Bitmaps: measured ASM and portable reduction

`scripts/perf/bitmap-kernels.rs` compares the former short-circuit loop,
branchless integer reduction, a first-word/reduction hybrid, and explicit
AArch64 NEON assembly, x86-64 SSE2 intrinsics or Wasm `simd128`. Each kernel
is compared on 100,000 deterministic input pairs plus every single-bit
position. Production uses the **safe hybrid**, shared directly with this
experiment: the explicit vector kernels did not justify replacing it.

Median nanoseconds per 1,024-bit intersection, seven runs on AArch64:

| Input | Former loop | Reduction | Production hybrid | NEON ASM |
| --- | ---: | ---: | ---: | ---: |
| Disjoint | 6.338 | 3.531 | 3.779 | 3.496 |
| Hit distributed over the words | 5.042 | 3.489 | 3.683 | 3.492 |
| First-word hit | 1.285 | 3.471 | 1.275 | 3.470 |

The hybrid keeps the common early exit and lets LLVM vectorize the remaining
integer reduction. Handwritten ASM performs similarly to the full reduction,
but loses badly on early hits. The same correctness checks ran under x86-64
Rosetta and in Node's Wasm runtime; Rosetta timings are not native x86 hardware
measurements. No relaxed SIMD or floating-point arithmetic enters rules code.

```sh
rustc -O --edition 2024 scripts/perf/bitmap-kernels.rs -o /tmp/bitmap-arm
/tmp/bitmap-arm
rustc -O --edition 2024 --target x86_64-apple-darwin scripts/perf/bitmap-kernels.rs -o /tmp/bitmap-x86
/tmp/bitmap-x86
rustc -O --edition 2024 --target wasm32-unknown-unknown -C target-feature=+simd128 --crate-type cdylib scripts/perf/bitmap-kernels.rs -o /tmp/bitmap.wasm
node -e 'const fs=require("fs"); WebAssembly.instantiate(fs.readFileSync("/tmp/bitmap.wasm")).then(({instance})=>{if(instance.exports.verify()!==0)process.exitCode=1})'
```

## Bevy 0.20 follow-up (14 October 2026)

The beta.8 work starts from `7e4aa634e` (beta.7), independently of the
package-upgrade branch. The new native-button work keeps the client's
existing keyboard and pointer guards; the source-less `Activate` event is
not forwarded as a second domain action. Input migration itself is not a
claim of recovered frame time.

### Bulk stage teardown

`table::despawn_stage` now queues `despawn_all::<StageOrCard>()`. The old
path collected a `BTreeSet`, walked every marked entity's ancestors, then
queued individual root despawns. Bevy's bulk operation handles marked
parents and descendants together, including entities already taken by a
parent. The stage's cache clearing is unchanged. There is no stage-spawning
system in `OnEnter(DuelPhase::Closed)`; evaluation at command application
also includes a stage spawn already queued before closure.

A release microbenchmark on the M1 Max, Bevy ECS 0.20, thin LTO, one codegen
unit, compares those two command paths in one process. Setup is outside the
timed interval: two marked zone nodes, 40 or 400 cards with both stage/card
markers, two children each and an extra earlier-spawned marked child under
half the cards. One unrelated entity survives. Each sample includes command
application; the assertions require every selected entity and descendant
gone and the unrelated entity alive. Each A/B/A leg has 100 warmups and
1,000 measured closures. One-minute load before the run: 3.03; no client or
Cargo build ran beside it.

| Cards | A1 median | Bulk median | A2 median | Change against mean A |
|---|---:|---:|---:|---:|
| 40 | 11.666 µs | 6.875 µs | 11.333 µs | −40.2% |
| 400 | 126.542 µs | 65.042 µs | 130.041 µs | −49.3% |

This is a bounded teardown cost, not an idle FPS, GPU or energy improvement.
The existing real teardown-schedule tests retain their duplicate-despawn
warning detector and both parent/child spawn orders, and now also require
an unrelated root and child to survive. Full-scene measurements are recorded
separately below.

### Where the remaining per-frame cost is

A fresh release build of `7e4aa634e`, with `dev-control` and audio disabled,
was profiled with a pinned visible seven-card hand and 40 permanents (20 per
seat), 1600×1000 logical pixels, scale 1, Medium, MSAA 4, and all frame caps
at 60. Configuration, cache and local game were isolated; outbound traffic
was denied. This fixture is more controlled than October 13's random hand,
so its absolute numbers must not be subtracted from that older comparison.
After warmup, 1,803 unsampled frames over 30.051 s yielded 60 FPS,
1.211 ms median main schedule, 1.516 ms p95, 3,386 allocations/frame,
46.0% process CPU and 45.7 mean macOS `top` POWER (a score, not watts).
These are a reference observation, not an improvement claim.

A separate ten-second allocation sample (every 31st allocation, 4,000-stack
cap) points first to Bevy's extraction access-set construction and task-pool
work. In the main-thread samples, 136 stacks grow `FixedBitSet` through
`FilteredAccessSet` during extraction, and 69 construct async-executor runners.
Smaller application sites include 30 `produced_colors` allocations through
`table_mana` and 30 scene live-set growth allocations. Counts are samples,
not allocations/frame. The latter sites belong to the separate application
performance package; the profile does not establish resources-as-entities
as the cause of the regression.

The separate Metal trace contains 2,184 ms of unioned GPU-active intervals
at all depths in 10.967 s (19.92% busy). Overlapping queues count once.
Restricting the union to depth zero gives 16.45%, but omits disjoint
higher-depth work and is only a diagnostic, not total GPU activity. Its
encoder identifiers are not treated as presented frames. Screenshots verify
the complete rendered fixture and the camera reports MSAA 4, but desktop
occlusion was not independently established. CPU/POWER/GPU comparisons keep
that limitation explicit; fixed 60 FPS alone does not prove visibility.

The other proposed 0.20 levers remain hypotheses, not measured wins:

- `summary_tick`: the native-button package had no contiguous change-tick
  reader for card/Motion/plate components. Annotating those components alone
  would not demonstrate a gain. The incremental follow-up below introduces
  an actual Motion reader and measures it separately.
- Weak ordering: the main and extraction schedules are already single
  threaded by measured policy. Weakening dependencies cannot create main
  schedule parallelism and would risk command and keyboard ordering.
- `FixedNode`: preview and tooltip placement depends on parent geometry and
  clipping. The idle full-table profile has no open preview and cannot
  justify changing that behavior. A separate overlay workload is needed.
- Compressed static textures: no texture-bandwidth bottleneck is established
  by this trace. Conversion and visual verification are deferred.

The 0.20 release notes describe those APIs; the public 0.20-to-0.21 guide
could not be retrieved on October 14. This branch removes the known legacy
interaction dependency, not a claim of compatibility with an unreleased
version. See [Bevy 0.20](https://bevy.org/news/bevy-0-20/) and
[issue 388](https://github.com/AceVik/baylee/issues/388).

### Native-button A/B/A on the rendered client

Both binaries were freshly built with the same Rust 1.99.0 `release` profile
and `dev-control`: A is `7e4aa634e`, B is `556242c73` (native buttons and
bulk teardown). Each leg launches one new silent, isolated offline client.
The fixture, cached card art, camera, 1600×1000 viewport, Medium/MSAA4 and
all 60 FPS caps are identical. Thirty seconds of warmup precede a separate
30-second unsampled CPU interval; allocation stacks and Metal tracing run
afterward, not during that interval. No Cargo run overlaps this sequence.
The new pinned hand means these values do not directly quantify October
13's Bevy 0.19-to-0.20 regression.

| Scene / leg | CPU % | POWER | Main mean / p95 / p99 (ms) | Allocations/frame (total / main) | RSS MiB | GPU busy % |
|---|---:|---:|---:|---:|---:|---:|
| Empty A1 | 43.93 | 43.51 | 1.272 / 2.060 / 2.237 | 2586.1 / 597.1 | 474.9 | 17.72 |
| Empty B | 44.22 | 43.74 | 1.244 / 2.009 / 2.212 | 2590.2 / 601.0 | 483.7 | 18.00 |
| Empty A2 | 46.51 | 46.12 | 1.330 / 2.302 / 2.585 | 2585.2 / 595.7 | 475.2 | 18.22 |
| Full A1 | 45.85 | 45.53 | 1.255 / 1.481 / 1.657 | 3386.3 / 837.7 | 473.1 | 15.35 |
| Full B | 45.51 | 45.13 | 1.243 / 1.458 / 1.586 | 3392.3 / 843.8 | 477.8 | 18.56 |
| Full A2 | 46.64 | 46.21 | 1.267 / 1.657 / 2.150 | 3386.2 / 837.0 | 481.9 | 16.07 |

All six unsampled intervals report 60 FPS. CPU is process CPU across all
threads (100% means one logical CPU); POWER is macOS `top`'s score, not watts.
RSS is an end sample, not peak memory. Metal numbers are the union of
exact-PID Active intervals at all depths across queues divided by the trace's
own duration. Encoder IDs are not presented frames; GPU ms/frame is not
inferred from the earlier CPU interval. Desktop occlusion remains
unverified, so these measurements stay provisional despite the complete
rendered screenshots and correctly attributed GPU activity.

There is **no demonstrated steady-state CPU or allocation win** here. The
extra input-ownership system/observers add one system and six entities; the
measured allocation count is slightly higher (about 4–6 per frame). CPU
differences are small against the returning baseline's drift. The full
scene's GPU B value is above both As and requires a focused repeat before
calling rendering performance unchanged. This table does not establish
recovery of the earlier 14–20% CPU regression. The teardown benchmark above
is a separate, demonstrated improvement.

Camera state and button geometry match exactly in all A/B/A comparisons.
Empty-scene card geometry also matches exactly. The seven hand-card
interiors (77×110 pixels each, x=460+100k, y=872) are pixel-identical, RMSE 0,
in both scenes. Whole-image A1/B versus A1/A2 RMSE is 6.019 versus 6.238
(empty), and 6.333 versus 6.508 (full), on 8-bit channels; the background and
table motion were running at different phases. This bounds the visual
comparison; it is not a claim of pixel identity for the animated scene.
No card images or screenshots are added to the repository.

Raw numeric receipts, hashes, load ranges and GPU attribution are in
[`perf-data/beta8-bevy-client.json`](../perf-data/beta8-bevy-client.json); image
comparison regions and thresholds are in
[`perf-data/beta8-bevy-image-diff.json`](../perf-data/beta8-bevy-image-diff.json).

The first GPU comparison is affected by different device performance-state
occupancy. In full A1/B/A2, 66.64% / 90.73% / 74.83% of the client's active
time overlaps the GPU's `Minimum` state (over 99.8% of active time has state
coverage). Within that state, the opaque-pass median is 1.860 / 1.867 /
1.857 ms, although its mean remains 5.3% higher in B and the UI mean 5.9%
higher. Opaque-pass event rates differ by only about 0.4%. Shader, material,
render configuration and UI rebuild counts are unchanged. These data
support performance-state variation as a confounder; they do not prove
its cause or completely explain the difference. The trace exposes no MHz,
and lower state occupancy is not a measurement of watts or energy saved.
A focused full-table A/B/A repeat is used to check reproducibility.

### Full-table repeat and validation

The same immutable binaries and protocol were repeated after the gates
and an isolated test run, under the global heavy-work lock after load
returned below 4. This is another A/B/A sequence, not pooled samples from
the first one. No source or graphics changes were made between sequences.

| Leg | CPU % | POWER | Main mean / p95 / p99 (ms) | Allocations/frame (total / main) | RSS MiB | GPU busy % |
|---|---:|---:|---:|---:|---:|---:|
| A1 | 44.80 | 44.97 | 1.250 / 1.476 / 1.631 | 3385.5 / 836.7 | 482.4 | 15.63 |
| B | 46.71 | 46.43 | 1.290 / 1.815 / 2.333 | 3391.7 / 843.9 | 472.8 | 19.90 |
| A2 | 44.15 | 43.99 | 1.243 / 1.648 / 3.134 | 3385.9 / 840.0 | 471.4 | 19.87 |

All three intervals again report 60 FPS. The GPU increase relative to A1
also appears in returning A2 with the original binary. Together with the
first trace's performance-state evidence, this prevents attributing that
GPU gap to the patch. CPU B is about 5% above mean A in this repeat, whereas
it was about 1.6% below mean A in the first full sequence: no reproducible
CPU improvement is established. The consistent small allocation increase
remains a cost of native input ownership. The branch's performance claim
is limited to measured bulk teardown; further work is required to recover
the earlier steady-state regression. No thermal/frequency-normalized GPU
claim or unverified desktop-visibility claim is made.

The numeric receipt is
[`perf-data/beta8-bevy-client-repeat.json`](../perf-data/beta8-bevy-client-repeat.json).
The rendered fixtures were visually checked for complete art and identical
layout before each leg.

At the tested code commit `556242c73`, `cargo deny check`, `gate.sh`,
`gate-features.sh` and `gate-wasm.sh` all passed (1.6 / 493.0 / 593.0 /
56.9 seconds respectively). The main suite passed 14,385 tests with 21
existing skips; its test phase was 337.415 seconds. Feature checks passed
2,032 client tests, including 25 dev-control tests, and the dev-table,
test-support, training, fuzz, mutation and shipped-hook checks. Native
pointer ownership tests include cancellation without hover/release, two
touches on one button, unrelated-pointer release, disabling/re-enabling,
nested hit targets and preserved keyboard guards. The native-button
migration removes the legacy interaction dependency across the lobby,
shell, HUD, chat, replay and settings paths. Documentation and numeric
receipts were added after these code gates; no source change followed them.

## Incremental card presentation (14 October 2026)

The snapshot receiver derives the table's five mana-color totals once per
installed public view. The firewheel still eases each frame and follows live
seat/layout changes. Same-sequence replay or perspective replacements refresh
the totals; rewind and a new duel clear them. This removes registry work from
the rendered-frame path without changing the strength calculation.

Scene synchronization reuses placement/live/fan buffers and retains exact
per-card inputs. Stable card content skips face/material/decoration work while
hover and flying poses continue. Font/texture epochs, camera, placement,
passing states and late decoration readiness invalidate the cache. Constructed
faces additionally compare the authorized PublicObject, preserving same-sequence
replacement and loss of visibility. Unchanged object buffers survive camera
and layout changes; stamps retain full entity generations and only live cards.
Placement generation and several unrelated scene systems still run each frame.

Motion uses Bevy 0.20's component summary ticks through contiguous iteration,
explicitly skipping unchanged columns before looking at row ticks. Only Motion
opts in. Unfinished glides, external transform/visibility changes and recoil
keep cards active. Above one quarter active, it uses a linear pose scan; once
the count falls, a bounded reusable candidate buffer returns to sparse work.
This keeps a lone flier from pinning the table in dense mode. Differential
tests compare pose float bits and moving counts with the original scan, including
replay placement, reduced motion, delayed recoil, component removal and entity
reuse. The quarter threshold is an implementation heuristic, not an assertion
of optimality on every architecture.

The first sparse-only prototype improved idle and one-target microbenchmarks
but regressed the all-target rewrite case by about 61% at both 40 and 400
cards. That prompted the dense path; it is not a result claimed for the final
implementation. The optimized comparison includes the original component
without summary-write costs, the candidate with summary ticks, and the same
candidate with only the annotation removed. Target writes are timed too.

At code commit `8e9b0cce8`, all three required gates pass: default 496 s,
features 465 s and wasm 13 s. The main suite passes 14,416 tests with 23
intentional skips, including the two opt-in microbenchmarks. Feature checks
pass 2,073 client tests, including 35 dev-control tests. Recording additionally
passes ten Python tests and a real, isolated client capture documented in
[`perf-data/beta8-recording-qa.json`](../perf-data/beta8-recording-qa.json).

### Optimized Motion comparison

The table reports nanoseconds per synthetic frame for the original and the
final annotated candidate, including target writes. Three A/B/A cycles per
case use the same optimized test binary. The complete matrix also contains
one eighth, one quarter, one half and targets held for sixteen frames.

| Cards | Targets rewritten/frame | Original ns/frame | Candidate ns/frame | Change |
|---|---:|---:|---:|---:|
| 40 | 0 | 364.8 | 80.6 | -77.9% |
| 40 | 1 | 359.8 | 134.6 | -62.6% |
| 40 | 40 | 506.8 | 742.4 | +46.5% |
| 400 | 0 | 3098.6 | 234.7 | -92.4% |
| 400 | 1 | 3104.8 | 546.5 | -82.4% |
| 400 | 400 | 4409.1 | 6397.2 | +45.1% |

With the same algorithm and only the annotation removed, normalized idle
candidate/baseline ratios show an additional 25.4% reduction at 40 cards
and 52.1% at 400 from summary ticks. One rewritten target in the single test
column defeats its bulk skip; there is no demonstrated additional win there.
Real flying/ordinary cards can occupy separate columns. Both builds pass the
twelve exact motion contracts.

The dense path reduces the sparse prototype's worst case, but does **not**
eliminate its cost. All-target rewriting remains about 45–46% slower than
the original system (roughly 0.24 microseconds extra at 40 cards and 2.0
microseconds at 400). Half-active cases also regress by about 43–44%.
Holding all targets for sixteen frames still costs more. This tradeoff must
remain visible; the large idle percentages are not whole-client gains.
See the complete numbers and build hashes in
[`perf-data/beta8-incremental-glide.json`](../perf-data/beta8-incremental-glide.json).

### Rendered client A/B/A

A is the native-button baseline `556242c73`; B is `8e9b0cce8`. The full
fixture, cached images, camera, 1600×1000 viewport, Medium/MSAA4, and three
60 FPS caps match. Each leg uses a fresh silent isolated offline process.
Thirty seconds of warmup precede thirty unsampled seconds; a separate
ten-second allocation-stack sample follows. Recording stays off. The
candidate includes its idle dev-control recorder systems. Preflight images
were inspected before accepting each leg.

| Leg | CPU % | POWER | Main mean / p95 / p99 ms | Allocations/frame total / main | RSS MiB | FPS |
|---|---:|---:|---:|---:|---:|---:|
| A1 | 47.07 | 46.14 | 1.295 / 1.489 / 1.591 | 3396.9 / 848.7 | 482.8 | 60.00 |
| B | 46.77 | 45.78 | 1.259 / 1.455 / 1.597 | 3347.8 / 803.7 | 482.7 | 59.83 |
| A2 | 47.62 | 46.77 | 1.329 / 1.554 / 1.670 | 3391.8 / 846.5 | 477.6 | 60.00 |

Against mean A, main-thread allocations fall by 43.9 per frame (5.2%),
and total allocations by 46.6 (1.4%). Mean First-to-Last time is about 4.0%
lower in this scene. Process CPU is only about 1.2% lower; that small
observation does not establish a general CPU win or recovery of the older
Bevy-upgrade regression. FPS is capped, so this is no maximum-FPS claim.
The cache removes repeated application work, while remaining Bevy extraction
and renderer costs still dominate the per-frame allocation count.

This rendered comparison stays provisional: desktop occlusion was not
independently established, and no GPU trace was collected. POWER is macOS
`top`'s score, not watts; RSS is an end sample. Numeric receipts and the
limitations are retained in
[`perf-data/beta8-incremental-client.json`](../perf-data/beta8-incremental-client.json).
No card images or captured footage are committed.

The Python recording checks named in the incremental-client measurement above
belong to that historical commit. Their current equivalents are native Rust
regressions in `baylee-tools`; run `cargo test -p baylee-tools recording`.
Current capture/encoding commands and their evidence limits are in
`docs/dev-tools.md` and the client's recording section.

## Manafarben ohne kurzlebige Planner-Quellen (14 October 2026)

Der Client liest die Manafarben für die Tischdarstellung nun über dieselbe
Ability-Auswertung wie der Planner, ohne dafür jedes Mal eine besitzende
`Source` und ihren Farbvektor anzulegen. Feste Farben werden für den Aufruf
vom Stack geliehen, gedruckte Auswahlen und Host-Projektionen aus ihren
bestehenden Slices. Der Planner erhält weiterhin seine besitzende `Source`;
mehrteilige Mana-Bündel behalten den bereits erzeugten Vektor.

Die DSL-Leser für eine einzelne Mana-Klausel und ein Bündel sind disjunkt.
Die einzelne Klausel wird zuerst geprüft, damit gewöhnliche Länder nicht
zunächst einen Bündel-Vektor erzeugen und wieder verwerfen. DSL, Regeln,
wire types und öffentliche Planner-Schnittstelle bleiben unverändert.
Der veraltete Kommentar über „fünf“ projektierte Quellen wurde korrigiert.

Fünf neue Referenztests vergleichen mit der früheren, getrennt aufbewahrten
Owned-Auswertung: alle `Source`-Felder, Projektionsindex und -reihenfolge,
Wiederholungen, Bedingungen, Einschränkungen, dynamische Mengen, Bündel,
Face-down-Status und verliehene Fähigkeiten. Die Tischsummen werden für jede
Präfixlänge und beide Kartenreihenfolgen bitweise verglichen; weitere
Assertions belegen geliehene Slices und das Verschieben des Bündel-Vektors.
Alle 34 Tests unter `manasources::tests` und der Client-Clippy-Lauf mit
verweigerten Warnungen sind grün.

### Messaufbau

A ist `7e4aa634ee630b50af552de2550ac8d520b15119`, B ist
`743ec35c8` (vollständige SHA in den Messdaten). Beide Release-Programme sind
separat kopiert und per SHA-256 festgehalten: Thin LTO, eine Codegen-Einheit,
`dev-control`, identische Paketversionen und Compileroptionen. B enthält
außerdem den separat vermessenen Engine-SBA-Guard; im hier stillstehenden
Duell wurden keine weiteren Spielaktionen ausgeführt.

Die A/B/A-Folge zeigt dasselbe volle Duell mit 40 Permanents und einer
festgelegten Sieben-Karten-Hand, 1600×1000, Skala 1, Medium, MSAA4 und durchweg
60 FPS als Obergrenze. Jede Instanz läuft lautlos, mit leerer eigener
Konfiguration und gesperrtem externen Netz. Vor jedem Messlauf wurden das
interne Bild und die Einstellungen geprüft. Desktop-Verdeckung wurde nicht
unabhängig verifiziert; die Desktop-Metriken bleiben entsprechend vorläufig.

CPU wird über 30 s beobachtet; `/perf`, Allokations-Stack-Sampling und der
10-s-Metal-Trace laufen in getrennten Phasen. `POWER` ist der Score von `top`,
keine Wattmessung. RSS am Ende ist keine Peak-RAM-Messung.

**Teilweise Messreihe:** Ein erster Versuch wurde wegen Last 15,30 vollständig
verworfen. Im zweiten Versuch sind A1 und B vollständig erfasst. Bei A2
scheitert erst die Abschlussprüfung nach dem GPU-Export an Last 11,17.
`result.json` bleibt ausdrücklich `failed`; es wurde nicht umgeschrieben.
Die zuvor bereits abgeschlossenen CPU-/Perf-Phasen sind getrennt aus den
unveränderten `perf.json`, `process.json` und `top.txt` ausgewertet. Ihre
regelmäßigen Load-Prüfungen liegen unter 10, ihr Zustand ist vor/nach der
Messung unverändert. A1/B stimmen mit ihren vollständigen Resultaten überein.
Es gibt **keinen gültigen GPU-A/B/A-Vergleich** aus dieser Folge und keine
Behauptung über GPU-Gewinn oder -Regression. Die ungültige GPU-Phase wird
nicht nachträglich als gültig erklärt.

| Metrik | A1 | B | A2 |
|---|---:|---:|---:|
| CPU, % eines Kerns | 44.965 | 45.811 | 47.051 |
| top POWER | 44.973 | 45.473 | 46.687 |
| RSS am Ende, MiB | 481.281 | 469.656 | 480.281 |
| Main mean / p95 / p99, ms | 1.279 / 1.510 / 1.703 | 1.257 / 1.509 / 1.653 | 1.286 / 1.752 / 2.279 |
| Allokationen/Frame, gesamt | 3385.9 | 3358.1 | 3385.8 |
| Allokationen/Frame, Main | 837.2 | 809.7 | 836.7 |
| Allokierte Bytes/Frame | 1010841 | 1008743 | 1010421 |
| Load-Spanne während CPU-Phase | 2.19–2.85 | 3.34–4.33 | 2.61–3.33 |

Alle drei `/perf`-Fenster enthalten 1.803 Frames bei 60,0 FPS; jeweils
737 Systeme und 1.060 Entities. Gegen die Mitte der As spart B **27,75
Allokationen/Frame insgesamt (0,82 %)** und **27,25 im Main (3,26 %)**.
Die Allokationsbytes sinken um 1.888/Frame (0,19 %), schwanken jedoch mit
anderer Arbeit pro Frame. CPU liegt innerhalb der A-Spanne; der rund 2 %
kleinere Main-Mittelwert ist aus einer Folge kein belastbarer Zeitgewinn.
Auch aus dem niedrigeren End-RSS folgt kein nachgewiesener RAM-Gewinn.

Das separate Stack-Sampling zeigt in A1 32 und in A2 30 gespeicherte
Samples unter `produced_colors → table_mana → sync_table`; B hat keinen
entsprechenden Eintrag im ausgegebenen Bericht. Je Lauf werden maximal
4.000 Samples erfasst, jede 31. Allokation pro Thread, mit begrenzter
Gruppen-/Stack-Ausgabe. Das stützt den entfernten Pfad, beweist aber weder
null Allokationen noch eine Rate aus den Stichproben. Die rund 28/Frame
stammen ausschließlich aus den unsampled `/perf`-Zählern.

Bei A2 wurden die endgültige Fixture- und Binärintegritätsprüfung nach GPU
nicht mehr erreicht. Der frühere CPU-Zustand ist separat belegt; eine spätere
SHA-Prüfung der kopierten Programme stimmt ebenfalls mit den Start-Hashes
überein. Sie ersetzt keine vollständige Abschlussprüfung des fehlgeschlagenen
Laufs. Das ergänzende Sampling endet unter Load 4,91; als Gültigkeitsgrenze
galt überall `<10`, nicht durchgehend `<4`.

Die sieben gedruckten Handkarten-Innenflächen sind im Screenshotvergleich
A1/B und A1/A2 pixelgleich (RMSE 0). Kamera und Buttons stimmen überein.
Das ganze animierte Bild hat RMSE 6,554 bzw. 6,415 auf der 8-Bit-Skala;
Kartenposition/-höhe schwanken maximal 0,6/0,8 px bei A1/B und 0,6/1,0 px
bei A1/A2. Der Vergleich liefert keinen Hinweis auf eine zusätzliche
Darstellungsänderung; er behauptet keine pixelgleiche Animationsphase.
[Messdaten und Quellhashes](../perf-data/beta8-client-mana.json),
[Bildvergleich ohne Kartenbilder](../perf-data/beta8-client-mana-image-diff.json).

### Grenzen und Übergabe

Diese Änderung betrifft die stationäre Mana-Auswertung. Sie ersetzt weder
eine Gesamtoptimierung des Renderers noch einen Durchsatztest ganzer Partien.
Die übrigen im Profil sichtbaren Bevy-Extraktions- und Scheduling-Allokationen
bleiben offen. In anderen Crates wurde kein vermeintlich toter Code ohne
belastbaren Nachweis entfernt.

### Abschlussprüfungen

Geprüfter Code-Stand: `743ec35c846e00cf19a477c77ae92923f6661b4c`; der folgende Bericht ist eine
anschließende reine Dokumentationsänderung. Die kurzen Namen in der Tabelle
stehen für `cargo deny check`, `scripts/gate.sh`, `scripts/gate-features.sh`
und `scripts/gate-wasm.sh`.

| Prüfung | Exit | Dauer |
|---|---:|---:|
| `deny` | 0 | 1.843 s |
| `gate` | 0 | 511.669 s |
| `features` | 0 | 514.334 s |
| `wasm` | 0 | 20.180 s |

Hauptgate: **14.351 Tests bestanden, 21 unverändert übersprungen**,
326,243 s reine Nextest-Laufzeit; Format, Clippy und 3.318 Karten-Payloads
validiert. Feature-Gate: unter anderem **1.996 Client-Tests**, davon 25
`devctl::` bei Mindestzahl 15, und Gateway-`dev-table`. Alle acht WASM-Crates
geprüft. Die vorhandenen Advisory-Ausnahmen bleiben unverändert. Die bekannte
macOS-Linkerwarnung zur Größe der Debug-`__eh_frame`-Sektion ist keine
Clippy- oder Testverletzung.

Der geteilte PostgreSQL lief weiter. Keine echten Modellaufrufe, keine
Produktions-Gateways und keine Serveränderung. Diese Gates betreffen den
eigenständigen P3-Branch; eine zusammengeführte Integration der vier Pakete
und ein CI-Lauf nach Push werden nicht behauptet.

## Build knobs on macOS (6 November 2026)

Measured, not adopted: `.cargo/config.toml` keeps
`-Csplit-debuginfo=packed`. M1 Max, load 4–8, one run per cell, so these
numbers carry no span. Seconds, a target directory of its own per variant.
"One card" is one edited card file, rebuilt.

| Variant | Client cold | Engine tests cold | Client, one card | Engine tests, one card | Client relink | Binary | Target |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| `packed`, `line-tables-only` (today) | 234 | 212 | 51 | 59 | 33.3 | 1018 MB | 22.7 GB |
| `-Csplit-debuginfo=off` | 208 | 208 | 36 | 56 | 13.5 | 1018 MB | 20.8 GB |
| `debug = 0` in dev and test | 216 | 199 | 32.7 | 51.9 | 17.5 | 936 MB | 18.1 GB |

`off` with `rust-lld` does not link: it cannot load the TAPI file from Xcode.
No other fast linker is installed here.

`dsymutil` costs about 20 s of each client link on the Mac. The engine test
cycle barely moves, so it is not bound by linking.

What a backtrace keeps, read raw from a probe of two crates:

- `packed`: every frame with file and line.
- `off`: the panic's location; frames from a library crate keep file and line
  while the target directory stays; frames of the binary crate have a name
  only. A moved binary loses the lines altogether.
- `debug = 0`: the panic's location and names, no lines.

Why it stays as it is: the flag in `.cargo/config.toml` holds for every
profile, `dist` included, so an `off` there would empty a Mac release's
dSYM. Twenty seconds per link on one platform do not pay for that risk.

### The seat bridge's dSYM (3 December 2026)

A Mac release row with a reused engine (`cargo build-client-front --profile
dist --target aarch64-apple-darwin`, `BAYLEE_RELEASE_BUILD=1`), built cold
with `--timings` at `ff2cb048e` on the M1 Max. The machine was shared (load
13–17 at the start, 6–9 at the end) and the build ran under `nice -n 10`, so
the minutes are long; the shape is the finding. 40 min 07 s in all, 97 CPU
minutes.

| Chain | Starts | Steps | Ends |
| --- | ---: | --- | ---: |
| Client crate | 5:30 | front end 3:03, code generation 15:28 on one thread (`codegen-units = 1`) | 24:01 |
| Client binary | 24:01 | thin LTO and link about 9 min, `dsymutil` 6:11 (843 MB of DWARF) | 39:22 |
| Seat binary | 6:35 | link, then `dsymutil` | 40:07 |

The 54 card set crates took 5:46 CPU minutes together, the slowest 14 s, and
were done after 4 min; `baylee-engine` 2:50. Neither is on the critical path.

The seat binary again on its own, everything else built (load 5–8): 24 min
19 s, 26 CPU minutes. Its binary was written 76 s in; `dsymutil` filled the
remaining 23 min on one core, for 107 MB of DWARF. Only the client's dSYM is
packed (`baylee-tools` `package.rs`, `release/handoff.rs`), so this one
was thrown away. With `[profile.dist.package.baylee-seat] debug = false` the
seat crate and binary rebuild in 1 min 45 s and rustc runs no `dsymutil`.
That is in `Cargo.toml` now. It costs the line numbers of the seat crate's
own frames on Linux and Windows. A shipped Mac seat had none, and the seat
installs no crash hook.

On its own this shortens a Mac row by less than a minute, because the client
chain ends 45 s before the seat's did. The next block is the client crate's
15 min of code generation on one thread and its LTO behind it, on every row.

### The client crate's codegen units (3 December 2026)

The same row, the client crate and its binary rebuilt alone at
`ff2cb048e` with `--config 'profile.dist.package."baylee-client".codegen-units=N'`,
M1 Max, load 5–7, `nice -n 10`, one run each. Minutes; the binary in MB.

| Units | Front end | Code generation | Thin LTO and link | `dsymutil` | All | Binary |
| ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 1 | 1:05 | 11:39 | 6:07 | 6:04 | 24:55 | 433.0 |
| 3 | 1:05 | 2:37 | 3:28 | 11:23 | 18:34 | 446.6 |
| 8 | 1:05 | 1:50 | 2:50 | 11:37 | 17:23 | 450.7 |
| 16 | 1:03 | 1:10 | 2:55 | 11:02 | 16:13 | 453.6 |

Without line tables, so without `dsymutil` (the `dev-control` builds below,
which Linux and Windows resemble): 17:52 at one unit (the local engine built
beside it), 6:18 at three, 5:24 at eight, 4:43 at sixteen. From more than one
unit on, `dsymutil` takes about 11 min instead of 6, so a Mac row gains about
6 min where Linux and Windows gain about 11.
The largest process of the rebuild without line tables (`/usr/bin/time -l`,
load 14–22) held 7.96 GB at one unit and 7.23 GB at three, so the rows that
build near their memory (Linux on GitHub, Windows from a profile) gain room.

What it costs at run time, `cargo tools pgo compare` (three rounds; screens
uncapped in the main schedule, three whole games per binary), both binaries
`dist` with `dev-control` and without line tables, no profile:

| Main schedule p50, ms | 1 unit | 3 units | 1 unit | 8 units |
| --- | ---: | ---: | ---: | ---: |
| Lobby | 0.98 [0.95–0.98] | 0.98 [0.98–0.99] | 0.91 [0.90–0.98] | 1.06 [1.05–1.06] |
| Duel | 1.45 [1.43–1.46] | 1.46 [1.45–1.48] | 1.34 [1.31–1.51] | 1.51 [1.50–1.58] |
| Full board | 1.94 [1.90–2.08] | 2.13 [2.12–2.14] | 1.92 [1.77–1.98] | 2.17 [1.98–2.52] |
| A whole game, CPU s | 93.69 [93.43–93.84] | 94.92 [93.82–96.57] | 84.41 [63.51–84.75] | 78.87 [77.07–83.21] |

The first pair ran at load 9–13; the second at 20 and above (85 at its
start), so its game CPU is noise and only its frames say something. Frames
held at the 120 Hz limit in every case. Sixteen units were not compared: the
session ended in that run.

Three units, the most the owner allows (30.10.2026), were in `Cargo.toml` for
`dist` from `2c81e03a6`: 0 to 1 % of the main schedule on the lobby and a duel,
10 % on a full board, for about 11 min less code generation and link on every
client row (6 on the Mac, where `dsymutil` grows). Eight saved another minute
and cost 13 to 16 % everywhere; sixteen saves one more and was not compared.

They were taken out again for 0.3.2 (4 December 2026), because a client
profile no longer reached the build it was trained for. Trained and shipped at
the release commit, the profile left 19 058 of 358 792 functions without counts
on Linux (5.3 %) and 58 274 of 347 511 on Windows (16.8 %), where one unit had
left 1.7 % and 1.8 %; the limit is 5 % (`docs/releasing.md` §"The client's
profile"). A function the crate keeps to itself is named after the unit it is
in (`baylee_client.<hash>-cgu.2;…`), and the harness build (`dev-control`)
cuts the crate into its three units differently from the build that ships, so
the same function carries another name in each. With one unit both builds put
everything in `cgu.0`. Bringing more units back needs a profile whose names
both builds share, proved by a run of `train` and `ship` on a profiled target.

The way taken instead is crates of their own below the renderer, each at one
unit (`docs/architecture.md`, `baylee-client-kit`). The first, the interface
kit, has no `dev-control` feature and is not pinned. Trained and shipped on
the M1 Max (`cargo tools pgo client`, 4 December 2026, the kit's branch on
`9938d6171`), `ship` now holds each renderer crate on its own: 10 657 of
277 758 functions without counts in all (3.8 %), `baylee_client` 621 of
60 972 (1.0 %), `baylee_client_kit` 1 of 738 (0.1 %). A crate whose features
are the same in both builds keeps its names without a pin.

The second is the table half of the client, `baylee-client-table`: the duel
table, HUD, input, host, shell kit, materials and most shaders, split off so
that its code generation runs beside the shell's (`baylee-client`: `main.rs`,
the lobby and the other screens) and not before it. Each crate keeps one codegen
unit. Both have a `dev-control` feature, which the shell forwards to the table,
so both are pinned (`BAYLEE_PGO_PIN_CRATE` holds the two names, each hashed by
its own), and `ship` holds the table to the profile on its own as it does the
shell and the kit. The shortened critical path and the share of functions
without counts are measured after landing.


## A client built from a profile (6 November 2026)

M1 Max, commit 86638cb18, `--release` with `dev-control` in both binaries, plain and
profiled in turn, load 7 to 13. Median [span], frames from 4 pairs, games from 3.
Trained on a lobby walk, one game and a full board, the scenes then measured. The
scenes of `cargo tools pgo client` came later and are wider.

| Main schedule p50, ms, uncapped | Plain | Profiled |
| --- | ---: | ---: |
| Front door | 0.84 [0.81–0.86] | 0.75 [0.73–0.76] |
| Lobby | 0.91 [0.86–0.94] | 0.80 [0.76–0.86] |
| Deck page | 0.93 [0.89–0.98] | 0.85 [0.81–0.88] |
| Duel | 1.54 [1.51–1.61] | 1.36 [1.32–1.38] |
| Full board | 1.82 [1.81–1.87] | 1.63 [1.59–1.68] |

Mean frame, uncapped, stays inside its span: lobby 7.15 against 7.04 ms, duel 7.80
against 7.71, full board 7.98 against 8.11, about 125 to 140 frames a second either
way. The main schedule is not what limits the Mac; whether the GPU or the
presentation does was not separated.

A whole game at 60 frames a second, on one seed, played the same in all six runs (35
turns, sequence 849, life 0 and 37): 124, 123 and 127 s against 124, 124 and 121 s,
since the game runs at the pace of its presentation, and 70.9, 70.4 and 74.4 s of
CPU against 66.3, 65.7 and 63.7 s, about 7 % less. The binary went from 308 to 298
MB. The owner decided for it on 7.11.2026 (`docs/releasing.md` §"The client's
profile").

### On Windows (7 November 2026)

Ryzen 9 3900X, RTX 4070 Ti, 1440×900 at scale 1 on the 2560×1600 screen. The profile
was trained on `d4017a10e` for a generic x86-64; both binaries are `dist` with
`dev-control` and `-Ctarget-cpu=x86-64-v3`, so the profile crossed a CPU target as it
would in a release. `cargo tools pgo compare`, each in turn, machine otherwise idle.
Median [span], frames from 4 rounds, games from 3.

| Main schedule p50, ms | Plain | Profiled |
| --- | ---: | ---: |
| Lobby | 0.89 [0.82–1.02] | 0.76 [0.65–0.85] |
| Duel | 1.64 [1.57–1.76] | 1.40 [1.33–1.47] |
| Full board | 2.34 [2.31–2.52] | 1.99 [1.94–2.22] |

| Main schedule p95, ms | Plain | Profiled |
| --- | ---: | ---: |
| Lobby | 1.13 [1.08–1.18] | 0.97 [0.96–1.01] |
| Duel | 1.93 [1.79–1.94] | 1.59 [1.56–1.61] |
| Full board | 2.63 [2.55–2.74] | 2.24 [2.17–2.39] |

| All threads' CPU per frame, ms | Plain | Profiled |
| --- | ---: | ---: |
| Lobby | 5.94 [5.76–6.39] | 5.56 [4.71–6.15] |
| Duel | 10.01 [9.95–10.40] | 9.30 [8.89–9.56] |
| Full board | 13.61 [11.63–13.70] | 13.01 [11.97–13.66] |

The main schedule falls 15 % on all three. All threads' CPU falls less, since a frame's
time is also the driver's: the duel's spans stand apart, the lobby's and the full
board's overlap. Both binaries hold the limit of 120 frames a second (frame p50 8.33
ms, p99 9.3 to 9.6), so a frame's length shows no difference and no headroom. One
profiled lobby reading held a single frame of 319 ms; its cause was not looked into.

A whole game on one seed played the same in all six runs (turn 27, 114.1 to 114.3 s):
181.0, 172.2 and 166.9 s of CPU against 157.4, 153.9 and 149.0 s, about 11 % less. The
binary went from 288 to 270 MB.

## Long lists and the deck builder (6 November 2026)

The owner reported stutter in the deck builder, long chats, long friend lists and
huge stacks. Measured on the M1 Max, offline, with generated data.

The builder on a list of 400 cards and a sideboard of 100, pool 12 543, capped at
60, load 8 to 12: continuous wheel and pointer over both lists p50 16.7, p99 21 to
40, max 22 to 52 ms; adding and taking away, colour filters, sorting, tabs, grouping
and pool views mostly 19 to 39 ms, once 74, and 67 for a card fresh from the pool. A
commander format makes no difference. Frames of 120 to 370 ms came only while a
release build ran beside the client, and a time profile of the stutter shows no burst
on the main or render thread. A key in the search box cost 25 to 42 ms, the worst
lasting case: 6.6 ms of it folded every name of the pool through Unicode on each key,
now only names that need it (not yet measured again).

So the Mac does not show what the owner saw, and where it was seen is still to be
asked: a real gateway, Windows, the notebook and higher quality presets were not tried.

Windows does not show it either. Ryzen 9 3900X, RTX 4070 Ti, the same list, 7 November,
`dist` with `dev-control` and `x86-64-v3`, plain and profiled in turn, at 1440×900 and
2560×1440, three runs of each, every action a reading of its own, at the limit of 120
frames a second. Opening the builder is the only frame over 50 ms: once a run, 63 to
70 ms, of which 45 to 52 ms in the main schedule, and its cause was not looked into. The
worst frame of everything else over all twelve runs: wheel over either list 16 ms, a key
in the search 27, taking one back 26, adding a card 23, a row 24, a colour filter 20, a
tab 29, sorting 23, a pool view 23. Profiled is a little lower in most of them. That was
a passive client with keys through `/text`; a real gateway and the notebook are still
untried.

The friend list did show it. Every friend stood in the tree, open or not: 500 friends
were 5 377 entities that every frame laid out, picked and extracted, and the median
frame at rest rose from about 4.5 to 7.4 ms with the main thread about 60 % busy.
From 80 friends the drawer now draws 72 rows around the view and empty height for the
rest: about 1 500 entities, the median 5 to 5.6 ms on a slower build (`ci-release`).

The chat is bounded (500 lines a conversation, 200 drawn), and the stack panel already
draws a window of its rows; neither was changed.

## mimalloc, tried on the Mac and left out (7 November 2026)

The owner allowed C code such as mimalloc in the client if it pays, and it was tried
behind the harness's counting allocator, against the same build on the system
allocator. M1 Max, 3 alternating pairs, load 5 to 8, median [span].

| | System | mimalloc |
| --- | ---: | ---: |
| Main schedule p50, duel, ms | 1.79 [1.66–1.81] | 1.74 [1.65–1.75] |
| Main schedule p50, full board, ms | 2.10 [2.04–2.20] | 2.01 [1.92–2.03] |
| Mean frame, duel, ms | 4.59 [4.45–4.63] | 4.55 [4.52–4.99] |
| Mean frame, full board, ms | 5.47 [5.24–6.15] | 5.30 [5.19–5.59] |
| A whole game's CPU, s | 63.2, 63.2, 65.8 | 66.6, 64.5, 61.3 |
| Footprint at a duel, MB | 932–947 | 997–1011 |

Nothing moves outside its span but memory, which grows by about 65 MB, so it stays out.
On a quiet machine the mean frame is 4.5 ms and p99 11 ms, against 7.7 and 25 under
load 7 to 13: the tail of the earlier tables is partly the load.

Windows and Linux have other allocators, so this says nothing of them. To check there:
frame time, a game's CPU and memory, as here; and that the C build of mimalloc works
on each target. It would sit under everything that comes from the network, so the
`secure` feature would have to be measured too.

## Where the GPU's memory goes (7 November 2026)

M1 Max, a small duel, window 1440×900 at scale 2 (2880×1800), `footprint`'s
GPU-owned memory, uncapped, 2 rounds, load 8 to 10. `/images` lists the image assets.

| Anti-aliasing | GPU-owned MB | Frames a second | Mean frame, ms |
| --- | ---: | ---: | ---: |
| Off | 243 | 218 | 4.58 |
| FXAA | 263 | 213 | 4.69 |
| MSAA 2 | 303 | 212 | 4.70 |
| MSAA 4 | 385 | 213 | 4.68 |

It adds up. Without anti-aliasing, about 124 MB of render targets follow from the
window (three swapchain images 62, Bevy's two main textures 41, depth 21) and 116 MB
are 217 image assets: three paintings of 5 to 6 MB and card prints of 1.3 MB at
488×680. MSAA 4 then adds multisampled colour and depth, 142 MB. The split is
reckoned from the formats and matches the total; no tool listed the targets.

So card art is about half of what is not anti-aliasing, more than the earlier note
said. It is bounded by the 256 MB budget. On this GPU none of it costs frame time: the
four settings stand within three percent. Nothing was changed. A card upright in the
hand shows no difference between the four at 2× zoom; a tilted edge on the board was
not compared. Compressed textures would need an encoder at run time or prepared
images, and nothing here asks for them. A GPU that is not tile-based may pay for MSAA
in bandwidth, so that is where to measure next.

## The polish round (12 November 2026)

The backdrops as AVIF loops, the table's carved felt and its tray mats, and
the HUD and lobby polish around them. M1 Max, the built-in display, window
1708×1032 logical (3416×2064 pixels), `ci-release` with `dev-control`, effects
Medium, vsync on, frame limit 60, a passive client, which never rests. Other
sessions compiled throughout: the load average stood between 21 and 95 on 10
cores.

That load decides what can be said. One binary's table read 5.3 and 10.5 ms of
GPU time a frame on two occasions, so numbers from two runs are not compared
here where one run can give both.

### The table's shaders

One client at a duel after the mulligan, the shaders swapped by hot reload
(`dev-reload`): the round's `felt.wesl` and `mat.wesl`, main's, the round's
again. Five seconds of Metal System Trace each, every GPU interval of the
process summed (`cargo tools perf gpu-intervals`), frames from `/perf` over the
same seconds. A screenshot of each confirms which shaders drew.

| Shaders | GPU busy, ms/s | Frames a second | GPU ms a frame |
| --- | ---: | ---: | ---: |
| the round's | 434 | 53.5 | 8.1 |
| main's | 388 | 55.3 | 7.0 |
| the round's | 430 | 56.8 | 7.6 |

The carved channels and the trays cost 0.5 to 1.1 ms of GPU time a frame at
this size, 11 % more GPU time than before, on a GPU that is 43 % busy at 60
frames. It is not split between the felt and the mats: a mat now lays smoke
over its whole face where it drew lines, which is the first place to look. No
effects level takes the relief away, and no weaker GPU was measured; both are
open.

### The flat path at effects Low

The PM's note on the above: give `Low` the flat path or fewer march steps, and
measure it. `Effects::carved` is false at `Low` only; `felt.wesl` then takes
the channel as seen from straight above (no six-step march and secant down
the bank, `cut_hit`) and skips the water's two caustic layers
(`FeltParams::flat`, 0 being the carved table so that a material nobody wrote
is the table everybody knows).

Measured the same way as the table above, but on a **debug** build
(`dev-control`, `dev-reload`), a four-seat Commander table after the
mulligans, effects Medium, the branch forced by hot reload in one client and
alternated, load average 11 to 25:

| Felt | GPU busy, ms/s (each run) | Frames a second (each run) |
| --- | --- | --- |
| carved | 440.9, 453.1, 455.7, 450.7, 454.6, 457.3 | 52.1, 40.6, 53.7, 55.3, 55.3, 54.4 |
| flat | 433.1, 434.8, 429.2, 450.2 | 51.7, 53.2, 35.6, 53.2 |
| mats hidden (`/hide`) | 450.2 | 54.8 |
| felt hidden (`/hide`) | 438.5 | 54.2 |

The flat branch reads about 3 % less GPU time (means 452 against 437), which
is the size of the spread between runs of one shader (4 %). The last row says
why nothing better can be read here: with the whole felt not drawn the figure
moves by the same 3 %. GPU busy time summed over the process does not resolve
one material on this GPU, which clocks itself to the work; a frame-time
reading on a GPU that is the limit would, and none was at hand. No weak GPU
was measured, so the saving where it matters is still an assumption.

What was decided on that: `Low` draws flat, because `Low` is where a software
rasteriser starts (`Graphics::auto_preset`) and there every march step is CPU
time, and because the two looks differ by little at a table's distance.
`Medium` and `High` stay carved: every laptop and phone starts on `Medium`,
and the carved table is the table. One trace also showed about 31 ms/s of
compute intervals, which is Bevy's GPU preprocessing and not ours; it is the
next thing to look at (`NoIndirectDrawing`, `use_gpu_instance_buffer_builder`).

### The backdrops

Before: two 4K `.mp4` files played through the player's own `ffmpeg`, a
process of its own. After: two 1280×720 AVIF loops decoded on a parked thread
in the client. The rows were taken hours apart under different load (before at
the round's start on d8b98be1d, after at its end), so they compare roughly.

| Screen | | Frames a second | CPU, client + ffmpeg | RSS, client + ffmpeg |
| --- | --- | ---: | ---: | ---: |
| Login | before | 52 | 46 % + 14 % | 652 + 926 MB |
| | after | 60 | 67 % | 694 MB |
| Lobby | before | 58 | 63 % + 28 % | 606 + 885 MB |
| | after | 60 | 69 % | 668 MB |

A second run after, in a load spike, drew 37 and 28 frames at 52 % and 44 %:
the frame rate in this table is the machine's hour more than the build's. What
holds is the process that is gone, with its 0.9 GB, and the files: 115 MB of
`.mp4` left the package for 2.2 MB of AVIF in the binary.

`rav1d` unoptimised is seconds a frame, so the dev profile builds it at
`opt-level = 3`: the four `vista::loops` tests went from 10.2 s to 1.9 s.

### At rest

`/changed` over 120 frames at the duel counts 22 461 writes with the round and
22 327 without. A passive client never rests, so this says only that the round
added no writer that runs every frame. What the round added that could write
at rest compares first and has a test: the menu's arrival
(`the_menu_arrives_from_its_corner_and_then_rests`), the toast lane over the
update card (`the_toast_lane_stands_on_the_update_card_and_not_over_it`), the
preview's rise (`hud::overlay::pop`).

## The 4K loops and the menus' frame rate (18 November 2026)

The owner asked for less GPU load after the loops became 3840 × 2160 at
60 fps (`dcf83e9d0`). M1 Max, the built-in display at 120 Hz, window
1708 × 1032 logical (3416 × 2064 pixels), `ci-release` with `dev-control` and
`dev-reload`, preset `High` (MSAA 4×, effects `High`), a passive client, which
counts as touched every frame. Five seconds of Metal System Trace per row,
every GPU interval of the process summed (`cargo tools perf gpu-intervals`),
frames from `/perf`, CPU from `ps -o cputime` over the 20 to 37 s a trace takes
to attach and stop. Other sessions were idle: load average 9 to 15 on 10 cores.

| Screen | Frames a second | GPU, all channels, ms/s | of it fragment | CPU |
| --- | ---: | ---: | ---: | ---: |
| Front door, as `High` drew it | 108 | 444 | 383 | 319 % |
| Front door, frame limit 60 | 59.5 | 297 | 263 | 291 % |
| Front door, backdrop hidden (`/hide vista`) | 113 | 399 | 370 | 64 % |
| Lobby, frame limit 60 | 59.3 | — | 294 (depth 0) | 169 % |
| Lobby, backdrop hidden | 59.9 | — | 287 (depth 0) | 33 % |
| Duel after the mulligan, frame limit 60 | 59.9 | — | 257 (depth 0) | 50 % |
| Duel, felt, mats and sky hidden | 59.5 | — | 123 (depth 0) | 48 % |

What that says:

- **The frame rate is the lever, and the menus drew twice what their picture
  needed.** `MENU_ACTIVE_FPS` = 120 came with the 120 fps loops of 15.11.; the
  loops are 60 fps, so on a 120 Hz display every second frame was the same
  picture again. A menu now holds 120 for `MENU_SMOOTH_SECS` (3 s) after the
  last input and then draws at `MENU_FILM_FPS` (60): a third less GPU time at
  the front door (444 → 297 ms/s). The second row is the same binary capped
  by its frame limit, which is what a quiet menu now does; the change itself
  was not traced live, because only a passive client can be driven silently and
  a passive client is never quiet.
- **The loop is cheap on the GPU and dear on the CPU.** Hiding the backdrop
  takes 13 ms/s of fragment time away at the front door and 7 in the lobby,
  inside this method's noise; the upload shows as 15 to 32 ms/s of compute
  intervals. What it costs is decoding: 2.5 cores for the world (28 Mbit/s of
  AV1 at 4K60) and 1.4 for the tavern (8.7 Mbit/s), nearly all of it in
  `rav1d`'s coefficient decoding and CDEF (`sample`). That is the price of the
  picture the owner asked for; a lower bitrate or 30 fps would cut it and was
  not done.
- **No single drawing explains the menus' GPU time.** With every material of
  ours hidden the lobby still read 217 ms/s of fragment time at 60 frames. The
  suspicion was `bevy_ui`'s box shadows, which shade the whole panel under
  three layers with four samples each; one sample instead of four
  (`BoxShadowSamples(1)`) read 202 ms/s, inside the noise. So the shadows are
  not it on this chip, and nothing was changed there. As on 12.11., the summed
  busy time does not resolve one material on this GPU, which clocks itself to
  the work. On a phone's chip they were half the menus' time
  (§"The phone", 29 December 2026).
- The duel's felt, mats and sky are half its fragment time (257 → 123), as
  they were; nothing new there.

Not measured: `High`'s 120 frames at the table (it is the preset's frame
limit, a knob), a 60 Hz display (unchanged by this), a weaker GPU, energy.

## The holidays in the lobby (24 December 2026)

The plain tavern, the tree, and three stretches of the fireworks in turns in one
session, three rounds of nine seconds each; `release` with `dev-control`, headless
on the Linux PC (Ryzen 9 3900X, RTX 4070 Ti) under a load average of 9 to 25. A
window without focus is held at 60 frames a second, so the frame times say
whether it keeps them and the GPU's load times its clock what that costs. This
round has the shader before the saving below.

| p50 / p95, ms, the middle value of three | Plain | Tree | Salvo | Middle | Finale |
| --- | ---: | ---: | ---: | ---: | ---: |
| 3840 × 2160, effects `High` | 16.7 / 18.0 | 16.8 / 22.0 | 16.7 / 19.8 | 16.7 / 17.6 | 16.6 / 18.2 |
| 1920 × 1080, `High` | 16.7 / 17.2 | 16.7 / 17.5 | 16.7 / 17.2 | 16.7 / 17.6 | 16.7 / 17.7 |
| 3840 × 2160, `Medium` | 16.7 / 17.3 | 16.7 / 17.3 | 16.7 / 20.1 | 16.7 / 21.2 | 16.6 / 21.0 |

The fireworks' own work, at 4K at one frozen moment of the finale (3:51), three
rounds, the two shaders swapped in one process (`dev-reload`). MHz are the load
times the clock, of about 2,700 the card has:

| Effects | Plain | Every pixel asked | Only where sparks are seen |
| --- | ---: | ---: | ---: |
| `High` | 114 | 459, 464, 468 | 350, 379, 369 |
| `Medium` | no clean reading | 401, 395, 393 | 270, 270, 273 |

What is behind the people and below the table is not asked for sparks, a burst's
glow ends where nothing of it is left to see, and `Medium` draws a layer and a
part of the trails less. The number of sparks in a layer costs nothing by itself.

**Open:** no weak GPU was measured, neither the M1 nor a phone. Both start at
`Medium` and draw the fireworks. By the share above they are a real load there,
and the automatic quality of phones and browsers has a third, smaller step for
them (`FilmOnly`), which was not measured either. Effects `Low` and reduced motion
leave them out.

## The phone

Measured on 29 December 2026.

A Pixel 6 Pro (Mali-G78, Android 17, 3120 × 1440, 60 Hz), over wireless `adb`
and off the charger or on a wireless one. `release` with `dev-control`, but
without link-time optimisation and with 16 codegen units; how far that is from
the shipped profile was not measured. The screen was touched on an empty spot
about once a second, or the client would have rested. Ten to fourteen seconds a
row, most rows once.

A phone's graphics chip changes its clock with the work and with the heat, so
milliseconds of two rows do not compare. The tables give the frame's median
time multiplied by the clock, in million cycles. Where a row reaches 60 frames
that is an **upper bound**: the chip lowers its clock when it has time left, but
some waiting stays in it. "Status" is Android's thermal status, 0 to 6; the
temperature is the battery's.

**The table as it was**, opening hand, status 3, 41.8 to 42.2 °C, clock 202 to
493 MHz:

| Scene | Mcycles | Frames |
| --- | ---: | ---: |
| Bevy's two passes: MSAA 4×, off, FXAA | 26, 26, 27 | 19, 15, 14 |
| Our one pass: MSAA 4×, off | 27, 27 | 14, 15 |
| Our pass, 4×, at 0.75, 0.6, 0.5 of the size | 18.6, 13.7, 11.1 | 20, 27, 30 |
| The same at 0.6, samples off | 12.3 | 26 |
| 4× without the sky: Bevy's, ours, ours at 0.6 | 14.0, 11.8, 7.9 | 22, 23, 36 |
| 0.6 without sky and shadows; without sky and felt | 5.7; 4.8 | 41; 42 |

The sky was more than half of a frame, and beside it nothing else could be seen:
neither the smoothing nor the number of passes. Samples cost little on this
chip, so FXAA, which has to read the picture back, is no step down here.

**With the new sky and felt** made at the same time, status 1 to 2:

| Scene | Mcycles | Frames |
| --- | ---: | ---: |
| Opening hand at night, 37 to 38 °C: 0.6; 1.0; Bevy's passes | 8.7; 11.4; 14.9 | 60; 55; 33 |
| 30 permanents, 41 °C: 0.6; 0.75; 1.0; Bevy's passes | 8.3; 8.5; 10.6; 12.7 | 60; 57; 34; 19 |

Now the one pass shows, too: a sixth to a quarter less than Bevy's two at the
full size. What a phone starts with, 0.75, was chosen from pictures of one
stopped board: at 0.6 the cards' lines of text run together, at 0.75 they look
as at the full size. A card's name on that board is about eight pixels high at
any size, so it is read in the preview, which is interface and always sharp.

**The lobby**, status 1, 38 °C, tree and film shown:

| Box shadows | Mcycles | Frames |
| --- | ---: | ---: |
| Bevy's | 11.7, 13.3 | 49, 43 |
| Ours (`softshadow.rs`) | 8.8, 9.6 | 60, 60 |
| None | 7.9, 7.9 | 60, 60 |

**The render threads**, table at 0.6, four runs of eight seconds in one client,
one way and the other in turns (`simpleperf stat`): 47.9 and 47.4 million
processor cycles a frame on Bevy's pool, 30.6 and 30.0 on one thread, at 52, 47,
51 and 47 frames. Four cold starts each: first picture after 1.46 to 1.59 s on
one thread and 1.50 to 1.58 s on the pool, the sign-in's form after 2.5 to 2.8 s
on either. A table opened in 7.8 s against 8.5 s, once each.

**After ten minutes** (30 December 2026, a full table of 30 permanents, on the
wireless charger, touched all the time, effects Auto): 59 frames in the first
two minutes at 36 °C, 46 to 50 from the third on at 38 to 42 °C, 95 % of them
under 26 ms. The scene went from the full size to 0.75 in the fifth minute and
to 0.6 in the eighth. Cold, 33 °C, the same table has 60 at the full size.

**The way to a table**: 60 frames while the cover stands, after one of 137 ms.
**The home page**: 60 with its December parts, 36 °C; snow, tree and paintings
hidden one by one change nothing that can be seen in the rate. From January to
November neither snow nor tree is drawn.

**Open:** the shipped profile, and any other phone.

### The phone's memory

Measured on 30 December 2026, `dumpsys meminfo`, the whole process. A third of
the "code" is pages of the library's file, which Android can drop at any time;
the measuring package has 80 MB more of them than the shipped profile.

| State | Before | After |
| --- | ---: | ---: |
| Front door | 1.87 GB | 1.10 GB |
| Full table, 30 permanents | 1.95 GB | 1.13 GB |
| The same after ten minutes | not measured | 1.13 GB |
| Home page after a table | not measured, 1.53 GB half way | 1.27 to 1.34 GB |

What it was, largest first:

- **Lobby and Tower paintings at the table**, about 400 MB: nothing let go of
  them. On a phone they are given back once the table stands and read again as
  the game ends (`quality::LOADS_LATE`, `vista::rest_at_a_table`,
  `home::scene::rest_at_a_table`). The way back shows a dark ground for about
  half a second.
- **The graphics library's blocks.** wgpu asks for blocks of 64 to 128 MB on
  this chip and gives one back when it is empty. A single card kept a block, and
  1007 MB were held for 581 in use. Blocks of 4 MB hold 372 for 284 (`gpu.rs`).
- **Bevy's books of the entities' kinds**, 90 MB of ordinary memory: a list for
  each kind, as long as the highest bundle number ever inserted into it. Now
  22 MB (`early.rs`); `/archetypes` counts them.
- **Stills of 3840 × 2160** before a film of 1280 × 720, 33 MB each. A phone has
  its own of 1920 × 1080, which also takes 15 MB off the package.
- **Shadow maps** for lights that do not exist, 43 MB (`unlit.rs`).

Forty tables opened and left one after another: the graphics library's books
and the heap stay where they are. The driver's own share grows over the first
ten and then swings without a trend. From the second table on the whole is 1.19
to 1.30 GB at the table and 1.27 to 1.39 GB in the lobby.

What is left at a full table: about 100 MB of card pictures (the cache's bound),
90 MB for the window's five images, 40 MB for the two pictures bevy draws the
interface into, 32 MB for the books of bevy's shared mesh buffers (4 MB for each
of eight, whatever is in them; it takes a change to the `offset-allocator`
crate), some 100 to 150 MB the driver keeps for itself, and about 65 MB of the
library's own tables, which Android has to write to once when it loads it.

To look again: `/images {"allocator":true}` (the graphics library's books, with
how full each block is), `/images` (every picture by its file), `/allocs
{"live":true,"from":8192}` (who holds the heap, by call stack) and
`/archetypes`.

## One shader at a time

Measured on 29 December 2026.

`/perf` says what a frame costs, `/hide` what one kind of drawing adds to it.
Neither resolves a shader that takes a tenth of a millisecond, a passive window
never gets the card to its full clock, and neither says anything about a screen
nobody opened. `crates/baylee-shader-lab` draws each shader alone:

```bash
cargo run -p baylee-shader-lab -- cost                                # counted; no graphics card needed
cargo run -p baylee-shader-lab --features card -- time                # every scene, milliseconds
cargo run -p baylee-shader-lab --features card -- time --tree before=../main --tree after=. --scene felt
cargo run -p baylee-shader-lab --features card -- draw --tree before=../main --tree after=. --out /tmp/pairs
cargo run -p baylee-shader-lab --features card -- draw --scene felt --with params.ambient=0.38,0.58,1.05,0.38 --screen 844x390 --out /tmp/night
cargo run -p baylee-shader-lab --features card -- sheet --out /tmp/sheet.png --title 'The felt' --pair 'By night=/tmp/old/felt-now.png,/tmp/night/felt-now.png'
```

- **The shader is the renderer's**: composed by Bevy's own `ShaderCache` out of
  a checkout's `.wesl` files, over stand-ins for Bevy's modules (`stubs/`).
- **A scene** (`src/scenes/`) is a size, uniforms by name and pictures: a
  plausible moment, set by hand from the Rust that writes the uniforms. An
  unknown field fails.
- **Times** are the card's own timestamps round a render pass that repeats the
  scene until it lasts 6 ms, with a constant load drawn before each so that the
  card holds its clock. Two trees take turns, 15 rounds, the median counts. The
  same tree against itself stands within 0.2 %.
- **Pairs**: `draw` prints the RMSE and the share of pixels off by more than 2
  and more than 8 levels, and writes before, after and sixteen times their
  difference side by side.
- **The guard**: `tests/budget.rs` counts scalar operations and texture reads
  along each shader's dearest path and holds them to `budget.txt`. It takes a
  second, opens no graphics card and says what to do when it fails. A count
  ranks and guards; it does not predict milliseconds.

- **A change of uniforms or pictures** gives a shader other scenes than its
  forerunner had, and two trees no longer fit one lab. Draw the old pictures
  with the old checkout's lab and hold the new ones to them with `--against`.
- **Sheets** are for people: old and new side by side, and below each the place
  where they differ most.

### What each shader costs

RTX 4070 Ti, 3840 × 2160, milliseconds a frame for everything of its kind a
full table or page shows. The machine built other things at the same time (a
load of 40 to 220 on 24 threads); the spread within a scene stayed below 1 %.
Of the felt's time 0.047 is the card's own for filling so many pixels.

| Shader, and how much of it | before | after | |
| --- | --- | --- | --- |
| Felt | 0.408 | 0.168 | −59 % |
| … at effects Low | 0.390 | 0.146 | −63 % |
| … eight seats | 0.410 | 0.172 | −58 % |
| … Advent | 0.550 | 0.220 | −60 % |
| … ranked: Paper, Silver, Champion | 0.397, 0.420, 0.506 | 0.192, 0.203, 0.271 | −52 to −46 % |
| … Adventure: town, forest, vault | 0.441, 0.414, 0.431 | 0.202, 0.195, 0.206 | −54 to −52 % |
| … its first moments, before its tables are there | 0.801 | 0.670 | −16 % |
| Loading screen, to the table | 1.739 | 0.140 | −92 % |
| … while it opens | 1.728 | 0.307 | −82 % |
| … after signing in | 0.164 | 0.157 | −4 % |
| 40 cards; foil; galaxy | 0.095; 0.122; 0.139 | 0.024; 0.043; 0.060 | −75; −65; −57 % |
| 40 cards that sleep; as text | 0.095; 0.101 | 0.030; 0.088 | −68; −13 % |
| A card in the interface; foil; a hand of 7 | 0.034; 0.044; 0.027 | 0.006; 0.014; 0.009 | −84; −69; −65 % |
| 2 mats; on turn; with a picture | 0.105; 0.105; 0.130 | 0.071; 0.081; 0.105 | −33; −23; −19 % |
| 2 arrows | 0.087 | 0.017 | −80 % |
| The table's frontal | 0.046 | 0.036 | −22 % |
| Home page; at 1920 × 1080 | 0.122; 0.059 | 0.086; 0.031 | −30; −48 % |
| A page's landscape; under its film | 0.094; 0.055 | 0.095; 0.043 | +1; −22 % |
| The glow round a rank | 0.058 | 0.036 | −38 % |
| Advent: the calendar's snow; 24 doors shut; opened | 0.232; 0.394; 0.404 | 0.156; 0.283; 0.249 | −33; −28; −38 % |
| The lobby's Christmas tree | 0.148 | 0.130 | −12 % |

Dice came later (30 December 2026) and were timed on an integrated Radeon
780M, where the felt takes 0.45 ns a pixel: a d20 as large as on a table at
3840 × 2160 costs 0.244 ms in crystal, 0.052 in resin or metal, and its shadow
0.055. Crystal is nine times the felt's price for a pixel, but six dice, the
most a phone shows, cover about one pixel in a hundred there. Reckoned from
the Pixel's felt below that is about 0.3 ms a frame while they are on the
table, so the phone draws the same crystal as a desk, its far edges included.
This is reckoned and not measured on a phone.

Phones are where it matters. A Pixel 6 Pro at a table with an opening hand
spent 3.1 million cycles a frame on the felt, then 2.0 once its reads were
three instead of nineteen (4 ms at the clock it held), before the last of the
three steps below; `/hide` says so there. A software rasteriser
(llvmpipe, 960 × 540, with a spread of a third) went from about 40 to 25 ms for
the felt, and to 16 at effects Low, which used to cost it as much as High.

The same phone on 30 December, light profile, one run each, with all of this in:

- **Loading screen to a table**: 60 frames a second, median 16.2 to 16.9 ms, at
  33 °C; 47 in its first second, with one frame of 137 ms. Frame times wait for
  the display, so they bound the shader from above. It was not measured before.
- **Home page in December**, 36 °C: 59.7 frames, 9.5 and 9.8 million cycles.
  Without the snow 8.7, without the paintings 9.5: the snow takes about one
  million, the paintings no more than the scatter. With the date in March tree
  and snow are not drawn, and the page takes 7.7 to 7.9.
- **The felt at a resting table** could not be told from the scatter by hiding
  it. Low rests at 30 frames and High at 60, so the two do not compare.
- **The polynomial of `colour.wesl` against the power** was not measured.

In the client itself, a duel at rest at 3840 × 2160 with the card at a steady
780 to 1110 MHz, the whole opaque pass, sky and all, takes 0.58 million cycles
(six readings of four seconds). The felt alone takes 0.47 in the lab once its
tables are there and 1.9 before, so they do arrive.

What did it, dearest first:

- **What stands still is worked out once.** The felt's slow fields and the
  distance to the nearest channel are pictures now, painted beside the frame
  when a table is cut (`feltwarp`, `feltcut`) and drawn from formulas until
  they are there. The loading screen's motes are placed on the CPU, which also
  says for each column and row of the picture which of them it can show, a bit
  for each: until the dial opens nearly every pixel asks for none, and then for
  about ten, where each asked for all 28. Asking for all 28 again moves no
  pixel by more than two levels, while it opens or before.
- **One picture of noise** (`tilenoise`) instead of four hashes a value.
- **`select()` works out both sides.** A card worked out foil, sickness and
  sweep for every pixel and threw them away. A branch on a uniform is free, and
  one on what a pixel shows is worth it where a part is dear and small.
- **A pipeline for each dressing** of the felt, so none carries another's work.
- **A closed form instead of a loop**: the arrow's nearest point is Newton's in
  three steps instead of the least of twenty pieces.
- **Smaller copies of the paintings**, made once: the home page read its
  painting four times a pixel wherever the window is smaller than it.
- **Lists with what counts in front**: of the home page's lights only those
  that burn are looked at.

What the pictures say: cards, mats, frontal, glow, Advent and the login scene
are the same to within one level. The felt is 1.6 levels off (RMSE) with 1.4 %
of its pixels off by more than eight: the currents have another grain, and a
crack as fine as a hair ends a little sooner; at the size of a phone the dots
that sparkled in its channels are gone. The wood and the moss of Adventure have
the same grain in other places. The arrow's curve is round, and its head has a
point, smooth edges and its own glow.

Measured and left alone:

- **Snow in the lobby** (0.26 to 0.28, five weeks a year, off at effects Low):
  four fifths are its flakes, about 0.04 for each depth. Nothing cheaper looked
  the same.
- **Fireworks** (0.17, one night) already find a spark instead of looking for it.
- **The painting under the home page's film** is drawn although the film covers
  most of it: 0.04 to save on a desktop, and phones do not show it.
- **Mips for the felt's noise** moved no pixel by more than two levels at any
  size and cost 2 %.
- **sRGB by a polynomial** (`colour.wesl`) instead of a power costs this card
  as much as it saves (−0.5 % for the felt, +1 % for a landscape). It is there
  for the phones, which work a power out in their slowest unit.
- Everything else takes less than 0.05 where it is largest: marks, badges,
  plates, shells, chat glass, deck frames, auras, rank badges, insignia, item
  and challenge art, reward, finale, donation, sheen, header. The elimination's
  0.14 lasts one second.

Not timed: the shaders of the Adventure world's three-dimensional scene, the
dice, the memorial pages and the inlays on the backs of cards. The lab counts
their work and holds them to their ceilings like all others.

A desktop card hides what a phone feels: texture reads are nearly free on it,
bandwidth is not the limit, and it draws no tiles. The order above is this
card's.

## The sky behind the table

Measured on 29 December 2026.

The sky was the dearest thing in a duel's picture: on a Pixel 6 Pro about 15 of
the frame's 27 million GPU cycles, on a desktop card at noon more than
everything else in the opaque pass together. It summed its clouds from hashed
noise in every pixel of the window, and the table was then painted over three
quarters of them.

RTX 4070 Ti at its idle clock (210 MHz), two seats against the house, GPU
timestamps (`BAYLEE_DEV_GPU=1`, `/perf`), the opaque pass with the sky less the
same pass with `/hide "sky"`:

| Window | Hour | Before | After |
| --- | --- | ---: | ---: |
| 1920 × 1080 | noon | 2.63 ms | 0.25 ms |
| 1920 × 1080 | night | 1.56 ms | 0.29 ms |
| 844 × 390 | noon | 0.40 ms | about 0.02 ms |
| 844 × 390 | night | 0.215 ms | about 0.03 ms |
| 3840 × 2160 | noon, all passes | 10.4 ms | 1.1 ms |
| 3840 × 2160 | night, all passes | 5.5 ms | 0.9 ms |

The 1080p rows are the middle of seven pairs (single pairs 0.09 to 0.27 at noon,
0.26 to 0.63 at night), the 4K rows of three (0.4 to 1.4). At 844 × 390 noon has
two pairs (0.019 and 0.026; the clock moved in the third) and night three. A
small difference of two large numbers scatters; the sky alone does not. Over a
whole window of 1920 × 1080 at full clock (`shader-lab time`):

| Hour | Before | After |
| --- | ---: | ---: |
| noon | 0.224 ms | 0.043 ms |
| evening | 0.299 ms | 0.043 ms |
| blue hour | not measured | 0.066 ms |
| night | 0.118 ms | 0.065 ms |

On the Pixel 6 Pro (frame time × clock, because the chip slows down when it has
time left; opening hand, light profile, one run of 14 s each). Where a scene
reaches 60 frames a second some waiting is in the number, so it is an upper
bound; the full-size row is nearly free of that. The rows after the change are
commit `2f1f84a68c`, before the last round of the picture (alone on the desktop
card the final sky is 5 to 8 % dearer than that one was); noon at full size was
not measured:

| Scene | Hour | Sky, Mcycles |
| --- | --- | ---: |
| full size, 4x, before (warmer: thermal status 3) | not noted | about 15 of 27 |
| full size, 4x | night | 1.7 of 11.4 |
| inner size 0.6, 4x | night | at most 0.65 of 8.65 |
| inner size 0.6, 4x | noon | at most 0.3 of 8.2 |

What did it, in the order of what it brought:

1. **Drawn after the table.** Bevy keeps no order among opaque things. As
   `AlphaMode::Mask` the sky is in the phase that follows them in the same
   pass, its shader discards nothing, and the depth test throws a covered pixel
   away before it is shaded: 24 % of the window's pixels instead of all of
   them. Alone this took noon from 2.63 to 0.73 ms.
2. **One picture instead of sums.** Clouds, hills and Milky Way read a tiling
   512 × 512 picture of noise with mips, painted on the processor at start, four
   rows a frame. A cloud is three to eight reads. On the Pixel the main
   thread takes 10 to 11 ms a frame in the first seconds and 7.7 later, with
   all other start-up work in that, so the painting is at most 3 ms a frame.
3. **The hills first**, front to back: under the hand's glass nearly every pixel
   is a hill, and a hill needs one to four reads.
4. **No depth written**: nothing is drawn behind it.

What was not done: a small texture of the clouds, refreshed a few times a
second. The phone's numbers do not ask for it, and it would bring a second
render target, a low resolution and a step at each refresh.

The simple sky of effects `Low` is for software rendering, where every operation
is the processor's; a software rasteriser starts at `Low`. On this card it costs
what the full one does. On `llvmpipe` the sky alone was cheaper in each of seven
pairs, by 31 to 58 % in six and 12 % in one (a shared machine, so the times
themselves say little). In the client there, 1280 × 720 at the level it starts
with, frames counted over 7 s, four pairs each:

| Hour | Frame with the sky | without | The sky |
| --- | ---: | ---: | ---: |
| noon | 94.5 to 96.3 ms | 84.3 to 88.6 ms | about 7 ms |
| night | 97.4 to 98.8 ms | 85.8 to 88.4 ms | about 11 ms |

What is dear there is the rest of the table.

A trap on the way: with `dev-reload` a client takes a changed `sky.wesl` at
once. If its uniform grew, the running binary no longer matches and the client
stops with a graphics validation failure.
