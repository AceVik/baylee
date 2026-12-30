# Releasing

The PM owns releases and the workspace version (`docs/dictionary.md`, Revier).

For a compatible sleeve, playmat or online login or lobby movie, follow the
[media runbook](dev/media.md). After the initial client rollout, a signed
media revision is sufficient. No application tag, PGO run or private release
key is required. Updating the embedded offline images still takes a client
release.

## What a release is

A push to `main` builds the desktop packages, alongside the CI checks: in
`package-check`, a check of the recipe that nothing ships. The version
commit's push (`chore(release): …`, §"Cutting one") builds what the release
ships instead: every row in `dist`, the profiled rows (macOS arm, Linux and
Windows x86-64) from client profiles trained at that commit (§"The client's
profile"), with their engine components and, while `SERVER_PACKAGES` is
`on`, the server package. A tag `v<version>` on that green commit builds
nothing (owner, 16.12.2026: tag to live in under 30 minutes):
`.github/workflows/release.yml` proves the version commit's run
(`release verify-run --release`, §"Release trust"), copies its packages,
signs them and publishes a GitHub Release. A dry run promotes a main push's
CI archives the same way. The
release has one
archive per desktop target (Linux, Windows x86_64/aarch64 and macOS aarch64),
each with a `.sha256` and a signature (`.sig`, §"Signing") beside it. Every
archive holds a permanent launcher (`baylee-client` / `baylee-client.exe`),
the real client (`baylee-runtime` / `baylee-runtime.exe`), the seat bridge
(`baylee-seat` / `baylee-seat.exe`, which seats a language model in a room;
without it, as in beta.6, the room's Language model is off), the
LAN party's program (`baylee-party` / `baylee-party.exe`, `docs/lan-party.md`), `assets/` (the fonts load from there at run time,
together with their licences),
`LICENSE`, `NOTICE` and a `README.txt`. `cargo tools package client` builds the
archive and also runs locally. Beside each archive stand its installers (a
dmg, a setup `.exe`, an AppImage and a `.deb`, §"Installers"), made from the
same tree in the same CI job. From 0.4.2 a tag also carries the server
package, the production server's programs with a signed manifest
(§"The server package").

A release's binaries are built with `--profile dist` (`Cargo.toml`), which is
`release` plus line tables and no strip, so a crash report keeps file and line.
Fat LTO was measured and does not fit: it needs 17 GB at link time, and a free
runner has at most 16 GB. From 0.2.6 all x86_64 desktop packages target
`x86-64-v2` (owner, 30.11.2026). Each of the five OS/architecture
pairs (six until 0.4.3, §"No Intel Mac package") builds the client, launcher
and seat once.

The builds are **not code-signed**. Signing and notarisation cost money, so
that is the owner's decision. Until then macOS and Windows warn on first
start, and each `README.txt` explains how to get past the warning.

## The fallback build

Through 0.2.5 the primary x86_64 desktop rows used v3 and the fallback rows
used v2. A fallback updater asks for a target ending in `-v2` and verifies
the same suffix on the signed archive's inner folder. Renaming just the file
would fail that check.

From 0.2.6 every build stamps the plain target triple. Before signing,
`cargo tools release legacy-archives` verifies an x86 package's manifest and
copies its archive under its historical `-v2` name, changing its top folder
too, with a manifest of its own for the signer (§"Signing"). Since 0.4.2
each x86 row does its own in the job that promotes (or, in
a dry run, packs) it, beside the other rows (artifact `client-legacy-<target>`),
where one job after all rows did them all before (5 min 44 s in the dry
run 49386744352). The executables are identical.
The release signs both archive names. Retain both in each release supporting
direct updates from 0.2.5, including skipped releases. After that upgrade,
the runtime asks for the plain target on both old lines.

## Version numbers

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

`workspace.package.version` is the one version. `baylee-build` stamps it into
every binary together with the commit and the CI run.
While the version is `0.x`:

- **minor** (`0.1 → 0.2`): anything an older build cannot talk to or read:
  a `VIEW_VERSION` bump, a protocol change, or a saved-data format change
  (decks, preferences, replays, `CardIndex`).
- **patch** (`0.1.0 → 0.1.1`): everything else.

Pre-release names follow SemVer §11, and the updater compares by it
(`baylee_update::version`): a purely numeric identifier sorts **below** any
alphanumeric one, and alphanumeric ones compare as text. So after
`0.1.0-beta.8a` and `0.1.0-beta.8b`, a `0.1.0-beta.9` would be older than both
and never offered to those installs, and lettered names break at ten
(`10a` sorts below `9a`). The owner requested `beta.9a` on 28.10.2026, so
this release raises the patch and is `0.1.1-beta.9a`. It sorts above every `0.1.0` prerelease and
Central's previous `0.1.0` service package. To switch back to numeric
prereleases afterwards, raise the patch again (for example `0.1.2-beta.1`);
`0.1.1-beta.10` would sort below this alphanumeric prerelease.
The open betas start at `0.2.0-beta.o1` (the owner, 7 November 2026; `o` for open). An
alphanumeric identifier compares as text, so `o10` sorts below `o9` and a plain `beta.1`
below every one of them: after `o9` the patch rises. The open beta's releases after
its start raise the patch and keep `o1` (`0.2.1-beta.o1`, 27.11.2026), so every
installed `0.2.0-beta.o1` is offered each of them.

## Cutting one

Before a gateway rollout that changes positional game views, check the
opening snapshot against the live Ranked runners, including `baylee-seat`
and `seat4`. Update the runners to builds that can read the new view and
drain their existing matches during rollout. Test a real Ranked seat from
the opening through the first decision on the gateway before publishing
the client release.

Run `cargo dev gate wasm` and then the browser client's own build
(`trunk build …`, `cargo tools web smoke <dist>`, `cargo tools web keep <dist>`
and `cargo tools web type <dist>`, `docs/dev/commands.md`) at the commit to be
released. The full gate
leaves the browser out, the release builds it, and one line that only the
desktop has costs the whole release run (0.5.3). `web keep` is the only check
that reaches the page's own halves of the records, the replays, the newer films
and the report's picture, and `web type` the only one that types by finger;
neither the gate nor CI runs them.

Run `cargo dev lan-network` on a Linux machine at the commit to be released. It
reaches a LAN party from other addresses, which neither the gate nor CI does
(`docs/lan-party.md` §"What the tests reach").

Run `cargo dev central chat --old-client <path>` at the commit to be released.
It lets real clients write to each other over a real Central and gateway:
privately both ways, after a restart, from a second machine, under new keys, in
a group, at a table, and against the release before (`docs/dev/e2e.md` §"Chat
between real clients", which says where the older program comes from). Neither
the gate nor CI runs it, and no release goes out while it fails.

0. Run `cargo dev gate processes` on the commit to be released: the gateway,
   its agent and its engines as the programs an operator starts, over a kill,
   a stop and a restart. No other gate does.
1. On `main`, bump `version` in `[workspace.package]`, rewrite the API
   documents (`cargo dev api`: they name the version, and the gate's `api`
   step refuses stale ones) and measure the card status
   (`cargo tools site card-status --fetch-bulk`, which rewrites
   `web/site/data`; only Scryfall's bulk file says which printings are
   Universes Beyond, `docs/legal.md` §3, and the site tests refuse data made
   without it), all in
   one commit (`chore(release): 0.2.0`), and push it. The website
   (Central's `web/`) reads the card status of the newest release from that
   release's tag, as it reads the downloads from its assets, so the numbers a
   visitor sees are always those of the client the release ships. The release
   workflow refuses a tag whose status was measured at another pool
   (`cargo tools site card-status-fresh`: the measured commit must be an
   ancestor of the tag, and no card, ledger, core index or
   `data/unplayable.tsv` may have changed since). A dry run only warns about
   a stale status, since between releases it always is.
2. The push's CI run is the release's build (`ci.yml`, a version commit:
   its head commit says `chore(release)`). Beside its tests it trains the
   three client profiles: a target whose training runner is switched on
   trains in the run (`pgo (<target>)`, §"The client's profile"); every
   other target is trained by hand **at that commit** and uploaded
   (`cargo tools pgo client --publish`, or for the laptop's and the build PC's by hand
   as below), and the job `client-profile` waits for it in the draft
   `client-profiles` (at most 5 h 40 min; upload and re-run the failed
   jobs after that). Then the five rows build `dist`, the profiled ones from
   those profiles, on the runners a release builds on, and with
   `SERVER_PACKAGES` on, the server package is built and checked too. A later
   version commit cancels this run; an ordinary merge does not.
3. Wait for that run to go green. The workflow refuses a tag without a
   successful **push to this repository's main** CI run at that exact SHA in
   which every job of `REQUIRED_JOBS` (`baylee-tools release`) ran and
   passed, every leg of every package row passed on a runner its row may
   use, and the engine components, the profiles and each profiled row's
   record are there (`release verify-run --release --profiled`), and a tag
   that differs from the workspace version. A green PR run is insufficient,
   and so is the run of any other main push, which builds no release
   packages. Run
   `cargo tools release preflight` from that commit: it makes the tag's
   check of the run (and, with the server switch on, of the server
   package's). The Android package is not among them: it joins the
   published release later ([its steps](mobile.md#the-android-package-of-a-release)).
   A tag also triggers the live deploy watcher, so resolve
   any failures first.
4. `git tag -a v0.2.0 -m "Baylee 0.2.0" && git push origin v0.2.0`. The tag
   builds nothing: it proves the run, promotes its packages (each x86-64 row
   making its `-v2` archive as it goes), signs and publishes, about 18
   minutes (§"Build reuse and caches"). Once the release Mac's Android agent
   is on ([mobile.md](mobile.md#optional-let-the-release-mac-do-it)), the tag
   must be signed with an SSH key its signers file lists (`git tag -s`, with
   `gpg.format=ssh`), and its commit's subject must be
   `chore(release): <version>`, alone or followed by a space or a comma;
   until then nothing changes.

### Central first

Baylee links one revision of Baylee Central (`central-api` and `central-client`
in the root `Cargo.toml`), and the live Central must have it before a gateway
or a client goes out that asks it something new. Central installs its own signed
releases (its `docs/operations.md`, "Updates from signed packages"); so when this
release links a revision no release of Central has yet, **tag Central first** and
approve its signature.

The tag's job `central` waits for it: `cargo tools release central-await` asks
`https://central.baylee.app/health/release` once a minute which commit runs, and
GitHub whether that commit contains the linked one. `publish` and `publish-server`
need the job, and everything else goes on meanwhile. A Central that waits for a
ranked match to end keeps it waiting too. After five hours the job fails with
nothing published: see what Central waits for, then re-run the failed jobs. A
Central that was compiled on its server does not answer that question; it takes its
first package by hand (its runbook, "The first installation"), and only then can a
tag here publish.

The deploy hook on the server checks the same revision once more before the
gateway is replaced (`docs/deploy-hooks.md`).

### After the tag

The packages a tag promotes are kept for 14 days: a tag more than 14 days
after its version commit needs that run re-run first.

To dry-run, start `release` by hand (`gh workflow run release.yml`). It builds
the `package-check` recipe and uploads it as workflow artifacts, versioned
`<version>-dev.<commit>`, and publishes nothing. To dry-run a version
commit's path (profiles awaited, `dist` rows on the release runners, the
server package), dispatch `ci` from main with `release` (`gh workflow run
ci.yml --ref main -f release=true`): it occupies the Mac VMs, the build PC and
the laptop for hours, and a dispatched run is never promotable.

The client builds read two addresses from repository variables, at build
time: `BAYLEE_FEEDBACK_PUBLIC_URL` (the feedback service: the offline count,
and reports from a client signed in nowhere while nothing else is named) and
`BAYLEE_REPORT_PUBLIC_URL` (where such a report goes instead: the operator's
official gateway, `POST /client/reports`, `docs/feedback.md` §"To Baylee
Central instead"). Set `BAYLEE_REPORT_PUBLIC_URL` only once that gateway
answers the route: Central running with its reports migration, then the
gateway deployed with `BAYLEE_REPORTS_TO=central` and
`BAYLEE_DIRECT_REPORT_KEY`. A client built before that sends to an address
that answers `503`, and a shipped client keeps its address until the next
release.

## Build reuse and caches

Use `cargo tools release timings AceVik/baylee RUN [ATTEMPT]` to compare
workflow attempts. It reports runner queue time separately from execution and
names the longest step for each job. With no attempt specified it reads the
latest attempt. Record the main CI and tag release runs independently for
each version, then measure gateway staging and the switch on the deploy host.

### From tag to live (0.4.2)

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

Release rows prepare `baylee-engine-local` before building the renderer.
`cargo tools release engine-prepare` hashes the target, compiler, build
configuration, and tracked inputs. Renderer source, renderer assets and the
workspace version label can change across a hit. The generated API documents
and website card status are publication outputs outside the engine build.
From 0.2.7 they also stay outside the key. Its new format requires one fresh
component per target before later tags can reuse it. `engine-prepare` takes a
component only from a published release that has one with this key, and its
archive signature and embedded input key must match before the executable is
staged. Otherwise it builds the engine in `dist`. A row's own component stays
with its run as `engine-component-<target>`: a tag checks that the row's
package ships that engine, and neither signs nor publishes the component.
Both executables carry the same engine input key for the local pipe
handshake. Before uploading packages, `release check-engine` checks the built
pair in both playing modes from the packaged directory.

Since December 2026 a row builds in **halves**, each on a runner of its own:
`build (<target>, engine)` (`cargo build-engine`, or `engine-prepare` for a
release build) and `build (<target>, renderer)` (`cargo build-client-front`, or the
profile-guided `pgo client ship`). In `dist` (thin LTO) cargo builds the
crates the halves share once for each half's binaries: in the 0.4.0 release a
row's engine step and renderer step each compiled the same 163 crates (card
pool, engine, AI and their dependencies), one after the other, and the two
builds in one target rebuilt them locally too (16.12.2026). Without LTO
(`package-check`, `cargo check`) they share them, so on a main push the
split saves only the engine's own crates and `check-client`; in a release
the engine's 8 to 16 minutes now run beside the renderer. The engine half
runs on GitHub's image of the row's platform and checks the client crates
for the target (`cargo check-client`). The key names the machine an engine
is built on (its compiler and image), so for a release build the engine half says it
before it builds (`release engine-key`, artifact `engine-key-<target>`) and the
renderer half, wherever it builds, waits for that artifact and compiles with
it (`release engine-key --await`). A Mac row on the owner's Mac builds both
halves in one job (`all`), since its two VMs are the two Mac rows' and four
halves would wait for each other; on GitHub's image it splits like the
others. Where a row's renderer builds is the row's `away` in the matrix (the
labels of the owner's runner, or empty for GitHub's image); a first step
derives each leg's part (`HALF`) and whether it packs its row (`PACK`) from
it, and a test holds every condition to that one field. Every half packs
its programs, the renderer's symbols and who built it into one archive
(`release handoff pack`). A renderer on GitHub's image then packs its row
itself: it waits for its own engine half's part (`release handoff await`,
artifact `handoff-engine-<target>`, kept three days; a half that ended
without one ends the wait), so a row no longer waits for every half of
every row. Run 49906552709, behind one `package` job, had its rows done after
53 minutes, 11 more than before the halves. A renderer built on the
owner's machines hands its part on as well, and `package (<target>)` packs
that row on GitHub's image of the platform, with the same steps (YAML
anchors, held alike by a test). Since 19.12.2026 each row's two halves are
a job of their own (`build-<row>`, a matrix over `part`) and its
`package (<target>)` needs only that job (`package-<row>`): a job can wait
only for a whole job, and behind one `build` matrix every `package` had
waited for the slowest half of any row. In 0.4.3-beta.o1 (run 50468826627)
the Linux and Windows x64 renderers were done at 11:05 and 11:09, the arm
Mac's at 11:20, and all three rows were packed only from 11:49, behind the
Intel Mac. The jobs (ten without it) keep the names they had, which `release
verify-run` looks for, and are one recipe: the first build and the first
package job anchor their keys, the others alias them (GitHub reads YAML
anchors but no merge keys), and every row names every field (`''` or
`false` where it has none), held together by
`every_row_is_built_and_packed_by_jobs_of_its_own`. Either way `release handoff stage` takes
only parts of this run and commit, for this target and profile, the two
halves or one whole build, built with one engine key, puts the programs
where `cargo build` would have (beside what a restored cache brought, minus
any older program or symbols), and for a release build packs the engine component
from that key (this runner's own key would differ). The row then checks the
glibc floor, checks the client crates if no half did, creates and checks the
archive and the installers, and uploads them. The owner's Mac, the build PC and
the laptop so only hand on programs; the upload of the packages (1.3 GB for
Linux x64) leaves them. On 0.4.0 that upload from the laptop stalled after 80
minutes of building and failed the row, and the re-run came 2 h 15 min
later.

`.github/workflows/client-packages.yml` is the one packaging recipe. Main CI
builds the five desktop programs (`baylee-client`, `baylee-launch`,
`baylee-engine-local`, `baylee-party` and `baylee-seat`: `cargo build-client`, or its two
halves `cargo build-client-front` and `cargo build-engine`) on each of the five
shipping targets, with `--workspace` as the selection so their dependencies'
features unify as a whole-workspace build of those binaries would, checks
every target of the client crates that carry a platform `cfg` (`cargo
check-client`), and uploads the client/launcher archives. A main push builds
them in `package-check`: the `dist` recipe without LTO and at 16 codegen
units, because they are never shipped. The version commit's push builds
them in `dist`, the profiled rows profile-guided on top, and only a release
pays for that link (owner, 10.11.2026); the tag promotes them. It restores
no cache (§"From tag to live (0.4.2)"). Only the client is built for every platform
(owner, 29.10.2026). The servers and tools run on Linux x86_64, where the
tests build all of them. The nightly `build` matrix links the client natively
on the other four platforms, and the gateway, agent and engine server on Linux
arm64 too (`cargo build-servers`). PR and dispatched runs cannot supply release
archives.

Each package artifact includes its archive, its installers, a SHA-256 checksum
file for each and a manifest (schema 3 since 0.4.2) naming repository,
commit, source CI run, version, architecture, the cargo profile the programs
were built in and every file's digest. Promotion
checks the source run through GitHub's API, requires all five unexpired artifacts,
and verifies every file and manifest before signing; a tag also requires
`dist` in every manifest, so a main push's `package-check` packages, or ones
from before schema 3, are never a tag's. It rejects unexpected
files and wrong hashes; artifacts from another commit are never a fallback.
The build number displayed by the client belongs to the **source CI run**, not
the later signing run. Promotion preserves the archive bytes unchanged.

Package artifacts (and a version commit's engine components, profiles and
server package) are kept for **14 days**. If they expire, rerun the original
main CI run at that commit, wait for success, then rerun the release workflow.
Commits from before this packaging workflow do not have promotable artifacts.
A manual release dry run still builds `<version>-dev.<commit>` packages and
publishes nothing; it does not masquerade as a trusted main push. To test the
promotion/signing path after a green main CI without cutting another release:
`gh workflow run release.yml --ref main -f promote-ci=true`. This reuses the
workspace-version archives; the publish job remains tag-only.

Dispatched while `main` stands at the version commit and that commit's run is
green, it is the rehearsal of the tag: the same packages, their compatibility
archives, the signer and its checks, the signatures with the release key, and
the notes with the list of files in the run's summary. It publishes nothing. It
does not reach what only a tag has: the client's profiles, `central`, the
server package's jobs, and that every package is a `dist` build. It always
signs, because `main` may enter the `release` environment, so dispatch it at
the version commit and not at an earlier one, whose packages carry the version
that is out already.

A main push's five desktop package builds cache compiled dependencies. Cache
keys separate runner OS/target and compiler configuration. **Only a push to main
writes any cache**; a PR, a dispatch and the nightly restore main's, and what is
released or signed restores none (§"From tag to live (0.4.2)"). A PR's own
cache would live under `refs/pull/N/merge`, which no other run can read, and on
08.10.2026 those PR writes plus the PR platform matrix had pushed the repository
past its then 10 GB, so most jobs restored nothing (§"CI"). The limit is 25 GB
since 29.10.2026.

Each test job writes the cache of its own package group (`tests-debug-<group>`,
`tests-optimized-<group>`, §"CI"): `-p` builds the third-party crates with the
features its group's packages ask for, so one group's build is no other's.
Clippy, `shipped-features`, validation and the nightly's Linux row read
`tests-debug-servers` and write none. A test job as the only writer avoids an
immutable key being filled first by an incomplete Clippy-only build. Exact
finished client packages live in the 14-day artifact store. Cache
eviction or compiler/profile changes can still cause cold builds. No signing
key enters a cache, and reuse never skips Cargo's freshness checks.
The [rust-cache inputs](https://github.com/Swatinem/rust-cache#example-usage) and
[GitHub cache scoping](https://docs.github.com/en/actions/reference/workflows-and-actions/dependency-caching#restrictions-for-accessing-a-cache)
describe the underlying behavior.

**The workspace's own crates** (since 28.11.2026). rust-cache keeps only
third-party crates, and its key changes only with the lockfile or the
toolchain, so it could never hold ours: every run compiled all of them again,
20 minutes of each debug partition and 42 to 54 of `test-release`, on a full
cache hit (runs 46126600625 and 46137558980). The test jobs now also keep
`target/<profile>/build/baylee-*`, `…/xtask` and the patched copies of
`vendor/` (Cargo's per-unit directories) in a cache of their own, `ws-tests-debug-<group>-…` and
`ws-tests-optimized-<group>-…`: one entry per main commit and package group,
written by that group's job on a main push or the nightly, the newest
restored by every run of the group. Three steps make that safe
(`crates/baylee-dev/src/ci_cache.rs`):

- `cargo dev ci-cache build <name> --profile <p> [--group <g>] -- <args>`
  builds the suite with `cargo test --no-run`, the test step's own arguments
  and the group's packages (`-p` each), so the test step finds it fresh.
  After a green build it removes the units of our crates this build no longer
  has (a version bump renames all of them) and records the commit it built
  (`target/ci-ws/<name>`); before the build it deletes the old record, so a
  failed build leaves none. A binary an integration test starts
  (`CARGO_BIN_EXE_<name>`) is built once more as a plain binary, and Cargo
  names that build only by its copy in `target/<profile>/`; until 16.12.2026
  the removal took those 20 units for stale, so every later build, the test
  step's and the next run's, compiled them and every test above them again
  (the gateway's whole crate among them: most of the 8 minutes a debug job
  built for a diff of three documents, run 49501917390, and all of the 2.7
  minutes each optimized job's test step compiled). It now finds each one's
  unit by the copy's contents.
- The cache is saved before any test runs, so nothing a test writes is kept.
- `cargo dev ci-cache prepare <name>`, after the restore: a fresh checkout makes
  every file newer than any cached build, so Cargo would rebuild everything.
  It compares the recorded commit's tree with this one (`git diff`, by
  content, so a merged branch of older commits is no special case) and sets
  every tracked file both share, and every directory with no changed path
  under it, to 2001-01-01, and what differs to now, so it builds again with
  what is above it. Now and not the checkout's own time: what the restore
  brings may have been compiled after this job's checkout (a nightly or a
  main run saving meanwhile), and a changed file older than its crate's build
  would pass for fresh. No record, a commit git cannot fetch, or a git that
  fails date every tracked file now: a full build. A file that has to be new
  and cannot be dated stops the job.

The debug suite builds without a commit in its stamp (`BAYLEE_BUILD_STAMP=none`,
as the local gate), so a commit is no news to the crates above `baylee-build`.
The optimized suite asks the same since 16.12.2026 (owner): `baylee-build`
honours the variable in the debug profiles and in `ci-release`, which nothing
ships, and in no other profile (it reads the profile's name from its
`OUT_DIR`), so `release`, `dist` and `package-check` say their commit
whatever the environment holds. Before, a `ci-release` build stamped its
commit, and the game host, client, gateway, seat, engine server and
`baylee-train` built again on every commit: 28 and 36 minutes of the two
optimized jobs of run 49501917390, whose diff was three documents. The
repository variable `CI_WORKSPACE_CACHE=off` turns all of it off without a
commit. Each entry's size is in the `build` step's last line; the entries
share the repository's 50 GB (35 until 16.12.2026;
`gh api repos/AceVik/baylee/actions/cache/storage-limit`) with the package
caches (about 14 GB) and are evicted least recently used first. On
16.12.2026, before the groups, one commit's test caches took 15.5 GB (rust-cache
3.4 and 5.7, workspace 2.9 and 3.5), and the previous commit's workspace
entries stayed until evicted: 39.5 GB in all.

`ci-release` inherits release optimization (`opt-level=3`) and explicitly keeps
debug assertions and overflow checks disabled, but disables LTO and uses 16
codegen units. This avoids whole-program optimization for every test executable.
It is a release-semantics regression check, not a claim to test the exact shipping
link configuration: `dist` packages retain thin LTO and one codegen unit (the
renderer's two largest crates three on the Linux and Windows arm rows,
§"Build reuse and caches").
The crates that are only tests or developer tools (the card-test crates and
their kit, the client's e2e harness, `xtask`, `cargo dev`, `cargo tools`, the
monitor, the Mac runner and codegen) build at opt-level 1 there since
28.11.2026: what they test stays at opt-level 3, and the release semantics
hold for them as for everything else. The card tests' 18 crates of test bodies
started 31 minutes into the job's 54-minute compile at opt-level 3 and ran to
its end (an estimate from the log's start lines, not a unit timing).
See [Cargo profiles](https://doc.rust-lang.org/cargo/reference/profiles.html).

Baseline for beta.3: CI's optimized test job took 55 minutes (actual tests: 110
seconds), followed by 33.5 minutes for the slowest desktop release build and
4.2 minutes for signing. The new tag path removes the second desktop compilation.
Cold and warm timings still need comparison on GitHub; no fixed speedup is promised.

Local checks for pipeline changes:

```sh
cargo test -p baylee-tools release
cargo test --locked -p baylee-update --test sign_script
cargo test --locked -p baylee-ops   # the server package, its deploy and release.yml's wiring of it
actionlint
```

## CI

`.github/workflows/ci.yml` runs on main pushes, pull requests, nightly and by
hand. Since 08.10.2026 a change **lands on main after the local gates without
waiting for CI**: `cargo dev land` runs `cargo dev gate` and `cargo dev gate features`
under the machine's cargo lock and then pushes the gated commit
to main, only as a fast-forward, never forced. Landing is serial: under the
lock it fetches main again, merges it into the branch if it moved (a conflict
stops the run), rebuilds `cargo dev` from the merged tree so main's gate
steps judge it, gates that commit and pushes it, so a second lander waits and
gates on top of the first instead of being refused after its gates (`--check`
gates HEAD as it is and never merges or pushes). CI green matters at a release, which needs the main
push run of the tagged commit green (§"Cutting one").

| Trigger | Runs |
| --- | --- |
| main push (code or CI changed) | everything: fmt, clippy, test ×5, test-release ×5 (one per package group), shipped-features, validate, web-feedback, deny, audit, bench, packages (5 rows, each built in two halves by a job of its own, `build-<row>`, and packed after them alone: by its renderer on GitHub's image, or by its `package-<row>` job when built on the owner's machines) |
| main push of a version commit (`chore(release)`) | everything above, with the packages in `dist` from the commit's client profiles (`pgo ×3`, `release-tools`, `client-profile`) and, while `SERVER_PACKAGES` is on, the server package (`server-build ×5`, `server-package`); the one run a tag promotes |
| main push (docs only) | fmt, test ×5 (tests read docs); not taggable |
| pull request | fmt, and as their inputs changed: clippy, test ×5, shipped-features, validate, deny, web-feedback |
| pull request labelled `ci:full`, or changing CI | as a main push (its packages are never promotable) |
| nightly | as a main push without packages, plus the five-platform `build` matrix (every binary but the training crates' on Linux x86_64, the client elsewhere, the three servers also on Linux arm64) |
| `workflow_dispatch` | `full` (default on) as a main push; `platforms` adds the matrix; `release`, from main, as a version commit (never promotable) |
| any, touching only the training area (`crates/baylee-train/`, `crates/baylee-train-ops/`, `tools/trainer/`) | nothing: it is checked locally, never by CI (owner, 30.10.2026) |

CI runs in pull requests, not on branches (owner, 02.12.2026: „wir sollten
einrichten, dass auf anderen Branches keine CI ausgeführt wird. Nur in PRs
werden sie ausgeführt. Aber sie muss nicht grün sein um gemergt zu werden").
No workflow has a push trigger for a branch other than main, whose push run
is what a release promotes, and a workflow written on a branch adds none
either. A newer push supersedes the run in progress, on a pull request and on
main alike (owner, 04.12.2026): `ci` and `central-native-integration` cancel on
every ref but a tag, `codeql` always, and the release workflow never does.
The one run that must not be lost is the version-bump commit's
(`chore(release): …`, §"Cutting one" step 2), which builds what the release
ships: a push of such a commit is a concurrency group of its own, so a later
merge cannot cancel it. A later version commit does (since 0.4.2; the group
was keyed by the SHA before): the tag goes on the newer one, and two
release paths would hold the Mac VMs, the build PC and the laptop for hours each. The
`changes` job reads a version commit by the same test (`release`), and a
test holds the two together. Nothing on main requires a check: its one ruleset (`main: no force-push, no deletion`) blocks
force pushes and deletion only.

Code scanning is `.github/workflows/codeql.yml`, an advanced setup since
02.12.2026: pull requests to main (not those changing only documentation) and
a weekly run on main for the baseline, with a newer push cancelling the run in
progress. GitHub's default setup ran on every main push and every pull-request
push and cancelled nothing; with a Rust analysis of about two hours, 22 of its
runs held runners at once that day. It is off
(`gh api repos/AceVik/baylee/code-scanning/default-setup --jq .state` says
`not-configured`) and must stay off, since GitHub refuses the workflow's
uploads while it is on.

Desktop CI and landing cover Windows, macOS and Linux. The Android test
package is built on the release Mac and signed and added to the published
release by `android.yml`
([its steps](mobile.md#the-android-package-of-a-release)); no tag and no
landing waits for it. iOS is not released.
The browser client ships in the server package (§"The server package"), and
landing runs `cargo dev gate wasm`.

Development-feature builds and tests run **only locally** through
`cargo dev gate features` before landing (owner, 24.10.2026). CI and release
promotion instead require `shipped-features`: `cargo dev gate shipped-features`
checks the dependency graphs to keep `fuzz` and `mutate` out of shipped builds,
with the engine's dev graph as a positive control. It builds no development
client and reruns no gateway tests; it needs no PostgreSQL or Linux GUI headers.
The same job validates the exact dependency scope of the reviewed
`crypto-bigint` advisory exception (`docs/central-login.md` §"Bigint advisory scope").

`cargo dev ci-changes` decides what a diff touches (try it with
`git diff --name-only origin/main | cargo dev ci-changes`). Every job has a
`timeout-minutes` of about 1.5× its measured p95. The debug suite (in the
profile `gate` since 13.11.2026: the local gate's, hot crates at opt-level 1,
no debug info) and the optimized suite (`test-release`) each run as one job
per **package group** since December 2026, `test (<group>)` and
`test-release (<group>)`. `cargo dev ci-groups` lists the groups
(`crates/baylee-dev/src/ci_groups.rs`):

| Group | Packages | Debug test time | Optimized test time | Longest test |
| --- | --- | --- | --- | --- |
| `cards` | the card tests, their kit and the card crates (79) | 2,106 s | 2,060 s | 7 s |
| `rules` | engine, core, view, record, protocol, mana net and the crates beside them (11) | 1,426 s | 1,020 s | 199 s |
| `host` | game host, AI, advent, challenges (4) | 2,464 s | 1,260 s | 249 s |
| `client` | the client crates, local engine, launcher, keyring (17) | 2,637 s | 2,342 s | 673 s |
| `servers` | gateway, agent, engine server, seat, towers, worlds, the MCP crate, and the tools and xtask (35) | 2,427 s | 1,681 s | 259 s |

Test time is the sum over a group's tests on main (run 49501917390,
15.12.2026, 36,665 tests a suite); on four cores a group runs in about a
quarter of it. Each job selects its group's packages with `-p`
(`cargo dev ci-cache build … --group <g>` for the build,
`cargo dev ci-groups run <g> -- nextest run …` for the tests,
`cargo dev ci-groups benches <g> -- test …` for the benches its packages
own), so it compiles only what they need and runs only their tests. Every
workspace package but the training crates is in exactly one group: a package
in none or in two stops every test job before it builds, and `baylee-dev`'s
tests say so first. `REQUIRED_JOBS` names all ten rows, and tests in
`baylee-dev` and `baylee-tools` pin both matrices to the groups and to that
list. `-p` also means Cargo unifies features over the group's packages, not
the whole workspace, so nearly every unit's hash differs from a `--workspace`
build's and from the other groups': each group builds from its own caches
(§"Build reuse and caches"). The crates that turn features on in each other
share a group (the card tests and the engine's `test-support`, the client
crates and the client core's, the gateway and `baylee-mcp`'s `http`, whose
tests exist only with it), and the game host turns its shipped `foresight`
on for its own tests. Compared on 16.12.2026: the five groups list the same
36,806 tests as the workspace, none twice, and every package a group tests
has the features it had under `--workspace` but the engine in `rules`, built
without `fork`, `fuzz` and `test-support`. Its unit tests do not notice (the
three are `cfg(any(test, feature = …))` there); its two integration tests and
its bench build it without them.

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

The training crates are not CI's. The owner on 30.10.2026: „Der ganze train
Bereich gehört nicht in die CI, das ist nur um lokal die Tests etc. aus zu
führen" (on 24.10.2026 it was `baylee-train`'s tests alone). Every CI cargo
job, `shipped-features`' feature tree included, passes
`--exclude baylee-train --exclude baylee-train-ops`, so CI neither tests,
lints nor builds them. `xtask` still links `baylee-train` without `play` for
card validation (`working`, `cardwalk`, `housedeck`), so `validate` compiles
that library; #404 moves those modules out. The training crates are checked
locally: the local full gate (`cargo dev gate`, and so `cargo dev land`)
still runs their clippy and tests. A change to the training area alone runs
no CI job (`cargo dev ci-changes`); `deny` and `audit` still read the whole
`Cargo.lock`, the training crates' dependencies included. The engine, house AI
and gamehost remain covered in CI.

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

Every job installs the Rust version `rust-toolchain.toml` pins, and the local
gates refuse to run with another, so a lint or a compiler change is met in the
gate and not first in CI. Until 24.12.2026 both followed `stable`: Rust 1.101.0
came out that afternoon, CI took it at once, and `main` turned red on lints no
gate had shown. A new Rust reaches us only by a change of ours
(`docs/dev/conventions.md` §"The Rust version"). Only the job `changes`, which
sorts paths and builds nothing, uses the runner's own Rust.

The Central integration builds each test program before the tests' time limit
starts and gives the build one of its own (15 minutes, `BUILD_LIMIT` in
`crates/baylee-dev/src/central.rs`). The gateway's test program had 5 minutes
and needs 3 to over 5 on GitHub's runner, so it failed run 51478730994 (Rust
1.100.1, cache restored) and run 51609084718 (1.101.0, no cache) for being
slow. A timeout now names the process, its limit and its last lines.

Every action is pinned to a full commit SHA with its version in a comment,
which Dependabot (`.github/dependabot.yml`) moves weekly. Since 30.10.2026
the repository enforces it (`sha_pinning_required`) and lets only GitHub's
own actions and six others run (`allowed_actions` `selected`:
`dtolnay/rust-toolchain`, `Swatinem/rust-cache`, `rui314/setup-mold`,
`taiki-e/install-action`, `EmbarkStudios/cargo-deny-action`,
`rustsec/audit-check`). A job that names any other action, or one by a tag,
fails at "Set up job"; a new action needs its pattern in
`gh api repos/AceVik/baylee/actions/permissions/selected-actions` first.
The code-scanning workflow pins `github/codeql-action` by SHA as well.

### The PostgreSQL test image

The test jobs' PostgreSQL service (`ci.yml`, `test` and `test-release`) and
the Central fixture's container (`POSTGRES_IMAGE` in
`crates/baylee-dev/src/fixture.rs`, which `central-native-integration`
and local runs with Docker pull) come from the repository's own copy of the
official image on GitHub's registry, `ghcr.io/acevik/postgres`, each pinned
by the digest it has on Docker Hub as well. Both public registries have
stopped test jobs before their first step: Docker Hub refused GitHub's
runners on 16.12.2026 ("too many failed login attempts"), and Amazon's
mirror (`public.ecr.aws`), used from then on, refused a test job of
0.4.3's version commit on 19.12.2026 ("toomanyrequests: Data limit
exceeded", run 50468826627; the re-run cost 10 minutes). A public image on
GitHub's registry needs no sign-in and is pulled from GitHub's own network;
whether it has a limit a CI run can reach is not known yet.

| Digest | Version | Used by |
| --- | --- | --- |
| `sha256:5a7b763f3942d5a6fb42d1d966db8b86de69dfb6ebe7a95670231bc110622a9d` | `18.7-alpine3.25` | `ci.yml`, `fixture.rs` |

The copy is made by hand, once a digest, with a token that may write
packages (the owner's `gh` token has `write:packages`), and is public, so
CI and every local Docker pull it without signing in.
`docker buildx imagetools create` copies the multi-platform index unchanged,
so the copy keeps the digest it is pinned by (checked against a local
registry and then on GitHub's, 19.12.2026; about three minutes, every
platform of the index). Amazon's mirror answered such a
copy with HTTP 429, so the source is Docker Hub, whose anonymous limit one
copy does not reach.

```sh
gh auth token | docker login ghcr.io -u AceVik --password-stdin
docker buildx imagetools create --tag ghcr.io/acevik/postgres:18.7-alpine3.25 docker.io/library/postgres@sha256:5a7b763f3942d5a6fb42d1d966db8b86de69dfb6ebe7a95670231bc110622a9d
docker buildx imagetools inspect ghcr.io/acevik/postgres:18.7-alpine3.25 --format '{{.Manifest.Digest}}'
docker logout ghcr.io
```

The `inspect` must print the digest in the table. A package
pushed this way starts private: make it public once, on
`https://github.com/users/AceVik/packages/container/postgres/settings`
(Danger Zone, Change visibility, Public; this cannot be undone), and check
the anonymous pull with `docker pull ghcr.io/acevik/postgres@sha256:<digest>`.
A new PostgreSQL is a new row here: copy it first, then change
the pins in `ci.yml` (both jobs) and `fixture.rs`.

### The macOS runner

The macOS package row can build on the owner's MacBook (M1 Max, ten
cores, 64 GB) instead of GitHub's three-core macOS image. While the
repository variable `MACOS_RUNNER` is `self-hosted`, a **push to main** (or a
dispatch, which only someone with write access can start) sends it to the
label `baylee-vm`; while `MACOS_RELEASE_RUNNER` is `self-hosted`, a **release
build** does: a version commit's push to main, or a dispatch from main that
asks for its path (`release`). A `v*` tag, which only an admin can push (the
ruleset on `refs/tags/v*`), builds nothing since 0.4.2: it promotes.
Every other run, a `ci:full` pull request included, and the other macOS job
(the nightly `build` row) stays on GitHub; with any other value, nothing
differs from before.

Releases build there since 27.11.2026, at the version commit since 0.4.2:
a release builds every row fresh in `dist` (§"The client's profile"), and on
GitHub's image (three cores, 7 GB) that
step took 3 h 50 min (x86_64), 4 h 02 (x86_64-v2) and 4 h 52 (aarch64, which
then ran out of its 300 minutes while packing) for `0.2.2-beta.o1`, against
33–78 minutes for the Linux and Windows rows. Main pushes build the quicker
`package-check` and stay on GitHub (11–29 minutes a Mac row), so the switch
for them is a variable of its own.

Since 30.10.2026 the variable is `github` (owner): with GitHub Pro's larger
cache the rows no longer start cold, and the runner's cargo lock had kept
every land waiting behind both packages of each main push (two hours on
29.10). The runner stays installed and idle, a switch back is
`gh variable set MACOS_RUNNER --body self-hosted`.

Measured over ten main pushes (20.–21.10.2026, minutes), GitHub's rows took
32–88 (aarch64) and 42–82 (x86_64), 27–54 of it the `dist` build with
dependencies restored from the cache. On the MacBook the same build took 19
cold and 16 with every workspace crate rebuilt (22.10.2026, with about two and
a half cores busy elsewhere; 9.6 GB at its peak). The rest of a main push then
ends with `test-release` (37–44).

Each job runs in a throwaway Tart VM (`crates/baylee-runner`):

- **Who can reach it.** A personal repository has no runner groups, so
  nothing on GitHub's side ties the runner to main's workflow: a fork's pull
  request brings its own YAML and could name the label. What keeps it off is
  the repository's fork policy, **approval required for all external
  contributors** (set 22.10.2026). Approve a fork's run only after reading it,
  and never one that changes `.github/` unread. Since 29.10.2026 two more
  checks stand behind it: the runner counts only this repository's pushes
  to main, its dispatches and (since 27.11.2026) its `release.yml` runs of a
  `v*` tag when it decides to start a VM, and every VM runs a job-started hook
  that fails any other job before its first step (`push` of
  `refs/tags/v*` is the one tag it admits).
- **No secrets.** The package jobs hold only the read-only `github.token`, and
  release signing stays on GitHub's Ubuntu runner, so no key touches the Mac.
  The runner registers with a fine-grained token of its own (this repository;
  Administration read and write, Actions read) from the owner's login keychain
  (service `baylee-macos-runner`); the just-in-time registration it buys
  reaches the VM on stdin and is good for one job.
- **Nothing stays.** Every job gets a fresh clone of the image `baylee-runner`,
  deleted afterwards. A runner killed outright (launchd's SIGKILL after 180 s)
  cannot clean up, so `serve` first deletes stopped `baylee-vm-*` VMs and the
  label's offline registrations (29.10.2026). Softnet (`--net-softnet`) lets
  the VM reach the internet and not the home network.
- **No sound.** The VM runs with `--no-audio` (28.11.2026). With Tart's audio
  passed through, a VM takes the host's default input, the owner's
  microphone, and the VM process waits on the host's sound server. In the
  `0.2.3-beta.o1` release (run 46097931272) that server answered none of its
  calls as soon as the installed client opened its sound: eight 30-second
  timeouts, and for those 240 seconds the whole guest stood still (its
  WindowServer logged `Timer delayed by 240.07s`, its GPU `Host command
  timeout`, its network retransmits). Both Mac rows failed their start test,
  and a re-run passed. The next client started in such a VM hung before its
  window at 0 % CPU (in `NSApplication` init), while the guest's
  WindowServer still logged host timeouts. Without audio the same installers
  started in 10 to 46 seconds, four times in a row.
- **The cargo lock.** The runner holds `with-cargo-lock.sh` while jobs are
  queued for it, so a CI build and a `cargo dev land` never share the CPU
  (under load the e2e timing tests fail): a land waits for both packages of a
  main push, and a job waits queued, which does not count against its
  timeout. Giving the lock back after each job, as first written, let a land
  in between the two (22.10.2026), and the second package waited for the
  whole land. Every `tart exec` under the lock is bounded and no job outlives
  three hours, since a wedged guest's exec never returns. Native process
  deadlines include stdin delivery and both output streams; timeout/drop
  kills the owned process group, including descendants holding pipes open.
  SIGINT/SIGTERM requests orderly VM and registration cleanup before releasing
  the lock. The LaunchAgent allows 180 seconds for shutdown. A failed GitHub
  busy-status lookup is unknown, not evidence that a running job is idle;
  the three-hour absolute limit still applies.
- **One VM, or two.** macOS allows two per Mac, and the runner can run
  both packages side by side (`Settings::max_vms`: 2 since 16.12.2026, owner;
  1 from 30.10.2026). Two are faster: three main pushes on 30.10.2026 had
  both packages done after 43–44 minutes, against 70 one after the other
  (run 40884505445). A first two-VM run took 68 (40950996798), while the
  disk was filling up; the owner chose one VM on that number, before the
  others were in, and two again for the releases from 0.4.2 on (their
  version commits build both Mac rows side by side; installed 17.12.2026),
  with the disk cleared (each VM may grow to its 120 GB, `vm_disk_gb`). The
  change reaches the Mac with `cargo run -p baylee-runner -- install`. With two,
  each VM waits for the one before it to reach the network or give up: two
  started together both stayed offline for twelve minutes, while the second
  one, started once the first reached github.com, had the network in two
  seconds (measured 29.10.2026).
- **Release trust.** The macOS archives a dry run promotes were built where
  that main push built them; `release verify-run` checks that they come from
  a main push run, not where the run built them. A tag's come from its
  version commit's run, and `release verify-run --release` checks where as
  well: every leg of every row passed, each on GitHub's runners (the group
  `GitHub Actions`, without `self-hosted`) or on the owner's runner that
  row's `away` names (`baylee-vm` for the Mac rows, `baylee-acenb-jammy` for
  Linux x64, `baylee-bigace` for Windows x64; `OWN_RUNNERS` in
  `baylee-tools`, held to the workflow by a test), as the jobs API reports
  them; each profile was trained by hand or on its row's training runner;
  every manifest says `dist`; every engine component is the engine its
  row's package ships (`release verify-component`: the same bytes, or on
  macOS, where packing re-signs it, the same compiled-in key). The Mac rows
  are built on that Mac while `MACOS_RELEASE_RUNNER` is `self-hosted`, in
  the same throwaway VM from the image pinned by digest, and are signed
  afterwards on GitHub's Ubuntu runner like every other row. What that does
  and does not prove (review of #621, 17.12.2026):
  - **The boundary is every runner of the run.** An artifact is bound to its
    run, not to the job that uploaded it: any job of the version commit's
    run could upload or overwrite a name another leg's promotion takes. So
    the trust a tag rests on is every runner any job of that run touched
    (GitHub's, the Mac VMs, the build PC, the laptop's container, and a training runner
    once switched on), and the YAML at the tagged commit that routes them;
    "each leg on its row's runner" bounds where the legs ran, not which job
    wrote which artifact.
  - **A write token for hours.** The run's `client-profile` waits for the
    hand-trained profiles in the draft `client-profiles`, which only write
    access can read, so it holds `contents: write` for up to 5 h 40 min and
    runs `baylee-tools` built from this commit (in `release-tools`, where no
    token is). Until the job ends that token could create, change or delete
    releases and their assets, and push commits to any branch, `main`
    included (its ruleset forbids only force pushes and deletion), though a
    push by it starts no workflow; it cannot push a `v*` tag, which only an
    admin may. The job checks nothing out and compiles nothing, and reads
    only the draft and this run's artifacts.
  - **What starts a release run.** A push to `main` whose head commit
    starts with `chore(release)`. A later one cancels the earlier run, and
    with it the profiles awaited or trained there, so a fix after the
    version commit must not use that prefix unless it is meant to be
    tagged instead.

When the Mac is away, `gh variable delete MACOS_RUNNER` (and
`MACOS_RELEASE_RUNNER` before a tag). A job already queued for `baylee-vm`
keeps waiting (up to 24 hours), so cancel
the run and re-run it: a re-run reads the variable anew. Back with
`gh variable set MACOS_RUNNER --body self-hosted`.

Setting it up, once: `brew trust --formula openai/tools/softnet && brew install
openai/tools/tart`; Softnet's SUID bit (`sudo chown root:wheel` and `chmod
u+s` on the binary); the token in the keychain (`security
add-generic-password -s baylee-macos-runner -a AceVik -w`, which prompts for
it); then `cargo run -p baylee-runner -- prepare`, which clones
`ghcr.io/cirruslabs/macos-tahoe-base` (about 25 GB) into `baylee-runner` and
adds rustup and the pinned actions runner, and `cargo run -p baylee-runner --
install`, which copies the native binary to `~/baylee-ci` and loads the
LaunchAgent `org.baylee.macos-runner` (log:
`~/Library/Logs/baylee-macos-runner.log`).
A `brew upgrade` installs Softnet anew **without** its SUID bit (0.25.0 on
2.11.2026): every VM then stops at once, the runner's log says `the guest
agent never answered` round after round, and the VM's own log
(`~/Library/Logs/baylee-vm-<name>.log`) says root privileges are required.
Set the bit again on the new binary (`$(brew --prefix softnet)/bin/softnet`)
before the next run that needs the Mac.
The installer stages the executable beside its destination and replaces it
atomically, including when invoked through the already installed binary. It
creates the log directory and XML-escapes home paths in the LaunchAgent plist.
The review regression suite uses real local subprocesses for blocked stdin,
inherited output pipes, TERM-resistant children and orderly signal handling;
Tart and GitHub lifecycle calls remain mocked. Provisioning and LaunchAgent
installation need a separate live operational check.

When the pinned actions runner is a month old, `tart delete baylee-runner`,
raise the pin and `prepare` again: an older runner downloads its update at the
start of every job. Raise the base image's digest (`Settings::base`) in the
same change; it is pinned because the macOS archives a release signs are
built in it.

### The Linux and Windows runners

On 02.12.2026 the tag `v0.3.1-beta.o1` waited because 25 CodeQL runs (each
analysing Rust for hours, several for the same pull request) held every
GitHub runner the account may use at once. Cancelling the twelve that newer
runs of the same ref had overtaken let it start within a minute. So check
`gh run list --status in_progress` first when a tag waits; the owner's two
machines below are for releases that should not wait at all.

- **The laptop** (the owner's Linux laptop, Ubuntu, label `baylee-acenb`) runs a
  tag's `version`, `legacy-archives` and `notes` while the repository
  variable `LINUX_RELEASE_RUNNER` is `self-hosted`. Those three hold no
  write token and no secret. `client-profile` and `publish` (write token),
  `signer` and `sign` (the signing key) stay on GitHub's image: the laptop's
  runner keeps its home from job to job, so a build script of an earlier job
  could still be there, and the signer is built where no earlier job ran
  (the reason it is a job of its own). Nothing that calls
  `.github/actions/linux-deps` may go there either: it runs `sudo apt-get`,
  which the runner's user cannot.
- **The laptop's 22.04 container** (label `baylee-acenb-jammy`; owner, 03.12.2026;
  being set up) builds the `x86_64-unknown-linux-gnu` client row of a version
  commit's run or a dispatch while `LINUX_CLIENT_RUNNER` is `self-hosted`. Not on the laptop itself:
  built on Ubuntu 26.04 a program needs glibc 2.43 (the laptop's `baylee-seat`
  needs 2.39) and would not start on 22.04's 2.35, so the runner lives in a
  rootless Podman container of Ubuntu 22.04 with the four libraries of
  `linux-deps` in its image, which then installs nothing. Every Linux row
  checks the floor it promises: `cargo tools release glibc-floor 2.35` over
  the four programs refuses one that needs more. The container keeps the
  toolchain and the crate downloads; each job gets a fresh build directory,
  so one job's build scripts never reach the next job's programs, and a row
  with a profile builds cold anyway (§"The client's profile"). Why move it:
  GitHub's Linux runner has 4 cores and 16 GB for this public repository, and
  the profiled Linux client needed 7.9 GB resident and 7.2 GB in swap under
  the laptop's 10 GB cap (02.12.2026), about as much as Windows' 15.45 GB.
  While `SERVER_RELEASE_RUNNER` is `self-hosted` the same container builds
  the five parts of a version commit's server package, on a push or a
  dispatch from main (§"The server
  package") for the same glibc reason. One runner is registered there
  (`acenb-jammy`, 16.12.2026), so the parts and the Linux client row take
  turns; by default the parts build on GitHub's `ubuntu-22.04`.
- **The build PC** (the owner's PC, its Windows boot, label `baylee-bigace`) builds
  a version commit's `x86_64-pc-windows-msvc` row while
  `WINDOWS_RELEASE_RUNNER` is `self-hosted` (a tag's until 0.4.1: 59
  minutes in 0.4.1). On GitHub's image that row took 92 minutes in
  `0.3.0-beta.o1`. The machine has to be booted into Windows for it; a job
  queued while it is not waits up to 24 hours, so delete the variable before
  a version commit when the build PC stays in Ubuntu or is off.
- **Training runners** (the owner's yes is needed for each, 17.12.2026;
  only the build PC's is set up, below). A version commit's `pgo (<target>)` trains that target's
  client profile in the run while its variable is `self-hosted`, on the label
  its row names (`TRAINERS` in `baylee-tools`; `release verify-run` refuses
  a profile trained anywhere else): `MACOS_TRAINING_RUNNER` (`baylee-vm`, a
  Tart VM: whether its paravirtual GPU plays every scene is untried),
  `LINUX_TRAINING_RUNNER` (`baylee-acenb-gpu`: a runner that reaches the
  headless Sway session and the render node below) and
  `WINDOWS_TRAINING_RUNNER` (`baylee-bigace-gpu`: a runner in the console
  session, since the service's session 0 draws no window). The job runs
  `cargo tools pgo client --target <triple> --save <dir>` and hands the
  profile on as an artifact; it holds no write token. The machine's screen
  is its runner's own setting (`WAYLAND_DISPLAY`, `BAYLEE_E2E_MONITOR`).
  Until a target's variable is set, its profile is trained by hand at the
  version commit and awaited from the draft (§"Cutting one").

Both are ordinary runners, not just-in-time ones like the Mac's, set up by
hand (the laptop and the build PC on 02.12.2026):

- **Who can reach them.** As for the Mac (§"The macOS runner"), the fork
  policy asks for approval of every external contributor's run, and a
  job-started hook (`ACTIONS_RUNNER_HOOK_JOB_STARTED`, set in the service, not
  in the runner's own `.env`, and owned by root or the administrators so no
  job can rewrite it) fails every job that is not this repository's push to
  main, `v*` tag or dispatch before its first step. The workflows send them
  `v*` tags only.
- **Whose rights.** The laptop: system user `gh-runner` (no sudo, no groups, home
  `/var/lib/gh-runner`), unit `gh-runner.service` (runs `runsvc.sh`; with
  `run.sh` a restart left the old listener connected), hook
  `/etc/gh-runner/job-guard.sh`. The unit hides `/home`, `/root`, MediaVault,
  the AI players' files and `/mnt` and mounts the system read-only. Its slice
  `baylee-ci.slice` sits beside the AI players' `baylee-ai.slice` under
  `baylee.slice` (a slice's name is its place: `gh-runner.slice` had landed
  under a `gh.slice` of its own and weighed as much as all the AI players):
  CPU weight 10 against their 40, at most six threads, 10 GB.
  the build PC: local account `gh-runner` (in Users only, which Program Files
  grants, hidden from the sign-in screen), service
  `actions.runner.AceVik-baylee.bigace` (automatic, delayed), everything in
  `C:\gh-runner` (runner, `work`, its own Rust in `cargo` and `rustup`), which
  only the administrators and that account may touch. The hook is
  `C:\ProgramData\gh-runner\job-guard.ps1`, named in the service's
  `Environment` value in the registry with `PSExecutionPolicyPreference`
  `RemoteSigned`, so PowerShell runs it. A service holds
  `SeImpersonatePrivilege`, the first step from a service to SYSTEM; this one
  keeps only `SeChangeNotifyPrivilege`, `SeCreateGlobalPrivilege` and
  `SeIncreaseWorkingSetPrivilege` (`sc privs`). Its `.env` and `.path` put
  Git's `bash` ahead of `C:\Windows\System32\bash.exe`, which is WSL's and
  would otherwise run every `shell: bash` step. Windows names its groups in
  the system's language (`Administratoren`), so the scripts grant by SID.
  the build PC's second runner, `bigace-gpu` (label `baylee-bigace-gpu`, the
  `WINDOWS_TRAINING_RUNNER` trainer, 17.12.2026), runs in the owner's own
  console session, under the owner's account by the owner's choice (a
  separate account was offered): a scheduled task "Baylee bigace-gpu
  runner" starts it at that account's logon, unelevated (`RunLevel
  Limited`), through `C:\ProgramData\gh-runner-gpu\start.cmd`, which only
  the administrators may change and which sets the same job-started hook
  before `run.cmd`. The owner's automatic logon brings it back after a
  restart; training needs the session unlocked. Everything else is in
  `C:\gh-runner-gpu` (runner, `w`, its own Rust in `cargo` and `rustup`),
  which only the administrators and the owner's account may touch:
  `gh-runner` may not, because `C:\gh-runner` is that account's to write and
  nothing of it may run in the owner's session (the same reason the two
  runners share no Rust). The runner package came from the release, its
  SHA-256 held to the release notes and the asset's digest.
- **Registration.** `gh api -X POST
  repos/AceVik/baylee/actions/runners/registration-token --jq .token`, piped
  over ssh into the runner's `ACTIONS_RUNNER_INPUT_TOKEN`, never an argument
  or a file. The runner updates itself, so its directory belongs to its user.
  On the build PC the account's password is made in the same PowerShell process,
  handed to `config.cmd` as `ACTIONS_RUNNER_INPUT_WINDOWSLOGONPASSWORD`, and
  kept nowhere else; reset it with `Set-LocalUser` and the service's
  log-on page if the service ever has to be set up again.

The laptop also trains the x86_64 Linux client profile (§"The client's profile")
on its Radeon 780M with the lid closed. `baylee-gpu-session.service` is a
headless Sway (wlroots' headless backend, Vulkan renderer on
`/dev/dri/renderD128`, socket `/run/baylee-gpu/wayland-1`, one output of
3840×2160, the harness's largest viewport) without a monitor, a desktop or an
install target. Every window floats there: tiled, Sway stretched the client to
the whole output and the first scene stopped ("the window stays 1920×1080
where laptop (1440×900) was asked for", 02.12.2026).
`baylee-pgo-client.service` requires it and runs as user `baylee-pgo` in
`/var/lib/baylee-pgo/baylee` (check out the commit there first), in the same
slice, and the session stops with it. It is to run `cargo tools pgo client
--save /var/lib/baylee-pgo/out`, which trains, checks the profile's own counts
and stops. The bare command, which it ran up to 0.4.3, goes on to build the
client from the profile, 25.9 min there; the Linux row makes that build and
its coverage check anyway (§"The client's profile"). `systemctl cat
baylee-pgo-client.service` says which of the two it runs. `vkcube` drew
through RADV there, not llvmpipe, and the client's first window was steady
after 10 seconds. A trial on main 933372c6b (02.12.2026) played every scene
and left 5 610 of 328 638 functions without counts (1.7 %), in 1 h 29 min
under the slice's six threads, 7.9 GB at its peak. The panel's backlight stays at 0 behind the
closed lid (`/etc/udev/rules.d/81-backlight-no-clamp.rules` lets systemd
restore 0).

## Installers

The owner asked on 06.10.2026 for installers like other desktop apps have.
They stand **beside** the archives, never instead of them: the updater only
ever downloads `baylee-client-<version>-<target>.{zip,tar.gz}`, checks its
`.sig` and the signed root folder's name (§"Desktop launcher and
recovery"), and an installed client updates itself from there. So the
installers get no `.sig`; each has a `.sha256` beside it, and the `notes`
job writes a table of them into the release notes
(`baylee-tools release installer-sums`, which also refuses a release missing one).

| Target | Installer | Built with |
| --- | --- | --- |
| aarch64 macOS | `Baylee-<version>-aarch64.dmg` | native `hdiutil` + Rust Finder metadata |
| x86_64 / aarch64 Windows | `Baylee-Setup-<version>-{x64,arm64}.exe` | Inno Setup 7.1.0 |
| x86_64 / aarch64 Linux | `Baylee-<version>-{x86_64,aarch64}.AppImage` | appimagetool 1.9.1, type2 runtime 20251108 |
| x86_64 / aarch64 Linux | `baylee_<version>_{amd64,arm64}.deb` | the runner's `dpkg-deb` |

In `client-packages.yml`, after `cargo tools package client`,
`cargo tools installers tools` checks the macOS system tools or fetches the
Windows/Linux tools (each download pinned by version and SHA-256), `cargo tools package installers` wraps the staged tree, and
`cargo tools release check-installers --install` installs each one on the
throwaway runner, checks it and removes it again: the dmg's app is copied to
`/Applications` and started from there until it logs `assets from
/Applications/Baylee.app/…` (60 seconds). The log is read once more after the
limit, so a runner that stalls past it does not fail a client that logged
the line, and the launcher's whole process group is killed afterwards, so the
client never outlives the check. The setup installs for the runner's user and
uninstalls; the `.deb` goes in with `apt`, which proves its dependencies
resolve. Without `--install` the check only mounts, extracts and lists,
which also works on a Mac. The pictures (dmg background, `.ico`, Linux icon)
are our own, drawn by `baylee-tools installers art` from the brand icon
and Alegreya Sans, and committed.

The app icon is one rounded square (quarter-superellipse corners,
transparent outside) at every size, all written by that script: the
bundle's `baylee.icns` on Apple's 824/1024 grid, the Windows `.ico`
(16–256 px), the Linux hicolor PNGs (16–512 px) and the 128 px window icon.
Where each platform finds it:

- **macOS**: `CFBundleIconFile` in the bundle; a `cargo run` client sets the
  same `.icns` on the Dock itself (`app_icon.rs`).
- **Windows**: both executables carry the `.ico` as resource 1, embedded by
  `build.rs` of `baylee-client` and `baylee-update` through `winresource`
  and the SDK's `rc.exe` (a build-dependency on a Windows host only; a
  cross-build from elsewhere warns and carries none). That is Explorer's,
  the taskbar's and the title bar's icon: the running client loads it for
  its window (`window_icon.rs`) and claims the AppUserModelID
  `AceVik.Baylee`, which the setup also writes on its shortcuts, so the
  window joins a pinned Baylee button rather than opening a second one
  whose pin would bypass the launcher. The launcher starts the client with
  `CREATE_NO_WINDOW`, so no console window opens beside it. The setup, its
  uninstaller, the shortcuts and Settings → Apps use the `.ico` file.
  `cargo tools release check-installers` reads both executables' resource tables
  (`baylee-tools release pe-icon`) before it installs anything.
- **Linux**: `baylee.desktop` (`Icon=baylee`, `StartupWMClass=baylee`) and
  the hicolor sizes in the `.deb` and inside the AppImage (plus its
  `.DirIcon`). The window's Wayland `app_id` and X11 `WM_CLASS` are
  `baylee`, which is how a dock pairs it with the entry; on X11 the window
  also sets the icon itself. An AppImage shows in a menu or dock only once
  something integrates it (appimaged, AppImageLauncher, Gear Lever).

What each installer does, and whether the client then updates itself
(`launch::placement` decides, by trying to create a file beside the
original package, or beside the AppImage file):

- **dmg**: the classic window, Baylee.app and a link to `/Applications`. The
  app keeps the ad hoc signature `cargo tools package client` gave it; a copy dragged to
  `/Applications` is writable for an administrator account (the default),
  so it updates itself. Started straight from a downloaded image, macOS
  translocates it and it still updates into its per-user state, keyed by
  `/Volumes/…/Baylee.app`; an image without quarantine is read-only, so it
  only links and offers the move to Applications.
- **Setup**: per user, `%LOCALAPPDATA%\Programs\Baylee`, no administrator
  rights and no UAC prompt, a Start-menu entry, an optional desktop icon and
  an uninstall entry under HKCU (Settings → Apps). The folder is the
  player's, so it updates itself. The uninstaller leaves
  `%LOCALAPPDATA%\baylee` (downloaded updates and the card-image cache,
  shared by every installation of this user).
- **.deb**: the tree in `/opt/baylee`, `/usr/bin/baylee`, a `.desktop` entry
  and icon. `/opt/baylee` is root's, so the client only says a release is
  out and links to it; the player installs the new `.deb`. Version
  `0.1.0-beta.5` becomes `0.1.0~beta.5`, which dpkg sorts before `0.1.0`.
- **AppImage**: the same tree in one file, using the system's libraries
  exactly as the tarball does (nothing is bundled; its README lists them).
  The image is mounted read-only at a fresh `/tmp/.mount_…` each start, so
  the launcher keys its state on the image file (`$APPIMAGE`, believed only
  with `$APPDIR` around the launcher; `launch::appimage_of`): one state
  folder per image, and where the image's folder is writable (`~/Apps`,
  say) it updates itself into that state like the other packages. The
  image file is never rewritten (only the archive is signed). It carries no
  zsync update information: the client's updater is the update path.

Installing a newer package by hand over the original (or replacing an
unpacked archive in place) wins over an older downloaded generation: the
launcher starts the original whenever its own version is at least that of
`current.json` (`launch::chosen`).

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

**What an installed Intel client sees.** It cannot be changed any more. Its
check finds the new release but no archive for its target, so it downloads
nothing and reports no error: the card in the lobby's corner says
that 0.4.4 is available and cannot be installed automatically, and links
to the release page
(`release::newest` with no files, `Manual::NoArchive`;
`an_intel_mac_is_shown_the_release_and_never_the_apple_silicon_archive`).
The one sentence of ours it can still show is in the release notes, which
the same card folds out under "What's new", so the notes of every release
begin by saying that Intel Macs are no longer supported (`release.yml`,
`notes`; a test holds the line). Keep it there while 0.4.3 clients are
about. It goes on playing online until a server asks for a newer protocol;
then it is told, wrongly for it, that the client updates itself.

**What signing would add.** macOS: an Apple Developer Program membership
("The Apple Developer Program is 99 USD per membership year",
developer.apple.com/programs/enroll, read 06.10.2026) buys a Developer ID
certificate; signing the app and the dmg with it and notarising both lets
Gatekeeper open the app without the trip to Privacy & Security. Windows: an
Authenticode certificate from a certificate authority or Microsoft's
Artifact Signing service (an Azure subscription; its price page names none
we could read) signs the setup and the executables; SmartScreen still warns
until the signature has earned reputation. Both are the owner's call, and
neither changes the update signature, which stays our own Ed25519 key.

## Signing

The client installs updates by itself (#326, `docs/client.md` §"Updating"),
and only an archive whose Ed25519 signature verifies against a key compiled
into it (`crates/baylee-update/src/sign.rs`, `TRUSTED_KEYS`). So every
archive gets a `<archive>.sig` (base64 of the 64-byte signature) before it is
published. The `.sha256` beside it only catches a broken download; anyone who
can replace an archive can replace its checksum.

In `release.yml` the `signer` job builds `baylee-update-sign` with no secret
in reach, and the `sign` job downloads it with the promoted archives and runs
`baylee-update-sign release`, which signs them with the seed in the secret
`BAYLEE_UPDATE_SIGNING_KEY` and then verifies each signature against the
compiled keys. `sign` checks nothing out and compiles nothing, so no build
script runs beside the seed, and it alone enters the environment `release`,
which admits a `v*` tag and `main` (29.10.2026); the secret belongs there, not
at repository level, where every workflow on every branch could read it.

The signer it runs is the file `signer` built: that job names the program's
SHA-256 as an output, and `sign` checks the file it downloaded against it
in the step before the one that reads the seed. Every job that runs a program
of ours beside a key or a token that writes does the same: `server-sign`
here, `sign` in `android.yml` and in `media.yml`, and `client-profile` in
`ci.yml`. `crates/baylee-ops/tests/signing_jobs.rs` holds each of them, and
fails when a new such job does not.

It signs only the packages of one version and commit. The workflow names
both (`--version`, `--commit`), and before anything else `release` reads each
archive's manifest: it must name this repository, the version, the commit and
the SHA-256 of the archive and of each installer beside it. On a tag the
version must be the tag's, and a desktop package one built in `dist`. An
archive without a manifest, or with a name no package of that version has,
stops the job. What `sign`, `notes` and `publish` take is every
artifact named `client-*`: the packages, their compatibility archives and the
client's profiles. Whatever else a row hands on has a name of another kind.
The compatibility archives and the Android package bring
manifests of their own (`<target>-v2.manifest.json`,
`android-arm64-test.manifest.json`), which `legacy-archives` and
`android-assets` write from the package they checked. A dry run checks them
too, also without the secret. No manifest is published.

The
release notes are written in `notes`, which compiles `cargo tools` without
the write token; `publish` only uploads, and only the files `notes` listed.
A secret that is not the client's key therefore fails the release, not every
player's updater. On a tag, a missing secret fails the job and nothing is
published; `notes` also refuses an archive without its `.sig`. A dry run from
`main` without the secret warns in `sign` and stops at `notes`, which needs the
signatures; one dispatched from another branch is refused before anything is
built. Only the build step sets `BAYLEE_RELEASE_BUILD=1`, which is what lets a
client replace itself; a build made anywhere else only checks and links.

The Android package has a second signature inside it, by a key of its own in
the environment `mobile-release`, which `android.yml` uses before it signs
the file like every archive
([where that key is](mobile.md#where-the-android-key-is)).

`crates/baylee-update/tests/sign_script.rs` runs `release` against a test key,
on what the workflow's own pattern takes too, and holds its wiring;
`signing_jobs.rs` holds every artifact a job takes to one it waits for; `cargo
run -p baylee-update --bin baylee-update-sign -- verify <archive>` checks a
published archive by hand.

### The key, once

The owner does this once, on their own machine:

1. `cargo run -p xtask -- update-key` writes a new seed to
   `~/.config/baylee-release/update-signing.key` (mode `0600`, never
   overwritten) and prints the public key. The seed of 27.09.2026 is there
   already, and its public key is the one in `TRUSTED_KEYS`.
2. Store the file's content as the secret of the `release` environment:
   `gh secret set BAYLEE_UPDATE_SIGNING_KEY --env release < ~/.config/baylee-release/update-signing.key`.
   Not at repository level: there every workflow on every branch could read
   it, and a repository secret of the same name would go on being read by
   nothing once the environment has one, so a rotation written there changes
   nothing.
3. Back the file up somewhere offline (a password manager, an encrypted
   stick). Lost, no client that has only this key can be updated
   automatically again; its players have to download the next release by
   hand once.

The seed never enters the repository, a log or an issue.

### Rotating the key

1. Make a new key with `update-key --out <path>` and **append** its public
   key to `TRUSTED_KEYS`; keep the old one.
2. Release that build signed with the **old** key, so every installed client
   takes it.
3. Once players have had time to update, switch the secret to the new seed
   and release; a later release may drop the old key from the list.

A key that leaked is removed from the list at once instead, and players on
older builds update by hand once.

## The server package

The owner decided on 16.12.2026 that from 0.4.2 the production server may
deploy server programs the release pipeline built and signed, instead of
building every tag itself. For 0.4.1 that build took the server from 17:46
to 19:50 (the programs and the three profiled engines) and on to 20:29 (the
browser client), on the machine that hosts the games meanwhile. The
server's side, and how to switch it on or back, is `docs/deploy-hooks.md`
§"Release packages".

**What is published**, while `SERVER_PACKAGES` in `release.yml` is `on` (it is
`off` until the server key is set up, §"The server key, once"): a
pre-release of its own, tagged `server/<tag>` at the release's commit,
never "latest", with three assets:

- `baylee-server-<version>-x86_64-unknown-linux-gnu.tar.gz`: the nineteen
  programs the server installs (`baylee_ops::package::PROGRAMS`: gateway,
  catalog, agent, the three engine variants, seat bridge and agent, feedback,
  the deploy commands and the hooks' dispatcher, the Tower's two and
  Adventure's three) as plain files at mode 0755, and two static trees
  (`package::TREES`) as plain files at 0644 under their names: `play/`, the
  browser client trunk builds, and `feedback-web/`, the feedback service's
  web UI; dated 1970;
- `….manifest.json`: kind and schema, repository, tag, version, commit,
  target, the glibc the programs need at most (2.35), the workflow run,
  `rustc -vV`, the archive's and every program's and tree file's SHA-256 and
  size, and each engine variant's merged profile by SHA-256 and size (the
  profiles' identities; the profiles themselves are not published);
- `….manifest.json.sig`: an Ed25519 signature over the manifest's exact
  bytes, in the client `.sig`'s format.

**A release of its own**, so the server can take the package while the
client rows still build, and no player is shown a half-filled release. Its
tag is neither a version nor one plain segment: the client's updater reads
a tag as a version or skips it (`a_server_package_release_is_never_offered`
in baylee-update pins that), and Central's download page and changelog
(`crates/central-web-server/src/fetch.rs`, `pick` and `notes`) take only a
tag of letters, digits and `.-+_`, below `…/releases/tag/` in one segment,
and only assets with a client's name. The server releases do take places in
the lists those read (the updater's ten, Central's twelve):
`engine-prepare`'s search for a reusable engine skips them and looks at 24.
The deploy never takes `server/…` for a release tag (`git ls-remote` matches
`v*` against the tail after any `/`).

**How it is built** (`ci.yml`'s `server-build`, at the version commit since
0.4.2, beside the client rows and needing none of them; owner, 17.12.2026: a
tag only checks, signs and publishes the package). `baylee-server-package` (crate baylee-ops) runs the code
`baylee-deploy stage` runs on the server (`deploy/build.rs`), so the two
cannot drift, split in five parts on five machines at once:

- `programs`: one `cargo build --release --locked` of the server's packages
  and the Tower's, then Adventure's programs in a cargo run of their own;
- `engine-standard`, `engine-standard-loops`, `engine-tower`: one variant
  each, trained, built and proven from its own profile of the commit
  (§"Profile-guided builds"). On the server too each variant is cargo runs
  and target directories of its own, so building them apart changes nothing
  of them;
- `trees`: the browser client (`trunk build … --public-url /play/`, trunk
  0.22.3) and the feedback UI (`npm ci`, `npm run build`, node 26). Since 0.4.4
  the browser client is a supported product: a compiler warning fails the part
  (`CARGO_BUILD_WARNINGS=deny`, since `RUSTFLAGS` would replace the target's
  own flags and with them wasm SIMD), so does a build over its size budget
  (`baylee_ops::webclient`), and `server-package` starts it in headless Chrome
  (`cargo tools web smoke`) before it packs anything. Its first picture is
  drawn in software there, which says that it runs and not how fast.

No `RUSTFLAGS`, no target CPU, as on the server. Each part refuses a
checkout that is not the commit with nothing tracked changed, so every
program's build stamp names the commit, built clean (which a deploy checks
on the new gateway's `/info`); `programs` also checks that the gateway's
stamp names it. `server-package` then checks the glibc floor of every
program (`cargo tools release glibc-floor 2.35`), packs the parts (each
program, profile and tree once, all of this commit, all built by one
compiler) and puts the package through a deploy's whole check with a key
made for the moment (`selftest`), against the tag the version names
(`v<version>`). A dispatch of `ci` with `release` does all of this and stops
there. On the tag, `release.yml`'s `server-package` proves the version
commit's run first (`release verify-run --server`: a successful main push
of this repository at the tagged commit, every release job green, each
`server-build (<part>)` and `server-package` passed on GitHub's runners or,
for the parts, the laptop's 22.04 container), takes its package and packer and
puts the package through the same check against the tag itself before
`server-sign` sees it: the manifest must name this tag, version and
commit, and `run` names the CI run that built it. In the version commit's
run no client job needs the server's, and one failed part cancels the
others (`fail-fast`) rather than leaving them hours on the laptop's one jammy
runner ahead of the Linux client row. Its failure fails the run, and
`release verify-run` passes over exactly that for the client release:
a run that failed, in which every job that neither passed nor was skipped
is a server package's, still serves the tag's clients, whose jobs are each
required by name. The tag's `--server` check wants every server job passed.
`baylee-server-package build` does the five parts one after the
other on one machine.

**Where, and the glibc.** The newest glibc a program needs is set by the
machine that links it. The production server runs Ubuntu 26.04 with glibc
2.43. A build on 26.04 (the laptop itself) may need up to 2.43: it would run there
today, but would tie the server to never being older than the build machine.
Ubuntu 22.04 gives 2.35, which every newer glibc runs. The parts build on
GitHub's `ubuntu-22.04` by default: a fresh VM for each, 4 cores and 16 GB,
truly beside the client rows, and nothing an earlier job left behind (which
matters now that production runs what they build). Their preinstalled SDKs
are removed first for disk. While `SERVER_RELEASE_RUNNER` is `self-hosted`
they build in the laptop's 22.04 container (label `baylee-acenb-jammy`) instead;
it has one runner (`acenb-jammy`, 16.12.2026), which then takes the five
parts and the Linux client row one after the other. The programs link
`libsecret-1` and GLib dynamically, so the server keeps their runtime
libraries.

What it costs, estimated (no run of it yet; the first dry run measures it
with `cargo tools release timings`): netcup's 0.4.1 stage spent 2 h 04 min
on a server build warm from the release before and nine cold engine builds
(three per variant), on twelve vCPUs shared with the games, then 39 min on
the browser client. On one 4-core runner the same work, all of it cold,
comes to about 6 to 7 h, past a hosted job's 6 h limit; the single jammy
runner, at 6 threads of a laptop that also runs the AI players, is no
faster and would hold the Linux client row (58 min in 0.4.1) behind it. In
parts, the longest is an engine variant's three cold builds or the cold
server build, estimated 1.5 to 2 h each; the pack and the signature add
minutes. Disk: one variant's three target directories, or the server's, fit
the hosted runner's space once its SDKs are gone; memory: the thin-LTO links
of the gateway and the engine server, a few GB each, within 16 GB. A second
jammy runner would share the same 6 threads and 10 GB slice, so it is no
help unless the slice grows.

**A key of its own.** The package is not signed with the client's update key:

- that key is compiled into every installed client; a second job reading it
  widens where it can leak, and replacing it takes a release cycle and
  players who update. The server's public key is pinned in one root-owned
  file and replaced in minutes;
- one key over two kinds of file would make a server archive a validly
  signed `.tar.gz` in the updater's eyes, and a client archive one in the
  deploy's. Two keys make that question moot;
- `release` admits `main` too, so that a dry run signs client archives. The
  server key lives in its own environment `server-release`, which admits
  `v*` tags only: no branch and no dispatch can make a package a server
  takes.

`server-sign` runs on GitHub's image, checks nothing out and compiles
nothing (the signer is built in `signer`, where no secret is). It checks the
package against the tag and `GITHUB_SHA` first (the manifest's fields, the
archive's digest, every file unpacked and hashed), then signs the manifest
with `BAYLEE_SERVER_SIGNING_KEY` and holds the signature to the public keys
in `scripts/server/server-release-keys`, which the signer is compiled with:
a secret without the seed of every listed key fails the server package, not
every deploy. The seed is read from the environment, never printed and never
written to disk. `crates/baylee-ops/tests/release_workflow.rs` holds this
wiring.

**Publishing.** `publish-server` runs as soon as `server-sign` has and the live
Central is new enough (§"Central first"), whatever
the client rows are doing, and creates `server/<tag>` with the three files
(`gh release create` uploads to a draft and then publishes it whole); a
re-run takes the manifest away first and puts it back last, so a
deploy that finds the manifest finds the others. The client release does not
wait for it, and a server package that failed holds no client back: the
server then waits for it, or builds the tag itself by hand.

**When the server goes live.** In 0.4.1 the server began to drain at 20:29,
2 h 43 min after the tag, and the client release was published at 21:11,
3 h 25 min after it (its Apple Silicon row compiled until 20:45). With the package published after
the client release, the server would have waited for that. Built at the
version commit and published apart, the package is out once `version`,
the tag's check and the signature are done, estimated 8 to 10 minutes
after the tag (the check compiles `cargo tools` as a row's promotion does),
and the server then stages without building anything beside the games and
drains them. That needed the owner's setup (§"The server key, once",
done 17.12.2026 for 0.4.2) and `SERVER_PACKAGES` on in both workflows; the
server itself takes packages only once set to `BAYLEE_DEPLOY_FROM=release`
(`docs/deploy-hooks.md` §"Release packages"), and until then builds the tag
itself, 2 h 43 min to the drain in 0.4.1.
`baylee-deploy stage <tag> --from-source` stays the way to go without it.

### The joint test

`cargo dev joint` (Linux with Docker) tries the self-updating gateway with the
real programs. It builds the server's programs twice from `HEAD`, as
`0.5.5-t1` and `0.5.5-t2`, signs the packages with a key made for the run,
serves them on loopback and runs the gateway's ignored `e2e_joint::` tests,
each with a database and a folder of its own: first start, an update under a
running casual table, refused packages, a version that does not come up, the
update switch, the supervisor killed during a switch, and root in a container.
`--work <dir>` keeps the builds (keep the path short, a socket lies under it);
a word as argument runs only the scenarios whose name holds it. A failed
scenario leaves its folder under `<dir>/r` with the gateway's log. It starts a
gateway with its test-only variables (`BAYLEE_TEST_PACKAGES`), which only a
build with `test-packages` reads. The waits of hours it shortens with
`BAYLEE_TEST_PACE`. The compose file and the image are not covered.

`cargo dev central integration --across` is the ranked part, against a real
Central and its PostgreSQL: two players at home on different gateways, the
match on two further ones, a standby and a leader killed, Central away, a
player dropping while the leader restarts, a move made while the standby is
down, and a host of the release before (`BAYLEE_E2E_OLD` names its programs,
its loop-rules engine among them). `--goes-on` holds the cases of a host that
does not come back or keeps a match waiting, `--more` those of two hosts that
vote differently, of Central's own gateway going on alone and second runs.
Both need a Central that lets one host carry on, newer than the one this
workspace pins: against the pinned one they fail. These joint sets run three
cases beside each other, each with a database of its own. A `--next` folder for
the other ranked scenarios needs the loop-rules engine as
`baylee-engine-server`.

### Who else takes it

Since 0.5.5 a gateway started with nothing but a database (crate
`baylee-companions`) takes this same package: its agent and engines come from
the package of its own version, and it installs a newer one as soon as the
plain release `v<version>` is published, on machines we do not know. What
that asks of every release from now on:

- **The manifest stays readable for older gateways.** They refuse another
  `kind` or `schema`, an unknown field, and a package without `baylee-gateway`,
  `baylee-agent`, `baylee-engine-server` and `baylee-engine-standard-loops`.
  A change to any of these reaches nobody who runs an older gateway: they stop
  being updated, and say why in their log.
- **`baylee-gateway schema`, `--metadata` of the agent and the engines, and the
  lines between supervisor and gateway** (`baylee_companions::wire`) keep their
  meaning; a field may be added, none renamed or removed. The old supervisor
  asks and starts the new programs.
- **A migration says which release can still read what it leaves behind**
  (`readable_by`, the full version, `0.5.5-beta.o1`; a pre-release sorts below
  its number). Where the installed release cannot, nothing is installed by
  itself: the administrator is asked for a backup and a yes.
- **A release that turns out bad** is followed by a higher version; taking the
  GitHub release back stops those who have not installed it yet. A new one is
  on trial on each machine until it has run four hours and carried a game, or
  a day. If its first start ends, if two in a row are cut off, or if it dies
  three times within a day after it was up, the release before it runs again,
  the bad one is never tried again there, and the page and the log say why.
  An agent or engines that end by themselves three times within ten minutes
  count as one such end. What is not its fault counts against nobody: a
  database that is not to be had (exit code 69), an order to stop, a closed
  terminal, a machine that was restarted or switched off meanwhile (the
  record names the boot), a second start beside it, and a full disk. Three
  starts that went down with the machine and not in order count as one end,
  since a release may be what takes the machine down. After a release with no
  way back there is nothing to go back to, so it has no trial.
- **One gateway a state directory.** The operator's program holds `.alone`
  there, and a second start says so in one sentence and ends. `.at-work` is
  held by the supervisor and the gateway it started until the last game is
  stored, and nothing else is started before both are gone. A release on trial
  holds `.came-up` from when it has come up, so whoever judges it knows even
  where the disk is full. The system lets go of all three when their holder
  ends, however that is.
- **Every release brings its own supervisor** (`launch.rs`), so a fault in the
  updater can be mended by an update. The program the operator starts stays
  their first process and starts the newest proven release's `baylee-gateway`
  as the supervisor, watches it and judges it; it hands over to nothing older
  than itself. `BAYLEE_LAUNCHED`, `BAYLEE_LAUNCHER_KEYS` (the public keys it
  knows), the three locks above, the pipe on standard input whose end is the
  order to stop, and the exit codes 77 (*start what the record names*) and 69
  are the contract between the two, and `install.json` is their record: a field
  may be added there, none renamed or removed. What an operator's first program
  does cannot be changed from here.
- **Every release also carries a signature that the oldest first program in the
  field knows.** That program checks what it starts with the keys it was built
  with, and nobody but its operator replaces it. The signature file holds a
  signature a line, and one known key is enough (§"Rotating the server key").
  A release without one is never installed there: the installed one goes on
  and is not restarted for it. Page and log say once that this release needs a
  newer program from the operator, but only where the installed release knows a
  key that signed it. Where it knows none either, the release may be anybody's:
  it is called not signed by Baylee, and nothing is asked of the operator. A
  signature that is missing, cannot be read or does not fit is called damaged.
  Either way the manifest and its signature are read again at every look, so
  files that are mended, or signed with one key more, are taken without a
  restart.
- **An update waits, but not for ever.** It waits for games a restart would end,
  for tables with a language model, for a replay being made and for a ranked
  match no other host plays. After two hours none of the first three is begun
  any more, after 24 hours it is installed all the same, and the tables it
  touches read so a quarter of an hour before. Nobody loses by that end: a
  Daily or Weekly attempt becomes void after two minutes
  (`docs/challenges.md`), and a Tower run is taken up again from its kept
  record, or waits in quarantine where the new release cannot play it, and no
  life is spent (`docs/tower.md`).

**What the notes of 0.5.5 have to tell whoever runs a gateway.** Take it from
here into the release's notes:

- A gateway that is not linked to Baylee Central lets guests in by default from
  this version on, until it is linked or somebody chooses otherwise.
  `BAYLEE_AUTH_MODE=central` keeps the door as it was.
- Started with nothing but a database, it brings its agent, its engines and its
  card table itself and installs newer releases by itself. A gateway with
  `BAYLEE_AGENT_TOKEN` or `BAYLEE_ENGINE_URL` set stays as it was.

One key, held in GitHub's environment `server-release`, stands between a
download and every such machine: it protects against a forged, swapped, cut or
older package, from whoever controls the network, a mirror or the release's
files. It does not protect against somebody who controls the repository's
tags and workflows or that environment, since GitHub then signs for them.

**The gateway image.** `release.yml`'s `server-image` puts the same signed
programs on a Debian (`deploy/gateway/Dockerfile`, its base pinned by digest)
and pushes `ghcr.io/acevik/baylee-gateway:<version>` and `:latest`, on a tag
only and after `publish-server`; nothing waits for it. The package must be
made public once, by hand, in GitHub's package settings after the first push.
`deploy/gateway/compose.yaml` starts it with a PostgreSQL that has no TCP
port. The gateway in it installs newer releases into its state volume, so an
old image is only where a first start begins. The base's digest is raised by
hand for Debian's security fixes.

**Not built: other systems.** There is one package, for x86_64 Linux; elsewhere
a gateway starts what lies beside it and says so.

- *aarch64 Linux*: the target in the package's names and in what a gateway
  expects; the five build parts on `ubuntu-22.04-arm`; the engine profiles
  trained there; and the twin-engine digest test across both processors,
  before such a host may be paired for a ranked match.
- *Windows*: the programs' `.exe` names, build parts of its own, a state
  directory whose rights are checked by its own rules (`state.rs` refuses
  there today), the agent on loopback behind its token alone since there is
  no socket, and a decision about code signing.

### The server key, once

The owner does this once, on their own machine, before the first tag with
`SERVER_PACKAGES` on:

1. `cargo run -p baylee-ops --bin baylee-server-package -- key` writes a new
   seed to `~/.config/baylee-release/server-signing.key` (mode `0600`, never
   overwritten) and prints the public key.
2. The public key in front of `scripts/server/server-release-keys`, landed
   on `main` before the tag.
3. The environment `server-release`, made by hand first (Settings →
   Environments → New): deployment branches and tags *Selected*, one tag
   rule `v*`, no branch (not `main`). Only then
   `gh secret set BAYLEE_SERVER_SIGNING_KEY --env server-release < ~/.config/baylee-release/server-signing.key`:
   an environment that does not exist yet when a workflow first names it is
   made without any rule, and any branch could then use the key.
   A required reviewer there makes every signing wait for an approval; that
   holds the server package, not the clients.
4. On the server, the same public key in `/etc/baylee/server-release-keys`
   (`docs/deploy-hooks.md` §"Release packages").
5. The seed backed up offline. A lost seed is replaced, never recovered:
   rotate as below.
6. `SERVER_PACKAGES: 'on'` in `release.yml` and in `ci.yml` (a test holds
   the two together, and `cargo tools release preflight`'s), landed before
   the version commit, whose run then builds the package. It is `off` until
   then, so nothing of this runs: with it `on` and no secret or no listed
   key, a tag would still publish its clients, but fail in `server-sign`. A
   dispatch of `ci` from main with `release` builds, packs and self-tests the
   package without any key.

### Rotating the server key

Every key of the repository's list signs every release, a signature a line.
`sign` refuses a server package where the secret lacks the seed of a listed
key, and a seed whose key is not listed yet signs nothing. So a second key
comes into the secret first and into the list second, and no tag in between
fails.

**The form of `<manifest>.sig` is for good**, since first programs in the field
read it (`baylee_package::check_signature`, whose tests pin each rule):

- A line is `<signature> <public key>`, both in base64. The key of 17.12.2026
  alone signs without its name: the `baylee-deploy` of 0.5.4 reads one bare
  signature and nothing else. A line without a name is held to that key only.
- A name earns no trust. The line has to fit a pinned key, and one such line is
  enough, whatever stands beside it. So a line may always be added, in a form
  no old program can read too.
- A line that is longer than 133 bytes, has a third word or is not base64
  cannot be read, and only that line. No more than eight lines are read.
- Where no line fits a pinned key: if every line names another key and fits
  that one, the release is by an *unknown key*. Anything else is *damaged*.

1. A new key: `baylee-server-package key --out <new file>`; its seed backed up
   offline like the first.
2. The server runs the `baylee-deploy` of 0.5.5 or later (an earlier one reads
   one signature only), and its `/etc/baylee/server-release-keys` holds both
   public keys, one a line.
3. Both seeds into the secret, one a line. GitHub does not give a secret back,
   so the old seed comes from its backup:
   `cat <old file> <new file> | gh secret set BAYLEE_SERVER_SIGNING_KEY --env server-release`.
4. The new public key in front of `scripts/server/server-release-keys`; land
   it. From the next tag on both sign.
5. Once such a package has been deployed, the old line may go from the server's
   own file. **It stays in the repository's list, and its seed in the secret**,
   for as long as a gateway may be running whose first program knows the old
   key alone (§"Who else takes it"). Those operators cannot be reached from
   here, so that is as good as always.

A key leaves the list in two cases only. Either way its line goes from
`scripts/server/server-release-keys` and its seed from the secret in the same
step. The gateways whose first program knows no other key stay on their version
until their operators fetch a newer program, so put that into the release's
notes and wherever operators read. They ask for it themselves only where the
installed release already knows a key that still signs. One that knows none
cannot tell the new key from a stranger's, and says that what is published is
not signed by Baylee. A second key that is listed before it is needed is what
spares them that.

- **Lost**: the secret and the backup are both gone, or the secret has to be
  set anew and there is no backup. Make a new key, and list it instead of the
  old one.
- **Stolen**: the same, and at once, and the line leaves the server's own file
  first: from then on the server refuses every package that key signed. Until
  the new one is in place, deploy with
  `baylee-deploy stage <tag> --from-source`. Gateways in the field go on
  trusting a stolen key until their operators act. They take packages from this
  repository's releases alone, so whoever has the key needs the right to publish
  here as well: check the releases and who may write to the repository.

### What the server trusts now

Building every tag itself, the server trusted the tag (with
`release-signers`, the owner's signature on it), its own toolchain and the
crates `Cargo.lock` names. Taking a package, it trusts instead the machine
that built it (the laptop's container, or GitHub's image), GitHub Actions (its
artifact store and the signing job's image) and whoever can use
`BAYLEE_SERVER_SIGNING_KEY`. The signer checks that a package is what its
manifest says, not how each byte was compiled: a compromised build machine
can make bad programs that are then signed honestly. What bounds that: the
runners' job guard (main pushes, `v*` tags and dispatches only), a fresh
build directory for every job, signing only on GitHub's image in a tag-only
environment, and on the server the pinned key, the commit the manifest must
name and every digest. With `release-signers` set up, that commit comes from
a tag the owner signed, so a stolen server key alone cannot make the server
take anything but a signed tag's commit. The `server/v*` tags of the
packages' own releases fall outside the admin-only rule for `refs/tags/v*`:
anyone with write access could make, move or delete such a release. That
can hold a deploy back (a package that does not verify is refused, one that
is missing is waited for), never slip one in; extending the ruleset to
`refs/tags/server/*` is the owner's call, and the workflow's token then
needs leave to create them. Building here again is one line
(`BAYLEE_DEPLOY_FROM=source`) or one flag (`--from-source`); the server keeps
its build toolchain for it (§"What the server builds with").

## Desktop launcher and recovery

`cargo tools package client` requires the renderer, launcher, local engine and
seat bridge in its input directory. Main CI builds them in `package-check` and
a tag uses `dist`. On macOS all four live in `Baylee.app/Contents/MacOS`; `CFBundleExecutable`
names the launcher `baylee-client`. The runtime, local engine and seat bridge are
signed before the enclosing bundle. Automatic updates never alter this original
bundle, its resource seal, or the normal launch executable.

The launcher stores each user's state under `$XDG_STATE_HOME/baylee` (or
`$HOME/.local/state/baylee`) on Unix and `$LOCALAPPDATA/baylee` on Windows.
A hash of the canonical path of the original package isolates installations.
Under macOS App Translocation that is the bundle the player unpacked, as the
Security framework names it, not the randomised read-only mount it runs
from, so in-place and translocated starts share one state
(`launch::in_state_root_of`, `docs/client.md` §"Updating"). An AppImage,
mounted at a fresh `/tmp/.mount_…` each start, is keyed by its image file
(`$APPIMAGE`, believed only with `$APPDIR` around the launcher;
`launch::appimage_of`), and installs updates where that file's folder is
writable. The image file itself is never rewritten: updates are generations
in the state directory, as for every package, because only the archive is
signed.
Moving or renaming the original package starts a separate state directory.
The original client always remains in the package; downloaded complete
release trees live in `versions/<UUIDv7>` in the state directory.

The archive's **signed internal root name** must exactly equal the expected
`baylee-client-<version>-<target>` name. A valid signature for another release
or CPU architecture is insufficient. Checksums and release metadata alone
cannot establish that identity.

`activation.json` records intent before the staged tree moves. Files are
flushed, the whole tree is renamed into a new generation, and `current.json`
is atomically replaced to select it. The launcher starts the selected
generation unless its own package is at least as new (its compiled version
against `current.json`'s, `launch::chosen`): a newer package installed by hand
over the original then starts, and the session names the runtime it started.
The launcher resumes pending
activation before starting a client. If recovery cannot finish, it retains
its intent and payload and starts the previously selected client. The
original launch path is never part of the transaction. These guarantees
cover process termination; hardware/power-loss durability also depends on
the filesystem (directory flushes are best effort, unavailable via this
implementation on Windows).

**Two stages** (`baylee_update::bootstrap`; owner, 07.11.2026). The launcher in a
package is never replaced, so it does as little as it can: it reads
`current.json`, and when the generation selected there is newer than the
package (the rule of `launch::chosen`, which so comes first) it starts that
generation's copy of the same program and waits for it. That copy does the rest,
from recovery and locks to the session and the link door, so a fix to any of it
reaches a player with the update. The two stages are one binary, and
`BAYLEE_LAUNCH_PACKAGE` says which one runs: it carries the package's `Install`
and version, because the second stage runs from `versions/<id>` and would
otherwise key a state of its own and take its own version for the package's. It
stops there, and no runtime sees it. Arguments and stdin pass through untouched;
the handoff of "Restart to update" crosses on stdin and nowhere else.
`--help` and `--version` are the exception: the first stage asks the client that
would start, and writes nothing (`launch::ask`; `docs/client.md` §"What the client
can be started with").

The first stage holds no lock and leaves `activation.json` alone: `current.json`
is replaced atomically and only after the whole tree stands in `versions/<id>`,
so an activation cut short leaves it on the generation before, whose launcher
finishes the job. It starts nothing but `versions/<id>/` of its own state: the id
is a UUID by type, the launcher is resolved, and a link leading out of that folder
is refused. Every doubt (no pointer, an unreadable one, a version that does not
parse, a tree without a launcher, a failed start) falls to the package's own
logic at once.

A launcher that starts and then dies leaves nobody to say so, so each attempt is
written to `launch-attempts.json` first. A client joining a session that came
through the second stage clears it, and so does the second stage when it reaches
the lifetime lock and finds a client running, or when its client ends because it
does not know an argument. After two attempts that nothing
cleared, the package's own logic starts the client, for as long as that generation
stands; the next one gets two of its own. That is the way out "the original launch
path is never part of the transaction" keeps. A client the package's own logic
started clears nothing, or a failing launcher would get its attempts back.

Frozen for as long as such a package is installed, so frozen for good: the
variable and its record, the attempts file, and where a generation keeps its
launcher. A package from before the first stage goes on using its own logic, and
a player gets this by installing a new package by hand once.

The client in such a package is as old as its launcher, and it is what starts when
an update's launcher fails. From 0.5.1 on it refuses an argument it does not know.
So whatever a later release passes on a restart or with a link has to be one this
client takes (`docs/client.md` §"What the client can be started with"), or that
way out ends with 2 instead of a game.

The updater's target is fixed at compile time. Both historical x86 target
names can install the common v2 build (§"The fallback build").

Permanent OS file locks serialize mutations. An admission lock and shared
lifetime leases in both launcher and client prevent simultaneous launches,
including when a launcher is killed but its child remains alive. A session
token rejects a late child of a superseded launcher. Only while holding an
exclusive lifetime lease does the launcher prune old generations; it keeps
the selected generation and its predecessor. Cleanup failures are retried
at the next launch. The untouched original package is retained separately.
A read-only original installation still starts, including an already selected
payload, but its session disables automatic installation: updates would not
write that folder, but whoever can is the one to manage it. The session names
the folder and the error (`launch::Blocked`), and a macOS client offers to
move itself to `~/Applications`. A translocated macOS app is not read-only
in this sense (it is the player's own download) and installs updates. The
session's fields after `writable` are `#[serde(default)]`: the launcher in a
package is permanent, so a runtime must read a session from every
older launcher. A directly started runtime also cannot auto-install; use the
normal packaged launch path.

"Restart to update" (`baylee_update::relaunch`, `docs/client.md` §"Restarting
into an update") needs no launcher change: the runtime leaves its own
executable behind as a helper that waits for the old runtime (the end of
its stdin) and the old launcher (the lifetime lock) before it starts the
package's launcher, which an older launcher would otherwise refuse as a
second instance; the launcher hands its stdin to the runtime, as every
shipped one does.

**Links from the website** (`docs/client.md` §"Links from the website")
changed the launcher once, in the 30.10.2026 packages: a second launcher
whose arguments hold a `baylee:` link no longer refuses at the lifetime
lock (or the entry lock of a launcher still starting) but hands the link
to the running client's door (`baylee_update::link`) and ends. The door's
frame is frozen like the rest of the launcher's protocol. Every package
also claims the scheme (the bundle's `CFBundleURLTypes`, the setup's
`HKCU\Software\Classes\baylee`, the desktop entry's
`MimeType=x-scheme-handler/baylee;`), and `check-installers` checks each.
Neither arrives through an update: a player gets links by installing a
new package by hand once. On macOS a downloaded generation is a whole
`Baylee.app` with the same `Info.plist`; LaunchServices registers it when
it runs. A spike on 30.10.2026 found the original bundle preferred when
both claim the scheme; an original from before that date claims none, so
until it is replaced a link may start the generation's launcher, which
then keeps a state directory of its own.

The old rename journal code remains for explicit legacy recovery. Rollback
has a persisted direction and progress; failed reverse renames retain the
journal and required files, and neither staging nor a new legacy transaction
may erase an outstanding recovery. It is no longer the native installation
path. Packages predating the launcher must be replaced manually once; a
change to the first stage likewise requires a new manual package; the second stage
comes with each update.

Focused regressions: `cargo test -p baylee-update --all-targets` includes
actual launcher/runtime subprocesses, both stages, killed activation processes,
concurrent activation and startup, an orphaned runtime, read-only Unix
installations, bounded cleanup, signed version/architecture replay, and
retryable legacy rollback. Run this on each desktop OS. Before release,
additionally smoke-test the real packaged Bevy app via Finder/Explorer/the
normal Linux entry, since a test runtime cannot prove GUI activation,
platform security dialogs, or the macOS bundle's runtime behavior.

## Server deploys

The server deploys itself: a timer runs `baylee-deploy watch` every minute
(crate baylee-ops, run by `scripts/server/baylee-deploy.service` and `.timer`), stages the newest
`v*` tag the first time it sees one (built there, or with
`BAYLEE_DEPLOY_FROM=release` from the tag's signed server package,
§"The server package"), holds admission while the owner agent
keeps playing, and replaces the agent, engine and gateway only after no game
of this machine is running;
`BAYLEE_DEPLOY_HOST=user@host cargo dev deploy [--force]` does the same for a
commit by hand (the repository names no server; the host is the operator's).
`crates/baylee-ops/src/deploy/mod.rs` describes the two halves. With
`BAYLEE_DEPLOY_KEEP_GAMES=1` it replaces them while games run, as long as every
one is kept across the restart, and keeps the engine builds they play on
(`docs/deploy-hooks.md` §"Keeping games across a deploy"; off unless set). A server still
running the shell script from before 20.10.2026 takes its next deploy by hand
(`docs/dev-tools.md` §"Tests").

An operator can run local programs at three fixed points of that deploy
(`prepare`, `before-switch`, `after-switch`) to keep another service on the
same machine in lockstep, and can require release tags to be signed by a key
of their choosing: `docs/deploy-hooks.md` is the contract, including the
admission hold (`BAYLEE_ADMISSION_HOLD`) every graceful deploy requires,
the wider drain of every agent's games when hooks run, and the dispatcher's
exit codes. A missing or unverified hold leaves the owner running and the
release staged. `--force` explicitly skips the drain and may end games.
When upgrading an installation whose deployer still stops the owner during
staging, install the corrected ops commands before invoking a deploy, or
hold admission and drain manually first. An old running deployer cannot
acquire the corrected ordering merely by building the new release.

The reboot timer uses the same admission setting. It keeps the owner alive
through the drain, verifies a fresh held-admission health response before
rebooting, and releases only its own hold when the night window closes.
An existing hold from another operation is never adopted or removed.
It also waits while a backup runs. The backups are made by the separate
private `baylee-backup` service (repository `AceVik/baylee-backup`, its
`docs/backup.md`), whose every run holds `/run/baylee-backup/run.lock`;
`baylee-reboot` takes that lock before it holds admission and keeps it
until it has asked for the reboot (`BAYLEE_REBOOT_BACKUP_LOCK` moves the
path for the reboot's tests only). That service also brings a deploy hook,
`50-baylee-backup` (`docs/deploy-hooks.md`), that takes a `vor-deploy`
snapshot in `before-switch`: with it installed, a deploy does not switch
without one.

### When a release changes the page's site block

Baylee's own page is served by a block an operator installs, and the run that deploys a
release then holds the page to that release's block (`docs/central-login.md` §"Baylee's
own page"). So the block is installed while the release waits staged, before the switch.
See whether it changed with
`git diff <deployed>..<staged> -- scripts/server/play-app.caddy`, then as root, from the
staged release's checkout:

1. `install -m644 scripts/server/play-app.caddy /etc/caddy/sites/play-app.caddy`
2. `caddy validate --config /etc/caddy/Caddyfile`
3. `systemctl reload caddy`

An hourly check that falls between this and the switch still asks for the running
release's block: it fails that one run and says that the block is another release's. So
write a change to the block such that the page of the release before runs under it too.
The gateway's copy of the page has a block of its own (`play.caddy`), which the deployer
does not check: install that one in the same step.

### Orders from the game client

An administrator can start the gateway or its agent anew, and start a backup,
from the game client. A gateway that brings its own parts does the first two
by itself. On a server under systemd a small program does it, because the
gateway faces the internet and starts none: `baylee-orders`
(`crates/baylee-ops/src/orders.rs`), installed into `/usr/local/sbin` by every
deploy, as `baylee-reboot` is. It does nothing until its units are there:

```bash
cd /opt/baylee/src/scripts/server
sudo install -m644 baylee-orders.path baylee-orders.service \
  baylee-orders-state.timer baylee-orders-state.service /etc/systemd/system/
sudo install -m644 baylee-orders.conf /etc/tmpfiles.d/     # put the gateway's user for <user>
sudo systemd-tmpfiles --create /etc/tmpfiles.d/baylee-orders.conf
sudo systemctl daemon-reload
sudo systemctl enable --now baylee-orders.path baylee-orders-state.timer
```

Then `BAYLEE_HOST_ORDERS=/run/baylee-orders` and `BAYLEE_ADMIN_ORDERS=all` in
`gateway.env`, and the gateway's unit has to let it write to
`/run/baylee-orders/in`. To take it away again: `systemctl disable --now
baylee-orders.path baylee-orders-state.timer` and take `BAYLEE_HOST_ORDERS` out;
the page then says that nobody here does it.

The gateway writes one order into `/run/baylee-orders/in`, where only it can
write, and reads the answer in `/run/baylee-orders/out`, where only root can. An
order is one of three words. The helper checks it all again, since the gateway
may be what was taken over:

- it takes only a small regular file of the user whose directory it lies in,
  opened without following a link, and removes whatever else lies there;
- it makes at most six restarts and three backups an hour, counted in
  `/var/lib/baylee-orders`, which only root reads;
- it waits for nothing. While a deploy or a backup is at work it says no. It
  restarts by `baylee-reboot`'s rules: under an admission hold of its own, with
  no table waiting, and with no game running or every one kept
  (`BAYLEE_DEPLOY_KEEP_GAMES=1`, `docs/deploy-hooks.md`). To restart a busy
  gateway, an administrator plans a maintenance first;
- it stops the gateway before the agent, so that the games are stored before
  their engines go, and opens admission again when the gateway answers. Where it
  is cut off, `ExecStopPost=` does that.

A backup is a systemd service of the server's own, started as its timer starts
it. It is `baylee-backup.service`; another one is named by root in
`/etc/baylee/orders.env`, a file only root may write to:

```bash
BAYLEE_ORDERS_BACKUP_UNIT=baylee-backup-<name>.service   # letters a to z
```

No order can name one, and a name of another form starts nothing. Such a service
is `Type=oneshot`, runs `pg_dump` (or whatever makes the backup) and ends with an
error where that failed: how its last run ended is what the page shows. The
gateway cannot ask systemd, so `baylee-orders-state.timer` has the helper write it
down once a minute, in `/run/baylee-orders/out/backup.json`: whether there is such
a service, since when it runs, and when it last ended, ended well and how long it
took. It is remembered in `/var/lib/baylee-orders`, because systemd forgets it
when the machine restarts. Without such a service the page says so.

Updates are only shown: a release comes to a server by its
signed package and `baylee-deploy`.

### Clients between the gateway and their own update

The gateway may be live before the client's packages are published. Its
clients learn the new version as they connect again and look for theirs until
it is there, within a quarter of an hour for the first two hours and half an
hour after that (`docs/client.md` §"Updating"). So nothing has to be announced or
pressed, and the order stays free. A platform whose package joins the release
later (Android's) is waited for in the same way, for a day after the release.
A release that takes longer than a day is found by the hourly look.

### Where the gateway listens

The gateway binds `127.0.0.1:28766` unless `/etc/baylee/gateway.env` names
another address (`BAYLEE_BIND`, `docs/dev/environment.md`); before
11.11.2026 the default was every interface. Everything on the server that
dials it already uses loopback or the unix socket, so the server's
`gateway.env` needs no `BAYLEE_BIND`:

- Caddy proxies the public name to `127.0.0.1:28766`
  (`scripts/server/play.caddy`, `scripts/server/site.caddy`).
- The agent and its engines dial `BAYLEE_UNIX_SOCKET`
  (`/run/baylee/gateway.sock`); a seat agent's bridges dial
  `http://127.0.0.1:28766` (`scripts/server/baylee-seathost@.service`).
- `baylee-deploy` reads `/health` and `/info` at `http://127.0.0.1:28766`
  (`crates/baylee-ops/src/gateway.rs`), and the feedback service reaches the
  admin console on its own loopback port (`BAYLEE_ADMIN_BIND`).

A server where something else dials the gateway's TCP port from another
machine (an agent elsewhere without a proxy in between, for instance) sets
`BAYLEE_BIND=0.0.0.0`, or that one interface's address, in `gateway.env`
before the release that brings this default is deployed, and keeps the port
closed to everybody else in its firewall.

The gateway's unit starts it with no argument, as `baylee-feedback.service`
and `baylee-seathost@.service` start theirs: an argument it does not take
now stops it with exit status 2 and the usage, where it was once ignored, and
`--help` prints the usage and exits 0. Neither reads a setting or binds a
port.

### The house's search

From the release that brings it (12.11.2026), the engine server has the
house levels search at every table it hosts (`docs/house-ai.md` §"Foresight
at a host"). An operator needs to do nothing for it, and can bound it on the
agent's unit, whose environment every engine inherits
(`docs/dev/environment.md` §"Agent", §"Engine server"):

- **On by default, off with one line:** `BAYLEE_FORESIGHT=off` and every
  level answers as its heuristics do, as before this release.
- **Searches at once on the machine:** `BAYLEE_FORESIGHT_SEARCHES`, by
  default half the cores the agent may use, at least one. That is the most
  CPU the searches take together, however many tables play; a search that
  finds no slot free is not made and the level answers as before. The
  agent makes the slots' directory itself (in systemd's `RuntimeDirectory=`
  when the unit names one, which no timer sweeps; else in
  `XDG_RUNTIME_DIR` or `/tmp`) and removes it when it stops. Give the
  agent's unit `RuntimeDirectory=baylee-agent` (recommended). Should the
  directory be swept away anyway, the agent makes it again before the next
  engine, and an engine that finds none starts, logs a warning and plays
  without searching; one whose directory is not its user's own and `0700`
  refuses to start.
- **Games nobody plays any more** are played out by the heuristics, without
  search, within 5,000 house answers and 20 seconds, then closed with no
  winners (`nobody is left`); the house searches only while a person
  (an account, not a seat bridge) still plays.
- **The wall guard:** `BAYLEE_FORESIGHT_WALL_MS`, three seconds by default;
  a search past it is given up and logged as a warning (`a house search ran
  past the host's wall guard`). Warnings in numbers mean a host short of
  CPU: lower `BAYLEE_FORESIGHT_SEARCHES`.
- **A lighter search:** `BAYLEE_FORESIGHT_WORK` in percent of each level's
  bound. The levels then play weaker than they were measured.
- **What to read:** each game's end is one `info` line, `house searches`
  (asked, searched, replaced, refused, busy, walled, slowest_ms, most_work),
  with `RUST_LOG=info` as every server is run.

A value out of its range stops each engine at launch, so a typo shows as
games that do not start, never as a host bounded otherwise than meant. What
the defaults cost was measured on a sixteen-thread notebook and on two of its
cores standing in for a small VPS (§"What the house's search costs" of
`docs/house-ai.md`).

The profile-guided engine server (§"Profile-guided builds") still trains on
`engine_perf`'s games, which do not search: the search's own code is built
with the profile but without counts of its own.

### What the server builds with

The server builds each release itself, as the deploy user, in its checkout
(`baylee-deploy stage`), unless it takes the release's server package
(§"The server package"). Even then it keeps all of this, for
`--from-source`, and the runtime libraries the programs link. It needs:

- `rustup`. The checkout's `rust-toolchain.toml` pins the Rust version
  (`docs/dev/conventions.md` §"The Rust version"), and the first `cargo` in it
  downloads that version, so a release that raises it needs the network once and
  nothing by hand. If the build stops at "is not supported by the following
  packages" (22.10.2026), another toolchain was chosen over the file: run
  `rustup toolchain install` in the checkout.
- A C toolchain, `pkg-config` and the headers of `libsecret-1` (Debian and
  Ubuntu: `libsecret-1-dev`, which brings GLib's). `baylee-keyring` links
  libsecret on Linux, and the engine server, the seat bridge and the seat
  agent reach it through `baylee-client-core`. CI installs the same package
  in `.github/actions/linux-deps`, beside the client's audio, udev and
  Wayland headers, which the server does not need.
- The toolchain component `llvm-tools`, for the profile-guided engine server
  (§"Profile-guided builds"). `baylee-deploy stage` adds it itself with `rustup
  component add llvm-tools`, so the machine needs to reach the network for it once.
- For the browser client at `/play`: `trunk` (0.22.3) and the
  `wasm32-unknown-unknown` target. Without them, or when it does not build, the
  installed client stays, and after a protocol step that one is too old for the
  new gateway: it tells its players to load the page again, which brings the
  same page. Build it before players are back, or deploy the release's package,
  which always carries the matching one.
- For the feedback service's UI: `npm`. Without it the installed UI stays.

A build that fails shows its first error, and for the first two causes
one sentence on what to do.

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
