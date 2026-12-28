# Running your own gateway

**English** · [Deutsch](gateway.de.md) · [back to the README](../../README.md)

A gateway is the server players sign in to. You can run one for your own
group: everything the public one does, on your own machine. A gateway
makes no accounts of its own: yours lets its players in as guests
(`BAYLEE_AUTH_MODE=guests`), where Baylee Sanctuary uses Baylee Central's
accounts. For an evening on one network you need none of this:
a [LAN party](playing.md#lan-party) opens from the game itself. A game runs
as three kinds of process:

- **`baylee-gateway`** handles players, decks, rooms, friends, chat and
  replays. It runs no rules itself and needs PostgreSQL.
- **`baylee-agent`** starts one engine process per game when the gateway
  asks for one.
- **`baylee-engine-server`** is one game. It dials back to the gateway.

This page is a guide. The normative references are
[docs/protocol.md](../protocol.md) and the *Environment* section of
[docs/dev/environment.md](../dev/environment.md).

## 1. Database

```bash
docker compose up -d          # PostgreSQL 18 from compose.yaml
export DATABASE_URL=postgres://baylee:baylee@127.0.0.1:5432/baylee
```

Change the password for anything that is reachable from outside. The gateway
creates and migrates its tables itself.

## 2. Build and start

```bash
cargo build --release -p baylee-gateway -p baylee-agent -p baylee-engine-server

export BAYLEE_AGENT_TOKEN=$(openssl rand -hex 32)   # shared by gateway and agent
RUST_LOG=info BAYLEE_GATEWAY_NAME="My table" BAYLEE_AUTH_MODE=guests ./target/release/baylee-gateway   # listens on 127.0.0.1:28766
RUST_LOG=info ./target/release/baylee-agent        # finds baylee-engine-server beside itself
```

Without `RUST_LOG=info` the servers log nothing. Without a connected agent,
the gateway can list rooms but cannot start a game (`503`).

The gateway listens on this machine only (`127.0.0.1`) until you say
otherwise. Behind the HTTPS proxy of step 6 that is all it needs. To let
other machines dial it directly, on a LAN for instance, set
`BAYLEE_BIND=0.0.0.0` (or one address of this machine). The servers take
every setting from the environment: `--help` prints how to start them, and
any other argument stops them before they start.

When gateway and agent run on one machine, they can talk over a **unix
socket** instead of TCP. Set `BAYLEE_UNIX_SOCKET=/run/baylee/gateway.sock`
for the gateway and `BAYLEE_GATEWAY=unix:/run/baylee/gateway.sock` for the
agent. See
[docs/protocol.md § On the same machine](../protocol.md#on-the-same-machine-the-unix-socket).

Never expose `baylee-engine-server` on its own: without the gateway's
arguments it is an unauthenticated development harness.

## 3. Settings that matter

| Variable | What it does |
| --- | --- |
| `DATABASE_URL` | Required. |
| `PORT` | Port to listen on (default `28766`). |
| `BAYLEE_BIND` | Address to listen on (default `127.0.0.1`, this machine only; `0.0.0.0` for every interface). |
| `BAYLEE_AGENT_TOKEN` | The agent's secret. Without it, no agent can connect. |
| `BAYLEE_GATEWAY_NAME` | The name clients show for the gateway. |
| `BAYLEE_REGISTRATION` | Whether a Baylee account new to this gateway may come in. Unset or `open`: anybody (the open beta's setting). `off`: nobody new. `invite`, the closed beta's setting, now stops the gateway from starting. Accounts are Baylee Central's, never the gateway's. |
| `BAYLEE_AUTH_MODE` | Whom the gateway lets in: `guests`, `central` (Baylee Central's accounts, the default) or `mixed` (both). Unset, the admin console chooses (*Who comes in*); set, it wins and locks that choice. A gateway not connected to Central lets no Central account in yet, so for your own group set `guests`. `BAYLEE_GUEST_CAP` limits live guests (default 1000). |
| `BAYLEE_TRUSTED_PROXIES` | Address of your reverse proxy, so rate limits see the real client IP. |
| `BAYLEE_ART_PATH` / `BAYLEE_DECK_IMAGE_PATH` | Where card art is cached and uploaded sleeves/mats are stored (`off` disables them). |
| `BAYLEE_SOCIAL` / `BAYLEE_SOCIAL_KEEP_DAYS` | Friends and chat (`off` turns them off); how many days an undelivered message is held (1–30, default 14). |
| `BAYLEE_REPLAY_JOBS` | Replays computed at once (default 4; `0` turns replays off). |
| `BAYLEE_TERMS_PATH` | Your terms of use: one Markdown file, or a folder of `terms.<lang>.md` files with `terms.en.md` among them. Players accept them when they first come in and after a change. |
| `BAYLEE_IMPRESSUM_URL` | A link to your legal notice (Impressum), which clients show. |
| `BAYLEE_ENGINE_URL` | Set it when the agent runs on another machine. |
| `BAYLEE_SOURCE_URL` | Where your build's source is published, if you changed it (AGPL §13). |
| `BAYLEE_FEEDBACK_URL`, `…_TOKEN`, `…_KEY` | Optional: forward <kbd>F8</kbd> reports to a feedback service. |

The gateway answers `GET /source` with its licence, version and commit
without asking for sign-in. The AGPL requires you to offer your source to the
people who use your server, and this route does that for you.

## 4. Who may come in new

`BAYLEE_REGISTRATION=open`, or leaving it unset, lets anybody new in; `off`
lets in no Baylee account that is new to your gateway, while guests are
`BAYLEE_AUTH_MODE`'s to allow. The closed beta's keys and the
`baylee-gateway invite` command are gone: a gateway still set to
`BAYLEE_REGISTRATION=invite` refuses to start until you choose `open` or
`off`.

## 5. The card table

The gateway needs to know which cards each format allows and bans. It fetches
that by itself: on its first start it loads Scryfall's English bulk file
(about 80 MB) into its database in the background, and refreshes it once a
day. There is nothing to set up. Games run meanwhile. Until the table is there,
decks are not checked against ban lists and no ranked games are hosted on your
gateway; your players can still queue for ranked play, which then runs on
another gateway. The start log says how the table stands, and so does the admin
console (step 7). `BAYLEE_CATALOG_UPDATES=off` turns this off; then fill it
yourself with the commands below. No restart is needed after that.

For searchable card text in 19 languages, load every language once (optional):

```bash
RUST_LOG=baylee_catalog=info cargo run --release -p baylee-catalog -- ingest                 # all languages, ~390 MB download
RUST_LOG=baylee_catalog=info cargo run --release -p baylee-catalog -- ingest --english-only  # ~80 MB
```

## 6. HTTPS in front

The gateway speaks plain HTTP and WebSocket, so put a TLS proxy in front of
it. This minimal [Caddy](https://caddyserver.com/) example is a starting
point (`scripts/server/` has the ones the public server uses):

```caddyfile
baylee.example.org {
    reverse_proxy 127.0.0.1:28766
}
```

Caddy obtains a certificate, passes WebSockets through and sets
`X-Forwarded-For`. Then set `BAYLEE_TRUSTED_PROXIES=127.0.0.1` on the
gateway. The gateway authenticates with bearer tokens and sets no cookies,
so no further CORS or cookie configuration is needed.

## 7. Bug reports and the admin console (optional)

`baylee-feedback` is a separate service that collects the reports gateways
forward, with a web interface for reading them. The same interface is the
**admin console** for one gateway, for admins you create with
`baylee-feedback admin add`: an overview with the server's load, who is
online and at which table, accounts (ban, delete), ending
a running game, blocking a card from play for a while or for good (players
are told why), who comes in (guests, Baylee accounts or both), and the hosted language models (which seat agent
runs which model, their keys, and which players may seat each). The
gateway's side of it listens only on the local machine
(`BAYLEE_ADMIN_TOKEN`, `BAYLEE_ADMIN_BIND`). Setting it up is described in
[docs/feedback.md § Running it](../feedback.md#running-it); without it,
the gateway refuses reports with "reports are not configured".

## 8. Hosted language models (optional)

To offer models to your players, run a **seat agent** (`baylee-seathost`)
beside the gateway, with `BAYLEE_SEATHOST_TOKEN` set on both. Its models,
their keys and their spending caps live on the seat agent's machine; the
admin console sets them up and decides who may seat which model.
[docs/llm-seat.md § A hosted seat](../llm-seat.md#a-hosted-seat) and
[docs/protocol.md](../protocol.md) §"Hosted language-model seats" have
the details.

## 9. Baylee Central sign-in (optional)

To let players sign in with their Baylee Central account, register your
gateway's address on baylee.app under **Your gateways**, make a **gateway
token** there and paste it into the admin console under **Baylee Central**.
Players can sign in at once. The public gateway list waits until an
administrator of Central has approved your gateway. The token is shown once,
can be revoked on the website at any time, and expires within a year.

The gateway keeps the token in its database, because it shows it to Central
with every request. **Every backup of that database holds the token.** If a
backup goes missing, revoke the token on baylee.app and paste a new one.
[docs/central-login.md § Linking a gateway with a token](../central-login.md#linking-a-gateway-with-a-token)
has the details.
