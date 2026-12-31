# Testing account integration

[Documentation](../README.md) › [Central sign-in](../central-login.md)

**What this is.** Local checks for changes that involve Central and
Baylee. **For** developers running the isolated fixtures.

**In short.** Use synthetic accounts and loopback endpoints. Test the
schema and the sign-in flow, including a restart or revocation. Keep
local dependency overrides out of the committed manifests and lockfile.

## Development and rollout

A `dev-control` native build accepts `BAYLEE_CENTRAL_DEV_ENDPOINT`, restricted to
an explicit numeric-loopback HTTP origin. Invalid values fail closed. A legacy
sign-in there goes to that same development Central, when it has a legacy
store. Use synthetic accounts.
Without the explicit development override the compiled destination is live.
The [browser paths](browser.md) have separate origin checks.

The gateway bridge is opt-in through `BAYLEE_CENTRAL_CONFIG_FILE`. Its bounded
JSON has `endpoint` (`"live"` or a numeric-loopback development origin) and
`bridge` (a random 32-byte JSON array, shared with the Central operator). Store
it outside the repository, readable only by the service identity. Never put
the value in arguments, logs or client configuration. Unknown settings fail
startup. A registered gateway can also [link with a token](gateways.md#linking-a-gateway-with-a-token).
[Authentication mode](gateways.md#who-a-gateway-lets-in) controls guest access.

The official gateway links an imported account at its first admission.
For new accounts check the gateway registration policy before creating
a local projection. `BAYLEE_REGISTRATION=off` exempts administrators.
A moved account keeps its display name and tag at Central: the cutover's
export carried both, the name only when it kept `auth::valid_display_name`
(a name from before that rule, or from `gateway-store.json`, stayed behind,
and the account chooses one on the website), and the tag always; Central's
reservation keeps them (baylee-central `central:docs/accounts/native-login.md` §"Legacy
login"). At every Central sign-in here the gateway takes the name and tag the
account has at Central (`GatewayProfile`), as every gateway does, so a name
changed on the website arrives with the next one.
The official gateway is listed in Central's directory (`baylee.app/gateways`,
marked "Official") once Central's operator has listed it (baylee-central
`central:docs/operations.md` §"The official gateway"). Its bridge file then gains
`metadata` (`name`, `version`, `website`) beside `bridge`, for example
`"metadata": {"name": "Baylee", "version": "0", "website":
"https://gateway.baylee.app/"}`: the gateway sends `GatewayHeartbeat` with the
bridge credential every 30 seconds, Central updates the official entry and no
other, and the entry shows online. The website must lie on the bridge's
origin: its `origin` where the file names one, which live is one of the
official gateway's (`https://gateway.baylee.app`, or `https://baylee.acevik.de`
from before the move), and live without one on either of those, as Central
checks it. In development that is `origin`, which a bridge file with
`metadata` must then name. `version` is replaced with
the running binary's version. Without `metadata` the bridge sends no heartbeat
and the entry stays listed and offline.
Registered gateways instead use `endpoint`, canonical `origin`, `credential`,
`heartbeat` and `metadata` (`name`, `version`, `website`). Both credentials are
independent random 32-byte JSON arrays returned once by registration. Their
purpose is enforced centrally; `version` is replaced with the running binary's
version. Never combine `credential` or `heartbeat` with `bridge`: the official
legacy bridge alone may reserve/export/close old account migrations. The reusable Central SDK
offers registration, directory paging and versioned admin-list management; no
registration or admin-management UI is implied by these server APIs.
Bind every fixture to loopback. A development override must never direct
a real account to a test service.

Deploy in order: Central with persistent OPAQUE setup and PostgreSQL 18+; the
official gateway bridge and schema; synthetic end-to-end validation; the native
client. Do not release a mandatory Central login while its live endpoint is
unavailable; a gateway turns Central sign-in on for itself by its
configuration, so the official one turns it on only once the rest is ready. Production TLS/provisioning, account recovery/reset and the large
object migration gates remain required; the development listener is not a
production launch procedure.

## Database and integration checks

Tests: `cargo test -p baylee-account --all-features` covers actual loopback
transport boundaries, account schema and preference conflicts.
`cargo dev central db` owns an isolated PostgreSQL 18.7 container and
runs the entire database schema suite, including source isolation, snapshot races,
immutable linking, revocation, verifier retirement/backfill and source retention.
Repeat `--gateway-test <name>` to add targets from `GATEWAY_TESTS`,
for example `--gateway-test e2e_account --gateway-test e2e_admin`.
Each target must report executed tests. This mode reserves a
bounded 1 GiB PostgreSQL filesystem for repeated schema/WAL work and checkpoints
between targets. In every fixture container the WAL is held to a quarter of its
filesystem (`max_wal_size`, `min_wal_size` 32 MB), since PostgreSQL's 1 GB
default outgrew the tmpfs and stopped the server mid-scenario; a run that
fails anyway prints the server's own resource errors (`No space left on
device`, out of memory, a crash) beside the test's symptom. No production
database URL is inherited by either mode.
Use `--exercise-failure` to check cleanup of the owned process tree
and database. Follow the [client test rules](../dev/e2e.md) for visible runs.

`cargo dev central integration` additionally runs a real gateway and
Central against that isolated database: the state the cutover left (the
fixture writes its legacy accounts into Central's legacy store itself, since
the gateway's export tool is gone, and ends their password sessions), the
legacy sign-in at Central, the link fixed at the first
admission, the move held for Central's terms, session renewal, game-seat
revocation, fresh-device restore, preference reconciliation,
registered-gateway admission and the official gateway's heartbeat in bridge
mode; it provisions Central's `central_legacy` role beside the others. Its optional
`BAYLEE_CENTRAL_UI_READY` path exposes only synthetic fixture addresses for at
most 180 seconds, until the sibling `.stop` file is written. Never use it with
production configuration.

`cargo dev central integration --challenges-only` restricts the same owned
fixture to a fresh synthetic account and the Daily/Weekly generation, publication,
play, recovery and evaluation pipeline. The runner sets the test-process-only
`BAYLEE_CENTRAL_CHALLENGES_ONLY=1`; neither production server reads it. The default
integration mode still runs every existing scenario.

## Ranked fixtures

`cargo dev central integration --ranked-only` runs five scenarios of synthetic
Standard duels against separate PostgreSQL databases. One has a single verified
host. In another the single host goes away in the middle of the match and comes
back, and the match goes on at the same decision. In the third, two AI accounts
play each other on a single verified host, each through a ranked runner with a
house mind (`docs/llm-seat.md` §"The ranked runner"), and in the fourth such an
account fills a person's search; `--ai-players-only` runs these two alone. The
fifth uses independently operated gateways running actual `baylee-agent` and
`baylee-engine-server` processes. Run this check on a clean Git commit with
build stamping enabled so the agents advertise the same identifiable rules build.

Each player approves the named recipients and their published terms. The
replicated scenario commits a mulligan, restarts first one gateway and then the
other while the match goes on, kills its primary gateway, waits for the real
lease to expire and compares both players' recovered hands. A third verified
operator receives private replay data after both participants approve
it. On Linux the clients use two distinct loopback addresses so the test can
check which addresses Central and the serving gateway see on real sockets.
The first scenario and this one verify the original lobby sessions, player and
deck results, and public standings. The default integration run includes all
five.

`--next <folder>` updates those hosts instead of only restarting them: they come
back as the `baylee-gateway`, `baylee-agent` and `baylee-engine-server` in the
folder, a clean build of another commit, whose agent still has this build's
engine (the runner names the folder to the test process in
`BAYLEE_E2E_NEXT`). The hosts then offer the new build to Central while their matches go on
on the old one. It needs a Central that keeps a running match when its host's
build changes. To make the folder, build the three programs in a clone of this
repository with one more commit; two builds in one target folder overwrite each
other, so copy the first build's programs out before the second.

## Interactive demonstrations

For an explicitly requested interactive demo, set `BAYLEE_CENTRAL_DEMO=1`
with `--challenges-only`, an owned `BAYLEE_CENTRAL_UI_READY` path and
`BAYLEE_CENTRAL_UI_HOLD_SECS` (maximum 7200). This adds a real browser listener
sharing the same identity service/database, a previous-day practice task and
three synthetic accounts: `demo_player` (untouched), `fresh_player` (the fixture's
verified Daily/Weekly wins) and `demo_resume` (a reserved Weekly to continue).
They use the existing public fixture password and only the owned loopback gate.
The readiness file contains addresses/account names, never credentials. The
sibling `.stop` file stops the hold and triggers the fixture's usual cleanup.
`BAYLEE_CENTRAL_DEMO_WEB_ORIGIN` selects a numeric loopback browser origin;
`BAYLEE_CENTRAL_DEMO_NATIVE_PORT` optionally reserves a stable loopback port.
Neither setting is consumed by production binaries.

Run the native client with an isolated XDG profile and the returned Central/gate
endpoints, following the dev-control skill. A local website must proxy `/api/`
to the returned browser listener and serve a **separate demo-only** crypto module
built for that exact native development issuer. The committed browser module is
bound to production and deliberately cannot sign into a different issuer. Never
replace production assets, disable issuer verification or weaken cookie checks
for a demo. Own and stop the client, website and proxy together with the fixture;
leave them running only when the owner requested an interactive demonstration.

## Working with a sibling checkout

For coordinated local development of the sibling repositories, both database
scripts accept `--cargo-config target/central-patch.toml`, pointing to a Cargo
patch configuration for the sibling Central crates. This explicit mode permits
lockfile resolution of local paths; the default still uses `--locked` with the
pinned Git revision. Keep the patch file local and restore final dependency pins
before commit. For Clippy, pass the option after the subcommand:
`cargo clippy --config target/central-patch.toml ...`; Cargo's external Clippy
subcommand does not preserve this global option in the same way as built-in
`check`/`test`. Both test scripts own their temporary PostgreSQL fixture and
verify cleanup on success, failure and cancellation.

If the sibling changes exact dependency requirements, first resolve the local
graph with `cargo update --config target/central-patch.toml`. Also pass that
configuration to the outer Cargo alias, which builds `baylee-dev` before the
fixture starts: `cargo --config target/central-patch.toml dev central integration
--cargo-config target/central-patch.toml`. Alternatively, an already built
`target/tools/baylee-dev` can run the same fixture command directly. Restore the
committed lockfile after a temporary sibling test; final gates use the immutable
Git pins and no local patch configuration.

`cargo dev central client` exercises the actual native client against
that fixture. Its client reads `client-settings.json`: English, no feedback
address, no usage count, and one gateway only the device knows, which Central's
form keeps to itself. Assert admission from application state. Wait for
controls to accept input before acting. Verify that sign-out clears access
and the next sign-in restores the list. Close and check the owned processes
and containers even on failure. See the [harness](../dev/e2e.md).
