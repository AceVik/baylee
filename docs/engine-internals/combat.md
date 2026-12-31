# Attacking, blocking and assigning damage

[Documentation](../README.md) › [Rules engine](../engine-internals.md)

**What this is.** The **normative** combat decisions. **For** anyone
building or validating a declaration or dividing combat damage.

**In short.** Check the declaration as a whole. A legal pair of creatures
can still leave a requirement unmet elsewhere. Determine who assigns each
part of the damage before [applying it](damage.md).

## Combat
Under Two-Headed Giant (CR 805.10, 810.7), the lowest seat on each team
submits one declaration for both players through the usual attack and block
questions. Requirements, attacker caps and menace see the whole declaration.
Either teammate's creatures may block an attack on either head, a planeswalker
they control or a battle they protect. Landwalk, damage and attack history
still use the specific defender. Each controller answers their own cost
questions. The engine checks both players' life costs against one shared
total, opens any needed mana windows in seat order, and spends neither
pool until both can pay. A short payment reverses eligible mana abilities
from both windows together. Ordinary team free-for-all keeps individual
declarations.

An attack names a `Defender` — a player or one of the defending player's
planeswalkers (CR 506.2); battles will be the third case, and every match
on the enum is written so adding one is a compile error. The engine
enumerates both halves of the declaration into `Pending::ChooseAttackers` —
which creatures may attack and which defenders may be attacked — and
validates a declaration against those same lists, so a client cannot name
an attacker or a defender the engine did not offer.
`Pending::ChooseBlockers` carries a `BlockOption` per creature that may
block, naming the attackers it may block: evasion is a pairing question
(flying, menace, protection), so a flat list of "creatures that may block"
would be a lie for half of them. Combat damage aimed at a planeswalker
takes loyalty counters off it (CR 306.8); trample past blockers goes to
whatever the creature is attacking (CR 702.19b), and a planeswalker that
has left the battlefield absorbs nothing — the attack stands (CR 506.4c)
but no damage is dealt and no lifelink is paid.

`Modifier::AssignsNoCombatDamage` excludes an affected attacker or blocker
from the assignment preview, damage-division questions and final assignments
(CR 510.1a, 101.1). It is not prevention and does not suppress noncombat
damage. In particular, a masked creature that would assign no damage does
not turn face up for that assignment. Strike-step membership remains separate
(CR 510.4); the restriction neither moves a first striker into the regular
step nor allows a double striker to assign damage in either step.

### Exerting an attacker (CR 508.1g, 701.43d)

From rules revision 9 the attacker's controller chooses whether to exert
before the mana window. The declaration carries the source version and
ability index through payment. A failed payment leaves no exertion.
Paying a cost can create one reflexive trigger for that clause. It enters
the same ordering pass as the attack and exertion triggers. There is no
priority between choosing the attackers and exerting one. Earlier games
keep the resolving choice.

### What must attack, and what may attack whom (CR 508.1c–d)
Combat restrictions and requirements are statics the layers carry as rules
modifiers (`Layer::Text`, beside the other modifiers that change what a
creature may do):

- **A requirement**, `Modifier::AttacksEachCombat` ("attacks each combat if
  able"). A grant is an until-end-of-turn effect with the same modifier, so
  losing the creature's own abilities does not lose one another permanent
  gave it.
- **A restriction on the pair**, `Modifier::CantAttackUnlessDefenderControls`
  ("can't attack unless defending player controls an Island"): the filter
  is asked of the permanents of the player the creature would attack, and
  of a planeswalker's controller when it attacks one.
- **Comparative creature-count restrictions** (CR 508.1c, 509.1b),
  `Modifier::CantAttackUnlessYouControlMoreCreaturesThanDefender` and
  `Modifier::CantBlockUnlessYouControlMoreCreaturesThanAttacker`.
  `combat::CreatureCounts` counts each player's projected battlefield creatures
  once when the declaration rules are built. The comparison is strict, includes
  creatures outside the declaration, and reads the chosen defending player or
  the particular attacker's current controller rather than the active player.
  Block offers and direct declarations share the same predicate; mana-payment
  handling remains independent.

`combat::AttackRules` collects restrictions, requirements, attacker caps and
costs once per declaration. The offer drops a creature that no defender
allows, names in `limits` a creature some defenders do not allow (with the
ones it may attack), and lists in `required` the creatures that must attack.
`declare_attackers` refuses a forbidden pair or a declaration that leaves out
a creature that must attack and can attack for free. A player is never
required to pay a cost to make a required attacker attack (CR 508.1d);
`required_maximum` also accounts for attack-alone restrictions and any cap on
the number of attackers. The clock's answer (`choice::timeout_answer`)
declares the required creatures and nothing else, each at the first defender
it may attack; the house AI keeps its own choice and adds what the rules make
it (`combat::obey_attack_rules`).

Mana, life and sacrifice costs are determined for the complete declaration
before any of them is paid (CR 508.1h). Each sacrifice cost becomes a
`Pending::ChooseCards` question with `ChoicePrompt::CostSacrifice`: its
controller chooses exactly the required number of matching permanents they
control, and one permanent cannot pay two costs. A declaration whose costs no
assignment of permanents pays is refused, a tax out of the sources' reach
likewise, both before the first question: nothing takes a declaration back
once its sacrifices are being asked for. Each question offers only permanents
that leave every later cost payable, a matching rather than a walk down the
list, so a land spent on "a land" cannot strand "two Islands". Nothing is
sacrificed, tapped or declared between those answers. A mana payment window
retains the chosen permanents and the determined costs, which stay locked in
(CR 508.1h); as it closes the declaration is checked again, because a mana
ability may have tapped or sacrificed an attacker, and a short payment or a
declaration that no longer stands reverses the window without sacrificing
anything. The final payment is validated before the attackers are declared,
and a creature a cost sacrificed never becomes one (CR 508.1k).

## What must block, and how many (CR 509.1a, 509.1c)
Flanking is collected from the attacker's keyword when each blocker is
declared. `layers::keyword_instances` replays the normal layer projection
to count its native instance and each applicable grant; removing the
keyword clears every earlier instance, and a later grant starts again.
Each instance triggers separately (CR 702.25b), unless the blocker itself
has flanking. The blocker is an implicit, untargeted event subject, pinned
to its incarnation when it blocked: blinking it in response does not shrink
the returned creature (CR 400.7).

Four rules modifiers change a declaration of blockers, statics or
until-end-of-turn effects on `Layer::Text` like the attack ones:

- **How many attackers a creature may block.** CR 509.1a gives each
  blocker one. `Modifier::CanBlockAdditional(n)` adds `n` (two such effects
  add up) and `Modifier::CanBlockAnyNumber` lifts the limit.
- **Requirements, each about one pair.** `Modifier::MustBeBlockedByAllAble`
  on an attacker (Lure) asks each creature able to block it to do so;
  `Modifier::BlocksEachAttackerIfAble` on a blocker (Blaze of Glory) asks it
  to block each attacker. `BlockRules::demands(blocker, attacker)` counts the
  requirements asking for one pair, so two lures on one attacker ask twice,
  and a declaration obeys the sum over its pairs. A blocker that costs mana
  to block with (`Modifier::CantBlockUnlessPayManaPerCounter`) counts for
  none: "that player is not required to pay that cost, even if blocking with
  that creature would increase the number of requirements being obeyed"
  (CR 509.1c). It is offered while its controller could pay, but the maximum
  is the other blockers', and blocking with it obeys nothing in their place,
  as a taxed attacker obeys no "attacks if able" (CR 508.1d).

`combat::block_options` is the offer (the `BlockOption`s), and it is also
the universe the maximum is taken in: a pair outside it breaks a restriction
(evasion, protection, or an attacker with too few possible blockers to meet
its minimum). Menace supplies a minimum of two (CR 702.111b);
`Modifier::MinimumBlockers(n)` supplies `n`, and independent minimums combine
by taking the greatest. `combat::block_bound` publishes the result in
`Pending::ChooseBlockers::bounds`: a bounded attacker has zero blockers or at
least that many. `combat::BlockRules` collects the declaration rules once per
declaration. The question names, in `capacity`, each offered creature that
may block more than one attacker, and in `obeying` one legal declaration that
obeys as many requirements as the engine holds a declaration to.
`declare_blockers` refuses a pair named twice, a blocker over its limit, and
a declaration that obeys fewer requirements than `obeying` does.

`BlockRules::obeying` gives each blocker the attackers most requirements ask
of it, up to its limit, attackers without a minimum-blocker restriction first;
a bounded attacker with too few blockers then gets helpers from any creatures
with room that may block it, or loses the incomplete block (CR 509.1b,
702.111b). Without a bounded attacker that a requirement names, the blockers
do not touch one another and this is the maximum CR 509.1c asks for. With
one, a blocker's help costs
it its own requirements, and the constructed declaration can fall short of
the best one. Two attackers each enchanted with Lure, one on the ground with
menace and one with flying; two blockers with reach and one without, each
able to block one attacker. `obeying` sends both reach creatures to the
flier (attackers without menace first), leaves the third alone on the
menace attacker, finds it no helper with room and drops it: two obeyed.
One reach creature and the one without reach on the menace attacker, the
other reach creature on the flier, obey three. **An engine
simplification**, lenient only — a declaration
obeying at least as many as `obeying` is accepted, so no legal declaration
is ever refused and the engine never asks for more than it can name. The
clock answers with `obeying` (`choice::timeout_answer`); the house AI keeps
its own blocks for every blocker `obeying` does not use and then holds the
merged declaration to the question's bounds (`combat::keep_bounds`);
client-core preselects `obeying` and never declines blocks by itself while it
is not empty.

Counting is over the declared pairs, not the pairs banding adds afterwards
(CR 702.22h makes the band blocked as the block is made, after 509.1c has
checked the declaration). Block triggers are per pair already (CR 509.3b,
509.3d), so a creature blocking two attackers triggers twice; a blocker's
damage divided among the attackers it blocks is asked of its controller
(CR 510.1d, `divisions_owed`).

### Windows in the turn (CR 506.8)
"Cast this spell only before the combat damage step", "activate only during
an opponent's turn, before attackers are declared", "activate only during
your upkeep": each is a `Condition`, asked where the permission is asked.

- **Where.** An activated ability carries it as `condition` (the
  `ActivatedConditional` twin). A spell carries it on `AbilityDef::Spell`'s
  own `condition`, asked by `casting::spell_condition_allows` beside the
  timing the card's type gives it (CR 601.3), in the offer (`can_cast_form`)
  and in the cast wizard. An instant restricted to combat is still cast
  whenever an instant could be, inside its window.
- **Which.** `DuringStep(kind)` is the step; `BeforeStep(kind)` compares
  `TurnInfo::position` with `turn::position_of(kind)`, a place in turn order
  (CR 500.1), so "before the combat damage step" still holds in a declare
  attackers step that has no combat damage step after it and is over at
  end of combat (CR 506.8a, 506.8e). `OpponentsTurn` asks the active
  player's relation to "you", which a teammate's turn does not satisfy;
  `All` joins them. `Step::kind` is the one door from the engine's steps to
  the ones a card names, for `Trigger::StepBegin` as well: both combat
  damage steps are "the combat damage step".
- **What a card with a window asks of the turn.** `PerTurn.attacked` holds
  each creature declared as an attacker, with its version, written by
  `declare_attackers` and nothing else (`Filter::AttackedThisTurn`): a
  creature put onto the battlefield attacking never attacked (CR 508.4), and
  one that left and came back is a new object (CR 400.7).
  `Filter::ControlledSinceTurnBegan` is summoning sickness's measure without
  the creature or haste clauses (CR 302.6). `Effect::IfEventObjectMatches`
  asks a delayed trigger's "that creature" (Berserk's "if it attacked this
  turn").

This engine has one combat phase a turn, so CR 506.8c–d (which of several
combats a window means) never arises.

### Bands, and who divides combat damage (CR 702.22)
Banding is a bit (`KeywordSet::BANDING`) and three questions
(`engine/banding.rs`); "bands with other" (702.22b) is a family a bit cannot
carry, so the reader refuses it and those cards stay unread.

- **The band is announced with the attack** (CR 508.1e). `declare_attackers`
  ends with `ask_band`: each attacker with banding that is in no band yet is
  asked, in declaration order, which other unbanded attackers of the same
  defender join it (`Pending::ChooseCards` with `ChoicePrompt::Band`, none
  allowed). An answer with two creatures without banding is refused and the
  question stands (702.22c, 702.22d). The question stands before the machine
  collects attack triggers, which trigger only on the whole declaration
  (508.1m). Each member is journalled as `GameEvent::Banded`, a log line every
  seat reads, and the view carries the bands as `CombatView::bands`.
- **The band is combat state**, `AttackerInfo::band`: it lasts the combat even
  if banding is lost (702.22e) and a creature removed from combat leaves it
  (702.22f, the attacker entry goes).
- **A block on one member blocks the band** (702.22h):
  `spread_blocks_through_bands` runs after the declared blocks are made and
  asks no legality of the pairs it adds, since the rule's own example is a
  flier's mate blocked by what could block only the flier. Each added pair
  is journalled as `BecameBlocker`, so block triggers fire per pair.
- **Divisions are asked as the damage step begins** (`ask_combat_division`,
  from the priority round that would leave declare blockers or the
  first-strike step). Nobody holds priority between the answer and the
  damage (510.1, 510.2), so no answer meets a board it was not given. The
  last share calls `advance_step` directly: the priority round was complete
  when the first share was asked. `combat::divisions_owed` says who divides:
  an attacker blocked by two or more is divided by its controller, "divided
  as its controller chooses among them" (510.1c), unless one of them has
  banding: then by the defending player (702.22j), among the blockers only,
  so trample puts nothing past them; a blocker on two or more creatures is
  divided by the active player if one of them has banding (702.22k), and
  otherwise by its own controller (510.1d). A blocker deals its power once,
  split across what it blocks, never once per pair. The recorded
  `Division`s are hashed and cleared once the damage is dealt. The house AI
  gives each creature what finishes it, in turn, and the last the rest
  (`NumberPrompt::CombatDamage`); client-core names both creatures in the
  question.

**An attacker with trample blocked by two or more without banding** is divided
by its controller under `HouseRules.divide_trample` (absent means off, and it is
not written while off; `ask_combat_division` hands it to `divisions_owed`, which
has no house rules of its own). A table asks; a training or evaluation game does
not. CR 702.19b: "Once all those blocking creatures are assigned lethal damage,
any excess damage is assigned as its controller chooses among those blocking
creatures and the player, planeswalker, or battle the creature is attacking", and
it need not assign lethal to all of them, "but in that case can't assign any
damage to the player or planeswalker". The same `ask_share`/`answer_share` serve,
one share per blocker in declaration order, and `OwedDivision::lethal` says
what is different:

- every blocker is asked, the last too, and what is left after it is not written
  into the `Division`: the trample branch of `assign_attacker_damage` sends
  `power - sum` to what the attacker attacks;
- the last blocker's `min` is `min(lethal, left)` while every earlier blocker has
  lethal, and it takes all that is left, unasked, once one does not;
- a share with `min == max` is written down and not asked, so a share of nothing
  is not asked either, where a plain division still asks it;
- with nothing to reach (a planeswalker that left: 702.19f, so
  `active_damage_recipient` is `None`) `lethal` is empty, and the question is the
  plain division, which puts all of it on the blockers.

`lethal_damage` is the auto path's: deathtouch 1 (702.2c), marked damage counted.
It does not count "damage from other creatures that's being assigned during the
same combat damage step" (702.19b), which only a creature blocking two attackers
can be owed: such a blocker has to be given more than the rules ask before the
rest goes on. A double striker is asked again in the second step, on what the
first step marked: `collect_combat_damage` spends the divisions.

Without the rule, and always for a single blocker, nobody is asked: the engine
assigns lethal damage to each blocker in declaration order and the rest to what
it attacks, one of the assignments 702.19b lets its controller make. Banding with
trample keeps its own path above (702.22j)
(`trample_division_tests`; `banding_tests::an_attacker_blocked_by_two_is_divided_by_its_controller`
pins the question without trample).

False Orders' re-block is the one effect in the pool that makes a creature become
blocked, and it spreads its block through the band as 702.22h and 702.22i say
(`AwaitingOp::BlockAttacker`).

### Piles that restrict blocks (Raging River)
`Trigger::OneOrMoreAttack` fires once for a declaration that holds a
matching attacker (CR 603.2c). `Effect::LeftRightPilesRestrictBlocks`
(`resolve/river.rs`) then asks each defending player, every opponent of the
attacking player during combat (CR 802.2) in turn order from the active
player (CR 101.4), to name their "left" pile among their creatures without
flying (`ChoicePrompt::LeftPile`; the rest are "right"). The piles are
public, since the creatures are on the battlefield. The controller then
labels each attacking creature they control, in declaration order, with
`Pending::ChoosePile { label: Some(attacker) }`: first pile "left", second
"right". Two empty piles are not asked about. A label is a blocking
restriction (CR 509.1b) the combat holds (`CombatState::pile_limits`, hashed,
cleared with the combat) and `combat::can_block` asks, so the offer,
`declare_blockers` and the clock agree. Only a creature with flying, or one
in the chosen pile, may block that attacker. A creature in no pile (one
that entered since) may not, and two Rivers' limits on one attacker both
bind.

### Blocks made by piles at random (Camouflage)
Camouflage replaces the declare-blockers turn-based action for the rest of
the turn (`PerTurn::camouflage`, set by
`Effect::BlockInPilesAtRandomThisTurn`). `ask_blockers` asks each
defending player, in the order they would declare (CR 802.4), to name one
pile at a time (`ChoicePrompt::CamouflagePile { pile, of }`, an existing
ChooseCards sheet; `PlanKind::CamouflagePiles`). There is one pile per
attacker of theirs. A creature goes into one pile, or into as many as the
attackers it could block ("may likewise be put into additional piles",
`BlockRules::capacity`). The piles go to different attackers at random,
drawn from the game's seeded generator,
so a replay deals them alike. A creature then blocks its pile's attacker if
`BlockRules::can_declare` allows it, which is `combat::can_block` and the
restrictions that compare creature counts; a menace attacker is blocked by
its pile only if two or more of it can block. Requirements (CR 509.1c) bind a
declaration, and there is none. The blocks go through `make_blocks`, the
half of `declare_blockers` after its checks, so they are journalled, spread
through bands (CR 702.22h), and followed by the next defending player.

### Removed from combat, and blocked again (False Orders)
`Effect::RemoveTargetFromCombat` is CR 506.4's "an effect specifically
removes it from combat" (`CombatState::remove_from_combat`, the door a
departure uses too). An attacker it was blocking stays blocked (CR 509.1h),
except with `unblock`: "creatures it was blocking that had become blocked by
only that creature this combat become unblocked". "This combat" is a
history, not the blocks left, so `CombatState` keeps every block made
(`block_history`, hashed, cleared with the combat), and `blocked_only_by`
asks it. `Effect::TargetMayBlockAttackerOfChoice` then offers the caster the
attackers the creature could be blocking (those attacking its controller or
a planeswalker they control, CR 506.3e, 802.4a) as `ChoicePrompt::BlockWith`,
none allowed. The block is made and journalled as `BecameBlocker`, so block
triggers fire. Blocking restrictions are not asked: they bind a declaration
(CR 509.1b), and this is an effect.

### The defending player of an attacking source (CR 508.5)

`PlayerRel::DefendingPlayer` is `eval::defending_player_of(source)`: the player
the source attacks, or the controller of the planeswalker it attacks (last
known, CR 506.4c). A source that did not attack this combat names the one
opponent of a two-player game during combat (CR 506.2) and nobody at a larger
table.
`Filter::ControlledByDefendingPlayer` read on an ability of an attacking
creature is exact as well: the player that creature attacks (Floral Spuzzem's
"target artifact defending player controls" at a table of three). Both read
`CombatState::last_defender_of`, which keeps what each creature attacked this
combat after it is removed from combat ("the player that creature was
attacking before it was removed from combat", CR 508.5). Read on
anything else (a spell such as False Orders) it stays coarse: any opponent of
the active player during combat. `mechanics_tests::combat_memory` plays the
three-seat case.

### Tokens put onto the battlefield attacking (CR 508.4)

`Effect::CreateTokenAttacking` creates its tokens tapped, then
(`resolve/attacking_tokens.rs`), during a combat of their controller's turn,
asks per token which defending player or planeswalker it attacks: no question
with one option; else `Pending::ChoosePlayer` (skipped with one player) and,
when that player controls planeswalkers, `Pending::ChooseCards` over them (none
chosen = the player). The tokens join combat through
`CombatState::declare_attackers` and `remember_defender`, and nothing else: no
`BecameAttacker` is journalled and `per_turn.attacked` does not name them
(CR 508.3a, they never "attacked"), and the declaration's requirements and
restrictions are never asked (CR 508.4c). Outside combat, or for a player who
is not the active one (CR 506.3b), they only enter tapped. "Whenever you
attack this turn" is `DelayedWhen::YouAttackThisTurn`, read off the journal's
`BecameAttacker` entries once per scan and dropped with the turn.
