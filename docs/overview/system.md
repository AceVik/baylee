# The whole system

[Documentation](../README.md) › Baylee in pictures

**What this is.** Every program Baylee consists of, on one page, and who
talks to whom. **For** anybody who opens the repository for the first time.

**In short.** A game is played by a *rules engine*, a program that knows the
rules of Magic. Offline it runs on your own device. Online it runs at a
*gateway*, the server you play on, one process per game, and your device is
sent only what your seat may see. Accounts live in one separate place, *Baylee
Central*, which runs no games.

<picture>
  <source media="(max-width: 640px) and (prefers-color-scheme: dark)" srcset="../images/diagrams/system.narrow.dark.svg">
  <source media="(max-width: 640px)" srcset="../images/diagrams/system.narrow.light.svg">
  <source media="(prefers-color-scheme: dark)" srcset="../images/diagrams/system.wide.dark.svg">
  <img src="../images/diagrams/system.wide.light.svg" width="1040" alt="Three places. Your device: the client, which can start a rules engine of its own for offline games. A gateway: the gateway program with its PostgreSQL database, an agent, and one rules engine process per game; agent and engines connect to the gateway. Baylee Central: accounts, ranked queue and ratings, with its own database. The client signs in at Central (1), talks to the gateway for the lobby (2) and for the game (3); the gateway asks Central to check sign-ins and to host ranked matches (4).">
</picture>

## The three places

- **Your device** runs the client: the program you see. For offline games it
  starts a rules engine of its own.
- **A gateway** is a server anybody can run. It consists of the gateway
  program with a PostgreSQL database, an *agent* that starts engines, and one
  engine process per game. The public one is called *Baylee Sanctuary*.
- **Baylee Central** keeps accounts, friends, the ranked queue and the
  ratings, and serves the website. There is one Central, for all gateways. It
  is a [repository of its own](https://github.com/AceVik/baylee-central).

## What happens when you play online

The numbers are those in the picture.

1. **Sign in.** The client signs in at Central and gets a pass for the gateway
   you chose. A gateway is never sent a password. One that is not linked to
   Central lets you in as a guest.
2. **Lobby.** With that pass the client enters the gateway: decks, tables,
   friends and chat.
3. **The game.** When a table starts, the gateway asks its agent for an
   engine. The agent starts one process for this game, and that process
   connects back to the gateway. From then on the engine sends each seat its
   own *view* of the table and its questions. The gateway passes both on
   without opening them, and your answers go back the same way.
4. **Central's part.** A linked gateway learns from Central which passes are
   real and which have ended. For a ranked match, Central pairs the players,
   chooses the gateways that host it, and writes the ratings afterwards.

While a game runs, its engine writes a *record*: how the game was set up, and
every answer. The gateway stores it. A replay is that record played again.

## Four rules that hold everywhere

| Rule | What it means |
| --- | --- |
| **The same game always ends the same way.** | The same start and the same answers give the same game, on every machine. Records, replays and ranked matches with two hosts build on that. |
| **Hidden cards are not sent.** | A view has no field for an opponent's hand or a library's order; it has their number. [Hidden information](hidden-information.md) names the few exceptions. |
| **No game runs in the gateway.** | Each has a process of its own, so a fault in one game ends that game and no other. The gateway decodes no seat's messages. It uses the engine for one thing: to check a finished solution of an Advent puzzle. |
| **Old records stay true.** | A fix that changes how a game plays gets a new *rules revision*. A game recorded before it still plays as it did. |

## Without a gateway

- **Offline**, the desktop client starts the same engine beside itself and you
  play against the house AI. No account, no network.
- **At a LAN party**, one player's computer hosts. A small program beside
  their client lets the guests in, and each table gets an engine process. No
  account, no server, no internet.

## Around the core

| Part | What it is |
| --- | --- |
| [Computer players](../house-ai.md) | The house AI plays from the view a person gets; only its level *Seer (unfair)* sees more. A [language model](../guide/language-models.md) can take a seat through a small bridge program. |
| [The Tower](../play/tower.md) | A run of duels with a shop between them. A service of its own keeps your progress; gateways host the duels. |
| [Bug reports](../feedback.md) | A gateway passes them on to a feedback service or to Central. |
| [Adventure](../play/adventure.md) | An early experiment on the desktop: a small world to walk through. Its fights are ordinary games. |
| [Releases](a-release.md) | Client and gateway fetch new versions themselves and check the signature first. |

## Read on

- [A game, from the table to the result](a-game.md) follows step 3 message by
  message.
- [Hidden information](hidden-information.md) shows what a view holds.
- [Architecture](../architecture.md) lists the crates and what each may
  depend on.

<details>
<summary>Where each statement is checked</summary>

| Statement | In the code |
| --- | --- |
| Messages are passed on unopened | `SeatFrame` in `crates/baylee-protocol/proto/baylee/v1/transport.proto` |
| Agent and engine connect to the gateway | `/agent/ws` and `/engine/ws` in `crates/baylee-gateway/src/bootstrap/router.rs`; `StartEngine`, `EngineHello` in the same `.proto` |
| The one use of the engine in the gateway | `crates/baylee-gateway/src/routes/advent.rs`, `verify_solution` |
| Old records stay true | `RULES_REVISION` in `crates/baylee-core/src/preset/house.rs` |
| Hidden cards are numbers | `crates/baylee-view/src/player_view.rs`, tests in `crates/baylee-gamehost/src/view/tests/hidden.rs` |
| Sign-in by a pass | `POST /auth/central/login` in `crates/baylee-gateway/src/central/routes.rs` |
| Guests where Central is not linked | `crates/baylee-gateway/src/authmode.rs` |
| What a gateway learns from Central | `crates/baylee-gateway/src/central/trust.rs` and `sync.rs`; ranked in `crates/baylee-gateway/src/ranked/` |
| The offline engine process | `crates/baylee-local-host`, `crates/baylee-engine-local` |
| The LAN party | `crates/baylee-party`, `crates/baylee-engine-table` |
| Signed updates | `crates/baylee-update`, `crates/baylee-companions`, `crates/baylee-package` |

</details>
