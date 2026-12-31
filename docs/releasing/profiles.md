# Profile-guided optimization

[Documentation](../README.md) › [Releasing](../releasing.md)

**What this is.** The training and verification passes for optimized builds.
**For** maintainers of engine and client packages.

**In short.** Instrument the target, run a representative workload, then
rebuild with its counts. Compare engine output with an unprofiled build.
For the client, check coverage in the renderer as well as overall.

## Profile-guided builds

Train on the inputs of the build that uses the profile. A profiled engine
must play exactly the same games as the generic build.
`baylee_pgo` holds the steps, each of which stops the build when it fails:
instrument `engine_perf` (`crates/baylee-perf`), play the fixed games with it, merge
the counts, build what ships beside `engine_perf` in one `cargo` run, check from the
compiler's own report that the counts were found, build `engine_perf` plainly, and
compare their `--verify` output byte for byte, state hashes included. There is no
fallback to an unprofiled binary.

The compiler's report is what catches a profile that took no effect. That still
plays the same games, so `--verify` passes it, and it is an unprofiled build under
another name. It happened: the instrumented build first selected only `baylee-perf`,
the profiled one `baylee-engine-server` as well, and that changed unified features,
crate hashes and so every mangled name, so the counts matched nothing. It measured
3 to 6 % where the same steps with the same selection gain about 30 %. The check
counts the functions rustc found no counts for (`-pgo-warn-missing-function`) against
the profile's own total and stops above 25 %, so it depends on neither the machine
nor its load, and a busy runner cannot stop a good release. Its failure names both
figures. Measured: a working profile leaves 1 518 of 14 978 without counts (10 %), a
differing selection 14 156 (95 %).

Those 1 518 are all in `baylee-engine-server`'s own crate: `engine_perf` plays through
the engine, gamehost and house AI, which is where the time goes, and does not run the
server's transport, so that code stays as a plain build makes it.

Every profiled build starts from empty target directories. The flag reaches rustc
past cargo, so a crate no commit touched would otherwise keep the code an earlier
commit's profile made.

The gateway does not host table games. Engine profiles cannot represent
gateway requests, database work or agent supervision. Apply them only
to the engine variants. The [server build](server.md) and a source deploy
use the same engine pipeline.


The flags reach workspace crates alone, through `RUSTC_WORKSPACE_WRAPPER`: cargo
starts `baylee-deploy` (or `cargo tools`) in rustc's place, and it adds the one flag.
`RUSTFLAGS` would rebuild every dependency, and a client's dependencies are most of
its build. Gates and everyday builds set neither, so they stay as they are.

`engine_perf` is a bin of its own crate and not an example because it is built in
the same `cargo` run as what ships, so that the two share their features, and an
example would bring its crate's dev-dependencies in, among them the engine's
`mutate` hook, which `cargo dev gate shipped-features` keeps out of a hosting build.

A deployer picks this up one deploy late: the running `baylee-deploy` is what stages,
so the deploy that first installs this code still builds a plain engine server.

`cargo tools pgo engine-server [all|standard|standard-loops|tower]` runs the
same steps by hand on a checkout (default: all three);
`LLVM_PROFDATA` names the tool where the toolchain has no `llvm-tools`.
The trained AI's training binaries, `eval4` and `convert4`, ship nowhere and have
steps of their own on the same rules: `cargo tools pgo baylee-train --model
<export>`, on a fixed collection on the CPU (`docs/trained-ai.md` §"A
profile-guided build").

The static variants are built in separate Cargo invocations, with separate
instrumentation, counts, profiled output and plain comparison directories.
All three invocations for a variant use exactly the same package and feature
selection. `engine_perf`'s `without-loop-detection` feature instantiates the
ordinary `Session<NoLoopDetection>`; standard-loops uses `Session<DetectLoops>`.
Its `tower` feature instead instantiates the shipping Tower session itself,
`engine_server::variant::Registry` (`NativeLookup<RegistryLookup, RunPack>`)
with no detection, and seats no house deck: its sixteen duels are pairs of the
fifty frozen Commander starters (`baylee_tower_content::runic`), made into a
preset through the executor's own `Package::preset` at the current generation,
so the run pack admits them as it admits a live duel. Every seat carries four
relics from across the generation's catalog at every rarity, every other table
its table charges, against a human seat and the frozen Expert. Tower trains
and compares `frames` only; its fixed human seat cannot run in an AI-only
pumping workload. Unsupported Tower modes/four seats and mismatched
server/workload features are refused. The regular variants retain their
existing training and comparison shapes.

### The client's profile

Train the renderer separately. The engine workload never draws a frame, so
it has steps of its own (`baylee_pgo::ClientPlan`), and it needs a machine with a
screen and a GPU. For a full local build, run `cargo tools pgo client` on a real
Mac. Training builds only the instrumented `baylee-client` binary with the harness.
Cargo selects the workspace so dependencies have the same features as in the
release build. The harness plays the scenes of
`crates/baylee-tools/src/pgo/train.rs` (lobby and settings, the deck builder on a list
of 500 cards, 500 friends and 450 chat lines, whole games with spells, attacks,
blocks and questions, a stack of 80, the chat's tabs, a replay, a full board).
The scenes start the separately built local engine beside the instrumented renderer.
The local command merges the renderer counts, builds the client, launcher and seat with
the profile, checks the compiler's coverage and prints the output directory.
Offline the shipped client has no social session, so the friends and
chat lines come from the harness. A warm-up waits for the first window
to finish compiling shaders before a scene starts.
`cargo tools pgo client ship <profile>` is that last step alone: it builds in
`target/pgo-client/profiled`, emptied first, and stages the binaries, local engine and renderer
symbols in `target/<triple>/dist`, where `cargo tools package client` reads them.

A release with a profile, from the top:

1. Push the version commit ([checklist](cut.md#cutting-one)). Its CI run trains each profiled
   target at that commit (`PROFILED_TARGETS` in `baylee-tools`, the set of
   `profile:` values in `client-packages.yml` and `ci.yml`'s `pgo` rows; a test
   holds the three together): in the run, on the target's training runner
   while its switch is on (`cargo tools pgo client --target <triple> --save
   <dir>`, [runners](runners.md)), or by hand, on a real machine
   of that target, at that commit, with no changes in the checkout:
   `cargo tools pgo client --publish`. It trains the client, checks that the
   merged profile meets the minimum function count and contains the client's
   own functions, and uploads the profile to the draft release
   `client-profiles` as `client-<triple>-<commit>.profdata` (about 100 MB;
   `gh` needs write access).
2. The run's `client-profile` takes what its `pgo` rows trained and waits for
   the rest in the draft (`release profiles-await`, at most 5 h 40 min), the
   one job with write access, running a `baylee-tools` built in
   `release-tools` (kept three days), so no dependency's build script runs
   beside the token. A listing or download that fails or comes short is
   tried again at the next look, ten in a row end the wait; a whole file
   whose digest is not the draft's is refused. It hands all three on as the
   artifact `client-profile`, kept 14 days with the packages. The rows build
   only once it passed.
3. A missing profile fails that job; upload it and re-run the run's failed
   jobs. The tag later takes the profiles and records from this run
   (`release.yml`'s `client-profile`, which proves the run again and holds
   no write token), and `release verify-run --release --profiled`
   refuses a run without them.
   Where a second version commit changes nothing a client is built from (only
   `baylee-tools`, `baylee-pgo`, tests or documents, the same `Cargo.lock`),
   the first one's profiles hold: fetch them from its run (`gh run download
   <run> -n client-profile`), upload each to the draft under the new commit's
   name, and leave the training runner's switch off until the new run's `pgo`
   jobs have ended. Each row still measures how much of the profile its build
   took (0.5.0-beta.o1). The same holds where the client's own source changed
   only under a `cfg` that no profiled target takes, such as a line switched off
   for the browser (0.5.3-beta.o1).
4. The rows with a `profile` (`aarch64-apple-darwin`,
   `x86_64-unknown-linux-gnu` and `x86_64-pc-windows-msvc`) run
   `cargo tools pgo client ship <profile> --target <row's target>`, which stops the
   row when the counts did not reach the build, and writes `profile-build.json`
   beside the binaries: the profile's name and SHA-256, the row's variant and its
   own `rustc -vV`. The row hands that on as the artifact `profile-build-<row>`, not
   in its packages, kept 14 days. The others run `cargo build-client`. Packing is
   unchanged; the tag promotes and signs the packages. Compatibility archives
   carry the same already-built binaries.
5. `notes` runs `cargo tools release profile-notes`: each profile in the release
   must be the one its rows' records name (same file name, same SHA-256), every
   profile needs a row, each row one record, and a profiled release needs a record.
   It writes
   `<profile>.sha256` beside the profile and the section "Rebuilding this release"
   (the profile and its SHA-256, the commit, the row's exact compiler, the
   commands). `cargo tools release assets` then lists what `publish` uploads, the
   profile and its checksum included; `publish` uploads that list and nothing else.

## When a profile is required

Keep `CLIENT_PROFILES` aligned in `ci.yml` and `release.yml`. With it
on, version builds consume the profiles and tags require them. With it
off, the rows still build in `dist`.
A dry run builds no profile, with `promote-ci` or without, and CI builds one
only for a version commit (or a dispatch with `release`). Its `notes` run all the same and write the notes and the list of
assets into the run's summary, what a tag at that commit would publish; without
a profile there is no section on rebuilding (tests in
`crates/baylee-tools/src/release/tests.rs` hold its text to the 0.2.3 one).
To profile another row: train its target at the release commit
(`cargo tools pgo client --target <triple> --publish` on a machine that runs it),
then `profile: <triple>` on the row in `client-packages.yml`,
the triple in `PROFILED_TARGETS` in `baylee-tools` and a row of `ci.yml`'s
`pgo` with its training runner's label in `TRAINERS`. Only after a run of
`train` and `ship` for that target has passed by hand: a marked row without its
profile stops every release, and a profile has to come from the version commit and
the row's exact compiler.

The flags reach every crate built for the target, through `RUSTC_WRAPPER`, because a
frame's time is in `bevy` and `wgpu` as much as in this workspace; a build script or
a macro gets none.

Training needs the harness and what ships must not have it. A feature changes its
crate's hash, and with it every name in that crate, and the hash of every library
that stands on it. The shell forwards `dev-control` to the table, MCP, world, LAN
party and quick sign-in libraries. The world UI, the account and the seat have no
such feature and inherit a different hash all the same. The wrapper gives each of
these nine libraries its own stable `-C metadata` in both builds
(`PINNED_CRATES`). `every_library_the_harness_renames_is_pinned` asks Cargo for
both builds and fails when the list is no longer what it answers: until 0.6.0 the
list was kept by hand, and `baylee-quick` cost the account and the seat their
counts. The shipped
binary holds none of the harness (`strings` finds neither `BAYLEE_DEV_CONTROL` nor
`BAYLEE_DEV_SEED`).

Nothing is shipped from a step that failed. A scene that cannot take a step stops the
build, a game that stands still for 45 seconds does (the scene's own steps, such as
reading the chat at turn 6, not counted), a run that left no counts does, and so does
a profile under 50 000 functions. On a software rasteriser the scenes lay out the same
1440 × 900 window and draw it at scale 0.5, a quarter of the pixels, and a game may
stand 3 minutes and last 60, the scene's own steps not counted (`train::Pace`): the
warm-up reads the adapter from the client's `/health`, and a CPU adapter draws a few
frames a second where a GPU draws sixty. The compiler's report then has to show
at most 5 % of the functions without counts, for the whole and for `baylee_client`
alone, because a hash that differs empties that one crate and the whole's share
would not show it. See [measurements](../history/2026-12-30-release-profiles.md)
and [frame measurement](../client/perf-client.md) for the comparison method.
