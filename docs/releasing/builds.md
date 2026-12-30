## Build reuse and caches

Use `cargo tools release timings AceVik/baylee RUN [ATTEMPT]` to compare
workflow attempts. It reports runner queue time separately from execution and
names the longest step for each job. With no attempt specified it reads the
latest attempt. Record the main CI and tag release runs independently for
each version, then measure gateway staging and the switch on the deploy host.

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

