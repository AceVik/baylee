# LAN party

[Documentation](../README.md) › Ways to play

**What this is.** The **normative** reference for a party on a local network,
its messages and what each client shows. **For** client and network developers.
For a game with friends, see [Playing Baylee](../guide/playing.md#lan-party).

**In short.** One player hosts the party on their computer. Guests use its
address and a code. No account or internet connection is needed. The party
program runs beside the host's client and starts an engine for each table.

## Who runs what

```mermaid
flowchart TD
    accDescr: Guests and the host join the party over TLS. The host also controls the party over a local pipe. The party starts one engine per table.
    G(Guest client) -->|TLS| P(Party program)
    H(Host client) -->|Local TLS| P
    H -->|Host orders| P
    P -.->|One per table| E{{Local engine}}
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

```mermaid
flowchart TD
    accDescr: The guest asks for a party, retries if nobody answers, and enters with the code. A lost connection can return to the same party or time out.
    K(Knocking) --> N(NoAnswer)
    N -.->|Again| K
    K --> A(Answered)
    A -.->|Again| K
    A -->|Code accepted| I(Inside)
    I -->|Lost contact| C(Inside, calling)
    C -.->|Rejoined| I
    C -->|Timed out| O(Over)
    I -->|Party ends| O
```

A refused code leaves the guest on `Answered` with the reason. The
[page types](../../crates/baylee-party-client/src/page.rs) name the states,
and [the wire types](../../crates/baylee-party-wire/src/lib.rs) settle any
disagreement about a message.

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
| `Failed(System)` | "Baylee cannot open a party on this computer. You can join one that somebody else hosts." |

Beside a `tunnel` in the list, and before the host opens it: "This looks like a VPN.
People at its other end could reach your party."

`Failed(System)` comes from one constant, `HEARD_ON_NETWORKS` in
`baylee-party-wire`, which the client asks too. It is `true` on every system; for one
where hosting is not tried yet it is the one place to say no. A party for this computer
only (`Reach::Computer`) opens there all the same, and so does joining somebody else's.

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
- **The port is the party's alone** while it listens. On Windows that has to be asked for
  (`SO_EXCLUSIVEADDRUSE`), on both sockets.
- **What a stranger's bytes reach**: the TLS reader and the two fixed forms.
  `tests/party/siege.rs` attacks the running program, `tests/hostile.rs` in the wire
  crate its readers, `crates/baylee-party-wire/fuzz` the same with coverage.

## Letting guests through on each system

**Windows.** Its firewall asks when a program listens, and answers wrongly for
many: a player without administrator rights gets a rule that *blocks*, whatever
they click, and so does everybody who closes the question. So the client asks
first (`baylee_party_firewall::Firewall`, with the path of `baylee-party.exe`), before
the party's program is even started. `Page::Firewall` is that step:

| `rule`, `question` | The host reads |
| --- | --- |
| `Missing`, `NotYet` | "So that others can join, Windows has to let them through to your party. When you press “Allow”, Windows asks whether the “Network Command Shell” by “Microsoft Windows” may make changes to this computer. Answer “Yes”. This is needed only once." And below: "This opens TCP port 28799 to the other computers in every network that Windows counts as private, for whatever program on this computer listens there. Nobody can join in any other network. You can turn it off again in the settings, under “Gateway & downloads”." **Allow**, **Not now** |
| `Blocked`, `NotYet` | "Windows keeps guests away from Baylee, mostly because its own question was closed once. When you press “Allow”, Baylee first has every rule removed that Windows has for incoming connections to its party program, also one that lets somebody in. Windows asks more than once whether the “Network Command Shell” … Answer “Yes” each time.", and the same below. **Allow**, **Not now** |
| either, `Asking` | "Windows is asking now. Its question may be behind this window." |
| either, `No` | "Windows did not allow it, so there is no party. Try again, or let somebody else host and join them.", and the same below. **Allow**, **Not now** |
| `Barred` | "A firewall rule on this computer blocks TCP port 28799. Whoever set it up can remove it." **Try again** |
| `Shut` | "Windows is set to block all incoming connections. You can change that under “Windows Security”, “Firewall & network protection”, “Private network”." **Try again** |
| `NotPrivate` | "Windows counts this network as public, and lets guests in only on a private one. If it is your own network, you can change that: in the Windows settings under “Network & internet”, open the network's properties and choose “Private network”. Baylee never changes this itself." **Try again** |
| `Unknown` | "Windows does not say whether guests can come in." **Try again** |

- **Allow** calls `allow()`. Windows asks; `netsh` out of the system folder adds one
  inbound rule: TCP, our port, private networks, own subnet. The rule names no program:
  each update is a new folder, and Windows would ask again every time. Each change is one
  question, up to three: where a rule keeps guests from the program, every inbound rule
  for the program is deleted first, because `netsh` picks rules by name, program and port
  and not by what they do; and our own is made anew when somebody changed it by hand.
  `netsh` runs in the system folder.
- **A party opens only when the rules, read again, let guests in.** What `netsh` or the
  question said does not count, and neither does what cannot be read. `Present` means that
  this very rule is there and on, not only its name.
- A person made what is `Barred` or `Shut`, so nothing is asked and nothing changed.
- **While the party is open** the client looks again every five seconds, and at once when
  the party moves to another network. The code is not shown before the first look. What
  keeps guests out is `Door::wall`, and it goes first on the page. The client locks the
  party with it (`Order::Lock`) before it says so, and opens it again with a new code when
  it is gone, unless the host had locked it or locks it meanwhile:

| `Door::wall` | The host reads, above everything else |
| --- | --- |
| `Missing`, `Blocked` | "Nobody else can join now. Windows does not let guests through any more. End the party and open it again: Windows will ask you then." |
| the others | "Nobody else can join now." and the sentence from above without its button; it goes by itself |

- The settings have a switch "Let others on my private networks join my parties"
  (`Permission` in `baylee-party-client`), only on Windows. It is on while our rule is
  there, and turning it off takes the rule away, with one question of Windows'. So no rule
  outlives the wish for it. Turned on it is by opening a party. Uninstalling Baylee asks
  for no administrator and leaves the rule, so the switch says to turn it off before.

All of it waits for a program or for the player: not on the frame thread. The
crate that links it adds it to the workspace's dependencies and to `check-client` in
`.cargo/config.toml`, which a test in `baylee-tools` asks for.

What nobody but the player can see: a firewall by another maker, and what a company's
policy adds. So while nobody has joined, the page also says: "If nobody can join, another
firewall may be in the way. Baylee needs TCP port 28799."

What the rule allows is a **port**, not a program: any program on this computer that
listens on TCP 28799 can be reached through it, by computers of the own subnet and
while Windows counts the network as private. While no party is open, and no other
program listens there, nothing answers.

To remove it: the switch in the settings. Without Baylee: "Windows Defender Firewall with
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

Do this again when `baylee-party-firewall` or the way a party listens changes, and with a
new Windows. Joining needs none of it: a guest only connects outwards, which Windows asks
nothing about.

**What somebody answers** is tested on every system, with a Windows whose rules and
answers the test plays (`baylee_party_firewall::played`; `tests.rs` there and
`worker/tests/wall.rs` in `baylee-party-client`): no, yes, yes twice, a rule that is there
already, a `netsh` that does not start, fails, hangs or changes nothing, Windows' own
question closed, a public network, a list that cannot be read. Unless a yes worked, the host reads
one of the sentences above and the party's program is not started.

**What Windows does with it** is tried over SSH by an administrator, and nobody sits at
the screen: such a session has the rights already, so Windows asks nothing. Nothing of
Windows is changed for it but the firewall rules named here and, where its owner allows it,
whether the network counts as private. Both are taken back at the end. It needs a second
computer in the same network. Use **a checkout made for this and used by
nothing else**, with its own `target` folder: it is deleted at the end.

```powershell
Get-NetConnectionProfile
(Get-Item $env:windir\System32\netsh.exe).VersionInfo.FileDescription
cargo test -p baylee-party -p baylee-party-guest -p baylee-party-firewall -p baylee-party-client
cargo test -p baylee-party what_this_computer_is_on -- --ignored --nocapture
cargo test -p baylee-party-firewall the_system_s_own -- --nocapture
cargo build --release -p baylee-party-firewall --examples
$t = "$PWD\target\release\examples\by_hand.exe"
```

- Every test passes. Two are about Windows: `a_child_holds_no_connection_open` (it must
  fail once `set_no_inherit(true)` in `reach.rs` is `false`, so try that too) and
  `windows_joins_a_party`.
- The list of networks has the room's with the address `ipconfig` shows and `Ordinary`; a
  VPN is `Tunnel` or `Doubtful`. If it is `Ordinary`, the host is asked: no failure, but
  note its name and `getmac /v`.
- The last test prints each address with `true` for a private network. That has to be what
  `Get-NetConnectionProfile` says. If the room's network is `Public`, `& $t rule` must say
  `NotPrivate`: note that, it is a proof too. Then, with the owner's yes, make it private,
  and `Public` again after step 14:

  ```powershell
  Set-NetConnectionProfile -InterfaceAlias "<its InterfaceAlias>" -NetworkCategory Private
  ```

  Windows then drops every connection that is open, the SSH one too, and takes new ones.
  So give this command a call of its own, and connect again for the rest.

- The second line is what Windows' question calls `netsh`, in the language of this Windows.
  The page has to call it the same.

The rule:

| | Type | Must say |
| --- | --- | --- |
| 1 | `& $t rule` | `Missing` |
| 2 | `& $t allow; & $t rule` | `Ok(())`, `Present` |
| 3 | `& $t lines` | one line with `Profile=Private` and `LocalSubnet`. **Keep it.** If 2 said `Missing`, it shows why |
| 4 | `netsh advfirewall firewall set rule name="Baylee LAN party (TCP 28799)" new enable=no; & $t rule; & $t allow; & $t rule` | `Missing`, `Ok(())`, `Present` |
| 5 | `netsh advfirewall firewall add rule name="try" dir=in action=block program="$t"; & $t rule; & $t allow; & $t rule` | `Blocked`, `Ok(())`, `Present` |
| 6 | `netsh advfirewall firewall add rule name="try" dir=in action=block protocol=TCP localport=28799; & $t rule; & $t allow` | `Barred`, `Err(Failed)` |
| 7 | `netsh advfirewall firewall delete rule name="try"; & $t rule; & $t forget; & $t rule` | `Present`, `Ok(())`, `Missing` |
| 8 | `(Get-ItemProperty HKLM:\SYSTEM\CurrentControlSet\Services\SharedAccess\Parameters\FirewallPolicy\FirewallRules).PSObject.Properties.Value \| Select-String "Defer=User" \| Select-Object -First 4` | what Windows' own question wrote on this computer when it was answered for other programs. **Keep one with `Action=Block`**, if there is one |

A party.
`host_by_hand` is the client's own way without its screen: it says each page as a line and
takes a line for a press.

```powershell
cargo build --release -p baylee-party -p baylee-party-client --bins --examples
copy target\release\baylee-party.exe target\release\examples\
$h = "$PWD\target\release\examples\host_by_hand.exe"
$t = "$PWD\target\release\examples\by_hand.exe"
$program = "$PWD\target\release\examples\baylee-party.exe"
```

`join` is, on the other computer and in a checkout of the same commit,

```text
cargo run -p baylee-party --example party_by_hand -- join <address>
```

| | Do | Must happen |
| --- | --- | --- |
| 9 | `& $h` | `no party: Missing, NotYet`, and nothing else |
| 10 | type `allow` | `guests come in; Network at <address>, code …, 1 here`. If it says `Choose`: `network <address>` |
| 11 | `join`, with that code | there `in: 2 people are here`; here `2 here` and `1 here` again |
| 12 | leave it open; in a second session `& $t forget $program` | within seconds here `NOBODY COMES IN: Missing`; `join` says `nobody answers at this address`. **The guest is refused, and the host reads why** |
| 13 | type `end`; `& $h` again, then Ctrl+C | `Over(Ended)`; then `no party: Missing, NotYet`: without the rule none opens |
| 14 | `& $t lines $program` | nothing. Rules that Windows made by itself in 9 to 13 are shown here: keep them, then `netsh advfirewall firewall delete rule name=all dir=in program="$program"` |

A guest on Windows: `party_by_hand host` on a macOS or Linux
computer, then `target\release\examples\party_by_hand.exe join <address>` here says
`in: 2 people are here`. Then delete the checkout.

**Done on 24.12.2026** on Windows 11 (10.0.26100) with 4e8fdc87db, a Mac as the guest:
steps 1 to 3 and 7 to 14 said what they must, and `NotPrivate` before the network was made
private. Beyond the steps, a host that runs in the signed-in session without
administrator rights opened a party once the rule was there, a guest came in, and Windows
asked nothing and wrote no rule of its own; when the network became `Public` during that
party, the host read `NOBODY COMES IN: NotPrivate` and the guest found nobody. A guest on Windows,
with its network `Public`, came into a party on the Mac. Step 3's line
is `OURS` in `list.rs`. Steps 4 to 6 were left out, because they add or change rules by
hand; no rule with `Action=Block` was there for step 8.

**With somebody at the screen, on the same day** (1bab024bc9, the same computer, the client
itself, a Mac as the guest): in a public network no party opened and the page said why; once
the network was private, *Allow* and a yes to Windows' question let the guest in, and the two
played; a party ended with the guest in it opened again at once. Every party test passed
there, `a_party_opened_again_finds_its_port` among them. This walk is the shortest way to try
the whole path again: a client with a profile of its own (`XDG_CONFIG_HOME`,
`XDG_CACHE_HOME`), started by whoever sits there.

**Not proven yet**: what Windows writes when its own question is closed. If it does ask and
somebody closes it, the rule it makes is found within five seconds and the host reads that
nobody can join. The switch that takes the rule back was not pressed by hand; `forget` in
step 7 is what it runs. A standard user's account is not tried either: for them the same
question wants an administrator's password, and without one it is a no.

**Passed** when every line says what it must. The lines of steps 3 and 8 are `OURS` and
`DECLINED` in `crates/baylee-party-firewall/src/list.rs`. The second is still written from
memory: when Windows has written one, it takes its place, with the test's own path in it,
because the real one is somebody's folder.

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
