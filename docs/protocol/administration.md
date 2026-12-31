# The gateway console and operator MCP

[Documentation](../README.md) › [Protocol](../protocol.md)

**What this is.** The **normative** operator interfaces and moderation
rules. **For** operators and authors of administrative tools.

**In short.** Keep the console on its private listener. The
[administration available from the client](orders.md) has its own
permissions and a smaller set of operations.

## Gateway operator MCP

`/mcp/operator` is optional and available on the loopback admin listener.
Keep this path out of proxy forwarding. Each request including discovery
needs the independently provisioned operator bearer. Browser-origin
requests, cookies, non-loopback Host and multiple Authorization headers are
refused. Remove or replace the digest and restart to revoke it. An optional
expiry takes effect on the first request at or after that Unix second.
[Configuration](../dev/environment.md#gateway-baylee-gateway)

The endpoint supports MCP Streamable HTTP with request-scoped JSON replies.
It accepts the 2026-07-28 discovery flow and the 2025-11-25 stateless
compatibility flow. Tool calls use an empty arguments object. The three
operator tools expose fixed aggregates.

| Tool | Result |
| --- | --- |
| `gateway_lobby_stats` | Counts of online players, waiting tables and running games, using the existing lobby projection. |
| `gateway_hosted_capacity` | Connected seat-host count, distinct profile count, available profile count and the live game counts reported by seat hosts. |
| `mcp_metrics` | Process-lifetime HTTP results and tool counts, serialized argument/result bytes and disjoint latency buckets for the fixed set of tools. The p50, p95 and p99 fields contain the upper bounds of their buckets, or null for an empty sample or a percentile in overflow. The last bucket counts operations above the final upper bound. The current call is counted after its snapshot. |

The bearer, arbitrary input, IP addresses, account identities and game
views never become measurement labels or output. The Gateway accepts at
most 600 operator HTTP requests per minute and 16 concurrent in-flight
requests. It bounds a request body to 16 KiB and gives each admitted HTTP
request a five-second deadline.

[MCP Streamable HTTP](https://modelcontextprotocol.io/specification/2026-07-28/basic/transports/streamable-http) · [Hosted MCP deployment plan](../history/2026-12-30-proposals/hosted-mcp.md)

## The admin console

What a gateway's operator asks of it without a shell: how busy it is, in
counts and by day, who is online and at which table, its accounts and its
blocked cards. Meant for one caller, the feedback
service's Overview on the same machine (`docs/feedback/moderation.md`
§"The admin console"), which signs its admins in itself; the gateway takes
no player's session here and knows no admin.

**Where.** `BAYLEE_ADMIN_TOKEN` (32 characters at least, one word, none of
the gateway's other secrets: `BAYLEE_AGENT_TOKEN`, `BAYLEE_FEEDBACK_TOKEN`,
`BAYLEE_FEEDBACK_KEY`) switches it on; unset, there is no console and its
paths are `404` like any unknown path. It listens on a TCP listener of its
own, `BAYLEE_ADMIN_BIND` (`127.0.0.1:28767`), which must be a loopback
address, and on nothing else: **never on the public port**, which the
reverse proxy forwards from the internet (`/admin/…` there is `404`), and
not on `BAYLEE_UNIX_SOCKET` either, whose mode the feedback service's
`DynamicUser` could not open. A bind that is not loopback, a short token, a
token equal to another secret, or a bind without a token stops the gateway
before it touches its database. `BAYLEE_ADMIN_PORT_FILE` (a path) receives
the port, written before `BAYLEE_PORT_FILE`, for tests with
`BAYLEE_ADMIN_BIND=127.0.0.1:0`.

**Checks, in order** (`crates/baylee-gateway/src/admin.rs`):

1. `Origin`, `Sec-Fetch-Site` or `Sec-Fetch-Mode` present: `403`, before the
   token is read. A browser sends one of them with every request a page
   makes, so no page, this machine's included, drives the console; no
   server-side caller sends them. There is no CORS header and a preflight is
   refused the same way.
2. A `Host` that is not `localhost` or a loopback address: `403`, so a name
   rebound to `127.0.0.1` reaches nothing.
3. Ten wrong tokens in five minutes: every request `429` with
   `Retry-After: 300`, the right token included, until the window passes;
   600 requests a minute likewise. One budget for the listener (its callers
   are this machine), in memory.
4. `Authorization: Bearer <BAYLEE_ADMIN_TOKEN>`, compared as SHA-256
   digests in constant time; missing and wrong both `401 {"error":"the admin
   token is needed"}`.
5. A request that changes something names its admin in `X-Baylee-Admin`
   (1–64 of `A–Z a–z 0–9 . - _`, the feedback service's rule for an admin's
   name); without one, `400`.

Every answer is `Cache-Control: no-store`. Bodies are at most 16 KiB; only
`POST /admin/terms` takes 260 KiB, two texts at their limit of 64 KiB however
JSON escapes them. The guard above reads the head alone, so a request it
refuses is answered before its body is read.

| route | answer |
| --- | --- |
| `GET /admin/stats` | the numbers below |
| `GET /admin/live` | who is here now and where, below |
| `GET /admin/metrics` | the last hour of server samples, below |
| `GET /admin/sets` | how far the pool is through each set, below |
| `GET /admin/sets/{code}` | one set's cards; `404` for a code the ledger has not, `400` for one that is not letters and digits |
| `GET /admin/accounts` | a page of accounts, below; `?q=` (part of a username or display name, a `#tag` in hex, or an id; at most 100 characters), `tag=` (exactly one account by its tag: `af03`, `#af03` or a whole handle `Alice#af03`, the name not checked; registered or guest; not a tag `400`; the sender a chat report names, §"Who a report can find"), `kind=all\|registered\|guest`, `sort=newest\|oldest\|name\|games\|active`, `online=true` (only accounts with a lobby socket or a chair), `offset`, `limit` (1–200, default 50); anything else in them `400` |
| `GET /admin/accounts/{id}` | one account, below; `404` for none, `400` for an id that is not a UUID |
| `DELETE /admin/accounts/{id}` | deletes the account as `DELETE /account` does; §"Acting on an account" |
| `PUT /admin/accounts/{id}/ban` | `{"reason", "until"?}`: bans it; `DELETE` the same path lifts the ban; §"Acting on an account" |
| `POST /admin/games/{id}/close` | `{"reason"}`: ends a running game through its engine, or closes a waiting room or a draft (§"Closing a waiting table"); `202`; §"Acting on a game" |
| `GET /admin/cards/search?q=` | `{"cards": [{"index", "name", "type_line", "mana_cost", "coverage", "scryfall_id", "blocked"}]}`: the pool's cards whose English name holds `q` (any case) or whose index is `q`, those starting with it first, then by name, at most 25; `blocked` is `null` or the block in force (`orders.md` §"Blocked cards"); an empty `q` finds nothing, one over 100 characters is `400` |
| `GET /admin/cards/blocks` | every card block made, newest first: `[{"id", "index", "name", "reason", "created_at", "created_by", "until", "lifted_at", "lifted_by", "state"}]`, `state` `active`, `expired` (its `until` passed) or `lifted` |
| `POST /admin/cards/blocks` | `{"index", "reason", "until"?}`: blocks a card of the pool. `reason` 1–200 characters after trimming, one line; `until` RFC 3339, in the future and at most ten years ahead, absent or `null` for a block without an end; unknown fields `400`. `201` with the block as listed; `404` for an index the pool has not; `409` when the card already has a block in force (lift it first) |
| `DELETE /admin/cards/blocks/{id}` | lifts a block in force: `204`; `404` for none, or one lifted or ended already; `400` for an id that is not a UUID. The row stays, lifted |
| `GET /admin/auth-mode` | `{"mode", "source", "set_at", "set_by", "connected"}`: who comes in (`guests`, `central`, `mixed`), whether the operator's `BAYLEE_AUTH_MODE` (`environment`), an admin (`console`) or nobody (`default`) chose it, and whether the gateway is connected to Baylee Central; `docs/central-login.md` §"Who a gateway lets in" |
| `PUT /admin/auth-mode` | `{"mode"}`: in force for every sign-in from now on and kept in the database; a session already made goes on. `200` as `GET` answers; `400` for anything but one of the three names (unknown fields too); `409` while `BAYLEE_AUTH_MODE` sets it |
| `GET /admin/central` | the gateway's link to Baylee Central: `{"source", "token", "central", "check"}`; §"Linking the gateway to Baylee Central" |
| `PUT /admin/central/token` | `{"token"}`: links the gateway with a gateway token, once Central knows it; `200` as `GET /admin/central`; `400` not a token, `409` the operator's file sets the link, `422` Central does not know it (unknown, revoked or expired), `503` Central did not answer |
| `DELETE /admin/central/token` | forgets the pasted token and unlinks at once: `204`; `404` for none; `409` as above |

### Linking the gateway to Baylee Central

A self-hosted gateway links
itself with a gateway token its owner made on baylee.app (baylee-central
`central:docs/gateways/gateway-registry.md` §"Gateway tokens"; `docs/central-login.md`
§"Linking a gateway with a token"). `PUT /admin/central/token` asks Central
what the token is (`GatewayStatus`) before it keeps it in the gateway's
database (`central_link`), and uses it at once for its players' Central
sign-ins and its directory heartbeat (one at once, then every 30 seconds),
as far as the token's scopes allow and unless Central's administrators
disabled the gateway (the public list also waits for their approval). `GET /admin/central` answers `source` (`file` when
`BAYLEE_CENTRAL_CONFIG_FILE` sets the link, which the console cannot change;
`token`; `none`), `token` (`last4`, `set_at`, `set_by`: never more of it),
`central` (the gateway's id, origin and name at Central, `state` `pending`,
`approved` or `disabled`, `sso`, `listing`, `expires_at`) and `check` (`ok`,
`rejected` for a revoked or expired token, `unavailable`). The audit lines
are `action=central.link` with the gateway's id and `action=central.unlink`.

**Audit.** Every change is a log line on the target `baylee_gateway::audit`
at `info` (so `RUST_LOG=info` must reach it): `admin=<name>`,
`action=card.block` with the block's `id`, the card's `index` and name and
`until`, `action=card.unblock` with the `id`, `index` and name, or
`action=auth_mode.set` with the `mode`. Never the token or a block's
reason, which may name a person. Reads are not audited.

**The numbers** (`GET /admin/stats`) are counts and sums only, one SQL
statement (`baylee_db::stats`), one for the days (`baylee_db::console::daily`)
and the gateway's memory; no field can hold a name, an id, an address or
anything per person:

```json
{
  "at": "2026-10-08T12:00:00Z",
  "gateway": { "name": "Baylee EU", "registration": "open", "version": "…", "commit": "…", "build": 2648, "built_at": "…", "dirty": false,
               "uptime_secs": 86400, "terms": true, "central": true, "auth_mode": "central", "auth_mode_source": "default" },
  "accounts": { "registered": 41, "with_email": 3, "confirmed_email": 2,
                "created": { "today_utc": 1, "last_7d": 6, "last_30d": 41 }, "decks": 77 },
  "guests": { "enabled": true, "live": 7, "cap": 1000, "created": { "today_utc": 2, "last_7d": 5, "last_30d": 7 } },
  "online": { "players": 9, "in_lobby": 6, "seated": 4, "sessions_live": 52, "accounts_signed_in": 44 },
  "games": { "running": 2, "local_running": 2, "waiting": 1, "seats_awaiting_engine": 0,
             "recorded": 310, "started": { "today_utc": 4, "last_7d": 30, "last_30d": 310 },
             "finished": 301, "finished_since": { "today_utc": 3, "last_7d": 29, "last_30d": 301 },
             "record_bytes": 52428800, "avg_secs_30d": 1260 },
  "agents": { "connected": 1, "local": 1, "capacity": null, "games": 2 },
  "daily": [ { "day": "2026-09-10", "registered": 1, "guests": 0, "started": 12, "finished": 11, "players": 5 }, … ]
}
```

- `registered` is every account that is not a guest; `guests.live` every
  guest account (each one a live session leads to, until the next sweep);
  `cap` is `null` for no cap.
- The admin figure `online.players` combines all socket owners
  (`in_lobby`) with accounts holding a chair of a running game (`seated`).
  It includes held chairs and per-match ranked aliases that the public
  `players_online` count excludes. `sessions_live` counts sessions that
  have not lapsed, which is not presence (a guest's lasts 30 days).
- `games.running`, `local_running`, `waiting` and `seats_awaiting_engine`
  are `/health`'s. `recorded`, `started` and `finished` count game records.
  A game counts once its engine sent the first piece of its record,
  and as finished once the last; a game whose engine died is started and
  never finished. The windows are since midnight UTC and the last 7 × 24
  and 30 × 24 hours.
- `agents.capacity` is the sum of the agents' capacities, `null` when one
  of them has none.
- `daily` is the last 30 UTC days, oldest first, today last: accounts and
  guests made that day that still exist, records started and finished, and
  the accounts that sat in a game started that day. `guests.created` counts
  the same way: a purged guest is not counted. `decks` counts players' own
  decks; `avg_secs_30d` is the mean length of the games finished in the
  last 30 days (`0` for none); `uptime_secs` how long this process has
  served.

### Process and database metrics

**The server** (`GET /admin/metrics`, `crates/baylee-gateway/src/metrics.rs`)
reports what the machine is doing, sampled every 5 seconds into a
ring of the last hour (720 samples) in memory, nothing written and nothing
per person. `{"at", "interval_secs": 5, "keep": 720, "platform", "cores",
"process_uptime_secs", "host": {"uptime_secs", "mem_total", "disk_total",
"disk_path": "/", "load": [1m, 5m, 15m]}, "now": <sample>, "history":
{"at": [unix secs…], "cpu", "load1", "mem_used", "disk_used", "net_in",
"net_out", "sockets", "requests"}, "games": [{"game_id", "pid", "cpu":
[…], "rss": […]}]}`. A sample is `{"at", "cpu"` (the share of all cores
busy over the interval, 0–1), `"load1", "mem_used", "disk_used", "net_in",
"net_out"` (bytes a second over every interface but loopback), `"sockets"`
(this process's open sockets), `"requests"` (a second, on the public
routes; the console's own are not counted), `"games": [{"game_id", "pid",
"cpu"` (cores used, 0.5 is half a core), `"rss"}]}`. The columns of
`history` are the ring's samples oldest first, one value per sample;
`games` are the engine processes of the latest sample, each with its
column over the whole ring (`null` where a sample did not have it). The
host is read off `/proc` (`/proc/stat`, `/proc/meminfo`, `/proc/loadavg`,
`/proc/net/dev`, `/proc/uptime`, `/proc/self/fd` and `/proc/<pid>/stat`), so
those fields exist on Linux and are `null` elsewhere (a developer's macOS);
the disk (`statvfs` on `/`), the process uptime and the request rate are
answered everywhere. A rate is the difference between two ticks, so the
first sample of the process, or of an engine, has none; a counter that
went backwards reads as zero. Which games: those whose engine runs on this
machine (`engine_local`) and said its process id in `EngineHello.pid`
(field 4, sent by `baylee-engine-server` as `std::process::id()`; 0 or an
engine on another machine is read nowhere). **No protocol bump** for the
field, as for `GameRecordChunk` above: only an engine sends it and only a
gateway reads it, and an older engine says 0.

A sample also says what the gateway's own process uses
(`gateway_cpu` in cores, `gateway_rss`), how long its database took to answer
`SELECT 1` and how many of its connections are busy (`db_ms`, `db_busy`; never
two such questions at once), the frames and bytes a second between engines and
players (`frames`, `frame_bytes`), the mean time a game took from a player's
answer to its next frame (`answer_ms`), and per game the same three in `relay`
(`[{"game_id", "frames", "bytes", "answer_ms"}]`). `history` has a column for
each but `relay`, and `host.db_size` is the database's size, read every ten
minutes. An engine on another machine is measured by its agent, which sends its
engines' processor time and memory every five seconds (`EngineUsage`, envelope
field 54, at most 512 engines a message; an older gateway passes over it, and a
gateway hears nothing from an older agent and shows no number). Nothing is
counted inside an engine. A test keeps the sampling cost on each side
below one percent (see [measurements](../history/2026-12-23-sampling.md)).
`?since=<unix secs>` answers only the samples after that moment, and
`?game=<id>` only that game's column.

### Sets and accounts

**The pool** (`GET /admin/sets`, `crates/baylee-gateway/src/sets.rs`):
how far this build is through each set, from one source of truth in two
halves the gateway already links, the ledger (`baylee_cards_index::ROWS`,
every card of the corpus with the set it was first printed in) and the
compiled pool (`baylee_cards::pool::rows()`); no file is committed to say
it. `{"at", "version", "corpus"` (ledger rows), `"pool": {"cards",
"implemented", "partial", "unimplemented", "absent"}, "sets": [{"code",
"position", "total", "implemented", "partial", "unimplemented",
"absent"}]}`, sets in the ledger's order, which is release order by first
printing; a set counts the cards *first printed* in it, so it is smaller
than Scryfall's page for any set with reprints; `absent` is a ledger row
with no pool card at all, `unimplemented` a compiled stub. `GET
/admin/sets/{code}` (any case) is the same row with `"cards": [{"index",
"name", "coverage", "note", "type_line", "scryfall_id", "oracle_id"}]` in
ledger order; `coverage` is one of the four, and an absent card has no
`scryfall_id` or `type_line`. The id is for the admin's browser to build
a picture's address from itself ([the Scryfall rules](../legal/images.md)): the gateway serves
no card image here.

**People** (`/admin/live`, `/admin/accounts`). These name accounts by
handle (`Name#tag`),
username and id. They never answer a password hash, a token or its hash,
an e-mail address (only whether there is one and whether it was
confirmed), a deck's cards or a record's bytes (`baylee_db::console`).

- `GET /admin/live`: `{"at", "players": [{"id", "handle", "guest",
  "in_lobby", "playing", "waiting"}], "tables": [{"id", "name", "state",
  "host", "host_id", "created_at", "locked", "rematch", "decide_secs",
  "engine", "engine_local", "agent", "seats": [{"seat", "kind", "ai",
  "account_id", "player", "guest", "bridge", "bridged_by", "deck",
  "format", "ready", "team"}]}], "agents": [{"id", "name", "local",
  "capacity", "games"}]}`. `players` is every account with a lobby socket
  open or a chair at a waiting or running table; `playing` and `waiting`
  are the table's id. `tables` are the waiting rooms first, then the
  running games, newest first. `locked` says whether a room has a
  password, never what.
  Also `since` for a player (when their first socket of this visit opened;
  absent for somebody who is only seated) and `watching` (the games they watch
  as spectators); for a table its `kind` (`room`, `ranked`, `adventure`,
  `challenge`, `tower`, `lab` or `draft`), `started_at`, `spectators`, the
  `formats` it admits (Scryfall's keys; empty for any) and what a draft `opens`;
  for an agent
  the machine's `cores`, `cpu`, `mem_total` and `mem_used`. `since` is kept in
  memory for as long as the visit lasts and nowhere else.
  Drafts are among the tables from 0.5.1 on, with the draft's id: `state` is
  `waiting` until it begins and `drafting` from then on, and the matches of its
  players are running games beside it.
- `GET /admin/accounts`: `{"total", "online", "accounts": [{"id",
  "username", "display_name", "tag", "handle", "guest", "created_at",
  "has_email", "confirmed", "lang", "terms_version",
  "decks", "games", "sessions", "active_at", "in_lobby", "playing",
  "online"}]}`. `games` counts the records the account sat in; `sessions`
  its live sessions; `active_at` its latest session's expiry less the
  session's lifetime, the last renewal: the account was active then, or
  up to a renewal interval (6 hours, a guest's a day) later. No
  sign-in time is stored, so this is the closest the store can say.
- `GET /admin/accounts/{id}`: the same row, `in_lobby`, `online` and
  `table` (`{"id", "name", "state"}` of the table it sits at, or `null`),
  with `confirmed_at`, `terms_accepted_at`, `deck_list` (`[{"id", "name",
  "format", "cards", "version", "updated_at"}]`, newest change first;
  `cards` sums the main deck's lines' counts) and
  `recent_games` (the latest 25: `[{"game_id", "started_at", "ended_at",
  "complete", "seat", "chairs": [{"seat", "player", "guest"}]}]`, a chair
  no account holds, the house's or a deleted account's, with `player`
  `null`).

### Acting on an account

Find a player or guest with `GET /admin/accounts?q=`. The console can
ban or delete the account (`crates/baylee-gateway/src/moderation.rs`,
migration `m20261012_000016_account_moderation`).

#### Who a report can find

The **sender** of a reported chat message can be found; the **reporter**
never. A moderator must be able to act on reported content,
and the sender's tag is public in every handle anyway: the gateway adds
`client.chat.sender_tag` (the tag in hex, as a handle draws it) to the
forwarded report only when the message's signature and key checked
(`verified`), because an unverified report could name anyone, and the
feedback UI's *Find sender's account* opens the accounts filtered by
`GET /admin/accounts?tag=`, where the admin can ban. The reporter reaches
the service as the keyed pseudonym only, and no route of the service turns
it back into an account (the gateway's operator, who holds the key, can). Every act is a change, so it names its admin
(`X-Baylee-Admin`) and is an audit line on `baylee_gateway::audit`:
`action=account.ban` (with `until` and whether it is a guest),
`account.unban`, `account.delete`, `game.close`, `table.close` (a waiting room)
or `draft.close`, the admin and the account's, game's or draft's id; **never a token or a ban's reason**, which may name a
person. There is no password to reset: accounts are Baylee Central's. A domain refusal is `400`, `404`
or `409`, never `403`, which the feedback service reads as its token
refused.

- **Ban** (`PUT /admin/accounts/{id}/ban {"reason", "until"?}`): `reason`
  1–500 characters, one line; `until` an RFC 3339 moment in the future,
  absent or `null` for good (`400` otherwise). Replaces any ban the
  account had; `200 {"ban": {"reason", "until"}}`, `404` for no account.
  The account leaves every room and game, its sockets close and its
  unredeemed chair tickets are spent, as a deleted account's are
  (`account::forget_accounts`): a running game plays on, the house
  taking the chair when the reconnect window runs out. A registered
  account's sessions are deleted with the ban. **A guest keeps its
  session**, which is the guest: it is refused while the ban holds and is
  not renewed, so the guest is purged when it lapses (30 days) unless the
  ban ends first. A guest can of course come back as a new guest; a ban is
  for accounts.
- **What a banned player is told**: their sign-in here (`POST
  /auth/central/login`, after Central proved the account), and every
  request of a banned guest's session, `POST /ws-ticket` and the lobby
  socket included,
  answer `403 {"error": "This account is banned until
  2026-10-20T18:00:00Z. Reason: …", "ban": {"reason", "until"}}` (`until`
  `null` and "This account is banned. Reason: …" for good). The sentence is
  English for a client that reads only `error`; the client says the parts
  in its own language (`client_core::lobby::ban_sentence`). A ban whose end
  has passed is no ban, read so at each request; it stays on the row until
  the next ban or an unban.
- **Unban** (`DELETE /admin/accounts/{id}/ban`): `204`, `404` for an
  account with no ban (lapsed counts as one).
- **Delete** (`DELETE /admin/accounts/{id}`): `account::depart` with
  `store::delete_account`, exactly the player's own `DELETE /account`
  (`accounts.md` §"Deleting an account": the cascade, the pictures
  nobody claims, the chairs and sockets); `204`, `404` for none.
- **In the console's rows**: `GET /admin/accounts` and `/admin/accounts/{id}`
  carry `reset_pending` (the account's `must_change_password`: named so
  that no field of the console's answers says "password") and `ban`
  (`{"reason", "until", "at", "by"}`,
  only while in force, else `null`).

`PROTOCOL_VERSION` and `VIEW_VERSION` do not move for this: an HTTP route,
a refusal with additive fields, and a column, as for chair tickets. A
client from before it shows the `error` sentence of either refusal, which
says what happened in English.

### Acting on a game

`POST /admin/games/{id}/close {"reason"}` (1–200 characters, one line)
ends a running game the way games end, through its engine and never by a
process killed by hand: `404` for no such table, `409` for one that is
neither being played nor one §"Closing a waiting table" closes. The gateway sends the game's engine
`CloseGame { game_id, reason }` (envelope field 38, engine link only). The
engine (`EngineRunner::close`) sends every attached seat and the
spectators `GameClosed { reason }` (field 39), the rest of the record as
its last piece, and `GameEnded` with no winners and the reason `closed by
an admin`; the gateway then ends the game and stops the engine as for any
other end. The answer says what came of it: `202` once the game ended by this
order, and only then is there an audit line; `409` when it had ended by its
rules before the order came, whose result stands, or when another order for it
is on its way; `504` when the engine has not answered within seven seconds,
which changes nothing about the order. The rules are not asked: nobody won or lost, nothing is
journaled, and the record ends where the game was closed. An engine that
has not ended the game after two minutes, or a game with no engine attached,
is ended by the gateway itself, as a lost engine's is; one that sent the last
piece of its record has as long again, for its `GameEnded` is next on the link. A ranked match two hosts run together
is `409`: one of them cannot end it for both. An administrator's client asks
for the same, for fewer kinds of game, through `POST /manage/games/{id}/close`
(`orders.md` §"Administration from the client").

The client shows `GameClosed` on the end screen: "The game was ended",
and under it "An admin ended it: <reason>" (`HostMessage::Closed`), with
the end screen's way back to the lobby. `PROTOCOL_VERSION` does not move,
as it did not for `AiLog`: a client or engine from before these messages
decodes an envelope with no message and passes over it (that client sees
its table's socket go quiet and the game marked over in the lobby).

### Closing a waiting table

The same call closes a table that has no engine yet (
`crates/baylee-gateway/src/moderation.rs`): a waiting room of the lobby, a
rematch room among them, and a draft, which goes by its own id. It takes the
same reason, answers the same `202` and leaves an audit line of its own
(`table.close`, `draft.close`), without the reason.

- **At once.** The table is in no list any more, its invites are closed, and
  joining, starting or picking there finds none. A seat bridge or a hosted model
  in a chair is let go.
- **A draft** goes whether it waits or is being drafted. The matches its players
  are in by then end with it, each through its engine as above.
- **What else waits is left alone** (`409`): a ranked match, a challenge, an
  Adventure encounter, a Tower run and a table of the lab wait for what made
  them. Such a table can be ended once it is being played, by the rules for its
  kind.
- **A start in the same moment** has one of two results, for both take the
  lobby's lock. Either the room is closed and the start is refused, or the game
  began and is ended as a running one. The table is closed after a `202` in both.
  A start that fails afterwards does not bring a closed room back.

### A table an administrator closed

There is no socket to a waiting room, so the lobby's listing says it. For two
minutes the listing of everybody who had a chair there, answered for a seat
bridge there or was its host carries
`closed`: `[{"id", "name", "reason"}]`, pushed or asked for. Nobody else's does,
and it is absent when there is nothing to say. It is kept in memory only. The
client tells its player each table once, gives up the chair it waited in and is
back in the lobby. As with `removed`, it never concludes this from a table that
is merely gone. An older gateway never says it, an older client passes over it,
and `PROTOCOL_VERSION` does not move.
