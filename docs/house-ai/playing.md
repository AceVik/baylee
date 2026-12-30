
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
This closes a repeated rollback found in eight of the 17 capped Sharp-training
cases: announce Wolf Run, choose X=0, choose a creature, then pass its unpaid
`{R}{G}` window without the required colors. The engine correctly reverses that incomplete
activation, but the same unchanged priority offer used to make the house try
again thousands of times. Real-Session regressions in
`crates/baylee-gamehost/tests/ai_activation_payment.rs` prove the rollback and
the affordable activation's actual payment/tap. Card-defined X and printed
activation reductions remain outside this new precheck; it does not claim a
complete solver for every non-mana resource cost or all remaining caps. Frozen
experiment artifacts retain their original house behavior.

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

**One source per permanent is a rule with a consequence**, and it is the
reason a tap's *price* is part of the ranking. Nothing under `manaplan::plan`
keys on `ObjectId`, so the dedup in `policy::sources` is the only thing
enforcing that a land taps once — which makes the entry that survives it the
only mode the agent will ever use for that permanent. The key ranked on mana
made, then colours reached, and on nothing else, so a permanent printing a
free tap beside a priced one kept the priced one: **26 of the 33 faces in this
pool that print both**, measured on 20.09.2026 (#168). The population is
counted per **face** and not per card, which is not pedantry: Havengul
Laboratory prints the free tap on one face and the priced one on the other,
and a card-level count reads that as a permanent choosing between them when
no permanent ever can. Havenwood Battleground sold itself for a green it
already had; Spire of Industry paid a life whenever colourless was the whole
of what the plan asked for; the five Vivid lands removed a charge
counter even when the colour asked for was the one their free tap makes. `priced` now sorts ahead of the
amount, so free wins first and the old order decides between free modes. A
permanent whose *only* mana ability is priced is untouched, because the dedup
keeps one entry per permanent whatever the key says: this changes which mode
survives and never how many. Between permanents the solver ranks the price a
second time: `manaplan::Source` carries `priced`, and the matcher reaches for
a priced tap only where no clean one fits the pip (#210). Among clean taps
it keeps, as the client does, a creature first, then a permanent used for
more than mana at no mana of its own (Karakas: `CardDef::use_beyond_mana`,
handed to `manaplan::prioritize`), then the colours its hand needs. The
client and the language-model seat also count what the abilities on their
board wait for (`baylee_ai::board_claims`); the house does not, in every
generation (`docs/observed-faults.md` entry 78).
Command-zone commanders participate in these plans, including their public
cast-count tax, and so does a graveyard card the view says the seat may
flash back, at the price it names (`PublicObject::flashback`, #242): the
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
is a legal target, and the counter resolves and counters nothing (#243).
Nor one that only replaces itself (`tactics::only_replaces_itself`: every
effect draws, scries, surveils or puts back, netting one card at most). Opt
and Brainstorm resolve, and a counter traded for one would be a card for a
card its caster was replacing anyway (#226). Among the rest, a counter names
the spell worth most: its own material plus the material of what of this
seat's it is aimed at, so Path to Exile on this seat's creature outranks
Ancestral Recall at the same cost. Everything but a cantrip is still
countered on sight: the worth ranks what is up at once, and
nothing holds a counter back for a threat that has not been cast. So a
Counterspell is traded for a lone Dark Ritual whose caster has nothing left
to spend the mana on; `a_counterspell_is_not_spent_on_a_spell_that_only_replaces_itself`
pins that as a limitation.
Removal needs something opposing on the battlefield, and a permanent this
seat's own spell or ability on the stack already removes — by destruction,
exile, tucking, lethal damage or lethal toughness reduction — is nothing to
aim a second one at (`worth::answered`, the mirror of `doomed`): the house
used to cast Swords to Plowshares at the commander its own Path to Exile was
taking, and Path lost its target
(`removal_is_not_cast_at_what_this_seats_own_removal_is_taking`). A deferred
pay-or-lose
obligation (a pact) is cast only as described under "A pact is a counter paid
for next turn" below. An "unless" price
paid by naming an object — a sacrifice, a discard, a card exiled from the
graveyard — is the opposite case and is paid, with the least valuable card on
the menu: it asks with `min: 0` because naming nothing is the refusal, and
refusing gives up the permanent that carries the price.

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
costs the card. **The window that follows a yes is answered too**: the engine
hands the seat priority to make the mana (CR 605.3a), and because a window is
an ordinary priority round with nothing castable in it, every path in the
agent's ladder used to pass — so it paid for a spell and then lost it, which
is worse than refusing. `policy::pay_owed` reads `PlayerView::owed` before
the land drop and taps toward the price, and **taps nothing toward a price it
cannot reach**: a seat that taps two of the three lands it needs has lost the
mana and the spell, where one that taps none has lost only what it had
already agreed to lose. It reads `awaiting` beside `owed`, because both ride
in every view and a seat taking one without the other pays for its
opponent's window. `crates/baylee-gamehost/tests/ai_ward.rs` plays it out
against the real engine.

**A pact is a counter paid for next turn.** Pact of Negation's delayed
`Effect::PayManaOrLose` used to refuse the cast outright. `policy::spell_score`
now casts it as a counterspell on two further conditions: every mana source
this seat has, untapped again, makes the price (`pays_next_turn`, CR 502.3),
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
(`a_colour_named_in_a_payment_window_keeps_the_price_payable`). It used to be
answered for the spells in hand, so under `{3}{U}{U}` owed a Hallowed Fountain
named white, the Islands left could not make both blue, and the seat lost the
game it had agreed to pay for. Before that fix, casting pacts cost SHARP,
EXPERT and STEADY four to five points on the allytifact–victory pairing
against never casting them; after it, every profile is within two points of
never casting them (360 games each, 29.09.2026).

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
on its own turn a creature that cannot attack yet, then the smaller body
(#224). `policy::spell_cost` subtracts no convoke help (it does for delve), so
the planner aims only at a convoke spell its lands could pay whole (#246). It
still casts one the moment the engine offers it, and the engine counts the
creatures: over four Plains and two Clerics, Clever Concealment is cast off two
Plains, and both Clerics pay the `{2}`.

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

An agent is never handed the game log (#262). The host sends log lines only
to a seat answered over a socket, never to an AI chair or to a chair the house
holds for an absent player
(`session::tests::a_seat_the_house_answers_is_never_told_the_log`). What an
agent knows of the past is what its view shows now.

**The house plays as a team, and teammates show each other their hands**
(owner, 10.11.2026). This replaced #265's rule that no agent is handed a
teammate's hand. What a house chair is shown is still only what a player in
its chair could be shown, by a share the table's `HandSharingRule` permits,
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

Measured on 10.11.2026 (commit a83eca936's selfplay build, CPU):

- *Exercised.* Over 40 two-against-two tables on the five house decks,
  every chair `sharp` (`session::tests::team_exercise`, run by hand), a
  teammate's hand was in view at 122,379 of 125,453 house decisions
  (97.5 %), and the answer differed from the frozen reference's in the same
  chair at 39 of them (0.03 %), every one with a hand in view. Per deck the
  share in view was 95.8–99.2 % (Victory 95.8 %), and the answers changed
  2 (Victory, maik) to 23 (schwarzrand) times.
- *Worth.* eval4 `--random-policy`, house against house on the campaign's
  test decks (`decks-20261107c`, constructed), 512 deals per format and run,
  `sharp` against `sharp-2026-11` and swapped, read by `house_duplicate`,
  which counts each game once: eval4 rotates the focal seat over a deal's
  seats with one seed, so a run repeats each game once per seat of a side.
  Two against two: 133 of 252 decided games (52.8 %, Wilson 95 % 46.6–58.9);
  team play turned 7 seeds (won from both sides) and lost none. Three against
  three: 85 of 168 (50.6 %, 43.1–58.1); 3 seeds turned for it, 2 against.
  Small, as the 0.03 % says it must be, and in its favour where it shows. No
  deck stands out; the constructed test decks hold no Victory (a Commander
  deck), so Victory's team play is measured above only by how often it is
  exercised.

## When an instant is cast

The house used to cast every instant at the first priority it held one it
could pay for: a Titanic Growth in the opponent's upkeep on whatever ranked
first, a Plummet in its own draw step. And `steady` kept the mana up for
any cheap instant once it had a creature, so a green deck holding a Titanic
Growth left two lands open instead of casting a creature, then threw the
Growth away in the next upkeep. Measured against `casual` on 10.11.2026,
`steady` with that hold-up switched off won more than with it (50.4 % to
48.4 %, test split, 512 duel rows).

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

Measured with eval4 (`--random-policy`, house against house, each game
counted once by `house_duplicate`, train split, 2048 duel rows, 10.11.2026):
`steady` against `casual` went from 48.2 % (generation 2) to 52.1 %, and
50.5 % with the old hold-up switched off.

Control piloting for `expert` (counter mana kept up with no creature of its
own, a small creature spell let through while the opponent holds cards) was
built and measured, and dropped: 49.8 % against `expert` without it in
constructed duels, and 48.7 % in Victory's commander duels (228 games on
round-robin pairings, the deck turned 5 seeds for it and 8 against). So a
counter is still cast on the first spell worth one, and a level keeps
counter mana up only once it has a creature.

## The order of its triggers

At a table the house is asked what order its triggers go on the stack in, like
any seat (CR 603.3b, `docs/protocol.md` §"The order of triggers"). It has no
opinion and answers with the order offered, which is the timestamps' order, so it
plays as it did before there was a question. So does a stand-in in a player's
chair, and a clock that runs out on a player.

