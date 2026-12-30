## Profile-guided builds

The owner decided on 6.11.2026 that what ships is built from a profile where that
pays. A profile is made from the commit it is used for, in the pipeline that builds
that commit, and no build is used unless it plays what the generic build plays.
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

What it adds to a deploy, on the Ryzen 9 3900X with twelve jobs and a warm plain
build: 6 minutes (two cold builds of the engine's crates, then the proof).

| What | Built | Profile |
| --- | --- | --- |
| Engine server | `baylee-deploy stage` on the server, or the same code in the release's `server-build` jobs (§"The server package") | yes |
| Gateway | as before | none: it links no engine, so the games teach it nothing. A profile of its own would need a load that stands for live traffic, and a database to run it against, on the machine that is deploying |
| Agent | as before | none, for the same reason, and it supervises processes rather than computing |
| Seat bridge, seat agent, catalog, feedback, deploy tools | as before | none: not in the owner's list, and off the games' hot path |
| Client | `cargo tools pgo client` on a Mac for `aarch64-apple-darwin`, on the laptop for `x86_64-unknown-linux-gnu`, on the build PC's Windows for `x86_64-pc-windows-msvc` | §"The client's profile" |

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

The Tower variant's whole run passed by hand on 27.11.2026 on Linux (Ryzen 9
3900X, `cargo tools pgo engine-server tower`): 2 708 of 27 698 functions without
counts (9.8 %), all in `baylee-engine-server`'s own crates, and the profiled
build played the sixteen duels byte for byte as the plain one. A plain
comparison using a different registry or variant is not a valid semantic proof,
and profiling does not certify Tower balance.

The coverage check holds on Linux, where the servers are built. On a Mac the
same Tower run left 9 874 of 20 482 without counts (48 %) and stopped: the
profile took effect there too (the engine's and the gamehost's crates matched),
but it held 7 216 fewer function records than the Linux one: records of code the
workload never reaches do not survive the link on macOS, while Linux keeps them
with zero counts. Run the engine's steps on Linux.

Server staging requires the full set:
`baylee-engine-server` (standard), `baylee-engine-standard-loops`, and
`baylee-engine-tower`. All proofs must pass before any is handed to staging.
The releases of 27.11.2026 (`0.2.0-beta.o1`, `0.2.2-beta.o1`) built the Tower
engine plain: its workload still played the retained generation-three pack,
which the run pack refuses. Since the workload seats the run pack's own
starters, all three are profiled and proven again.
Finishing checks that every staged executable exists before stopping the
drained agent. The default agent discovers only these known siblings and
probes their exact metadata; explicit operator paths take precedence
(`docs/dev/environment.md`). A missing or mismatched capability never falls
back to another engine. No real deployment is part of the local tests.

### The client's profile

The owner decided on 7.11.2026 that the client is built from a profile too, with
the weight on where it stutters. The engine's games say nothing about rendering, so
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
chat lines stand in the harness's own (`docs/client.md` §"Large data for a scene").
Before the scenes it starts the fresh build once without one and waits until it
draws steadily (`warm_up`): a new binary's first window compiles its shaders, and
on 27.11.2026, with other agents' test clients and builds holding the load near
40 to 60, that held the first frames past the harness's ten seconds and the first
scene stopped before it began. Warming took 111 s then; a quiet Mac is faster.
`cargo tools pgo client ship <profile>` is that last step alone: it builds in
`target/pgo-client/profiled`, emptied first, and stages the binaries, local engine and renderer
symbols in `target/<triple>/dist`, where `cargo tools package client` reads them.

A release with a profile, from the top:

1. Push the version commit (§"Cutting one"). Its CI run trains each profiled
   target at that commit (`PROFILED_TARGETS` in `baylee-tools`, the set of
   `profile:` values in `client-packages.yml` and `ci.yml`'s `pgo` rows; a test
   holds the three together): in the run, on the target's training runner
   while its switch is on (`cargo tools pgo client --target <triple> --save
   <dir>`, §"The Linux and Windows runners"), or by hand, on a real machine
   of that target, at that commit, with no changes in the checkout:
   `cargo tools pgo client --publish`. It trains the client, checks that the
   merged profile meets the minimum function count and contains the client's
   own functions, and uploads the profile to the draft release
   `client-profiles` as `client-<triple>-<commit>.profdata` (about 100 MB;
   `gh` must be signed in with write access). Training beside the tests, not
   after the tag, is what takes the 1 to 2.5 hours off the tag (owner,
   16.12.2026).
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
4. The rows with a `profile` (today `aarch64-apple-darwin` and, since 0.3.2,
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
   For `0.2.3-beta.o1` (28.11.2026) the asset and the section were added by hand;
   the command writes the same section and the same `.sha256` from that profile,
   and its list is that release's 45 assets.

Version commits build the listed rows from their profiles and tags require
them while `CLIENT_PROFILES` in `ci.yml` and `release.yml` is `on` (again
since 0.4.2); with it `off` every row builds its client in `dist` without one
(0.4.1-beta.o1, owner, 16.12.2026). The former repository variable
`BAYLEE_CLIENT_PROFILE` no longer overrides this. It was set for
`0.2.0-beta.o1` and `0.2.2-beta.o1` (27.11.2026), when the training stopped at its
first scene: the header has three tabs since the client's polish and the lobby
scene still pressed a fourth, and an offline client has no social session for the
friends and chat lines the long lists and the whole game seed. The scenes play
again since the same day's fix (every scene on the M1 Max).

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
crate's hash, and with it every name in that crate. The shell forwards
`dev-control` to the table, MCP and world libraries. The world UI depends on
the world library and inherits a different hash too. The wrapper gives each
of these five libraries its own stable `-C metadata` in both builds
(`PINNED_CRATES`). Recheck this list when moving renderer code or changing
the feature graph. The shipped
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
would not show it. Measured on the M1 Max: 5 827 of 253 812 (2.3 %) and 446 of 44 538
(1.0 %). The same profile with the pin taken out left 48 707 (19.2 %), and the
build stopped; the engine's 25 % would have let that through.

What it gains on the Mac, before the scenes grew: `docs/perf-client.md`
§"A client built from a profile".

What the other targets need (28.11.2026: only `aarch64-apple-darwin` shipped from a
profile; every target needs a machine that runs its client, because the scenes
run the instrumented build):

- `x86_64-unknown-linux-gnu` ships from a profile since 0.3.2 (02.12.2026), trained
  on the laptop in its headless Sway session (§"The Linux and Windows runners"). At the
  version commit: check it out in `/var/lib/baylee-pgo/baylee`, start
  `baylee-pgo-client.service` (76 min in 0.4.3 with the bare command, 25.9 of
  them the build `--save` leaves out), then copy
  `/var/lib/baylee-pgo/out/client-x86_64-unknown-linux-gnu-<commit>.profdata`
  (the bare command leaves it as `target/pgo-profiles/client/merged.profdata`,
  to be renamed so) to the Mac and upload it there to the draft
  `client-profiles` (`gh release upload client-profiles <file> --clobber`): the
  user `baylee-pgo` has no `gh` token, so `--publish` does not run on the laptop.
- `aarch64-unknown-linux-gnu` and `aarch64-pc-windows-msvc` are to be trained in
  Parallels VMs on the owner's M1 Max (owner, 03.12.2026; Ubuntu Server 26.04 ARM64
  as on the laptop, Windows 11 on Arm), not set up yet. Linux guests get no 3D there, so
  the client draws in software (lavapipe); Windows on Arm gets no DirectX 12, so
  which adapter the client finds there is the first thing a trial reads. The
  `aarch64-pc-windows-msvc` standard library ships `profiler_builtins` (1.100.1).
  First trials (04.12.2026): lavapipe stopped the client before its first frame
  until a CPU adapter was asked for WebGPU's features only (`gpu::render_settings`
  in the client), and the whole game stood still at turn 6 while the scene read the
  chat, which the standstill rule counted until then. Windows on Arm drew through
  WARP and overflowed WARP's own threads' stacks in the whole game (1 MiB after
  about 23 s, 8 MiB after 45 s, 64 MiB not in 16 minutes), so `baylee-client`'s
  `build.rs` gives that target's executable `/STACK` 64 MiB; and `link.exe`
  stopped the instrumented build there with LNK1322, which `.cargo/config.toml`
  answers with `/arm64hazardfree` for that target. On WARP one harness step took
  about ten seconds at 1440 × 900, and the chat read at turn 6 used up the game's
  600 s: on a software rasteriser the scenes now draw at scale 0.5 and the
  scene's own steps no longer count against the game. The profile these trials give trains the client on a software
  rasteriser: the CPU's half of a frame is the same code, what bevy does for a GPU
  with more than WebGPU's features is not in it.
- `x86_64-pc-windows-msvc` needs a desktop with a GPU and `rustup component add
  llvm-tools`, and `BAYLEE_E2E_MONITOR` to keep the window on the screen meant for it.
  The tool reads the argument files cargo uses for a long command line there. Run on
  7.11.2026 on a Ryzen 9 3900X: the instrumented build took 1 h 32 min, the scenes
  about 15 minutes and `ship` 38 minutes beside two other builds, with 3 514 of 284 379
  functions without counts (1.2 %) and 71 of 45 099 in `baylee_client` (0.2 %). The
  same profile from another checkout path, with the `-Ctarget-cpu=x86-64-v3` the row
  builds with: 3 525 and 77. So a profile trained without that target applies, and
  what it gains is in `docs/perf-client.md` §"On Windows". A build of the client took
  up to 15.45 GB here, close to a free runner's 16 GB. Trained again on the build PC on
  03.12.2026 (main `ee8408563`, in the owner's console session, 102 minutes, every
  scene): 5 603 of 315 705 functions without counts (1.8 %), 198 of 61 539 in
  `baylee_client`. The row has its `profile` since then (owner, 03.12.2026), and a
  version commit builds it on the build PC (`WINDOWS_RELEASE_RUNNER`, §"The Linux and
  Windows runners"), so the build PC has to be in Windows for every release: at the
  version commit, train there and upload the profile as for Linux.
- Every row until then stays a plain build; a row without a profile is not a
  failed row. Only a row that was asked for a profile stops without one.
