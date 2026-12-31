# Permission to cast and ways to pay

[Documentation](../README.md) › [Rules engine](../engine-internals.md)

**What this is.** How a card outside the usual casting window reaches
the stack and how the engine checks the price. **Normative.** **For**
authors of cast permissions and payment choices.

**In short.** Tie permission to the correct incarnation of the card.
An offer must count only mana sources available in the payment window.
Use the same price when offering a spell and when collecting payment.

### Miracle is revealed as it is drawn (CR 702.94a, rules revision 1)

Miracle is a static ability that lets a player reveal a card as they draw
it, if it is the first card they drew this turn, and a triggered ability
that lets them cast it for its miracle cost when they do. From rules
revision 1 the engine plays it that way (report 01a2357a: an opponent's
Metamorphosis Fanatic, drawn by a Timetwister, was cast for its miracle
cost several spells later, when the stack was first empty):

- **The draw.** `GameState::draw_cards` sends a draw whose next card could
  be a miracle (`next_draw_may_reveal_miracle`: the drawer's first draw this
  turn, and a printed or granted miracle on top) through `draws_to_offer`,
  so it is made card by card. `draw_now` writes the first card drawn this
  turn into `miracle_draws` with the exact hand incarnation and the miracle
  cost it has then. `next_draw_offer` asks
  `DrawReplacement::MiracleReveal` before anything else, which is
  `YesNoPrompt::RevealForMiracle`, so the answer comes before the
  instruction's next card is drawn. During an announcement (a cast or an
  activation in progress, CR 121.8) a yes is kept in the queue and acted on
  when the announcement is done (`Engine::defer_miracle_reveal`).
- **The reveal.** A yes records the card in `miracle_reveals` (the card,
  the captured cost, and whether it is still revealed) and pushes a
  synthetic trigger, `Effect::MiracleTrigger`, onto `GameState::reflexive`.
  A resolution's `finish_resolution` drains it with the resolution's own
  reflexive triggers, and outside one `queue_new_triggers` takes it
  (`collect_queued_miracles`). On the stack it carries
  `Rider::MiracleTrigger`, and the gamehost names it by the card's
  `AbilityRef::MIRACLE`. The card stays revealed (`hand_card_revealed`)
  until that trigger leaves the stack, by resolving or being countered, or
  the card leaves the hand.
- **The cast.** Resolving, the trigger asks `YesNoPrompt::Miracle`
  (`AwaitingOp::Miracle`) only for the hand incarnation it revealed, and
  only when the spell could choose its targets. Yes starts the cast wizard
  with the captured cost as a nested cast (`answer_miracle_cast`, the
  `effect_plays` continuation), so the trigger is still on the stack while
  the spell's targets are chosen and its cost paid (CR 608.2g). The cast
  moves the card off the hand, which ends the reveal; a cast reversed leaves
  it revealed until the trigger is done. A reveal whose card is no longer
  in a hand as that incarnation is dropped whenever a miracle trigger leaves
  the stack (also a departed player's, which a state-based action removes),
  so `miracle_reveals` empties and a fork is not refused for it for good.

Below revision 1 none of this happens: `draw_now` writes the card into
`pending_miracle`, and `offer_miracle` asks `YesNoPrompt::Miracle` at the
next priority round that ends on an empty stack (`PlanKind::Miracle`), as
every record from before the revision was played. Each such branch is marked
`COMPAT(rules_revision 1):`. The new fields are hashed only when they are not
empty, so a game below the revision keeps every hash it recorded
(`gamehost/tests/miracle_records.rs` replays revision-0 miracle games
captured before the change).

### Miracle can make its mana after the cast choices

Accepting Miracle no longer requires floating mana. After X and targets,
`cast_or_make_miracle_mana` opens a mana-only payment window when the pool
cannot pay and a mana source is available. `PaymentContinuation::Miracle`
holds the completed wizard outside both the active wizard and resolution
slots, so a mana ability can ask a color or cost question safely. The public
debt is the complete chosen cost, including X. Passing attempts that cast
once; an insufficient payment keeps the card in hand, clears announced X,
and spends no part of the spell's cost. Its answers are included in the replay
snapshot. The engine tests exercise an X spell with two targets and a Lotus
Petal color question; `gamehost/tests/ai_miracle.rs` verifies the AI's actual
Temporal Mastery payment and extra turn through the projected debt.

A window that closes without its cast (a miracle declined after a tap, or
paid short; a `PaymentContinuation::Cast` likewise) gives back what was made
in it: the play was never completed, and CR 734.1 lets its player reverse the
mana abilities activated while making it. The window holds a `WindowStart`
(the journal's length, the payer's pool, the generated-mana obligations and
the trigger queue's length when it opened), and `Engine::give_back_window`
untaps every permanent tapped as a cost since then, puts the pool and the
obligations back, and drops the triggers the taps queued. The journal is not
cut back, because each tap was its own `apply` and a host has read past it:
the untaps are journalled as `ObjectUntapped { cause: Cost }`, which nothing
triggers on. A window in which anything but a tap and its mana happened (a
sacrificed Lotus Petal, life paid, a library touched) is left as it stands,
which 734.1's "may" allows. A cast started from a `Cast` window carries its
start into the window its wizard opens for the rest
(`CastWizard::window_start`), so both are given back together
(`combo_tests::miracle`, `conduit_of_worlds_paid_short_gives_back_the_forest_tapped_for_it`).

### "Can this seat make mana?" is asked of the window's list

Whether a payment window would have anything in it is
`LegalActions::has_mana_source` of the finished offer narrowed as a window
narrows it (`narrow_to_mana`): there `abilities` holds mana abilities
alone. Of any other list it answers a different question, because an
entry in `abilities` can be an activation that produces no mana.

- `settle_granted_offers` checks unpaid granted actions at the end of
  `compute_legal`. It narrows the finished offer and excludes the unpaid
  grants themselves. A grant cannot vouch for itself.
- A linked or immediate free play, a transformed back face and a cast
  required by an effect use `free_cast_makes_mana`. This asks
  `can_make_mana_for_cast`. Tapping a Prodigal Sorcerer cannot pay a cost.

See `engine/granted_offer_tests.rs` and the free-cast test in
`engine/granted_tests.rs`. The [older offers](../history/2026-11-12-engine-records.md#mana-offers)
matter when comparing recorded decisions.

### Madness is a discard replacement, a trigger and an ordinary cast (CR 702.35)

`FaceDef::madness` holds the complete alternative `Cost`, not merely its mana.
`GameState::discard_card` is the shared door for an effect, a chosen, random or
self discard paid as a cost, and the cleanup step's turn-based discard. It
records exactly one `Discarded` event for the hand incarnation, replaces the
graveyard destination with exile and writes `MadnessExiled` with that exact
object version. Only a real graveyard successor enters
`per_turn.discarded_to_graveyard`: neither the exile nor the later fallback is
a second discard into the graveyard.

`trigger::discarded` turns that event into a normal, counterable triggered
ability carrying `Effect::Madness`; it is not a direct free cast from the
journal. Resolving it asks `YesNoPrompt::Madness`. Accepting enters the
ordinary cast wizard with `CastWizard::alternative_cost = Madness`, separately
from its mode or modes. The shared `cast_wizard::madness` preflight enumerates
legal modes and targets, checks every non-mana part and prices increases and
reductions against the alternative mana cost. X, targets, additional costs and
the mana-producing payment window therefore behave as they do on other casts
(CR 601.2b, 601.2f–h, 702.35b). A cast with no legal target or an impossible
non-mana payment is not offered. Waiving the printed mana cost does not waive
an external tax or additional cost.

Declining, or cancelling an accepted cast, invokes
`GameState::madness_to_graveyard` only for the still-exiled object version the
trigger named (CR 400.7, 702.35a). Countering the trigger leaves the card in
exile; countering the resulting spell uses the ordinary spell-countering
rules and puts it into the graveyard. A copied trigger gets its own decision,
but only one copy can find and cast the exiled incarnation. Player departure
cancels the pending question and payment without manufacturing a cast
(CR 800.4). `engine/madness_tests.rs` plays these boundaries, including effect,
cost, self-cost and cleanup discards; Basking Rootwalla's canonical test plays
its `{0}` cost during an opponent's turn, and `gamehost/tests/ai_madness.rs`
walks the actual public view and house answer.

### Improvise and its grant

Improvise (CR 702.126a) shares convoke's tap question
(`TargetPrompt::Convoke`): `casting::tap_to_pay_sources` is creatures for a
convoke face, artifacts for a face with improvise or while
`per_turn.improvise_next_spell` is set for the caster (Archway of
Innovation), each permanent once. The grant is spent in
`cast_wizard/commit.rs` by the player's next cast, whatever it tapped.

### Convoke pays coloured mana

A creature tapped for convoke pays one generic mana **or one coloured mana
of one of its colours** (CR 702.51a); an artifact tapped for improvise pays
generic mana only (CR 702.126a). `ManaCost::convoked_colored` takes the
colours each tap pays with (`casting::tap_colors`) and removes the coloured
symbols they can pay, as many as can be (a maximum matching, so a white-and-
blue creature is kept for the `{U}` a white one cannot pay); a tap that paid
no colour pays generic mana, which comes off the count the caller has left.
`{W}`, hybrid, Phyrexian and `{2/W}` symbols take their colour's tap; `{C}`,
snow and X take none. One function for the four readers that must agree:
the offer's probes (`casting::keyword_priced`, used by `can_cast` and
`cast_options`), the tap question's bound (the coloured symbols the sources
can pay plus the generic delve has left), the payment (`pay_and_cast`) and
the payment window's owed cost (`Engine::wizard_paid`).
The free-cast and escape probes
(`free_face_affordable`, `free_cost_affordable`, escape) still count the taps
as generic, which can only leave a legal cast unoffered, never offer one the
payment refuses.

## Mana spending permissions

`ManaSpending` in core is a directed permission matrix over actual mana types
and the requirements they may pay. Its default is exact matching. Sunglasses
of Urza adds white-to-red for the source's current controller; Mycosynth Lattice
allows every actual type to pay colored requirements. Neither changes the
original mana, its snow provenance, the cost, or the payment record's colors.
Compatible permissions compose under CR 609.4a.

`casting::mana_spending(state, player)` reads live synchronized effects.
Affordability and payment use those same permissions, including restricted
mana and its spend riders. Gamehost exposes the matrix in `ManaPoolView` so
automatic plans can choose Plains for a red requirement while respecting white
requirements elsewhere in that cost. The player-facing pool still contains
white mana; this is a payment permission, not a conversion ability.

### Timed permissions for exiled cards

`GameState::play_permissions` records the benefiting player and the exact card
incarnation. It lives outside `PerTurn`: Nivix lasts until that player's next
turn begins; Cori Mountain Monastery lasts through that turn's cleanup. Actual
turn starts advance these windows after skip replacements, so skipped turns do
not consume them and extra turns do. Cleanup expires all `ThisTurn` permissions
and prunes entries whose card has changed incarnation (CR 400.7, 514.2, 614.10a).

An optional spell-type restriction is evaluated against the face being cast,
including Adventure characteristics (CR 601.3e). A cast-only permission cannot
play a land. An unrestricted play permission can offer both spell and land
faces, subject to ordinary timing and land limits. Waiving the mana cost does
not waive cost increases or additional costs. Restricted mana and spend riders
also inspect the prospective spell face during both the offer and payment;
creature-only mana cannot pay the tax on a noncreature Adventure.

## A price paid any number of times

`Effect::PayAnyNumberOfTimes` (`resolve/repeated_payment.rs`) suspends the
resolution at one ordinary payment question after another.
`ManaPaymentOutcome::Again { times, most, then }` carries how often it was
paid; the number is hashed with the question, so two payments apart are two
states. Mana abilities may be used at each question (CR 605.3a). The last
answer writes the count to `Amount::ResolutionChosenNumber` and goes on with
`then`, or with nothing where it was never paid.
