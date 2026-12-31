# Who hosts the game

[Documentation](../README.md) › [Protocol](../protocol.md)

**What this is.** The **normative** contract between gateway, agent and
engine. **For** operators and server authors.

**In short.** The gateway chooses a build. An agent starts it. Each
engine process serves one game or one [replay job](replays.md#the-job).

## LAN party (no gateway)

People on one network play without a gateway. Its messages are not this
protocol's: `docs/play/lan-party.md` is normative for them and
`crates/baylee-party-wire` holds the types. What is the same is a seat: a table
of a LAN party speaks to a seated client in the `Envelope`s of a gateway's seat
socket, views and questions included, and holds it to the same frame limits
(`baylee_protocol::seatrate`). A change of those messages reaches it by itself.
The releases of host and guest must be the same (`Versions`).

## What the gateway forwards

An agent starts a process for each game. That process runs the live
rules and calls back to the gateway. The gateway also links engine code
for work outside the live seat exchange, including checking Advent
solutions. It can adapt the opening frame of an older challenge.

```mermaid
flowchart TD
    accDescr: The gateway orders a game. The agent starts one engine, which connects back to the gateway for setup and seat traffic.
    G(Gateway) -->|StartEngine| A(Agent)
    A -.->|starts| E{{Rules engine}}
    E -->|EngineHello| G
    G -->|GameSetup| E
```

[The transport schema](../../crates/baylee-protocol/proto/baylee/v1/transport.proto)
defines the fields in tag order.

- `StartEngine` carries `game_id, engine_token, gateway_url, execution, kind`.
- `EngineHello` carries `game_id, token, protocol_version, pid, build, execution, link`.
- The gateway sends `GameSetup`, `SeatAttached`, `SeatDetached`, `SeatFrame`
  and `FlushRecord`. The engine returns `SeatFrame`, `GameRecordChunk`,
  `RecordFlushed` and `GameEnded`.

| Socket | Who proves what |
| --- | --- |
| `GET /agent/ws` | The agent presents `BAYLEE_AGENT_TOKEN` from the gateway configuration. |
| `GET /engine/ws` | The process presents the token for one game. |
| `GET /games/{id}/ws` | The player gets a [ticket](connecting.md#opening-a-socket-tickets) for one seat with its seat token. |

A player's token opens neither of the first two. The engine token is minted
when the game is ordered, handed to the agent, and passed to the process it
starts through `BAYLEE_ENGINE_TOKEN`, never argv. The agent removes its own
control-plane token from that child's environment. The child token authorizes
one game only.

### Choosing a build

**Artifact selection (protocol 48).** The gateway chooses the engine, and the
agent starts it. Before connecting, an agent probes each operator-configured
executable using isolated `--metadata` (5 seconds, 4 KiB, no engine/agent token,
no stdin, discarded stderr, child reaped on success and failure). It advertises
1–16 unique execution identities in `AgentHello.engines`; missing, malformed,
oversized and duplicate capabilities are refused after agent authentication.
`AgentHello.executor` is retained for wire history but no longer selects a host.

Each identity freezes schema/protocol, `standard` / `standard-loops` / `tower`,
build, canonical feature fingerprint, rule pack, card registry and AI generation.
Ordinary games require the gateway release's exact native identity. Retained v1
challenges additionally select their certified build and require the current
static feature/rule/AI contract. Their existing build certificate remains a v1
contract, not a new full-artifact certificate. The agent's capacity is shared
across all installed variants and replay jobs.

`StartEngine.execution` carries the selected identity, never a path, command,
download URL or environment. The agent performs an exact local lookup; no
fallback is permitted. Duplicate game IDs cannot change their assigned artifact.
`StartEngine.kind` is one word for the agent's log alone: which kind of table
the engine is for (`room`, `ranked`, `adventure`, `challenge`, `tower`, `lab`,
`draft`), or `replay`; nothing depends on it.
`EngineHello.execution` repeats compiled metadata, and the gateway checks every
field and `build` against its reservation after authenticating the per-game token
and before sending private setup. `GameSetup.execution` repeats that reservation;
the executable checks it before constructing a session. A hosted record includes
the identity in its header; missing metadata remains readable in legacy records.
Replay selection reads only bounded header routing metadata (2 MiB inflated),
preserving legacy loop policy and refusing an incompatible advertised artifact.

These checks establish compatibility and catch a stale/replaced executable. They
are not remote attestation and cannot prove a hosting operator honest. Gateway,
agent, engine and clients must all speak the current `PROTOCOL_VERSION`; no
old-agent fallback exists.

An authenticated challenge `SeatGrant` includes optional `challenge`, the public
task UUID as sixteen bytes. Ordinary `POST /lobby/games/{id}/seat` recovery returns
the same context. Other grants omit it. Clients use it to restore the challenge
end screen; it is neither the private attempt identity nor scoring authority.

Tower v2 seat recovery instead includes optional `tower`, the owned expedition
UUID as sixteen bytes. It is mutually exclusive with `challenge`; the client
requires a canonical UUIDv7 game identity and human chair zero, and restores this
context only after the gateway reply's epoch check. Returning from that table
reads the owned run from the Tower authority, never the Central task API. The
direct `/tower/{run}/play` SDK handover binds this optional context to the requested
run and independently confirms the execution through fresh authority reads. Ordinary
games omit both context fields. Neither context grants scoring or progression
authority, and recovery still rotates the authenticated owner's seat token.

### Forwarding a seat's frames

**`SeatFrame{seat, envelope}`** is what makes the routing possible without the
gateway understanding a word of the game: it nests an *encoded* player-facing
`Envelope` and tags it with a seat, so the gateway forwards the bytes it was
handed without decoding or re-encoding them. The player-facing protocol keeps
exactly the shape it had; a client cannot tell it is being proxied.

The engine measures [decision time](clocks.md) from `Session::asked_at`.
The question count stays put when a seat renews its policies or priority
hold. A seat without a socket has no running decision clock.

A rules panic ends one process. The agent reports its exit.

A seat's frames are dropped in the *engine* while it has no socket, not one hop
later at the gateway. That is what keeps a seat's own opening payload first on
its wire: the frames another seat's arrival produced for a player who was not
there yet are gone before they can overtake it. Nothing is lost by it — every
attach once the table is open pumps, a pump re-sends the current view to every
seat that is present, and an attach before then is shown its own view.

### When an assignment ends

If the running gateway loses a live engine before `GameEnded`, it closes
that assignment. [Recovery after a gateway restart](records.md) uses a
new process and the stored record.

Engine ownership also has transport deadlines. An ordered engine must attach
within 30 seconds; an exit before its hello or a failed setup closes that
assignment and releases its agent's capacity. After attachment, an agent's
exit notice does not overtake the engine socket's final record and `GameEnded`.
Status notices are accepted only for games assigned to that agent connection.
An agent silent for 90 seconds loses its control connection. Losing that
connection closes its games and replay jobs; the agent stops and reaps its
own children before redialling. There is no transfer of engines to the new
agent identity. SIGTERM and Ctrl-C likewise stop and reap those children.
A [player's reconnect window](seat-socket.md) and the 24-hour hold on
a paused game run independently.

### Running one

Use [the local stack](../dev/commands.md) for development. Configure
the gateway and agent with the same `BAYLEE_AGENT_TOKEN`. For guest
access the gateway accepts `BAYLEE_AUTH_MODE=guests`.

The agent finds `baylee-engine-server` beside itself (`BAYLEE_ENGINE_BIN`
overrides), reconnects with backoff, and takes `BAYLEE_GATEWAY`,
`BAYLEE_AGENT_NAME` and `BAYLEE_AGENT_CAPACITY` (0 = no limit). The gateway
listens on `127.0.0.1:{PORT}` unless `BAYLEE_BIND` names another address, and
tells an engine to dial `BAYLEE_ENGINE_URL`, which defaults to
`ws://{the bound address}:{PORT}/engine/ws` (loopback when bound to every
interface) — right for a single box, wrong the moment an
agent runs somewhere else. With no agent connected, `POST /lobby/games` answers
`503`: there is nothing to run the game, and handing out a seat token for a
table that will never start would be worse.

### On the same machine: the unix socket

With `BAYLEE_UNIX_SOCKET=<path>` the gateway also serves every route on a unix
socket at that path, beside its TCP port. A file already there is removed
first, and the socket is made `0660`: whoever shares its owner or group may
dial it, nobody else on the host may. An agent on the same machine is then
given `BAYLEE_GATEWAY=unix:<path>`, dials `/agent/ws` on it, and hands its
engines the same `unix:<path>` as `--attach` instead of `BAYLEE_ENGINE_URL`;
the engine dials `/engine/ws` on it. `unix:<path>` names the gateway as a
whole, as an `http://` base does, and `baylee_protocol::unix_socket` is the one
reader of that spelling. The secrets are unchanged: the socket's permissions
are a second fence, not a replacement for `BAYLEE_AGENT_TOKEN`.

An agent that came in on the socket is **local**, and so is every game it is
ordered to run; the game keeps that provenance after its agent has gone.
Losing the agent's control link closes its assignments, and the agent stops
and reaps its engines before reconnecting. `/health` counts only still-running
local games in `games.local_running`. A graceful deploy or reboot must hold
new admission and drain those games **before** stopping their agent. Stopping
the agent is not a way to drain games without interruption. Replacing this
machine's agent and engine binary does not end a game an agent elsewhere is
running. Replacing the gateway closes every engine link. The new gateway
can [recover a running game](records.md#recovering-a-running-game) from
its stored record. Drain games first to avoid interrupting play.

### Holding admission during a deploy

`BAYLEE_ADMISSION_HOLD` names a file (an absolute path; anything else refuses
startup). While that file exists, whoever made it, the gateway orders no
engine from any agent: `POST /lobby/games` for a one-tap game, a room's
`/start` and the room a rematch starts all answer `503` with "the server is
being updated: …", and nothing is left half-started. Games already running
go on; rooms still open, fill and get ready. `/health` says `admission:
"held"`. The file is looked at on every start (one `stat`), so it needs no
signal, and it outlives the gateway's restart, which is the point: a deploy
with deploy hooks (`docs/release/deploy-hooks.md`) places it before it drains
every agent's games, and lifts it only after its last hook has passed, so the
new gateway admits nothing before then either. A file that cannot be looked
at (anything but "not found") counts as held. A game the gateway started just
before the file appeared is already counted in `games.running` when the
hold is visible: the lobby marks a game playing before it asks for an engine,
and the check comes with the asking.

Put the file somewhere root owns and the gateway's service user may read
(`/var/lib/baylee-deploy/admission-hold`, say), not under a `RuntimeDirectory`
the gateway's unit removes when it stops.
