# Baylee's documentation

**English** · [Deutsch](README.de.md) · [back to the project page](../README.md)

Baylee is an unofficial, free fan client for playing Magic: The Gathering: a
program that knows the rules, the servers that host games, and a 3D table to
play at. This page sends you to the right document. Pick the line that
describes you.

| You are… | Start here |
| --- | --- |
| a **player** | [Install Baylee](guide/install.md), then [Playing Baylee](guide/playing.md) |
| **running a gateway** (a server) for your group | [Running your own gateway](guide/gateway.md) |
| a **developer**, here for the first time | [The whole system](overview/system.md), then [Your first hour](dev/first-hour.md) |
| **judging the project** | [For Bevy people](#for-bevy-people) · [For security people](#for-security-people) |
| an **AI agent** working here | [`AGENTS.md`](../AGENTS.md) is your map; [what is binding](#what-is-binding) |

## Baylee in pictures

Each page is one screen of text and one diagram. Together they are the
fastest way to understand how Baylee works.

| Page | The question it answers |
| --- | --- |
| [The whole system](overview/system.md) | Which programs are there, and who talks to whom? |
| [A game, from the table to the result](overview/a-game.md) | What happens between "open a table" and "you won"? |
| [Hidden information](overview/hidden-information.md) | Why can an opponent's changed client not see your hand? |
| [How a card gets into the game](overview/a-card.md) | How does a printed sentence become something the engine can play? |
| [What the client draws, and when](overview/a-frame.md) | How does a message become a picture on the table? |
| [How a gateway updates itself](overview/gateway-update.md) | How does a new version arrive without ending games? |
| [How a release is made](overview/a-release.md) | What lies between a finished change and a signed download? |

## For players

| You want to… | Read |
| --- | --- |
| install, update, or get past the system's warning | [Install Baylee](guide/install.md) |
| learn the table, decks, drafts, replays and keys | [Playing Baylee](guide/playing.md) |
| play one evening on one network | [LAN party](guide/playing.md#lan-party) |
| let a language model take a seat | [Language models at your table](guide/language-models.md) |
| know what is kept about you | [Privacy](privacy.md) |

## For people who run a gateway

| You want to… | Read |
| --- | --- |
| start one, name it, put HTTPS in front | [Running your own gateway](guide/gateway.md) |
| look up a setting | [Environment variables](dev/environment.md) |
| let players use their Baylee account, and host ranked | [Link it to Baylee Central](guide/gateway.md#3-link-it-to-baylee-central-optional) |
| understand its updates | [How a gateway updates itself](overview/gateway-update.md) |

## For developers

| You want to… | Read |
| --- | --- |
| build, test and run it | [Your first hour](dev/first-hour.md), then [Commands](dev/commands.md) |
| know how code is written and landed here | [Conventions](dev/conventions.md) |
| find the crate for a job | [Architecture](architecture.md) |
| be sure what a word means | [Dictionary](dictionary.md) |
| write documentation | [Writing documentation](dev/style.md) |

### By subject

| Subject | Pages |
| --- | --- |
| [The rules engine](engine/README.md) | [Engine internals](engine-internals.md), [mana notation](engine/mana-notation.md), [known gaps](engine/mechanics-roadmap.md) |
| [Cards](cards/README.md) | [How cards are kept](cards/cards.md), [the card language](card-dsl.md), [card numbers](cards/card-identity.md) |
| Messages and server routes | [Protocol](protocol.md), the same as [API files](api/) |
| The client | [Client](client.md), [its lobby](client-lobby.md), [keys](keyboard-map.md), [phones](mobile.md) |
| Bug reports | [Feedback service](feedback.md), [client reports](client/report.md) |
| Testing the client | [End-to-end tests](dev/e2e.md), [performance](client/perf-client.md) |
| [Computer players](ai/README.md) | [House AI](house-ai.md), [language models](llm-seat.md), [trained AI](trained-ai.md) |
| Formats and decks | [Formats and ban lists](play/banlists-and-formats.md), [deck files](play/deck-format.md), [ready-made decks](play/precons.md) |
| [Ways to play](play/README.md) | [Tower](play/tower.md), [Challenges](play/challenges.md), [LAN party](play/lan-party.md), [Planechase](play/planechase.md), [Adventure](play/adventure.md) |
| [Accounts and sign-in](accounts/README.md) | [Baylee Central](central-login.md), [chat](accounts/central-chat-sync.md) |
| [Releases](release/README.md) and [tools](dev/README.md) | [Releasing](releasing.md), [staging](staging.md), [development tools](dev/tools.md), [database](dev/database.md) |
| Law and privacy | [Legal](legal.md), [privacy](privacy.md) |

## For Bevy people

The client is one Bevy application for desktop, with an Android test build and
a small browser build. Three pages show how it is made:

- [What the client draws, and when](overview/a-frame.md): from a message to a
  picture, and which half of the client knows no Bevy.
- [The client](client.md), the long reference: table, cards, shaders, lobby.
- [End-to-end tests](dev/e2e.md): how a test plays the real client.

## For security people

Clients, gateways and Baylee Central trust each other no more than they must.
Start with the claims, then check them:

- [Hidden information](overview/hidden-information.md): what a seat is sent,
  and the tests that hold it.
- [Signing in](central-login.md): what the client does with a password, and
  why no gateway is sent one.
- [The protocol](protocol.md): every connection, what opens it, and its limits.
- [Transport security](accounts/native-transport-security.md) and
  [stored credentials](accounts/native-credential-store.md) in the desktop
  client.
- Found something? [`SECURITY.md`](../SECURITY.md) says how to tell us in
  private.

## What is binding

Most pages describe. A few are **normative**: where code and page differ, one
of them has a fault.

| Normative for | Page |
| --- | --- |
| the engine's behaviour | [Engine internals](engine-internals.md) |
| every message and route | [Protocol](protocol.md) |
| the client's behaviour | [Client](client.md) |
| card numbers and who may write a card | [Card identity](cards/card-identity.md) |
| words | [Dictionary](dictionary.md) |

Reports, handovers and measurements are in [history/](history/). They say how
things were on their date and are not kept current. Plans are in
[proposals/](proposals/); some of them have been built since.
