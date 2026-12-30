# Running your own gateway

**English** · [Deutsch](gateway.de.md) · [back to the README](../../README.md)

A gateway is the server players sign in to. You can run one for your own
group: everything the public one does, on your own machine. For an evening on
one network you need none of this: a [LAN party](playing.md#lan-party) opens
from the game itself.

## 1. Start it

On a Linux machine (x86-64) with Docker:

```bash
curl -fsSLO https://raw.githubusercontent.com/AceVik/baylee/main/deploy/gateway/compose.yaml
docker compose up -d
docker compose logs -f gateway      # what it is doing, and what it still needs
```

That is a whole gateway, on `http://127.0.0.1:28766`. It fetches the rest
itself: the programs that run the games (about 620 MB, once) and the table of
cards each format allows (about 80 MB, then once a day). Guests can come in and
play. Games against the house and between friends start as soon as the first
download is there, usually within minutes.

Without Docker you need a PostgreSQL 18 and the gateway program; then
`DATABASE_URL=postgres://… baylee-gateway` does the same
([below](#if-you-want-to-do-it-yourself)).

## 2. Name it, and let others reach it

`BAYLEE_GATEWAY_NAME="My table"` (in the compose file under `environment`) is
the name players see. The gateway is reachable from its own machine only. To let
others in, put an [HTTPS proxy](#https-in-front) in front of it.

## 3. Link it to Baylee Central (optional)

Until you do, your players are guests. With the link they sign in with their
Baylee account, and your gateway hosts ranked matches. You need a public HTTPS
address.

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

You can also put the token into a file: `central-token` in the gateway's state
directory, readable by its user alone (`chmod 600`), or wherever
`BAYLEE_CENTRAL_TOKEN_FILE` says. The gateway reads it within seconds. If you
remove the link in the console later, the file does not bring it back until you
write it anew.

## 4. What it does by itself

- **It runs its parts.** The start log shows a table of them: what runs, where
  it comes from, and what to do where something is missing. The same table is in
  the game client, under *Administration*, *Server*, for administrators.
- **It installs newer versions.** Every five minutes it asks GitHub for one,
  checks Baylee's signature, and installs it when no running game would end by
  it. Games against people, ranked ones included, go on where they were; players
  see a short pause. A game that would end holds a new version up for a day at
  most. A version that does not run well on your machine is taken back by
  itself, and the page says why. Should the page say that a version needs a
  newer program from you, [fetch the gateway anew](#a-newer-program-from-you)
  and start that. What is damaged, not all there yet or not signed by Baylee is
  not installed and asks nothing of you. Where a version changes the database
  for good, it asks you for a yes first. Under
  *Administration*, *Server* you choose between *Install by itself*, *Only tell
  me* and *Do not look*; `BAYLEE_UPDATES` decides it for good.
- **It hosts ranked matches** once it is linked, publicly reachable and its card
  table is full. `BAYLEE_RANKED_HOST=off` turns that off; your players still play
  ranked, on other gateways.

If you changed the source, your gateway is still told of newer versions but
never replaced by one, and it hosts no ranked match: both sides of one must play
by exactly the same rules. A build of the unchanged release tag does.

## 5. What stays yours

- the machine, its backups, and a domain with HTTPS;
- the link to Baylee Central and its token;
- your terms of use and legal notice (`BAYLEE_TERMS_PATH`, `BAYLEE_IMPRESSUM_URL`);
- keys for language models, if you want to offer any;
- bug reports and the admin console in the browser, if you want them.

# If you want to do it yourself

What you set up yourself stays yours: a gateway with `BAYLEE_AGENT_TOKEN` or
`BAYLEE_ENGINE_URL` set starts, downloads and installs nothing.
`BAYLEE_COMPANIONS=off` says the same in one word. A game runs as three kinds of
process:

- **`baylee-gateway`** handles players, decks, rooms, friends, chat and
  replays. It runs no rules itself and needs PostgreSQL.
- **`baylee-agent`** starts one engine process per game when the gateway
  asks for one.
- **`baylee-engine-server`** is one game. It dials back to the gateway.

Under systemd, note that a gateway which brings its own agent runs the games
inside its own unit: a `MemoryMax=` there counts them too.

Programs you put beside the gateway are started only if nobody else on the
machine could have put them there: they and their folder belong to the gateway's
user or to root, are no links, and are writable by nobody else. The start log
says which file is in the way.

This page is a guide. The normative references are
[docs/protocol.md](../protocol.md) and the *Environment* section of
[docs/dev/environment.md](../dev/environment.md).

## Database

```bash
docker compose up -d          # PostgreSQL 18 from compose.yaml
export DATABASE_URL=postgres://baylee:baylee@127.0.0.1:5432/baylee
```

Change the password for anything that is reachable from outside. The gateway
creates and migrates its tables itself.

## Build and start

```bash
cargo build --release -p baylee-gateway -p baylee-agent -p baylee-engine-server

export BAYLEE_AGENT_TOKEN=$(openssl rand -hex 32)   # shared by gateway and agent
RUST_LOG=info BAYLEE_GATEWAY_NAME="My table" ./target/release/baylee-gateway   # listens on 127.0.0.1:28766
RUST_LOG=info ./target/release/baylee-agent        # finds baylee-engine-server beside itself
```

Without `RUST_LOG=info` the gateway writes errors alone, and the agent warnings,
errors and when each engine began and ended. Without a connected agent, the gateway can list rooms but cannot start a game (`503`).

The gateway listens on this machine only (`127.0.0.1`) until you say
otherwise. Behind an HTTPS proxy that is all it needs. To let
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

## A newer program from you

The program you started is never replaced by an update, so one day the page may
say that a version needs a newer one from you. Get it from
`github.com/AceVik/baylee` and nowhere else, whoever tells you otherwise.

With Docker, `docker compose pull` and `docker compose up -d` beside your
compose file are all of it. The image is `ghcr.io/acevik/baylee-gateway`, which
the release fills from the signed package below.

Without Docker, take the package of that version and check it before you unpack
it. Three lines have to appear: `the key is Baylee's`, `Signature Verified
Successfully` and `the archive is the signed one`. If one is missing, start
nothing of it.

```bash
V=0.5.6-beta.o1                     # the version the page names
B=baylee-server-$V-x86_64-unknown-linux-gnu
for end in tar.gz manifest.json manifest.json.sig; do
  curl -fLO "https://github.com/AceVik/baylee/releases/download/server/v$V/$B.$end"
done
read -r SIGNATURE KEY < "$B.manifest.json.sig"
KEY=${KEY:-jsX4+DJ38w5pu6PoG4W2oj4FxM56KNj/vANGei/rb1g=}   # the first key signs without its name
curl -fsSL https://raw.githubusercontent.com/AceVik/baylee/main/scripts/server/server-release-keys \
  | grep -qxF -- "$KEY" && echo "the key is Baylee's"
printf -- '-----BEGIN PUBLIC KEY-----\nMCowBQYDK2VwAyEA%s\n-----END PUBLIC KEY-----\n' "$KEY" > baylee.pem
echo "$SIGNATURE" | base64 -d > signature
openssl pkeyutl -verify -pubin -inkey baylee.pem -rawin -in "$B.manifest.json" -sigfile signature
SUM=$(sha256sum "$B.tar.gz" | cut -d' ' -f1)
[ "${#SUM}" = 64 ] && grep -qF -- "$SUM" "$B.manifest.json" \
  && grep -qF -- "\"version\": \"$V\"" "$B.manifest.json" && echo "the archive is the signed one"
```

Then unpack it (`tar -xzf "$B.tar.gz"`), put its `baylee-gateway` in the place
of yours and start that. Your state directory and database stay as they are.

## Settings that matter

| Variable | What it does |
| --- | --- |
| `DATABASE_URL` | Required. |
| `PORT` | Port to listen on (default `28766`). |
| `BAYLEE_BIND` | Address to listen on (default `127.0.0.1`, this machine only; `0.0.0.0` for every interface). |
| `BAYLEE_AGENT_TOKEN` | The secret of an agent you run yourself. Set, the gateway starts none. |
| `BAYLEE_GATEWAY_NAME` | The name clients show for the gateway. |
| `BAYLEE_REGISTRATION` | Whether a Baylee account new to this gateway may come in. Unset or `open`: anybody (the open beta's setting). `off`: nobody new. `invite`, the closed beta's setting, now stops the gateway from starting. Accounts are Baylee Central's, never the gateway's. |
| `BAYLEE_AUTH_MODE` | Whom the gateway lets in: `guests`, `central` (Baylee Central's accounts) or `mixed` (both). Unset, the admin console chooses (*Who comes in*); before anybody chose, a gateway linked to Central lets Baylee accounts in and any other one guests. Set, it wins and locks that choice. `BAYLEE_GUEST_CAP` limits live guests (default 1000). |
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

## Who may come in new

`BAYLEE_REGISTRATION=open`, or leaving it unset, lets anybody new in; `off`
lets in no Baylee account that is new to your gateway, while guests are
`BAYLEE_AUTH_MODE`'s to allow. The closed beta's keys and the
`baylee-gateway invite` command are gone: a gateway still set to
`BAYLEE_REGISTRATION=invite` refuses to start until you choose `open` or
`off`.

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

For searchable card text in 19 languages, load every language once (optional):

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
(`BAYLEE_ADMIN_TOKEN`, `BAYLEE_ADMIN_BIND`). Setting it up is described in
[docs/feedback.md § Running it](../feedback.md#running-it); without it,
the gateway refuses reports with "reports are not configured".

## Hosted language models (optional)

To offer models to your players, run a **seat agent** (`baylee-seathost`)
beside the gateway, with `BAYLEE_SEATHOST_TOKEN` set on both. Its models,
their keys and their spending caps live on the seat agent's machine; the
admin console sets them up and decides who may seat which model.
[docs/llm-seat.md § A hosted seat](../llm-seat.md#a-hosted-seat) and
[docs/protocol.md](../protocol.md) §"Hosted language-model seats" have
the details.
