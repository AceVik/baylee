# Bug reports and feedback

[Documentation](README.md) › Services

**What this is.** The **normative** reference for sending, reading and keeping
reports. **For** developers and operators of a gateway or feedback service.

**In short.** A signed-in client sends a report to its gateway. The gateway
adds the context it has and forwards the report to the configured destination.
Without a session the client needs a direct report address. With neither,
the client tells the player it cannot send.

```mermaid
flowchart TD
    accDescr: A client sends reports through its gateway or to a direct address. A gateway forwards to Central or to the feedback service. Administrators read the service through its API or web interface.
    C(Client) -->|Session| G(Gateway)
    C -->|Direct| F(Feedback service)
    G -->|Intake| F
    G -->|Central link| B(Baylee Central)
    A(Admin tools) -->|API or web UI| F
```

| Sender | Request |
| --- | --- |
| Client with a session | `POST /reports` at its gateway |
| Client without a session | `POST /client/reports` at the configured address, with a device ID. The official gateway can accept this route for Central too. |
| Gateway | `POST /intake/reports` with its intake token, or `POST /v1/reports` at Central followed by the compressed parts |
| Reader or administrator | Read reports at `/reports`. Changing or deleting them requires admin access. The web interface uses an admin session at `/ui/api/…`. |

[The route selector](../crates/baylee-client-core/src/bugreport/route.rs)
uses an explicit `report_url` first. Otherwise it tries the build's
`BAYLEE_REPORT_PUBLIC_URL`, then the feedback service from `feedback_url`
or `BAYLEE_FEEDBACK_PUBLIC_URL`. An empty report setting turns off direct
reports. An empty feedback setting also disables that fallback path, even
when a public report URL was built in. Use HTTPS or local HTTP.

## Which part do you run?

- [Gateway](feedback/gateway.md) handles sessions, chair tickets, game
  records, chat reports and forwarding to Central.
- [Feedback service](feedback/service.md) covers intake, direct reports,
  the anonymous activity count, the public site and retention.
- [Moderation](feedback/moderation.md) covers the report list, triage,
  administrator accounts, the web interface and the gateway console.

## Bughunter account credit

For an eligible manual bug report, keep the same request ID on a retry.
See [how the gateway asks Central for credit](feedback/gateway.md#retrying-a-submission-for-credit)
before changing the form or deploying either service.

## Administrator notifications

When a person signed in through Central files a report at the official
gateway, the gateway sends Central a live session reference and a fresh
submission ID. This includes reports from the lobby and crashes while
signed in. A bug submitted for account credit already carries the proof
Central needs. Each submission with proof has its own reporter alias.

Central checks the session while filing. If it has expired, a report
with the notification proof still goes through quietly. Administrators
who enable Telegram notices can receive the kind of report, build
version and a link to the administration page. Central groups crashes
with the same signature for an hour. Telegram receives no report text,
stack trace or reporter identity.

Guests, automated seats, offline reports and imports carry no proof.
The log assistant never files a report. A person can attach its review
to a report they send themselves.

## Running it

`scripts/server/baylee-feedback.service` is the unit, built and installed by
`baylee-deploy` (crate baylee-ops) beside the gateway. It reads
`/etc/baylee/feedback.env`:

```sh
FEEDBACK_DATABASE_URL=postgres://baylee_feedback:…@127.0.0.1:5432/baylee_feedback
FEEDBACK_GATEWAY_TOKENS=eu=<openssl rand -hex 32>
FEEDBACK_READ_TOKEN=<openssl rand -hex 32>
FEEDBACK_ADMIN_TOKEN=<openssl rand -hex 32>
FEEDBACK_WEB_DIR=/opt/baylee/web/feedback
FEEDBACK_TRUSTED_PROXIES=127.0.0.1
FEEDBACK_DIRECT_KEY=<openssl rand -hex 32>   # only to take reports straight from clients
FEEDBACK_CONTACT_ORIGINS=https://gateway.baylee.app   # only to take the landing page's contact form; list a host the page is still served at as an alias too
FEEDBACK_IMPRESSUM_KEY=<openssl rand -hex 32>       # only to hand out the Impressum (with the next)
FEEDBACK_IMPRESSUM_BLOB=/etc/baylee/site-private/impressum.bin
FEEDBACK_GATEWAY_ADMIN_URL=http://127.0.0.1:28767        # the admin console
FEEDBACK_GATEWAY_ADMIN_TOKEN=<the gateway's BAYLEE_ADMIN_TOKEN>
RUST_LOG=info
```

The last two need nobody to type them: `baylee-deploy stage`, where the
feedback unit is installed, makes one token with `openssl rand -hex 32`
when neither `/etc/baylee/gateway.env` nor `/etc/baylee/feedback.env` has
it, copies it across when one of them does, never replaces one, writes
`BAYLEE_ADMIN_TOKEN` to the first and the two `FEEDBACK_GATEWAY_ADMIN_…`
lines to the second, and leaves both files `0600`; the token is never
printed or put on a command line. The service restarts with it at once,
the gateway when `finish` restarts it (until then the Overview says the
gateway did not answer).

The contact form needs `POST /site/contact` on the public site too (the
same Caddy file) and the landing page's CSP naming the service
(`scripts/server/site.caddy`, `connect-src`).

Direct reports also need the route on the public site
(`scripts/server/feedback-direct.caddy`, whose header says how to install
it) and clients built with the service's address:
`BAYLEE_FEEDBACK_PUBLIC_URL=https://feedback.example cargo build -p
baylee-client` (and the same for `trunk build`). A client built without
it can still use a separate report address. See the route selector above.

`baylee-deploy stage` builds the web UI (`npm ci && npm run build` in
`web/feedback`) where npm is installed and puts `dist/` at
`/opt/baylee/web/feedback` before restarting the service; without npm, or
when the build fails, it says so and the UI installed last stays. Then make
the first admin with `baylee-feedback admin add <name>`.

Configure the gateway with `BAYLEE_FEEDBACK_URL`, `BAYLEE_FEEDBACK_TOKEN`
(the matching intake token) and `BAYLEE_FEEDBACK_KEY`.
