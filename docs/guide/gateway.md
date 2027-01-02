# Running your own gateway

[Documentation](../README.md) › Operators · [Deutsch](gateway.de.md) · [Project](../../README.md)

**What this is.** A guide to hosting Baylee. **For** anyone running a
server for a group.

**In short.** Docker Compose starts a local gateway and database. Add
HTTPS for other players and link to Central for account sign-in. For
one evening on a shared network you can open a [LAN party](playing.md#lan-party)
from the game.

## 1. Start it

On x86-64 Linux with Docker Compose, run these commands in a new directory.

```bash
curl -fsSLO https://raw.githubusercontent.com/AceVik/baylee/main/deploy/gateway/compose.yaml
docker compose up -d
docker compose logs -f gateway      # what it is doing, and what it still needs
```

Open `http://127.0.0.1:28766/info` on that machine to check the gateway.
Compose starts PostgreSQL 18 on a private socket. The gateway downloads
the agent and engines and fills the card table separately. Guests can
start games when the agent has an engine. Keep the database and state
volumes when updating.

Without Docker, give a packaged gateway a PostgreSQL 18 database through
`DATABASE_URL` and run `baylee-gateway`. For a source build see
[manual setup](#if-you-want-to-do-it-yourself).

## 2. Name it, and let others reach it

Add `BAYLEE_GATEWAY_NAME: "My table"` under `services.gateway.environment`
in the Compose file. Apply changes with `docker compose up -d`.
For other players, put an [HTTPS proxy](#https-in-front) in front.

## 3. Link it to Baylee Central (optional)

Start with a public HTTPS address. Register it on baylee.app under
**Your gateways**. Create a **gateway token** with `sso` and enter it
under **Baylee Central** in the [admin console](#bug-reports-and-the-admin-console-optional).
Use the file option below if you run without the console.

By default, linking changes admission from guests to Central accounts.
Choose `mixed` to keep both. Public listing requires Central's approval.
The site shows the token once. You can revoke it there at any time.
It expires within a year.

The gateway keeps the token in its database, because it shows it to Central
with every request. **Every backup of that database holds the token.** If a
backup goes missing, revoke the token on baylee.app and paste a new one.
[docs/central-login.md § Linking a gateway with a token](../central-login.md#linking-a-gateway-with-a-token)
has the details.

You can also put the token into a file: `central-token` in the gateway's state
directory, readable by its user alone (`chmod 600`), or wherever
`BAYLEE_CENTRAL_TOKEN_FILE` says. The gateway reads it within seconds. If you
remove the link in the console later, the file does not bring it back until you
write it anew.

## 4. What it does by itself

- **Processes.** The startup log and *Administration*, *Server* show
  which programs are running and how to fix a missing one.
- **Updates.** By default the gateway looks for releases about every
  five minutes. It verifies the signature and waits for games that a
  restart would end. After two hours it closes admission to new games
  that would block the update. After a day it can restart anyway.
  Recoverable games can resume after a pause. Check *Administration*,
  *Server* for a rollback, a database change that needs approval or a
  [required launcher update](#a-newer-program-from-you).
  Set `BAYLEE_UPDATES` to `install`, `tell` or `off` to override the
  in-game choice.
- **Ranked hosting needs separate approval.** Central must verify your
  gateway for ranked play. The token needs `sso` and `ranked`. Allow new
  Central accounts, keep the public address reachable and check that
  the card table is ready and an agent has the matching release engine.
  With `BAYLEE_RANKED_HOST=off` players can still play on other hosts.

- **Friends' calls.** A gateway linked to Central passes on calls between
  two friends who do not reach each other directly. It hears nothing of
  them and keeps nothing. This works without any setup, over the same
  address as everything else. Calls sound better over UDP. If you can, open
  the gateway's port number for UDP too, in the firewall and with the line
  that is ready for it in the Compose file. One call takes up to 1.5 MB/s in
  each direction, and at most 8 run at once. Change that number or switch it
  off under *Administration*, *Limits and switches*, or with
  `BAYLEE_CALL_RELAY=off`.

A modified build can announce updates but cannot install them or host
ranked matches. Building the unchanged tag can qualify for hosting.
Automatic installation also requires a matching release package.

## 5. What stays yours

- the machine, its backups, and a domain with HTTPS;
- the link to Baylee Central and its token;
- your terms of use and legal notice (`BAYLEE_TERMS_PATH`, `BAYLEE_IMPRESSUM_URL`);
- keys for language models, if you want to offer any;
- bug reports and the admin console in the browser, if you want them.

## If you want to do it yourself

If you provide a nonempty `BAYLEE_AGENT_TOKEN` or `BAYLEE_ENGINE_URL`,
you manage the agent, engines and updates yourself. You can also turn
off automatic management with `BAYLEE_COMPANIONS=off`. The card table
has its own [update setting](#the-card-table).

- **`baylee-gateway`** handles players, decks, rooms, friends, chat and
  replays. It needs PostgreSQL. No game runs in the gateway, and it
  decodes no seat's frames. It does check Advent solutions locally.
- **`baylee-agent`** starts one engine process per game when the gateway
  asks for one.
- **`baylee-engine-server`** is one game. It dials back to the gateway.

Under systemd, note that a gateway which brings its own agent runs the games
inside its own unit: a `MemoryMax=` there counts them too.

Use a private installation directory. The gateway checks ownership,
permissions and links before starting nearby programs. See the startup
log and [the exact checks](../dev/environment.md#gateway-what-it-brings-along)
if it skips a file.

See [the protocol](../protocol.md) and [environment variables](../dev/environment.md).

## Database

Use a private PostgreSQL 18 database and set `DATABASE_URL` for the
gateway. It creates and migrates its tables. For local development,
`docker compose up -d` at the root of a source checkout starts the
database alone. The file from step 1 starts both services.

## Build and start

For a source build, install the [server build dependencies](../releasing.md#what-the-server-builds-with).
Build both engines so tables with and without loop detection can start.

```bash
cargo build --release -p baylee-gateway -p baylee-agent -p baylee-engine-server
cp target/release/baylee-engine-server target/release/baylee-engine-standard-loops
cargo build --release -p baylee-engine-server --no-default-features
```

Give the gateway and agent the same private, randomly generated
`BAYLEE_AGENT_TOKEN` through their environments. Start them in separate
terminals. Set `DATABASE_URL` on the gateway alone.

```bash
RUST_LOG=info BAYLEE_GATEWAY_NAME="My table" ./target/release/baylee-gateway
RUST_LOG=info ./target/release/baylee-agent
```

The agent finds the engines beside it. Without a connected agent the
gateway can list rooms, but starting a game returns `503`.

The gateway listens on this machine only (`127.0.0.1`) until you say
otherwise. Behind an HTTPS proxy that is all it needs. To let
other machines dial it directly, on a LAN for instance, set
`BAYLEE_BIND=0.0.0.0` (or one address of this machine). Use `--help`
for the available commands.

When gateway and agent run on one machine, they can talk over a **unix
socket** instead of TCP. Set `BAYLEE_UNIX_SOCKET=/run/baylee/gateway.sock`
for the gateway and `BAYLEE_GATEWAY=unix:/run/baylee/gateway.sock` for the
agent. See
[the Unix socket instructions](../protocol/hosting.md#on-the-same-machine-the-unix-socket).

Never expose `baylee-engine-server` on its own: without the gateway's
arguments it is an unauthenticated development harness.

## A newer program from you

The program you started is never replaced by an update, so one day the page may
say that a version needs a newer one from you. Get it from
`github.com/AceVik/baylee` and nowhere else, whoever tells you otherwise.

With Docker, `docker compose pull` and `docker compose up -d` beside your
compose file are all of it. The image is `ghcr.io/acevik/baylee-gateway`, which
the release fills from the signed package below.

Without Docker, download the three assets of `server/vVERSION` into a
new directory from [Baylee releases](https://github.com/AceVik/baylee/releases).
Their common name is `baylee-server-VERSION-x86_64-unknown-linux-gnu`.
Take the `.tar.gz`, `.manifest.json` and `.manifest.json.sig` files.

**Check the signature before unpacking.** With a trusted copy of
`baylee-server-package`, use the release tag, its full commit ID and
[Baylee's public keys](../../scripts/server/server-release-keys).
Replace the capitalized placeholders.

```bash
baylee-server-package verify DIRECTORY --tag vVERSION --commit COMMIT --keys KEYFILE
```

If you only have OpenSSL, check the following by hand.

1. Choose a signature line whose public key is in the trusted list.
   A line without a key uses the [original public key](../../crates/baylee-package/src/lib.rs)
   named `UNNAMED`. Decode the first field from base64 to `signature`.
   Use the trusted Ed25519 public key in PEM format as `baylee.pem`.
2. Run `openssl pkeyutl -verify -pubin -inkey baylee.pem -rawin -in MANIFEST -sigfile signature`
   on the exact manifest bytes. Require `Signature Verified Successfully`.
3. Check the signed tag, version, commit and target. Compare the archive's
   name, byte count and `sha256sum` with its `archive` entry.

Stop if any check fails. Extract the verified archive in an empty directory.
Stop the old gateway, replace its program with `baylee-gateway` and restart
it with the same database and state directory.

## Settings that matter

| Variable | What it does |
| --- | --- |
| `DATABASE_URL` | Required. |
| `PORT` | Port to listen on (default `28766`). |
| `BAYLEE_BIND` | Address to listen on (default `127.0.0.1`, this machine only; `0.0.0.0` for every interface). |
| `BAYLEE_AGENT_TOKEN` | The secret of an agent you run yourself. Set, the gateway starts none. |
| `BAYLEE_GATEWAY_NAME` | The name clients show for the gateway. |
| `BAYLEE_REGISTRATION` | [Who can join for the first time](#who-may-come-in-new). |
| `BAYLEE_AUTH_MODE` | Whom the gateway lets in: `guests`, `central` (Baylee Central's accounts) or `mixed` (both). Unset, the admin console chooses (*Who comes in*); before anybody chose, a gateway linked to Central lets Baylee accounts in and any other one guests. Set, it wins and locks that choice. `BAYLEE_GUEST_CAP` limits live guests (default 1000). |
| `BAYLEE_TRUSTED_PROXIES` | Address of your reverse proxy, so rate limits see the real client IP. |
| `BAYLEE_ART_PATH` / `BAYLEE_DECK_IMAGE_PATH` | Where card art is cached and uploaded sleeves/mats are stored (`off` disables them). |
| `BAYLEE_SOCIAL` / `BAYLEE_SOCIAL_KEEP_DAYS` | Friends and chat (`off` turns them off); how many days an undelivered message is held (1–30, default 14). |
| `BAYLEE_CALL_RELAY` | `off` stops passing on [friends' calls](#4-what-it-does-by-itself). [Where UDP is received](../dev/environment.md#gateway-baylee-gateway) can be set too. |
| `BAYLEE_REPLAY_JOBS` | Replays computed at once (default 4; `0` turns replays off). |
| `BAYLEE_TERMS_PATH` | Your terms of use: one Markdown file, or a folder of `terms.<lang>.md` files with `terms.en.md` among them. Players accept them when they first come in and after a change. |
| `BAYLEE_IMPRESSUM_URL` | A link to your legal notice (Impressum), which clients show. |
| `BAYLEE_ENGINE_URL` | Set it when the agent runs on another machine. |
| `BAYLEE_SOURCE_URL` | Where your build's source is published, if you changed it (AGPL §13). |
| `BAYLEE_FEEDBACK_URL`, `…_TOKEN`, `…_KEY` | Optional: forward <kbd>F8</kbd> reports to a feedback service. |

Anyone can check the licence, version and commit at `GET /source`.
If you change Baylee, publish the corresponding source and check
that the link players receive points to it.

## Who may come in new

Leave `BAYLEE_REGISTRATION` unset or choose `open` to admit new Central
accounts. With `off`, existing accounts and new administrators can
still sign in. `invite` prevents startup. Guest admission depends on
`BAYLEE_AUTH_MODE`.

## The card table

The gateway needs to know which cards each format allows and bans. It fetches
that by itself: on its first start it loads Scryfall's English bulk file
(about 80 MB) into its database in the background, and refreshes it once a
day. There is nothing to set up. Games run meanwhile. Until the table is there,
decks are not checked against ban lists and no ranked games are hosted on your
gateway; your players can still queue for ranked play, which then runs on
another gateway. The start log says how the table stands, and so does the admin
console. `BAYLEE_CATALOG_UPDATES=off` turns this off; then fill it
yourself with the commands below. No restart is needed after that.

For searchable text in all available languages, use the first command
from a source checkout. The second loads only English.

```bash
RUST_LOG=baylee_catalog=info cargo run --release -p baylee-catalog -- ingest                 # all languages, ~390 MB download
RUST_LOG=baylee_catalog=info cargo run --release -p baylee-catalog -- ingest --english-only  # ~80 MB
```

## HTTPS in front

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

## Bug reports and the admin console (optional)

`baylee-feedback` is a separate service that collects the reports gateways
forward, with a web interface for reading them. The same interface is the
**admin console** for one gateway, for admins you create with
`baylee-feedback admin add`: an overview with the server's load, who is
online and at which table, accounts (ban, delete), ending
a running game, blocking a card from play for a while or for good (players
are told why), who comes in (guests, Baylee accounts or both), and the hosted language models (which seat agent
runs which model, their keys, and which players may seat each). The
gateway's side of it listens only on the local machine
(`BAYLEE_ADMIN_TOKEN`, `BAYLEE_ADMIN_BIND`). Follow the
[setup instructions](../feedback.md#running-it).
By default reports need this service. A linked gateway can instead
[send reports to Central](../feedback/gateway.md#to-baylee-central-instead).
Reported chat messages still need the feedback service.

## Hosted language models (optional)

To offer models to your players, run a **seat agent** (`baylee-seathost`)
beside the gateway, with `BAYLEE_SEATHOST_TOKEN` set on both. Its models,
their keys and their spending caps live on the seat agent's machine; the
admin console sets them up and decides who may seat which model.
See [hosted seats](../llm-seat/tables.md#a-hosted-seat) and
[the protocol](../protocol/seats.md#hosted-language-model-seats).
