# LAN party

People on one network play together without an account, without a server and
without the internet. One of them hosts: the game runs on their computer.

This document is normative for what the programs say to each other and for
the states a client shows. The types are `crates/baylee-party-wire`; where the
two differ, the types are right and this text is a fault.

**State on 23.12.2026.** Built: the trust (`baylee-party-trust`), the messages
(`baylee-party-wire`), the table's engine (`baylee-engine-table`), the party
program (`baylee-party`) and a guest's connections (`baylee-party-guest`). Not
built: the client's side and discovery.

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

- **No note leaves the computer.** `SentDeck` leaves it out as it is written, so a
  client cannot forget to, and the host's side drops one that another program sent.
- The client calls `SentDeck::measured` before it sends. A deck past the limits is the
  client's own message, not the host's.
- `Refusal::DeckCard(n)` counts rows from zero: main deck, then sideboard, then
  commanders. `SentDeck::row(n)` is the text, or nothing: the number is the host's
  word, never an index to trust. The same for `card` in a warning's `Problem`: look
  it up in the registry with a checked call, and say "a card" for one that is not
  there.
- More than sixty requests in ten seconds, or one that cannot be read, ends the
  connection. The client's own buttons stay far below that.
- A `warning` is advice. A deck that breaks its format still plays.
- Any change of deck, chairs or settings takes back everybody's ready that it
  concerns.

`Tell::Bye` is the last message. After `Ended` or `Removed` the client forgets
the pass and does not come back by itself. A connection that ends **without** a
`Bye` is a lost one: come back.

**What the host says is somebody else's text.** Names, formats and
`Versions::release` are shown as plain words, never as a link, an address to open or
markup. `Tell::read` cleans them; do not read around it.

Every guest sees of a chosen deck its name, its format, how many cards it has and
what breaks the format, which can name single cards. The deck picker says so.

### A table's states

| `TableState` | What a seated guest does |
| --- | --- |
| `Gathering` | picks a deck, gets ready |
| `Starting` | waits a moment |
| `Playing` | connects to `Place::Seat(table)` and shows the table |
| `Over` | reads the result; the host may open the table again |
| `Broken` | reads that the table's engine stopped; the host may open it again |

## What a guest's client shows

The client has a party from the crate `baylee-party-client`: `Lan::page` is one value to
draw, `Lan::press` takes every button, `Lan::poll` is called once a frame, and a thread
of the party's own does the waiting. Where a client cannot take part (a page in a
browser, a phone) `Lan::joining` and `Lan::hosting` say so.

```text
Knocking ─▶ Answered ─▶ Inside ─▶ Over
   │  ▲        │  ▲       │  ▲
   ▼  │        ▼  │       └──┘ calling
 NoAnswer    refused
```

| `Page` | Shown | Leaves when |
| --- | --- | --- |
| `Knocking` | that the address is asked | somebody answers, or nobody |
| `NoAnswer` | that it is no address, that nobody answers there, or that it is no party | **Again** |
| `Answered` | who hosts, the sentence about the host seeing every hand, name and code; or why nobody comes in now: *locked*, *full*, *other version*, seconds to wait, which count down by themselves | the code is right, or **Again** |
| `Inside` | people, tables, and what the reader may do | a `Bye`, or the player leaves |
| `Inside`, `calling` | "Waiting for *host*" over what was there last | the host is back, or after two minutes `Over(Lost)` |
| `Over` | why: ended, removed, lost, or the host's program stopped | the player closes it |

- A lost host is called after 1, 2, 4 and then every 5 seconds, at the same address with
  the same pass. A client that was closed has no pass any more and comes in with the code.
- `Inside::refused` is what the last press came to. Any press takes it away.
- `Lan::take_table` hands out the game once, when it begins: `baylee_client_table::lan::host`
  makes the table's host of it. The table calls by itself after a cut, on the ordinary
  schedule, and the page may show anything meanwhile. Once the game or the party is over,
  or the chair was given away, the seat is *gone* and nothing calls any more.
- Dropping the `Lan` leaves the party; at the host it ends it.

## What the host's client does

It starts the program, writes `host::Begin`, and reads `News::Begun` with the
port, the key and its own pass, or `News::Failed`. Then it connects to its own
room at `127.0.0.1`.

All of it is in `baylee-party-client` too: `Page::Firewall`, `Opening`, `NotOpen` before
the party is there, and then `Inside` with a `door`. Two rules are the client's own. The
page says that the party's network is gone only after two seconds without one, so a move
does not flicker. And the answer to "Is this *Mira*?" (`Press::Same`) names both people,
so that it cannot meet the next question.

| `News` | The host sees |
| --- | --- |
| `Door { code, .. }` | the code, large |
| `Door { networks, .. }` | the one that is `open`: its name and address, which guests type; the others to pick from (`Order::Network`), a `tunnel` with the warning below. With none `open` the party goes on for this computer |
| `Door { heard, .. }` | where the party stands, one sentence each under "Which network" |
| `Door { crowded: true, .. }` | "Many connections are waiting at the door. Somebody may be keeping others out. Whoever was here before still gets in." |
| `Came { person, address }` | nothing by itself; kept for `Same` |
| `Door { code: None, locked: false }` | "New code…" for a moment |
| `Door { locked: true, guessed: false }` | "Nobody else can come in" and **Unlock** |
| `Door { locked: true, guessed: true }` | "Somebody is guessing the code" and **Unlock with a new code** |
| `Failed(why)` | why there is no party |

`Order`s: `Lock`, `Unlock`, `NewCode`, `Remove`, `Same`, `End`, `OpenTable`,
`CloseTable`, `Configure`, `House`, `Free`, `Team`, `NameTeam`, `Places`, `Start`,
`LetHousePlay`, `Again`. Each is answered with its number like a guest's
request, with the same `Refusal`s. `Unlock` and `Remove` always make a new code.

`FromParty::Record { table, piece }` is the next piece of that table's record, as
the engine made it: the client writes it to a file, the program touches no disk. With
`baylee_client_table::lan::records` it is one file for each game, in the folder and within
the bounds of offline games, complete as soon as the game is over.

Whoever loses their pass (a client started again) comes in with the code as a new
person. When a newcomer has the name of somebody who is away, the host's client
asks, and sends `Same { person, was }` on a yes: they get the name and the chairs,
and the one from before cannot come back. Only the host can know this, so no guest
can claim it, and anybody with the code can type any name. So the question says
both and shows the address (`News::Came`): "Is this *Mira* from before? They come
from 192.168.0.31. If you say yes, they get Mira's name, chair and hand, and the
first Mira cannot come back. Ask them if you are not sure."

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

New connections: ten at once and then one a second from an address, forty and then
eight a second from everybody. Sixteen may be waiting to prove something, four from
one address. An address somebody at the party speaks from has twelve places of its
own and comes faster, so strangers keep nobody out who is in. Ten minutes after that
person left it is an address like any other. Whoever proves the
code has thirty seconds to come into the room; until then nobody sees them, and
afterwards their place is free. One address has two such places, and a third takes
the first one's.

Whoever does not read is cut off: at most 8 MiB wait for one connection, and once it
is over the rest has five seconds. A client that comes back too often is closed
without an answer and tries again a second later. A connection is read at 256 KiB a
second after a burst of 2 MiB, whatever its frames are made of.

## Finding a party

Not built. One question and one answer of 320 bytes each over UDP
(`baylee_party_wire::find`). An answer is a hint for the list; only the code
proves the host. One party that answers on two networks is one row, by its id.

Anybody can answer with somebody else's id. So a row keeps **every** address that
answered for it and never replaces one by another: a guest who has a pass tries
them in turn and lets the pinned key decide (`tls::to_the_party`), and for a guest
who has none two different names or addresses under one id are two rows.

## Which network

Beside 127.0.0.1 the program listens on one address: this computer's own IPv4
address on one network. Not on `0.0.0.0`, and not on IPv6: guests type an IPv4
address. Whoever connects must be on that network by its mask, everybody else is
closed unread. So a company's tunnel or a second network on the same computer does
not reach the party.

`reach::Choice` opens a network by itself only when it is the one ordinary network
there is; two cards on the same network are one. With several it opens none and
asks, because no rule tells a VPN that looks like a network card from the network at
home, and the way out of the computer may lead through either. Once it has asked,
only the host's answer counts, also when one of them goes away.

`tunnel` in the list means "looks like a VPN", and no such network is ever opened by
itself. A missing card number, a VPN's name or the card number of a known VPN
program is a sure sign. A network wider than /16, or one that carries less than 1500
bytes in one piece, is a guess, since some networks at home are like that: it is
marked, and a network beside it is asked about too. What has no room for a neighbour,
and what a computer shares only with its own virtual machines, is not in the list.

When the host picks another network, everybody who came over the old one is hung up
on. A network that goes away is waited for: a party does not move because a cable
was pulled.

The page always says where the party stands, `Door::heard`:

| | The host reads |
| --- | --- |
| `Network` | the name and address of the one that is `open` |
| `Choose`, one of them is no `tunnel` | "This computer is on several networks. Choose the one your guests are on." |
| `Choose`, each is a `tunnel` | "This computer is only on networks that look like a VPN. Choose one only if your guests are on it." |
| `Waiting` | "The party's network is gone. Choose another, or wait until it is back." |
| `Nowhere`, or `Failed(NoNetwork)` | "This computer is on no network with an IPv4 address, so nobody else can join." |
| `Failed(System)` | "On Windows, Baylee cannot open a party to your network yet. You can join one that somebody else hosts." |

Beside a `tunnel` in the list, and before the host opens it: "This looks like a VPN.
People at its other end could reach your party."

`Failed(System)` comes from one constant, `HEARD_ON_NETWORKS` in
`baylee-party-wire`, which the client asks too: Windows
is refused until the steps under "To try on Windows" have been done once. A party for
this computer only (`Reach::Computer`) opens there as everywhere, and so does
joining somebody else's.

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
first (`baylee_party_firewall`, with the path of `baylee-party.exe`):

1. `rule(program)` before every party that others should reach. `Missing`: the
   screen explains in our words that Windows will ask for an administrator's yes,
   once, and what for.
2. **Allow** calls `allow(program)`. Windows asks; `netsh` out of the system folder
   adds one inbound rule: TCP, our port, private networks, own subnet. `Present`
   means that this very rule is there and on, not only its name. The rule names no
   program: each update is a new folder, and Windows would ask again every time.
   `Refused` or `Failed`: the party does not open to the network, and the text says
   that somebody else can host and this player can join them.
3. `Blocked`: another rule keeps guests from this program, and it wins. Mostly
   Windows made it when somebody closed its question. The screen says that, and that
   Windows asks **twice** now: `allow(program)` takes that rule away and then adds
   ours. Each change is one question, so it is one more when our own rule is there
   and was changed by hand.
   `Barred`: a rule keeps everybody from our port, whatever the program. A person
   made it, so nothing is asked and nothing changed: "A firewall rule on this
   computer blocks port 28799. Whoever set it up can remove it."
4. **Not now**: the text of 2, nothing changed.
5. The settings have a switch "Let others on this network join my parties". Turning
   it off calls `forget()`, so that no rule outlives the wish for it. It is on
   while `rule(program)` is `Present`.

All of them wait for a program or for the player: not on the frame thread. The
crate that links it adds it to the workspace's dependencies and to `check-client` in
`.cargo/config.toml`, which a test in `baylee-tools` asks for. A
network that Windows counts as public stays closed; the screen names the setting.

What the rule allows is a **port**, not a program: any program on this computer that
listens on TCP 28799 can be reached through it, by computers of the own subnet and
while Windows counts the network as private. While no party is open, and no other
program listens there, nothing answers. The screen of step 1 says this in one
sentence.

To remove it: the switch of step 5. Without Baylee: "Windows Defender Firewall with
Advanced Security", Inbound Rules, `Baylee LAN party (TCP 28799)`, Delete; or as an
administrator

```text
netsh advfirewall firewall delete rule name="Baylee LAN party (TCP 28799)"
```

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

No automated test can answer Windows' own questions, so this is done once, and until
then no party is opened to a network on Windows. Joining one works there already: a
guest only connects outwards, which Windows asks nothing about, and nothing on that
way looks at `HEARD_ON_NETWORKS`.

**Part A** needs nobody at the screen. In PowerShell over SSH as an administrator, in
**a checkout made for this and used by nothing else**, with its own `target` folder:
for a few steps it opens what a release must keep closed. Such a session has an administrator's rights already,
so Windows asks nothing here. The network must be `Private`:

```powershell
Get-NetConnectionProfile
ipconfig
cargo test -p baylee-party -p baylee-party-guest -p baylee-party-firewall
cargo test -p baylee-party what_this_computer_is_on -- --ignored --nocapture
cargo build --release -p baylee-party -p baylee-party-firewall --bins --examples
$t = "$PWD\target\release\examples\by_hand.exe"
$p = "$PWD\target\release\examples\party_by_hand.exe"
```

Every test passes. Two of them are about Windows: `a_child_holds_no_connection_open`
(it must fail once `set_no_inherit(true)` in `reach.rs` is `false`, so try that too)
and `windows_joins_a_party_but_does_not_host_one_yet`. The list of networks has the
room's with the address `ipconfig` shows and `Ordinary`; a VPN is `Tunnel` or
`Doubtful`. If it is `Ordinary`, the host is asked: no failure, but note its name and
`getmac /v`.

The rule:

| | Type | Must say |
| --- | --- | --- |
| 1 | `& $t rule` | `Missing` |
| 2 | `& $t allow; & $t rule` | `Ok(())`, `Present` |
| 3 | `& $t lines` | one line with `Profile=Private` and `LocalSubnet`. **Keep it.** If 2 said `Missing`, it shows why |
| 4 | `netsh advfirewall firewall set rule name="Baylee LAN party (TCP 28799)" new enable=no; & $t rule` | `Missing` |
| 5 | `& $t allow; & $t rule` | `Ok(())`, `Present` |
| 6 | `netsh advfirewall firewall add rule name="try" dir=in action=block program="$t"; & $t rule` | `Blocked` |
| 7 | `& $t allow; & $t rule` | `Ok(())`, `Present` |
| 8 | `netsh advfirewall firewall add rule name="try" dir=in action=block protocol=TCP localport=28799; & $t rule; & $t allow` | `Barred`, `Err(Failed)` |
| 9 | `netsh advfirewall firewall delete rule name="try"; & $t rule` | `Present` |

A guest from another computer, with that rule. `party_by_hand` starts the real
`baylee-party.exe`, so the constant is opened, in this checkout only and until step 12:

```powershell
(Get-Content crates\baylee-party-wire\src\host.rs) -replace '= !cfg!\(windows\);', '= true;' | Set-Content crates\baylee-party-wire\src\host.rs
cargo build --release -p baylee-party --bins --examples
& $p host
```

It says `heard: Network` with the address and a code. If it says `heard: Choose`, stop
it and start `& $p host <address>`. On the other computer, in a checkout of the same
commit:

```text
cargo run -p baylee-party --example party_by_hand -- join <address>
```

It asks for the code and says `in: 2 people are here`; the Windows side says
`somebody came from` with the guest's address. Then stop it with Ctrl+C, and:

| | Type | Must say |
| --- | --- | --- |
| 10 | `& $t forget; & $t rule` | `Ok(())`, `Missing` |
| 11 | `& $p host`, and `join` again on the other computer | `nobody answers at this address`: without the rule nobody comes in |
| 12 | stop it; `git checkout crates/baylee-party-wire/src/host.rs`; `cargo build --release -p baylee-party --bins --examples` | |
| 13 | `git status --short; Select-String "HEARD_ON_NETWORKS: bool" crates\baylee-party-wire\src\host.rs; & $p host` | nothing changed; `= !cfg!(windows);`; `no party: System`. **The constant is closed again**, in the source and in the program |

A guest on Windows, while hosting is refused: `party_by_hand host` on a macOS or Linux
computer, then `& $p join <address>` here says `in: 2 people are here`.

At the end the program for part B goes to the desktop:

```powershell
& $t lines
copy target\release\examples\windows_trial.exe "C:\Users\Public\Desktop\Baylee LAN-Test.exe"
```

`lines` may show rules that Windows made for `baylee-party.exe` in step 11; remove
them with `netsh advfirewall firewall delete rule name=all dir=in program="<path>"`.

**Part B** needs a person at the screen, signed in as usual, for a few minutes: start
`Baylee LAN-Test` on the desktop and do what it says. It asks in German for one X, one
No and three times Yes, and shows what only a desktop can: that Windows' own question
closed with X ends in `Blocked`, that a No is a `Refused`, that two Yes repair it, and
that a party with our rule is asked nothing. It removes its rule at the end. Over SSH
afterwards:

```powershell
type C:\Users\Public\Documents\baylee-lan-test.txt
del C:\Users\Public\Documents\baylee-lan-test.txt, "C:\Users\Public\Desktop\Baylee LAN-Test.exe"
```

Then delete the checkout.

A standard user's own account is not tried before 0.5.0. For them the same question
wants an administrator's password, and without one it is the No of part B.

**Passed** when part A says what it must and every line in the file begins with `gut`.
Then, in one commit: `HEARD_ON_NETWORKS` in `crates/baylee-party-wire/src/host.rs`
becomes `true`, the first half of `windows_joins_a_party_but_does_not_host_one_yet` goes, and
the line of step 3 and the one with `Action=Block` in the file replace `OURS` and
`DECLINED` in the tests of `crates/baylee-party-firewall/src/list.rs`, which were
written from memory. Otherwise the constant stays, and the file goes to whoever works
on `baylee-party-firewall`.

## What the tests reach

`cargo test -p baylee-party` runs whole parties over this computer's loopback, on
every system. What needs other addresses gives the computer network cards, so it is
ignored there and has a command of its own, for Linux:

```text
cargo dev lan-network          # in a user namespace, where the system gives one to everybody
cargo dev lan-network --sudo   # in a namespace made as root, where it does not
```

Everything happens in a network namespace that ends with the test; the system's own
network is not touched. No gate and no CI job runs it. Run it by hand before every
release (`docs/releasing.md` §"Cutting one") and after a change to `reach.rs`,
`strangers.rs`, or how `lib.rs` listens. Only it shows that

- with several networks the party is heard on none until the host picks one;
- it listens on the chosen network's address and on no other, and a peer from
  another network is closed unread;
- moving the party hangs up on the old network, and a pulled cable moves nothing;
- a crowd of strangers from several addresses keeps nobody out who is at the party.
