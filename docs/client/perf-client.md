# Measuring a frame

[Documentation](../README.md) › Testing

**What this is.** How to tell what slows the client down and which limits
it enforces. **For** anyone changing the renderer, assets or build settings.

**In short.** Reproduce the same scene at the same pixel size. Measure frame
time, CPU work and GPU work separately. Compare the pictures too. Keep
results in [the measurement log](../history/2026-12-30-perf-client.md) or a new dated report.

## How it was measured

Use a local development build with `dev-control` and the
[end-to-end harness](../dev/e2e.md). Fix the scene, camera, window size in
physical pixels, frame cap, focus and graphics choices. Let assets arrive
before sampling steady play. Measure loading separately.

| Readout | What it measures |
| --- | --- |
| `/perf` frame time | Time between frames. Report the median and the slow tail so that a hitch stays visible. |
| Main schedule | Time from Bevy's `First` through `Last`. Rendering can run alongside it. |
| Allocations | Work observed by the counting allocator in the development build. |
| GPU | On Vulkan and DX12, set `BAYLEE_DEV_GPU=1` before launch for per-pass results. On Metal, use a Metal System Trace. |

[The probe](../../crates/baylee-client/src/devctl/perf.rs) limits samples with
`MAX_SAMPLES`. Use `/hide` to remove one kind of drawing. Compare both the
time saved and what disappears in a screenshot. Close the test client and
check it exited.

On Metal, export the GPU intervals and run
`cargo tools perf gpu-intervals TABLE [PROCESS]`. Busy milliseconds per
second measure how much the GPU works. Divide by the frames drawn for
cost per frame. An idle GPU can slow its clock, so record both.

## The phone

[Automatic quality](../../crates/baylee-client-core/src/graphics/adaptive.rs)
samples active scenes separately. A window needs at least 2.5 seconds and
`FEWEST` frames. Below 43 frames per second it can reduce work. Recovery
requires sustained windows at 56 or more. A failed recovery increases the
wait before the next attempt.

[The table](../../crates/baylee-client-table/src/quality.rs) starts one step
down on mobile and waits a minute before trying to restore detail. In the
browser it can reduce edge sampling automatically. A smaller scene there
requires an explicit choice. Record the active settings with the result.

The [image cache](../../crates/baylee-client-core/src/images.rs) uses
`MOBILE_BUDGET_BYTES` for browser and mobile textures. Check texture pressure
separately from time spent drawing the scene.

Memory decides whether Android keeps the app. On 30 December 2026 a Pixel 6 Pro
held 1.10 GB at the front door and 1.13 GB at the first full table, with the
lobby's paintings given back while a table stands. From the second table on it
is 1.19 to 1.30 GB at the table and up to 1.39 GB in the lobby, and it stays
there over forty tables. Measure after several, not at the first. Look at it
with `/images {"allocator":true}` (the graphics library's books, with how full
each block is), `/images` (every picture by its file),
`/allocs {"live":true,"from":8192}` (who holds the heap, by call stack) and
`/archetypes`. The [log](../history/2026-12-30-perf-client.md#the-phones-memory)
says what each part costs and what brought it down.

## One shader at a time

The [shader test](../../crates/baylee-shader-lab/tests/budget.rs) counts scalar
operations on the most expensive path and texture reads against
[budget.txt](../../crates/baylee-shader-lab/budget.txt). These are counts,
independent of the GPU. Time a deliberate increase with `shader-lab time --tree`
(feature `card`), compare the images and explain the trade in the commit.
Only then regenerate ceilings with `cargo run -p baylee-shader-lab -- budget`.

### The flat path at effects Low

[`Effects::carved`](../../crates/baylee-client-core/src/graphics.rs) selects
the relief on the table. Compare Low with the same camera at a higher
effects setting. Hold scene size and edge smoothing fixed.

## A client built from a profile

Profile-guided optimisation uses a training run to tell the compiler which
paths are common. Compare trained and ordinary binaries on the same scenes.
[The comparison tool](../../crates/baylee-tools/src/pgo/compare.rs) records
the middle value and spread. Keep the training workload with the report.

### On Windows

Use the [Windows profile comparison](../history/2026-12-30-perf-client.md#on-windows-7-november-2026)
for the workload and [release instructions](../releasing.md) for what ships.

### The client crate's codegen units

A codegen unit is a piece the compiler can optimise separately. Compare
build time and frame cost together. Check the selected profile in
[Cargo.toml](../../Cargo.toml) before comparing a package check with a release.

### The seat bridge's dSYM

The distribution profile disables debug information for `baylee-seat`.
This avoids building a separate Mac debug-symbol bundle for the bridge.
The client keeps its own line tables.

## Windows

For general rendering and driver comparisons see the
[Windows traces](../history/2026-12-30-perf-client.md#windows-8-october-2026).
For the game behind a frame see [engine performance](../dev/perf-baseline.md).

## The sky behind the table

[The sky renderer](../../crates/baylee-client-table/src/sky.rs) covers the
camera's view with a rectangle. Match pixel dimensions and the time of
day when comparing the [sky measurements](../history/2026-12-30-perf-client.md#the-sky-behind-the-table).
