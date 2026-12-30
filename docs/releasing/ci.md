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

