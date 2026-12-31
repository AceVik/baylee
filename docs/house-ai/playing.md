# Playing cards and paying costs

[Documentation](../README.md) › [House AI](../house-ai.md)

**What this is.** How the house plans mana and decides when to spend it.
**For** developers changing card play or team behaviour.

**In short.** Start with the engine's offers. Find a payment that uses
each source once. Keep enough mana for a response only if the profile
and the position call for it.

## Planning a payment


All levels plan coloured payments through the same renderer-free mana matcher
as the human client. Simple printed and granted mana abilities count, with one
source per permanent. A land's CR 305.6 shortcut counts with every colour its
basic land types give it, so one with two (Urborg and Yavimaya together, a
land Evil Presence made a Swamp under Yavimaya) makes either (NEW-09). A tap
written as one "if" (Gemstone Caverns, River of Tears) makes what the host says
the side that runs now makes (`BoardMana`, `mana_branched`), and a tap that adds
two (a bounce land's `{U}{R}`, `mana_bundle`) or one of each colour among your
permanents (Bloom Tender, `mana_of_each_color`) counts as one of each. A tap for
each counter on itself (City of Shadows) makes what `mana_poured` counts. The
agent does not tap toward an unaffordable spell, nor toward one the engine
would not cast once paid
(`LegalActions::castable_once_paid`: in neither `castable` nor `payable`, such
as Terror with no nonblack creature to point at, CR 601.2c).
Printed mana bonuses, tap penalties and coloured taxes count only while their
abilities are active; phased-out permanents contribute nothing. Coloured taxes
use the chosen spell face or prototype characteristics. Phased-out permanents
also cannot satisfy a casting condition or contribute a convoke payment.
A cast is priced as the engine will charge it, through `spell_price`: the
offer's `spell_increases`, then its `spell_reductions` (Goblin Warchief, a
card's affinity) off the generic part (CR 601.2f, 118.7a). The LLM seat's
reach and the client price through the same function.

Before announcing a mana-X activation, the house checks that its fixed price
and any printed minimum X can be reached through the ordinary view-only mana
planner. A permanent whose cost includes tapping itself cannot also be used
as a mana source for that same activation. Affordable X=0 remains useful when
the fixed effect matters, such as Kessig Wolf Run granting trample.
The engine rolls back an incomplete activation. Repeating it on the
same offer can stall the game. The [payment tests](../../crates/baylee-gamehost/tests/ai_activation_payment.rs)
check the rollback and prove that an affordable activation pays and taps.
The check does not solve card-defined X, printed activation reductions
or every non-mana cost. Frozen experiments keep their original policy.

An X spell whose required graveyard target has a positive mana-value bound must
also have enough visible eligible targets at the planned, payable X. This avoids
repeatedly announcing Stir the Grave with X=1 when every creature in the caster's
graveyard costs more: the engine rolls that announcement back, and the same
priority offer otherwise causes another identical attempt. The check reads only
the seat's public graveyards and treats unknown filter clauses as possible,
not impossible. The regression is in `baylee-ai/src/tests/x_target_tests.rs`;
six-seat training seed 891015 now finishes instead of looping on turn 118.

An exact mana-value X target is not monotone in the amount paid. The house
planner and its subsequent number answer restrict ordinary object-targeting
X spells to matching visible mana values at or below the payable bound,
including zero. They do not repeatedly cast Detonate at X=6 when only an
artifact of mana value 3 is available. An alternative counts as exact when every
branch reads X ("artifact or enchantment with mana value X", Molder), and one
branch without it makes the spell an ordinary one. Shroud, opposing hexproof and phased-out
objects are excluded; the engine still makes the authoritative target check.
`x_target_tests.rs` covers affordable, zero, unaffordable and protected targets.
The reproduced training fault is duel seed 1400020 (`next-duels-0000019`).

## Choosing between mana sources

Keep one source per permanent in `policy::sources`. The matcher does
not group by object ID, so a second entry could spend the same tap twice.
Prefer a free tap before comparing amounts and colours. Across permanents,
`manaplan::Source` also records whether a tap costs anything. The matcher
uses a priced tap only when no free one fits the symbol. Among free taps
it keeps, as the client does, a creature first, then a permanent used for
more than mana at no mana of its own (Karakas: `CardDef::use_beyond_mana`,
handed to `manaplan::prioritize`), then the colours its hand needs. The
client and the language-model seat also count what the abilities on their
board wait for (`baylee_ai::board_claims`); the house does not, in every
generation (`docs/dev/observed-faults.md` entry 78).
Command-zone commanders participate in these plans, including their public
cast-count tax, and so does a graveyard card the view says the seat may
flash back, at the price it names (`PublicObject::flashback`): the
engine lists a graveyard spell as castable only once that price floats, so a
card the plan does not walk is one it never taps for. Steady and harder levels choose a mana colour by the casts it
can complete with the
remaining visible sources; an expensive, uncastable card cannot drown out the
colour needed for an affordable play.

A visible library top participates in full-cast planning through the exact
`LegalActions::cast_ways` routes, including Gwenom's
`CastModeKind::LibraryTopLife`. Each face, modal combination and kicker route
keeps its own identity and remaining mana price; a zero-mana remainder is a
valid empty plan rather than a reason to fall back to the printed mana cost.
The agent prices the mana-value life payment separately, including fixed
additional and announced kicker life, and takes the route only when its
conservative life floor remains. X in the replaced cost is zero, which also
keeps the existing stillborn and useless-X checks authoritative.

A visible madness question is answered from the exiled card's projected
identity, not from its name or a hidden-zone fact. `policy::madness` reads
`FaceDef::madness` and accepts when `can_pay` covers that cost with X at zero;
the engine has already refused illegal targets and impossible non-mana parts.
The ordinary owed-payment planner then taps for the actual complete price. An
X answer uses the remaining sources when
`DecisionContext::alternative_cost = Madness`, independently of
`DecisionContext::cast_mode`, so a modal madness cast does not lose its mana
opportunity. `a_free_madness_cast_is_accepted_without_mana` covers the policy,
and `gamehost/tests/ai_madness.rs` plays a discarded Basking Rootwalla through
the real exile view onto the battlefield.

Counterspells need an opposing stack entry they would take off, and never
name one the view marks `UNCOUNTERABLE` while there is another: such a spell
is a legal target, and the counter resolves and counters nothing.
Nor one that only replaces itself (`tactics::only_replaces_itself`: every
effect draws, scries, surveils or puts back, netting one card at most). Opt
and Brainstorm resolve, and a counter traded for one would be a card for a
card its caster was replacing anyway. Among the rest, a counter names
the spell worth most: its own material plus the material of what of this
seat's it is aimed at, so Path to Exile on this seat's creature outranks
Ancestral Recall at the same cost. Everything but a cantrip is still
countered on sight: the worth ranks what is up at once, and
nothing holds a counter back for a threat that has not been cast. So a
Counterspell is traded for a lone Dark Ritual whose caster has nothing left
to spend the mana on; `a_counterspell_is_not_spent_on_a_spell_that_only_replaces_itself`
pins that as a limitation.

Removal needs an opposing permanent. `worth::answered` excludes one
already due to leave through this seat's destruction, exile, return
to library, lethal damage or toughness reduction. Otherwise a second
removal spell could cost the first one its target.
For a pact see the next-turn payment check below. An “unless” price
paid by naming an object — a sacrifice, a discard, a card exiled from the
graveyard — is the opposite case and is paid, with the least valuable card on
the menu: it asks with `min: 0` because naming nothing is the refusal, and
refusing gives up the permanent that carries the price.

## Taxes and delayed payments

**A tax is answered by what refusing it does, not by what it costs.** Ward
(CR 702.21) refuses into countering the spell the seat has just cast; a
Rhystic tax refuses into one card for an opponent. Same price, opposite
decisions, and a policy reading the price could never tell them apart. So a
ward tax is paid whenever the mana can be found and the other stays declined,
because spare mana and mana the curve needs look alike to a stateless policy
while a card is the cheaper thing to give up. What refusing does is read
through a sequence: Power Sink's "unless" counters the spell and then taps
the lands, and it is paid, `{0}` included, as a counter is (NEW-15). Ward
is read a second time at target choice, since CR 601.2 picks targets before
mana is paid: a warded creature is priced against the material scale when
the seat can cover the spell and the tax together, and sinks below every
other candidate when it cannot — going around a ward costs nothing, walking into one it cannot pay
costs the card. **After accepting, make the mana.** The engine offers
priority for mana abilities (CR 605.3a). Passing here can lose the spell.
`policy::pay_owed` reads `PlayerView::owed` before
the land drop and taps toward the price, and **taps nothing toward a price it
cannot reach**: a seat that taps two of the three lands it needs has lost the
mana and the spell, where one that taps none has lost only what it had
already agreed to lose. It reads `awaiting` beside `owed`, because both ride
in every view and a seat taking one without the other pays for its
opponent's window. `crates/baylee-gamehost/tests/ai_ward.rs` plays it out
against the real engine.

**A pact is a counter paid for next turn.** For Pact of Negation's
deferred `Effect::PayManaOrLose`, `policy::spell_score` checks that
the untapped sources can cover the price next turn (`pays_next_turn`, CR 502.3),
and the best opponent's spell it could counter (its material plus what of this
seat's it is aimed at) is worth more than the price at 150 a mana, which is
then taken off the counter's value. The price goes on the stack at that upkeep
and is asked as it resolves, from what is still untapped, so this seat spends
nothing there while a payment of its own is on the stack: a pact's, echo,
cumulative upkeep (`tactics::asks_its_controller_for_mana`,
`a_seat_spends_nothing_over_its_own_echo`). Nor on an empty stack, where
anything could as well wait a step
(`a_seat_spends_nothing_in_its_own_upkeep`: a fetchland is cracked in the draw
step instead). Echo itself is `policy::pays_tax`'s question, like any upkeep
that sacrifices its permanent unpaid. Inside the window a dual
land's colour question is answered for the price
(`a_colour_named_in_a_payment_window_keeps_the_price_payable`). Planning
for a spell in hand instead could leave the pact unpaid and lose the game.

## Additional costs and repeated effects

**An optional additional cost is paid when the pool already holds it.**
Kicker (CR 702.33a) and "you may waterbend" (CR 701.67a) are one question,
`YesNoPrompt::Kicker`, and `policy::kicked_price` answers both. The engine pays
the kicked total from the floating pool alone and refuses the whole cast when
it is short (CR 601.2h), so the planner floats the kicked price before it casts
whenever it fits beside the reserve, and `policy::kicks` says yes only when the
pool covers it. Waterbend counts every untapped creature and artifact that is
not a planned mana source, up to the waterbend's own generic mana, which is all
CR 701.67b lets them pay. Kicked is the better half by design, so it is paid
whenever it can be, except when the kicked half would draw the library out.

**Buyback is paid when the card is worth more than what it takes.** The
question comes with the plain cast, and `policy::buys_back` says yes only when
the floating pool covers the spell and the buyback's mana and the parts are
worth it (`buyback_parts_worth`): life while ten stays, a land past the fifth,
a discard out of the lands in hand past the one this turn plays, a random
discard where it mostly finds one. `policy::buyback_price` floats the mana
before the cast, unless it would take what another spell in hand could be cast
with: a Capsize brought back is not a creature played. An X spell spends
itself on its X, and is bought back only with what is left.

**Multikicker is kicked as far as the pool reaches.** `policy::aim` floats the
most payments the budget and the sources cover, and `policy::multikicks`
answers the count out of the pool, not the engine's maximum, which is open
while a land is untapped. Each kick is the better half by design, unless the
spell draws for it and would draw the library out. A controlled player's
buyback is declined and their spell not kicked (`controlled/choices.rs`): both
would buy them something (CR 724.5).

**Where a resolved spell goes is judged by whether the seat can pay for it
again** (`endings.rs`, CR 616.1e). The card back in hand keeps it at its full
price, and rebound is one free cast and then the card is gone. So a seat with
the lands for the spell and its buyback takes the hand, and one without takes
the free cast. A counterspell always goes home, because the next upkeep has
nothing on the stack for it to answer. Rebound beats an adventure, the creature
free against the creature paid for, and an exile that gives nothing back comes
last. For a player this seat controls the same list is read from the other end:
plain exile if it is offered, else what they would not have taken.

**Replicate is paid as often as the pool covers.** The engine offers as many
payments as the floating pool pays for (`NumberPrompt::Replicate`, CR
702.56a), and each is a copy, so the agent answers `max`. `policy::aim` has
floated them first: after a kicker that fits, the most payments the budget
and the sources cover, and the spell is cast only once they float. Each
copy's new-target question is `redirect.rs`'s copy case, as a Dualcaster
Mage's is: a copied Lose Focus is aimed at another of the opponents' spells,
never at the Lose Focus it copies. `resolving_about` looks for an ability of
the source before the source itself, because the replicate trigger's source
is that spell, still on the stack below it; read the other way round, the
copy took the spell's own target as its subject and was aimed at the spell
it copies.

**A Room's door is not unlocked by the agent.** The unlock is a special
action under a reserved index (`choice::unlock_door`), offered only once the
half's mana cost floats, and `activate::printed` finds no ability at a
reserved index, so none of the agent's ability choosers takes it, as none
takes turning a permanent face up. A Room the agent casts keeps the half it
was cast as.

**A tap question is answered with what the pool leaves unpaid.** Convoke and a
paid waterbend ask which permanents to tap (`TargetPrompt::Convoke`).
`policy::convoke_taps` measures the cast's price (the context's cost with X,
plus the waterbend once paid) against the floating pool and taps the fewest
that leave it payable. With no price to measure it taps as many as it may,
because an underpaid cast is rolled back whole. It taps an artifact first, then
on its own turn a creature that cannot attack yet, then the smaller body.
`policy::spell_cost` discounts delve but gives no credit for
convoke. The planner therefore aims for spells its lands can cover. It
still casts one the moment the engine offers it, and the engine counts the
creatures: over four Plains and two Clerics, Clever Concealment is cast off two
Plains, and both Clerics pay the `{2}`.

## Spending restricted mana

**Restricted mana pays for the spells it names.** Mana that may be spent only
on some spells (CR 106.6), such as Ancient Ziggurat's creature mana, is read off
the ability before the tap, because the view says how much restricted mana
floats and never what it may pay for. `restricted.rs` taps such a source for a
spell only when `filter_matches` reads its filter as a match. An unreadable
filter (the commander's types) is a no; a chosen type is read off the source
(Cavern of Souls, `Filter::MatchesChosenTypeOfSource`). It taps at most one
restricted source per spell (the seat, which sends its taps whole, as many as
it takes), and that tap comes last: once the mana floats, no
plan counts it, and only the engine's merge makes the spell castable. Its mana
is spent first, so it never counts as held up. Its colour is named for a spell
it may pay for. A price floated before the cast (an X, a kicker) is paid from
unrestricted sources only. The restriction's kind of payment (`ManaUse`) is
asked before its filter, as the engine asks it: mana that may be spent only to
cast spells pays for no activated ability, so Delighted Halfling's coloured
mana is never planned for Yawgmoth's proliferate, nor Mishra's Workshop's for
an artifact's ability (NEW-05).

`ManaUse::LastLinkedExile` is stricter still: the house admits the source only
for the exact object identity projected in `BoardMana::restricted_to`, never for
an activated ability, a same-named spell, or a missing projection. Repeated
colors in a noted activation mixture are one fixed bundle rather than a menu of
alternatives, so the offer preserves both the amount and distribution of mana.

Searches, bottoming,
and surveils at the skilled levels evaluate only identities actually visible
in `PlayerView`, including `looking_at` while a search is open.

An in-process house chair receives no game log. The host sends log lines only
to a seat answered over a socket, never to an AI chair or to a chair the house
holds for an absent player
(`session::tests::a_seat_the_house_answers_is_never_told_the_log`). What an
agent knows of the past is what its view shows now.

## Playing as a team

A house chair can see only hands the table's `HandSharingRule` permits,
and `Table::show_shared_hands` reads the rule, the sides and `has_left`
again for every view it builds (`Table::house_view`, which `house_answer`
answers from):

- *House with house.* Two house chairs on one side show each other their
  hands without asking, where the rule is `Allowed` and
  `AiHandSharePolicy` shares continuously (`Table::house_shows_house`).
  Under `OnceOnly`, `Never` or `OnRequestOnce` they show none.
- *House with a person.* The person decides. The house asks each person on
  its side once, when the table is made (`Session::house_asks_its_teammates`,
  their `hand_requests`), and reads their hand only if they show it; it
  shows its own to a person who asks, as before.
- *A chair the house holds for an absent player* plays with the hands its
  player was shown, since the shares are its player's; it neither asks nor
  answers a request, which wait for the player
  (`view::tests::a_stand_in_plays_with_the_hands_its_player_was_shown`).
- Never an opponent's hand, nothing under `Disabled`, and a share ends when
  its owner leaves the game or loses (`session::tests::shared_hand`:
  `house_teammates_show_each_other_their_hands_and_never_an_opponents`,
  `the_tables_rule_holds_for_the_house_too`,
  `a_teammate_who_has_left_shows_no_hand`,
  `the_house_asks_a_person_on_its_side_and_reads_only_what_it_is_shown`).
- The frozen reference `sharp-2026-11` is shown no hand, shows none to a
  house teammate and asks nobody, so BayleeAI's benchmark tables play as
  they did (`the_frozen_reference_shares_no_hand_with_the_house`); `seer`
  peeks anyway.

What the house does with it, and with its side, at `AIProfile::TEAM_PLAY`
(`src/tests/team_tests.rs`, each test asking the frozen reference too):

- An ally's removal or counter on the stack is the side's: nothing is aimed
  at what it is already taking (`worth::answered`).
- An ally's board is the side's: a sweeper that takes an ally's creatures is
  priced with them as losses (`sweeper_net_worth`).
- An ally in a lower seat who holds a cheap instant (a counterspell, from
  `AIProfile::INSTANT_TIMING`) and the untapped lands for it holds the answer
  up for the side, and this seat develops instead of keeping its own mana up
  (`an_ally_holds_the_answer`); the lower seat keeps its own, so two allies
  who see each other never both tap out.

The audit found the rest already playing as a team: targets are chosen as
friendly or hostile by side (`HeuristicAgent::hostile`, and a counter weighs
what a spell is aimed at of the whole side), and the engine offers an attack
at opponents and their planeswalkers alone (`combat::defender_options`),
which `tests/team_play.rs` holds every level to on a two-against-two table.
On separate turns each player blocks for themselves. In Two-Headed Giant
the captain declares attackers and blockers for both heads. Both boards
contribute creatures to the combat estimate, hits at either player threaten
shared life, and the captain can protect either player's planeswalker.
Each head still spends its own mana and makes its own priority decisions.

## When an instant is cast

From `AIProfile::INSTANT_TIMING`, a level that manages its open mana
(`HoldUp` other than `None`: `steady`, `sharp`, `expert`; `timing.rs`) reads
what an instant-speed card is for (`timing::purpose`) and casts it when that
can happen:

- a **counter** when something worth countering is on the stack, as before;
- a **combat trick**, a boon to one creature until the turn or the combat
  ends (a pump, a keyword) with nothing lasting beside it but a card drawn,
  once blocks are declared and only where it turns an exchange by at least
  a one-drop's worth: a creature of its side that would die survives, one
  of the other side's that would live dies, or an unblocked attack becomes
  lethal. Its target is the creature it turns (`trick_target`), not the one
  `tactics::rank` would name first;
- anything **lasting** (removal, damage, a draw, a token, a flash creature)
  in its own main phase, or in an opponent's turn once they attack or in
  their end step; never in an upkeep or a draw step.

A sorcery-speed card is not timed: the engine offers it in a main phase
alone. Flash an effect grants counts as printed flash from generation 35
(`AIProfile::GRANTED_FLASH`): an Equipment beside Sigarda's Aid ("Aura and
Equipment spells", CR 601.3b), a creature under a Leyline. The view has no
field for a grant by a filter, so the house reads the engine's offer
(`timing::offered_ordinary`: the card in `castable` or `payable`, its
ordinary way among the `cast_ways` it names, or, where it names none, a
card in hand or the command zone that prints no other way, whose ways the
engine never names) outside a sorcery window, taps
for the card there and times it as lasting (`policy::flash_granted_now`,
`tests/granted_flash.rs`). In its own main phase the offer cannot tell, and
the card is cast there as a sorcery-speed one is: it does not spend the
mana kept up for an instant, and what that mana was not spent on goes on
it in the opponent's end step. What only the view reads (`worth::mana_price`'s
"an instant in hand", `permissions::cast_this_turn`) still knows printed
flash alone. And what such a level keeps up in its own main phase
(`timed_reserve`) is a counterspell's mana while it has a creature and an
opponent holds a card, and, before combat while a creature of its own can
attack, a trick's: what it would develop goes down after combat, where the
trick has had its chance. Never mana for an instant that could as well be
cast now. The frozen reference keeps casting at the first chance
(`timing_tests.rs` pins both sides), and so did `novice` and `casual` until
generation 14 (`AIProfile::TIMED_INSTANTS`): from it they time their instants
too, and keep nothing up, so they tap out as before for what they cast at
sorcery speed and cast an instant where the mana is there at its moment.

The house counters the first spell worth a counter. It reserves mana
for one only once it has a creature.

## The order of its triggers

At a table the house is asked what order its triggers go on the stack in, like
any seat (CR 603.3b, `docs/protocol/decisions.md` §"The order of triggers (view 86)"). It has no
opinion and answers with the order offered, which is the timestamps' order, so it
plays as it did before there was a question. So does a stand-in in a player's
chair, and a clock that runs out on a player.
