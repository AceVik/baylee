# Resolving spells and abilities

[Documentation](../README.md) › [Rules engine](../engine-internals.md)

**What this is.** The **normative** rules for choices and targets during
resolution. **For** authors of effects with several instructions.

**In short.** Keep separate instances of the word “target” separate.
An instruction can move an object before the next one reads it. Remember
which objects the effect actually moved and stop once the game ends.

### "When you do": a trigger the resolution creates (CR 603.12)

A reflexive triggered ability is not in any card's ability list. The
resolution that caused its event creates it, and CR 603.12 has it check that
event "earlier during the resolution", never later. `Effect::Reflexive` is
written as the last op of the list, directly after the action it waits for,
and `resolve::reflexive::arm` does three things.

- **It reads what this resolution did from the journal.** `resolve_stack_top`
  records `StackObjectResolved` after the CR 603.4 and 608.2b checks and
  before any effect runs, and resolutions never interleave. So the entries
  after the latest marker for `res.on_stack` are this resolution's own.
  Nothing is carried on `Resolution`, and a question inside the action
  (Eden's "you may sacrifice", which splices its tail and resumes) changes
  nothing. A resolution whose `on_stack` is not on the stack, which is a mana
  ability's (CR 605.3b), reads nothing. Its `on_stack` is the permanent, and
  the permanent keeps the id of the spell it resolved from.
- **It counts the event, once per occurrence (CR 603.12a).** `SacrificedThis`
  is a departure of the source from the battlefield with `Cause::Effect`. A
  cost records `Cause::Cost`, so a payment window is never the action.
  `lints::every_reflexive_sits_where_it_can_trigger` is what makes "any
  departure by effect" mean "the sacrifice": it requires the sacrifice
  directly before the reflexive, and allows nothing before the sacrifice
  that could move the source.
- **It queues a synthetic trigger in `GameState::reflexive`.** The trigger
  has the source and controller of the ability that created it (CR 603.7e)
  and no event object. `finish_resolution` moves it into the trigger queue
  as its first act. Every completed stack resolution passes through there,
  and it runs before step 0b of `run_machine` can publish an as-enters
  question. From then on it is an ordinary synthetic trigger. It is stacked
  the next time a player would receive priority (CR 603.3), it asks for its
  target then (CR 603.3d, applying 601.2c), and it is removed when it has
  none.

Two older rules had to be right first, and each was wrong.

- **`SacrificeSelf` moved its source from anywhere.** A land bounced in
  response went from hand to graveyard, and a land whose control had changed
  was sacrificed by a player who no longer controlled it. CR 701.21a allows
  neither. `resolve::zones::can_sacrifice_self` checks zone, controller and
  phasing. `MayDo` reads the same predicate so that it does not offer an
  impossible "yes" (CR 608.2d).
- **A synthetic stack object answered `None` for its target requirement.**
  That meant CR 608.2b never re-checked a granted or reflexive target. The
  requirement is now written on the object when the trigger is stacked, and
  `stack_target_req` reads it back.

### "This way": what a resolution has done (CR 608.2c)

`Amount::ThisWay` / `ThisWayBy` and `ThisWay::…` are read off the journal by
`resolve::this_way`, as `resolve::reflexive` reads its event: the entries after
this resolution's `StackObjectResolved` marker are its own, because
resolutions never interleave and nothing happens while one waits for an
answer. `Resolution::this_way_from` narrows the window to one pass of
`Effect::RepeatWhile` (Grist): the op runs its pass spliced into the program
and is itself spliced after it as the check, so a question inside the pass
suspends and resumes like any other, and `this_way_from` being set is how the
op tells its check from its first entry. A died or returned permanent is
matched on `ltb_characteristics` (CR 608.2h); damage is the source's own,
after prevention.

An effect that comes back to itself (a capture, a repetition, a change of
target group, two piles) runs its instructions spliced into the program with
itself behind them, and keeps a frame until it is reached again. It knows the
frame by `Resolution::instructions_left`: how many instructions follow, those
of the programs around a branch included. A branch (`run_nested_with`) runs as
a program of its own, so counting from its own end alone gave the inner of two
such effects the outer one's frame. Games below rules revision 6 still count that
way until a branch has taken a frame once in the resolution (`frame_taken`),
which is as far as any recorded game went; without that end the outer effect
would begin again for ever.

Each-player instructions (`DealDamage` to players, `LoseLife`, `GainLifeFor`,
`DrawCardsFor`) read their amount once per player through
`resolve::amount_for_player`, every player's before anything happens, with
`PlayerRel::Recipient` naming that player; everywhere else `Recipient` is
nobody. `Condition::AmountAtLeast` inside `Effect::IfCondition` reads through
`amount2`, so the resolution-only amounts work there.

### Ending the game by effect (CR 104.1, 104.2b, 104.4c)

`Effect::WinGame` / `DrawGame` write `GameState::game_end` (the first ending
stands); `Engine::game_result` reads it before anything else, right after an
agreed draw, so the game ends the next time the machine looks — immediately,
in rules terms. A win names the controller's team when they play for one.
`Trigger::LastCounterRemoved` reads `CounterChanged::by`, which every
player-driven removal now records (effects: the resolving controller; costs:
the payer; a counter move: the mover). Rules removals (stun, damage to a
planeswalker, SBAs) record nobody.

**A decided game asks nothing.** The machine's own game-over check comes
after the questions a pass may raise first (a counter order, a graveyard
order, an entry's choice), so a state-based check that decided the game
went on to ask, for one, the owner of the cards that died beside the loss to
put them in order (CR 404.3). `Engine::end_a_decided_game` runs after the
machine stops on a question, and after a resolution leaves one standing: once
`game_result` has an answer, the game is over instead, on the board the
question would have been asked on, so that board hashes as it did. A
concession already ended the game whatever was being asked; this is the same
rule for every other ending (CR 104.1).

## Two instances of "target", and a board that moves mid-resolution

CR 115.3 counts targets per **instance of the word**: Khalni Ambush's "target
creature you control fights target creature you don't control" is two
requirements, each with its own filter, and the same object may be named once
for each. `res.targets` had been one flat list read as one instance by every
reader — ward, `BecomesTarget`, narrowing, the effect arms — so the second
instance is a **second list at every layer** and is never appended to the
first: `second_targets` on the DSL ability, on `GameObject` (with the
requirement it was chosen under, `second_target_req`), on `Resolution` and on
`CastWizard`. `GameObject::targets_object` is the one question "is this object
targeted by it at all", and the readers that meant that ask it. Both lists are
hashed, because two stacks that differ only in what the second instance named
are two positions.

It is asked as its own stage in both doors: `WizardStage::SecondTargets`
after `Targets` for a cast, and `PlanKind::ActivateAbilitySecondTargets` after
the first target for an activation, whose answer re-enters `start_activation`
the way every other plan does. The offer asks both: a spell whose second
instance has nothing legal to name is not castable (CR 601.2c), which
`casting::face_has_a_legal_target` and the activation offer both check.

**A number of targets that is a count** (`TargetReq::counted`) is settled where
a requirement is obtained for asking, never later: `engine::target_count` has
one function per kind of announcement (a cast, an activation, a trigger going
on the stack, the later questions of one already there), each handing
`eval::target_count` its own facts, X, the event's amount, the gift and the
bargain. The settled form is an ordinary number, so the questions, their
answers and `Pending::ChooseTargets` need nothing new. Nothing evaluates the
count again: what it counted may have been its own cost. A spell on the stack
keeps the *printed* requirement, an activated ability the settled one it was
asked with, and what reads either later (CR 608.2b's check, a copy's new
targets) asks what may be targeted, not how many. An offer has no announcement yet, so
`casting::announced_counts` asks whether any one of them, with the gift or
without, finds its targets, all instances under the same announcement; and the
gift and bargain questions are left out where their answer would lead to a cast
without its targets (`Engine::counted_targets_missing`).

**A division** (CR 601.2d, `engine::division`) is found in an effect list by
`Effect::announced_division`: at the top, in the branch of `Effect::IfKicked`
the announcement chose, or behind a "you may" or a price paid on resolution.
A spell's kicker is announced before its targets and is on the wizard until
the cast is committed, so the wizard passes it (`divided_spec_as`); everything
else reads it off the source. The shares are kept in `GameState::divided` by
the stack object, so what divides on resolution (`resolve::life::divided`)
finds them wherever it stands in the list.

**Targets in a relation** (`TargetConstraint::Related`) are one instance of
"target" asked for in several steps (`engine::related`). Every place that puts
a requirement's question first drops what is in no complete group
(`eval::related::retain`; an empty rest makes the spell uncastable and removes
the trigger, CR 601.2c, 603.3d) and then hands the question to
`Engine::relate_targets`, which puts `Pending::ChooseTargets` with `max: 1`
once per target, offering only what still leads to `min` of them. The last
answer goes to the question as the requirement asked it, so nothing behind it
knows the steps. What is named so far is state (`Engine::related`: hashed while
it stands, restored with a refused answer, asked again from the start when a
player leaves) and reaches a seat as `DecisionContext::first_targets` with
`second_instance` unset. On resolution the relation is read again
(`eval::related::keep`, CR 608.2b), a target that left by what it last was:
the relations between two (different controllers, different names) cost only
the targets that break them, the ones all have in common
(a type, a toughness) cost every target. A change of targets is judged by the
group it ends with (`resolve::retarget::related`, CR 115.7), so a step of it
offers what the later steps can still complete.

**Several target players** ("any number of target players each …") are asked
as `Pending::ChooseTargets` with `player_options` and their bounds, and kept in
`GameObject::target_players`; only "target player", one exactly, is
`Pending::ChoosePlayer` and `chosen_player` (`eval::asks_for_one_player`).
`PlayerRel::Chosen` answers with all of them, in turn order and without those
who left (CR 608.2b), while the target group in force is such a requirement
(`resolve::several_players`), and with one player everywhere else: an "any
target" requirement and `WithAllTargets` mix players and permanents, and their
readers take the one seat. A resolution that names only players has no object to
stand for "this" either, so its source stays the subject.

Because one question is one instance, **an answer that names one thing twice
is refused at the door**, before anything moves — and not only for targets.
Every door taking a list asks `names_one_twice` in `actions.rs`: the target
question (and the convoke question, which arrives as the same variant), every
`ChooseCards`, the cleanup discard and the mulligan's bottom. Each of them had
checked the answer's length and its members and never compared them, so
`[c, c]` passed wherever two was a legal count and bought two of whatever the
next reader counted — two convoke mana for one tap, two delve mana for one
exile, a seven-card hand after a mulligan owed two. `answer_door_tests` has
one per door. The combat declarations take lists too and refuse a repeat in
`declare_attackers`/`declare_blockers` themselves.

Narrowing (CR 608.2b) is **per instance**. `progress::target_legality` asks
each list separately and returns `AllIllegal` only when every instance that
was asked lost everything; an instance that lost its one object is empty and
the spell still resolves for the other. That is also why the lists stay
apart — narrowing the first would otherwise shift the second's positions and
hand a `TargetSlot::Second` whatever used to be third. `Effect::Fight` checks
CR 701.14b on its own as well, battlefield and creature on both sides, because
a `TargetSlot::This` fighter is not a target and is never narrowed.
If the source leaves in response, it cannot fight.

The other half is that **an effect list can change what the next effect
reads**. The layer projection is a generation compare, refreshed between
engine steps — and a resolution is one step. Bridgeworks Battle's +2/+2 was
registered and its fight then read the stale power, so `resolve::run` now
calls `refresh_characteristics` before every effect. It costs a `u64` compare
when nothing changed, and it is the rule rather than the fight's: any
sentence that reads a characteristic after an earlier sentence changed it was
wrong the same way.

### For each permanent, its controller (CR 608.2h, 101.4)

`Effect::ForEachMatching` runs its instructions once per permanent its filter
matches, with that permanent as `EventObject` and its controller as
`EventPlayer` (`resolve/for_each.rs`). The permanents are counted once, as
the instruction begins (CR 608.2h), and their controllers take their turns
in APNAP order (CR 101.4): the active player's permanents first, then each
other player's in turn order, one player's in battlefield order.

When the instructions sacrifice through `SacrificeFilter` — Fade Away: "For
each creature, its controller sacrifices a permanent of their choice unless
they pay {1}" — the iteration is a `for_each::Count`, carried in
`SubjectContext::counted`. A sacrifice the instructions reach is not made:
`for_each::hold` owes it. When a player's last permanent has had its turn,
that player chooses each permanent owed (`AwaitingOp::HeldSacrifice`, a
`ChooseCards` of one), never one already chosen, and after the last player
everything chosen is sacrificed at once (`sacrifice_together`), each only
while its chooser still controls it (CR 701.21a). So each player answers all
their payments, then chooses all their sacrifices, before the next player is
asked anything. A counted creature that has left, even one sacrificed
for mana to pay for another (CR 605.3a), still has its turn and
its controller still owes for it. The payments come before the choices so
that nothing chosen can still be sacrificed for mana afterwards. A player
asked later is not shown what an earlier player chose, which CR 101.4b says
they know; the chosen permanents are still on the battlefield until the end,
as the Dungeon's tax choices are.

Instructions that do not sacrifice (Heroism, Tidal Flats, Dread Wight,
Fighting Chance) act on the permanent itself, and a permanent that has left
before its turn is passed over: it is a new object (CR 400.7). They iterate
as before, through `SubjectContext::for_each_remaining`, in APNAP order; at
a table of two none of them matches permanents of both players, so their
order and their hashes are what they were. `SubjectContext::counted` is
hashed only while a count is open.

Carbon's ladder game seg2 attempt-000000033 met the iteration as it was: on
turn 12 the nonactive player was asked before and between the active
player's choices, in battlefield order, and on turn 22 a player with two
creatures and no mana chose one for the other, the second was skipped as
gone, and one permanent was lost instead of two.
`engine::for_each_count_tests` plays both on the engine and, through
`for_each::ONE_AT_A_TIME`, on the engine as it was.

## Cards put into places: `Pending::Arrange`

"Put them back in any order" and "the rest on the bottom in any order" are
one question with different destinations, and so are scry and surveil — and
the piles of CR 700.3 once they move onto it. A `Pending::Arrange` names
the cards and a list of `ArrangePile`s — a place, a `min`/`max` and whether
the order inside is the player's — and `PlayerAction::Arrange` answers with
one list per pile, in the order the question gave them. It replaced
`OrderObjects`, which carried a bare permutation and no destination, so a
client could not tell whether the first card it was handed would be the top
card or the one just above the bottom.

Two readings are fixed and are what `arrange_tests` hold against the library
itself rather than against the answer:

- **Library piles are listed top to bottom**, whichever end they go to: the
  first card of a `LibraryTop` pile is the new top card, and the last card of
  a `LibraryBottom` pile is the new bottom card. A pile reads the way the
  library will lie.
- **An answer is every offered card exactly once**, each pile within its
  bounds, checked by `choice::arrangement_fault` before anything moves. An
  unordered pile's order is not read.

A **scry** is two piles, the top and then the bottom, each taking any number
of the looked-at cards in an order the player chooses (CR 701.22a), and a
**surveil** is the top and then the graveyard (CR 701.25a) — an unordered
pile, because nothing reads the order in which cards enter a graveyard
together. For example, a player may keep both cards of a scry in
reverse order. The prompt (`ArrangePrompt::Scry` /
`Surveil`) is what a client titles the question with; the piles alone would
not say which rule is being applied. The library a scry puts cards back into
is the one they were looked at in, which for a "look at the top card of
target player's library" is not the controller's, and a surveiled card goes
to its **owner's** graveyard.

`choice::default_arrangement` is the answer with no preference — the cards
as offered, each pile filled to its minimum first — and is what the house AI
and the test kit give until they have an opinion. It returns `None` only for
piles whose bounds cannot hold the cards, which no question the engine asks
ever has. A look at a single card is still asked, though it has no order to
choose: a card is shown to its player only while a question about it is open
(the view's `looking_at` is read off the offer), so skipping the question
would take away the look the card prints. What is *not* asked is the rest of
a dig with one card left, which its player has just seen in the question
before.

## A reflexive ability with modes

`Effect::ReflexiveAbility` queues the ability that stands after the resolving
one in the list the resolving one was put on the stack with, so it is an
ordinary trigger from there on: its modes are asked for, its targets chosen
and its words shown by its place in that list, also when the source has left
or changed meanwhile. `Trigger::WhenYouDo` matches no event.
