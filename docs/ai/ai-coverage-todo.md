# AI coverage as the card pool grows

[Documentation](../README.md) › Computer players

**What this is.** A checklist for testing a new rule with the house AI.
**For** card authors and developers changing how the AI chooses.

**In short.** Test the decision a mechanic creates. The house reads costs,
types, characteristics and effects. A stub can tell you the shape of a
deck but cannot show whether a strategy works.

## Choosing a test

Use synthetic engine fixtures to test an existing effect before a real card
implements it. Use real registered cards for casting, cost and interaction
tests as soon as they exist. A TODO is not a passing or ignored test.

For each newly implemented mechanic, add the smallest losing decision as a
regression first, then a real-engine game that reaches the resolution. Where
the client offers a new kind of choice, exercise it in the running client.

Every row's **Pool today** figure is read by
`crates/baylee-gamehost/tests/ai_coverage_guards.rs` out of
`baylee_cards::all()`, never by grepping card files, and the effect-level
ones descend through `Effect::walk` — so a count includes what a card does
inside a `Sequence`, in either half of a kicker clause and behind "unless you
pay". Measured 19.09.2026. The figures are prose here and assertions there:
a row printed by the pool asserts *more than none*, a row the pool cannot
print yet asserts *none*, and neither pins the number, because a row does not
stop being owed because a second card joined it.

**A figure above nought means the row is owed now, not that it is answered.**
Two rows are part-answered, and they say so in their own cell.

| TODO test | Pool today | Required scenario and assertion |
| --- | --- | --- |
| Full deck families | not a card shape | Paired seeds for aggro, control, ramp, combo, tokens, artifacts, enchantments, graveyard, mill and prison using complete implemented lists; report caps and refusals beside wins. |
| Commander pair rules | 12+ plain Partner; 42 non-plain Partner (`Partner with`, `Choose a Background`, `Doctor's companion`) | Paid, 21.11.2026: `partner_with_commanders_keep_separate_tax_and_separate_twenty_one_damage` and `choose_a_background_deploys_both_commanders_with_independent_cast_counts` in `ai_decisions/casting.rs` prove independent commander tax, independent 21 combat damage per commander, legendary Background eligibility (`leader_of`), and CR 702.124m `Time Lord Doctor` narrowing. |
| Planar die | 39 playable planes | Generation 42 uses the price and public position. The trained seat shares the rule. A learnt valuation of leaving a plane is open. |
| Mulligans with lands in play | Five basic lands per seat | Generation 42 keeps a landless hand with spells when the lands are already on the battlefield. |
| Commander identity changes | 3 controller changes, 4 token copies | Copy/control/zone changes preserve per-commander damage identity; a partner's damage never contributes to the other's 21. |
| Contextual counters | 2 Sagas, 2 suspend, 2 undying, 2 persist, 7 untargeted clock cards (`Infinite Hourglass`, `Kes`, `Lavacore Elemental`, `Scroll of the Masters`, `Soultether Golem`, `Time Bomb`, `Trenzalore Clocktower`) | Lore, suspend and the ±1/±1 payoff are done (#73, 23.09.2026): `tactics::clock_score` reads the sign off the card the counter lands on, proved by `a_lore_counter_goes_on_my_own_saga_and_never_the_opponents` and `a_time_counter_delays_the_suspended_card_that_is_about_to_cast`. Three cases stay open and are scored 0 rather than guessed: vanishing (where a time counter runs the opposite way from suspend; `Lavacore Elemental` and `Soultether Golem` place time counters only on themselves without targeting), the lore counter that would reach a Saga's final chapter (which is that chapter and the Saga's death at once), and custom counters (which mean whatever their own card says). All 7 reachable lore/time counter arrivals (`Infinite Hourglass`, `Kes, Evolving Telepath`, `Lavacore Elemental`, `Scroll of the Masters`, `Soultether Golem`, `Time Bomb`, `Trenzalore Clocktower`) place those counters on themselves without targeting and print neither `Suspend` nor Saga chapters, so `clock_score` is never reached for targeting them; `infinite_hourglass_counts_upkeep_pumps_all_creatures_and_allows_upkeep_removal` and `self_only_time_and_lore_counter_arrivals_never_target_clock_score` exercise their real-engine counter mechanics (#166). **The ±1/±1 half arrived with undying and persist on 23.09.2026** and is the counter whose side of the table the card decides: undying asks whether the creature had a +1/+1 counter on it (CR 702.93a) and persist whether it had a −1/−1 one (CR 702.79a), so the counter that helps everywhere else is the one that switches the return off on exactly that creature. `tactics::denies_a_return` reads the pair off the view's projected keywords — a granted undying is undying — and only the exact `+1/+1` and `−1/−1` kinds, because CR 122.1a makes each pair a counter kind of its own and a +2/+2 counter denies nothing. It is an exception inside the sign rather than a second `clock`: the benefit still decides the side of the table everywhere else. Both halves are pinned, and one alone would be satisfied by a second fixed sign — `a_plus_one_counter_does_not_go_on_my_own_undying_creature` takes the *smaller* of two of my own creatures, and `a_minus_one_counter_prefers_the_persist_creature_it_keeps_down` takes the *smaller* of two of theirs. |
| Proliferate and replacement effects | 60 infect/wither cards; proliferate & poison scoring active | Poison/proliferate half paid, 21.11.2026: `tactics.rs` and `proliferate.rs` score `Poison` as hostile and `+1/+1` as friendly, exercised in `proliferate_treats_poison_as_hostile_and_plus_one_counters_as_friendly` (`ai_decisions/time_counters.rs`); counter doublers/prevention/replacement ordering remain open for the replacement half. |
| Planeswalker survival | 10 loyalty faces | Blocking to keep a walker is done (#75): a creature worth less chumps when the block brings the damage below loyalty, never when the walker survives or dies anyway, and the seat's life first — `a_walker_that_would_die_is_chumped_for_and_one_that_would_not_is_not`, and through the engine `a_creature_blocks_to_keep_a_walker_the_attack_would_kill`. An attack that wins goes at the player past any walker, for every profile, and one that does not sends a walker only what kills it through every untapped blocker, the rest at the player (`combat::aim`, r001 #431): `an_attack_that_wins_goes_at_the_player_and_not_at_a_walker`, `a_walker_is_sent_what_kills_it_and_the_rest_hits_the_player`. Which loyalty ability a SHARP or EXPERT walker uses is priced on the board (29.09.2026, `worth`): each counter spent at 45, the effect at its best target, and the walker's exposure to what can attack it next turn, so a minus that brings it into reach costs half the walker and a plus that lifts it out saves as much (`venser_makes_the_team_unblockable_for_the_kill`, `elspeth_takes_to_the_air_for_the_kill`, `aminatou_flickers_home_what_was_stolen`, each beside its decline). NOVICE, CASUAL and STEADY keep the ultimate-else-largest-plus rule by design. Open: an attack split across two walkers or two players, a walker weighed against life points, loyalty-based prevention, static walker abilities, team blocks and multicolor protection. |
| Modal and multi-target effects | 10 modal cards | Choosing the mode is done (#93): a modal spell whose every effect sits under a mode is offered no normal cast (CR 700.2a), so the agent used to take the first printed one at every table. `filter::cast_mode` ranks the offered modes by what they reach, proved by `a_modal_spell_takes_the_mode_that_reaches_something` against Sheoldred's Edict and pinned the other way by `a_normal_cast_is_not_traded_for_a_mode`. It reads only what the engine has not already decided — a mode that needs targets was offered because they exist (CR 700.2a, CR 700.2b) — and only the three untargeted board sentences (`SacrificeFilter`, `DestroyChosenForPlayers`, `DestroyAll`); everything else is `None` and keeps the printed order. A fight's two targets are done (23.09.2026): each instance of "target" (CR 115.3) is its own question, marked by `DecisionContext::second_instance`, and `fight::fight_targets` answers it by what the fight would do — kill and survive, trade, or nothing — instead of by the spell's overall sign, which read Bridgeworks Battle's pump as a benefit and declined its "up to one" foe. Proved by `a_fight_names_the_creature_its_fighter_kills_and_survives` (including the decline against a 6/6) and `a_fight_names_the_fighter_with_a_fight_worth_having`. Open: other clauses served by different targets, and sacrifice and reanimation ownership. |
| Alternate resource engines | 11 treasure, 41 restricted mana (25.09.2026: Path of Ancestry and Boseiju left it, #232), 11 alternative costs, 430 cards with a sacrifice or discard activation cost (24.09.2026) | Treasure is spent (#223): a registry token's abilities come from its definition (`a_treasure_pays_for_a_spell_when_nothing_else_can`). Restricted mana is spent (#223) on a spell whose filter the view reads as a match: one restricted tap per spell, sent last, and its colour named for a spell it may pay for (`restricted_mana_pays_for_the_spells_it_names_and_no_others` through the engine; `restricted_mana_is_named_for_a_spell_it_may_pay_for`, `restricted_mana_is_not_counted_as_held_up`). The 4 whose filter names a chosen type are never tapped. Path of Ancestry and Boseiju, Who Shelters All print a rider and no restriction, so their mana is ordinary mana and they are ordinary sources (#232). The 4 free-with-commander alternative costs are taken over a printed cost the pool already covers (#223, `a_free_alternative_cost_is_taken_over_the_printed_one`); a pitch or an evoke keeps the printed cost when it is affordable. A cost that sacrifices, discards or exiles from hand is weighed (29.09.2026, `worth`): priced at what it gives up (a land by the mana it makes and the use it has besides, anything else by its material, nothing for a permanent already doomed) against the effect at its best target, and taken when the effect is worth more: `a_wasteland_is_spent_on_the_land_that_does_something`, `recurring_nightmare_trades_a_small_creature_for_a_big_one`, each beside its decline. Zuran Orb is still not fed Forests on turn 1 (#223, `a_card_is_not_given_up_for_a_small_gain`). Open: a second restricted source for one spell, restricted mana for an X or kicker price, a changeling read against a subtype filter (the hand card's printed subtypes); suspend and cycling from hand. For battlefield abilities, [the mana planner](../../crates/baylee-ai/src/activate/floating.rs) lets eligible sharp and expert profiles tap toward a fixed cost one source at a time. Test other activation costs, mana loops, life payments and untap engines separately. Prove progress and prohibit zero-cost repetitions. |
| Variable costs | 26 X costs, 1 cost reduction, 3 convoke/delve | Convoke and delve are done (#74), and each half was checked by removing it rather than by reading it. Convoke is answered from the engine's own offer (`convoke_pays_with_the_offered_permanents_instead_of_targeting_one`), with only as many taps as the floating pool leaves unpaid, the least useful first (#224: `a_convoke_answer_taps_only_what_the_pool_leaves_unpaid`, through the engine `a_convoke_cast_the_pool_already_pays_taps_no_creature`); delve is a **price** before it is a question, and `policy::spell_cost` subtracts the graveyard the same way `casting::can_cast` does (CR 702.66a) so the agent reaches for the spell at all — that subtraction had no assertion and now has `a_delve_spell_is_priced_with_the_graveyard_before_the_first_tap`. Kicker and "you may waterbend" (2 cards) are done (#74): one `policy::kicked_price` floats the kicked price before the cast and answers yes only from the pool, proved by `a_kicker_and_a_waterbend_are_paid_when_the_mana_is_there`; the waterbend's help stops at its own `{6}` (#229, CR 701.67b), as the engine's question does. Open (#246): `spell_cost` subtracts no convoke help, so the planner never casts a convoke spell its lands cannot pay alone, and casts one they could as soon as the engine offers it, with creatures paying what lands could have; multiple X symbols, variable target counts, printed cost reductions, life-X sweeps and draw-X near deck-out. |
| Stack strategy | 35 counterspells, 5 copy, 3 redirect, 3 ward | Ward is done (#74), in all three places it arrives. It is **not** `Effect::PayManaOrLose` — that variant is Pact of Negation, whose rule has nothing to do with ward; ward is synthesised as a keyword trigger carrying `Effect::PlayerMayPayOr` (`trigger.rs`, CR 702.21). So it is priced when a target is chosen (`tactics::ward_priced`), answered by what refusing it would do (`policy::pays_tax`), and paid inside the window the yes opens (`policy::pay_owed`, CR 605.3a), with `ai_ward.rs` walking all three in a real game. A spell that can't be countered is no reason to cast a counter, and never the counter's choice while another is up (#243, `a_counterspell_is_not_spent_on_a_spell_that_cannot_be_countered`); the view marks it on the stack whether the words or a Cavern of Souls made it so. A counter is not spent on a cantrip, and among the rest names what is aimed at this seat's (#226, `a_counterspell_is_not_spent_on_a_spell_that_only_replaces_itself`); everything else is still countered on sight, and nothing holds a counter for a later threat. A redirect is cast only to save something of this seat's from an opponent's spell, and a redirect's or copy's new target is chosen by what the turned or copied spell means, a copy never where the original already is (#226, `a_misdirection_is_not_spent_on_this_seats_own_spell`, `a_turned_removal_spell_goes_to_the_best_creature_across_the_table`, `a_copy_of_this_seats_removal_is_not_aimed_where_the_original_is`). A pact is cast (29.09.2026) when every source this seat has pays its price next upkeep and the spell it counters outweighs that price; nothing is spent in the seat's own upkeep before the price is asked, and a colour named inside the window is named for the price (`a_pact_is_cast_when_next_turn_pays_it_and_the_spell_is_worth_that_turn`, `a_pact_is_not_cast_when_its_price_loses_or_outweighs_the_spell`, `a_seat_spends_nothing_in_its_own_upkeep`, `a_colour_named_in_a_payment_window_keeps_the_price_payable`). Open: counter wars, protecting a combo, holding a redirect or copy for a later spell, turning an opponent's gift onto this seat's. |
| Hidden-zone decisions | 87 library searches, 1 wish | Scout refresh after shuffle, reveal, wish and sideboarding; never reuse a prior hidden object handle to issue an action. |
| Transformation and alternate zones | 120 compiled two-face cards (see #115), of which 82 print a land behind a non-land front; 2 adventure, 1 disturb; 3 granting flashback, 13 entering as a copy (24.09.2026) | Part-answered (#76, #227). The **land** face is read: `policy::plays_as_land` asks the engine's own rule for the land drop (`CardDef::land_faces_from_hand`: a modal back, CR 712.9, never a transforming one, CR 712.6a) rather than the face that is up, so a hand of modal double-faced cards is no longer mulliganed as landless and one is no longer discarded as a spare spell. The **cast** faces are not: `filter::cast_mode` takes the `Normal` option whenever one is offered, so an adventure or an MDFC back is cast only when the engine offers nothing else — pinned by `an_adventure_is_offered_and_the_agent_takes_the_printed_front`, because choosing between them needs a value model this crate has not got. A **clone** copies the candidate with the most copiable value, whoever controls it, and not a legendary one of its own unless the copy stops being legendary (#227, `a_clone_copies_what_is_worth_having_twice`); lands tie on that value. A copy's abilities are read off `rules` and priced as the original's (29.09.2026, `sea_gate_loremaster_draws_one_for_each_ally_and_so_does_its_copy`: Sakashima of a Thousand Faces, Machine God's Effigy or Phantasmal Image as a Sea Gate Loremaster). A card **given** flashback is tapped for and cast from the graveyard, at the price `PublicObject::flashback` names (#242, `a_graveyard_card_with_flashback_is_tapped_for_and_cast`). Open: each playable face chosen on purpose, and with it Dash over a Normal cast (Ragavan) and Escape beside another graveyard permission (Uro under Muldrotha, cast for its mana cost and then sacrificed), both arriving with `c42/cards-library` and both taken as `Normal` because `filter::cast_mode` takes `Normal` whenever it is offered; disturb, printed flashback (no face has it written: `no_face_that_prints_flashback_has_it_written_yet`), which card a grant goes to, meld and copied abilities, once available in the relevant deck. |
| Full-game lookahead | not a card shape | Responses, combat triggers, replacements, alternative wins and combo sequencing. The current bounded combat search does not simulate these. |

**Priced granted mana remains an AI limitation (23.10.2026).** Basal
Sliver grants every Sliver "Sacrifice this permanent: Add {B}{B}." The
recipient is the permanent sacrificed; the grantor need not be sacrificed,
and there is no tap cost. Forgotten Monument grants other Caves you control
"{T}, Pay 1 life: Add one mana of any color." Rain of Filth temporarily grants
lands you control "Sacrifice this land: Add {B}." All three are valid mana
abilities with a price beyond a tap. `PublicObject::granted_mana` and
`GrantSource::mana` deliberately withhold them under `tap_only`, because
`GrantedMana` cannot carry those prices. The legal paid activation remains
available to the player. Without projected mana, the AI's `policy::sources`
and `policy::remaining_sources` cannot plan these grants. Supporting them
still needs a price-aware projection and planner; naming them in the guard
does not close that debt or promote Basal Sliver's `Generated` coverage.
`view::tests::grants::granted_mana_refuses_a_priced_grant` builds the Basal
Sliver and Forgotten Monument boards, checks both projection fields and the
legal offers, then pays the structurally discovered sacrifice grant on
another creature: only that recipient leaves, its grantor stays, and exactly
two black mana arrive with no stack item. The existing engine card test
`engine::card_tests::instants::mv_1::rain_of_filth::rain_of_filth_grants_each_existing_controlled_land_a_temporary_sacrifice_mana_ability`
in `crates/cards/testkit/card_tests/instants/mv_1/rain_of_filth.rs`
provides Rain of Filth's board evidence: a granted land is sacrificed for
exactly one black mana with no stack item, opposing and later lands receive
no grant, and the remaining grant expires. This engine test covers the paid
activation, not the gamehost projection. Alchemist's Talent (admitted
17.12.2026) grants its Treasures `{T}`, sacrifice: two mana of one colour from
level 2; `enchantments::classes::mv_4::alchemist_s_talent` in
`crates/cards/testkit/card_tests/enchantments/classes/mv_4/` pays it on a
real board (exactly two mana of the colour named, no stack item, the Class
staying, nothing from Treasure mana before level 3) and its level-3 damage to
each opponent at a table of three. The AI cannot plan that mana, because the
view withholds a priced grant from `granted_mana`: it reads only a Treasure's
own one-mana tap. Lotus Ring (admitted 22.12.2026) grants its wearer `{T}`,
sacrifice: three mana of one colour, paid on a real board by
`artifacts::mv_3::lotus_ring`; the AI cannot plan it for the same reason. The exact membership guard
`no_granted_mana_ability_charges_more_than_the_tap` now names Alchemist's
Talent, Basal Sliver, Forgotten Monument, Goldspan Dragon, Lotus Ring, Ninja
Pizza, and Rain of Filth; every additional name owes real-board
paid-activation evidence and a documented limitation.

Two mechanics the table names have **no figure and can never get one from
this pool**, and the reason is the DSL rather than the card list: there is no
`Effect` for proliferate or handle for meld. A probe for either would assert
nought against a population that cannot change, which is a green test
measuring nothing. What has to move first is the vocabulary, and the day it
does the probe becomes writable — so they are named here and in the test's
own header rather than given a cell.

Madness no longer belongs in that paragraph. `FaceDef::madness` exposes the
reader's supported costs, and the pool guard counts them. The house prices
and answers the alternative-cost choice through `DecisionContext`, with
`ai_madness.rs` driving a real engine game through the gamehost, including
payment and resolution. That closes the previously uninstrumented handle; it
does not claim that every Madness card or every broader alternate-zone AI
decision is complete.

Infect, wither, and proliferate are now active in the pool (60 infect/wither
cards) and guarded in `a_mechanic_the_pool_already_prints_is_owed_now_and_not_later`
by `proliferate_treats_poison_as_hostile_and_plus_one_counters_as_friendly`.

**A row closes by injection, not by reading.** #74 was five behaviours that
all looked covered. Each was removed in turn and the suite re-run, and four of
the five were caught by a named test within seconds. The fifth — the delve
discount in `policy::spell_cost` — was removed and **the whole suite stayed
green**: the spell was priced at its printed eight, no mana plan existed for
it over two Islands, and the agent passed a turn it could have dug on, with
nothing to say so. The test beside it, `the_delve_question_is_a_cost_and_the
_agent_pays_it`, covers the *answer* and reads as though it covered the price.
That is the shape to expect here: a green row where one clause of it is
load-bearing and unasserted, hidden behind a neighbour with a similar name.

The sweep that followed took the rest of the rows the same way: 17 injections
over two batches, 3 of them controls with a known answer so that "nothing went
red" could not be a broken harness, and all 3 fired. Ten of the fourteen
behaviours were caught by a named test. The four that were not are worth
keeping written down, because they are three different things and only one of
them is a missing test:

- `filter::modal_modes`' refusal of two mode lists is **unreachable**, held
  by `no_pool_face_states_two_mode_lists`, and its own header now says so.
- The granted mana ability is read in **two** places — `policy::sources`
  turns the engine's offer into a tap, `policy::remaining_sources`
  manufactures that offer out of the battlefield so a colour can be priced
  before anything is tapped — and neither read was asserted. They are now one
  test asked from both ends, because two independent assertions both stay
  green while drifting apart, and the drift is the defect: a land the planner
  counts on and the engine then refuses.
- `search`'s refusal of a menace block with exactly one creature stayed green
  for a third reason again: the rule is live and no test, and no obvious hand
  scenario, puts it in the position of *deciding*. Against a 4/4 menace with
  two 2/2 blockers the search picks the gang block on its own merits with the
  rule removed. A 2/6 menace against a 6/6 and a 2/2, where one blocker
  strictly dominates, is the scene that separates them. #157 carries it,
  together with the finding beside it: `combat::choose_blocks`, the
  `lookahead == 0` path, has no menace rule at all.

  That sentence is as true after #156 as before it, and what changed is the
  **cost**. `combat::can_block` used to ask `state.combat.blockers_of(attacker)`
  before anything was recorded, so menace read as plain unblockable and the
  engine offered such an attacker to nobody — the missing rule was dormant,
  and an injection removing it stayed green because no game reached it.
  `cef30070` fixed that reading, and the offer now names a menace attacker
  wherever two creatures could legally block it. The same missing rule is
  now three of the five profiles (`NOVICE`, `CASUAL`, `STEADY`) answering
  with one blocker, which `Engine::declare_blockers` refuses **whole** rather
  than per pair: every other block in that declaration is lost with it, and
  for an AI chair nothing answers on its behalf — `Session::pump` passes
  priority only when the refusal came at a `Pending::Priority`, and a
  `ChooseBlockers` is not one, so it returns without advancing that question.
  No clock expires either; that one is for seats answering over a socket.
  Whether a later `pump` recovers is unmeasured (#180). #157's
  `enforce_menace` is what stands between that and a stalled table, and it is
  load-bearing rather than defensive as of that commit — a statement about
  code that exists, since the shallow path already reads menace off the
  view's projected keywords at `combat.rs:315`.

So a row that survives its injection has three readings and they point
opposite ways — the rule is dead, the test is missing, or nobody ever built
the scene where the rule decides. Name which one before writing anything.

**Every cell names its instrument, and that is the harder half.** A figure
here answers whatever the probe behind it asks, which is not always the
question the row's own sentence asks — and a wrong answer of that kind
arrives with a green test behind it. Four of the sixteen rows written for
this column were caught doing it, and none of them was caught by measuring
more carefully:

- *treasure* read two of the seven `Effect` variants that carry a token and
  returned 5 where the pool makes **6**; the seventh arm was Fountainport's.
- *a sacrifice, discard or exile cost* asked `additional_costs` and returned
  3, of which exactly one prints a non-mana part at all — and it is a
  `PayLifeX`, so the cell had **no members of its own category** and still
  read as populated. The row's sentence is about an **activation** cost, and
  that is **361 cards** (382 abilities, 383 parts: the units differ and the
  row asserts on cards).
- *flashback* returned 3 and no card in this pool has flashback: those three
  grant it to somebody else's card, which is a different test to write.
- *a second face* counts `faces.len() >= 2`. The printed figure is 121 and
  what a client wants is the ~107 with a separate back image, because an
  adventure prints both halves on one physical face. #115 is open on the
  predicate; the cell says which number it is until then.

Every number above was measured rather than recalled, and that is not a
formality. Eleven figures in the first draft of this column were written from
memory and **eight of the eleven were wrong** — Sagas as 1 where the pool has
2, modal cards as 63 where it has 10, two-faced as 116 where it has 120,
adventure and disturb as 8 where it has 3. The three that happened to be
right are the reason this is worth saying out loud: a recalled count reads
exactly like a measured one, and being right about some of them is what makes
the rest believable.

Security tests must continue to reject scouting by a human, an invalid seat,
a human driving an AI chair and an AI standing in for a disconnected human,
and to hold every level but `seer` to its own deck (`tests/fair_house.rs`).
Scouting must leave human views and print-table disclosure unchanged.
