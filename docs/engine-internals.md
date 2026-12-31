# How the rules engine plays a game

[Documentation](README.md) › [Architecture](architecture.md#engine)

**What this is.** The **normative** reference for the rules engine.
**For** developers changing a rule, a card, a host or a simulation.

**In short.** Start with a preset and a card lookup. The engine runs
synchronously until it needs an answer or the game ends. Give it the seat
and its action. The same preset and the same answers in the same order must
reproduce every recorded hash, including in games under older rules.

## Answering a question

[`Engine`](../crates/baylee-engine/src/engine/mod.rs) exposes the current
question as `pending()`. `Pending` describes the permitted choices. For
example, the engine tells a seat which creatures may attack and what each
can attack. Clients and computer players choose among those options.

During [mulligans](../crates/baylee-engine/src/engine/mulligan.rs), several
players can decide at once. `awaited()` names them, `pending_for(seat)`
gives each one its question and `pending()` shows the lowest open seat.
Record the seat that answered, even when it answered first out of order.

Use `apply(player, action)` for every play. A second way to make a move
would bypass validation and rollback. Read the result through `state()`,
`journal()` and `snapshot_hash()`. Only the host sees the whole state.
[Each seat gets a view](architecture.md#hidden-information-and-seats).

```mermaid
flowchart TD
    accDescr: The engine checks an answer against the seat's question. Failure restores the checkpoint. Success advances the game until another question or a result.
    Q(Seat answers) --> E{{Rules engine}}
    E -->|Refused| R(Restore checkpoint)
    R -.-> Q
    E -->|Accepted| A(Advance play)
    A --> P(Publish next question)
    P -.-> Q
    A --> F(End game)
```

A player who plays a land normally gets priority again. Before that
happens, the [rules machine](../crates/baylee-engine/src/engine/progress.rs)
refreshes the land's characteristics, detects triggers, performs state-based
actions until the board settles and puts waiting triggers on the stack.
A trigger that needs a target can therefore ask a question before the
player gets priority.

## Find a rule

[Browse the reference folder](engine-internals/README.md).

CR numbers refer to the Comprehensive Rules. Start with the table below
for the part of the engine that carries out a rule.

| What to follow | Where to read |
| --- | --- |
| A card across zones | [Objects, setup and attachments](engine-internals/objects.md) |
| What a permanent is and who controls it | [Layers, control and phasing](engine-internals/layers.md) |
| Which seats are opponents | [Teams, table modes and leaving](engine-internals/players.md) |
| A spell from announcement to destination | [Casting, faces and copies](engine-internals/casting.md) |
| When and how to pay | [Permissions, miracle, madness and mana](engine-internals/payments.md) |
| Who can attack or block | [Combat and damage assignment](engine-internals/combat.md) |
| What a card remembers | [Events, sources and zone order](engine-internals/events.md) |
| When an ability goes on the stack | [Triggers and state-based actions](engine-internals/triggers.md) |
| What happens instead | [Replacement effects](engine-internals/replacement.md) |
| How much gets through | [Damage, prevention and redirection](engine-internals/damage.md) |
| How to finish an effect | [Resolution, targets and choices](engine-internals/resolution.md) |
| How to repeat a game | [Seeds, loops and recorded hashes](engine-internals/determinism.md) |
| How to try a move privately | [Forking a simulation](engine-internals/simulation.md) |

See also [mana notation](engine/mana-notation.md), [the cost
model](engine/cost-model.md) and [constraints on
answers](engine/pending-constraints.md).

### Star

[Which two opponents count for victory](engine-internals/players.md#star).

### Traitor

[How roles and the truce work](engine-internals/players.md#traitor).

### Hidden teams

[When a team becomes public](engine-internals/players.md#hidden-teams).

## Before changing a rule

1. Check the [replay contract](engine-internals/determinism.md#the-replay-contract)
   and the [rules revision](protocol/rules-revision.md#rules-revision). For a card, follow
   [the card procedure](cards/cards.md#a-fix-that-changes-how-a-card-plays).
2. If a question changes, follow it through [the protocol](protocol.md)
   to the client and each computer player. Each must be able to answer it.
3. Exercise the rule in a game. The [verification
   hooks](cards/verification-hooks.md) check properties that a single play
   cannot show.

For older training data, see [record conversion boundaries](history/2026-11-12-engine-records.md).
