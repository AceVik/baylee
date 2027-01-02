# The protocol

[Documentation](README.md) › [Architecture](architecture.md)

**What this is.** The **normative** reference for gateway routes and game
messages. **For** anyone changing a message, writing a client or checking
what a server learns.

**In short.** A client uses HTTP for the lobby and opens a WebSocket for
each seat it plays. The engine sends that seat a *view* and a *question*.
The client sends an *answer*. The gateway knows the seat and forwards
its answer without decoding the game inside it.

## One game on the wire

```mermaid
sequenceDiagram
    accDescr: A client opens a game and exchanges its seat token for a ticket. The engine connects to the gateway. Once the seats are ready, the engine and client exchange questions and answers through the gateway.
    autonumber
    participant C as Client
    participant G as Gateway
    participant E as Engine
    C->>G: POST /lobby/games
    G->>C: Seat grant
    Note over G,E: An agent starts the engine
    E->>G: EngineHello
    G->>E: GameSetup
    C->>G: POST /ws-ticket
    G->>C: One-use ticket
    C->>G: Open seat socket
    G->>E: SeatAttached
    E->>C: GameStatic and view
    C->>E: SeatReady
    E->>C: Entrance, then Curtain
    loop During play
        E->>C: View and question
        C->>E: Answer
    end
    E->>G: Record chunks, then GameEnded
```

This example starts a game against the house. The engine can connect
while the client is getting its ticket. In a waiting room the host starts
the game separately. Arrows between client and engine travel through the
gateway in a `SeatFrame`. The gateway stamps the seat on the way in.

## The sockets of a game

| Socket | Who opens it and how |
| --- | --- |
| `/lobby/ws` | A signed-in client exchanges its session for a ticket. |
| `/games/{id}/ws` | A player exchanges a seat token for a ticket. |
| `/agent/ws` | An agent presents the gateway's agent token. |
| `/engine/ws` | An engine presents the token for its assignment. |

Keep credentials out of addresses. Use [a single-use ticket](protocol/connecting.md#opening-a-socket-tickets)
for the lobby or seat socket. [Watching](protocol/watching.md),
[chat](protocol/social.md) and [hosted seats](protocol/seats.md) have
their own sockets.

## What a message looks like

Each binary game message contains one protobuf
[`Envelope`](../crates/baylee-protocol/proto/baylee/v1/transport.proto).
`StateDelta` carries the view, `ChoiceRequest` the question and
`PlayerActionMsg` the answer. These payloads use
[`postcard` through `baylee_core::wire`](../crates/baylee-core/src/wire.rs).
Order matters. [Views](protocol/views.md) explains what may be omitted
in JSON and what must occupy a position on the socket.

| Number | What it identifies |
| --- | --- |
| [`PROTOCOL_VERSION`](../crates/baylee-protocol/src/lib.rs) | The game messages two peers understand |
| [`VIEW_VERSION`](../crates/baylee-view/src/lib.rs) | The layout a view reader understands |
| [`RULES_REVISION`](../crates/baylee-core/src/preset/house.rs) | The behaviour recorded in the preset |

[The gateway checks the version](protocol/connecting.md#which-side-checks-the-protocol)
against the table for seats, spectators and engines. A table can survive
an update. Its version need not be the gateway's current one.

## The pages

[Browse the folder](protocol/README.md) · [Generated API](api/gateway.openapi.yaml)

### Getting in

| Page | Look here for |
| --- | --- |
| <a id="opening-a-socket-tickets-294"></a><a id="which-side-checks-the-protocol-271"></a>[Connecting](protocol/connecting.md) | Health, identity, tickets, versions and refusal codes |
| [Accounts and guests](protocol/accounts.md) | Central, guest access, names, terms and deletion |
| [The lobby](protocol/lobby.md) | Route list, decks, artwork, rematches and the lobby feed |
| <a id="booster-drafts"></a><a id="table-modes"></a>[Rooms and drafts](protocol/rooms.md) | Seating, starting, game types and table modes |
| [Ban lists](protocol/bans.md) | Formats, checking a deck and changes to a list |
| [Chairs](protocol/chairs.md) | Deck sets, lab games, seat bridges and MCP |

### Playing

| Page | Look here for |
| --- | --- |
| <a id="leaving-and-losing-the-connection"></a>[The seat socket](protocol/seat-socket.md) | Limits, preparation, reclaiming a seat and leaving |
| <a id="every-seat-is-asked-its-mulligan-at-once-view-version-32"></a>[Clocks](protocol/clocks.md) | Deadlines, guarded answers, stand-ins and resumes |
| <a id="views-as-patches-view-90-protocol-42"></a>[Views](protocol/views.md) | Opening payload, snapshots, patches and resync |
| [Questions and answers](protocol/decisions.md) | Triggers, combat, choices and targets |
| [Casting and paying](protocol/payments.md) | Mana sources, permissions, payment windows and cancellation |
| [What a view says about a card](protocol/view-notes.md) | Individual mechanics and their fields |
| <a id="what-a-policy-answered-view-version-35"></a>[Preferences](protocol/preferences.md) | Standing answers, priority holds and settings |
| [The game log](protocol/game-log.md) | What each seat can read and append |
| [Watching](protocol/watching.md) | Sharing a hand, spectators and administrators |
| <a id="replays"></a>[Replays](protocol/replays.md) | Access, consent and the tape a viewer receives |

### Hosting

| Page | Look here for |
| --- | --- |
| <a id="on-the-same-machine-the-unix-socket"></a>[Gateway, agent and engine](protocol/hosting.md) | Processes, builds, forwarding, deployments and LAN play |
| <a id="gateway-hosted-ranked-duels"></a>[Ranked matches](protocol/ranked.md) | Deck checks, confirmation, two hosts and recovery |
| <a id="hosted-language-model-seats-beta7"></a><a id="who-answers-a-seat-as-it-says"></a>[Computer players](protocol/seats.md) | The house, seat declarations and hosted models |
| <a id="gateway-operator-mcp"></a>[Administration](protocol/administration.md) | Console, operator MCP and moderation |
| [Orders from the client](protocol/orders.md) | Permissions, limits, audit, notices and blocked cards |
| [Catalog and pictures](protocol/catalog.md) | Card text, printings, pool facts and art |
| [Friends and chat](protocol/social.md) | Presence, delivery and reporting |
| <a id="adventure-relay"></a>[Adventure](protocol/adventure.md) | Coordinator, zone workers and players |
| [Tower](protocol/tower.md) | Authority, live play and private host messages |

### Keeping old games true

| Page | Look here for |
| --- | --- |
| <a id="rules-revision"></a>[Rules revision](protocol/rules-revision.md) | Compatibility policy, revisions 1–6 and miracle |
| [Revisions 7–9](protocol/revisions-7-9.md) | Card and engine changes by revision |
| [Revision 10](protocol/revision-10.md) | Suspend and rebound on the stack, rebound of a stolen spell, a mill that is too large, tokens made together, every creature and land type |
| [Records](protocol/records.md) | Exact replay, recovery and mana data |
| [Wire versions](protocol/history.md) | How to look up the layout for a version |

## Before you change a message

1. Read the relevant page. If play can change, follow the [rules revision](protocol/rules-revision.md).
2. Give the client and every computer player a way to read and answer the question.
3. Update the applicable version. Coordinate a game protocol change with
   Central's ranked relay. Append variants of hashed enums to preserve old hashes.
4. Run [the gates](dev/commands.md) and check the [generated API](api/gateway.openapi.yaml).
