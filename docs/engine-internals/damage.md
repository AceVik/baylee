# Dealing damage

[Documentation](../README.md) › [Rules engine](../engine-internals.md)

**What this is.** The **normative** rules for a batch of damage.
**For** developers working on prevention, redirection or damage triggers.

**In short.** Keep each source and recipient identifiable throughout the
batch. Ask every required question before committing damage. A player
allocating a shield must see all the damage arriving at once.

### Damage-source color projection

`Modifier::DamageFromColoredSourcesIsColorless` changes how a source answers a
filter during a damage event; it is not a layer-five color change and does not
mutate the object's cached characteristics. Protection, prevention, redirection
and damage-trigger source filters call
`eval::matches_damage_source_with_context`, which clones the projected
characteristics only when an applicable effect matches one of the source's
colors, then clears only the clone's color set. The effect table's monotone hint
skips that scan when no such rule is registered.

Targeting, blocking, source choices made before a damage event, recipient
filters and all non-damage filter evaluation continue to use the source's actual
characteristics. Thus protection from a color loses its damage-prevention clause
under this effect but retains its enchant/equip, blocking and targeting clauses
(CR 702.16b). LKI and object-version selection still happen before this temporary
projection, so it neither enlarges nor replaces the source's identity.

### Damage history and later deaths

`damage_history` records actual positive permanent damage after prevention and
redirection. Both sides of each deduplicated pair carry an object handle and
zone-change version. Marked damage is independent: removing it during cleanup
does not erase what happened earlier in the turn. `PerTurn::reset` clears the
history when the turn ends.

A battlefield departure snapshots the victim and its surviving damage sources,
including their abilities, controller, grants and trigger multiplier. A group
of simultaneous departures takes these snapshots before moving its members.
`Trigger::DiesAfterDamageByThis` reads the snapshot rather than reconstructing
the earlier battlefield from objects that may already have moved again.
The source's version also follows the resulting ability onto the stack, so a
self-counter cannot affect a later incarnation. A phased-out source is absent
both when observing a death and when an effect would put a counter on it.

A zone-change trigger keeps two identities distinct. `event_object_identity`
can name the card in its destination zone for an instruction such as Rancor's
return, while the source version retains the permanent that left the
battlefield. A condition about what that permanent did earlier reads the
latter; it must not replace the former (CR 400.7).

`Trigger::DealtDamage` retains the damaged permanent as `EventObject` with
its event-time incarnation, and the received damage as `EventAmount`. As with
the player-damage trigger, simultaneous combat damage from several sources
is one event with their total (CR 510.2, 603.2c). Noncombat damage retains
each event's own amount. The amount remains available after lethal damage
moves the creature to its graveyard.

### Damage dealt to a player

`GameState::damage_player` is the door for damage that reaches a player, as
`change_life` is for life: combat damage (`combat::deal_damage_to_player`)
and an effect's (`resolve::life::deal_to_player`) both come through it once
the prevention shields have had their say. It loses the life (CR 120.3a),
adds to `PerTurn::damage_dealt_to` and journals `DamageDealt`. The tally is
kept here and not in `change_life`, because it counts damage and not life:
a payment is no damage, and a player whose life can't change is still dealt
it. `Amount::DamageDealtToYouThisTurn` reads it.

`Trigger::PlayerDealtDamage` fires once for all the combat damage of a step
to one player (CR 510.2, 603.2c), on the first of its journal entries, and
its event amount is the step's total to that player (`trigger::event_damage_of`
takes the trigger for that reason). A source's trigger in the same batch
(`DealsCombatDamageToOpponent`) keeps its own share.

At a table of several defending players (CR 802.2, the attack multiple
players option: Team vs. Team's default, 808.3a, and one of Free-for-All's
three options, 806.2b), "each defending player
in APNAP order declares blockers", each all their blocks before the next
(802.4), and "those creatures can block only creatures attacking that
player, a planeswalker that player controls" (802.4a). `can_block` asks
`combat::blocking_player` of the attacker's `Defender` (a departed
planeswalker's last known controller, CR 506.4c, 802.2a), so the offer,
`declare_blockers` and `answer_fault` agree on it.
`Engine::next_defending_player` walks turn order from the active player
(CR 101.4) over the seats something attacks; `declare_blockers` asks the
next one itself (`CombatDeclared::BlockersBy`) rather than returning to the
machine, so no block trigger reaches the stack before the last declaration
(509.2a).

### Damage, prevention and redirection (CR 120.4, 615.7, 616.1)

Every combat damage step and every damage instruction first collects its
simultaneous assignments. `damage::DamageWork` then applies prevention and
redirection before committing any damage result. Combat retains this work in
`Engine::combat_damage`; a resolving spell or ability retains it in
`AwaitingOp::Damage`. Finishing a choice resumes that exact instruction or
combat step, without granting priority or checking state-based actions midway.
Fight collects both creatures' power before either result changes counters.
An instruction that damages a permanent and its controller adds both recipients
to the same batch. After redirection and prevention, one source deals its
combined damage to each remaining recipient. Lifelink produces one life gain
per source across those recipients (CR 119.9, 120.4b).

`ChooseDamageEffect` asks the affected player, or an affected permanent's
controller, which applicable effect to apply. After each answer the engine
recomputes applicability and the chooser. Different players decide in APNAP
order, restarting that order when redirection makes an earlier player's
choice applicable (CR 101.4d). One effect alone needs no ordering question,
and neither do several whose order cannot change the event
(`damage::order_matters`): each only prevents (protection, Fog, a shield,
bought prevention), no two modify the same damage part, and no effect is
offered for two recipients, so each applies to its own damage whichever
comes first. Protection from black on two creatures under Plague Spitter is
an effect on each creature and nothing to choose between (CR 616.1 has the
controller choose among the effects on one object). One redirection may be
among them when nothing at its destination has a budget, every option there
being prevention that is never spent (protection, Fog): Pariah sending a
player's Pestilence damage to a Paladin en-Vec beside the Paladin's own
meets the protection in every order. A second redirection, a redirection
onto a shield, a reflection, an amount replacement, a face-up turn or a
counter removal keeps the question, as does a shared shield.

### Prevention shields

An infinite shield such as Fog remains in force; a finite shield spends only
its actual prevention. A chosen-source shield that prevents or redirects
nothing remains available (CR 609.7b).

When one finite shield cannot prevent all damage from several simultaneous
sources, `AllocatePrevention` offers each source/recipient part and requires
an exact total (CR 615.7). The player can split the shield between sources;
this changes which source deals damage, including its deathtouch and lifelink.
The action rejects duplicate or unknown parts, excessive shares and incorrect
totals before mutation. `DamageChoiceId { batch, step }` rejects answers from
an earlier decision even if the numeric effect IDs happen to coincide.

### Redirection

Each part retains its source incarnation, recipient incarnation and applied
effect history through redirection. A static or shield cannot redirect the
same part again in the same event (CR 614.5), and the new recipient chooses
among that recipient's applicable effects. A departed source is read from its
retained last known characteristics, including when its card has since
returned as a new permanent. Those histories and suspended continuations join
the deterministic snapshot/fuzz fingerprints; `GameObject` gains no field.

All damage, deathtouch marks, commander-damage totals and lifelink results are
committed only after every choice is complete. Life gained as an additional
prevention effect and counters removed by a prevention effect are retained as
results until that commit, so a later player's choice sees no partially
applied life/counter results (CR 120.4, 615.5). Reserved counter removals reduce
the capacity available to subsequent prevention applications. Unpreventable
damage does not spend ordinary shield capacity, but still performs additional
counter-removal effects once per point (CR 615.12–615.12a).

`ShieldStore` gives each resolved shield a stable identity and optional printed
ability provenance. Its identities are never reused during a game, including
after cleanup. A shield on a permanent names its version (CR 400.7), and
cleanup removes shields whose duration is this turn. Prevention bought while
resolving an instruction stays inside that instruction's damage work: it
follows redirected damage and cannot prevent damage from a later instruction.

Damage-source selection uses `DamageSourceRef` (object plus zone-change
version) and a stable `SourceChoiceId`. A current permanent and earlier
incarnations referenced by stack abilities are independently selectable.
`source_memory` retains exact stack, shield, delayed and linked references;
an archived snapshot alone does not make a source eligible. A chosen permanent
spell follows its recorded resolution into a permanent, not an assumed version
increment. The chooser's historical view carries its own entitled identity and
characteristics instead of looking up the current object. Target revalidation
uses the [target checks at resolution](resolution.md).

## Damage dealt at one time

The journal has one `DamageDealt` row for each source and recipient. For
`Trigger::DamageAtOnce` the rows that are one event have to be known: combat
damage is one event for a step, and for the rest `JournalEntry::same_damage`
marks a row dealt together with the damage row before it. The damage of one
sentence is dealt together (`resolve::damage_together`), so "deals 2 damage to
each creature and each player" (one event, CR 120.3) stays one event where it
is written as two instructions, and damage a later instruction deals is
another. The mark is in no state hash. A row of counters put on carries the
same mark for the counters one instruction puts on (`Journal::begin_counters`),
so that `Trigger::CountersPut` hears two instructions, or two players, apart.
What `DealtTo::Permanent` asks of a permanent that the damage killed is asked
of what left the battlefield (CR 603.10a), not of the card that is left.
