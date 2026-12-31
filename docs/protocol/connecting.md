# Connecting to a gateway

[Documentation](../README.md) › [Protocol](../protocol.md)

**What this is.** The **normative** handshake, version checks and refusal
codes. **For** clients, operators, agents and engine hosts.

**In short.** Check the gateway's identity and buy a fresh ticket for
each player socket. A refusal tells the client when to stop retrying.

## Is it up? (`GET /health`)

Unauthenticated, and it has to be: a monitor that needs a token is a monitor
nobody wires up. There is nothing in the answer to protect — no token, no
account name, no store path, no configured URL — and the e2e suite asserts
that by *value*, not by field name, so a field added later cannot smuggle a
secret back in under another spelling.

```json
{
  "ok": true,
  "database": true,
  "catalog": { "state": "ready", "cards": true, "projection": true },
  "agents": { "connected": 1, "games": 2 },
  "admission": "open",
  "maintenance": null,
  "games": { "players_online": 3, "running": 2, "local_running": 2, "kept": 2, "bridged": 0, "engine_revisions": ["257eed7a28df650934f50d4ff2557933d25ad713"], "waiting": 0, "seats_awaiting_engine": 0 },
  "version": "0.1.0+build.1057 (257eed7a28)",
  "commit": "257eed7a28df650934f50d4ff2557933d25ad713",
  "built_at": "2026-09-19T15:58:27Z",
  "dirty": false
}
```

`games.kept` counts the running games a restart of the gateway brings back
(`keep::resumable`: kept in its database, their engine attached or awaited),
`games.bridged` those with a chair a seat bridge or a hosted model sits
in, and `games.engine_revisions` names the source revisions of the engine builds
the running games play on, sorted: a deploy that keeps games
(`docs/release/deploy-hooks.md`) goes on while every running game is kept and
none is bridged, and keeps those builds installed.

**The status code carries exactly one question: the database.** `200` when
`ping` succeeds, `503` when it does not, and nothing else moves it.
`DATABASE_URL` is required, so a gateway whose database has gone away keeps
its port open and its log quiet while answering every route that matters with
a 503 — that is the one state this process cannot work around, and the one
this route exists for. Measured against a live gateway with Postgres paused:
`200`, `503`, `200` again on unpause.

Everything else is a field and never a code. **A gateway with no agent
connected is not unhealthy** — it hosts no games (`POST /lobby/games` answers
`503`, see [hosting](hosting.md)) and is otherwise correct, which is a
legitimate thing to be running and is what the e2e suite spawns three dozen
of. So `agents.connected: 0` is reported rather than escalated.

An Adventure-enabled gateway also reports `"world":{"online":true,"workers":2}`.
The count measures attached simulation sockets. Only the realm can declare
that it has accepted enough workers to open for play. A missing or recovering
realm leaves the health status code unchanged.

`catalog.state` is four values because they want four different things done
about them, and collapsing them to a bit hides the third:

| state | what it means | what to do |
| --- | --- | --- |
| `off` | the catalog's own schema could not be applied — most often a `unaccent` extension the role may not create | fix the grant; games still run |
| `empty` | reachable, nobody has ingested | `baylee-catalog ingest` |
| `projection_missing` | a full `cards` beside an empty `card_search` — **answers every search with nothing and errors at nobody** | `baylee-catalog project` |
| `ready` | both present | nothing |

Every probe is bounded at two seconds, because a health route that hangs is
worse than one that says "down": a monitor blocked on a socket reports
nothing, and nothing is indistinguishable from not-yet-scraped. The catalog
half is two `EXISTS` rather than `count(*)` — 0.61 ms against 7.47 ms on an
118 609-printing catalog, and only the count grows with the table.

`maintenance` is the one an administrator planned, `{"begins", "ends"}`, or `null`
(`orders.md` §"More of the administration from the client"); no deploy
reads it.

`admission` says whether a new game may start (`hosting.md` §"Holding
admission during a deploy"): `open`, `held`, or `unmanaged` when the
gateway has no `BAYLEE_ADMISSION_HOLD`. A gateway from before the field
omits it.

`version`, `commit`, `build`, `built_at` and `dirty` are the same
`baylee_build` constants `GET /source` and `GET /info` serve, written by one
function for all three, and a test pins the routes equal so a second spelling
cannot be introduced and drift.

**Wait on this route, not on the port.** An open port only says that `bind`
succeeded. It happens to be a sound readiness signal for this process — `main`
binds last, after the database and the catalog — but that is an accident of
ordering, and it stops being true the day somebody binds earlier to shorten
startup. Note also what it is *not*: a slow start is a slow start, and the
e2e harness waits 30 s rather than 5 s because five worktrees share one CPU
here and a gateway starting beside a compile needs longer than five seconds.

## Which gateway is this? (`GET /info`)

What a client asks before it saves a gateway, unauthenticated because there
is no account yet:

```json
{"name":"Baylee EU","version":"…","commit":"…","build":"…","built_at":"…","dirty":false,
 "protocol_version":…,"view_version":…,"source":"https://github.com/AceVik/baylee",
 "registration":"open","guests":true,"auth_mode":"mixed","impressum":"https://example.org/impressum"}
```

- `auth_mode` is who comes in: `guests`, `central` (Baylee Central's
  accounts) or `mixed`, as the console or `BAYLEE_AUTH_MODE` chose it, and
  with nobody's choice `central` where the gateway is linked to Central and
  `guests` where it is not, and `guests` is whether its door is open
  (`docs/central-login.md` §"Who a gateway lets in").

- `name` is `BAYLEE_GATEWAY_NAME`, trimmed. It is **absent** when unset, and
  the client names the gateway by its address. It is at most 64 characters,
  and a name with a control character or a bidirectional override refuses
  startup. The client still treats it as untrusted text: it caps and strips
  it again before showing it, because a gateway built elsewhere made no such
  promise.
- The build fields are `/source`'s and `/health`'s.
- `protocol_version` is the envelope a seat socket speaks (`baylee_protocol`)
  at every table this build began, and the one this gateway holds an agent
  and the social socket to; a game an older build began and goes on with
  after an update speaks that build’s [protocol](#which-side-checks-the-protocol).
- `view_version` is the view shape **this gateway's build** was compiled
  with. The gateway never decodes a view, and an engine says only its
  protocol when it attaches, so the number describes the engines of new games
  only because they run this build. It is the early warning; the check that
  decides is still the client's own, on a game's first `GameStatic`.
- `source` gives the same address as `/source` for the AGPL section 13
  offer. It is `BAYLEE_SOURCE_URL` for a
  fork that publishes elsewhere, else the repository the build came from. An
  address that is not `http://` or `https://`, is over 200 characters, or
  holds whitespace, a control or a bidirectional character refuses startup.
  The client keeps only an address that is plainly one, and drops rather
  than cuts anything else (`gateway_info::GatewayInfo::source`). Its front
  door draws it under the Fan Content notice, and draws the client's own
  repository instead while the gateway has not said.
- `terms` is the version of the terms of use a player accepts here, or
  `null` on a gateway without terms (`accounts.md` §"Terms of use").
  It is one version for every language the terms are in.
- `impressum` is the operator's legal notice (Impressum), `BAYLEE_IMPRESSUM_URL`,
  or `null` when unset: each gateway is run by someone, and
  each may have its own notice, as it has its own terms. It must be
  `https://` with a host (no user before it), at most 200 characters, with
  no whitespace, control or bidirectional character, or the gateway refuses
  to start. No separate privacy address: the terms carry the privacy
  notice. The client keeps it only when it passes the same check
  (`gateway_info::legal_address`) and draws it as a link with the host it
  opens in sight (`Legal notice (Impressum) · example.org`) on the front
  door's About, the terms sheet and Settings → Network; it opens only on
  the player's click, in the system browser, and only that address. Absent
  from a gateway older than the field.
- `registration` is who may come in new: `open` or `off`
  (`accounts.md` §"Who may come in new (BAYLEE_REGISTRATION)"); a gateway
  from the closed beta may still say `invite`. `guests` is whether it takes
  guests. Older gateways can omit both fields. The gateway list shows
  these choices before the player saves a gateway. `GET /auth/config`
  says the same for the form.
- `replays` is `{"version": 1}` (the tape's version) where the gateway
  replays the hosted games an account sat at (`replays.md` §"Replays"),
  `null` where `BAYLEE_REPLAY_JOBS=0`. Absent from a gateway older than
  replays.

## Refusals

Any refusal from a gateway or Baylee Central may say why, in a form a client
understands. A server chooses a **reason**, never a
sentence: the client says a known reason in its own words and offers its own
action. A server may be hostile, so nothing in a refusal can phish, and nothing
in one is a link the client follows.

| Field | Rule |
| --- | --- |
| `code` | Required, `[a-z0-9_]{1,32}`. Stable: a code never changes meaning. |
| `min_version` | Optional, three dot-separated numbers and at most a `-` or `+` suffix of `[0-9A-Za-z.+-]`, 32 bytes in all: the lowest client that would be let in. Dropped if it breaks the rule, so it can carry neither words nor a host name. |
| `until` | Optional, Unix seconds: when this ends. |
| `text` | Optional, plain text, at most 200 characters, never markup. |

| `code` | Means | The client's action |
| --- | --- | --- |
| `update_required` | This client is too old. | Its own updater, which needs no sign-in. |
| `maintenance` | Closed for now. | Try again later. |
| `banned` | The account is banned here. | None. |
| `terms` | Terms of use come first. | Its own terms sheet. |
| `session_ended` | The session ended. | Sign in again. |
| `busy` | Too busy just now. | Try again in a moment. |
| `updating` | A newer release has waited two hours for games a restart would end: no table with a language model, no Tower run and no challenge begins before it is installed, and no replay is made (`503`). Other tables open as ever. | Try again later. |
| `continued_elsewhere` | A browser brought a cookie whose value was already replaced (`POST /auth/browser/resume`, `401`): its sign-in went on with another holder. | The page says so; signing in again ends the other one. |

A client treats any other `code` as unknown and shows a plain sentence of its
own, so a new code needs no client release. `baylee_protocol::refusal` is the
one reader: `Refusal::read` and `Refusal::cleaned`.

**What a client does with `text`.** It removes control, direction and invisible
characters and quotation marks, keeps one line, and shows it after its own
sentence, labelled as the server's. The plain `error` beside a refusal, or without
one, is held to the same rule unless the client knows the sentence as its own: an
unknown sentence reads as `text` of an unknown code would, so that field is no way
round this one. A ban's reason, a table's `Error` and a `GameClosed` reason are
cleaned as `text` is. It ignores `text` entirely for `update_required` and `terms`: "update
required, download it from …" is what a hostile gateway would write, so those
two have only the client's words and the client's action. No field names a
destination; the updater's source and the terms sheet are built in.

**How it travels.**

- HTTP: on any status but 200, `Content-Type: application/json` with a `refusal`
  object, in a body of at most 1 KiB (a client reads no more). A gateway's sits
  beside `error`, for a client that reads only that. A bare `426` means
  `update_required`.
- `HelloAck`: the same fields in `refusal`. A gateway says `update_required` only
  to a client older than itself; to a newer one it says nothing an update of that
  client would answer.
- A socket closed for a refusal: close code `4000`, the `code` as its reason, which
  is why a code fits a close frame. `text` does not travel this way.

## Which side checks the protocol

The gateway checks. Every peer says which protocol it speaks when it
connects, and the gateway compares that number with the one it is held to:
an agent and the social socket with the gateway's own `PROTOCOL_VERSION`, an
engine, a seat socket and a spectator with their **table's**. A table speaks
the protocol of the engine build it was given (`LobbyGame::protocol`, the
`protocol` of its execution identity), which is the gateway's own for every
game this build began. Nothing compares a client with an engine directly:
each was compared with the table, so two that both got in speak each other's
protocol.

Each mismatch closes the socket after one refusal.

- **Agent.** After the agent token, compare `AgentHello.protocol_version`
  with the gateway. Send `Error{code: 1, message}`. The unregistered agent
  logs the error and retries on its back-off.
- **Engine.** After the game token, compare `EngineHello.protocol_version`
  with the table. Send `Error{code: 1, message}`. The game leaves the
  listing, the agent receives `StopEngine` and the process exits with the
  message.
- **Seat or spectator.** After the ticket and before telling the engine,
  compare `&protocol=` with the table. Send
  `HelloAck{protocol_version: <the table's>, compatible: false, message}`,
  with `refusal: update_required` for an older client. The client stops.
- **Social.** After the ticket and a live session check, compare
  `&protocol=` and `&social=` with the gateway. Send
  `{"t":"refused","why":"protocol","message":…}`. The client stops
  dialling [chat](social.md). A game in progress continues.

### Reading a refusal

- **One sentence for all of them**: `baylee_protocol::version_refusal`
  ("this gateway speaks …") and `table_refusal` ("this table speaks …"), and
  it names both numbers: a mismatch is fixed by knowing which side is behind.
- **0 means "says none".** Proto3 cannot tell a peer that sent 0 from one
  built before the field existed, so 0 is refused with a sentence of its own
  ("does not say which protocol it speaks") rather than as a version.
- **Every seat-socket dialer builds its path with
  `baylee_protocol::seat_socket_path`**, the client and the gateway's tests
  alike, so none can leave the parameter out, and the number is written
  nowhere else.
- **After the secret.** A stranger learns nothing from the refusal that
  `GET /info` would not tell it.
- **On the socket, not as an HTTP status.** A browser's `WebSocket` shows a
  script neither the status of a refused upgrade nor its body, so the
  refusal is a frame on an accepted socket.
- **An engine's refusal ends its game.** The agent would start the same
  binary again, so the game does not wait for another engine.

The client reads a `HelloAck` that is not compatible as final: the host's
link becomes `LinkState::Refused{table}`, set in the same poll that drains
the frame and the close behind it, so the retry schedule never sees a closed
socket it could dial again. The player is told which side is behind, without
numbers: "Your client is out of date: update it to join." when the table's
protocol is newer, and "This table runs an older version than your client."
when it is older. The gateway's sentence, with both numbers, goes to the
client's log.

**A game goes on on the build that began it** (`docs/history/2026-12-30-proposals/games-survive-restarts.md`).
Gateway, agent and the newest engine-server share one `PROTOCOL_VERSION`,
and every new game is put on that engine. An agent may keep older engine
builds installed beside it (`BAYLEE_ENGINE_BINS`, `docs/dev/environment.md`):
it advertises them (`Identity::hostable`: well formed, of its protocol or an
older one, never a newer one), and the gateway orders one only for a game
its record says that build played, resumed after a restart. Its table then
speaks that build's protocol, so a client that has not updated yet goes on
with it, and one that has is told the table is older. A ranked duel goes on
the same way, on one gateway or on two. New ranked duels,
challenges, Tower runs and replay jobs are held to this build's protocol, as
before. A seat bridge or a hosted model chair speaks its own build's
protocol, so one newer than its table is refused like a client.

### Engine link revisions

What an engine and a gateway say to each
other (`EngineHello` to `GameClosed`, the agent's orders, and the arguments,
variables and `--metadata` probe an engine is started with) may gain a
field, a message or a case, and never change one it has: an older engine
must read what this gateway sends it, and this gateway what it sends.
`crates/baylee-protocol/tests/engine_link.rs` holds every field of
`transport.proto` to `engine_link.txt` beside it, and the agent's tests hold
how an engine is started. `EngineHello.link` says which revision an engine
speaks (`ENGINE_LINK`): from 1 it resumes a game from its record, and a
restored game is not given to an engine below that (it would start the game
anew), which ends the game with "this engine cannot pick a game up from its
record"; from 2 it knows a spectator nobody is told of
(`SpectatorsChanged.unseen`, `watching.md` §"Watching as an administrator"),
which a game on an engine below that does not get; from 3 it sends an
administrator who follows the game what the table hides (`AdministratorFrame`,
`watching.md` §"What the administrator sees"), and below that they see what a
spectator sees. Link 4 adds recovery for ranked duels on one host. Link 5
adds table modes. Link 6 adds Archenemy with a shared turn for allies.

A client that predates the check says no protocol and is refused. It
does not know `HelloAck`, so it sees a socket that closed, dials again on its
schedule and gives up as unreachable. A client that is already shipped cannot be
taught more than that.

`Hello` is gone and its field reserved. Nothing ever sent it, and a seat
socket is checked at the upgrade, before there is a frame to say hello in.

## Opening a socket: tickets

A token in the address alone gets `401`. See the [expired transition
window](../history/2026-10-31-socket-tickets.md).

A browser cannot set a header when opening a WebSocket. A client gets
a **ticket** with an ordinary request, which can carry a header. Keep
the bearer out of addresses because proxies can record them.

| step | call | answer |
| --- | --- | --- |
| buy a lobby ticket | `POST /ws-ticket` `{"socket":"lobby"}`, `Authorization: Bearer <session>` | `{ticket, expires_in}`; `401` for a session the gateway does not know |
| buy a seat ticket | `POST /ws-ticket` `{"socket":"seat","game":"<id>"}`, `Authorization: Bearer <seat token>` | `{ticket, expires_in}`; `401` for a seat token that is not this game's (or not any more), `404` for no such game |
| open the lobby feed | `GET /lobby/ws?ticket=…&q=&offset=&limit=&waiting_only=` | the feed |
| open a seat | `GET /games/{id}/ws?ticket=…&protocol=…` (`baylee_protocol::seat_socket_path`) | the table |
| buy a social ticket | `POST /ws-ticket` `{"socket":"social"}`, `Authorization: Bearer <session>` | `{ticket, expires_in}`; `403 {"error":"this gateway has no chat"}` with `BAYLEE_SOCIAL=off` |
| open the social socket | `GET /social/ws?ticket=…&protocol=…&social=…` (`baylee_protocol::social::social_socket_path`) | friends and chat (`social.md` §"Friends and chat") |

What a ticket is (`crates/baylee-gateway/src/wsticket.rs`):

- **Random**: 256 bits from the OS, hex. The gateway keeps only its SHA-256.
- **Single use.** The upgrade that shows it removes it before anything else
  is checked, so it is spent even when that upgrade is refused, and a second
  use fails.
- **Bound** to what bought it. A lobby ticket opens only `/lobby/ws`, and
  only while the session that bought it still stands: signed out, lapsed or
  its account deleted since, it opens nothing. A seat ticket opens only its
  own game's `/games/{id}/ws`, as the seat it was bought for, and only while
  that seat's token is still the one that bought it: a seat handed out again
  (`POST /lobby/games/{id}/seat`) is not opened by a ticket its old token
  bought. A lobby ticket opens no seat and a seat ticket no lobby.
- **Short-lived.** `BAYLEE_WS_TICKET_SECS` defaults to 45 seconds.
  It accepts whole seconds from 1 to 600. Anything else
  (0, more than ten minutes, not a number) refuses startup. At exactly
  `issued + lifetime` it is dead. The lifetime only matters for a ticket
  nobody used: a used one is dead at once.
- **In memory only**, never in the database. Each holder (a session, or a
  seat token) has at most 8 unspent tickets, the oldest giving way to a new
  one; the whole gateway holds at most 65 536, sweeps expired ones every
  minute and when full, and answers `503` past that.
- **Never logged.** Neither the ticket nor the bearer that bought it is a
  field of any log line; `e2e_ws_tickets::no_secret_reaches_the_log` runs
  the gateway at `debug` and looks.

**A refused ticket** is `401` with `{"error":"ticket expired or used"}`
(`baylee_protocol::TICKET_REFUSED`), the same sentence whether it was
unknown, spent, expired or for another socket: a stranger learns nothing
from which, and a client can tell it from every other `401`. The reason is
logged at `debug`, without the ticket.

**The client** buys a fresh ticket before every dial, the first and every
reconnect (`baylee_client_core::wsticket::TicketDial`). An upgrade that
fails before the socket opened is taken for a stale ticket: the client buys
another and dials again at once, at most twice
(`STALE_TICKET_RETRIES`), and the player sees nothing. A browser cannot
read why an upgrade failed, so there every failure counts; natively too,
for one rule on both platforms. After that the dial gives up and the
ordinary reconnect schedule (`reconnect.rs`, "the gateway is not
answering") takes over. A `401` on the ticket request itself means the
bearer is gone: for the lobby feed the session, and the player is sent to
sign in as after any other signed `401`; for a seat a chair that is not
this client's any more, which is a link that is down.


**`/games/{id}/cosmetics`** is an ordinary request and needs no ticket: it
takes the seat token as `Authorization: Bearer <seat token>`.

### Once a socket is open

A ticket authorizes opening a socket; it does not replace the checks while
the socket remains open. A seat socket resolves its session once, at the door,
and then watches that session's state in memory (`docs/central-login.md`
§"Sessions"). The check after each binary game envelope and before forwarding
it reads the current seat token, that state and the clock, with no network and
no SQL; a view on its way to the client passes the same state. The moment the
session ends the socket closes, in both directions, and that comes ahead of a
frame already waiting. Reclaiming the chair cannot update an older socket's
frozen session.

The final ownership check and engine enqueue share the lobby lock. The session
check precedes that lock, so a frame already checked when a withdrawal occurs
can still be forwarded.

Transport pings and pongs spend the same frame allowance but are not forwarded
to the engine and need no per-frame database check. The flood regression uses
these control frames so database latency cannot pace the test below its rate
limit; it asserts both the burst floor and the elapsed-time ceiling from the
gateway's actual received-frame count.
