# Dictionary

[Documentation](README.md) › Words

**What this is.** The words Baylee uses for something of its own, and the
words that could mean two things. **Normative** for documents, code comments
and what the game says. **For** everybody who reads or writes here.

**In short.** A *table* is where people sit down, a *game* is what they play
there, and a *seat* is a place in it. The *client* is on your device, the
*gateway* is the server you play on, the *engine* knows the rules, and
*Central* keeps the accounts. A *view* is what one seat may see. Where a word
has two meanings, this page says which one to write.

It is no glossary of Magic, and a word that is obvious from the code is not
here. Whoever needs a new word adds it in the same change.

## The programs

| Word | Means |
| --- | --- |
| **client** | the program a player starts: desktop, Android test build or browser |
| **gateway** | the server players connect to: lobby, tables, chat, replays. One operator, one gateway |
| **Baylee Sanctuary** | the public gateway |
| **Central** (Baylee Central) | the one service for accounts, friends, the ranked queue and ratings. A repository of its own |
| **agent** | `baylee-agent`, the program at a gateway that starts engines. A coding assistant is an *AI agent* or a *session*, never "the agent" |
| **engine** | the rules, `crates/baylee-engine`: a library without network, clock or files |
| **engine process** | a running program that holds one game: `baylee-engine-server` at a gateway, `baylee-engine-local` on your device |
| **supervisor** | the part that starts the other programs and installs a new version |
| **LAN party** | an evening on one network without a gateway. "Party" means nothing else |

## At the table

| Word | Means |
| --- | --- |
| **table** | the place players sit down at. It has seats, house rules and a host, and shows in the lobby. In code and routes it is a *lobby game* |
| **waiting room** (room) | a table whose game has not started |
| **game** | one play from the first hand to the result. It has one engine process, one id and one record |
| **duel** | a game of exactly two players, as in ranked play and the Tower. In the client's code `Duel` is the running game, whatever its size |
| **match** | a ranked duel with all that Central knows of it: the pairing, who hosts it, the result. It is one game, not the best of three |
| **seat** | a numbered place in a game. Views, questions and tokens belong to a seat |
| **chair** | the same place, when it matters who answers for it: the house can hold an absent player's chair, and the seat stays theirs |
| **curtain** | the moment a game opens for everybody at once, after all have loaded |

## What travels

| Word | Means |
| --- | --- |
| **view** | what one seat may see at this moment, complete and with nothing else in it |
| **question** | what the engine asks a seat: `Pending` in the engine, `ChoiceRequest` on the wire |
| **answer** | what comes back: `PlayerAction` |
| **frame** | on the wire, one message; in the client, one drawn picture. Say *message* and *picture* where both are near |
| **record** | everything needed to play a game again: how it was set up and every answer |
| **replay** | a record played again by an engine, to watch |
| **ticket** | a secret that opens one connection, once |
| **pass** | what Central gives a client for one gateway after signing in. It is signed and lasts an hour at most |
| **token** | a longer-lived secret: a session, a seat, an agent. The card kind is a *token creature* or a *token on the battlefield* |

## The computer players

| Word | Means |
| --- | --- |
| **house AI** (the house) | the opponent built in, `baylee-ai`, on five fair levels from *Novice* to *Expert*, and one that looks at hidden cards, *Seer (unfair)*. It follows written rules |
| **trained AI** | a neural net that has learned from games. The code and older pages also say BayleeAI, BayleeKI or Baylee-AI |
| **Mana-AI** | a small net with one job: how the house pays a cost |
| **language model** | a model such as Claude or GPT that plays a seat through the *seat bridge*, `baylee-seat` |
| **seat agent** | `baylee-seathost`, which runs language models for a gateway's players |

## The cards

| Word | Means |
| --- | --- |
| **card file** | the Rust file that says what one card does |
| **pool** | the cards compiled into the game: `crates/cards` |
| **ledger** | the list of every card there is with its number: `baylee-cards-index`. It only grows, so a stored number stays right |
| **catalog** | printed texts and printings in PostgreSQL, for search and translation. The rules never read it |
| **reader** | the part of code generation that turns a card's script into a card file |
| **reference** | the outside collection of card scripts the reader looks things up in. No file of it is in this repository |
| **codegen** | `cargo run -p xtask -- codegen`, which writes card files and tables |

A card file's **coverage** says how far it is:

| State | Means |
| --- | --- |
| `Implemented` | complete, and played by a test of its own |
| `Generated` | read completely, but no test plays it yet |
| `Partial` | playable with a named gap |
| `Unimplemented` | a stub: the card exists and does nothing |

**Who owns the file** is a second question. A *stub* and a *machine-owned*
file are written again by every codegen run, so a fault in one is mended in
the reader. A *hand-written* file is never touched by codegen.
[Cards](cards/cards.md#readers-and-ownership) has the rules.

## Words with several meanings

Never write these alone. Write the longer form.

### host

- **the table's host**: the person who opened the table and may change it.
- **the party's host**: the person whose computer runs a LAN party.
- **the ranked host**: the gateway Central chose to run a ranked match.
- **the hosting program**: whatever holds a game and builds its views, in
  code `baylee-gamehost`, `LocalHost` and `DuelHost`.

### server

A machine. For a program say *gateway*, *engine process* or *service*. To
players the gateway may be called "server" once, where it is introduced.

### session

- **a sign-in**: what a client gets after signing in, until it ends.
- **`Session`** in `baylee-gamehost`: one running game with its seats.
- **a work session**: one person or AI agent working on the repository.

### index

- **`CardIndex`**: a card's number in the ledger, written as a constant
  (`index::LIGHTNING_BOLT`).
- **`SubtypeId`**: a creature or land type's number. It only grows too.
- **ability index**: which ability of a card, in `AbilityRef`.

### ledger, projection, lock

- **ledger** alone is the cards' ledger. The one that numbers tokens is the
  *token ledger*.
- **projection** is a card's characteristics after all effects have been
  counted in. Writing the catalog's search tables is *rebuilding the catalog*.
- **lock**: say `Cargo.lock` for the file and *the cargo lock* for the rule
  that one heavy build runs at a time on a machine.

### bar, ledge, drawer, tray

Four panels of the client's table:

- **bar**: a seat's name, life and counters (`hud/seatbar.rs`).
- **ledge**: the edge above your hand with the question and its buttons
  (`hud/ledge.rs`).
- **drawer**: what grows out of the ledge when the question needs more room
  (`hud/ledge/drawer/`).
- **tray**: the panel that lists a pile, such as a graveyard, to read or to
  choose from (`hud/tray.rs`).

A player's mat has a ledge as well, the strip its bar lies on, and *shelf*
means that strip with its margin. Where both could be meant, write *the
mat's ledge* and *the hand's ledge*.

## Words of the daily work

| Word | Means |
| --- | --- |
| **gate** | the local checks before a change lands: `cargo dev gate`. The *rules gate* leaves the client out; the *full gate* does not |
| **land** | to put a finished, checked change on `main`: `cargo dev land` |
| **worktree** | a second checkout of the same repository. Never "tree" |
| **territory** (German *Revier*) | the crates and documents one work session answers for |
| **rules revision** | the number that keeps old records true: a fix that changes how a game plays applies from a new revision on |
| **normative** | where page and code differ, one of them has a fault. Most pages only describe |
