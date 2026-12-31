# Replacing an event

[Documentation](../README.md) › [Rules engine](../engine-internals.md)

**What this is.** How to change an event before it happens. **Normative.**
**For** anyone implementing a replacement effect or a choice it requires.

**In short.** Keep the proposed event until the affected player has made
the required choices. Recheck what applies after each change. Only the
event that actually happens can cause [triggers](triggers.md).
[Damage](damage.md) has its own procedure.

### A replacement that has to ask (CR 903.9b)
`GameState::move_object` is the one funnel every zone change goes through,
and it is synchronous: it cannot stop and ask a player anything. CR 903.9b
needs exactly that — "if a commander would be put into its owner's hand or
library, its owner **may** put it into the command zone instead" — so the
question is asked *before* the operation that would move it, and the answer
waits in `GameState::commander_redirect` for the funnel to spend.

The order is what makes it a replacement rather than a correction. Asking
afterwards and moving the card a second time ends in the same zone and is a
different game: "shuffle target creature into its owner's library, then that
player draws a card" draws from a library the commander is in, a hand size is
briefly wrong, and anything watching for a card entering a hand has already
fired. So `resolve::ask_commander_replace` suspends the resolution *at the
same program counter* with nothing yet mutated, collects one answer per
commander (the rule "may apply more than once to the same event", which a
mass bounce is), and the last answer re-enters the operation, which then runs
once with every answer in hand. Any effect that calls it must ask before its
first mutation, or the re-run does that mutation twice.

`resolve::dig` follows that protocol for both private `LookAtTopFind` and
public `RevealTopFind`. Its `RestDestination` keeps the private effects'
bottom-of-library ordering separate from a public effect's graveyard, exile
or other printed destination. `finish_with_destination` resolves every
selected `Find`, plans both the selected and unselected moves, and only then
asks the commander questions; no card from either group moves before the last
answer. A public top reveal is journalled before the choice and is not repeated
when a selection resumes. No match finishes the remainder immediately rather
than publishing an empty choice. Graveyard and exile moves ask nothing here:
CR 903.9a's question is the later state-based action, not this replacement.
The direct public/private resolver tests and Malevolent Rumble's two-commander
card test pin those boundaries.

From rules revision 1 (`HouseRules::rules_revision`) it also reaches the
moves that happen inside a choice already answered: the selection is kept
and the owners are asked before the continuation moves anything
(`answers::ask_commander_for_selection`, `resume::commander_first`, the
`AwaitingOp::SelectedCommander` protocol above), for a search that finds a
commander for the hand, the hand-to-library put-backs (`PutBackOnTop`,
`BottomFromHand`, `HandToBottom`, Sylvan Library's `PayOrPutBack`), a look
at the library that keeps one (`KeepThenBottom`), a milled card taken back
(`TakeMilled`), a wish from exile (`WishToHand`) and `OnePerType`. A draw is
asked a card at a time in the draw queue (`DrawReplacement::Commander`,
below). Below the revision none of them asks, and every record from before
it replays as it was (`COMPAT(rules_revision 1)`).

A cost is paid outside a resolution, so from rules revision 1 the thing
that pays it asks first, once the price is known to be payable and before
anything is paid: an activation (`CostPart::ReturnSelfToHand`,
`ReturnToHand`, ninjutsu's `ReturnUnblockedAttacker`) through
`PlanKind::ActivationCommander`, a cast (an additional or alternative
cost's return, beam me up, sneak) through `WizardStage::CommanderCost`, and
an attack declaration's return cost (Floodtide Serpent) through its own
attack-cost question. A cost a resolution asks for ("… unless you
return …", Biblioplex Kraken's "you may return", the counted ones:
`AwaitingOp::PlayerMayPayCost`, `PlayerMayPayChosenCost`,
`PlayerMayPayCountedCost`) asks through `resume::commander_first` like the
other choices already made. `GameState::commander_to_ask_home` names the
commander, the owner's answer waits in `commander_redirect` for the cost's
move, and a payment that is reversed takes it back
(`Engine::drop_cost_commander_answers`). The owner asked may be another
seat; one who leaves the game meanwhile takes the commander with them, and
the payer's activation, cast or attack goes on without the question. The
bounce land's per-player chain (`AwaitingOp::ReturnChosen`) asks once every
player has chosen, re-entering the last answer as it came, and
`ReturnChosenLinked` asks about the cards it sends back from exile before
the picked one moves. And no answer outlives the resolution that asked
it: `Engine::finish_resolution` takes back whatever a refused payment left
(a mana ability's resolution excepted, which can come in the middle of an
activation's payment).

From rules revision 4, when one cost or one resolution returns several
commanders (Gush returning two "Islands", an overloaded Cyclonic Rift),
their owners answer in APNAP order (CR 101.4, 616.1;
`commander_to_ask_home`, `answers::ask_commander_replace`). Below revision
4 they answered in the order the permanents were chosen or moved. Neither a cost nor a resolution
(`answers::ask_commander_replace`) asks about a permanent that an exile
replacement already sends to exile (`GameState::exile_replaces_departure`):
the replacement wins in either order (CR 616.1f, 614.5), the commander is
exiled, and CR 903.9a's state-based question follows. Below revision 4 the
owner was asked, and a yes sent the commander to the command zone past the
exile (`COMPAT(rules_revision 3)`). From revision 4, when a cast is reversed
after a player left the game meanwhile, `Engine::rewind_cast` still puts the
game back as the cast began (mana made in its window included) and then
has the players who left leave again. An owner who concedes while asked
about another player's return cost therefore stays out of the game. Below
revision 4 the rewind took the concession back with the cast. A commander
owner asked during another player's cast is not given the caster's
announcement as decision context (`Engine::decision_context`), because the
card may still be in the caster's hand. `commander_tests::return_costs`
plays these rules with Gush, Unsummon and Cyclonic Rift.

What it does **not** reach: a card Sylvan Library sends back because the
life total cannot cover it. Its question's minimum already makes the player
name every such card, so the branch is a safety net no game should reach,
and it fails safe: no entry in `commander_redirect` means the printed move
stands and no question is asked.

### A draw that waits to be asked (CR 121.2, 614.11a)
Island Sanctuary replaces "a card" its controller "would draw during
[their] draw step", which is not only the turn-based draw (CR 504.1): a
Howling Mine's additional card, an Ancestral Recall cast in that step and a
Lich's draws for a gain there are draws too, and each card of "draw three
cards" is a draw of its own (CR 121.2). `GameState::draw_cards` cannot ask,
so it does not make such a draw: it puts `(player, n)` on
`GameState::draws_to_offer`, and every draw behind one already waiting goes
there as well, so the order the instructions gave holds (CR 121.2c). The
queue is hashed by `snapshot_hash`; `loop_signature` leaves it out because
it is empty whenever priority is granted.

Two drainers ask about it, card by card, through one pair of functions
(`state/draw_offer.rs`: `next_draw_offer`, `draw_offer_answered`):

- **A resolution**, at the top of each turn of `resolve::run`'s loop and
  before it completes, asks about the first waiting draw before the next
  instruction runs (CR 614.11a), suspending on `AwaitingOp::SkipDraw`. The
  instruction that drew has already run, so the answer advances nothing. A
  mana ability does not ask; nor does an instruction whose own question is
  out, which keeps its question and has the draw asked after it.
- **The machine** asks about the turn-based draw (`offer_queued_draw`, called
  by the draw step) and, at the top of `run_machine`, about anything queued
  where no resolution could ask, with `PlanKind::SkipDraw`.

Either way the question is the Sanctuary's own `YesNo { MayDo }` keyed by its
printed ability, so a standing answer covers every draw. Yes skips one card
and makes the restriction (once: a second skip before the controller's next
turn adds nothing); no leaves the card to the controller's next Sanctuary
not yet asked about it (CR 614.5) and draws it when none is left. The skip
is offered with an empty library too (CR 614.11), and nobody draws for a
player who has left (CR 800.4a: what they own has left with them).

#### Tokens that wait to be offered (CR 614.1a)
`GameState::owed_tokens` is the same queue for tokens that no instruction
creates (the rider of an exiled creature, a draw replaced by a token) while a
permanent makes the offer of `ReplacementRule::MayCreateTokensInstead`
(`resolve/token_offer.rs`): `create_or_owe` puts them there, and `settle_owed`
creates them in order with the offer, from a resolution before its next
instruction (`AwaitingOp::TokenOffer`) and from the machine with
`PlanKind::OwedTokens`. Hashed when it is not empty; what is owed to a player
who has left is dropped.

#### Every replacement of a draw (K12: dredge, Chains, Lamp)
The same queue carries every replacement of a draw, card by card:
Island Sanctuary's skip, dredge from the drawing player's graveyard
(`ReplacementRule::Dredge(n)`, CR 702.52a-b, read off the printed rules of
the cards there, never registered from the battlefield), Chains of
Mephistopheles (`ReplacementRule::DiscardInsteadOfLaterDraws`, every
player's draws but the first of a draw step,
`GameState::next_draw_is_first_in_draw_step`), and the next-draw effects of
Ring of Ma'rûf (`Modifier::NextDrawWish`) and Aladdin's Lamp
(`Modifier::NextDrawFromTop { count }`, made by `Effect::NextDrawLooksAtTop`).
`GameState::draw_may_be_replaced` decides whether a draw waits.

What the front draw has been through is `GameState::draw_front`
(`FrontDraw`: Sanctuaries and dredge declined, Chains already applied to it,
the cards a Lamp is looking at), hashed, and reset when the card is done
(`take_front_draw`). One step at a time (`front_draw_step`):

1. A Sanctuary not declined: `YesNo { MayDo }` as before.
2. Dredge cards on offer and nothing mandatory: `ChooseCards { prompt:
   Dredge, min: 0, max: 1 }` over those cards; none is the plain draw.
3. More than one way on (dredge beside a mandatory one, or two mandatory
   ones whose order matters): `ChooseCards { prompt: DrawReplacement, min:
   1, max: 1 }` over their sources, dredge cards first (CR 616.1, 616.1e).
   Replacements that do the same thing (two Chains of one controller, two
   Rings, two Lamps of one X) are interchangeable and are not asked about.
4. One mandatory replacement: applied. Chains with an empty hand mill one
   and replace the draw (the card's ruling); with one card it is discarded;
   with more, `ChooseCards { prompt: Discard, min: 1, max: 1 }` over the
   hand. A Lamp looks at the top `count` and, with two or more, asks
   `ChooseCards { prompt: PutOnBottom, min = max = len - 1 }`; the rest go
   to the bottom in a random order. A Ring asks its `Wish`.
5. From rules revision 1, when the surviving draw would move the drawer's
   own commander from the top of their library into their hand, the owner
   is asked whether it goes to the command zone instead (CR 903.9b,
   `DrawReplacement::Commander`); the view shows them, and only them, the
   card. Yes replaces that one draw, so no card is drawn for it and the
   next draw is still the turn's first; no draws it. A draw any card of
   which could be the commander goes a card at a time
   (`GameState::commander_in_draw_prefix`).
6. Nothing: the card is drawn (a whole multiple draw at once when no
   replacement has begun on it and no Chains could treat its cards
   differently).

Chains and Lamp leave a draw behind, which every replacement not yet applied
to it may modify (CR 614.5, 616.1f, 616.2): the optional ones are asked
again about it, so declining a dredge and then meeting the Chains still lets
the player dredge the card the Chains just made them discard. Both drainers
answer through `draw_offer_answered` (yes or no) and `draw_choice_answered`
(cards); `AwaitingOp::SkipDraw` and `PlanKind::SkipDraw` carry only the
question.

An instruction that does something to "the card drawn" and whose draw had to
wait keeps its place (`Resolution::draw_watch`, as a loot keeps
`Resolution::loot`) and runs again once the draw is settled, acting only on
a card drawn plainly: `GameState::draws_replaced` counts the draws a
replacement modified (CR 614.11b). Sindbad is the one such instruction.

Not modelled: a Chains discard is not offered to Library of Leng or
Nephalia Academy (those replacements are asked only by an effect's discard
inside a resolution, `resolve/discard.rs`), and
two Lamp effects of one Lamp in one turn are applied oldest first rather
than in the player's order.

### Complete replacements of a life gain (CR 119.10, 614.5, 616.1)

`GameState::change_life` sends every positive change through
`state/life_gain.rs`. `Modifier::LifeGainDrawsInstead` (Lich) turns the whole
gain into that many draws; `Modifier::LifeGainNoLifeInstead` (Sulfuric Vortex)
turns it into nothing. Neither leaves a `LifeChanged` event or adds to
`life_gained_amount`. Several replacements with the same outcome apply only
once, without a redundant question (CR 614.5). When both outcomes apply, the
affected player chooses one source through `ChooseCards {
LifeGainReplacement, min: 1, max: 1 }`; after either complete replacement
there is no life gain left for the other (CR 616.1, 616.1e-f).

A contested gain and every later gain wait in `GameState::life_gains_to_offer`
as `PendingLifeGain { player, amount, cause }`. A resolution drains that queue
before its next instruction (`AwaitingOp::LifeGainReplacement`); the machine
drains gains queued outside one through `PlanKind::LifeGainReplacement`.
Lich's draws use the ordinary replacement-aware `draw_cards` path, so those
draws and their own choices finish before the next waiting life gain (CR
616.2). A replacement that disappears while queued no longer applies, and a
player who cannot gain life cannot receive either replacement (CR 119.7).
Damage-floor calculations likewise count no replaced gain as additional loss
allowance. The queue is included in snapshot hashes, fingerprints and loop
progress, and an active replacement continuation forbids forks.

The shared object-choice protocol names public sources, not internal
`EffectId`s. A pool lint therefore rejects different kinds of complete
life-gain replacement on the same card, including granted modifiers; the
runtime also rejects an ambiguous hand-built state instead of silently using
registration order. Separate sources such as Lich and Sulfuric Vortex remain
fully selectable. If a future card needs two such kinds on one permanent, the
choice must gain effect identity rather than reusing one indistinguishable
source answer.

### A discard asked about before it is made (Library of Leng)
"If an effect causes you to discard a card, discard it, but you may put it
on top of your library instead of into your graveyard." It replaces where a
discarded card goes and nothing else: the card is still discarded (CR
701.9a, `GameEvent::Discarded` is journalled), and one put into the library
is not revealed, so its characteristics are undefined to whatever reads the
discard (CR 701.9c) and the log names it to its discarder only.

The question comes before anything moves, as CR 903.9b's does
(`resolve/discard.rs`, modelled on `ask_commander_replace`): a card that
reached the graveyard and was then put back would be a different game. Every
door an effect's discard goes through names its cards first —
`DiscardRandom` (after the random draw, which is never repeated),
`DiscardHand`, Balance's hands (`equalize`), and the two choices whose
answers discard, `DiscardChain` (`DiscardForPlayers`, `RevealHandDiscard`)
and `DiscardThenDraw`. Each discarding player who controls a Library of
Leng is asked one `Pending::Arrange` (`ArrangePrompt::DiscardToLibrary`):
a graveyard pile first, so the answer with no preference is the discard as
printed, and a library pile in any order. The answers wait in
`GameState::discard_answers`, and `GameState::discard_card`, the effect
discards' one door, spends them, placing the library pile as it was listed
(`discards_on_top`). What runs after the answer is `DiscardThen::Cards` (the
named cards, then the next instruction) or `DiscardThen::Choice` (the choice
answered again with the same cards; its second visit finds them answered).
A cost's discard and the cleanup step's (CR 514.1) are no effect's and are
never asked.

### The replacements that multiply, and their three doors
Doubling Season and its kin do not rewrite an event; they multiply what an
effect produces (CR 614.16 for tokens, CR 614.16 for counters), so they live
in `engine/replacement.rs` and are read at the moment of production rather
than in the propose/apply funnel above. There are three doors and every
producing effect goes through one of them:
`replacement::put_counters`, `resolve::tokens::create_tokens` and
`resolve::tokens::create_token_copies`.

Doors, not helpers, because the bug is always the same one: a counter or a
token placed beside the rule is invisible to it, and nothing says so until
someone plays the pair. Thirteen call sites are behind the three doors
today — nine creating tokens, four placing counters — and every one of them
was outside until the commit that put it there: `AddCounterFilter` ("put a
+1/+1 counter on each other Ally you control", the shape most of the pool
writes), a planeswalker's starting loyalty, the three token-copy branches,
the two effects that hand tokens to *someone else*, and the sized token an
exiled card leaves behind.

The direction each rule reads is the part that is easy to get backwards, and
the two read opposite ways. The token rule filters the **affected
controller**: "if one or more tokens would be created under *your* control"
says nothing about whose spell is creating them, so Crib Swap's Shapeshifter
is doubled by the Doubling Season of the player whose creature was exiled,
never by the caster's. The counter rule filters the **object receiving
them**: "a permanent you control" is about the permanent, so an opponent's
spell putting a counter on my creature is doubled by mine.

A rule lasts as long as its source is on the battlefield, and within a
resolution that is decided per instruction: `resolve::run` calls
`replacement::expire_departed_rules` before each instruction and after the
last, never inside one. "Destroy target permanent. Its controller creates a
token" with the Doubling Season as the target makes one token, and a
rule whose source goes first in a simultaneous event still applies to the
rest of that event by last-known information (the Dauthi Voidwalker in a
Toxic Deluge).

`Amass` is the one deliberate hole and is documented at its call site: two
Armies would need a choice of which one takes the counters, and amass has
nowhere to ask it.

### Regeneration, the replacement that is not in the funnel

A regeneration shield (CR 701.19a) is a replacement effect and is read
nowhere near the propose/apply funnel above, because the event it replaces is
not proposed at all: destruction is reached from four places — the
lethal-damage state-based action in `sba.rs`, and the three resolving
effects in `resolve/` — and the one thing they share is `sba::destroy`. So the
shield is a count on the object (`Object::regeneration_shields`) and
`sba::destroy` is where it is spent — the creature is tapped through
`GameState::set_tapped`, its marked damage and its deathtouch flag are
cleared, and it is removed from combat. `sba::destroy_no_regen` is the same
door with the shield skipped (CR 701.19c).

Ordinary destruction also checks the turn's exact-object regeneration
prohibitions and active `Modifier::CantBeRegenerated` rule effects before
offering or spending a shield. A continuous prohibition reads its filter at
destruction: `Filter::DealtDamageBySourceThisTurn` names the exact current
recipients that source actually damaged this turn, so removing the static
source removes its prohibition. `Effect::DamagedThisWayCantBeRegenerated`
instead records the creature recipients of positive damage dealt by this
resolution's source after prevention and redirection. That prohibition lasts
through the turn independently of the source and does not follow a recipient
through a zone change. Neither form consumes a shield it disallows.

Three things about it are easy to get backwards:

- **The shield answers destruction and nothing else.** Zero toughness
  (CR 704.5f), a planeswalker at no loyalty (704.5i), the legend rule
  (704.5j) and a sacrifice do not destroy, so they go through
  `put_into_graveyard` and a shield does not see them. `sba::destroy` is the
  *only* door that reads it, which is what keeps that true without a rule
  per case.
- **It is a count and not a flag**, because two activations in one turn are
  two shields and the second has to survive the first destruction.
- **It is cleared in the same two places `deathtouched` is** — the cleanup
  step (CR 514.2, so "this turn" means what it says) and leaving the
  battlefield — and it is in both `hash_object` and
  `hash_object_situation`, because a board with a shield up is not the same
  position as the board without one and loop detection would otherwise call
  them equal.
