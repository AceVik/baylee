# What the game remembers

[Documentation](../README.md) › [Rules engine](../engine-internals.md)

**What this is.** The **normative** context kept for later rules.
**For** authors of effects that refer back to a turn, object or event.

**In short.** Ask what the rule refers to and when it needs the answer.
A permanent may be gone by the time a trigger resolves. Use the context of
its departure for its last battlefield characteristics.

### Historical land count at turn start

`Engine::begin_turn` records `PerTurn::untapped_lands_at_start` after selecting
this turn's active player, before turn-start expiry and untap-step actions.
It counts visible untapped lands using their controller and projected types;
phased-out permanents are absent. The normal per-turn reset is followed by
storing this snapshot. First turns, extra turns and skipped untap steps use
the same path. `Amount::UntappedLandsAtTurnStart` reads it throughout the turn,
independently of whether the requesting ability existed at the boundary.
The value participates in both the snapshot hash and the loop signature.

### Immutable departure context

A battlefield departure's `JournalEntry::departure` records its controller,
toughness and attached permanents. It survives later moves of the object within
one resolution. `PendingTrigger::event_departure` carries the numeric/controller
context into `Rider::EventDeparture` on the stack; Creature Bond reads it through
`Amount::EventLastToughness` and `PlayerRel::ControllerOfEvent`. Thus reanimation
before collection or resolution cannot substitute new characteristics.

`Effect::DestroyAll` snapshots every member before destruction starts, then uses
`sba::destroy_all` and `move_object_with_departure`. This retains an Aura's
attachment even if the destruction loop happens to visit that Aura before its
host. Individual moves use the ordinary LKI snapshot. Indestructibility and
regeneration still use the same destruction checks. Pending event context and
queued captures participate in the engine snapshot; the stack rider participates
in both state snapshot and loop signature. Existing serialized journal entries
without a departure remain readable via the field's serde default.

### What combat and damage leave behind (wave 2)

Four records, each read by name and never inferred from the journal:

- `PerTurn::blocks` — every block declared this turn, as a `BlockRecord` of
  the blocker and the attacker (each a `DamageSourceRef`, the object as it was)
  and the attacker's controller at that moment. Written in
  `GameState::declare_block`, cleared with the turn. `Filter::BlockedByReferenceThisTurn`,
  `BlockedReferenceThisTurn` and `BlockedThisTurnBy` compare both versions, so
  a creature that left and came back is a new object that was never blocked
  (CR 400.7); `Effect::ReturnPerBlockedDeath` reads the controller.
  `Condition::SourceWasBlockedThisTurn` compares the source's captured event
  incarnation at both trigger collection and resolution (CR 603.4).
- `PerTurn::damage_log` — every damage event this turn after prevention
  (CR 615.1: prevented damage was never dealt), with the amount, combat or
  not, the recipient (and the version of an object recipient) and an
  `Arc<GameObject>` snapshot of the source as it dealt it. Written in
  `damage_history::log_damage`. `Amount::DamageThisTurn` matches its `by`
  filter against the snapshot, so "damage dealt by artifacts" counts a
  creature that was an artifact then; `Filter::DealtDamageToSourceThisTurn`
  and `Effect::DealHalfOfSpellDamage` (damage a spell dealt while on the
  stack) read it too. A dies trigger's "to it" counts the incarnation that
  died (the last version damaged before it left).
- `GameState::ltb_combat` — who a permanent was in combat with as it left the
  battlefield, written and cleared where `ltb_characteristics` is.
  `Filter::BlockingSource` / `BlockedBySource` fall back to it once the source
  is gone (CR 608.2h: Abu Ja'far's dies trigger destroys the creatures that
  were blocking it, though it died out of combat).
- `DelayedWhen::DealtDamageThisTurn` — `Effect::WheneverTargetDealtDamageThisTurn`'s
  delayed trigger (CR 603.7): it watches the first target as the object it is
  now and fires on each damage event to it whose source the filter matches as
  it deals it; "that much" is the event amount. It lapses with the turn.

### A trigger with two creatures: event object and subject

`Trigger::AttachedBlocksOrBecomesBlockedBy` (Infinite Authority) is an Aura's
own ability about the creature it is attached to: its controller is the
Aura's (CR 603.3a), and the creature losing its abilities changes nothing.
One event per blocker–attacker pair (CR 509.3b, 509.3d); the other creature
is the event object, and the attached creature, as the object it was then,
is `PendingTrigger::event_subject`. On the stack it rides as
`Rider::EventSubject`; a delayed trigger made in its resolution
(`DelayedAction::TriggerAbout::subject`) carries it on, and
`Effect::AtNextEndStepAboutSubject` makes a delayed end-step trigger about
it, in which it is the event object and the reference. A subject that has
left the battlefield since is a new object (CR 400.7) and is not affected.
`Trigger::AttachedBlocksOrBecomesBlockedByOneOrMore` shares the same source
and attached-object lookup but groups matching declarations by side: once
when the attached creature blocks and once when it becomes blocked, rather
than once per opposing creature (CR 509.3a, 509.3c).

### The reference object (`RuleContext::reference`)

A relational filter (`Filter::Reference`, `BlockingReference`,
`BlockedByReferenceThisTurn`, `BlockedReferenceThisTurn`,
`SharesTypeWithReference`) reads one object besides the source:
`Resolution::rule_context` names the first target, else the triggering event's
object (a delayed trigger made by `Effect::AtEndOfCombat { about, .. }` carries
its `about` object as that, which is how Glyph of Doom's end-of-combat trigger
still knows its Wall). While a second target is chosen (cast wizard,
activation, the resolution-time legality check in `progress/stack.rs`) the
reference is the first target, so `second_targets` may relate to it (Gauntlets
of Chaos, Glyph of Delusion). A continuous effect whose filter reads the
reference keeps it: `EffectFilter::DslAbout(filter, id, version)` evaluates
the filter with that object as the reference while it is still that object
(Feint's "that creature and each creature blocking it" covers a later
blocker, CR 611.2c); an effect that locks its set is bound to the objects as
it resolves (`resolve::bound_now_with_context`). Castability and activation
offers ask a relative second target per legal first target
(`casting::second_is_reachable`, `Engine::ability_has_targets`). Nothing outside a resolution or a target choice has a reference, and
there every such filter matches nothing.

### What a player did during their last turn (Arboria)

`Player::last_turn_acted` is written as each player's turn ends
(`remember_completed_turn_attackers`): they cast a spell
(`per_turn.spells_cast`, countered or not) or a nontoken permanent entered the
battlefield under their control (`per_turn.put_nontoken_permanent`, set in
`GameState::move_object`). Who *put* a permanent onto the battlefield and under
whose control it entered differ only for an effect that puts a permanent onto
the battlefield under another player's control; the record reads the second.
`Modifier::CantAttackPlayerIdleLastTurn` is asked as a pair restriction in
`AttackRules::allows`, for players only (ruling: planeswalkers may be
attacked).

### A departed reference keeps its history (CR 608.2h)

A delayed trigger about an object (`DelayedAction::TriggerAbout`) is queued
with that object and the identity it had, whether or not it is still there:
"that creature" affects nothing once the identity is no longer current (CR
603.7c), but what the effect reads about it is its last information.
`eval::last_battlefield_version` is a permanent's version, or, once it has
left the battlefield, the version its departure recorded in the journal;
`eval::blocked_this_turn` compares block records against it, so Glyph of
Doom's Wall that died in combat still names the creatures it blocked, and
`damaged_incarnation` (Brine Hag, Blazing Effigy) reads the incarnation that
died. `CR 202.3e`: `Characteristics::x_on_stack`, written by the projection,
makes a spell's mana value count X while it is on the stack.

## Graveyard triggers and card order

Nether Shadow uses a graveyard-active trigger, distinct from a battlefield
ability that observes a death. `TriggerZone::Graveyard` collects from the
owner's graveyard, with the owner as controller. Permanent-only trigger
multipliers do not apply. The source's zone-change version travels through
the pending trigger and stack rider; both the intervening condition and a
`ThisObject` return reject a different incarnation, even at the same object id.

A graveyard source is asked as it was at the event's journal row, except for
`Trigger::PutIntoGraveyard`: cards milled, discarded or destroyed by one
instruction are one event with a row each, and what exists right after the
event is asked (CR 603.10), so the source is read at the last row of that move
(`event_groups::last_seq_of_move`: the rows out of the same zone for the same
cause with nothing in between). A card with "whenever a land card is put into a
graveyard from anywhere" that is milled with a land sees it, whichever row
comes first. Every older graveyard trigger keeps its own row, because reading
them this way would change recorded games. A token in a graveyard, or one that
ceased to exist since, is asked for its own `PutIntoGraveyard` of
`Filter::This` alone (CR 111.7).

Graveyard vectors store bottom first. `GraveyardCardsAbove` counts matching
cards after the source; tokens and spell copies are not cards. When a
participating card definition can read this order, `graveyard_order::capture`
records simultaneous arrivals grouped by owner. Owners answer in APNAP order
using the existing ordered `ArrangePlace::Graveyard` pile: **first card on top**.
Reordering changes neither zone-change versions nor the zone-change journal.
Games without an order-sensitive participating definition need no extra prompt.

Capture boundaries are effect instructions, completed choice instructions,
simultaneous payment groups and state-based-action passes. The current cost DSL
represents one multi-card sacrifice or discard by contiguous parts of that
kind; a different cost kind closes the group. Distinct discard and sacrifice
instructions therefore do not become one ordering choice. The queue and
staged legend choices are part of checkpoints and fingerprints. A failed
payment rolls back its arrivals and queue. Resolutions drain payment order
before their first effect and preserve nested continuations around an ordering
question. In particular, Wrath of God stays on the stack while the owner
orders destroyed creatures; the spell enters the graveyard afterwards.

Legend choices are selected before applying the SBA pass. Lethal creatures,
legend-rule deaths and finished Sagas from that same check share one event
(CR 704.3); an Aura that becomes illegal only because its host just died is
handled in the next pass. This is necessary for the owner's order choice
under CR 404.3, not just for a deterministic insertion order.
