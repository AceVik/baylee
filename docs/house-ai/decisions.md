# Choosing a legal answer

[Documentation](../README.md) › [House AI](../house-ai.md)

**What this is.** How the house evaluates a choice and checks its answer.
**For** developers working on targeting, combat or a new type of question.

**In short.** Read the offered ability and its effects. Check the whole
answer against the question. A repaired answer keeps the game moving,
but its warning means the picker needs a fix.

## Modes and card text

**A mode is chosen by what it reaches, not by where it is printed.** A modal
spell whose every effect sits under a mode is offered no normal cast
(CR 700.2a), and the answer to a cast question used to be the position of a
`Normal` option — which for such a spell is not there, so the first printed
mode was taken at every table. What is left to read is narrow, because the
engine has already dropped every mode whose targets cannot be chosen
(CR 700.2a for a spell, CR 700.2b for a trigger): what it does not decide is
the mode that targets nothing and reaches nothing anyway, Sheoldred's Edict
asking an opponent who controls only a planeswalker to sacrifice a nontoken
creature. That is read from the `PlayerView` by the crate's own `Filter`
reader, and the reader is three-valued on purpose — `MatchesChosenTypeOfSource`,
`AttachedToBySource` and `SharesSubtypeWithCommander` name `GameState` fields
a projection has no counterpart for, and `IsToken` joins them for an object
carrying neither a printing nor a token handle, because a token copying a card
and a permanent the seat may not look at are one shape in a view and opposite
answers in the rules. Answering `false` for "cannot see" would make a guess
look like a reading. A mode that reaches something beats
one that reaches nothing, an unreadable mode sits between them, and the
printed order breaks every tie, so a table the agent cannot read is answered
exactly as before. A card that also offers a normal cast keeps it: overload
prints a mode that costs more than the card does. The exception is an
alternative cost that costs nothing at all, such as Deadly Rollick while you
control your commander. The engine offers `Normal` only when the pool already
covers it, so taking `Normal` there spent floating mana on a free spell. A pitch
(Force of Will) or an evoke (Mulldrifter) still costs a card or the creature,
so it keeps the printed cost when that can be paid.

**Follow nested effects.** Use `baylee_cards_dsl::Effect::branches`
in `tactics::meaning`, `worth::effect_worth` and `intelligence::sweeper`.
Otherwise a price such as “unless you pay” can hide a counterspell.
`worth` averages mutually exclusive outcomes. A draw past the end of
the library loses the game (CR 704.5b), so even half that penalty must
be enough to refuse the draw.

**Read the right ability.** Look up the offered `(source, index)` on
`PublicObject::rules`. A copy can have a different list of abilities
from its underlying `card` (CR 707.2). This matters for activation,
loyalty, mana estimates, modes, ward and counters. Use `card` for the
card itself, such as a spell in hand or a commander's colours.

A token copy can have `rules` without a `card`. The view applies the same
visibility check to both. A face-down permanent the seat cannot inspect
reveals neither. A registry token such as a Treasure gets its abilities
from the definition named by `token` (CR 111.3). Face-down tokens have
no text (CR 708.2).

## Valuing an activation

**What using an ability is worth is one measure, net of what it costs.**
`worth/` answers three questions that used to be answered three ways:
whether an activation is taken (`activate::choose`), which loyalty ability a
deep profile uses, and which target an activation names once taken
(`HeuristicAgent::ability_targets`, asked from `tactics::targets`). The first
was a whitelist of effects that are gains wherever they land (a draw, a token,
a search) and a refusal of every cost that sacrificed, discarded or exiled
another card (`activate::useful`, `gives_up_a_card`); the third ranked
candidates by the sign of the effect list. So an ability that is good or bad
by its target or its cost was never taken: no Wasteland, Maze of Ith,
Recurring Nightmare or equip, and no Sea Gate Loremaster, whose "a card for
each Ally" was an amount the whitelist could not count. Now
`activation_worth` is the effects at their best target (`aimed_worth`) less
`cost_worth`, taken when it clears `worth::THRESHOLD` (25), and the target
question is answered from the engine's offer by the same numbers, so the
target named is the one the activation was valued for.

The currency is the crate's usual one: a card is 400, a permanent is
`tactics::material`, a point of life is `worth::life_price` (30 above ten
life, 60 down to six, 150 at five and below), and an effect that ends the game
is `LETHAL` or, for a draw from a library too short, `DECKED`. A draw trigger
on the table (Orcish Bowmasters, Sheoldred) works for whoever controls it. A
land is not a body: `land_worth` is a mana a turn, worth more the fewer lands
its controller has, and more again when it does anything besides make mana,
which is Wasteland's reason to exist. Costs are priced by what they give up
now: a mana by `mana_price` (little on an opponent's turn, almost nothing in
an end step, more while an instant is in hand); tapping a creature by the
blocker it stops being, and not at all before its own attack, where the answer
is still "after combat"; a sacrifice by `given_up`, which is nothing for a
permanent already `doomed` (an opponent's spell or ability points at it, or
this combat kills it). An unknown effect gives `None`. Leave the ability
alone because its cost may outweigh an effect the seat cannot assess.
`the_table_reads_most_of_what_the_pool_activates` checks the share the
table understands and one exception, Aminatou's control rotation.

The zero point is doing nothing, which is why several rows stay unused on
purpose, each with a test for both sides in `src/tests/worth_tests.rs`:
Homeward Path is used when it brings home more than it hands back; Loran of
the Third Path's draw for both players only when a draw trigger of this
seat's makes the opponent's card cost them; and Liquimetal Coating and
Liquimetal Torque not at all, because a type change is worth nothing until a
card asks about the type. The test `a_card_is_not_given_up_for_a_small_gain`
checks that an early land is worth more than Zuran Orb's life gain
and that Viscera Seer survives the offer to sacrifice itself for a scry.

**Loyalty is a price, and the walker's life.** SHARP and EXPERT choose among
loyalty abilities by the same measure, at a floor of nought, since the cost is
already charged: 45 a counter, 300 more for a minus that empties the walker.
A text the table cannot read is weighed by `effect_value`, as the deep
profiles weighed every loyalty ability before, because left alone Teferi,
Time Raveler's +1 and Karn, the Great Creator's +1 were never used and both
walkers spent themselves on their minus. Loyalty is also what an attack
removes (CR 306.8): `reach` sums the power of every hostile creature that can
attack, and a change that takes the walker into that reach costs half its
material, one that lifts it out gains as much, and one that leaves it where
it stands costs nothing. So Venser, the Sojourner's −1 is used when the
unblockable attack kills and its +2 otherwise, Elspeth, Storm Slayer's 0 when
its flying makes the attack lethal, and Aminatou's −1 to bring home a
creature an opponent holds. Jace, the Mind Sculptor's Brainstorm is now used
more and its bounce less than before (221 and 12 uses against 132 and 88 over
the scoreboard below): a card is worth more than a creature's tempo unless the
creature is what kills. NOVICE, CASUAL and STEADY keep the old rule (the
ultimate when affordable, else the largest plus), and a scry, surveil or
reorder is valued only at `mulligan_skill >= 2` (STEADY and up); both are designed
differences, not gaps.

## Mana for an ability

The engine offers an ability with a mana cost only
once the pool covers it (`Engine::can_afford`), and until
`AIProfile::ABILITY_MANA` nothing in the agent made mana for one the way
`policy::aim` floats it for a spell. So these rows stayed at or near nought
whatever `worth` made of them: Riptide Laboratory (worth using only to save
a doomed Wizard, which is at instant speed in answer to removal), Sensei's
Divining Top (a reorder, worth something from STEADY up), General Tazri's
five-colour pump, and the equip costs of Sword of Hearth and Home and Helm
of the Host (taken the few times the mana floated). `sharp` and `expert`
(`HoldUp::ThreatAware`) now tap toward the ability worth most
by the same measure (`activate::floating`), one source at a time, within
the mana a main phase keeps up: one printed on a permanent of theirs, used
from the battlefield, with no limit or condition, a fixed mana cost and at
most a tap of itself besides, at a moment its timing allows. Once the mana
floats the engine offers it and `activate::choose` takes it. The levels
below and the frozen reference leave such an ability as before. It changed
22 of 1,024 seeds against `sharp` without it (train split, 15 for, 7 against):
few decks print such an ability that `worth` prices above its cost. Two
rows have no reader either: nothing in the agent answers the engine's
suspend offer (`LegalActions::suspendable`: Ancestral Vision, Profane
Tutor), and Raffine's Tower's cycling is a card in hand, which
`activate::printed` does not reach.

## Reading attackers and blockers

**An attacker the view cannot describe is unknown, not absent.** `Fighter::of`
is three `?` in a row — the object, its power, its toughness — and every
`None` used to reach the decision as "no such attacker". It reached it twice:
the creature left the damage sum, so `lethal` was false, and it left every
blocker's candidate list, so there was nothing to pair with. The seat then
answered a lethal attack with no blocks at all, which is the one outcome the
"do not die" rule exists to prevent. The attack is now read out of **both**
sources at once: `view.combat.attackers`, which carries the whole attack
including what this seat may not block, and the engine's pairings, which are
the authority on what is attacking *this* seat and the one source that
survives a view the attack cannot be read out of. In a healthy game the
second is a subset of the first and the union is the first, so nothing moves;
where they disagree, each covers the other's silence. That matters in both
directions, and the second is the easier one to miss — a creature that reads
perfectly, on the battlefield with a power and a toughness, that
`view.combat.attackers` does not name, used to contribute nought to the
damage sum and leave the position reading as safe. An attacker named in the
pairings that cannot be described is counted as unknown damage, which makes
the position lethal by default and is chumped: the seat cannot prove it
survives, and a creature costs a card while the alternative costs the game. `search::blockers` had a
guard for exactly this condition — it falls back on
`attackers.len() != ids.len()`, which *is* "an attacker did not read" — and it
fell back onto `choose_blocks`, which shared the blind spot. A fallback onto
the same reader is not a second path. The guard now also requires the view to
say what each attacker is aiming at, because the search reads that and
`choose_blocks` does not need it.

## Surviving the return attack

`combat::hold_back_for_the_crack_back` is therefore a pass over the finished
attack for **every** profile, the way the menace pass below is a pass over the
finished block: block rule 1 seen from the other side, not a skill level. If
the attack does not end the game and some hostile seat's whole board, which
untaps first and is not summoning sick by then (CR 302.6), would get through
what stays home, creatures are kept home one at a time, the one that stops the
most first, until it would not. Vigilant attackers count as home (CR
702.20b); flying, reach, menace and trample are read through the same
`Fighter` model, and leftover blockers soak a trampler's excess. A table that
dies whatever it keeps home attacks as it meant to. Each hostile turn is
considered separately, pooling both heads in Two-Headed Giant. Damage
that several opponents add up to over separate turns, and
commander damage and poison, are not modelled here. SHARP and EXPERT still
part on a swing back that does not kill, which EXPERT prices and SHARP does
not look at.

**A walker is blocked for when the attack would kill it.** Only attackers
aimed at the seat or its other head count toward its life (CR 508.1b). The shallow path used to
sum every attacker in combat, so a 5/5 at its walker, or at another seat, made
a 3/3 read as lethal and the only 2/2 was thrown away. Damage aimed at one of
its walkers is kept per walker against loyalty (CR 120.3c, CR 704.5i). A
creature worth less than the walker chumps when that block brings the damage
below the loyalty; a walker that survives the hit or dies anyway is not worth
one, and the seat's own life comes first. The search prices the same thing:
each counter on the creature scale, the whole walker once the damage reaches
its loyalty, including damage from attackers nothing can block. The shallow
path saves a walker with one block at a time and sends the whole attack at
one defender; the search sees multi-blocker rescues.

**An attack that wins goes at the player, and a walker gets what kills it.**
Every profile asks
`combat::breaks_through`, the estimate of what gets past the victim's untapped
creatures that the crack-back pass has always used to tell a winning attack
(`through`: greedy blocks, evasion, menace, trample), asked once per decision
and handed to that pass; where it reaches the victim's life the whole attack
goes at the player (CR 704.5a). The search's proof still counts, but only for
the squad it searched, not one the crack-back pass has since thinned. An
attack that does not win keeps the walker rule — the cheapest walker whose
loyalty the squad's power reaches, never one it could only chip — and
`combat::aim` sends it the weakest attackers, fewest first, until what gets
past every untapped blocker reaches its loyalty (CR 120.3c, CR 704.5i); the rest
go at the player. The walker dies as surely as before, and what it did not
need is pressure on the player at no cost to the walker plan; a walker the
blockers could save whatever is sent still gets the whole squad, as before.
That is all the weighing there is: no walker is valued against life points,
and an attack is never split between two walkers or two players.

This is not a skill level, for the reason the crack-back pass is not: a game
that never ends costs every table, and the profiles differ in *which*
creatures attack (the search or the greedy pick), not in noticing that the
ones attacking win. NOVICE's misses are its ±800 spell-score noise and its
individual trades, and it keeps both.

## Avoiding repeated answers

These checks use the view alone. They also work when a host creates
a new agent for each question.


- *An ability is not activated again while an activation of it waits on the
  stack* (`activate::on_the_stack`). The view shows no effect before it
  resolves, so the second activation was judged on the first one's board
  and taken again, thousands of times in one round of priority (Hopping
  Automaton, Flowstone Hellion, every `{0}` pump). After it resolves the
  active player gets priority again (CR 117.3b) and anything it answered is
  still on the stack, so nothing is lost but stacking several before anyone
  can respond. Mana abilities never use the stack (CR 605.3b).
- *A free ability is refused unless its worth runs out by itself*
  (`activate::settles`). A printed `{0}` is one generic symbol of nothing,
  not `ManaCost::ZERO`, so it had passed for a cost that spends something.
  Two shapes are taken anyway: an equip, whose worth is a difference (what
  it gives where it goes less what it gave where it hung, the attack it
  makes possible counted on both sides, so a move back is never worth it
  too), and a pump of the source until end of turn, which is worth the
  damage it adds and must add more each time, up to the defender's life. A
  pump that takes the creature's toughness to nothing is worth losing the
  creature (CR 704.5f). Lightning Greaves's equip, `Cost::FREE`, is taken
  now for the same reason.
- *Shuko does not travel between two creatures that could both attack with
  it*: the swing was counted only where it went, so each move was worth
  it.
- *An `{X}` creature is not cast for an X that leaves it no toughness*
  (`policy::stillborn`). With no mana the only X is 0; Shifting Wall and
  Walking Ballista died as they arrived, came back and were cast again in
  the same main phase. The X itself was never above what the pool pays:
  `number` plans it against the pool.
- *A land that costs life is not played out of the graveyard, nor below the
  payment margin* (`land::pick`). Fastbond deals
  its controller 1 for each land after the first; with a permission to play
  lands from the graveyard and Petrified Field returning one to the hand,
  the house standing in for an absent seat played lands from 27 life to 0
  in one turn. The view does not say how many lands the seat has played
  this turn, so every land play is priced at what the triggers would deal
  if all fired (the seat's own "whenever you play a land, … damage to you",
  anybody's "whenever a land enters, … to that land's controller": Ankh of
  Mishra, Zo-Zu the Punisher). A priced land is played from the hand only,
  and only while life stays above price + 5, the margin `activate::life_ok`
  keeps; at six life under Fastbond even the free first land waits.

## Checking the whole block

**One illegal pair costs the whole declaration, so legality is checked
against the finished answer.** Menace is two blockers or none (CR 702.111b),
and the shallow path pairs one blocker with one attacker by construction — so
`NOVICE`, `CASUAL` and `STEADY` answered a menace attacker with exactly the
declaration the rules forbid, in every shape tried, whatever the search's own
guard was doing. `Engine::declare_blockers` refuses the *whole*
`DeclareBlockers`, not the offending pair, which is why `combat::choose_blocks`
now takes a pass over the list it is about to send rather than judging each
attacker as it goes: a block that is illegal in isolation takes every other
block down with it, and the seat stops at the question. Where a second blocker
may legally be paired it is added — the cheapest one, since it is being spent
to satisfy a rule and not to win an exchange — and where none can be, the
block is dropped. A refused declaration can leave a house chair waiting
on the same question. It has no socket player's timeout to supply an
answer. Check the completed assignment even if individual pairs were legal.

One position in `no_profile_answers_a_menace_attacker_with_one_blocker` is no
longer a board a game reaches: `combat::menace_satisfiable` drops a menace
attacker from the offer entirely where only one creature could legally block
it, so the single-blocker scene arrives from no real table. It is kept, and
its comment says why — `choose_blocks` computes an answer to that shape
whether or not anything presents it, and a pass tested only on offers the
engine has already filtered is a pass nothing tests.

## Compulsory actions and legal answers

**What the rules make a creature do comes first, and the seat's choice
fills the rest.** Two sentences take a declaration out of the seat's hands:
a creature that attacks each combat if able (CR 508.1d) and a creature
that must block if able (CR 509.1c: a lure, "blocks each attacking
creature"). The question names both — `required` on an attack, `obeying` on
a block — and `combat::obey_attack_rules` and `combat::obey_block_rules`
fit the seat's answer to them after the choice is made. A block keeps the
seat's pairs for every blocker `obeying` does not use and takes `obeying`'s
for the ones it does; a menace attacker the seat meant to block with two,
one of which the requirement took, is then not blocked at all, since the
engine refuses the whole declaration for one lone menace block. The choice
itself does not yet weigh the requirement: a lured attacker is blocked by
everything able because the rules say so, not because the seat judged the
exchange.

**Every answer is held to its question before it is given** (`held`). A
question states every reason the engine refuses an answer to it
(`Pending::answer_fault`, `docs/engine/pending-constraints.md`), so the agent
checks its own answer against it, and an answer that breaks one is a defect in
the picker that built it: "up to four" targets answered with eleven (Meloku's
Illusions, found by the fuzzer, seeds 486 and 1931 on 50050ff3) was one. Such
an answer is refitted to the nearest one the question takes — the picker's own
choices in its order, less repeats and what was not offered, cut to the
maximum and made up to the minimum, an opponent's first; else the answer that
does nothing; else the least offered — so no answer outside what its
question states reaches the engine (a refusal for a reason the question does
not state still can, and is counted as before). It is never silent: the agent logs a warning with
the answer, the fault and the question, and counts it
(`HeuristicAgent::fallbacks`, `Tally::fallbacks`). The self-play sweeps
(acceptance decks, multi-seat tables, AI deck matches, every implemented
card's game) assert that count and the engine's refusals both stay at zero,
so a picker that breaks a bound fails a test instead of being papered over.

**Counting land drops.** In hand, `CardIdentity` names the face up.
A modal double-faced card such as Shatterskull Smashing can still be
played as the land on its back (CR 712.9). A transforming card like
Arguel's Blood Fast has only its front face in hand (CR 712.6a).
`policy::plays_as_land` uses `CardDef::land_faces_from_hand` to agree
with the engine. Validation checks `castable_from_hand` against the
printing's layout. The tests cover both kinds of back face.

**Choosing a spell face.** `filter::cast_mode` checks free alternatives
without another cost, cheaper permissions, qualifying turn discounts and
worthwhile optional costs before it takes `Normal`. It has no general
comparison between two faces. When both the creature and its Adventure
are offered, the printed front wins in
`an_adventure_is_offered_and_the_agent_takes_the_printed_front`.

`act(&PlayerView, &Pending)` remains available and needs no hidden information.
Hosted AI seats additionally receive the selected spell/ability effects from
`Engine::decision_context`, covering cast modes and triggered or copied abilities.
This lets targeting distinguish beneficial counters and buffs from removal,
rank threats, and take lethal burn over a smaller permanent. SHARP and EXPERT
planeswalkers price the actual effect, the loyalty spent and the walker's
exposure (see "Loyalty is a price, and the walker's life"). Creature-type choices follow the hand, battlefield and all
commanders. Counterspells distinguish spells from activated or triggered
abilities, and beneficial player-targeted draw goes to the caster. X uses
affordable coloured mana and the number of distinct legal targets; life-X
weighs friendly casualties and preserves the player's last life. Miracle
checks the actual coloured cost against floating mana and available sources.
Accepting a miracle can open a mana-only payment window after X and targets;
the projected debt drives the same planner that pays ward. The casting route
in `DecisionContext::cast_mode` lets Miracle's X include those sources too.
`tests/ai_miracle.rs` earns the offer in a real game: with no floating mana,
Temporal Mastery taps exactly two Islands, pays {1}{U}, and grants an extra turn.
From rules revision 1 the card is first revealed as it is drawn
(`YesNoPrompt::RevealForMiracle`, CR 702.94a): the house reveals exactly where
it would cast (`HeuristicAgent::reveal_for_miracle`, the same test as the
cast), and the same file plays that game at revision 1 too. The trained AI's
net was never asked the reveal; `netplay4` answers it the house's way.

## Keeping, copying and redirecting

**Keeping one permanent of each kind is a set decision.** For
`KeepOneOfEachAndSacrificeRest`, the house values the whole retained set rather
than picking each category's best permanent independently: an artifact creature
may cover the artifact choice while a second creature survives as the creature
choice. `best_keep_one_of_each` uses deterministic dynamic programming over the
kept identities, collapses candidates with identical category signatures, counts
a reused multi-type permanent once and skips empty categories. It stops rather
than guessing above 50,000 states or 64 filters. A concrete menu is optimized
only when its legal objects identify exactly one category; ambiguous menus keep
the ordinary deterministic fallback. The same retained-set model prices the
sweeper before casting, so an equal sacrifice exchange is not mistaken for a
profitable one.

**Copying a permanent.** `DecisionContext::copying` supplies the copy's
modifications. `copying::copy_target` ranks candidates on both sides by
their copiable values (CR 707.2). Pumps and counters do not carry over.
A legend this seat already controls ranks last because only one survives
(CR 704.5j), unless the copy loses legendary status, as with Spark Double.
An ordinary clone chooses a candidate because it often starts as a 0/0.
When `tokens_instead` offers a choice, the house can keep the tokens
if copying would be worse. Ties go to the lowest ID. This can leave
lands tied, and the score ignores Sakashima's exception to the legend rule.

**Redirects and copies.** `redirect::stack_targets` answers two
questions. First, which spell is worth redirecting or copying?
`HeuristicAgent::redirect_worth` values a hostile spell by the material
it threatens on this seat's side.
`policy::spell_score` asks the same number before casting one, so a redirect
with nothing of this seat's under attack stays in hand. A copy is worth what
the copied effect does on this board, whoever controls the original, because
the copy is this seat's. *What it becomes* is asked as the redirect or copy
resolves, and is answered by what the turned or copied spell means: a Path
goes to the best creature across the table, and a Lightning Bolt goes where it
kills, the caster's face at 3 life. What a harmful spell on the stack is
already aimed at scores nothing, whoever cast it, unless the turned or copied
spell is a gift; a copy is one such spell, since it starts with the original's
targets (CR 707.10) and may change them (CR 707.10c). The two questions are
told apart by the stack: the resolving redirect or copy is on it, and a card
being cast is not yet. Open: a spell's X is not in the view and reads as 0; an
opponent's gift to their own creature is not turned onto this seat's; the
Specimen does not weigh that the new target is itself; nothing holds a
redirect or a Dualcaster Mage back for a later spell; and an opponent's
redirect aimed at this seat's own spell is not turned back, because a redirect
hurts nothing by itself.

## Playing a controlled turn

**A controlled turn is played against its player.** Under Mindslaver the
house makes every decision of the player whose turn it controls (CR 724.1,
723.5): their casts and targets, their attack and its damage, their
resolution choices, their discards. The engine asks that player and awaits
the house, so `controlled::subject` reads the question as theirs when the
view awaits this seat and the question names somebody else; a question of
the house's own in that turn — its blocks, its own priority — is never
theirs and is answered exactly as before (CR 724.8). The measure is the
crate's own read from their side of the table: `controlled::seen_by` makes
the view theirs (their hand where the house's was, their seat as the view's)
out of nothing the house does not already see (CR 724.4), and the answer
taken is the other end of what they would take. Only their resources pay
(CR 724.5a); the payment readers already go through `resource_player`.

- *Priority* acts only once their combat is over, so nothing is spent on a
  creature the house's block was about to kill. A spell is cast where
  `casting_harm` says the worst it can be aimed at costs them more than
  their own best use of the card would have gained them, and never where
  even its worst aim gains them anything: their Lightning Bolt at their own
  creature or face, their Giant Growth or Holy Strength on the house's
  creature, Pacifism on their own, their Ancestral Recall for the house, a
  draw that empties their library. Damage that does not kill a creature
  after combat is worth nothing (CR 514.2), so a Bolt is not left on a 4/4.
  Every permanent but an Aura stays in hand, no land is played, and a text
  `worth` cannot read is not cast. An activation is taken by
  `activate::against`, the worth at its worst target net of its cost, so a
  sacrifice outlet is fed their creature; only a cost that consumes
  something. In their end step every source of theirs that only makes mana
  is tapped, so it stays tapped through the house's turn (CR 502.3). A
  payment the house took on for them (Word of Command) is finished as
  before.
- *Their attack* sends what an untapped creature of the house's can block,
  kill and survive, their best first, and what tapping is worth: a creature
  whose absence lets more of the house's next attack through than it deals
  now, while all of it leaves the house above ten life and costs at most a
  quarter of it. Nothing whose attack sets off a trigger, nothing with
  evasion the exchange does not read, nothing at the house's planeswalkers;
  what must attack goes at another opponent of the house's, else at the
  house. Their divided combat damage gives each of the house's creatures
  what it survives.
- *Their choices*: discards, sacrifices, costs and cards put back are their
  best; what they keep, find, take or put down is their worst and as little
  as allowed (a search finds nothing); a target, a mode and a pile are the
  worst for them by the same measure; an X is all their mana pays, with no
  ceiling under their library and a life X up to all their life (CR 119.4);
  a "may" is done only when it costs them and an unread one is declined; a
  pact's debt goes unpaid; a tax is paid only where refusing it would counter
  the spell cast for them. Scry and surveil keep their worst on top.

What has no reading here falls through to the ordinary answer, which reads
their permanents as the hostile ones. Open: a creature with an ETB that
would hurt them, a mana ability that sacrifices (Ashnod's Altar) and an
ability whose mana does not float yet are never used for them; a subtype,
colour or card name they choose is the house's ordinary choice; and the
harness (`baylee-gamehost::harness`) still answers a question by the player
it names rather than by `Engine::decision_actor`, so a harness game cannot
run a controlled turn yet. `crates/baylee-ai/src/tests/controlled_tests.rs`
pins each behaviour, and `crates/baylee-gamehost/tests/ai_mindslaver.rs`
plays a Mindslaver turn through the real engine with no house fallbacks.
