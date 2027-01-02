# Your first hour

[Documentation](../README.md) › Working here

**What this is.** The way from an empty folder to a change of your own: you
play one card in a test, break it, mend it, play the game you built, and check
your work like everybody here. **For** developers who know some Rust and
nothing about Baylee yet.

**In short.** You need `rustup` and about 25 GB of free disk. No account, no server
and no database. Most of the hour is waiting for the compiler: more than
30,000 cards are compiled once. After that, trying a change to one card takes
less than a minute on a fast computer.

## What you need

- [rustup](https://rustup.rs). It installs the right version of Rust by
  itself; the file `rust-toolchain.toml` names it.
- On **Linux**, a C compiler, `pkg-config`, and the packages
  `libasound2-dev libudev-dev libwayland-dev libsecret-1-dev`.
- On **macOS**, Apple's command line tools: `xcode-select --install`.
- On **Windows**, the C++ build tools that rustup offers to install.

## 1. Get the source

```bash
git clone https://github.com/AceVik/baylee.git
cd baylee
```

Every command from here on is run in this folder.

## 2. Play one card in a test

```bash
cargo test -p baylee-card-tests-instants-1 lightning_bolt
```

The first time this compiles for a while. It ends with:

```text
test instants::mv_1::lightning_bolt::lightning_bolt_deals_three_to_a_creature_or_a_player ... ok

test result: ok. 1 passed; 0 failed; …
```

You have just played a small game: two Lightning Bolts, one at a creature and
one at a player. Open the two files it came from:

- the card, `crates/cards/sets/1993/src/lea/lightning_bolt.rs`;
- its test, `crates/cards/testkit/card_tests/instants/mv_1/lightning_bolt.rs`.

Now break it. In the card's file, change `Amount::Fixed(3)` to
`Amount::Fixed(4)` and run the same command again. The test fails and says
what it found. With 4 damage the player has 16 life left instead of 17:

```text
assertion `left == right` failed: exactly three life, and no more
  left: 16
 right: 17
```

Put the card back:

```bash
git restore crates/cards/sets/1993/src/lea/lightning_bolt.rs
```

[How a card gets into the game](../overview/a-card.md) explains what you saw.

## 3. Play the game you built

```bash
# the rules, for offline games
cargo build --release -p baylee-engine-local
# the game itself
cargo run --release -p baylee-client
```

Build both. The client is only what you see; for a game without a server it
starts the first program beside itself. This is the longest wait of the hour.

In the window choose **Play offline**, then **Play**, **Against the house** and
**Play the house**. A deck is chosen for you, and the *house AI*, Baylee's own
computer player, sits down opposite. The pictures of the cards come from
Scryfall while you play. [Playing Baylee](../guide/playing.md) explains the
table.

## 4. Find the place for your change

| You want to change… | Read, then look in |
| --- | --- |
| a card | [Cards](../cards/cards.md)<br>`crates/cards/sets/` |
| a rule of the game | [Engine internals](../engine-internals.md)<br>`crates/baylee-engine` |
| how the house AI plays | [House AI](../house-ai.md)<br>`crates/baylee-ai` |
| what the client decides | [What the client draws](../overview/a-frame.md)<br>`crates/baylee-client-core` |
| what the client shows | [Client](../client.md)<br>`crates/baylee-client-table`, `crates/baylee-client` |
| the server | [Protocol](../protocol.md)<br>`crates/baylee-gateway` |
| a word in the game | [Client](../client.md), "The interface's own words"<br>`crates/baylee-client-core/locales/` |

Three rules hold everywhere, and tests watch over them:

- **The same game always plays the same way.** So the engine knows no clock
  and no chance but its own.
- **A player is sent only what they may see.**
  [Hidden information](../overview/hidden-information.md) shows how.
- **Old games play again exactly as they did.** A change to how a card or a
  rule plays leaves the old way in place for old games.

## 5. Check your change

```bash
# formats and lints the crates you changed
cargo dev gate touched
# names every crate your change can break
cargo dev gate reach
```

Run the tests nearest to your change with `cargo test -p <crate>`. A change to
a card or a rule needs a test that fails without it.

The tests of everything that `reach` names, with the lints and a check of all
cards, are called the *gate*. It needs a database and far more time.
[Commands](commands.md) says how to start it. On a pull request the owner has
GitHub run tests as well.

## 6. Show it

Write a commit message that says what is different for a player or a
developer, and open a pull request
([how to contribute](../../CONTRIBUTING.md)). [Conventions](conventions.md) has
the rules for code and commits. Questions are welcome in the
[Discord](https://discord.gg/4pP3uAwgY).

## If something does not work

| What you see | What to do |
| --- | --- |
| A library such as `alsa` or `libudev` is not found | Install the Linux packages above. |
| The client stops at once and names a library, such as `libxkbcommon-x11` | Install the libraries listed for [Linux](../guide/install.md#linux). |
| "The journey is on hold" as soon as an offline game starts | Build `baylee-engine-local` with the same `--release`. |
| The compiler is killed, or the computer stands still | Too little memory. Add `-j 2` to the command. |
| The disk fills up | `cargo clean` removes everything that was built. |

## Read on

- [The whole system](../overview/system.md): which programs there are.
- [Commands](commands.md): a whole local server, single tests, the gates.
- [Dictionary](../dictionary.md): what a word means here.
