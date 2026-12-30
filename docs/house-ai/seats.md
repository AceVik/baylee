## Hidden teams

The house uses the public opponents at each decision. Everyone face down
is an opponent, even someone allowed to show a hand. The host can share
hands using public permissions. A player who leaves gives the house no
new information about their team. Simulation forks are refused and live
reasoning stays off the wire.

## Star and Traitor

Star seats attack and aim removal at their two opposite seats. Their
neighbours can benefit from keeping a common opponent in check. In
Traitor each player follows the public sides. Only the player holding
the Traitor card plans to help the Baron before the reveal. That player
waits through the truce unless facing a threat of power or mana value
four or more, or either future partner is low on life. The choice favours
countering a play, then the largest opposing threat by power or mana value.
After a forced reveal the house takes the best opposing play immediately,
even during a truce. Passing would forfeit the action.

The engine refuses a Traitor simulation before copying state. Sampling
unknown libraries alone would still leave the search with the real deal.
The house uses its ordinary view-only decision in that case.

## Emperor

The house follows the engine's defender and target offers. While both
flanks are closed, the emperor can tap an idle creature and deploy it to
a general. Once a neighbouring enemy comes into reach the emperor keeps
creatures for defence. The decision uses the [public ring](emperor.md).

## Original Tower supplies

The runic catalog freezes Tower policy 23. A visible, typeless command-zone
source that actually has a charge-generating trigger has no persistent charge
opportunity cost; the ordinary effect valuation still decides whether to use it.
Finite healing potions keep their reservation cost. This reads typed abilities,
not item names, hidden decks or an authority-side strategy. Pure voluntary token
activations stop at the same 32-token strategic target as optional token payments.
Mandatory effects and human choices remain unrestricted. Policies 19–22
retain their previous behavior. Native tests cover a real charged activation,
an ample board and a still-legal manual continuation.

Global Tower packages freeze Expert's tactical search, mulligan skill, threat
handling and seeded noise, with `foresight = 0`. The additional host-load-adaptive
foresight scheduler used by ordinary Expert tables cannot be recomputed from
an immutable record on another gateway and is therefore not enabled here.
The reserved build identifies the exact policy implementation. Its strength
still requires measured full-duel balance comparisons before release.

The original Tower contract freezes policy 19. The life workshop uses policy
20 to fund fixed mana-and-life activations from the engine's unpaid-offer list.
The house reserves mana for interaction and prices the life using its ordinary
safety margin. It rechecks the offer and that margin after each tap. The ordinary
named profiles played policy 19 until generation 24 (`SOUND_ROOTS`); from
there they play every generation, policies 20 to 23 included (§"The frozen
reference").

The token workshop uses policy 21. At 32 own, unphased creature tokens, the
house declines an optional payment whose only reward is more own creature
tokens. It reads the effect and public board, never the item's name. Mixed
rewards, card draws and mandatory payments retain their existing evaluation.
For a token purchase below that target, the affordability estimate checks the
source's charge cost and whether the ability taps. It counts payable uses of
counter-only abilities, including when the source is tapped. Actual activations
still come from the engine's legal offer.
This finite strategic target lets a renewable token combination finish its
turn; it is not a game limit or repetition detector. Manual players can keep
going. Retained Tower generations keep their frozen policies 19 and 20.
Played native tests verify the house builds, stops and replays identically;
the threshold is an initial policy, not calibrated optimal play.

Tower potions use the existing activated-ability and color-choice paths. Their
stable registry identities carry their rules into human, house, trained and
language-model views. A healing charge is valued as a limited resource that
can be kept for a later duel: its current opportunity cost is 220 in the house
heuristic, so a five-life gain is declined at a comfortable life total and used
once life falls to ten or less. This is an initial tuning policy, not measured
optimal play. Ordinary card-counter costs retain their prior value.

The mana planner treats potion mana as priced and counts each remaining charge
once. It spends charges toward a reachable legal spell or ability, and answers
the ordinary color question. It does not spend them toward an unaffordable
spell. The view and trained features include command-zone supply objects with
their distinct definitions; no hidden deck information is introduced.

From generation 32, the house values a Class upgrade as unlocking an ability
and careful profiles make mana for it when the engine offers the unpaid
activation. Earlier profiles keep their previous valuation and only upgrade
when enough mana already floats. The engine applies the same Class rules
for every profile.

## Frozen challenge execution

The opponent finishes its simultaneous opening decisions before a human answer
is admitted. A human cannot race a worker's pump slice to change which decision
number the opponent sees. This is checked both on live input and on record
resumption; harmless interface settings remain independent of the policy seed.

An official Daily/Weekly preset carries `HouseRules::challenge_policy_seed`.
It is private preset/record data, never part of a player view or `GameStatic`.
It derives each opponent's policy stream independently of the shuffle seed and
of the public game ID assigned to a particular attempt. Ordinary games and old
records omit the field and retain their existing policy derivation.

A challenge has one human (seat 0), one house opponent (seat 1), no teams,
decision/reconnection timers, takebacks or time-extension votes. Profiles with
adaptive foresight are refused before setup. Scouting stays fair, and neither
stand-ins nor chair takeover can replace either participant. The policy reads
the count of accepted opponent answers, independent of the human's manual or
automatic priority passes. Live play and record reconstruction increment this
same counter. Resuming a challenge recomputes and checks the recorded house actions
to restore its internal memory; a mismatching policy cannot continue silently.
Central admission, scores and certification are separate host responsibilities.

### Fair by default, and the one level that peeks

Every level a player is offered plays from what its seat may see: its own
view, and its own submitted decklist, which a player knows too (owner,
10.11.2026). The one exception is `seer`, `expert` with its eyes open
(`AIProfile::SEER`, `Sight::Peeking`): the host tells it every opponent's
decklist and hand and the next three cards of every library. It is unfair
on purpose, it is listed last, every list of levels labels it so ("Seer
(unfair)", "Seher (unfair)": `i18n::ai_name`, which the lobby, the room
sheet, the offline picker and the seat roster all draw through), and no
table defaults to it. Before this, a hosted `sharp` read the opponents'
decklists and hands and a hosted `expert` the next three library cards as
well; a game the gateway or the engine server hosts no longer does, and
neither does an offline one.

Two places decide, one behind the other. The agent asks
(`HeuristicAgent::scouting_request`): every level its own deck, and its own
sideboard while it makes a wish; only a level that peeks asks for the rest.
The host answers (`scouting::request`): it checks the **current**
`SeatKind::Ai` and that chair's level, and a fair chair is told its own deck
alone whatever it asked (`own_deck_only`). `Session::set_fair_scouting`
holds even `seer` to its own deck, which is what evaluation and self-play
set, so a measurement never depends on hidden cards whatever it seats; a
hosted table never calls it, because its fair levels are fair without it.
To measure `seer` itself, eval4 takes `--seer-peeks`, which lets the level
that peeks be told what it peeks at and holds every other chair fair as
before; its summary says so (`seer_peeks`). A
profile built from the protobuf `AiProfile` message is fair, since the
message has no field for sight; a peeking profile is chosen by its name.
`Sight` reads as `Fair` from a preset or record written before it.

Human seats, human-driven AI chairs, disconnected humans' stand-ins and
invalid seats are denied outright. There is no public Session getter or
network message, the reports have no serialization, and neither human views
nor print disclosure change. Scouting is consumed for one decision and never
retained in the agent kept during a human takeover.

What proves it: `scouting::tests::a_fair_chair_asking_for_everything_is_told_its_own_deck`
(the host's check alone), `a_fair_level_is_never_handed_hidden_zones` (every
level's own request through the host), and
`tests/fair_house.rs`, where a hosted table deals the house two games that
differ only in what it may not see: the opponent's decklist, hand and
library (all Plains against half Llanowar Elves), with the opponent keeping
an empty hand and passing, so the public table is the same for ten turns.
Every fair level, and the frozen reference, answers both deals answer for
answer the same. `seer` does not (the control), and with the old rule
injected back (hands and decklists from `sharp` up, the host's check off)
the test fails at `sharp`'s 43rd answer, which is what the old hosted
`sharp` did.

A seat bridge plays from its socket's view, which carries nothing hidden, so
it cannot play `seer`: `baylee-seat --level seer`, a collector's
`house:seer` and the LLM seat's house fallback at that level are refused in
one sentence that names `expert` (`baylee_seat::house::level`). The LLM
seat's house fallback never peeked and plays as before.

Deck lists are analysed once at setup, by printed properties and DSL effects.
A level's own list sets its creature, draw and artifact priorities and its
tribe. `seer` alone also reads its opponents' lists, hands and library tops:
cheap creature density and interaction set its interaction priority, a known
opposing sweeper discourages committing a third creature, and known empty
threats release reserved mana. From `AIProfile::SEER_DRAWS` it keeps or
throws back an opening hand by the next three cards of its own library
(`keep_with_known_draws`): kept when those draws make two lands by its
second turn and three by its third, with a land and two spells in hand and
no more than six lands among the hand and the draws. Measured against itself
without it on the train split (2048 duel rows, 10.11.2026): 50.9 %, 67
seeds for and 50 against. A combat searched with the opponent's known trick
on the worst creature for it was tried and dropped: it changed 22 of 1,024
seeds, 11 each way. These are heuristic adjustments, not a
learned classifier or a complete combo planner. Reports carry card
identities without actionable hidden object handles.

Randomness is keyed by a **policy seed**, seat, choice sequence and object.
The same complete input replays identically. Sharp and expert use narrow
spell-score bands so equal options vary between games; proven combat lethal is
not randomized.

**The policy seed is not the game seed** (#87). It used to be: `Session::new`
and the harness both handed every chair `preset.seed` — the stream that dealt
the hands and shuffled the libraries — and this file wrote it down as the
rule. For a heuristic that only breaks ties that is untidy; for anything that
samples a belief it is a leak that no seat boundary catches, because nothing
crosses one. A sampler drawing from the stream that produced the hidden state
is correlated with the answer it is supposed to be guessing at. The invariant
is the clean form of it: *with the same authorized observations, the same
policy seed and the same budget, changing the real hidden state or the real
RNG cannot change the agent's answer.*

So `baylee_ai::policy_seed(game, seat)` derives it from what the whole table
can already see — the **public** game identifier a host tells every seat, plus
the seat number, under an explicit `POLICY_SEED_VERSION` that is hashed with
them rather than written beside them. It is FNV-1a and not `DefaultHasher`,
whose algorithm is stable only within one process: a recorded seed has to
survive a toolchain bump, because a replay reproduces the chair as well as the
shuffle. `Session::describe` is where the identifier arrives, once, before the
first socket, so that is where a chair stops playing with the no-identifier
derivation and starts playing with its own. The offline harness seats the
agents it was handed exactly as they were built; a fixture that wants its
chairs to differ says so with `with_seed`.
See [the coverage TODO ledger](ai-coverage-todo.md) for concrete tests to add as
new rules and complete deck families become available. Unsupported cards are
not counted as successful end-to-end coverage.

## The seated house

`baylee-seat --mind house` (the ladder's and the collector's `house:<level>`)
and the LLM seat's house fallback answer as the table's own house chair
does (owner, 10.11.2026). An in-process chair answers from the engine's
`DecisionContext` and the report of its own deck; a seat used to answer
from its socket's view alone, which measured about 8 points weaker than the
benchmark's in-process `sharp` (v6t campaign, L1s).

Now the seat is given both, from what a player at the table is given:

- **The decision context.** The table sends the asked seat a
  `DecisionNote` beside its question (`ChoiceRequest.context`,
  `docs/protocol.md` §"What a question is about"): which printed ability or
  mode asks, how far a resolving ability has run, the cast route, the X,
  the second instance of "target" and what the first chose, a clone's
  copy question. `baylee_ai::noted::Noted` rebuilds the context from the
  card registry. What the registry cannot give back (an ability a
  continuous effect grants, a reflexive trigger's body, a resolution's
  spliced operations) stays empty, as the in-process house leaves an
  ability it cannot read.
- **Its own deck.** The seat knows the deck it brought
  (`GameContext::deck`); `HouseMind` analyses it as the host analyses a
  submitted list and answers through `HeuristicAgent::act_with_own_deck`,
  the report a fair chair is handed in-process, built from the seat's own
  list. A seat that knows no deck answers without it.

Both `HouseMind` and eval4 `--house-as-seat` answer through one function,
`baylee_ai::noted::answer_as_seated`, which also strips the socket view as
`Session::agent_view` builds a house chair's (`seated_view`).

`baylee-seat/tests/seated_house.rs` holds the two to each other: at every
question of four hosted duels on the house decks, the seated house's answer
(from `view_for_with_context`, the question's note and the deck list) is set
beside the answer the table's own chair gave.
On 10.11.2026, over four duels (allytifact–victory, victory–maik,
schwarzrand–weltenbaum, maik–schwarzrand), the seated house gave the
table's answer at all 3,070 of its questions; with the view alone it had
given it at 3,028. The difference was all in questions a context explains:
target choices (68 of 68, from 30), numbers (2 of 2, from 0) and players
(2 of 2, from 0). Its own deck changed no answer the view alone missed in
these games. The test asserts at least 99 %, and more than before. At the
same questions it also answers a hostile note in place of the table's (a
card or token the registry does not hold, every index past its list, the
largest X, first targets that name nothing) without panicking: a note is
read within bounds (`Noted`, `docs/protocol.md` §"What a question is
about").
`tests/question_note.rs` holds the note to its rule over two duels and a
game of two teams: told to the asked seat alone, read back off the wire as
built, and naming no card outside the zones the seat sees. The view's own
tests (`view/tests/notes.rs`) cover a face-down source, a grantor and a
copy's card the seat is not shown, a token, a cast and a granted ability;
`tests/ai_mindslaver.rs` covers a controlled turn, whose notes go to the
controller; and the card sweep (`harness::play_report`) builds every
seat's note at every question.

