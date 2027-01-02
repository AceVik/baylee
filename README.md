<p align="center">
  <b>English</b> · <a href="README.de.md">Deutsch</a>
</p>

<h1 align="center">Baylee</h1>

<p align="center">
  <b>An unofficial, free fan client for Magic: The Gathering</b><br>
  A 3D table, a rules engine of its own, and games against friends or the computer.
</p>

<p align="center">
  <a href="https://baylee.app/"><b>baylee.app</b></a> ·
  <a href="https://baylee.app/download"><b>Download</b></a> ·
  <a href="https://github.com/AceVik/baylee/releases"><b>Releases</b></a> ·
  <a href="https://discord.gg/4pP3uAwgY"><b>Discord</b></a>
</p>

<p align="center">
  <img src="docs/images/readme/lobby.webp" alt="Baylee's lobby: a warm tavern with a round table in front. On the table lie a deck box, a shield, a map, a book, a small tower and an hourglass, each with its name on a plate" width="100%">
</p>

<p align="center">
  <a href="https://github.com/AceVik/baylee/actions/workflows/ci.yml"><img alt="CI status" src="https://github.com/AceVik/baylee/actions/workflows/ci.yml/badge.svg"></a>
  <a href="https://github.com/AceVik/baylee/releases"><img alt="Latest version" src="https://img.shields.io/github/v/release/AceVik/baylee?include_prereleases&label=version"></a>
  <a href="LICENSE"><img alt="License: AGPL-3.0-only" src="https://img.shields.io/badge/license-AGPL--3.0--only-blue"></a>
</p>

## What Baylee is

Baylee is a fan-made program for playing Magic: The Gathering on your computer.
You pick a deck and sit down at a table: alone against the computer, or with
friends over the internet or on your own network.

**The game knows the rules.** Baylee has a rules engine of its own, written
after the game's Comprehensive Rules. At every moment it knows what you may do,
and the table offers you exactly that. Nobody has to look anything up.

**Hidden cards stay hidden.** When you play online, your computer is only sent
what you may see. Your opponents' hands and libraries arrive as numbers, not as
cards, so a changed program has nothing to look at.

**It is free and stays free.** No paid features, no ads, nothing to buy.
Baylee is a non-commercial fan project and has no connection to Wizards of
the Coast. It is in open beta, so you will still find mistakes.
[Tell us about them](#reporting-a-problem).

<p align="center">
  <img src="docs/images/readme/table.webp" alt="The 3D table in a four-player Commander game, turn nine: three angels attack one opponent each, and the damage stands beside the life totals" width="100%">
</p>
<p align="center"><sub>A staged moment in a four-player Commander game; the playmats are example designs.<br>Card images: Scryfall · © Wizards of the Coast</sub></p>

## Download

Get Baylee from **[baylee.app/download](https://baylee.app/download)**, which
picks the right file for you, or from the
[releases page](https://github.com/AceVik/baylee/releases).

| System | File |
| --- | --- |
| Windows, 64-bit (Intel/AMD or ARM) | `Baylee-Setup-….exe` |
| macOS 11 or later, **Apple silicon only** (M1 and later) | `Baylee-….dmg` |
| Linux, 64-bit (x86-64 or ARM) | `Baylee-….AppImage` or `baylee_….deb` |
| Android 8 or later, 64-bit ARM: a **test version** | `Baylee-…-android-arm64-test.apk` |

The files are not code-signed, because signing costs money. Windows and macOS
therefore warn you at the first start. The
**[installation guide](docs/guide/install.md)** takes you past the warning,
and explains how Baylee updates itself and how to check a download. The
Android test version comes out a little later than the others, in a release of
its own (`android/v…`). A small version for the browser, with casual tables only, is at
[gateway.baylee.app/play](https://gateway.baylee.app/play/).

## What you can do

- **Play offline** against the house AI, on five levels from *Novice* to
  *Expert*. No account and no server needed.
- **Play online** with 2 to 8 people at one table, each for themselves or in
  teams, Two-Headed Giant included. The house AI can take the free chairs.
- **Set up the table your way**: which formats are allowed, which ban list
  holds, how much time a decision may take, how much life everyone starts
  with, and who may watch.
- **Draft boosters** at a table of up to eight, from every set whose booster
  cards are all playable, or from a cube of your own.
- **Host a LAN party** between Windows, macOS and Linux computers, without an
  account and without the internet.
- **Play Ranked** in Standard, Highlander or Commander. You and your deck
  each have a rating and a league.
- **Climb the Tower**: start with a simple Commander deck, and win or buy the
  cards that make it better.
- **Solve the Daily and Weekly challenges**, the same ones for everybody.
- **Build decks** with a search over the whole card pool, checked against
  format and ban list. Import and export them as text.
- **Keep your book.** Your profile is a book on the lobby's table, with your
  ranks, awards, decks and past games, which you can watch again as replays.
- **Chat with friends**, end-to-end encrypted, and watch their games.

The program speaks eleven languages. Card texts come in up to 19, where the
server has the card catalog. *Adventure*, a small world to walk through, is an
early experiment on the desktop.

<p align="center">
  <img src="docs/images/readme/book.webp" alt="The profile as an open book beside a lantern and a quill. Leather bookmarks lead to Overview, Ranked, Decks, Awards, Games and Look; the open pages show awards for Ranked, Challenges, Tower, Advent and community" width="100%">
</p>
<p align="center"><sub>Your profile is a book. The player and the numbers are made up.</sub></p>

### The cards

Every card is code: one file per card, written in a small rules language.
Nothing guesses at card text. On 24 December 2026, **29,335 of 32,580 paper
cards** were playable, about half of them already played in a test of their
own. The others follow their text as our reader understood it, and nobody has
checked them one by one yet. The deck builder warns you about cards that do
not play in full. [baylee.app/cards](https://baylee.app/cards) shows where
every set and every card stands today.

## Your first game

1. Start Baylee and choose **Play offline**.
2. In the lobby, click the deck box (**Play**) and then **Against the house**.
3. Play. The cards you can use light up, and the bar at the bottom says what
   the game is asking you.

<kbd>Space</kbd> confirms or passes, <kbd>Esc</kbd> cancels, <kbd>F8</kbd>
reports a problem, and <kbd>?</kbd> shows every key that works right now. You
can play with the mouse or entirely with the keyboard.

**[Playing Baylee](docs/guide/playing.md)** describes the rest: accounts,
decks, tables, drafts, replays, chat and all the important keys.

## Playing with friends

The public server is **Baylee Sanctuary**, and it is in the program's list
already. You need a Baylee account, which you create at
[baylee.app/register](https://baylee.app/register) with a username and a
password. No e-mail address is asked for.

1. Choose **Sign in**, then **Baylee Sanctuary**.
2. Open a table under **Play**, with a password if you want to stay among
   yourselves.
3. Invite your friends, or let the house AI take the free chairs. When
   everybody is ready, start.

If a connection drops, the chair waits, and the house AI only takes over when
the time is up. [More about tables and friends](docs/guide/playing.md#tables)

### LAN party

You are sitting in one room or on one network? Then you need neither an
account nor a server. One of you chooses **Play offline**, then **Play**,
opens the **LAN party** and tells the others the address and the six-digit
code. Everybody needs the same version of Baylee. The game runs on the host's
computer, so host it with someone you trust.
[How it works](docs/guide/playing.md#lan-party)

<p align="center">
  <img src="docs/images/readme/play.webp" alt="After a press on Play: a deck box for a table, a stack of parcels for a draft, a bell for a game against the house, and an invitation to a LAN party, all on one wooden table" width="100%">
</p>

## Playing against a language model

A language model can take a chair at your table: with your own API key, with a
model that runs on your own computer, or one that the server offers. It gets
the same view as a person in that chair and nothing more.
**[The guide](docs/guide/language-models.md)** shows how.

## Running your own gateway

A gateway is the server people sign in to. You can run one for your own group;
your players then come in as guests, without an account. You need a
Linux machine with Docker, and three commands start it.
**[The guide](docs/guide/gateway.md)** goes through it step by step.

## Reporting a problem

Press <kbd>F8</kbd> in the game, or choose *Report a problem* in the menu.
The window shows everything that would be sent, and you can untick what you
would rather keep. At a table the report can contain the game's record, and
that is what helps most: with it we can play the game again, up to the moment
that went wrong. [What a report contains](docs/guide/playing.md#reporting-a-problem)

Without the game, use the
[issues](https://github.com/AceVik/baylee/issues) here or the
[Discord](https://discord.gg/4pP3uAwgY).

## For developers

Baylee is written in Rust: a rules engine, the servers around it and a client
on [Bevy](https://bevyengine.org/). If you came for Bevy, this may interest
you:

- **Bevy 0.20 on wgpu 30**, without a UI framework on top. The lobby, the deck
  builder and the table are one application.
- **Our own shaders.** 66 shader files with about 14,000 lines, nearly all in
  WESL: card foils, the table's stone and glass, the sky, the tavern's light,
  the pages of the book. Tests put them together and validate them with naga,
  without a graphics card.
- **The client's logic has no renderer in it.** What a click means, what is
  on offer and where things lie is decided in `baylee-client-core`, a crate
  without Bevy with more than 3,000 tests. The Bevy crates draw it.
- **The game runs somewhere else.** The desktop client gets a view and sends
  answers, over a websocket to a gateway or over pipes to an engine process
  beside it. Both speak the same messages, so every offline game tests the
  online format too.
- **The engine is deterministic.** No clock, no I/O, one seeded random number
  generator. The same game with the same answers always ends the same way.
  Replays, bug reports and the tests build on that.
- **The client is tested by playing it.** A development build can be driven
  over HTTP: pointer, touch, keys, window size, and its state as JSON. About a
  hundred end-to-end tests use that to walk the lobby, play whole games and
  cut connections. They run on our machines, not in CI.

### How it fits together

```mermaid
flowchart LR
  cards["cards<br/>one Rust file per card"] --> gamehost
  engine["engine<br/>the rules"] --> gamehost["gamehost<br/>a view per seat"]
  ai["ai<br/>the house"] --> gamehost
  gamehost --> server["engine-server<br/>one process per game"]
  gamehost --> local["engine-local<br/>offline and LAN"]
  agent["agent<br/>starts games"] --> server
  gateway["gateway<br/>sign-in, tables, chat"] --> agent
  server <--> gateway
  gateway <--> client["client<br/>Bevy"]
  local <--> client
  core["client-core<br/>logic without a renderer"] --> client
```

**gamehost** builds each seat's view out of the game, and there is no field in
it for what the seat may not see. The **gateway** plays no rules. Accounts are
a service of their own,
[Baylee Central](https://github.com/AceVik/baylee-central).

| Read on | |
| --- | --- |
| **The front door of the documentation: start here** | [docs/README.md](docs/README.md) |
| The whole system in one picture | [docs/overview/system.md](docs/overview/system.md) |
| The crates and how they depend on each other | [docs/architecture.md](docs/architecture.md) |
| The engine | [docs/engine-internals.md](docs/engine-internals.md) |
| The client, its shaders and its harness | [docs/client.md](docs/client.md) |
| The end-to-end tests | [docs/dev/e2e.md](docs/dev/e2e.md) |
| Writing a card | [docs/card-dsl.md](docs/card-dsl.md) |
| The protocol | [docs/protocol.md](docs/protocol.md) |
| The house AI | [docs/house-ai.md](docs/house-ai.md) |
| What is kept about players | [docs/privacy.md](docs/privacy.md) |
| The working rules, and which page holds each | [AGENTS.md](AGENTS.md) |

### Building from source

You need [rustup](https://rustup.rs). It installs the Rust version that
`rust-toolchain.toml` names. On Linux you also need the packages
`libasound2-dev libudev-dev libwayland-dev libsecret-1-dev`.

```bash
git clone https://github.com/AceVik/baylee.git
cd baylee
cargo build --release -p baylee-engine-local   # the engine for offline games
cargo run --release -p baylee-client           # the game
```

Build both: the client starts the engine as a program of its own. The first
build takes a while, because every card is compiled.
[docs/dev/commands.md](docs/dev/commands.md) has everything else: a whole
local server with one command, the tests, the phone and browser builds.
[Your first hour](docs/dev/first-hour.md) takes you through all of it once.

### How it is made

Baylee is one person's project, built with a lot of help from AI coding
agents. Every change goes through the same gate, no matter who wrote it:
formatting, lints, the test suite, and a check of every card against its
printed text. The paintings, much of the music and many of the sounds were
made with AI tools too; [NOTICE](NOTICE) and
[docs/legal.md](docs/legal.md) say what came from where.

## Contributing

Issues and pull requests are welcome, and the
[Discord](https://discord.gg/4pP3uAwgY) is the place to talk and to find
opponents. [CONTRIBUTING.md](CONTRIBUTING.md) says how a change gets in. Before
you start on code, read [AGENTS.md](AGENTS.md). It is the
map of the project's working rules, for people and for agents, and names the
document for each area. In short:

- Run the gate before you push
  ([docs/dev/commands.md](docs/dev/commands.md)).
- Every card you add or fix gets a test that plays it.
- The engine stays deterministic.
- Anything that shows a card, a symbol, a font or a sound is checked against
  [docs/legal.md](docs/legal.md) first.

## Supporting my work

I build Baylee, and a few other open-source tools, in my spare time. If you'd
like to help with the costs (servers, domains and the AI and development tools
I build with), you can do so on
[GitHub Sponsors](https://github.com/sponsors/AceVik),
[Liberapay](https://liberapay.com/AceVik) or
[Ko-fi](https://ko-fi.com/acevik). Support is a thank-you and buys nothing in
the game: no perks, no early access, no advantage, and no name on a list.
Donations are not tax-deductible. Playing, reporting bugs and telling your
friends helps just as much.

## License and legal

**The code** is licensed under the
[GNU Affero General Public License v3.0 only](LICENSE). If you run a modified
gateway for other people, you must offer them its source; the gateway's
`GET /source` route does this. [NOTICE](NOTICE) adds the terms that section 7
of the licence allows: keep the notices, mark a modified version as modified
and do not pass it off as the official Baylee, no rights in the names "Baylee"
and "Baylee Central" or the logo, and whoever conveys it with promises of
liability of their own indemnifies the authors for them.

**Accounts** belong to
[Baylee Central](https://github.com/AceVik/baylee-central). Its server code is
source-available, so that anyone can check how it handles their data; the
three client libraries that Baylee links are `MIT OR Apache-2.0`. Central's
terms of use admit only the official clients.

**Fan content.** Baylee is unofficial Fan Content permitted under the
[Fan Content Policy](https://company.wizards.com/en/legal/fancontentpolicy).
Not approved/endorsed by Wizards. Portions of the materials used are property
of Wizards of the Coast. ©Wizards of the Coast LLC. Magic: The Gathering, card
names, set names, card images and mana symbols are property of Wizards of the
Coast LLC. Baylee is not affiliated with Wizards of the Coast.

**Scryfall.** Card data and images are provided by
[Scryfall](https://scryfall.com). The client loads the card images from there,
or from its gateway's cache of them, while you play; the game ships none.
Baylee is not affiliated with Scryfall. The pictures of the running game on
this page show card images © Wizards of the Coast, provided by Scryfall. They
are not covered by this repository's licence, and no Universes Beyond card is
among them.

**Forks, copies and rights holders.** The project runs only the official
services (gateway.baylee.app, baylee.app, central.baylee.app and
feedback.baylee.app) and publishes only the releases of this repository. Only
these can it change or take offline. Anyone who runs a fork, a copy or a
gateway of their own does so on their own responsibility, also towards Wizards
of the Coast and other rights holders. The software comes without warranty
(sections 15 and 16 of the licence). A rights holder who objects to something
in the official services reaches the operator through the contact in the
[legal notice](https://baylee.app/impressum); what a comprehensible notice
objects to goes offline promptly.

**Third-party material.** [NOTICE](NOTICE) lists the bundled fonts and the
other material with its licences, and names the external GPL-licensed card
scripts that code generation may read from a developer's own checkout. No file
of them is copied into this repository or shipped with a build. Terms of use
and a privacy notice template for people who run a gateway are in
[docs/gateway-legal](docs/gateway-legal/README.md).
