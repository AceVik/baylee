# Cutting a release

[Documentation](../README.md) › [Releasing](../releasing.md)

**What this is.** The checklist from version choice to publication.
**For** the release maintainer.

**In short.** Build once at the version commit. Preflight the successful
main push before creating a tag. Both publication jobs wait until
Central runs a revision that contains the one linked by Baylee.

## What a release is

The [release policy](../../crates/baylee-tools/src/release/policy.rs)
names five desktop targets. Linux and Windows ship on x86-64 and ARM64.
macOS ships on Apple Silicon. The x86-64 baseline is `x86-64-v2`.
The `dist` profile retains line tables so a crash can identify its source.

Each archive carries a launcher, runtime, local engine, seat bridge,
LAN program, assets, licences and instructions. See the [installers and signatures](desktop.md),
[server package](server.md) and [profile checks](profiles.md).

## The fallback build

Older fallback clients look for `-v2` both in the archive name and in
its signed root folder. Use `cargo tools release legacy-archives` on each
x86 row to make the extra archive and manifest. Sign both names as long
as clients from 0.2.5 can update directly. The binaries are identical.
After updating they ask for the plain target triple.

## Version numbers

Set `workspace.package.version`. `baylee-build` stamps that version,
the commit and the CI run into the binaries. During 0.x, raise the minor
version for incompatible wire or saved data changes. Raise the patch for
other releases. Keep the open beta suffix `-beta.o1` when raising the patch.

Check the ordering in `baylee_update::version`. Numeric prerelease parts
sort below alphanumeric parts, and text sorts lexically. At the same
base version, `o10` sorts below `o9` and `beta.1` below `beta.o1`. A
client never offers an update to a version it considers older.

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
desktop has costs the whole release run. `web keep` is the only check
that reaches the page's own halves of the records, the replays, the newer films
and the report's picture, and `web type` the only one that types by finger;
neither the gate nor CI runs them.

Run `cargo dev lan-network` on a Linux machine at the commit to be released. It
reaches a LAN party from other addresses, which neither the gate nor CI does
(`docs/play/lan-party.md` §"What the tests reach").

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
   Universes Beyond, `docs/legal/images.md` §3, and the site tests refuse
   data made without it), all in
   one commit (`chore(release): <version>`), and push it. The website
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
   trains in the run (`pgo (<target>)`, `docs/releasing.md` §"The client's profile"); every
   other target is trained by hand **at that commit** and uploaded
   (`cargo tools pgo client --publish`). The job `client-profile` waits in the draft
   `client-profiles` (at most 5 h 40 min; upload and re-run the failed
   jobs after that). Then the five rows build `dist`, the profiled ones from
   those profiles, on the runners a release builds on, and with
   `SERVER_PACKAGES` on, the server package is built and checked too. A later
   version commit cancels this run; an ordinary merge does not.
3. Check the source run. The normal requirement is a
   successful **push to this repository's main** CI run at that exact SHA in
   which every job of `REQUIRED_JOBS` (`baylee-tools release`) ran and
   passed, every leg of every package row passed on a runner its row may
   use, and the engine components, the profiles and each profiled row's
   record are there (`release verify-run --release --profiled`).
   The tag must match the workspace version. A green PR run is insufficient,
   and so is an ordinary main push, which builds no release
   packages. The [promotion policy](../../crates/baylee-tools/src/release/policy.rs)
   allows a client release when only server packaging failed. Server
   promotion still requires all server jobs. Run
   `cargo tools release preflight` from that commit: it makes the tag's
   check of the run (and, with the server switch on, of the server
   package's). The Android package is not among them: it comes later, in a
   release of its own ([its steps](../mobile.md#the-android-package-of-a-release)).
   A tag also triggers the live deploy watcher, so resolve
   any failures first.
4. Tag the checked commit three times and push the three tags together:

   ```text
   git tag -a v<version> -m "Baylee <version>" <commit>
   git tag server/v<version> "v<version>^{}"
   git tag android/v<version> "v<version>^{}"
   git push --atomic origin tag v<version> tag server/v<version> tag android/v<version>
   ```

   Each release is made on its own tag, and a job whose tag is missing or names
   another commit stops and says so: push it, then run that job again. Only
   `v<version>` starts a workflow. Push no fourth tag with them, because
   GitHub starts nothing for more than three at once.

   `v<version>` is an annotated tag. When the [Android agent](../mobile.md#optional-let-the-release-mac-do-it)
   is enabled, sign it with an allowed SSH key (`git tag -s` with
   `gpg.format=ssh`). Use the subject `chore(release): <version>` for the
   version commit so that both CI and the agent recognize it.

### A published release stays as it is

A release is made by one command with all its files: it uploads to a draft and
publishes that. From then on no step adds, replaces or removes a file, as
GitHub demands of an
[immutable release](https://docs.github.com/en/code-security/concepts/supply-chain-security/immutable-releases),
whose tag cannot move either. Whatever comes later has a release of its own: the
server package is `server/v<version>`, the Android package
`android/v<version>`, each on a tag the owner pushed with the version's. Both
are pre-releases that GitHub never calls the latest, and neither tag is a
version, so an updater for the desktop or a gateway passes them by.

A job that runs again compares its files with those that are out, and fails
when they differ. A fault in something published is answered by the next
version. Title and notes may still be corrected by hand. Do not delete a
release: the name of an immutable release's tag cannot be used again. The draft
`client-profiles` is never published, so its files may be replaced.

`crates/baylee-ops/tests/release_workflow.rs` holds the workflows to this.

### Central first

Baylee links one revision of Baylee Central (`central-api` and `central-client`
in the root `Cargo.toml`), and the live Central must have it before a gateway
or a client goes out that asks it something new. Central installs its own signed
releases (its `central:docs/operations.md`, "Updates from signed packages"); so when this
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
gateway is replaced (`docs/release/deploy-hooks.md`).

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
official gateway, `POST /client/reports`, `docs/feedback/gateway.md` §"To Baylee
Central instead"). Set `BAYLEE_REPORT_PUBLIC_URL` only once that gateway
answers the route: Central running with its reports migration, then the
gateway deployed with `BAYLEE_REPORTS_TO=central` and
`BAYLEE_DIRECT_REPORT_KEY`. A client built before that sends to an address
that answers `503`, and a shipped client keeps its address until the next
release.
