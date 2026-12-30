## The frozen reference: `sharp-2026-11`

Training measures BayleeAI against `sharp`, and the house is meant to get
better, so the benchmark is frozen apart from the level (owner, 10.11.2026).
`AIProfile::SHARP_2026_11` is `sharp` as it played on 10.11.2026, its
constants written out rather than borrowed from `SHARP`, and
`AIProfile::REFERENCES` names it `sharp-2026-11`. A player never sees it:
`AIProfile::named`, which the lobby, the gateway and the client ask, knows
only the levels of `NAMED`. The tools that measure take both lists through
`AIProfile::lookup` and `resolve`: `eval4 --against`/`--baseline`, `arena`,
`league` (`house:sharp-2026-11`), `selfplay --profiles`, the collector's
`house:<level>`, `ai_match` and `baylee-seat --level`. Today it plays exactly
as `sharp`; a run that is to stay comparable after the house moves names it.

The constants are half of a profile; the other half is the code they drive,
and `crates/baylee-gamehost/tests/reference_profile.rs` pins that. Six
tables (the scoreboard's duels on the house decks, and one two-against-two
table, whose answers read teams) are played from the start with the
reference in every chair, seated as the benchmark seats it: `Session::new`,
`describe`, fair scouting, the house answering through `pump`. Every answer
is in `tests/reference/sharp-2026-11.json` with the public table after it
(the record's `seen`, the same on every build), and the fixture's FNV-1a
answer hash is over all of them. The test reports the first difference as
one of two things: the reference answered differently with the same table
before it, or the same answer led to a different table (the engine moved).

So a change that means to make the house play better goes behind a profile
field the reference does not set, and the test stays green. That field is
`AIProfile::generation`: every level plays `AIProfile::GENERATION`, the
reference `FROZEN_2026_11` (0, which is also what a profile written before
the field reads as), and a change says the generation it arrived in and
asks `profile.plays(...)`. The generations so far:

1. `TEAM_PLAY` ("The house plays as a team, and teammates show each other
   their hands", above).
2. `EXACT_SPELL_X`: an X that must equal a target's mana value is planned
   for a spell on the stack as for a permanent (Spell Blast announces an X
   some spell has, or is not cast).
3. `INSTANT_TIMING`: a level that manages its open mana casts an instant
   at its moment and keeps mana up for a counterspell (§"When an instant
   is cast").
4. `RACE`: `expert`'s attack search prices damage by the life it leaves
   (§"What the search means").
5. `ABILITY_MANA`: `sharp` and `expert` make mana for an ability worth its
   price (§"Mana for an ability", above).
6. `SEER_DRAWS`: `seer` mulligans by the draws it is told (§"Fair by
   default, and the one level that peeks").
7. `FORESIGHT`: a level tries its options in forks of the game before it
   answers, where its host can fork and the table switches it on
   (§"Foresight"). A level at an earlier generation has no tier
   (`AIProfile::at_generation`), and every level's answers at generation 6
   are pinned beside the reference (`tests/generation_pins.rs`,
   `tests/reference/generation-6.json`), so a measurement against
   `<level>:generation=6` plays the level as it was.
8. `SPELL_ROOTS`: a priority search also tries each spell the seat's mana
   pays for while it is cast (§"Foresight").
9. `BOUNDED_SEARCH`: a level bounds its own search (§"Foresight", "The
   bound"). The searched answers of `expert` at generation 7, the
   trained AI's house teacher, are pinned
   (`tests/reference/foresight-generation-7.json`). The pin was re-recorded
   on 13.11.2026 after the wishlist cards expanded the fair prior: at the
   diverging public position its eligible pool grew from 2,376 to 2,382
   cards. The same world seed consequently dealt different hidden cards.
   This is the documented registry input to a fair search, not a policy
   change to hide behind a later generation.
10. `FULL_CASTS`: the house pays through the planner the client, the seat
    and the trained AI's menu share (`baylee_ai::spend`; `policy/full_casts.rs`):
    restricted mana where the engine names it for the payment (CR 106.6), a
    Phyrexian symbol with 2 life where no mana pays it and the seat keeps
    more than six life (CR 107.4f; the question whether to pay one with life
    is answered no where the mana floating and the untapped sources pay the
    whole cost), every counter of a counter-paid mana ability, a permanent
    whose own tapping ability waits for mana kept untapped (the second
    Rishadan Port), a conversion beside restricted mana. And it taps for a
    card it may cast from exile or a graveyard at the price the engine names
    for each way (`LegalActions::cast_ways`): an Adventure's creature, a
    foretold card, a permission's card, a disturb face, each scored as the
    face the way puts on the stack. Before it such a card was cast only
    where its mana already floated (`docs/observed-faults.md` 70, 72, 73).
11. `TARGET_SIDES`: a spell is aimed at the side it helps or hurts
    (`sides.rs`). This seat's own Aura goes on the creature its statics do
    the most for (a Holy Strength on its own creature, a Pacifism on an
    opponent's); before it an Aura's attach read no side and went on an
    opponent's creature first. And a spell is not cast where every target it
    could name is on the wrong side: an Aura no creature gains from, a spell
    that helps what it targets with no target of this side, one that hurts
    with none of another side (a Broadside Barrage with only this seat's
    creatures to hit).
12. `EQUIPMENT_AND_X`: an Equipment's statics are read inside the
    `And(creature, attached to the source)` most of them are written with,
    so an equip is worth what it gives (it read as nothing, and was never
    paid for); and an instant or sorcery with X in its cost is not cast at
    X = 0.
13. `QUIET_DRAW_STEP`: nothing is begun in the seat's own draw step with
    nothing on the stack. A level that keeps no mana up cast its instants
    there on sight, and no search could weigh them: the engine forks nothing
    while the turn's first draw waits for its miracle check, which is the
    whole of that round (8 % of novice's searched questions were refused
    so).
14. `TIMED_INSTANTS`: every level casts an instant at its moment
    (§"When an instant is cast"), not only one that keeps mana up. `novice`
    and `casual` still keep nothing up and tap out for what they cast at
    sorcery speed; a combat trick is no longer cast on sight.
15. `SEER_HANDS`: `seer`'s forks keep the hands it is told (§"Foresight",
    "What is hidden in a fork").
16. `NOISE_BAND`: a level's noise is at most ±400 milli-units
    (`AIProfile::noise_milli`). Noise is there so that players cannot learn
    to exploit a level, never to weaken one, and `novice`'s ±800 was twice
    any other level's.
17. `CARD_SKILL`: `casual` reads its cards as `steady` does
    (`AIProfile::card_skill`): it plans its colours, checks its opening hand
    for an early play, and reads what it scries, surveils and keeps.
    `novice` keeps every opening hand, the ladder's lowest card skill; a
    step for it too lifted it to 67 % against its generation-6 self and left
    it level with `casual` (51 %, `docs/proposals/house-ai-strength.md` §8).
18. `TOKEN_AND_EXILE_CHOICES`: private exile selection values the chance of
    gaining one castable card and selects a card with a permitted prospective
    face. Token-counter valuation carries the preceding token count through
    conditional clauses; graveyard copies read the selected public graveyard
    and apply copy exceptions, including Grist's 1/1 bodies. Vivien's −2 and
    Grist's +1 and −6 therefore use the ordinary ability valuation instead of
    its unread-text fallback. Old generations keep their prior choices.
19. `CHOSEN_AND_LINKED_FILTERS`: a source's public chosen card type, chosen
    colour and linked exile are read; the original Tower contract
    (`AIProfile::TOWER_EXPERT`) is frozen here.
20. `PAY_LIFE_ACTIVATION_MANA`: the Tower life workshop's policy
    (§"Original Tower supplies").
21. `OPTIONAL_TOKEN_SATURATION`: the Tower token workshop's policy.
22. `RUN_EQUIPMENT_MANA`: the Tower run equipment's policy.
23. `RENEWABLE_RUN_CHARGES`: the runic catalog's policy. Each of 20 to 23
    is a Tower contract's frozen generation. The named levels skipped them
    while `AIProfile::GENERATION` was 19; generations are cumulative, so
    from 24 they play them too.
24. `SOUND_ROOTS`: a search tries only what its level's own reading could
    mean (`HeuristicAgent::foresight_candidates`). A cast that reading calls
    wasted is no candidate (`wasted_cast`: every target on the wrong side, a
    removal with nothing to take, a sweep or a mode that gains nothing, an
    instant outside its moment), nor an ability it reads as worth nothing
    or less, nor a bounce land with no land to return; and passing is no
    candidate while a land worth playing waits in hand (the leaf weighs a
    card in hand and no land, so a search found reasons to skip a land
    drop). A spell or an ability is tried, beside the level's own target, at
    the others on the same side of the table, the most valuable first
    (`foresight_targets`); before it, at the first four the engine listed.
25. `SIZED_SWEEPS`: a sweep sized by X is paid at the X that gains its side
    the most, the smallest such, and not cast where no X gains anything
    (`best_sweep_x`); a rider beside the sweep and a bound of "mana value X
    or less" are read.
26. `LAND_COLOURS`: a land searched for is the one whose colour the hand
    waits for (`land_colour_need`).
27. `HAND_DISCARDS`: a discard gives up the card the seat misses least
    (`discard_least`): a land past the sixth on the table and in hand, then
    the spell furthest out of reach. A spell's or an ability's discard,
    which the engine asks as a plain choice, was answered with the oldest
    cards in hand.
28. `PAID_UPKEEPS`: a price whose refusal has the seat sacrifice another
    permanent of its own is paid (Demonic Hordes).
29. `FIRST_STRIKE_TRICKS`: a trick on a lone blocker is read through the
    whole exchange, first strike included.
30. `SIDE_READS`: a target is chosen by side for effects the shared reader
    (`baylee_engine::target_side`, which the trained AI's encoder also
    reads and which therefore stays as it is) has no sign for: a
    regeneration shield, a body set to a size, a permanent made a creature,
    a discard, and a spell's second target by what the spell does to that
    target alone (`sides.rs`: `sided_meaning`, `side_of`).
31. `WHOLE_BURN`: damage divided as its caster chooses that finishes no
    creature goes whole to an opponent, or whole to the best creature.
32. `CLASS_UPGRADES`: Class upgrades have their own valuation and can be
    funded from unpaid offers. Older generation searches keep the position
    encoding they originally used to seed sampled worlds, including the
    former representation of Class levels.
33. `STATION_ACTIVATION`: Station activations (`TapOther` with
    `Amount::TappedPower`) are valued up to their charge threshold, tap the
    highest-power helper, and allow summoning-sick creatures to pay `TapOther`.
34. `UNTAP_HOLDS`: the attack search's counterattack leaves out a tapped
    creature an effect keeps tapped through its controller's next untap step
    (`PublicObject::does_not_untap`, view 115, CR 502.3), as after Ojutai,
    Soul of Winter's trigger or a Paralyze. The search positions of
    generations from 32 hash the current view and so now carry the flag;
    the frozen ones before 32 keep their own encoding without it.
35. `GRANTED_FLASH`: a card an effect lets the seat cast as though it had
    flash is tapped for and cast where the engine offers it outside a
    sorcery window, and timed as a flash card is (§"When an instant is
    cast"). Before it the house cast an Equipment beside Sigarda's Aid in
    its own main phase or not at all.
36. `MANA_NET_P7`: no policy change. The house pays its mana with the
    Mana-AI's P7 net (`mana-v3-p7.bmn`, sum `a96ddc40ac4adb46`) where its
    host's `BAYLEE_MANA_PAYMENT` says `net`, the default. The net is part of
    how the house plays, so a new net is a new generation:
    `baylee_ai::mana::house::NETS` pins each generation to its net, and its
    test fails while the shipped net is not the newest row's. A host set to
    `heuristic` or `off` still says generation 36; Tower's frozen
    generations are not covered.
37. `RING_BEARER`: the Ring is read off the seats (`SeatView::ring_bearer`,
    `ring_temptations`, view 118, CR 701.54c). In every combat reading a
    Ring-bearer can't be blocked by a creature with greater power, and from
    the third ability on a creature that blocks it counts as lost. A filter
    that asks for a Ring-bearer on the battlefield and an amount that counts
    how often the Ring tempted a player are answered. The mana net is still
    generation 36's.
38. `PERMANENT_MARKS`: the marks a permanent carries are read
    (`PublicObject::marks`, view 118). An ability that harnesses its source
    (CR 701.64b), solves it (CR 720.3b) or makes it monstrous (CR 701.37b) is
    worth nothing once it is, so its price is not paid a second time, The Soul
    Stone's creature among it. A filter that asks for a monstrous, renowned,
    saddled or solved permanent is answered. The mana net is still generation
    36's. `SPLIT_FINDS` shares the number: asked which of the cards another
    player searched for go where (Intuition, Gifts Ungiven, Truth or Tale), the
    house leaves that player the least of them; before it the house answered as
    if they were its own.
39. `GOADED_MARK`: goaded is among the marks a view tells, and a filter that
    asks for a goaded creature is answered. The mana net is still generation
    36's. `COMMANDER_COMES_BACK`: a commander in exile that returns to the
    battlefield by itself (Flickerwisp, Venser) stays there; before it the
    house always put it into the command zone.
40. `UNCOUNTED_PUMPS`: a pump by a number that is not on the card ("double
    target creature's power", "+X/+X, where X is the number of …") goes on
    the side its sign says. The shared reader counted such a number as zero
    and named no side, so the question fell to the opponents' permanents:
    every level put Might of Alara and Unleash Fury on the opponent's
    creature, and cast them where that was the only one. `MODE_SIDES` shares
    the number: a mode whose every target is on the wrong side is no reason
    to cast a modal spell and is not chosen beside a useful one, as a spell
    without modes was judged since generation 11. The mana net is still
    generation 36's.
41. `FULL_DISCARDS`: an effect's discard is again the card the seat misses
    least (`HAND_DISCARDS`, 27). That rule waited for a question without a
    kind; from rules revision 1 on the question says "discard", the house
    took it for a rummage and named one card, and the rest was made up in
    the order of its hand (`held::refit`), its best card as readily as its
    worst. `novice` reads no cards and gives the first ones, as before. The
    sweep over every card (`every_implemented_card_survives_a_game_*`) meets
    the fault with 107 cards and did not say so, because it played revision
    0; it plays the newest revision and 0 now. The mana net is still
    generation 36's.

Generations 24 to 31 were built on 12.11.2026 as 18 to 25, on a base whose
newest generation was 17 (`CARD_SKILL`), and renumbered in the same order
when main had taken 18 to 23. Every number measured before the renumbering
names the old numbering: "generation 25 against generation 17" there is
today's 31 (without 18 to 23) against 17.

Only a change
that has to move the reference, such as an engine or card fix that changes
these games, re-records it, in a commit of its own that says why:
`BAYLEE_REFERENCE_RERECORD=1 cargo nextest run -p baylee-gamehost --test
integration reference_profile`. A frozen runtime (`--builds`) stays the way
to compare numbers across builds; the fixture is what keeps the reference
from drifting by accident between them.

One change reaches the reference on purpose: **the stall guard**
(`baylee_ai`'s `stall`, owner 10.11.2026). A cast or activation the engine
cannot finish (an X that leaves no legal target, a cost that cannot be
paid) is taken back, and the game is where it was. A deterministic house
asked again from there gave the same answer, and the game went round until
eval4's 5,000-answer cap ended it: the campaign's capped pairings were
these loops (Spell Blast at an X no spell had, a seat's Kaervek's Purge at
X 0). Each agent now remembers its last priority action and the position
it gave it from (`StallMemory`, shared by its clones and kept by
`HouseMind` across the agents it builds). Asked again from the same
position, it would give the same action only because the engine took it
back, and it passes instead. A position the house acted from does not
come back once the action stands, so the guard changes no game that ends,
and it is a loop guard at every level rather than a strength change. The
pinned answers are unchanged. `tests/stall_guard.rs` replays the start of
one capped game (`stall/purge-x0.jsonl`) and asks the house as the seat
was asked then; without the guard it casts and is taken back until the
test's cap.

