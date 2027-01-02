# Contributing to Baylee

Thank you for wanting to help. This page says how a change gets in.
[Your first hour](docs/dev/first-hour.md) takes you from an empty folder to a
change of your own, and the [Discord](https://discord.gg/4pP3uAwgY) is the
place for questions.

## Your branch

Start from the newest `main`:

```bash
git fetch origin
git switch -c <your login, lower case>/<topic> origin/main
```

With write access you push to branches under your own name, such as
`somebody/faster-search`. Every other branch is the owner's. Without write
access push to a fork. Base your work on `main` and not on a branch of the
owner's that is still open.

Your commits are public, with the address they carry. GitHub's `noreply`
address for your account is enough.

## Before you push

[AGENTS.md](AGENTS.md) is the map of the working rules, for people and for
agents. Read the document it names for the area you change.

```bash
# format and lint the crates you changed
cargo dev gate touched
# name every crate your change can break, then test the nearest ones
cargo dev gate reach
cargo test -p <crate>
```

`cargo dev stack gate` runs the whole set with a database of its own, which
takes much longer ([commands](docs/dev/commands.md)). A change to a card or a
rule needs a test that fails without it.

## The pull request

Open it against `main` and say what is different for a player or a developer.

- The owner starts the checks on GitHub, reviews and merges. Nothing of yours
  reaches `main` or the staging server before that.
- A push after the approval needs a new one.
- Small pull requests are looked at sooner.

## What stays out

- **No secrets**: no password, key or token in a file, a commit message, an
  argument or a log.
- **No live data**: nothing of real accounts, games or reports, and no names or
  addresses of people. Tests make up their own.
- **Nothing that is not ours to give**: a picture, a font, a symbol, a sound or
  somebody else's text or code is checked against
  [the legal notes](docs/legal.md) first. Say where it comes from.

Report a security problem as [SECURITY.md](SECURITY.md) says, not in an issue.

## Licence

Baylee's code is under the [GNU Affero General Public License, version 3
only](LICENSE). [NOTICE](NOTICE) lists what has another licence.
