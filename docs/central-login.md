# Signing in through Baylee Central

[Documentation](README.md) › Accounts

**What this is.** Where an account signs in and what a gateway can learn.
**For** client and gateway developers and operators linking a gateway.

**In short.** A password goes only to Central. The client asks Central
for admission to one gateway. That gateway opens its own session and
checks it locally. A player can also choose to continue without an
account and use a gateway that allows guests.

See [sign-in and keys in pictures](overview/sign-in-and-keys.md).

The native account transport verifies TLS, refuses redirects, limits the
size of responses and discards remote diagnostics. Use the pinned SDK
for OPAQUE and authenticated encryption. Never forward a Central session
to a saved gateway. Only the admission for that gateway belongs there.

## Who a gateway lets in

Use [the gateway's mode and link](central-login/gateways.md#who-a-gateway-lets-in)
to interpret `GET /auth/config`. A gateway can link through a token or
an operator configuration. Never let a saved address supply a password
form. It cannot be trusted with account credentials.

The native client opens Central's form. Signing in restores the account's
gateways. *Continue without an account* clears the form and opens the
device's list. The client waits for that choice before querying the
device's gateways. Esc does not select guest play. A form opened for a
specific link or gateway can return to the list.

### Linking a gateway with a token

[Register an origin and apply its scoped token](central-login/gateways.md#linking-a-gateway-with-a-token).

### The official gateway's aliases

[Which addresses can share chat and which must stay distinct](central-login/gateways.md#the-official-gateways-aliases).

### Sessions

[Follow the Central token, gateway admission and local bearer](central-login/gateways.md#sessions).

[Sign in with a device](accounts/device-sign-in.md) and
[prove the password on the live session](central-login/device.md).

### When Central cannot answer

[Revocation and admission after a restart](central-login/gateways.md#when-central-cannot-answer).

### Account-bound game recovery

[Recover the seat for the admitted account](central-login/gateways.md#account-bound-game-recovery).

## Signing in from the website

[Pair an installed client](central-login/browser.md#signing-in-from-the-website).

### Signing in from a browser

[Use a gateway's own play page](central-login/browser.md#signing-in-from-a-browser).

### Baylee's own page

[Use the independent play origin](central-login/browser.md#baylees-own-page).

### The account in another program

[The boundary between account jobs and the game](central-login/browser.md#the-account-in-another-program).

### The account's worker in a page

[What survives a reload and what ends the session](central-login/browser.md#the-accounts-worker-in-a-page).

## Legacy migration

[Move an old gateway account](central-login/migration.md#legacy-migration).
Wait for explicit legacy discovery. A network failure cannot authorize
a different password flow.

### Cutover

Gateways no longer accept or export passwords. Before upgrading a
pre-cutover installation, check the [migration boundary](central-login/migration.md#cutover).
The [cutover record](history/legacy-cutover-2026-11-19.md) and
[deployment reviews](history/2026-12-30-central-migration.md) document the change.

### Settings and synchronization

[Restore preferences and reconcile changes](central-login/migration.md#settings-and-synchronization).

## Central's protocol

The native SDK sends `central_api::PROTOCOL_VERSION` in
`Baylee-Central-Protocol`. Central accepts the versions in
`PROTOCOL_VERSIONS`. The current caller uses 3. Version 2 omits AI
opponent selection and associated fields (see `central:docs/play/ai-players.md`).

The ranked relay speaks the game protocol to hosts. Change
`GAME_PROTOCOL` in Central's `ranked_socket/upstream.rs` together with
Baylee's [protocol version](../crates/baylee-protocol/src/lib.rs).
Check the [workspace pin](../Cargo.toml) before assuming a new SDK
feature is available.

### Bigint advisory scope

Keep the advisory exception only within the [reviewed dependency graph](../crates/baylee-dev/src/shipping/bigint.rs).
The shipping gate checks the exact Central revision, registry versions
and reverse dependencies with all features, including optional consumers.
A change to any of these requires a fresh review or removal of the exception.
Record the evidence with the [pin reviews](history/2026-12-30-central-pins.md).

## Staging

Staging is a second Central with its own Tower, gateway and page, where a release is
tried before players get it. It has its own database and its own accounts: nothing is
shared with live, and an account of one is unknown to the other.

| | Live | Staging |
| --- | --- | --- |
| Central | `central.baylee.app` | `central-staging.home.baylee.app` |
| Gateway | `gateway.baylee.app` | `gateway-staging.home.baylee.app` |
| Baylee's own page | `play.baylee.app` | `play-staging.home.baylee.app` |
| Tower | `tower.baylee.app` | `tower-staging.home.baylee.app` |
| Website | `baylee.app` | `staging.home.baylee.app` |

The names are compiled into `central_api::Deployment`. A setting picks one of the two
and never names a server. Each side refuses the other's names.

- **Gateway:** `BAYLEE_CENTRAL_ENDPOINT=staging`, or `"endpoint": "staging"` in the
  operator's bridge file. It then trusts staging's page and not live's.
- **Tower service:** `"central": "staging"` in its configuration.
- **Installed client:** the start switch `--staging` and nothing else
  ([what it changes](client/start.md#a-staging-client)).
- **Baylee's own page:** the same files. The page's address decides
  ([its block](central-login/browser.md#baylees-own-page)).
- **Server:** `DEPLOYMENT=staging` in `/etc/baylee/deploy.env`, for the deployer.

Any other word is an error and never means live. Staging has no accounts from before
Central, so the [old-password move](#legacy-migration) does not exist there.

## Development and rollout

[Run an isolated fixture and verify a change across both repositories](central-login/development.md).
