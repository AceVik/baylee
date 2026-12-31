# Finding mana for a spell

[Documentation](../README.md) › [Client](../client.md)

**What this is.** Reachable sources, payments and activation costs. **Normative.** **For** players and interaction developers.

**In short.** Choosing a spell can show lands that could pay for it. Keep the proposed payment separate from mana already in the pool and check the offer before sending.

## Tapping lands for a spell

The engine offers a spell as castable only when the mana is **already
floating** — `casting::can_cast` checks the printed cost against the pool, and
the pool is empty until something is tapped. That is the correct rules answer
and a miserable one to play against: a hand of spells and five untapped lands
looks, to a client, like a hand with nothing in it.

`baylee-client-core/src/manaplan.rs` is the other half of that question. Given
a cost, what is floating, and the sources the engine *itself* listed as
tappable, it returns the taps that make the spell castable — or `None`, which
is a real answer too: it is what leaves the card unlit.

The matching is Kuhn's algorithm on a bipartite graph of demands against
available mana, not a greedy sweep, because greedy produces the classic
misplay: it pays the generic pip with the only land that makes black and then
cannot pay `{B}`. Two orderings turn "a matching" into the matching a player
would make — demands are taken most-constrained first, and each one reaches
for floating mana before any tap, then for a **clean** tap before a priced
one, then for the *least* flexible source that fits. So the Forest pays the
green pip, the Command Tower is still untapped afterwards, and Ancient Tomb's
two damage are taken only where no free land fits.

Price comes before breadth, and one case decides it: Ancient Tomb beside a
Command Tower paying `{1}`. By breadth alone the Tomb goes first (one colour
against five), and the player takes two damage with a free land untapped.
Payability does not move, since Kuhn finds a matching whenever one exists
whatever the order; only which taps it picks moves. But an order is per pip
and a plan is per permanent, so price first on its own would tap the Tower
*and* the Tomb for `{2}`, where the Tomb alone pays it for the same two
damage. So the matching is followed by `consolidate`, which gives back any
tapped source whose pips fit on mana the plan already has: floating, or the
unused half of a permanent it taps anyway. A priced source is tried first,
then the roomiest. The same pass stopped a Forest listed before a Sol Ring
from paying half of `{2}` beside it, which predates any price.

An order ranks units and a plan is the permanents it taps, and an augmenting
path frees a unit by moving the pip that holds it on to the next unit in the
order, whatever that unit is worth. With `{U}{G}` floating and `{3}{U}{G}`
owed, the floating mana went to the generic pips and the `{U}` moved onto the
only Island, where three Forests paid the `{3}` and a `{G}{U}` card in hand
needed the blue (Carbon b4). So each consolidation is followed by
`spare`, which offers the dearest tapped permanent the cheapest untapped one
ranked below it (clean before priced, then `Source::preserve`, then fewer
colours), matches its pips again over the floating mana, what the plan taps
anyway and the one offered, and keeps a trade that pays every pip and spends
no less of the floating mana. The taps never grow and payability does not
move. The frozen house plans without it (`manaplan::plan_frozen`,
`docs/dev/observed-faults.md` entry 75).

The X question is capped by the same planner (`manaplan::greatest_x`), and a
spell with convoke, improvise or delve is paid by its creatures, artifacts
and graveyard as well: `manaplan::Assist` reads them off the view (a
permanent already counted as a mana source taps once), a coloured creature
as one more source of its colours and the rest as generic help, and
`greatest_x_assisted` counts them (CR 702.51a, 702.126a, 702.66a). Capped by
mana alone, Chord of Calling beside five Forests and three green creatures
was offered X up to 3 where 5 is paid. Improvise an effect grants for the
next spell is not in the view, and is not counted.

While that question stands, the table lights what the spell could target at
the number on the dial (`xpreview`), and turning the dial moves the light: X
is announced (CR 601.2b) before targets are chosen (CR 601.2c), so Repeal
asks for a number about permanents nothing pointed at. It is the light of a
card a question takes (`glow::CHOOSABLE`), on the felt, on a stack row, on a
graveyard holding such a card and in the zone sheet's rows
(`Reach::AtThisX`). It is a light only: a press on it answers nothing, nothing
is dimmed, no X is withheld, and what the view cannot say (protection, a
kicked spell's own targets) stays dark. A spell whose X only counts or
measures, Fireball's damage, lights nothing. An activated ability's X lights
nothing yet, since the view names the spell being cast and no ability being
activated.

## Paying for a mana ability

A paid mana ability (a filter land's or a Signet's `{1}, {T}`) is a trade and
not a source, and the matcher above never sees one. `manaplan/convert.rs` is
asked only when it has said no, so a board that planned before plans the same
taps: at most three converters, one matching a chain, a converter's mana paying
only what stands after it, so nothing pays for itself. The steps run payers
first, the conversion next and the plain taps last, because the engine spends
a generic cost out of whatever floats, white first (colorless first at a table
whose pool says `colorless_first`, docs/protocol/payments.md §"Colorless mana
pays generic costs first (view 116)"), and the seat does not choose: a Slough
tapped ahead of Shimmering Grotto loses its `{R}` to the Grotto's `{1}`. Each
plan is walked through with the pool spent that way before it is answered, and
one the walk leaves short is no plan. A step can answer two colours, for Mystic
Gate's two picks.

Among clean sources of one breadth, `manaplan::prioritize` decides what is
kept, in three tiers that are never traded against each other: a creature
(its attack and its tap), then a permanent used for more than mana at no mana
of its own (an
ability activated on the battlefield that is not a mana ability,
`CardDef::use_beyond_mana`: Karakas;
statics like Urborg's do not count), then the colours the hand still needs.
The registry's answer comes in as a predicate, from the client
(`cardart::taps_beyond_mana`) and from the house AI alike. Prefer a Plains to Karakas when either pays
(`a_utility_land_is_tapped_last`). An ability that costs mana of its own (Mind Stone's draw, a creature land's
animation) only breaks a tie. Preserve a colour the hand needs
(`a_rock_with_a_paid_ability_gives_way_to_a_colour_the_hand_wants`).
What such an ability costs is a colour wanted, beside the hand's: the client
and the seat hand `prioritize` the mana costs of the abilities the engine
lists as waiting only for mana (`LegalActions::unpaid_abilities`, mana
abilities aside; `baylee_ai::board_claims`), so the only Mountain
Thornscape Apprentice's "`{R}`, `{T}`" needs is kept as a scarce colour of
the hand is. Ranked by the hand alone, Sabertooth Nishoba's one plan tapped
that Mountain and left a Forest standing (Carbon b6). The house
ranks by its hand alone (`docs/dev/observed-faults.md` entry 78).

The client ranks a spell's sources by the hand **without that spell**
(`manasources::sources_for_spell`): its own colours are the ones being paid
now. And it ranks a permanent by **every colour its free taps make**
(`manaplan::prioritize_every_tap`), the colours of the mode one-tap-per-
permanent keeps aside (`Source::dear`) beside its own where that mode costs
nothing beyond the tap. Bleachbone Verge makes `{B}`, and `{W}` beside a
Plains; read by its `{B}` alone it tied with a Plains wherever the hand
wanted as much white as black, the tie fell to the object order, and the
Verge paid Ajani's Pridemate's `{1}` beside two Plains, leaving the Eaten
Alive in hand without black (report 01a26509, `auto_pay_tests`). A
painland's coloured tap costs a life and is not counted: Yavimaya Coast
still pays a generic pip with its `{C}` and the Island stays. The house
ranks each tap as a source of its own and keeps `prioritize`.

An activation's payment goes one step further, because there the paid
ability is not a guess about later: another permanent whose own ability taps
it and waits only for mana (`LegalActions::unpaid_abilities`; the second
Rishadan Port) is left untapped wherever the rest pays the activation and,
after it, that permanent's own price, from untapped sources alone; the
dearest is given up first, and with none kept the plan is the one above, so
nothing payable stops being so (`baylee_ai::spend::plan_keeping`).
A mana ability paid by removing its own counters and no tap (Druids'
Repository) is read once per activation its counters pay, each its own step
(`baylee_ai::spend::repeat_counter_sources`, at most eight). Both are the
shared planner's, for the client and the seat; the frozen house keeps its
reading.

## Which sources to offer

1. **Every step is an action the engine offered.** A `Source` is built from
   `LegalActions` — `mana_abilities` for the CR 305.6 shortcut, `abilities`
   for a printed one — never from the client's own idea of what a land does.
   The run in `ManaRun` re-checks each step against the *current*
   `LegalActions` before sending it, so a plan that has gone stale stops and
   hands the turn back rather than pushing an action that would bounce.
2. **It never spends what a player would want to decide.** The mana-only plan tries a
   Phyrexian symbol as colour first. If that fails, `plan_with_life`
   tries the fewest substitutions at two life each, up to the available
   life and only for costs with at most eight such symbols. Show the
   choice in the [pay row](payment.md#colour-or-2-life).
   `{X}` is refused
   outright; `{S}` is paid only by a source marked `snow` (CR 107.4h). Restricted mana (Cavern of Souls) is not counted in the generic
   matcher. A payment's plan first tries the unrestricted sources, then adds
   every restricted tap the engine names for that payment
   (`LegalActions::restricted_taps`) and counts the restricted mana floating
   it names (`restricted_floating`), through `baylee_ai::spend`
   (`docs/protocol/payments.md` §"What restricted mana may pay for (protocol 43)"). The engine's own payment check
   remains authoritative. That mana is earmarked for the payment
   (`manaplan::Earmarked`, `plan_earmarked`): it pays the cost's symbols and
   never a paid mana ability's cost on the way, so Study Hall's black is
   planned while Great Hall of the Biblioplex's mana floats for instants, and
   that mana never pays Study Hall's `{1}`.
3. **It under-counts rather than over-counts.** A source that makes two mana
   *of one chosen colour* is worth one mana here, because two units that must
   match are not two independent units, and pretending otherwise builds a plan
   the engine rejects halfway through — with the land already tapped. The cost
   of being wrong in this direction is one extra land.
4. **A card with more than one way to be cast is asked about *before* it is
   paid for.** This one is newest and is the subject of the next section: a
   planner that floats a cost has already chosen which cost, and choosing is
   not a planner's to do.

Knowing that ability 2 of a Command Tower makes mana takes the compiled card
registry, which `baylee-client-core` deliberately does not link, so that half
lives in `baylee-client-table/src/manasources.rs`. It refuses an ability that costs
mana to activate, because the plan would have to recurse.

The list an ability index points into is read where the engine reads it
(`manasources::printed_abilities`): the card the object's abilities are
printed on, else the **token definition** behind `PublicObject::token`. A
token has no card and so no `rules`, and until #210 nothing on the client read
a token's abilities: a Treasure was never a source, and seventeen of them left
a four-mana spell unreachable with the lands tapped. A Treasure now plans and
clicks like Lotus Petal — a mana ability, so one tap and a colour, never armed.
It makes any colour and costs the token, so the matcher reaches for it after
every clean source that fits. A free five-colour source (a Command Tower, a
land under Chromatic Lantern) used to tie with it and fell to object order,
because `priced` ranked only the modes of one permanent. It is a field on
`manaplan::Source` now, and the matcher reads it across permanents.

An ability that does something *besides* make mana it accepts, and **ranks**
— which is the same policy reached a different way. A tap with a price beyond
the tap sorts behind every clean tap the permanent has, and the surviving
entry carries `Source::priced` into the matcher, which puts it behind every
clean tap on the board. So the priced mode is reached only where nothing else
can pay: the case in which the player would have tapped it by hand anyway. A
price is two things written in two places and `manasources::priced` weighs
both — in the cost (Havenwood Battleground's sacrifice, a Vivid land's charge
counter, Spire of Industry's life) and in the effects (Adarkar Wastes deals
you a damage and charges nothing to tap). An effect counts as a rider only if
it is not mana: counting effects made a Karoo's second `AddMana` a price. Before that ranking existed the planner read amount
and colours alone and so *always* took the expensive mode on the 25 faces that
print both: it sacrificed Havenwood every time it tapped it.

The consequence is worth knowing before it surprises you at a table: **the
expensive mode of a permanent offering two is out of reach.** Havenwood is
never planned for `{G}{G}`, Vivid Crag is never planned for blue, and Adarkar
Wastes is never planned for white — one sentence with two causes. Reaching it
needs `manaplan::Source` to carry modes and the matching to pick one per
permanent; `the_expensive_mode_is_out_of_reach_and_that_is_the_bargain` is the
test that goes red the day it does. The trade is right because the two
failures are not symmetric: a shy planner costs a player some clicks, an
over-eager one strands a half-tapped board mid-cast with no way back.

What the accepting half buys is narrower than it sounds, and for the same
reason. A card with a clean tap beside a ridered one is planned as the clean
one and gains nothing. The whole yield is the eleven faces whose *only* mana
ability carries a rider, which were not sources at all — Ancient Tomb printing
`{T}: Add {C}{C}. This land deals 2 damage to you.` counted for nothing in
every plan, and a player tapped it by hand each time.

In the hand, this is a third state and it is drawn as one:
`BoardModel::from_view` takes an `Openings { playable, reachable, activatable }`
rather than one set, because they are different claims — gold is the engine
saying yes, indigo is this client offering to tap lands first. Clicking either
casts; the difference is what happens in between.

#### An offer has to be one the engine will accept

Indigo is a promise this client makes on the engine's behalf, and the promise
is expensive to break: taking it taps the lands **first**, and the engine then
refuses the cast with the turn's mana already spent and the card still in
hand. So every rule the engine will apply to that cast has to be applied here
first, and the two that were missing cost a turn each. The timing rule is
`baylee-client-core/src/timing.rs` — a sorcery was lit on an opponent's turn
and over an unresolved stack — and the target rule is
`baylee-client-table/src/targeting.rs`, because a spell with no legal target cannot
be cast at all (CR 601.2c) and Swords to Plowshares lit up with every creature
already exiled.

The two are written to **opposite defaults**, and that is deliberate rather
than untidy. `timing` errs towards offering, because the two effects it cannot
see are rare and a sorcery withheld for one of them is only a hand the player
taps themselves. `targeting` errs towards offering *too*, but it gets there
from the other side: it withholds **only when it can positively prove that no
legal target exists**, and offers whenever it cannot tell. Written as a
symmetric check — refuse whatever cannot be read — it would darken a card for
a reason the player cannot see, which is the fault this client has already
been reported for; written as a proof, the worst it can do is fail to catch a
case.

`castmodes::parts_payable` takes the genuinely opposite default and is the
useful contrast: anything it cannot answer from the view is refused, because a
refused *alternative* cost costs nothing at all — the card falls back to the
price printed on it. What decides the direction each time is the consequence
of being wrong, not a house style.

**Before either, the engine has already answered**. A card
is lit indigo only if `LegalActions::castable_once_paid` holds: it is in
`castable`, or in `payable`, which lists the cards every rule but the mana
lets this seat cast — its targets among them, with protection, hexproof and
every filter the view cannot read. That is not a guess the client may be
wrong about, so it is no exception to the defaults above: a card outside both
lists is a proof. It catches what `targeting` cannot see, which reads a
filter and not what else stops a target: Terror lit beside a White Knight
(protection from black, CR 702.16b) and Righteousness ("target blocking
creature") in a main phase. It is the same gate the house and the LLM seat
read (`baylee_ai::spell_can_be_cast_now`).

`targeting::matches` is a mirror of `baylee_engine::eval::matches_projected`
held to the stricter rule every mirror here is held to: the engine may answer
from the `GameState`, and what the **view** cannot answer returns `None` and
abandons the proof. Three details carry their own reasons. One unreadable
candidate abandons the whole count, because the claim is a negative and "none
of these matches" is only true if every one of them was looked at. A permanent
this seat may not look at abandons it too, since a face-down permanent is a
2/2 creature and a perfectly legal target (CR 708.2) while its view fields say
almost nothing. And `Filter::IsToken` reads `PublicObject::token` where the
engine reads `card.is_none()`: in a view that second test is also true of a
permanent nobody is entitled to see, which is a different fact wearing the
same shape.

An X the spell has not announced is no gap. The preflight asks what the
engine's own offer asks, whether *some* X would do
(`eval::matches_for_some_x`, mirrored by `AnnouncedX::Open`): a creature of
any mana value ends the proof for Disembowel, and a table of lands alone
proves Repeal targetless. `targeting::matches` itself stays strict, because
its other callers ask about costs, which announce no X. The kind of an
ability on the stack is read where a card or a token prints it
(`targeting::stack_ability`): the row names the registry entry, and an entry
is activated or triggered (CR 602.1, CR 603.1). A granted, synthetic or
copied-in ability and a Room's keep the kind open, and so does any filter on
the ability's *source*, whose last incarnation the view does not name.

The population is measured in `targeting`'s own test rather than written down
here, because three frozen numbers stood in this paragraph until a card batch
moved the pool under them inside a week. Two sentences differ by exactly one
condition and only the second is the feature: *this filter is readable* asks
whether every arm of `matches` can read the filter tree, while *this spell can
be proved targetable or not* asks that **and** that `legal_targets` has an arm
for the spec. Reanimate sat in the first set and outside the second for as
long as `CardInGraveyard` fell to the wildcard — `Filter::CREATURE` is
trivially readable and the spec had no arm at all — which is how "the
population is closed" survived being written down. Every target-requiring
spell ability is provable, never-targetless (a spec naming a player, or naming
something the spell already holds, refused by construction rather than by a
gap), or blind; a blind one is offered and never withheld, and the test puts a
floor under the population and pins the exact blind membership. A new blind
ability, a removed member or a duplicate must be reviewed. The known gaps
require turn history, team membership or the source of an ability on the stack,
absent from `PlayerView`; marked damage and the current combat cannot substitute for
that history. The engine remains authoritative when the preflight is unknown.
Before a gift is announced, a target for either branch of `Filter::ByGift`
keeps the spell available. After the choice, use the engine's target offer.

#### A card in a pile is reached for too

The hand was the first place `reachable` read, and the command zone the
second. The third is the seat's **own graveyard**, for a card it may flash
back: the engine offers such a card in `castable` only once its cost is
floating, exactly as it does a hand card, so Snapcaster Mage's Opt ended the
turn in the graveyard beside the untapped Island that could have paid for it.
The fourth is **exile**, for a card the engine offers to cast from there (an
Adventure's creature, a foretold card, a permission's card).

The price of a pile card is the engine's, never the card's own: for each way
it may be cast from where it lies, `LegalActions::cast_ways` names the way and
its whole price, and the client taps for the cheapest its lands
pay (`mana_run::named_ways`). The two differ more often than not: Think Twice
is `{1}{U}` from the hand and `{2}{U}` from the graveyard, Malevolent Hermit
is `{1}{U}` in hand and `{2}{U}` disturbed from the graveyard as Benevolent
Geist, and a foretold Doomskar is `{1}{W}{W}` against its printed `{3}{W}{W}`.
Read off the card, the Geist was lit beside two Islands that do not pay it,
and the Doomskar was dark beside three Plains that do. Against an engine that
names no way, a graveyard card falls back to `PublicObject::flashback` (the
view's price for a flashback, an escape and a graveyard permission) and an
exiled one to its printed cost. `reachable` asks `mana_for` itself whether a
pile card is in reach, so a card lit is a card the click taps for. Timing and
targets are asked exactly as for a hand card;
`targeting::provably_targetless` takes the card's identity rather than a hand
object for that reason.

A pile card is lit wherever it is drawn, by one predicate,
`Duel::reach_of`: `Reach::Offered` when the engine will play, cast or activate
it with what is floating, `Reach::Taps` when this client would tap for it
first. On the felt that is the pile's top card and the cards a hover fans out
(`glow::ACTIVATABLE` and `glow::REACHABLE`); in the zone dialog it is the
hand's halo on the row's picture, gold and indigo, in all three views. The
browser's rebuild gate holds the lit list itself rather than trusting `seq`,
because the sets it reads come from the interaction as well as the view.

Two consequences worth knowing. A commander standing in the command zone with
the lands to pay for it was reachable and drawn dark; it is lit now, by the
same line. And a tap on a lit pile top is the cast, not the pile: it arms the
run as a tap on a hand card does, where it used to fall through to opening the
graveyard. The pile is still opened from the tray button and `G`, and by a tap
on any top card nothing is offered for.

### Activated abilities can make their mana first

`LegalActions.abilities` still contains only actions payable now. The separate
`unpaid_abilities` hints carry a source, ability index and engine-calculated
mana cost after timing, targets, non-mana costs and activation locks have been
checked. The client uses the existing mana planner to offer only hints it can
fund. It reserves the ability's own source, which must survive untapped when
that source is part of the activation cost.

These permanents have the same indigo reach indication as a spell needing
land taps. Even a single costly ability opens its readable ability sheet when
armed. Confirmation replans against the current pool and sources, then runs
the taps and sends the exact activation only if the engine now offers it.
Manual taps between arming and confirmation therefore do not overpay. Target
and other cost choices remain ordinary player questions after the run ends.
Cancelling the armed action spends nothing. Pure mana abilities retain their
immediate interaction.

An activation that makes mana by asking which object pays for it stays on
the ability sheet. Use that activation to make the mana, then settle the
payment with what floats. Automatic mana plans and pips carry colour
choices only, so they leave that object choice to the player.
