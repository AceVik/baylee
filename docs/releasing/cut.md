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

