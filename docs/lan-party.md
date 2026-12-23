# LAN party

People on one network play together without an account, without a server and
without the internet. One of them hosts: the game runs on their computer.

This document is normative for what the programs say to each other and for
the states a client shows. The types are `crates/baylee-party-wire`; where the
two differ, the types are right and this text is a fault.

**State on 23.12.2026.** Built: the trust (`baylee-party-trust`), the messages
(`baylee-party-wire`), the table's engine (`baylee-engine-table`), the party
program (`baylee-party`) and a guest's connections (`baylee-party-guest`). Not
built: the client's side, discovery, listening beyond the own computer
(`Reach::Network` is refused until its security review).

## Who runs what

```text
guest's client ──TLS──▶ party program ◀──pipe── host's client
                             │
                             └──pipe── baylee-engine-local table   (one per table)
```

- The **party program** sits beside the host's client and is the only part that
  listens. It knows who is connected, who sits where, and nothing about cards
  or rules. It ends when its client ends.
- A **table's engine** is `baylee-engine-local` with the argument `table`. It is
  the only part that knows cards. It never sees the network.
- The **host plays as a guest**: their client connects to its own party over
  loopback like everybody else's.
- What only the host may do goes over the pipe (`host::Order`). It has no form
  on the network, so no guest can ask for it.
- Playing alone does not use any of this.

## Getting in

Each connection is TLS 1.3 with the host's bare public key and one of two ALPN
names. A client uses `baylee_party_guest`: `look`, `prove` and `enter` do
everything below, end by themselves and say in `Outside` what a player reads.

### First time: `baylee-door/1`

`tls::to_the_door()`: any host may answer. Messages: `door::FromHost`,
`door::FromGuest`.

1. Host: `Hello` with its build, the party, the round, the names, and whether it
   takes anybody.
2. The client compares `Versions::same`. If it differs, it hangs up and says who
   has to update. If the party is locked, full or asks to wait, it says that and
   hangs up.
3. The player types the code. The client starts `Knock::start(code, host, door)`
   with `host` from `tls::presented` of **this** connection and `door` from the
   `Hello`, and sends `Knock`.
4. Host: `Answer`. `Knock::finish` takes about a second of one core: not on the
   frame thread. **It fails when the code is wrong or when this is not the host;
   the client cannot tell which, says "The code does not fit", and hangs up.**
5. Client: `Proof` with the typed name.
6. Host: `Admitted { person, pass }`, or `Turned`.

A connection has ten seconds from its first byte to `Admitted`. So the client
connects twice: `look` shows the `Hello`, and `prove` begins with the code in hand.

The client keeps for this party, in memory only: the host's key digest, the
pass, the address, the party's id and its own number.

### Every time after: `baylee-party/1`

`tls::to_the_party(host)`: that key or no connection. The client sends one
`opening::Opening` of 49 bytes and reads one byte:

| Answer | Meaning | The client |
| --- | --- | --- |
| `Come` | a WebSocket begins | goes on |
| `Unknown` | the pass is void: removed, or the host started over | forgets the pass, asks for the code |
| `NoSeat` | no chair of this person at such a table, or it is not played | goes back to the room |

Two places: `Place::Room` (JSON text frames, below) and `Place::Seat(table)`
(the frames of a gateway's seat socket, unchanged: `Hello`, `SeatReady`,
`Resume`, views, questions). A second connection to the same place replaces the
first. The WebSocket's address is `ws://party.invalid/`; nobody reads it.

## The room

The client sends `room::Request { id, ask }`, the host answers `Done { id }` or
`Refused { id, why }`. After every change everybody gets the whole party again
(`Tell::Party`), so a client keeps the last one and computes nothing itself. The
first message is always a `Tell::Party`. It is sent at most ten
times a second, so `Done` may come before the party that shows it.

| `Ask` | When | Afterwards |
| --- | --- | --- |
| `Sit { table, chair }` | the chair is `Nobody`, the reader sits nowhere at this table | the chair is theirs |
| `Stand { table }` | not while `Starting` | the chair is `Nobody`; in a running game the house plays it to the end (`stand_in`), so ask first |
| `Deck { table, deck }` | `Gathering` | the chair shows `Checking`, then `Chosen`; on `Refused` the deck it had before. One at a time: a second one meanwhile is `Checking` |
| `Ready { table, ready }` | `Gathering`, with a deck | |
| `Places { table, command }` | `Gathering` | the shared seating rules, as online |

- **The client strips notes** from the rows and calls `SentDeck::measured` before
  it sends. A deck past the limits is the client's own message, not the host's.
- `Refusal::DeckCard(n)` counts rows from zero: main deck, then sideboard, then
  commanders. The client knows the text and names the card.
- More than sixty requests in ten seconds, or one that cannot be read, ends the
  connection. The client's own buttons stay far below that.
- A `warning` is advice. A deck that breaks its format still plays.
- Any change of deck, chairs or settings takes back everybody's ready that it
  concerns.

`Tell::Bye` is the last message. After `Ended` or `Removed` the client forgets
the pass and does not come back by itself. A connection that ends **without** a
`Bye` is a lost one: come back.

### A table's states

| `TableState` | What a seated guest does |
| --- | --- |
| `Gathering` | picks a deck, gets ready |
| `Starting` | waits a moment |
| `Playing` | connects to `Place::Seat(table)` and shows the table |
| `Over` | reads the result; the host may open the table again |
| `Broken` | reads that the table's engine stopped; the host may open it again |

## What a guest's client shows

```text
Searching ─▶ Listed ─▶ AskCode ─▶ Proving ─▶ Inside ─▶ Seated ─▶ Playing
                          ▲          │          │                    │
                          └─ wrong ──┘          └──── Lost ◀─────────┘
```

| State | Shown | Leaves when |
| --- | --- | --- |
| Searching | "Looking for parties", address entry; after ten seconds the hint about networks that keep devices apart | something is found or typed |
| Listed | party, host, free chairs; *open*, *locked*, *full*, *other version* | one is picked |
| AskCode | who hosts, the sentence about the host seeing every hand, name and code | the code is typed |
| Proving | "Checking the code" | `Admitted`, `Turned` or the code does not fit |
| Inside | people and tables | a `Bye`, a lost connection, or the player leaves |
| Seated, Playing | the table | as online |
| Lost | "Waiting for *host*"; tries again after 1, 2, 4, then every 5 seconds, first at the same address, then by looking for the party's id | `Come`, `Unknown`, or the player gives up |

## What the host's client does

It starts the program, writes `host::Begin`, and reads `News::Begun` with the
port, the key and its own pass, or `News::Failed`. Then it connects to its own
room at `127.0.0.1`.

| `News` | The host sees |
| --- | --- |
| `Door { code, addresses, .. }` | the code, large, and one address a network |
| `Door { code: None, locked: false }` | "New code…" for a moment |
| `Door { locked: true, guessed: false }` | "Nobody else can come in" and **Unlock** |
| `Door { locked: true, guessed: true }` | "Somebody is guessing the code" and **Unlock with a new code** |
| `Failed(why)` | why there is no party |

`Order`s: `Lock`, `Unlock`, `NewCode`, `Remove`, `Same`, `End`, `OpenTable`,
`CloseTable`, `Configure`, `House`, `Free`, `Team`, `NameTeam`, `Places`, `Start`,
`LetHousePlay`, `Again`. Each is answered with its number like a guest's
request, with the same `Refusal`s. `Unlock` and `Remove` always make a new code.

`FromParty::Record { table, piece }` is the next piece of that table's record, as
the engine made it: the client writes it to a file, the program touches no disk.

Whoever loses their pass (a client started again) comes in with the code as a new
person. When a newcomer has the name of somebody who is away, the host's client
asks "Is this *Mira* from before?" and sends `Same { person, was }`: they get the
name and the chairs. Only the host can know this, so no guest can claim it.

A chair whose person is away waits: no clock runs at a LAN table. The host's
client offers "Let the house play" (`LetHousePlay`) for it, which is final for
this game.

## Limits

`baylee_party_wire::limits` has the numbers, with a reason each. What a client
notices: one message of the exchange is at most 512 bytes, a request 300 KiB, a
player's frame 64 KiB; 60 requests in ten seconds; 20 connections in twenty
seconds; 16 people, 8 chairs a table,
8 tables.

Guessing: five wrong codes and an address waits a minute, ten tries a minute
from everybody together, twenty wrong ones and the party locks until the host
unlocks it. A guest with the wrong code hangs up without a word, so the host
counts every `Answer` it gave that no proof followed.

Whoever does not read is cut off: at most 8 MiB wait for one connection, and once it
is over the rest has five seconds. A client that comes back too often is closed
without an answer and tries again a second later. A connection is read at 256 KiB a
second after a burst of 2 MiB, whatever its frames are made of.

## Finding a party

Not built. One question and one answer of 320 bytes each over UDP
(`baylee_party_wire::find`). An answer is a hint for the list; only the code
proves the host. One party that answers on two networks is one row, by its id.

## How the program holds together

One task owns the party and waits for nobody: what happens is an event, one after
the other, and what is to be sent goes into a queue bounded in bytes. A guest who
does not read is cut off and comes back; nobody waits for them.

- **Who may do what** is `tables`, `people` and `guesses` in `crates/baylee-party`,
  functions of their arguments without a socket or a clock.
- **An engine** is held to a minute for one piece of work and two gigabytes
  (`baylee_worker::watch`), killed and reaped. Its end breaks one table.
- **Sockets stay out of the engines.** On Windows an accepted socket would be
  handed to every process started later; the program takes that right away.
- **What a stranger's bytes reach**: the TLS reader and the two fixed forms.
  `tests/party/siege.rs` attacks the running program, `tests/hostile.rs` in the wire
  crate its readers, `crates/baylee-party-wire/fuzz` the same with coverage.

## Letting guests through on each system

**Windows.** Its firewall asks when a program listens, and answers wrongly for
many: a player without administrator rights gets a rule that *blocks*, whatever
they click, and so does everybody who closes the question. So the client asks
first (`baylee_party_firewall`):

1. `rule()` before the first party that others should reach. `Missing`: the
   screen explains in our words that Windows will ask for an administrator's yes,
   once, and what for.
2. **Allow** calls `allow()`. Windows asks; `netsh` out of the system folder adds
   one inbound rule: TCP, our port, private networks, own subnet. `Refused` or
   `Failed`: the party does not open to the network, and the text says that
   somebody else can host and this player can join them.
3. **Not now**: the same text, nothing changed.
4. The settings have **Remove the firewall rule** (`forget()`), shown while
   `rule()` is `Present`.

All three wait for a program or for the player: not on the frame thread. The
crate that links it adds it to the workspace's dependencies and to `check-client` in
`.cargo/config.toml`, which a test in `baylee-tools` asks for. A
network that Windows counts as public stays closed; the screen names the setting.

**macOS.** Joining, and later finding parties, asks for the local network once;
the sentence is in the bundle's `Info.plist`. The first attempt may fail before
the player has answered, so the client tries again. The app has no paid Apple
identity (decided on 23.12.2026), so macOS may ask again after an update, and so
may its own firewall when it is switched on. The host's screen says this where a
guest does not get in: "macOS may ask again after an update whether Baylee may use
your network. If nobody can join, look in System Settings, Privacy & Security,
Local Network."

**Linux.** Nothing to ask. Where a distribution brings a firewall, the screen names
the port: TCP 28799.

### To try on Windows

No automated test can answer Windows' own questions. By hand, on a network set
to *private*, with a second computer on it:

`cargo build --release -p baylee-party-firewall --example by_hand`, then from a
folder the player may write to, first as an administrator, then as a standard user:

1. `by_hand rule` says `Missing`. If Windows Security, "Allow an app through
   firewall", already lists `by_hand`, remove it there first.
2. `by_hand allow`, answer Windows with *No*: `Err(Refused)`, and `rule` still says
   `Missing`. Write down which program and publisher the question names.
3. `by_hand allow`, answer *Yes* (the standard user: an administrator's password):
   `Ok(())`, and `rule` says `Present`.
4. `by_hand listen`: Windows must ask nothing. From the second computer
   `Test-NetConnection <address> -Port 28799` succeeds with the IPv4 address, and
   with the `fe80::` address (`%` and the second computer's interface number
   behind it). The window here says from where.
5. Set the network to *public*: the same call fails. Back to private.
6. `by_hand forget`, *Yes*: `Ok(())`, and `rule` says `Missing`.
7. Last, because it leaves a rule behind: `by_hand listen` without ours. Windows
   asks; close the question, then `allow`. The second computer is expected to stay
   outside, because a rule that blocks wins. Remove `by_hand` as in step 1.

What decides: step 4 without a question for both kinds of user, and whether
`fe80::` comes through. If it does not, the screen shows IPv4 addresses only.
