# Release and CI measurements collected on 30 December 2026

These runs used the workflows of their day. For the current process see
[Releasing](../releasing.md).

## From tag to live (0.4.2)

Measured on 0.4.1-beta.o1 (tag 16.12.2026 17:46, run 49850332365), the last
tag that built its rows: Linux x64 in the laptop's container 58 min, Windows x64 on
the build PC 59, Windows arm on GitHub 70, the two Mac rows one after the other in
the one VM (Intel 95, arm 75) and their packaging on GitHub 16 more; then
the legacy archives, signing, notes and publishing, 14 more. The release
went out 3 h 29 min after the tag, with the client's profiles switched off;
with them, their training at the tagged commit had taken 1 to 2.5 hours
before the tag.

Since 0.4.2 a tag builds nothing. Its jobs, measured on the promotion dry
run 49386744352 (14.12.2026, all on GitHub's `ubuntu-24.04`): `version` 3 min
(2 min 21 s of it compiling `cargo tools`), the six promotions side by side
3.5 to 5 min (3 min 14 s compiling `cargo tools`, 55 s downloading), `sign`
1.5 min, `notes` 4 min (2 min 41 s compiling); `publish` took 4 min in 0.4.1.
The legacy job (5 min 44 s there) is gone, its work now inside each x86
promotion (estimated under a minute: one archive rewrapped). So a client
release is out about 17 to 19 minutes after its tag, plus the wait for
GitHub's runners (check for CodeQL runs first, §"The Linux and Windows
runners"). Four of those jobs compile `cargo tools`; one binary built once
and handed on would save about half of that, not done yet. The gateway is
live when netcup has staged and drained: with `SERVER_PACKAGES` on and the
server set to `BAYLEE_DEPLOY_FROM=release`, the package is signed and
published minutes after the tag (§"The server package"); until the owner
has made the server key, the server builds the tag itself (2 h 43 min to
the drain in 0.4.1), whatever the client release does.

The version commit's run, estimated until its first dry run measures it:
tests 35 to 66 min (#617's main push, run 49935651852); the three client
profiles trained beside them, 1 to 2.5 hours a target by hand, after which
the rows build: Linux x64 and Windows x64 about an hour each (0.4.1), the two
Mac rows side by side in the two VMs (`Settings::max_vms` 2 since
16.12.2026), estimated at 95 to 105 minutes for both from 30.10.2026's
measurement (43 to 44 minutes for two `package-check` rows side by side, 70
one after the other), and their packaging on GitHub 16 min. About 3.5 to 4.5
hours from the version commit's push to a run a tag can promote, most of it
training. On GitHub's free macOS image (3 cores, 7 GB) one cold `dist` Mac
row took 3 h 50 min (0.2.2-beta.o1); a larger hosted Mac costs money, and the
second VM is the faster way.

Warm targets and a compiler cache (`sccache`) on the owner's runners were
weighed for the version commit's builds (owner, 16.12.2026: only where
measured worthwhile) and not adopted:

- A profiled build starts from empty target directories (§"Profile-guided
  builds"), and its profile's path names the commit, so a cache would only
  ever miss; the profiled rows are the run's longest.
- A version commit raises the workspace version, which is in every
  workspace crate's `-C metadata`, so every crate of ours builds again; a
  warm target or cache can spare only the third-party ones. On the M1 Max a
  `dist` build took 19 minutes cold and 16 with only our crates rebuilt
  (22.10.2026).
- A target or cache kept on the laptop or the build PC from job to job gives up the
  fresh build directory every job has there (§"The Linux and Windows
  runners").

A release row restores no cache and saves none, in its build and in its
`package` job, and neither does any other job whose program is shipped or
signs something (§"Signing"): `signer`, `server-signer`, `release-tools`,
`pgo`, `server-build` and `server-package`, the Android and the media
workflow, and the packages of a dry run, which are signed too. So nothing
an earlier run saved in GitHub's cache is part of what goes out.
`crates/baylee-ops/tests/signing_jobs.rs` holds each of them to it.

A release's jobs so start from nothing. What the longest of them take
(from the version commits of 0.4.2 to 0.5.4, 18. to 27.12.2026):

| Job | Minutes |
| --- | ---: |
| `package`, Apple Silicon | 18.0–20.4 |
| `package`, Windows x64 | 13.0–15.0 |
| `package`, Linux x64 | 9.1–13.0 |
| Engine half, Windows x64 | 28.9–38.5 |
| Engine half, Linux x64 | 18.0–23.3 |
| Renderer, Windows arm | 35.8–63.0 |
| Renderer, Linux arm | 23.6–39.1 |

The packages are complete when the Apple Silicon row is: since 0.4.4 every
other row has ended 12 minutes or more before it. A tag's own run builds
nothing, and its clients are out after 17 to 21 minutes.

Training's instrumented build could keep a warm
target on its own machine, but its flags reach rustc past cargo, so only
identical flags, pin list and compiler make that sound, and a train + ship
coverage run must show it; to measure once a target trains in CI.

**The unprofiled rows' renderer** (since 19.12.2026). The Linux and Windows
arm rows build `baylee-client` and `baylee-client-table`, the renderer's two
largest crates, at three codegen units in a release (`--config
profile.dist.package.<crate>.codegen-units=3`, `client-packages.yml`;
`UNPROFILED_UNITS` in `baylee-tools`, which also writes them into the
rebuilding section of the notes). Three is the most the owner allows for
what ships (30.10.2026). At one unit each crate's code generation is one
rustc thread, and the two are the end of the build: a version commit
rebuilds every workspace crate. Nothing else changes: the engine half, its
key, the dependencies, and the profiled rows, whose profiles match only the
names one unit gives (docs/perf-client.md §"The client crate's codegen units", which
also has the cost at run time of three units in the client crate: 0 to 1 %
of the main schedule on the lobby and a duel, 10 % on a full board, frames
unchanged at the cap). The Intel Mac, a row until 0.4.3, kept one unit, measured on the M1 Max
(19.12.2026, at 61cd8fca58, `cargo build-client-front --profile dist
--target x86_64-apple-darwin -j 8`, `--timings`; the three-unit run with
the dependencies already built, the one-unit run cold. One run each; both
shared the machine with another agent's build, load about 30: the one-unit
run during its code generation, the three-unit run during its code
generation and the first 20 minutes of its `dsymutil`, which may have
lengthened that):

| | One unit (`dist`) | Three units |
| --- | ---: | ---: |
| `baylee-client-table` | 10:43 | 5:39 |
| `baylee-client` (library) | 11:42 | 6:15 |
| Both, from the table's start to the library's end | 12:27 | 7:25 |
| The binary: thin LTO and link | about 4:40 | about 5:00 |
| The binary: `dsymutil`, one thread | about 26:30 | about 32:00 |
| From the table's start to the end | 43:35 | 44:15 |
| `baylee-client`, bytes | 566,734,232 | 580,499,248 (+2.4 %) |
| its `__TEXT` | 314,470,400 | 317,059,072 (+0.8 %) |
| `baylee-client.dSYM`, KiB | 1,065,896 | 1,100,472 (+3.2 %) |

On a Mac the five minutes the two crates save go to `dsymutil`, which
merges more units' debug information on one thread; it grew the same way
at one unit against three in the client crate before, at load 5 to 7
(6 and 11 minutes there, docs/perf-client.md). The cold build
of the whole row at one unit took 48:37, more than half of it `dsymutil`:
that, not code generation, is the Intel Mac's long step. Its 85-minute job in
0.4.3 was 15 minutes of engine, built first in the same VM, 61 of renderer
and 6 uploading the cache. The Linux and Windows arm rows run no `dsymutil`
(their line tables stay in the binary, or go to a `.pdb` from `link.exe`), so
they should keep most of the five minutes. That is an expectation: neither
row has been built at three units on its runner yet, and how long `link.exe`
takes over the `.pdb` then is unknown. The next release run shows both.

The successful 0.2.5 release attempt (run 46342492538, attempt 2) took
7 h 08 min. Its Apple Silicon row waited 4 h 36 min and ran for 2 h 22 min.
The profile-guided build step itself took 2 h. The Intel v2 row occupied the
same runner for 2 h 38 min. From 0.2.6 the Intel Mac needs one build for both
archive names and Mac packaging can run on GitHub's runners.
The 0.2.5 release tag reached the gateway at 04:11 CET on 30 November 2026.
Staging reached the admission hold after 1 h 43 min. Existing games then took
6 h 14 min to drain, and the final hook completed 6 s after the switch began.

On the same Apple Silicon development Mac, the local 0.2.6 candidate
`4c35bb929` took 1 h 14 min for the full workspace gate. Clippy took 13 min
28 s. The nextest step took 55 min 32 s, with 30 min 12 s in the test build
and 25 min running 32,805 tests. These are local gate times, measured alongside
the profile training build.

The 0.2.6-beta.o1 main push (run 46566156319) passed in 1 h 22 min 36 s.
The optimized test partitions spent 53 min 38 s and 55 min 25 s building
their suites. All six package checks finished within 41 min of the push.
The tagged package build then caught a release-only manifest parse failure
in `engine-prepare`. The regression test now opens both real Cargo documents
before the package workflow. On the 0.2.6-beta.o2 candidate, local
`engine-prepare` took 13 min 38 s on a cache miss on Apple Silicon, and
`engine-component` packed the resulting engine with the same input key.
The 0.2.6-beta.o2 main push (run 46586918191) passed in 1 h 07 min 19 s.
The optimized test builds took 41 min 33 s and 43 min 19 s.
The successful tag run (46595712681) took 2 h 44 min 23 s. The Apple Silicon
PGO build took 42 min 08 s. The Intel Mac waited 59 min 55 s for the shared
runner, ran there for 1 h 07 min 44 s, then spent 22 min 23 s on hosted
packaging. The gateway staged the same tag in 1 h 18 min 13 s, waited
18 min 08 s for games, and switched in 4 s.

The native Central integration job reached its 20-minute limit during the
gateway scenarios. On the 0.2.6 candidate it spent about 6 minutes compiling
the gateway and its fixture before those scenarios. The job now restores a
main-owned Rust cache and budgets for the fixture's existing 35-minute bound,
including on a cold runner.

Test time is the sum over a group's tests on main (run 49501917390,
15.12.2026, 36,665 tests a suite); on four cores a group runs in about a
quarter of it.

Measured before the groups (seven green main pushes, 10.–15.12.2026,
minutes; the step times of `cargo tools release timings`): every other job
was done by minute 42, the four test jobs were the run's end. A debug half
took 38–58: 7–24 building, 22–42 running its half of the tests. An
optimized half took 51–75: 25–51 building, 15–26 running. Run 49501917390
(15.12.2026, a diff of three documents) built for 8 minutes per debug half
and 28 and 36 per optimized half. Most of the debug build was the 20
binaries `ci-cache` removed after every build (§"Build reuse and caches");
it also rebuilt the client table, the world UI and `baylee-tools`, for a
reason not found yet. The optimized build was the commit stamp:
`baylee-train` (under the gateway's tests and xtask) started 4 minutes in
and the gateway after 17, and the last crate was done after 36. Test time
on main, the sum over all tests: 11,061 s debug and 8,364 s optimized,
36,665 tests each; the longest are `every_file_decodes_whole_and_finite`
(client core, 435 s debug, 673 s optimized), the game host's eight survival
shards (about 240 s debug, 148 s optimized each) and
`the_house_ladder_covers_every_stage_and_starter_with_legal_reachable_builds`
(tower content, 259 s debug). Run time dominates the debug suite and build
time the optimized one. The groups are balanced by test time, and since
16.12.2026 the optimized suite builds without the stamp as well (§"Build
reuse and caches"), so it compiles what changed and no more. A `nextest
archive` built once and run on several runners would only shorten the run,
which the groups bring to 9–17 minutes in the debug suite and 4–12 in the
optimized one (run 49906552709, every group cold; the warm numbers follow
from main), and would ship gigabytes of test binaries.

Locally (Apple M1 Max, ten cores; another agent building beside it), the
whole debug suite built cold in 12.0 min, 4,366 unit-seconds of it our own
crates and 669 third-party ones: engine 599, client 499, client table 490,
client core 399, game host 294. CI's near-cold build after the dependency
run of 14.12.2026 took 19–24 minutes. The groups' own crates take 1.5–6.3 GB
each in `target/gate` (22.2 GB together, against about 19 for one
`--workspace` build), the third-party ones 0.2–2.6 GB (Bevy's in `client`).

Measured before that (main pushes 25.–28.11.2026, the first attempt of 23
runs that finished): a run took 65–91 minutes from its first job to its last
(p50 76), and waited 0–48 minutes before its first job (p50 7) behind the run
in progress, since a main push never cancels one; 13 more were superseded
while they waited. So a push had its verdict after up to two hours. The long
pole was `test-release`, 67–88 minutes: 42–54 compiling our crates on a full
cache hit (the card tests' crates, at opt-level 3, from minute 31 on) and 32
running 32 085 tests on four cores, the slowest alone 9 minutes
(`every_file_decodes_whole_and_finite`). The debug partitions took 38–62 (20–26
compiling), the package rows were all done by minute 36.

Measured before this layout (30 main pushes and 31 PRs, 06.–08.10.2026,
minutes; queueing was under 3 min at p95):

| | PR p50 / p95 | main push p50 / p95 |
| --- | --- | --- |
| whole run (first attempt, to the last job) | 27 / 40 | 56 / 69 |
| test (debug) | 19 / 24 | 19 / 24 |
| test-release | 22 / 39 | 23 / 40 |
| build matrix, macOS row | 24 / 29 | — |
| features | 18 / 20 | 19 / 20 |
| package aarch64-apple-darwin | — | 55 / 69 |
| package x86_64-pc-windows-msvc | — | 37 / 51 |

On 29.10.2026 `test-release` twice found no cache. Its `ci-release` compile
alone took 52 and 56 minutes, and the 60-minute limit cancelled the first run
eight minutes into the tests. Its five main pushes before took 31–52 minutes.
A new stable toolchain changes the key, but the second run had the same key
as the run before it. The repository's caches sat at GitHub's 10 GB limit,
seven entries of 1.1–1.9 GB, and least-recently-used eviction dropped
`tests-optimized` whenever the package rows saved theirs. The job limit rose
to 90 minutes, and the repository's cache limit to 25 GB. Space above 10 GB
is billed to the owner's account, and a budget caps it. A cold
`test-release` now means a lockfile or toolchain change, or the limit is full
again: `gh cache list` and `gh api repos/AceVik/baylee/actions/cache/usage`
show it.

On 14.12.2026, [run 49326626570](https://github.com/AceVik/baylee/actions/runs/49326626570)
spent 33 minutes rebuilding the second debug partition. The 65-minute limit
cancelled it after 18,257 of 18,258 tests. The optimized builds each took
over an hour just to compile. Each debug partition then had 100 minutes and
each optimized partition 150, including build, cache and test time. Since the
groups a debug job has 60 and an optimized one 90, about 1.5× a cold build of
the largest group and its tests; every job of both suites still has to pass.

The former feature job passed in 32 minutes in run `39966346270`, including
795 seconds for `dev-table-test`. Run `40019996413` spent almost seven minutes
installing Linux dependencies and hit its 35-minute limit during that same
test step. Its completed checks had passed. The development matrix is now
local-only; the release graph check above remains in CI.

The Mac package row took 32–88 minutes over ten main pushes
(20.–21.10.2026) and has 150, enough for a cold cache (§"The macOS
runner").

Three jobs (bench, msrv, features) hung on 07.10.2026 for 228, 361 and 360
minutes, all in `apt-get update` against a mirror that stopped answering; apt
is now bounded in `.github/actions/linux-deps` and every job has a timeout.


## Release naming decisions

Preparation on 12 November 2026 sets **`0.2.0-beta.o1`**, the first open
beta (the owner: "0.2.0-beta.o1 nicht beta.1, das o steht für die erste open
beta version"). The minor rises because protocol 45 changed the frames since
`0.1.0-beta.9c`; it sorts above every `0.1.x` prerelease, `0.1.1-beta.9b`
included, so every earlier install is offered it
(`baylee_update::version`'s open-beta test). This preparation does not create
a tag, publish binaries or deploy any service. The card status is measured
in the release commit itself (§"Cutting one"), not here, since cards may
still land before the tag. The tag waits for the client's one-time turn
defaults (the owner's live settings as every player's default from this
version on).

Preparation on 2 November 2026 deliberately used **`0.1.0-beta.9c`**, exactly
as confirmed by the owner, including the dot before `9c`. It was lower than
the previously prepared `0.1.1-beta.9b`, so existing `0.1.1` installations
were not offered it; a regression test records that consequence.


## Last Intel release

### No Intel Mac package

From 0.4.4 a release has no `x86_64-apple-darwin` package (owner,
19.12.2026). The row, its disk image, the Rosetta steps that started and
trained an Intel client on an arm Mac, and its place in `release
verify-run` are gone. Why:

- **Few players.** In Steam's hardware survey of November 2026 Intel Macs
  were about 9.5 % of the Macs, so roughly 0.2 % of all players.
- **Apple has moved on.** macOS 27 no longer runs on them.
- **It held the release up.** In 0.4.3 its renderer was the last of all to
  finish, 28 minutes after the next slowest (11:49 against 11:21, run
  50468826627), and more than half of that build is one `dsymutil` thread
  (§"Build reuse and caches").

0.4.3-beta.o1 is the last version with an Intel build (a row since
12.10.2026, cross-compiled on the arm runner). Every release that has one
stays published with its files.
