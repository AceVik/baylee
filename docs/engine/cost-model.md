# What a cost contains

[Documentation](../README.md) › Rules engine

**What this is.** How to express a cost and follow its payment. **For** card
authors and engine developers.

**In short.** A `Cost` pairs a `ManaCost` with a list of other costs. For
example, `cost!("{1}{G}", TapSelf, SacrificeSelf)` also taps and sacrifices
the source. See [the parts](../../crates/baylee-cards-dsl/src/cost.rs) and
[how to write a card](../card-dsl.md).

The cost families are tap/untap (`TapSelf`, `UntapSelf`, `TapOther`, `TapX`, `TapN`,
`Crew`, `Saddle`), sacrifice (`SacrificeSelf`, `Sacrifice`, `SacrificeX`,
`SacrificeAll`), discard/reveal (`Discard`, `DiscardSelf`, `DiscardRandom`,
`RevealFromHand`, `RevealFromHandX`, `RevealSelfFromHand`, `Behold`,
`BeholdAndExile`), zone
movement (`ExileSelf`, `ExileFromHand`, `ExileFromGraveyard`,
`ReturnSelfToHand`, `ReturnToHand`), life (`PayLife`, `PayLifeX`,
`PayCommanderColors`), energy (`PayEnergy`, `PayEnergyX`) and counters
(`RemoveCounterSelf`, `RemoveCounterSelfX`, `PutCounterSelf`, `PutCounterOnOther`).

Activation X is one announcement shared by the mana and non-mana parts.
`ActivationX` supplies an optional lower bound or a card-defined amount.
Bounds account for fixed resource payments and repeated variable parts;
payment revalidates them. Counted-object selections are collected over as many
pages as needed and paid only after the complete selection is valid. Payment
checkpoints restore the state when a later part cannot be paid. Exhaust is
recorded only after successful payment, separately from per-turn limits.

**The order of the parts is the printed order, and it is load-bearing.**
`Engine::pay_cost` walks them left to right, and four of them — `SacrificeSelf`,
`DiscardSelf`, `ExileSelf`, `ReturnSelfToHand` — move the source out of the
zone it is being paid in. Anything after one of those is asked of an object
that is no longer there, and each fails a different quiet way: `TapSelf` taps
nothing and journals that it did, and `RemoveCounterSelf` finds no counters,
refuses, and leaves the cost half paid with the permanent already in the
graveyard. Magic prints these in one order only, so a cost written the other
way round is a transcription error rather than a card — which is why it is a
pool lint (`baylee-cards::lints::no_cost_asks_for_a_permanent_it_has_already_spent`)
and not a refusal at the moment of activation.

**A part that names an object never names the source twice.** Object-selection
parts ask the player through `cost_wizard`, and the menu they are asked
from is `cost_wizard::menu`, which is the board less the source whenever the
same cost already spends the source the same way: `TapSelf` beside
`TapOther` or `TapX`, `SacrificeSelf` beside `Sacrifice`, `SacrificeX`
or `SacrificeAll`, and the return, discard and
exile pairs likewise. Selesnya Evangel's "{1}, {T}, Tap an untapped creature
you control" is the pool's case — alone on the table it is not offered,
because its own `{T}` leaves nothing untapped to tap (CR 118.3). A different
kind of payment keeps the source on the menu: a creature that taps may still
be the creature sacrificed. And the battlefield the menu reads is the one
the rules see, so a phased-out permanent pays nothing (CR 702.26b).

**A counter paid as a cost is not multiplied.** CR 614.16 and the
counter-doubling replacements are about counters being *put* on a permanent,
and Magic prints nothing that multiplies a removal — so `RemoveCounterSelf`
goes through `replacement::remove_counters`, which takes no multiplier at all.
The counters a permanent *arrives* with are the opposite case: they are a
replacement effect (CR 614.1c), so `EnterModifier::WithCounters` goes through
`replacement::put_counters` and a Doubling Season applies. One Vivid land
under one Doubling Season enters with four charge counters and still pays one
per activation.

The two differ once more on where their number comes from. A cost is a number
the card prints; an arrival takes an `Amount`, because "this creature enters
with X +1/+1 counters on it" is the X announced as the *spell* was cast
(CR 107.3m) and the value of X for the permanent itself is 0. So Walking
Ballista's entry counters are read off the object it came down as and only
when it came down off the stack, while the counter its ping spends is one
counter under any X at all.

Four orthogonal concepts:

1. **Alternative costs** (at most one per cast, CR 601.2b): pitch
   (Force of Will), overload, evoke, miracle, flashback, conditional free
   ("{0} if you control your commander"). Conditions checked at legality.
2. **Additional costs** (any number; optional ones are cast choices):
   kicker, multikicker, buyback, spree, escalate, mandatory extras.
3. **Payment assists** (change how mana is paid, not the cost): convoke,
   delve, improvise.
4. **Total-cost pipeline** (CR 601.2f–h): base or alternative → + additional
   → + increases → − reductions → floors (Trinisphere). Applies to `{0}`
   alternative costs too.

An optional additional cost that grants flash changes timing only on its paid
route. It adds to the printed cost and passes through the same X, increase,
reduction and floor pipeline; the ordinary route retains its printed timing and
price. `LegalActions::cast_ways` publishes that route and its full mana price,
so the client and every seat plan the optional payment rather than infer it
from the card's printed cost.

**The planners see the pipeline's two generic steps, not its result.** A seat
taps lands before it casts, when the engine has priced nothing yet, so
`LegalActions` publishes per card and way of casting what the wizard will add
(`spell_increases`) and take off (`spell_reductions`: rules effects and the
card's own printed reduction, such as affinity). `baylee_ai::spell_price` is
the one function that applies them — increases, then reductions on the
generic part only, never below `{0}` (CR 118.7a) — for the house, the LLM
seat and the client alike (`docs/protocol/decisions.md` §"Spell cost reductions (compatible addition)").

Casting follows CR 601.2a–h as a stepwise `CastPlan` assembled through
`ChoiceRequest`s: modes → alternative/additional costs → targets → X →
total cost → payment.

Continuous effects may add non-mana parts as well as change mana. For a spell,
`casting::additional_spell_costs` reads the projected stack object and appends
those parts after the selected face's printed and alternative parts. For an
activation, `ActivationPrice` owns the printed and imposed parts beside its
mana and source allowance. In both paths the same ordered parts drive legality,
X bounds, object choices, mana-window continuations and payment; no temporary
`Cost` references or card-specific payment loop is needed. Symbol-counted costs
count each matching mana symbol once, including hybrid, two-or-color,
Phyrexian and hybrid-Phyrexian symbols. Object costs require distinct payments;
spell affordability uses augmenting-path matching rather than accepting one
permanent for two parts.

Delayed payment (Pact of Negation) is a delayed triggered ability, not a
cost — see `docs/engine-internals.md` (unusual casting).
