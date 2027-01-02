# Triggering and stacking abilities

[Documentation](../README.md) › [Rules engine](../engine-internals.md)

**What this is.** The **normative** order for finding and stacking
triggers. **For** developers changing event collection or priority.

**In short.** Capture the trigger when its event happens. State-based
actions can then change the board before anyone orders the triggers or
chooses targets. Check an intervening condition again on resolution.

## Events, replacement, triggers
Proposed events are rewritten by applicable replacement effects (each at
most once per event, CR 614.5), applied, journaled; matching triggers are
collected and stacked APNAP, each player's by timestamp unless the game asks.
SBAs run as a fixpoint before every priority grant (plus format SBAs).

Tap and untap events capture the permanent's controller and incarnation when
they are recorded. The trigger scan uses that controller for filters such as
Wake Thrasher's and for effects such as Mesmeric Orb's. A controller change
later in the resolution does not change who observed an earlier tap or untap.

### Which rules about triggering an event is asked about

Triggers are collected once a whole resolution has finished, and several
instructions can have run by then. *Eureka* puts a creature onto the
battlefield, and *Torpor Orb* after it: the creature's ability had triggered
(CR 603.2, 603.6a). `GameState::note_trigger_rules` therefore keeps the rules
about triggering (`ReplacementRule::EntryTriggerSuppress`, `TriggerSuppress`,
`TriggerMultiplier`, `TriggerMultiplierMatching`) as they stand between two
instructions, before the state-based actions included, and an event is asked
under the ones noted next after it (`trigger/rules_then.rs`). What arrived or
left in the same instruction counts as it is right after the event. The notes
are forgotten with the scan. Rules revision 6; below it the rules that stand at
the scan decide.

From rules revision 8 a battlefield departure looks back (CR 603.10a).
Before the first permanent moves, `GameState::before_departure` keeps the
rules that repeat or suppress triggers and the grants in force. Each grant
keeps its own effect id, its source and wording, and the recipients and
their controllers. An Equipment still knows its wearer at that point.
Every move of the instruction shares this record, even when a token enters
between two moves. The next instruction asks afresh. A Cleric returning
after a sacrifice cannot give Relic Vial a trigger for that sacrifice.
The trigger scan drops these records along with the other rules it read.

### Records kept only for a card that reads them

Some records are kept only in a game with a card that asks for them: base power
and toughness, who exiled a card, the first spell of a turn. Setup asks every
definition (`state/reads.rs`), and a place the question misses makes the card
play as though its condition were never true, without an error. A new question
goes through `baylee_cards_dsl::parts`: `def.any_part(…)` visits every filter,
amount, condition, modifier, trigger, effect and ability wherever it stands, by
a derive (`crate::Parts`) that each type of the DSL carries. A new variant or
field is searched without a line for it, and a field of a type without the
derive does not compile. `card_reads_base_pt` is the example.

### The order of a player's triggers

CR 603.3b is a two-part process: first the triggered abilities whose trigger
condition isn't another ability triggering, then the rest, each part per player
in APNAP order and in any order they choose. No card in the pool triggers on an
ability triggering, so every queue here is the first part. Under
`HouseRules.order_triggers` the player at the front of the queue is asked before
any of their triggers asks a mode or a target (`progress::trigger_order`; the
wire is [the order of triggers](../protocol/decisions.md#the-order-of-triggers-view-86)). `PendingTrigger::in_chosen_order`
marks what they have settled: the queue's sort leaves those first, in the order
chosen, and nobody is asked about them again, so an answer outlives the target
questions and the re-sorts between it and the stack. A trigger found after the
answer waits behind them and is asked about in turn.

In Two-Headed Giant the captain can interleave the team's triggers in one
order question (CR 805.7). Each controller still chooses their own modes
and targets. The queue's stable sort preserves that order across both
controllers. `priority_giant_tests` exercises interleaved seats, priority
after a response, and an upkeep condition met by only one head.

Only triggers that differ are asked about. Two are the same when their bodies are
equal (`Body`: effects, targets and intervening condition, not the trigger event),
their text changes are equal, their sources are one object or two that only the
handle tells apart, and their events are the same as far as the body reads them
(`EventRead`, off the words of the script). A body that reads nothing of its event
is the same ability whatever set it off, which keeps a board wipe under Blood Artist
from being a question; Dingus Egg reads only whose land it was. A word that misses
a reader costs a question and never a rule: those triggers go on by timestamp.
A trigger with no legal target is asked about like any other, since a trigger put
on the stack first may be what it could target.

A game without the rule marks nothing, folds nothing into `snapshot_hash` and
serialises no field, so stored records and the hashes they hold are untouched.

### Optional triggers with an empty target

With `HouseRules.auto_discard_empty_optional_triggers`, an optional trigger
whose target answer is empty is resolved first on a cloned state. Only a
complete resolution with no follow-up question, no journal entry and no state
change beyond the resolver's damage-batch bookkeeping removes the real stack
object, journals `StackObjectDidNotResolve`, and runs cleanup. The journal
counts because the snapshot hash omits it and an effect such as a revealed
hand writes nothing else. Any actual effect, another target or division, or
an unfinished question keeps the ordinary path. When on, the setting is part
of the continuation hash; off, it adds nothing, so an old record keeps every
hash it recorded. New games enable it; records without the field read it as
`false`, so their historical empty-target answers still have a question to
answer.

### A delayed trigger for a particular extra turn (CR 500.7)

`ExtraTurnPending` holds the number of older queued turns beneath its own
entry. Turns are inserted and consumed at the front. When that entry comes
off the queue the length identifies its delayed instructions. Starting the
turn arms them for its end step only. Skipping it removes them. Newer turns,
including those for the same player, leave the count intact.

### A delayed trigger that watches an object (CR 603.7)
Earthbend (CR 701.66a) leaves "when that land dies or is put into exile,
return it to the battlefield tapped under your control" behind. It is a
`DelayedTrigger` like the step-timed ones, with `DelayedWhen::DiesOrIsExiled
{ card, version, after }` and `DelayedAction::Trigger { source, effects }`,
but it is never polled at a step: `trigger::watch_triggers` reads it off the
journal with the other triggers, and fires it on the first time that object
leaves the battlefield after sequence `after` (CR 603.7a, 603.7b), if that
was to a graveyard or into exile. It goes on the stack as a synthetic trigger
whose event object is the card and whose source and controller are the
earthbending ability's (CR 603.7e). `queue_new_triggers` then removes every
watch whose object is no longer on the battlefield at `version`, fired or
not: a land bounced to hand is a new object (CR 400.7). The animation binds
the object by version, so the land that returns is a plain land. The return
checks only that the card is in a graveyard or in exile (CR 603.7c); a card
moved from the graveyard into exile in response would come back from exile,
because a synthetic trigger carries no version.

When a source's own departure trigger creates `AtNextEndStep` or
`AtNextCleanup`, the delayed action remembers the exact public-zone successor
that the departure recorded (CR 400.7e). This lets a dies trigger return its
card from the graveyard later. Moving that card out of the graveyard and back,
before or after the delayed action is created, does not retarget the action
to the new incarnation (CR 603.7c).

### A triggered mana ability resolves as it triggers (CR 605.4a)
"Whenever you tap a creature for mana, add an additional {G}" is a mana
ability (CR 605.1b: no target, triggers from a mana ability, could add mana;
`AbilityDef::is_triggered_mana_ability`). `Trigger::TappedForMana` matches a
`ManaProduced` whose nearest earlier journal entry about the same object is
its `ObjectTapped` under `Cause::Cost` — the pair every {T} mana ability
writes (CR 106.12, 106.12a) — so the second colour of one activation and a
tap to attack both miss. Who tapped is the event's `player`, held against the
trigger's `by` relation, and the tapped permanent is the trigger's event
object (`trigger::event_object_of`), which is how "its controller" and "that
player" (`PlayerRel::ControllerOfEvent`) find a seat. A triggered mana
ability adds to its own controller's pool unless its effect names another
(`Effect::AddManaFor`, `resolve::mana::add_to`): Gauntlet of Might's {R} for
an opponent's Mountain is the opponent's. `collect_triggers` resolves every queued triggered
mana ability first, through `resolve::run` with `mana_ability: true`, before
any ordinary trigger is asked about: the mana is in the pool when the player
who tapped next has priority, and nothing went on the stack. One that asked
a question would suspend like a colour-choice mana ability; none in the pool
does.

### An upkeep payment is a triggered ability on the stack (CR 702.30a, CR 603.7)
Echo and a pact's "at the beginning of your next upkeep, pay …; if you don't,
you lose the game" trigger as the upkeep begins and go on the stack before the
active player receives priority (CR 503.1a, CR 117.3a), in the same APNAP batch
as everything else that triggered there (CR 603.3b). Priority goes round over
them, they can be answered, and what they ask is asked as they resolve. A client,
a language-model seat and the house AI read them as they read any other stack
object: an ability of that card, at its place in the card's list.

**Echo** is a keyword with a cost and no effect list (`AbilityDef::Echo`), and
three places write out what it means. `trigger::triggered_parts` reads it as a
step trigger with an intervening `if`, so it fires, doubles and is lost as a
printed trigger is: a permanent with no echo at the beginning of the upkeep (a
Humility) has nothing to trigger, and a copy has its own. `intervening_clause`
gives `intervening_if_failed` the same clause for CR 603.4's second check, and
`Engine::demand_echo` is its body as it resolves.

The clause is `Condition::SourceCameUnderYourControlSinceYourLastUpkeep`. A
player's `upkeep_began` is the stamp as their latest upkeep began and
`last_upkeep_began` the one before it, which is what "your last upkeep" means
in the step they are in; `GameObject::controlled_since` is compared against the
second. It restarts at every change of control, so a permanent taken owes at
its new controller's next upkeep and one handed back owes again, whether or not
it was paid for before. A player with no last upkeep yet has a stamp of zero, so
everything came after it, the opening board included. Neither stamp is in the
state hash: they are read off the turn clock, and a game with no echo in it
hashes as it always has ([replay contract](determinism.md#the-replay-contract)). As it resolves the clause
also asks for the incarnation that triggered, on the battlefield, under the
ability's controller. A permanent gone, blinked or taken in response is removed
from the stack with nothing asked: the last of those still "came under your
control", but all the ability could do is ask for mana and sacrifice nothing
(CR 701.21a).

The body is `Effect::PlayerMayPayManaOr` with `SacrificeSelf`, the tax Phantasmal
Forces prints, and its CR 605.3a window: the question comes with the pool empty
and a yes opens the window to make the mana in. One thing is echo's own. A player
with neither the mana nor anything to make it with is past asking, and the body
is `SacrificeSelf` alone. Count untapped sources as well as the pool.

**A pact's price** is the delayed triggered ability its spell creates
(CR 603.7), and the card lists it as a second ability so that it has a place and
a sentence: `Effect::AtNextUpkeepPrinted { ability: 1 }` makes a
`DelayedAction::PrintedTrigger`, and at that upkeep it joins the trigger queue as
that ability of that face, with the list it needs kept beside it (a copy of the
spell, which made one too, has ceased to exist by then). The listed ability is a
`triggered!` on an instant, which functions on the battlefield and so never
fires on its own. Its body is `Effect::PayManaOrLose`: "pay", so a pool that
covers it is spent without a word, and anything else is `YesNoPrompt::PayPact`,
put whatever the board, with `source: None` because a standing "no" would be a
standing loss. It has the tax's window, and an unpaid close is `Effect::LoseGame`.

Both abilities go on the stack with the other upkeep triggers in
active-player, nonactive-player order. Players need the chance to make
mana after untapping. Mana empties between steps (CR 500.5) and there
is no priority during untap (CR 502.4).

Cumulative upkeep (CR 702.24a) is a printed `triggered!` with
`Effect::AddCounter` and `Effect::PlayerMayPayOr`. It goes on the
stack in the same way.

### The cleanup step checks once, and may give priority (CR 514.3a)
A cleanup step is its two turn-based actions and then one check. First the
active player discards to their maximum hand size (CR 514.1). Then damage
wears off and "until end of turn" effects end (CR 514.2). An effect that
ends at 514.2 still applies while the discard is being asked for.
`Engine::cleanup_step` does 514.1 and `cleanup_ends_the_turns_effects` does
514.2, either straight after it or from the discard's answer.

The check is `run_machine`'s own next pass, in its usual order: 0a (with the
[departure](players.md) under CR 800.4c), the state-based actions, then the triggers.
`Engine::cleanup` remembers where the step stands:

- `Due`: the turn-based actions are still to come.
- `Checking`: the pass is the check.
- `Open`: the check performed a state-based action or put a triggered
  ability on the stack.

In `Checking`, `progress_step` ends the turn (`end_cleanup`) if the stack is
empty and nothing was noted. Otherwise the step is `Open` and gives the
active player priority like any other. A round that closes on an empty stack
goes through `advance_step`, whose Cleanup arm begins another cleanup step
(`Due` again): mana empties, its 514.2 ends what the window made, and its own
check decides again. The field survives a question, so a window whose
trigger has resolved is not mistaken for the check.

"Performed" is noted where it happens (`cleanup_check_acted`), because the
board does not always show it afterwards. `sba::run`'s outcome is noted, and
so is `finished_sagas`. So are the two removals in `collect_triggers`: no
mode chosen, and no legal target (CR 603.3d). Each of those abilities was
waiting to be put on the stack, which is what the check asks. The journal
can't stand in for this. An Equipment coming off a land whose animation
ended (CR 704.5n) and a +1/+1 counter cancelling a -1/-1 (CR 704.5q) are
state-based actions that journal nothing and move nothing, and each one
opens the window (`cleanup_tests`, Mutavault and Leonin Scimitar).

A cleanup step that makes another one every time is a loop through priority.
The machine's own watch starts over at every question, so the one that sees
it is `Engine::apply`'s action watch (`crate::loops`).

### The clause that is asked twice (CR 603.4)
A triggered ability may print an **intervening `if`** — the `if` between the
trigger event and the effect, as in "at the beginning of your upkeep, if this
land is tapped, put a storage counter on it". It is one clause and two
checks, and this engine makes both through one reader,
`eval::intervening_if`:

- **When it would trigger.** `trigger::collect` skips the ability entirely
  while the clause is false, in both of its loops (battlefield/look-back and
  the command zone's emblems), and *before* `trigger_count` — a trigger
  multiplier doubles a trigger, not a non-trigger.
- **When it would resolve.** `Progress::resolve_stack_top` asks again before
  it records anything, and an ability whose clause has stopped being true is
  removed from the stack and does nothing: `GameEvent::StackObjectDidNotResolve`,
  then the object ceases to exist the way a countered ability does
  (CR 608.2n). Never journal `StackObjectResolved` before this check.
  A reader of the log must see just one outcome for the ability.

Both checks ask the clause of the **ability's own controller** and its own
source, read off the object on the stack rather than off the permanent: the
two have been separate objects since it was put there (CR 113.7a), and a
source that has left the battlefield is exactly the case a clause about it
has to be able to fail on.

CR 608.2b's target re-check goes through the same door and is asked in the
same place: a spell or ability all of whose targets have become illegal also
does not resolve. `Engine::target_legality` asks it, above the spell/ability
split rather than inside either branch, because an Aura is a targeted
*permanent* spell and a check in one branch would miss the other. It asks with
`eval::stack_target_options` (`eval::target_options` and
`eval::target_player_options`, with the object's own controller and source),
which are the enumerations that offered those targets in the first place —
one predicate read from both ends, so an offer and a re-check cannot disagree
about what was choosable. A `TargetReq` naming `Player(You)` is an explicit
self-target: only the controller is offered, their own hexproof permits it,
and protection from everything forbids it both when choosing and when
resolving. A bare `Player(You)` in an effect remains an implicit subject;
without a target requirement it asks no target choice or target re-check.
A change of targets (CR 115.7, `resolve::retarget`)
asks the same function, so a redirected spell is offered only what the
re-check would call legal.

Target slots bind object and zone-change version when announced, before costs
can move them. Both groups are checked against those exact references and
current legality. A missing reference is illegal; resolution does not invent one
from the current object. Partial legality narrows a local resolution copy while
the original announcement remains available to later copies.

Retargeting compares exact pairs, including when an old illegal target and a
newly chosen returned incarnation share one arena id. Fixed divided damage keeps
its shares paired to those identities; even division recomputes over the legal
resolution targets. Shares belong to one group of targets, the first unless the
division stands inside `Effect::WithSecondTarget` (`engine::division`,
`StackDivision`), and move only when a target of that group is changed.
Retargeting has no card to ask, so it tells the group from the requirements:
the second one where the first names a single target and the second several.
`lints::shapes` keeps that the same answer: it lets only a trigger with at most
one first target divide among its second ones. New-target events and Ward use the same distinction.
Historical target projections carry their own entitled identity and do not
link a target arrow to a newer object. Integration acceptance is tracked in
`docs/cards/set-progress.md`.

Untargeted self-effects now carry an exact resolution subject. Direct
`Filter::This` pumps/continuous effects and self regeneration, prevention,
untap, counters and sacrifice cannot affect a returned incarnation. Actual
public-zone moves by this effect or its cost establish an explicit successor
(CR 400.7j), retained through nested and suspended instructions. From rules
revision 7 a card still waiting to enter (with the others of its instruction, or
for an answer about its own entry) is noted and followed as soon as it has
entered (`subjects::follow_entered`). Damage source LKI is separate. Per-turn
ability counts key by incarnation, and delayed sacrifices retain that
incarnation. Focused behavioral coverage includes the four Alpha pumpers, Dragon Whelp's activation timing and delayed sacrifices,
Drudge Skeletons, Sedge Troll, Rock Hydra, Basalt Monolith and Enduring Vitality.

The current pool source census found 31 literal composite `This` occurrences
(including nested duplicates), all in static abilities, trigger predicates or
entry conditions. Alpha instances are Veteran Bodyguard, Ironclaw Orcs,
Juggernaut, Winter Orb and the five Wards; shared `YOUR_ALLIES` is used only by
trigger predicates. None uses a resolving `PumpFilter`, `SetPTFilter` or
`CreateContinuousEffect` with composite `This`. This milestone does **not**
claim general incarnation binding for future resolving `And`/`Or`/`Not`
filters containing `This`; those must gain an explicit resolution-context
reader before such a card is implemented.

A spell leaves by `Engine::leave_stack_without_resolving` and not by
`finalize_spell`: rebound (CR 702.88) and an Adventure (CR 716.3d) exile a
card *as it resolves*, and one that never resolved has done neither.
Flashback is the rider that does apply, because CR 702.34a exiles the card
"any time it would leave the stack".

Suspend's countdown and its cast, and rebound's cast, belong to a card in
exile, which no battlefield scan reaches. `engine/progress/exile_keywords.rs`
reads them off the journal (`StepChanged` into an upkeep, the last
`CounterChanged` of a time counter) as synthetic triggers controlled by the
card's owner, and `Rider::KeywordTrigger` says on the stack object which of
them it is. Below rules revision 10 they skipped the stack.

### State triggers (CR 603.8)
"When you control no Islands, sacrifice this creature" triggers on a state
and not on an event: `Trigger::State(&Condition)`. No journal entry matches
it (`trigger::hits` answers 0), and `trigger::state_triggers` walks the
battlefield on every pass of `queue_new_triggers`, asking the condition
with the permanent's controller as "you". An ability that is still waiting
in the trigger queue, or is on the stack (an `AbilityOnStack` whose
`AbilityLoc` names the same source and index), does not trigger again;
once it has left the stack it triggers at once if the state still matches.
The condition is the trigger's and not an intervening "if": the ability
resolves even when the state has ended by then.

Two limits. The in-flight check keys on the source's id, which this engine
keeps across a zone change, so a permanent that left and came back while
its ability is on the stack waits for that ability to leave before its own
can trigger (CR 603.8 would let the new object trigger at once; the same
missing version as an event object on the stack). And a copy of the
ability carries the same `AbilityLoc`, so it too holds the next trigger
back until it has left the stack.

### The one check in the fixpoint that is not a state-based action
Daybound and nightbound (CR 702.145c–g) are checked as their own step of
`Progress::run_machine`, between the state-based actions and the trigger
collection, and both halves of that placement are deliberate.

They are not SBAs — CR 702.145c and f say "this happens immediately and
isn't a state-based action" in as many words — and they need the card
definition behind a permanent, which `sba::run` has no lookup for.

The step immediately above them, `Progress::finished_sagas`, is there for
only the second of those two reasons. Sacrificing a Saga whose lore counters
have reached its final chapter (CR 715.4) *is* a state-based action, and it
sits outside `sba::run` because it has to read the permanent's abilities to
find out what that chapter number is. A countered last chapter must
still lead to this check. Wait while any chapter ability from this Saga
has triggered and has yet to leave the stack. `a_chapter_of_it_has_triggered`
checks the trigger queue as well as the stack. Checking only the stack
could sacrifice the Saga just before CR 117.5 puts its final chapter there.

Daybound and nightbound run
after the SBAs have settled so that a permanent about to die does not turn
over first, and before triggers are collected so that a permanent which does
turn over has done so before anything asks what triggered.

The step reports whether it changed anything, and the two shapes it must
refuse are why that answer has to be exact. A token has no card, and a clone
of a werewolf carries the copied daybound over a definition with one face
(CR 701.27d) — turning either over would rebuild its base from a face that
is not there. Both are skipped, and skipped *without* reporting a change: a
guard that reported one would send the fixpoint round forever on a permanent
it had just declined to touch.

`GameState::transform` is the door that journals `Transformed`. Its
neighbour `switch_face` does the same work silently and is what the modal
paths call, because choosing which face of an MDFC to cast or to play as a
land is not a transform (CR 712.8b and CR 712.9).

### The monarch's abilities have no source (CR 726.2)

`trigger::monarch_triggers` reads both off the events and queues synthetic
triggers from `ObjectId::NO_SOURCE`, controlled by the monarch they
triggered against; on the stack they are named "Monarch". The takeover is
`BecomeMonarch(ControllerOfTarget)`, read off the creature it carries.

`GameState::set_monarch` is the one door to the designation. It journals
`GameEvent::BecameMonarch` when the crown moves, and only then (a monarch
told to become the monarch again does not become it), which is what the
game log's line and Palace Jailer's CR 610.3b check read: an exile "until an
opponent becomes the monarch" that resolves after an opponent was crowned
since it was put on the stack exiles nothing
(`resolve::zones::an_opponent_was_crowned_since`). Players who lose in one
state-based check leave together (`sba::run` finds every loss first), so
the crown passes over all of them to the heir (CR 726.4), never through one.

### Undying and persist, and the question about an object that is gone

Both are keyword *triggered* abilities (CR 702.93a, CR 702.79a) and neither
is written as an `AbilityDef`: they are bits on `keywords`, and `trigger.rs`
reads them where it reads prowess and ward, pushing a `PendingTrigger` whose
effects come from a `&'static` list rather than from the card: setting the
bit is the whole of writing the card, and `keywords = KeywordSet::UNDYING` is
all of Young Wolf.

The bits are read **before** the departure, after the copy and ability layers
(`return_keyword_counts`, kept with the journal's entry of the move): `move_object`
clears the object's layer cache (CR 400.7), and afterwards a *granted* undying would
be gone. For granted abilities see
[the rules at the event](#which-rules-about-triggering-an-event-is-asked-about).

What makes them different from prowess is the intervening `if`: "if it had no
+1/+1 counters on it" is a question about the creature **as it last existed
on the battlefield** (CR 603.4, checked when the ability would trigger), and
by then `move_object` has cleared its counters along with everything else
only a permanent has. Reading the card in the graveyard therefore answers
"no counters" every time and the creature returns for ever. So there is a
fourth look-back store beside `ltb_abilities`, `ltb_attachments` and
`ceased`: `GameState::ltb_counters` holds what a permanent wore on the way
out, is overwritten by the next departure of that object, and is in neither
hash — it is a record of what has already happened, so two positions that
differ only in it are the same position.

Three more things the rule needs, each of which was wrong first:

- **The stack object has to carry the event object.** A synthetic trigger's
  effect list names the creature with `TargetSpec::EventObject`, which
  `resolve::zones::spec_object` reads off `Resolution::event_object` — a
  field the non-synthetic branch of `progress::stack_triggers` wrote and the
  synthetic one did not. The trigger fired, reached the stack and resolved
  into nothing.
- **A token does not come back.** CR 111.7 — it ceased to exist — so the
  trigger is not pushed for a source with no card behind it.
- **The card has to still be in the graveyard.** CR 400.7: the return targets
  nothing, so nothing else would stop it pulling a card out of *exile* if
  somebody exiled it in response.

The fifth store is what the permanent **was**. `GameState::ltb_characteristics`
holds its projected characteristics as it left the battlefield, written and
cleared where `ltb_abilities` is, and the three leaves-the-battlefield
triggers (`Trigger::LeavesBattlefield`, `ExiledFromBattlefield`, `Dies`, one
match arm) ask their filter of it (`trigger::departed_matches`, CR 603.10a).
Before it, they asked the card in the graveyard: a Forest that Living Lands
had made a creature died as a land and "whenever a creature dies" never saw
it, and an Enduring Vitality that had come back as a non-creature
enchantment died as an enchantment creature card and came back again. Nothing else reads it; every
other question about a card off the battlefield is about the card as it is
now. The undying scan above still reads the printed keyword bits and could
read this store instead.

## Several modes of a triggered ability

An ability with `TriggerModes` other than `ONE` keeps a set of modes, bit `i`
for mode `i`, where the others keep one mode's index: in
`PendingTrigger::chosen_mode` while it waits, and on the stack in
`GameObject::modes` with `mode_index` empty, as a modal spell keeps its set.
`GameObject::announced_modes` hands on whichever there is, and
`trigger_modes::clause` finds the n-th instance of "target" among the chosen
modes, in printed order (CR 700.2c); `ability_target_req` and its two
companions ask it, so nothing else has to know. `engine/several_modes.rs`
offers the sets and carries the modes out, each with its own targets
(`Resolution::subject` modal steps, CR 608.2b for a mode whose target is
gone). Each mode begins a step that also says which mode it is
(`Resolution::begin_mode`): "this" and `Filter::Reference` in it never mean
another mode's target, and the question a mode asks names the mode to the
seats. `AbilityDef::several_trigger_modes` is the one place that says which
abilities these are. An ability granted by an effect chooses one mode.
