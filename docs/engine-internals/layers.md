# Computing the battlefield

[Documentation](../README.md) › [Rules engine](../engine-internals.md)

**What this is.** The **normative** order for applying effects and
refreshing characteristics. **For** anyone changing how a card reads
the battlefield.

**In short.** Start from the object's base and apply effects in layer
order. Mark the cached result stale whenever an input changes. Settle
the board before offering an action, even when the last action went
straight to the battlefield.

## Layers & continuous effects

Computed characteristics are cached projections: printed/copiable base →
apply matching `ContinuousEffect`s by layer (1 copy, 2 control, 3 text,
4 type, 5 color, 6 ability, 7a–e power/toughness), timestamp order,
dependency topological order within a layer. Cache validity = one
`u64` generation compare. Durations: `WhileSourceOnBattlefield`
(deregistered structurally on the source's zone change), `UntilEndOfTurn`,
`Indefinitely`, conditions. An emblem's static abilities function in the
command zone (CR 114.4): `sync_static_effects` registers them once, as
`Indefinitely` effects (`progress::emblem_statics`), and nothing removes
them, because an emblem never leaves. Subtypes are a 1024-bit bitmap (changeling =
one mask OR, not a scan), and the ids in it are **append-only**:
`ALL_CREATURE_TYPES` is the mask a changeling gets and it is a generated
list rather than a range, because a new creature type no longer sits next to
the old ones. [The subtype ledger](../cards/card-identity.md#what-is-not-card-identity) is normative.

`AddSupertype` and `RemoveSupertype` alter only the named supertypes in layer
4, including dependency ordering for effects that read those supertypes.
The world rule still uses entry timestamps for printed World permanents;
tracking time since gaining or regaining World through a continuous effect
is unsupported. The supertype modifiers alone do not implement that rule.

**An object keeps two clocks, and a transform moves only one.** Both read
the game's one counter (`GameState::next_timestamp`).
`GameObject::timestamp` is the timestamp of CR 613.7: taken as the object
enters a zone (613.7d) and again each time the permanent transforms
(613.7g, `GameState::transform`). The effects of its static abilities take
it when `sync_static_effects` registers them (613.7a), and `transform` drops
the old face's effects first, so the new face's statics are registered with
the new stamp and apply after anything created while the other face was up.
A daybound card entering at night enters with its back face up
(CR 702.145b, 712.11a), and that is not a transform: nothing was turned
over (701.27a transforms a permanent). So the entry scan calls
`GameState::turn_over`, the half of `transform` that drops the statics of
the face going down and switches faces. It adds no stamp, since the arrival
already took one (613.7d), and journals no `Transformed`, which a "transforms
into" trigger (701.27e) and the log's "transformed" line read
(`a_werewolf_that_enters_at_night_has_not_transformed`, and in gamehost
`a_werewolf_entering_at_night_is_not_logged_as_transformed`).
`GameObject::controlled_since` is the moment its controller took it: taken
on arrival and again at every change of control
(`restart_summoning_sickness`). Summoning sickness (`combat::summoning_sick`,
CR 302.6) reads only this field, because a permanent that transforms is the
same object under the same controller (CR 712.15).

A new attachment on the battlefield gives the attached permanent and
its static effects a new timestamp (CR 613.7a, 613.7e). Attaching it to
the same host does nothing (CR 701.3b). See `GameState::attach` and
`attach_to_player`. Turning a permanent face up or down also gives it
a timestamp (CR 613.7f, `state/objects.rs`). None of these restarts
summoning sickness. A lore counter does not restamp the Saga (CR 613.7c).
The entry and precombat cases are in `progress/entering.rs` and
`progress/turn.rs`. See `mechanics_tests::transforms` and
`mechanics_tests::control` for the two clocks.

### Publishing a question

Publish a `Pending` only after settling the board. A move onto or off
the battlefield or stack invalidates the projection. So does writing a
counter. `run_machine` returns while an answer is outstanding, so a
premature question would leave the player looking at the old board.

`after_action` resets `passes` and records that priority is owed
(`Engine::regrant_priority`, CR 117.3c). `priority_round` grants it at
step 5. By then the engine has refreshed characteristics, performed
state-based actions and stacked the triggers the action caused (CR 117.5).
For example, a land enters without using the stack. Its controller sees
the land's granted abilities and chooses targets for its entry triggers
before getting priority.

The mulligan window is the one place a question is still published without
the machine, which does not run before turn 1. So `Engine::new` and
`settle_mulligans` do the machine's first step themselves,
`sync_static_effects` and then `refresh_characteristics`: a starting
battlefield's static abilities apply to the board every seat keeps its hand
beside (CR 604.2), and the statics of a player who concedes in the window
leave with their permanents (CR 800.4a) before anybody is asked again
(`a_starting_battlefield_s_statics_apply_while_the_mulligans_are_open`).
`Engine::new` also runs step 0b's half that asks nobody,
`scan_arrivals`, over the starting battlefield: a planeswalker there has its
loyalty (CR 306.5b) and a tapland is tapped while the hands are kept, and an
arrival that asks (a shockland's life) waits in `entry_questions` for the
machine's first pass, which asks it before anything else, as tested by
`a_starting_planeswalker_has_its_loyalty_while_the_mulligans_are_open`.

Inside the machine, one step publishes a question after it has moved the
board behind step 0a: 0b, `apply_enter_modifiers`, which asks as-it-enters
choices (a colour, a creature type, a shockland's life, a clone's choice).
Before its first question it has applied every arrival's replacements that
ask nobody (below), so it may already have put a daybound permanent entering
at night back face up (CR 702.145b), and `GameState::turn_over` drops the
statics of the face going down and leaves the new face's to the next scan.
It may also have given a Room its door, or put counters on an arrival. So
when 0b leaves a question out, the machine does what `Engine::new` does, a
sync and a refresh, before it returns. Every other flip leads back to 0a
before a question: a resolution's transform (`apply_pending_face_changes`, at
the end of `finish_resolution`) is followed by the machine or by
`run_until_choice`, a delayed transform (3b) and daybound's own fixpoint
(2c) both `continue`
(`mechanics_tests::transforms::a_question_asked_as_permanents_enter_sees_the_face_that_entered`).

### Simultaneous entry

**Permanents that enter together get all their replacements before anyone
is asked.** They are one event, and each one's own replacements modify how
it enters (CR 614.12, 614.12a). So 0b walks every arrival since
`entry_scan_seq` first and applies what needs no answer: entering tapped,
counters, a planeswalker's loyalty (CR 306.5b), a Saga's lore counter
(CR 715.3a), daybound's back face, a Room's door. What asks (an
`EnterModifier` that chooses, or a clone's copy choice, `EntryAsk`) is
queued in `Engine::entry_questions` and asked one at a time: the active
player's first, then in turn order (CR 101.4), and one player's in the order
the permanents entered. CR 101.4c would let that player choose the order;
that is not offered. Each question is asked when its turn comes, so a
shockland is asked against the life the ones before it left, and one its
controller can no longer pay for enters tapped without a question
(CR 614.12b). Finish the scan before asking. Otherwise a Saga behind
a shockland can miss its lore counter or a planeswalker can die for
lack of loyalty (CR 704.5i). See `enter_tests`,
`a_saga_fetched_beside_a_shockland_enters_with_its_lore_counter`,
`a_planeswalker_entering_behind_a_shockland_enters_with_its_loyalty`,
`a_second_shockland_is_asked_against_the_life_the_first_one_left` and
`shocklands_of_two_players_entering_together_are_asked_in_apnap_order`;
`mechanics_tests::transforms::a_question_asked_as_permanents_enter_waits_for_the_ones_behind_it`.

From rules revision 1, "as this enters, choose a player" (an opponent or any
player) is made before the zone move (CR 614.12a), and a permanent entering
without its abilities makes no such choice; below it the player was chosen
after the move unless a counter choice of the same permanent asked first
(`COMPAT(rules_revision 1)`). A choice made before the move remains on the
pending entry, not on the old hand or stack incarnation. While the
transaction computes replacement effects and entry counters, a synchronous,
version-bound evaluation context supplies that choice; the context is cleared
before a question or committed state is shown. From revision 1 the prospective
body's own P/T-defining ability takes part in its layer projection, also when
a copy supplied that ability (CR 614.12).

### Effects that read several layers

Animate Artifact is one continuous effect with two layer parts.
`AnimateNoncreatureArtifact` is registered at layer 4; `LayerPlan` also places
its index in layer 7b. Each object projection remembers which such effects
started applying in layer 4 and continues only those in 7b (CR 613.6). The
implicit noncreature check participates in type-layer dependencies; it is not
repeated after the effect has made the object a creature. A type layer containing
this modifier selects effects against the current object projection, recalculating
dependencies involving the conditional animation after each application. A type
removal that currently changes nothing does not impose a dependency. Internal
edges of dependency loops are ignored before choosing the next timestamp, even
when another independent effect is ready. The ordinary precomputed plan remains
the path for layers without this conditional animation. Mana value comes from
the in-progress copiable characteristics, so copying an artifact changes the
base P/T appropriately. This temporary projection bookkeeping adds no replay
state or object footprint. Separate static abilities remain separate effects.

A projection reads the *board*, and there are two ways for it to read a
stale one. `recompute_with` walks **one object through all the layers**, so
while it runs, that object's cached characteristics are still the previous
projection — and a modifier that counts permanents (`ModifyPTPerCount`) used
to read its own source off that cache. Ashaya, Soul of the Wild makes your
nontoken creatures into lands at layer 4 and is then as big as the lands you
control at 7a, so it has to count itself: it came down one short. The object
under projection is now matched against the in-progress characteristics
(`eval::matches_projected`), which is what CR 613.1 says. Every other object
is read from its cache, which is this refresh's only once the walk has
reached it: an Elf later in the list was still the last refresh's Elf, so a
freshly cast one left Ashaya one short until something else invalidated it.
A count therefore marks its projection (`Projection::read_board`), and the
refresh projects the counting objects again after the walk, repeating while
one moved (a counter can count another), bounded by their number. That is
CR 613.1 again, not a dependency: CR 613.8a asks for two effects in the same
layer or sublayer, and a count in layer 7 and the type change it reads in
layer 4 are not. The other way is the generation
compare itself: it watches the effect **table**, so an input the filters read
that is *not* an effect leaves every projection stale. Naming a creature type
is one — Steely Resolve's static is registered as the enchantment enters and
the type is chosen one question later — so `ChooseSubtype` calls
`GameState::invalidate_projections`, as anything writing a counter already
does. Tap and combat status are others, announced through
`GameState::board_state_changed` only when an effect reads them: a filter
naming `Tapped`, `Attacking`, `Blocking` or `Unblocked`, or a count of what
the defending player controls (`PtCount::DefendingPlayerControls`, CR
508.5), which changes as attackers are declared and as combat ends.
`card_tests::rules::a_cached_projection_is_what_a_fresh_one_would_compute`
is the guard for both: a recompute may not disagree with the cache.

### Defining characteristics and control

**A characteristic-defining ability works in every zone** (CR 604.3), and
a static is registered only while its source is on the battlefield, so a
card whose power and toughness are `*` was its printed 0 in a library, a
hand or a graveyard. Recruiter of the Guard offered a 3/3 Ashaya as a
creature with toughness 2 or less. `GameState::printed_pt_cda` holds, per
card object, the `Modifier::CharacteristicPT` its front face prints on
itself (CR 712.6a: off the battlefield a card has only its front face),
read once in `create_card`. `layers::recompute_with` applies it in layer 7a
wherever the card is *not* on the battlefield; there the registered static
does, so an effect that removes abilities still removes it. Those cards
join the ids of every refresh, and any move of one invalidates the
projection, since the move cleared its cache (a drawn Ashaya read 0/0 until
something else moved). While a cross-zone effect is registered (Maskwood
Nexus reaches creature cards in every zone) that is every object: the
refresh projects them all, and every move invalidates (a creature card drawn
under a Nexus kept its printed subtypes). Only a printed `Filter::This` P/T with no condition
qualifies; `Modifier::SetPTToCount` is granted, and CR 604.3a counts only
printed, token-made, copied or text-changed characteristic-defining abilities.

Layer 2 is not cached separately: the refresh writes the projected
controller straight into `GameObject::controller`, so every rule that asks
"who controls this" reads one field and none of them has to know that
layers exist. `base_controller` is the controller by default: the player a
permanent entered the battlefield under, or who cast the spell. It is written
only by `GameObject::set_controller`, and only where an object arrives.
**Every change of control is a layer-2 effect** (CR 613.1b), including the
ones that last the whole game: Gilded Drake's exchange, Wishclaw Talisman's
handover, Homeward Path and the control rotation all go through
`resolve::gain_control`, which registers `Modifier::GainControl` for the
player gaining it, `Duration::Indefinitely`, on the one object and its
version. Keep `base_controller` intact. [When a player leaves](players.md#a-player-leaving-the-game-cr-8004)
the game needs to know who controlled the permanent before those effects.
The effects keep their
timestamps, so a later taker wins (CR 613.7) and an earlier one's control
returns when the later one ends. `sync_static_effects` drops an indefinite
effect whose object has moved on, since it names an object that no longer
exists (CR 400.7). When the controller moves in either direction the
object's `controlled_since` is restarted, because CR 302.6 wants control
held *continuously* since the turn began. Its timestamp stays: a change of
control is not one of the events CR 613.7 gives an object a new one for.

**A static ability's "you" is whoever controls its source now** (CR 109.5,
611.3a); an effect a resolving spell or ability made keeps the player who
controlled it then (CR 611.2). `ContinuousEffect::origin` says which, and it
is a required field so that every registration site answers: the statics
`sync_static_effects` and `keep_own_statics` register, a copy's "except it
has …" and a token's quoted ability are `Static`; everything a resolution or
a replacement did is `Resolution`, including the lose-all-abilities rider
that lasts while its source stays on the battlefield. For a `Static` effect
`controller` is projection output like `GameObject::controller`: the refresh
writes the source's controller into it, and into every
`ReplacementEntry::controller` (all of them are statics), so each of the
twenty-odd readers keeps asking one field. Only a source on the battlefield
is followed; one that has left keeps its last controller there until the
next sync drops what it registered, which is its last-known information.

The refresh therefore walks the board until a walk moves no controller.
Each walk projects one object at a time. A creature that changes hands
must get its new controller's anthem even if the anthem was projected
first. Each walk starts by pointing
every static at its source's controller; the walk that moves nothing read
exactly the controllers it wrote. That is one walk when no control changed,
two when one did, and three for a static that gives control (Control Magic)
whose source changed hands (CR 613.8a). The bound, control effects plus two,
only stops a dependency loop. Summoning sickness restarts once per
permanent whose controller ended the refresh different from how it began it.

## Phasing: the battlefield the rules see (CR 702.26b)
A phased-out permanent is treated as though it does not exist, except by
rules and effects that mention phased-out permanents.
`GameState::battlefield_seen` is that battlefield (`battlefield_view`
collects it). A raw `zones.list(ZoneLocation::Battlefield)` walk also yields
phased-out permanents, and `eval::matches` never reads `PHASED_OUT`. A count
over a raw walk therefore saw a phased-out Swamp: checklands and fastlands
asked `controls_count` exactly that way.

Every such `.list` walk says why it may see phased-out permanents, in a
`// phasing:` comment within three lines above it (for example, the untap
step phases them in). Otherwise it is listed in `phasing_tests::UNAUDITED`.
Walks over every object (hashing, the projection refresh, cleanup) are not
battlefield queries and are not counted. The table must
match exactly: auditing a walk lowers its row, and a new unexplained walk
fails the test. For example, "destroy all
creatures" (`Effect::DestroyAll`), mass bounce, counts and conditions,
control rotation, a Saga's counters and its sacrifice, day and night, the
untap step, and the rest now walk `battlefield_seen`.

What a phased-out permanent has does nothing either. The offer
(`compute_legal`) and the trigger scan (`trigger::collect`) walk
`battlefield_seen`, so none of its abilities is offered, a mana ability
included, and none of its triggered abilities triggers. Its static effects
are parked: `EffectTable::follow_phasing`, first in `sync_static_effects`,
moves them out of the table every reader sees and puts them back, same id,
same timestamp, same place in registration order, once it has phased in.
Phasing in is not entering (CR 702.26d), and some statics are registered
only once (a copy's own, a token's), so they are kept rather than rebuilt.
Its replacement rules are dropped by `sync_replacement_rules` and scanned
back from its abilities when it phases in. Effects a resolution made are
not parked. The leave probe (`docs/cards/verification-hooks.md` §"L4: the
leave probe") checks all of this per card.

The untap step syncs the table itself, right after it phases permanents in
and out and before the active player untaps (CR 502.1, then 502.3): the
progress loop's next pass would come after the untap. So a Sleep Paralysis
that phased in with its creature keeps it tapped in that very step, and a
permanent with phasing that phased out no longer holds anything tapped. An
untap step in which nothing phased does not sync. For old recordings see
[phasing and untapping](../history/2026-11-12-engine-records.md#phasing-and-untapping).

**Phasing out and in** is `GameState::phase_out` and `phase_in`
(`phasing.rs`), which `Effect::PhaseOut` and the untap step share.
`Effect::PhaseOut` phases out every target it has (Clever Concealment's
"any number"), or its source. The Auras, Equipment and Fortifications
attached to a permanent phasing out go with it, transitively, and carry
`Status::PHASED_OUT_INDIRECTLY` beside `PHASED_OUT` (CR 702.26g); one also
named directly phases out only indirectly (CR 702.26h). The set is read
before any status changes. The untap step phases in what the active player
controlled as it phased out (CR 502.1) and was not phased out indirectly;
`phase_in` brings along what phased out indirectly with it. Neither touches
`attached_to` (CR 702.26d, 702.26j): a directly phased-out Aura whose
creature has gone phases in attached to nothing there, and the attachment
state-based actions deal with it (CR 702.26i, 704.5m). The view shows the
four statuses of CR 110.5 (`Status::public`), so a client sees an
indirectly phased-out Aura as phased out.

**A phased-out permanent is not projected.** `refresh_characteristics`
leaves it out of the objects it walks, so nothing changes it while it is
phased out (CR 702.26b): an anthem that arrives meanwhile applies to it
once it has phased in, and not before. Its controller stays the one it
phased out under, which decides the untap step it phases in at: a creature
stolen until end of turn and phased out comes back at the thief's untap
step and is then its owner's again, because the theft ended while it was
away (CR 702.26f). The one reader that must see past the freeze is a
player leaving: the effects that gave them control end (CR 800.4a), so
`GameState::release_from_the_departed`, first in
`sba::exile_what_the_departed_control`, reads layer 2 again for a
phased-out permanent whose controller has left. What they control by
default is exiled with the rest (CR 702.26n); what they had through an
effect goes back and phases in at its controller's untap step. CR 702.26n
says "the next untap step after that player's next turn would have begun",
which can be a round later; the engine keeps no such turn. Nor does it
phase in an Aura that phased out indirectly with a permanent that then left
the game with its owner (CR 702.26k): the rules say nothing of it, and it
stays phased out. Both helpers invalidate the projection. One consequence is
seen only in the view: a permanent that phased out under an anthem that has
since left still shows the anthem's +1/+1 until it phases in, which is when
the rules look at it again.

A continuous effect from a resolution leaves a phased-out permanent out of
its set, "the permanent specifically" included (CR 702.26e): `bound_now`
walks `battlefield_seen`, and `this_to_affect` names nothing phased out, so
a set fixed while the permanent was away (CR 611.2c) stays without it after
it phases in. Targeting already read `battlefield_view`.

**"For as long as" (CR 702.26f), one duration of it.** An effect with a
"for as long as" duration that tracks a permanent ends when that permanent
phases out, "because they can no longer see it". One such duration has a
name: `Duration::WhileYouControlSource` (Extraction Specialist's "for as
long as you control this creature"). A phased-out source is one nobody
controls (CR 702.26b), so `end_control_durations` ends the effect at the
next pass as it would for a stolen source, and it does not begin again as
the source phases in. An effect that would begin while its source is phased
out ends at the same pass (CR 611.2b); nothing sees it in between.

**Not yet: the other "for as long as".** The table cannot tell the rest.
On a resolution's effect `Duration::WhileSourceOnBattlefield` means
two things. Tishana's Tidebinder's "loses all abilities for as long as this
creature remains on the battlefield" tracks the Tidebinder and should end
when it phases out. Urza's Saga "gains '{T}: Add {C}.'" has no duration at
all: it lasts as long as the Saga is the object it is (CR 400.7), and
phasing is not a zone change (CR 702.26d), so it should come back with the
Saga. Both are written the same way, neither is parked (only a static is),
and so the Tidebinder's effect outlives its phasing out. Ending it would
take:

- a duration that names what it tracks, apart from the lifetime of an
  effect on its own source: a `Duration` variant ("for as long as ~ remains
  on the battlefield") or the tracked object on `ContinuousEffect`;
- the DSL spelling for it, and the readers and cards that print "for as
  long as" moved onto it (Tidebinder's resolver writes the duration
  itself);
- in `GameState::phase_out`, removing every effect whose tracked object is
  in the set, never to come back (an effect that ended stays ended).

## Control rotation at a multiplayer table

`Effect::ControlRotation` asks the controller which adjacent living seat to
receive nonland permanents from. That neighbour identifies the printed
left/right choice; `Pending::ChoosePlayer` carries exactly the two neighbours.
In a duel both directions coincide and no question is needed. The resolver
records all old controllers before changing any, leaves the source and lands
alone, and skips eliminated seats. The house-AI multiplayer soak exposed the
old `1 - controller` calculation, which overflowed as soon as seat 2 owned a
nonland. The four-seat regression exercises both directions and failed with
that original calculation restored.
