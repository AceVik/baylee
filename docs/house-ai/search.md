## What the search means

This is **public tactical search**, not whole-game determinization. It builds
combat positions from projected power/toughness, damage, keywords, and the
legal attacker/blocker offers. A root move is a set of attackers. The reply
tree assigns each blocker to no attacker or one eligible attacker. It resolves
first and double strike, deathtouch, indestructibility, trample, lifelink, and
gang blocks;
menace leaves with exactly one blocker are rejected. Changing one block
looks up that attacker's exchange in a bounded cache (through eight blockers)
and adjusts accumulated material, damage, and life gain. Death is checked at
each damage step: later lifelink cannot undo lethal first strike. Damage aimed
at a planeswalker is separate from damage to its controller. Commander damage
is evaluated per source, independently for every commander, and can require a
block even at forty life. Expert also preserves a blocker against lethal
commander retaliation. A proven lethal player attack takes precedence over
attacking a planeswalker, and so, for every profile, does one the
`breaks_through` estimate calls lethal. Node visits allocate no vectors; position vectors
are built once per decision and groups/results are fixed arrays on the stack. Counterattack
exchanges are also cached and stably ranked once; a leaf filters out dead or
unavailable blockers. Priority offers are borrowed instead of cloned.

Expert's retaliation is a greedy continuation from the surviving public
creatures, not a second full minimax tree. It includes untapped reserves that
cannot attack, such as Walls and summoning-sick creatures, and checks evasion
and two-creature menace blocks. Tapped opponents untap for this continuation,
and marked damage clears. Attack-side evasion remains an estimate; defender-side pairings come from the engine. Spell responses,
combat triggers, protection, replacement effects, and hidden draws
are outside this model. More than sixteen attackers or opposing creatures, or thirty-two available
retaliation defenders, uses the existing greedy fallback. Nonlethal planeswalker
damage and the sequencing of damage steps in the greedy retaliation remain
estimates. It does not sample guessed cards and pretend they
are observed. A full-game searching successor would need a view-derived belief
state and a determinization adapter; no live host `GameState` belongs in that
API.

A leaf prices combat damage to the defending player at 45 a point. From
`AIProfile::RACE`, expert's attack search prices it by the life it leaves
(`search::race_damage`: 90 a point while more than fourteen are left, 160
down to eight, 300 below), and the swing-back at three quarters of the same
price by this seat's own life, so the last points of a race are worth more
than the first and a low life keeps more at home. Its block search keeps
the flat price: priced by the life it leaves, a chump block outweighed the
creature at ten life while nothing threatened the seat. On the train split
(2048 duel rows, 10.11.2026) expert won 51.6 % against itself without these prices
and without `ABILITY_MANA` (59 seeds for, 26 against; with the prices in
both searches and no ability mana, 52.1 %, 65 for and 22 against); the
same prices on sharp, which has no
swing-back to set against them, 49.7 % against sharp without them.

Sharp gets 16,384 reply-tree nodes per decision, expert 262,144. A sharp
candidate gets at most 4,096; an expert candidate gets at most 196,608, enough
to finish a six-versus-six reply tree before considering its score. The budget
is larger at expert because evaluating a hard attack thoroughly is preferable
to discarding it after a shallow search.
A reply that already refutes an improvement prunes that candidate.
Only completely evaluated reply trees can promote an attack. If the budget
cannot establish that a candidate beats the greedy fallback, the fallback is
retained. A block choice keeps the best legal leaf visited. Every cutoff
returns an incumbent.
These are **node budgets**, deliberately not wall-clock cutoffs: timing an
answer out would violate the stronger requirement that the same complete input
always produce the same action. Latency is measured externally with
`cargo bench -p baylee-ai --bench decisions -- --quick`; time is never a
policy input. Custom profile horizons above two are capped.

## Foresight

From `AIProfile::FORESIGHT` (generation 7) a level has a foresight tier
(`AIProfile::foresight`), and where its host can fork the game it tries its
options in copies before it answers. The search is `baylee-gamehost`'s,
under its `foresight` feature (`session/foresight/`), and a table has to
switch it on (`Session::set_foresight`). The hosting builds have it (the
engine server and the client's own table, on the engine's `fork`), and since
12.11.2026 they switch it on: every hosted table, through the gateway and
the engine server, and every offline table a player starts, plays the house
levels with their foresight, within each level's generation-9 bound and the
host's (§"Foresight at a host"; the owner's conditions of
`docs/proposals/house-ai-strength.md` §7 hold: BayleeAI's fair-search probe
showed +7.4 points, and generation 9 bounds every search). A harness turns
it on itself (`eval4 --house-foresight`); the measurement and study hooks
around it (probes, kept questions, a clock of its own, `Session::fork_for`)
are gamehost's `simulation`, which only the training crates enable.

**What is searched.** Three questions, the ones the engine can fork
(`docs/engine-internals.md` §"Forking a simulation"): priority with nothing
begun (in the seat's own main phase with an empty stack; elsewhere only
where the level means to act, or an opponent's spell or ability is on top
of the stack), an attack, and a block. The candidates come from the
question's own offer (`HeuristicAgent::foresight_candidates`): the level's
own answer first, then passing, each spell (the dearest first), each land
and each ability, one per card; for an attack the level's declaration
beside all, none, and itself with one creature more or fewer, and for a
block the same around the level's blocks. With nothing floating at a
root, a spell with a cost is not castable but offered to be paid while it
is cast (`legal.payable`, CR 601.2g-h); from generation 8
(`AIProfile::SPELL_ROOTS`) each such spell the planner pays for from the
seat's sources (`HeuristicAgent::pays_for`: no X, and the taps found as the
level would find them, nothing held back) is a spell of the list too, cast
in the fork and paid there by the house that plays the chair on. Before
it, a priority search set the level's own plan, which begins with a tap,
only beside passing, lands and abilities, never one spell or one target
against another. A spell or ability that asks for exactly one target is
also tried at each of its first four targets, and the target chosen with
it is given when the engine asks. A declaration that beats the level's
own is tried against its own neighbours for two more rounds. Every
candidate is an answer the question takes (`Pending::answer_fault`).

**A world.** Each candidate is given in a fork of the game and the house
plays every chair on until the turn counter has advanced four turns, the
game ends, or 400 answers are spent. All candidates are tried in the same
worlds: the same deal of the hidden cards and the same future randomness,
from seeds derived from the chair's policy seed, a hash of what its view
shows, and the world's number. The level's own answer stands unless
another's mean value over the same worlds is more than 0.02 higher; then
the best is given.

**Who plays in a fork.** One model in every chair
(`HeuristicAgent::simulated`): `expert`'s heuristics at the searching
level's generation, with the searching chair's sides and sight, seeded
from the world. Not the real opponent: its level, its agent, its seed and
the analysis of its deck are not in a fork, so a search asks what a good house player would do in each seat and cannot
be fitted to the player who sits there. Not the searching level either: a
level's own heuristics give its own answer and every answer no search
takes (mulligans, payments, most choices); its tier says how hard the
search looks.

**What is hidden in a fork.** A fair level forks with
`DeckKnowledge::Prior`: the engine deals every other player's hand, library
and sideboard from a weighted list built from the seat's own view
(`baylee_ai::foresight::prior::public_prior`) and never reads the real
ones. The list supposes that a deck goes on as it began: the cards the
player has shown weigh most (twelve to the six that all the pool's other
castable cards share), two cards in five are lands (the lands shown, and
basic lands for the colours of the spells shown), and a player who has
shown nothing is supposed to play a deck like the seat's own. The seat's
own library is dealt from its own cards, which it knows. No chair but the
seat's is told a deck. `seer`, at a table that lets it peek, forks with
`Known` and keeps the table's deck analyses; from generation 15
(`AIProfile::SEER_HANDS`) its forks also keep every other player's hand as
it is, since it is told those hands, and deal only the libraries (with
`Known` alone each hand was dealt again from what its player hides, and
`seer` searched as `expert` does).

**The leaf.** The game's result where the fork ended; otherwise the
logistic of fourteen weighted counts read from the seat's view of the fork
(`foresight_features`, `LEAF`): each side's life in three bands, cards in
hand, creatures with their power, toughness and keywords, the mana value of
what is on the table, whose turn it is, and the race (how much of the other
side's life each side's creatures take in one attack). The weights are
fitted by `fit_leaf` (`baylee-train`) on positions the house played against
itself on the train split (`eval4 --leaf-log`), a logistic regression
without an intercept and with no weight below zero but the turn's, so that
a correlation (a flooded hand has many lands) is never a reason to hold
something back. The fit reports its log loss on whole games held out. The
value says who is ahead between two house players; nothing in it knows an
opponent.

A richer value was measured and does not stand (11.11.2026,
`docs/proposals/house-ai-strength.md` §6a). Forty-nine features in place of
the fourteen, the same weights fitted on the searching house's own games or
on pairs of worlds played to their end, boosted trees over the features, and
a leaf read at another point of the turn each call a game's result better or
no worse, and each leaves the level's share against its predecessor within
the noise of where the fourteen counts have it. What limits a search is not
what its leaf can tell apart.

**Judging a search.** A table can play the worlds of its searches on
(`Session::set_foresight_probe`, `eval4 --foresight-probe <file>`): of the
questions it searches, one in so many has every world of every answer tried
played on past the leaf until the game ends, and each world is written with
what the leaf showed, what the leaf value made of it and how the game came
out. No answer depends on it. `foresight_probe` (`baylee-train`) reads the
file and says what the search's choices won in those games over the level's
own answers, by question kind and by how far ahead the leaf put the answer
chosen, and what another set of weights would have chosen from the same
leaves; `fit_leaf --pairs` fits weights on the pairs of answers whose games
came out differently.

**Budgets** are counts, so the same view, policy seed and budget give the
same answer on any machine:

| Tier | Level | Candidates | Worlds | Work, from generation 9 |
| ---: | --- | ---: | ---: | ---: |
| 1 | novice | 4 | 2 | 1,333,333 |
| 2 | casual | 5 | 3 | 2,500,000 |
| 3 | steady | 6 | 4 | 4,000,000 |
| 4 | sharp | 8 | 5 | 6,666,666 |
| 5 | expert, seer | 8 | 6 | 8,000,000 |

**The bound.** From generation 9 (`AIProfile::BOUNDED_SEARCH`) a level
bounds its own search: `Foresight::work`, eight million units at
expert's tier and as much less below it as the tier tries fewer
candidates in fewer worlds, and `Foresight::nodes`, the 16,384 nodes one
combat search in a fork may visit whatever the bound. A host may lower
the bound of one searched answer (`Session::set_foresight_work`, `eval4
--foresight-work`) and never raise it: the meter takes the tighter of the
two, so a level plays alike in a measurement, as a teacher and at a host
that leaves the bound as it is. A search counts what it does on a meter
(`baylee_ai::WorkMeter`): each node the forks' combat searches visit is
one unit, and each fork and each house answer in a fork has a price in
the same unit (`session/simulation.rs`: an answer 375 units and 40 a
permanent or stack object, a fork 2,500, fitted to thread CPU time at
about 0.07 µs a unit). Once the bound is spent the search
stops where it stands, drops the world it was in and the round of worlds
that belongs to, and chooses among the answers it tried in the same
worlds; the level's own where fewer than half its worlds were finished.
A level from before generation 9 is bounded only by a host, and under a
host's bound one combat search in a fork may visit a 256th of it
(`SEARCH_SHARE`; `set_foresight_nodes` sets another count). What it cost
and what it bounds is in `docs/proposals/house-ai-strength.md` §7.7; one
engine step is not bounded by the unit.

**Fairness.** `session/tests/foresight.rs` deals the house the two games of
`tests/fair_house.rs`, which differ only in the opponent's decklist, hand
and library, with foresight on: every fair level answers both the same,
answer for answer, and searches the same positions. The same twins run at a
table hosted as an engine server hosts one (`…_at_a_host`), and through the
engine server's own runner on the hosting build, gamehost's `foresight`
without the harness (`baylee-engine-server`'s
`a_fair_level_searches_alike_whatever_is_hidden_at_a_hosted_table`). The
engine's own twin games hold the fork (`engine/simulation_tests/prior.rs`).

**Guards.** A position a search replaced the level's answer at and that
comes back unchanged means the engine took the answer back; the level's own
answer is given there, under its own stall guard. A fork the engine refuses
(a suspended operation, something public naming a hidden card) leaves the
level's own answer.

## Foresight at a host

A level's bound is a count, so it holds a search to the same work on any
machine; what it does not hold is said in
`docs/proposals/house-ai-strength.md` §7.8: one engine step, the level's own
answer before the search, and wall time on a loaded machine. A host adds its
own bounds (`HostForesight`, `Session::set_foresight_host`,
`session/foresight/host.rs`), and the engine server sets them from its
operator's settings (`baylee-engine-server`'s `foresight.rs`,
`docs/dev/environment.md` §"Engine server"):

- **Who decides what a search may spend: the server alone.** A player
  chooses a level by its name in the lobby (`AIProfile::named`, the six
  levels and nothing else: no reference, no generation, no number); the
  gateway builds the chair's profile from the name, with its tier and its
  bound, and the engine grants the host's share of it. A profile read from
  the protocol's numbers (`preset::from_proto`, the dev harness) has no tier
  and never searches. No message from a client carries or changes a tier, a
  bound, a share or a switch.
- **A ceiling and a share,** counts again: no search at a host spends more
  than `expert`'s bound (`AIProfile::EXPERT_WORK`, eight million units),
  whatever generation a preset names, and an operator may lower every level's
  bound to a share of it (`BAYLEE_FORESIGHT_WORK`, percent). Below 100 a
  level plays weaker than it was measured, and its games are no longer that
  level's numbers.
- **Searches at once on the machine** (`BAYLEE_FORESIGHT_SEARCHES`, default
  half its cores, at least one). One engine plays one game and searches one
  answer at a time, so the count that matters is the machine's: the agent
  makes a directory only its user may enter and hands it to every engine it
  starts (`BAYLEE_FORESIGHT_SLOTS`), and a search holds a lock on one of so
  many files there (`flock`) while it runs. A search that finds every slot
  taken is not made: the level answers as its heuristics do, at once, and
  the table counts it (`ForesightStats::busy`). Nothing waits for a slot, so
  nothing queues. An engine that was given no slots, or whose slots' directory
  is gone, searches nothing (and says so); one whose directory is not its
  user's own and 0700 refuses to start. Slot files are made 0600 and never
  opened through a symbolic link, and the agent makes its directory again
  before it starts an engine if something swept it away.
- **A wall guard** (`BAYLEE_FORESIGHT_WALL_MS`, default 3,000). The meter
  is read before each fork and after each answer in one, and so is the
  host's clock: a search past the guard is given up where it stands and the
  level's own answer is given, whatever the search had found
  (`ForesightStats::walled`), and the engine says so in its log
  (`a house search ran past the host's wall guard`). One engine step is not
  interrupted, so a search may run past the guard by the step it was in.
- **One searched answer a slice.** The engine's event loop pumps the house
  in slices; a slice ends after an answer a search was begun for (a slot
  taken, whether the search then ran, was given up or was refused by the
  engine), so the engine reads its socket (clock probes, a flush of the
  record, a seat coming back) between two searches, and a player sees the
  house's land before it thinks about its spell.
- **Only while a person plays** (`HostForesight::needs_a_person`). The house
  searches only while a chair an account sits in still plays: it answers
  over a socket and has not conceded, lost or left
  (`Session::a_person_plays`). The gateway tells the engine which chairs
  those are (`GameSetup.seat_accounts`): not a seat bridge its host handed a
  chair to, which has no account and plays on when its host has gone. When
  the last person concedes, the gateway frees their account at once, and
  the rest of the game is played by the levels' heuristics.
- **A house-only remainder is bounded.** Once no seat answers over a socket
  any more (no person and no seat bridge), the house plays the game out
  alone, so that its result stands (a player who conceded lost; one whose
  house teammate goes on to win won) and its record is whole. It does so by
  its heuristics and within 5,000 of its answers and 20 seconds
  (`REMAINDER_ANSWERS`, `REMAINDER_MS`; measured: two houses finish in
  about 1,000 answers, three in about 4,000, seven take 15,000 to 25,000);
  past either the engine closes the game as an admin closes one, no winners
  (`GameEnded` reason `nobody is left`), the record ending where it stopped.
- **A switch** (`BAYLEE_FORESIGHT=off`): every level answers as its
  heuristics do.

**Determinism and the record.** A search that runs answers as it would
anywhere: its bound, the ceiling and the share are counts. Slots and the
wall guard read the machine, so where they act the same position may be
answered without the search. That is safe for the record, whose inputs are
the answers: the house's answer is written as it was given (`Source::House`),
and a replay, a projection and a table resumed after a restart apply the
recorded answers and ask no house again (`session/resume.rs`,
`record::replay`). Two tables of the same seeds can differ only where a slot
was busy or the guard passed, and each table's log line at its end says how
often (`house searches`: asked, searched, replaced, refused, busy, walled,
the slowest in milliseconds and the most work one search spent).

**The client's own table** (`LocalHost::into_installed`, native builds)
searches as an engine server does by default, on its worker thread: each
level's bound under `expert`'s, one search at a time in the program, a guard
of three seconds and one searched answer a slice. A browser build's table
does not search, because its host runs on the page's own thread. A
`LocalHost` built in a test searches only where it asks
(`LocalHost::searching`).

**What a remote player can make a host spend.** A player picks levels by name
for the chairs of their rooms (eight rooms an account; at least the host's
chair is a person) and plays at whatever pace they like. Per searched
answer: at most the level's bound in work (`expert` eight million units,
about a second of a core) plus one engine step, the level's own answer
before it (up to 262,144 nodes of its combat search, about 20 ms), and at
most the wall guard in time. At once, on one machine: at most
`BAYLEE_FORESIGHT_SEARCHES` searches, so at most that many cores, whatever
the number of tables; past it the house plays by its heuristics, as every
hosted game did before. One search holds one fork of its game at a time.
What a player can take from other players is the slots: tables that search
all the time keep them busy, and the other tables' house then answers
without searching. A table searches only while its person plays it, and an
account plays one game at a time on a gateway (conceding frees it at once,
and the game it leaves searches no more; a seat bridge left behind counts
for nobody), so holding every slot takes as many accounts as there are
slots, each playing its table at the machine's speed. A game in which no
seat answers over a socket any more (no person and no seat bridge) costs at
most 5,000 heuristic answers or 20 seconds more. A seat bridge left alone
with the house is not bounded so: its game runs on without search and
without that cap, as every hosted game did before foresight, paced by the
bridge's own answers.

