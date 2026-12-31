# Playing Baylee

**English** · [Deutsch](playing.de.md) · [back to the README](../../README.md)

- [The first start](#the-first-start)
- [Accounts and guests](#accounts-and-guests)
- [Decks](#decks)
- [Tables](#tables)
- [The keys](#the-keys)
- [Watching, and coming back](#watching-and-coming-back)
- [Booster draft](#booster-draft)
- [LAN party](#lan-party)
- [Friends and chat](#friends-and-chat)
- [Replays](#replays)
- [Reporting a problem](#reporting-a-problem)

## The first start

Baylee opens on its sign-in page. From there:

- **Play offline** takes you straight to the lobby: decks, the deck builder
  and games against the house AI. It needs no account and no server. Card
  pictures are loaded from Scryfall when the computer is online.
- **Sign in** with a Baylee account, then choose a gateway (a Baylee server).
  **Baylee Sanctuary**, the public one, is in the list already; you add others
  by their address.
- **Continue without an account** shows the same list of gateways, for those
  that take guests.

<kbd>?</kbd> shows every key that works right now, on any screen.

The **lobby** is a tavern with a round table. The things on it are the ways
into the game: the deck box is *Play*, the shield *Ranked*, the tower the
*Tower*, the hourglass the Daily and Weekly *Challenges*, the map *Adventure*,
and the book is your profile, with your ranks, awards, decks and games. In a
small window and on a phone the same places are panels in a list.

## Accounts and guests

**On Baylee Sanctuary** you sign in with a **Baylee account**, which lives at
Baylee Central, the project's account service. You create it on the website,
at [baylee.app/register](https://baylee.app/register): a *username* (3 to 24
characters: letters a–z, digits, and `.`, `_` or `-` between them) and a
password. No e-mail address is asked for. Only you see the username; other
players see a display name and a short tag, such as `Alice#af03`. Signing in
brings back your list of gateways and your settings. The session renews itself
while Baylee runs, for up to 12 hours, and then you sign in again.

Before the first gateway, the client shows **Baylee Central's terms of use**;
your acceptance is kept with the account, so another computer does not ask
again. You can export your data and delete your account on the website, in
your account's privacy settings.

**An account from before beta.8** on Baylee Sanctuary needs no new one: the
first time you sign in with it in the client, with the same username and
password, it moves to Baylee Central, and your decks and settings come along.
This works until 30 June 2027; after that an account that has not moved cannot
move any more.

**On a gateway that takes guests**, such as one a friend runs for a group, you
only choose a display name. A guest can build decks and play, but cannot upload
sleeves or playmats, and is deleted when it signs out, after 30 days without
use, or from the client at any time; everything that belongs to it goes with
it. Whom a gateway lets in (guests, Baylee accounts or both) is its operator's
choice.

A gateway may have **terms of use** of its own: you are shown them when you
first sign in there, and again when they change. Where the operator names a
legal notice (Impressum), the client links it under *About*, beside the terms
and under *Settings → Network*.

## Decks

In the deck builder you search the card pool (if you like, only cards that
play exactly as printed), set main deck, sideboard and commander, watch the
mana curve, and pick a printing for each card. A deck can be imported from and
exported to text: Baylee's own, JSON, YAML and Moxfield's text export
([docs/play/deck-format.md](../play/deck-format.md)). The builder checks the
deck against its format, ban list included, and warns when a card does not
play as printed yet. The gateway keeps every version of an online deck, and a
registered account can give a deck its own sleeve and playmat. A card the
gateway's operator has blocked is marked, with the reason.

The **ban lists** stand in the client with their history. European Highlander
follows the list of its own council and updates itself
([docs/play/banlists-and-formats.md](../play/banlists-and-formats.md)).

## Tables

Open a table with 2 to 8 chairs and, if you like, a name and a password. As
host you decide

- **who sits where**: another player, the house AI at the level you choose,
  or a [language model](language-models.md). You can remove a seated player;
- **the teams**, Two-Headed Giant among them, the starting life and free
  mulligans;
- **the time for each decision**, from 10 seconds to 60 minutes, or none;
- **which formats** the table admits, which ban list holds for each of them,
  and whether it must be kept or only warns;
- whether others may **watch**.

A deck that names a commander plays Commander. Every player picks a deck and
says *Ready*, and the host starts. When the game ends, the table can play
again.

The **house AI** plays at five fair levels, *Novice*, *Casual*, *Steady*,
*Sharp* and *Expert*: it sees what its seat sees. A sixth, *Seer (unfair)*,
also looks at hidden cards and says so in its name.

## The keys

The game asks and you answer: the cards you can play light up, and the bar at
the bottom says what is being asked. With teammates you can choose to show
each other your hands. You can play with the mouse or entirely with the
keyboard. The most important keys:

| Key | Does |
| --- | --- |
| <kbd>Space</kbd> | Confirm / pass priority / pay |
| <kbd>Enter</kbd> | Act on the card under the cursor, else pass |
| <kbd>W</kbd> <kbd>A</kbd> <kbd>S</kbd> <kbd>D</kbd>, <kbd>E</kbd> | Move the card cursor; play or select the card under it |
| <kbd>Esc</kbd> | Cancel (step by step), put away a revealed card |
| <kbd>Tab</kbd> / <kbd>⇧ Tab</kbd> | Fast-forward to the next phase / next turn (decisions stay yours) |
| <kbd>F6</kbd> / <kbd>F7</kbd> | Let the stack resolve / nothing more this turn |
| <kbd>K</kbd> / <kbd>B</kbd>, <kbd>Y</kbd> / <kbd>N</kbd> | Mulligan: keep / put a card on the bottom; yes / no |
| <kbd>T</kbd>, hold <kbd>Cmd</kbd>/<kbd>Alt</kbd> | Card text instead of the picture (switch / only while held) |
| <kbd>Shift</kbd> over a preview | Turn the card to its back or other half |
| <kbd>G</kbd>, <kbd>L</kbd> | Zone browser (graveyards, exile, stack), game log |
| <kbd>F8</kbd> | Report a problem |
| <kbd>?</kbd> | Every key that works right now |

Every key can be rebound in the settings, and a signed-in account keeps its
bindings with the account. [docs/keyboard-map.md](../keyboard-map.md) has the
complete list.

## Watching, and coming back

If a table allows it, anyone signed in to the gateway can press *Watch* in the
lobby and follow the game from the public view: no hands, no hidden cards. The
players see how many are watching.

**If your connection drops**, your chair waits for you: the client reconnects
by itself until the table's window has passed (three minutes unless the table
sets another), and the other players see a countdown. If you are not back in
time, the house AI plays your chair until you return. After a restart the
lobby leads back to a game or a table that waits for you.

## Booster draft

*Play → Draft*, on a gateway. Every set whose cards are all playable is
drafted with boosters built like the printed ones; *Baylee packs* deal from
every card there is, and a *cube* takes your own list. A draft seats two,
four, six or eight, with a password if you like. The house fills the open
chairs, and picks for you when your time runs out. Then you build at least 40
cards out of what you drafted and play the rounds
([docs/client-lobby.md § Booster draft](../client-lobby.md#booster-draft)).

## LAN party

People on one network play together without an account, without a server and
without the internet. It works between computers with Windows, macOS and
Linux; everybody needs the same version of Baylee.

**To host:** choose *Play offline*, then *Play*, and open the invitation on the
table (or *LAN party* in the menu). Enter your name and press *Open party*.
Baylee shows an address and a six-digit code: tell your guests both. You can
let nobody else in, make a new code and send somebody away.

**To join:** open the same sheet, type the host's address, then the code.

Good to know:

- The game runs on the host's computer. Whoever controls that computer could
  see every hand, and Baylee says so before you join. We learn nothing of a
  LAN party.
- **Windows** asks the host once whether others on the network may connect.
  Your network has to count as *private* there. A switch in the settings takes
  the permission back.
- **macOS** may ask whether Baylee may use the local network, also again
  after an update.
- **Linux** asks nothing. If a firewall is on, open TCP port 28799.
- A phone or the browser cannot take part.

How it works, and how it is protected:
[docs/play/lan-party.md](../play/lan-party.md).

## Friends and chat

On a gateway with chat (Baylee Sanctuary has it), the **friends drawer** lists
your friends and whether they are online, playing or watching. Add a friend by
name and tag (`Alice#af03`), with an invite link, or from the players you
recently sat with. From a friend's row you can whisper to them, watch their
table or invite them to yours. Groups are chats for several friends. At a
table, everyone seated has a table chat, and every team its own. The *Lobby*
tab is one chat for everyone on the gateway.

**What is encrypted.** Whispers, group, table and team messages are
**end-to-end encrypted**: they are locked on the sender's computer for the
computers of the people in the conversation, and only those can open them.
The lobby chat is not: it is public, the gateway passes it on as plain text
and keeps its last 50 lines in memory only, until it restarts. Here,
honestly, is what the encryption means:

- **The server cannot read your messages.** It passes them on and keeps
  them, still encrypted, until they are delivered, for at most 14 days
  (the operator can choose 1 to 30; a guest's are kept for 1 day).
- **The server does see** who writes to whom and when, how long a message
  is, who is in a group and what the group is called, who is friends with
  whom, and who is online and at which table. It keeps no log of any of
  this.
- **Your devices are the weak point.** A message can be read on every
  device the people in the conversation use Baylee on, as long as those
  devices really are theirs. To be sure, compare **safety numbers** with a
  friend (the lock line at the top of the chat opens them). Anyone who can
  use your computer while chat is unlocked can read the history kept on it.
- **Your keys are locked with your password.** On your computer the chat
  keys and history sit in a vault that your account password opens. With a
  Baylee account they are also backed up, encrypted on your computer, so a
  new computer gets them back. A guest's keys live in memory only.
- **Table chat** goes only to the people seated at the table. Spectators,
  the house AI and language models never receive chat, and chat is never
  part of a game record or a replay.
- **Reporting a message** sends that one message, and nothing else of the
  conversation, to the gateway's moderators.

The chat's settings hold who may whisper to you, how long your history is
kept, sounds, and the list of your devices. [docs/privacy.md](../privacy.md)
lists exactly what the gateway keeps.

## Replays

*Replays* in the lobby's header opens your book at its games:

- **Games against the house**, kept on your computer (the last 20, and any
  you archive).
- **Online games** you sat at, from the gateway, on any computer you sign
  in on.

A replay has its own controls at the bottom of the table: a timeline with
one cell per turn, play and pause, a moment or a turn back and forward,
start and end, and speeds from ½× to 8× (the keys: <kbd>Space</kbd>,
<kbd>←</kbd> <kbd>→</kbd>, <kbd>⇧ ←</kbd> <kbd>⇧ →</kbd>, <kbd>Home</kbd>
<kbd>End</kbd>, <kbd>-</kbd> <kbd>=</kbd>). The seat chip chooses **whose
view** you see: your own seat, the public table, every hand at once, or any
other player's seat.

**Who sees your hidden cards.** For each online game you decide whether the
other players may see your hand and library in that game's replays. For
games played from beta.7 on, sharing is **on** unless you switch it off
(the end-of-game screen shows it ticked, and the game's menu among your
replays changes it at any time). For games played before beta.7 it is off,
because nobody was asked then. The house and language models always share.
A seat whose player said no shows a lock, and its hand stays hidden.

**Nothing is deleted.** *Archive* moves a game out of your list (and brings it
back); the record stays on the gateway, because game records are used to train
the house AI and to balance decks ([docs/privacy.md](../privacy.md) says what
a record holds: no chat, and no names once an account is deleted). A replay is
played again by today's version of the engine; where that cannot be checked
against what the table showed back then, the timeline marks it.

## Reporting a problem

Press <kbd>F8</kbd> at the table or in the lobby, or use *Report a problem* in
the menu. A report goes to the gateway you are signed in to. It always
includes its kind, your text, the client version and, at a table, the game's
id.

Anything more has **one checkbox each**, and every box starts ticked:
untick what you would rather keep before you press *Send*. The boxes are
system and hardware, the table as you see it, your game log (with players
renamed to "Player A", "Player B", …), your settings, a picture of the
Baylee window only, and at a table the game's whole record (every move and
every seat's cards, no names). "What is sent" shows every byte. Session
tokens and chat are never sent as text; an open chat window is in the
picture, so close it or untick the picture.

After a crash, the next start asks once whether crash reports may be sent. If
you are not signed in to any gateway, the report goes straight to the address
the build names, and with none named nothing is sent.
[docs/privacy.md](../privacy.md) lists everything the client, the gateway and
the feedback service keep.
