# A game, from the table to the result

[Documentation](../README.md) › Baylee in pictures

**What this is.** One online game, step by step: who says what to whom from
"open a table" to "you won". **For** anybody who wants to know how Baylee
plays, before reading the [protocol](../protocol.md).

**In short.** Players gather at a table on the *gateway*, the server. When it
starts, a *rules engine* is started for this one game. The engine then does
the same thing again and again: it shows each player their view of the table,
asks a question, and waits for the answer. The program on your screen never
decides what is allowed; it shows what the engine offers.

```mermaid
sequenceDiagram
    autonumber
    participant C as Client
    participant G as Gateway
    participant E as Engine
    Note over C,G: The table fills
    C->>G: open a table, or join one
    C->>G: deck chosen, ready
    C->>G: start
    Note over G,E: A new engine starts
    E->>G: connects
    G->>E: decks, seats, house rules
    Note over C,E: The curtain
    C->>G: take my seat
    E->>C: first view
    C->>E: my table is drawn
    E->>C: curtain up
    loop until somebody has won
        E->>C: view and question
        C->>E: answer
    end
    E->>G: result
```

From step 7 on, the gateway passes every message between client and engine on
without opening it.

## The table fills (1 to 3)

A table is opened in the lobby. Its host chooses the house rules: the format,
the starting life, how long a decision may take. Others join, the house AI can
take free seats, everybody picks a deck and says they are ready. Until now no
rules run; the gateway only keeps the list of who sits where.

## A new engine starts (4 and 5)

The gateway asks its *agent*, a small helper program, for an engine. The agent
starts one process for this game alone. That process connects to the gateway
and is given what it needs: the decks, the seats, the house rules, and one
secret starting number from which every shuffle follows. The house AI, if it
plays, runs inside this process.

## The curtain (6 to 9)

Each client connects to its seat and gets a first view, so that it can load
the pictures and draw the table. It then says that it is ready. When every
person is, the curtain goes up for all at the same moment. Before that nobody
is asked anything and no clock runs.

## Question and answer (10 and 11)

This loop is the whole game. An example with *Lightning Bolt*:

| The engine asks | You answer |
| --- | --- |
| It is your move. Here is everything you may do now. | Cast Lightning Bolt. |
| At what? These are the possible targets. | That creature. |
| *(to your opponent)* Do you respond? | No. |
| The Bolt resolves, three damage, the creature dies. It is your move. | … |

After every step each player gets a new view of what they may see. An answer
that was not offered changes nothing: the engine refuses it and the question
stands. If your time runs out, the engine gives a harmless answer for you,
such as passing.

## When somebody goes missing

- **The connection drops.** The seat waits, three minutes unless the table
  says otherwise. Then the house AI plays it until the player is back.
- **No other person is at the table.** Then the game does not go on without
  you: it pauses, for a day at most.
- **The gateway restarts**, for an update for instance. The engine writes down
  every answer as it happens, and the gateway stores it. After the restart a
  new engine plays the stored answers again and goes on where the game was.

## The result (12)

The engine's last message says who has won. The gateway now holds the complete
*record* of the game. From it come the replay, the entry in your list of
games, and, if you report a fault, the exact moment it happened. A ranked match
also sends its result to Baylee Central, which changes the ratings. At the
same table you can play again with one press.

## Offline

Without a gateway the same engine runs beside the client and asks the same
questions in the same messages. The steps with the gateway fall away.

## Read on

- [Hidden information](hidden-information.md): what is in a view, and what is
  not.
- [What the client draws, and when](a-frame.md): what happens to a view on
  your screen.
- [How a gateway updates itself](gateway-update.md): how games live through a
  restart.

<details>
<summary>Where each statement is checked</summary>

| Statement | In the code |
| --- | --- |
| Opening, joining, ready, start | `crates/baylee-gateway/src/routes/rooms.rs` |
| One engine per game, started by an agent | `crates/baylee-gateway/src/engine/start.rs`, `crates/baylee-agent` |
| What the engine is given | `GameSetup` in `crates/baylee-protocol/proto/baylee/v1/transport.proto` |
| The curtain | `SeatReady`, `Curtain` in the same file; `crates/baylee-engine-runner/src/tests/curtain.rs` |
| Every question and every answer | `Pending` and `PlayerAction` in `crates/baylee-engine/src/choice.rs` |
| A refused answer moves nothing | `crates/baylee-gamehost/src/session/answers.rs` |
| Clocks, absent players, the pause | `crates/baylee-engine-runner/src/clocks.rs`, `crates/baylee-gateway/src/clock.rs` |
| Games live through a restart | `crates/baylee-gateway/src/keep/`, `GameSetup.resume_record` |
| The record | `GameRecordChunk` in the same `.proto`, `crates/baylee-record` |
| The offline game speaks the same messages | `crates/baylee-local-link` |

</details>
