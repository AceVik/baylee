# Measuring the engine and servers

[Documentation](../README.md) › Testing

**What this is.** How to compare the cost of the same game across builds.
**For** developers changing the engine, a seat or the messages between them.

**In short.** First prove that the two runs play the same games. Then time
them without the verification work. Compare the same build profile and
machine. The [measurement log](../history/2026-12-29-perf-baseline.md) records
the hardware, workloads and results of earlier runs.

## A small operation

Run `cargo bench -p baylee-engine --bench basics -- --quick` for a first
look. Drop `--quick` to take a longer sample. Pick the operation that your
change reaches in [the benchmark](../../crates/baylee-engine/benches/basics.rs).
A large battlefield tests the cost per object. A deep stack of abilities
tests whether a refresh wastes time visiting things it cannot change.

[CI](../../.github/workflows/ci.yml) runs the quick benchmark. Its wall time
on a shared runner sets no percentage limit on a change.

### The arena is copied a chunk at a time

[A checkpoint](../../crates/baylee-engine/src/arena.rs) shares chunks of slots.
The first write copies the affected chunk. Compare cloning alone with an
answer that changes objects. A cheap clone can move work into the next write.

## A whole game

[`engine_perf`](../../crates/baylee-perf/src/bin/engine_perf/main.rs) fixes
the tables, seeds and answer limit in `TABLES`, `SEEDS` and `MAX_ANSWERS`.

| Workload | What it includes |
| --- | --- |
| `house` | House players and the state hash after each answer |
| `frames` | A connected seat, including building and encoding its messages |
| `decide` | Views and questions for externally driven seats, with a house answer in place of a network prediction |
| `search` | Forks and short games from a seat's observations. Requires the simulation feature. |

1. Build the measuring program with `cargo build --profile selfplay -p baylee-perf --features simulation`.
2. Run `target/selfplay/engine_perf house --verify` on each revision.
   Compare the lines per game. They cover answers with their seats, views,
   questions and state hashes. Investigate any difference before timing.
   For view compression use `--verify --patches` to check reconstruction.
3. Repeat with the workload you need. Remove `--verify` before counting
   instructions in `play_all` or timing on a quiet machine. Keep input,
   profile and compiler fixed. For one game use `--game <id>`.
4. Save the two revisions, commands, hardware, sample spread and verification
   result together in a dated report under [history](../history/).

For a server change, separate encoding time from traffic and elapsed time.
The [frame benchmark](../../crates/baylee-engine-server/benches/frames.rs)
exercises the server side. For time spent drawing, use [client performance](../client/perf-client.md).

### What a build for one CPU gains

Compare the portable build and the tuned build on the same processor with
the same recording settings. Keep the CPU and compiler flags with the
[measurements](../history/2026-12-29-perf-baseline.md#what-a-build-for-one-cpu-gains-2026-11-06).
