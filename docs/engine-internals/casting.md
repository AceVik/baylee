# Casting, faces and copies

[Documentation](../README.md) › [Rules engine](../engine-internals.md)

**What this is.** The **normative** choices from casting a spell to moving
it off the stack. **For** authors of alternative costs and multi-face cards.

**In short.** Check the face being cast. Carry the chosen mode and paid
costs with the spell. When several effects would move a resolved spell to
different zones, its controller may have another choice to make.

## Unusual casting

Rebound, suspend, miracle, flashback, evoke, adventures, plot, foretell,
madness, disturb decompose into: `CastPermission` (zone/cost/timing
override) + `PendingCast` (with expiry) + `DelayedTrigger` + `ExileRider`.
Keywords exist on stack objects (rebound can be granted).

**Externally imposed non-mana costs belong to the announced price.** Spell
legality and the cast wizard call `casting::additional_spell_costs` against the
same `projected_spell` used by mana pricing, then append the owned parts after
the selected face's printed and alternative costs. Activated abilities keep
the equivalent complete list in `ActivationPrice`; it is frozen before payment
and carried by mana-window and counter continuations. Offer, X bounds, object
menus, snapshot fingerprints and final payment therefore cannot silently drop
an imposed sacrifice or ask for a different price later. The spell path's
augmenting-path matcher proves that distinct objects can pay all object parts;
the payment path consumes the same ordered answers and records LKI through the
ordinary cost payer.

**Foretell is two actions with two prices** (CR 702.143a). `FaceDef::foretell`
holds only the later cast's printed mana cost. While its owner has priority on
their own turn, `engine/foretell` offers a {2} special action in
`LegalActions::foretellable`; this is not sorcery timing, so combat and a
nonempty stack do not close it. With the {2} still in the lands it is a
planning hint, `LegalActions::unpaid_foretell`, while a mana ability is on
offer (CR 605.3a): the seat taps, then foretells. The action uses no stack, exiles that hand card
face down and marks the exact incarnation with `Rider::Foretold` and the turn.
Only its owner may inspect it, and only that incarnation may be cast after that
turn for the printed foretell cost, with the card's ordinary timing. It has no
time counters and no linked host. `Amount::XIfSourceWasForetold` reads how the
resolving spell was cast, so Starnheim Unleashed also covers its ordinary cast.
The rider survives a move from exile to exile only: the cast writes it again on
the spell (CR 702.143c), and a foretold spell exiled from the stack is a new
object with no foretell permission (CR 400.7; `foretell_tests`).

The desktop plans {2} for the special action rather than the later cast cost,
offers both choices where ordinary casting is also possible, and treats an
offered or planned action as something to do for auto-pass purposes. Codegen
accepts only `K:Foretell:<complete mana cost>`; a non-mana or extended spelling
is refused instead of producing a partially translated card.

Casting a permanent card from a graveyard under a player's permission
(Muldrotha, Wrenn and Realmbreaker's emblem) has one reader,
`casting::graveyard_cast_permission`, which the offer, `can_cast_form`, the
cast wizard and the view's graveyard price all ask. Muldrotha's plays are
written down per source and version in `PerTurn::graveyard_plays`; the
emblem's are not, and it is asked first, so a cast under it leaves
Muldrotha's allowance whole.

**A back face is cast at its own timing** (CR 601.3e). Only the face that
will be up on the stack is evaluated to see whether a modal double-faced
card can be cast (CR 712.8c), and only the alternative characteristics for
an Adventure (CR 716.3a). So `casting::can_cast_form` reads the front's
timing off its projected characteristics and each castable back face's off
that face (`casting::face_timing_allows`); the card is offered when either
may be cast now, affordable and with something to point at. The wizard's
`cast_options` keeps the same split: an option that casts the front needs
the front's timing, a `Face(i)` its own, and the list is renumbered after.
Vantress Visions is an instant on the back of an enchantment; read with the
front's timing it could only be cast on an empty stack, which for a spell
that targets an ability on the stack is never.

**A lock by name is a narrowing of the offer** (Pithing Needle, CR 602.5).
`Engine::compute_legal` builds `LegalActions` from every door an activation
comes through, printed, loyalty, granted and a card's in hand, and `apply`
refuses an activation the offer does not hold; so the lock is one pass over
the finished `legal.abilities` (`narrow_under_chosen_names`), beside split
second's, and not a guard in each door. The names are read from the
`Modifier::ChosenNameCantActivate` effects in force, each through its
source's `chosen_name`, and compared as interned names (`Names::find`): a
name no object of the game has carried was never interned and locks nothing,
and a source's projected name is what is compared, so a copy answers to the
name it copies. A mana ability, a special action
(`choice::is_special_action`: `TURN_FACE_UP` and the two unlock slots) and
`PREPARED_CAST` stay.
The name is cleared as its permanent leaves the battlefield (CR 400.7).

A cast prohibition by name uses the same remembered rider but a different
lock. `EnterModifier::ChooseCardNameExcept(types)` publishes the existing
`Pending::ChooseCardName` with `excluded_types`; the ordinary name-action
validation accepts only a printed face without those types. Meddling Mage
combines that with `PlayersCantCast { who: EachPlayer, filter: NamedBySource }`.
`casting::cast_is_forbidden` checks both the offer and the direct action, so
neither player can cast the named spell while differently named spells and
land plays remain legal. A spell cast as one face has that face's
characteristics alone (CR 709.3a, 716.3a), so every lock is asked of the face
being cast: `casting::face_is_forbidden`, read beside `face_timing_allows`
by `can_cast` and `cast_options`. A forbidden front leaves a back face that
is not, and a forbidden back face is not offered. A face whose name no object
of the game has carried projects as a name nothing is called
(`Names::printed`), never as the card's front. Choosing a name invalidates
projections, and the rider participates in object versioning and the state
hash.

### Rooms

**A Room's doors are designations on the permanent** (CR 709.5c,
`GameObject::doors`, one byte: a Room bit and the two unlocked halves). They
are given where enter modifiers are (`apply_enter_modifiers`), like "enters
transformed", so the trigger scan later in the same pass sees them: cast as
a half, that door is unlocked and `GameEvent::DoorUnlocked` is journalled
(CR 709.5d, 709.5h); not cast (a setup placement, a reanimation), neither
is. The unlock itself is a special action (CR 116.2m, 709.5e) under two
reserved indices below `TURN_FACE_UP` (`choice::unlock_door`,
`choice::door_to_unlock`), offered only at sorcery timing and only once the
half's mana cost floats, as turning a permanent face up is; it uses no
stack and journals the same event (`engine/room.rs`). What a door state
means is `GameState::set_doors`: one half is that half's face (a
`switch_face`), both is the left face with both mana costs and keywords,
neither is the left face with no name, cost, colour or keyword; the rules
text is `CardDef::door_abilities`, read by `GameObject::printed_abilities`,
and `printed_face` is `None` while no door is open. `set_doors` drops the
Room's static effects and replacement rules so the next
`sync_static_effects` registers what the new doors print: that scan only
adds while a permanent stays on the battlefield, and a Room placed uncast
had been scanned as its left half first. The printed front is stashed in
`original_base`, which the move off the battlefield restores, and the doors
are cleared there (CR 400.7). Off the battlefield a Room is still its left
face: the combined characteristics of CR 709.4, which the next paragraph
gives every other split card, are not modelled for a Room, whose pinned
house games (Walk-In Closet in Weltenbaum) would move with its mana value
in hand (`docs/dev/observed-faults.md` entry 80). With both doors open the
list's printed face is the left one, so an ability of the right half has no
stack-text line in that state
(Forgotten Cellar's trigger after an unlock from the Closet shows its card,
not its sentence).

### A split card is both of its halves

Outside the stack a split card combines its halves (CR 709.4).
The pool's split cards are read off their faces
(`CardDef::is_split_spell_card`: two faces, each castable from a hand and
neither an Adventure, nothing on either but instant and sorcery; a pool lint
holds that answer against every printing's layout). Their shared base
(`GameState::card_base`, `Characteristics::of_card`) is the two mana costs
combined, so both colours and their sum for a mana value (CR 709.4b), with
each half's card types and keywords (CR 709.4c): Fire // Ice in a hand, a
library, a graveyard or exile is a blue and red instant of mana value 4,
which Force of Will may exile as a blue card. Cast as a half, the object is
that half alone on the stack (CR 709.3b): the cast's commit switches to the
half's face, the left one too (`cast_wizard/commit.rs`), and the move off the
stack gives the whole card back (`GameState::rest_as_card`). Before the cast
the card is still whole, so every probe that asks about its normal cast (a
price, a timing, a lock, what mana may pay for it) asks the left half as
the spell it will be (`casting::split_front`; `can_cast`, `cast_options`,
`spending_object`, `face_is_forbidden` and the wizard's effect and paid
casts), as a back half was always asked as itself. The object keeps one
name, the left half's (CR 709.4a gives the card two, and an object here has
one): a rule that asks a name off the stack finds the card by its left half
only. The host shows both, "Fire // Ice" (`view::split_name`). Every split
card's base is in the snapshot hash, so a record with one in any deck,
written before this, opens with another hash: the split boundary
(7c879ff33). `Engine::snapshot_hash_reading_split_cards_by_left_half` is that
build's hash of a position (its objects and the kept damage-source
incarnations read by their left half), which `convert4::split_boundary`
names such a record by, and `object::SPLIT_BY_LEFT_HALF` is that engine in
tests (`recorded_lockstep_tests`, `BAYLEE_LOCKSTEP_BEFORE=split`;
`docs/trained-ai.md`).

### Copies and extra costs

**A copy of an ability is a clone of it** (CR 707.10,
`resolve::copy_target_ability`). Every decision made for the original rides
on its object, so the copy is that object cloned under a new id, newly
timestamped, controlled by the player who copied it, with the same
`AbilityLoc` and so the same source (CR 707.10b). An ability pushed from its
definition carries no `target_req`; the copy is given one
(`object::ability_target_req`, the arm list `stack_target_req` also reads)
so `retarget::start_copy` can ask about new targets against it (CR 707.10c).
It journals no `AbilityTriggered`, and `record_new_targets` journals what it
ends up targeting, with nothing counted as already targeted. A synthetic
ability's effects live in `Engine::synthetic_fx`, out of the resolver's
reach, so the resolver names `(original, copy)` in
`GameState::synthetic_copies` and `finish_resolution` hands the copy the
original's effects; the original is below the copy on the stack, so its
entry is still there. That list is hashed, because the question about new
targets is out before the resolution that made the copy ends.

**Replicate is a count on the spell and a trigger with that many copies**
(CR 702.56a, Lose Focus). The cast wizard's `Replicate` stage, after
`Kicker` and before `Targets`, asks `Pending::ChooseNumber` with
`NumberPrompt::Replicate { cost }`, and the answer is told from an X by the
stage it arrives in. The bound (`replicate_bound`) is the largest count the
floating pool pays beside the rest of the cast, through the same
`can_pay_mana` and `spend_for` the payment in `finish_cast` uses, with the
generic mana delve, convoke or a paid waterbend could still take off counted
as paid: an upper bound, so the question never offers less than could be
paid, and a count the payment cannot cover unwinds the cast (CR 601.2h), as
an X too large does. No payment covered skips the question. The count is
added to the total (CR 601.2f), is paid even by a free cast (CR 118.9d,
`pays_mana`), and is written on the spell as `GameObject::replicated`, which
is hashed. `trigger::replicate_triggers` reads it off `SpellCast`: one
synthetic trigger whose effects are the first `n` entries of the static
`REPLICATE_COPIES`, so the count is fixed as the spell is cast. Each
`Effect::CopyThisSpell` builds the copy with `resolve::copy_spell`, the one
spell-copy constructor `CopyTargetSpell` also uses (mode, X, face, kicker,
object and player targets, CR 707.10), from the spell's last known
information once it has left the stack (CR 608.2h), and asks about new
targets with `retarget::start_copy` (CR 707.10c). A copy carries the
count, as it carries every decision made for the spell (CR 707.10), and
copies nothing further: a copy is not cast, so no `SpellCast` names it.

**Buyback and multikicker are questions on top of a way of casting** (CR
702.27a, 702.33c), not ways of casting: each adds to whichever way was chosen,
a free cast's and an alternative cost's included (CR 118.8a, 118.9d), so
neither is a `CastModeKind`. `cast_wizard/announced_costs.rs` asks them, in the
`Buyback` and `Multikicker` stages between `Kicker` and `Replicate`, after X as
the kicker is (CR 601.2b lists all of it as one announcement, and nothing
reads the order). A question is asked only when a yes could be paid: parts
through `casting::additional_payment_capacity_for`, with a `CostChoice` that
says buyback was announced, and mana either floating or still to be made.
Mana to be made counts (CR 601.2g), so a multikicker's bound is
`REPLICATE_CEILING` while a source is left, as an X's is, and a count the
window cannot reach is reversed there (CR 601.2h, 734.1). `CastWizard::buyback`
holds what comes off the printed mana, a number since the wizard rides in every
`Engine` by value, and
`wizard_total_before_reduction` adds both, so the frozen reductions of CR
601.2f reach them. Non-mana parts are paid with the mandatory ones, a random
discard last (CR 601.2h), and a buyback's `Sacrifice` does not touch the
sacrifice receipt, which is the printed additional cost's (CR 607.2i).

The ending is one branch of `finalize_spell`, which is why no other door needs
to know: `Rider::Buyback` is read there, at CR 608.2n, and a spell countered
(CR 701.6a) or with no target left (CR 608.2b) leaves by another door. A copy
carries the rider (CR 707.10) and is sent nowhere: `is_card` is false, it takes
a copy's ending (CR 704.5e). The rider goes when the object leaves the stack by
any door (CR 400.7).

### Where the spell goes

**A resolved spell's competing endings are its controller's to choose** (CR
616.1, 616.1e). Buyback (CR 702.27a), rebound (702.88a), an Adventure (715.3d)
and whatever `replacement::graveyard_destination` finds (Yawgmoth's Will,
Dauthi Voidwalker, a one-shot graveyard permission) all replace CR 608.2n's one
move, none is of the kinds CR 616.1a–d put first, and once one is applied the
card is not going to the graveyard and nothing is left for the rest (616.1f).
`Engine::spell_endings` lists them. With two or more,
`Engine::ask_spell_ending` asks the spell's controller, a
`Pending::ChooseCastMode` of `CastModeKind::SpellEnding` held by
`PlanKind::SpellEnding`, and the spell stays on the stack with its work done
until the answer calls `Engine::finish_spell`. A plan and not a suspended
resolution, because a spell with no effects reaches `finalize_spell` with no
`Resolution` at all. It is asked after `finish_resolution` has emptied
`state.reflexive`, which must be empty while a question is out. `asked` is the
controller, so a controlled player's answer is their controller's through
`controlled_actor` (CR 724.5). A concession asks again from what is left (it
expires the departed player's rules first). With one ending left, it
applies without a choice.

Chosen `SpellEnding::Exile` goes to `move_object` as a move to the graveyard,
because the move is what applies the replacement and counts its counters. An
Adventure that takes another ending turns back to its front face first (CR
715.4), and rebound then casts that creature free at its owner's next upkeep:
from rules revision 2 only if that owner says yes (CR 702.88a, "you may cast";
`YesNoPrompt::CastWithoutPaying`), below it at once.

Flashback (and what shares its rider) is not offered beside any of them: it
exiles "instead of putting it anywhere else" (CR 702.34a),
so the hand a buyback chose would be exiled too and every order ends alike. Not
asked for that reason, and known not to be exact: flashback beside Dauthi
Voidwalker exiles without the void counter, where CR 616.1e would let the
controller take either. No spell is worse off for it, and it matters only to the
player controlling them.

`GameObject::times_kicked` beside `kicked` is the count: a multikicker's, or 1
for a kicker. Both stay with the permanent the spell became (CR 400.7d), both
go when it arrives from anywhere else (`apply_enter_modifiers`, with the X), and
an `ETB` trigger takes them onto the ability on the stack with the X, so
`Effect::IfKicked` asks one object whatever is resolving.

**A back face's mana value is its front face's** (CR 202.3b). A nonmodal
double-faced card's back face has no mana cost, and up on the battlefield
(CR 712.6d) or cast transformed (CR 712.6b) its mana value is computed
from the front face's: Ravager of the Fells is a four, not a zero, and a
disturbed Benevolent Geist a two. A disturb face keeps its disturb cost in
`mana_cost`, since that is what it is cast for, so the cost is not the
answer either. `Characteristics::from_face` writes the front face's mana
value into `front_mana_value` on a back face no one may cast from hand
(the flag `xtask validate` holds against Scryfall's layout), and every
reader asks `Characteristics::mana_value()`, never `mana_cost.cmc()`. A
copy of such a face has mana value 0: `layers::copiable_values`, the one
door every copy takes its values through, writes the 0. Nothing counts
devotion yet; whatever does must not count a disturb face's `mana_cost`,
because the back face has no mana cost.
