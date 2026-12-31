# Determinism, loops and replay

[Documentation](../README.md) › [Rules engine](../engine-internals.md)

**What this is.** The **normative** contract for repeating a game.
**For** developers changing state, randomness or the rules machine.

**In short.** A loop watch compares situations a player could encounter
again. A record checks the exact state after each input. Never substitute
one hash for the other. See [the replay contract](#the-replay-contract)
before adding state.

## Compiled loop capability

`Engine<L, D>` shares one rules kernel across sealed `DetectLoops` and
`NoLoopDetection` policies. `with_detection` rejects a preset whose loop policy
does not match `D`; it never silently substitutes a different rule. The off type
and its decision-free segment watch have no state and never evaluate detector
closures. Checkpoint/payment rollback and hidden-information forks retain `D`.
Numeric capacity checks, legal-action validation and replay hashes still apply.
`Engine::new` selects `DetectLoops`. Appending `LoopPolicy::Off`
preserves the enum identities in old records.

## Loop detection

When detection is enabled, one watch observes the position at each
answer (`Engine::apply`). A second watch guards stretches of
`run_machine` in which nobody is asked a question.

`GameState::loop_signature` is what it compares — the rules-visible
situation, blind to object identity and timestamps. `snapshot_hash` cannot
be used: slots are never recycled and timestamps only go up, so a genuine
loop never hashes the same twice.

`loops::LoopWatch` runs Brent's cycle-finding algorithm over that stream:
one stored value, no history buffer. The watch samples only after
`WATCH_AFTER` answers and then every `SAMPLE_EVERY` answers
([`loops.rs`](../../crates/baylee-engine/src/loops.rs)). A periodic
sequence stays periodic when sampled. The detector checks a match
again one period later to rule out a single coincidence.

Large-but-finite piles of work (the ally deck's thousand rally triggers) are
never flagged: every iteration consumes something, so the situation changes
every time round.

Policy (house rule): `RunOnceThenBreak` (default) withholds the triggers
feeding the loop — in `collect_triggers` and again where a trigger whose
target was already chosen would reach the stack — until the stack has
drained. The loop's effect has happened once and then stops; play continues,
and a card that starts the loop again next upkeep is broken again next
upkeep. A loop detected while a break is still in force means the break did
not take (it is driven by replacement effects or SBAs, not triggers), and
that falls back to `CompRulesDraw`: CR 104.4b, the game is a draw. Every
detection is journalled as `LoopDetected { period, broken }`.
In Emperor with limited range, [`finish_loop`](../../crates/baylee-engine/src/engine/loop_control.rs)
takes the controllers involved in the confirming traversal and applies
the range-of-influence rule for a draw (CR 801.16). Passing alone does
not make a player a participant.

## Determinism & performance

Use the seeded [generator](../../crates/baylee-engine/src/rng.rs) only.
Engine and core code must avoid clocks, system randomness, `algebraic_*`
floating-point operations and iteration over a `HashMap` in hot paths.
The same input must produce the same result on every platform.
For timings and workloads see [engine
performance](../dev/perf-baseline.md).

### The replay contract

The [rules revision](../protocol/rules-revision.md#rules-revision) selects
the behaviour to reproduce. That page sets the compatibility and marking
rules for a change that affects play.

[`replay_exact`](../../crates/baylee-gamehost/src/record/mod.rs) checks
the engine hash at the start and after each input. Ordinary `replay` can
use a matching public-table digest (`seen`) for a record from another
build. That fallback cannot prove that the private state is identical.

A game is its preset (seed included) plus every `(seat, action)` handed to
`Engine::apply`, in the order they were handed in. The seat is part of the
record and is never read back out of `pending()`: before turn 1 every seat is
asked its mulligan at once (`engine::mulligan`, house rule 4) and answers in
whatever order its answers arrive, so the record's order is the order of
arrival.

The game seed supplies independent ChaCha8 streams.

- **The starting seat** is drawn first from the table's stream, uniformly
  across the seats (`HouseRules.starting_player == None`), before any opening
  library is shuffled. A controlled test may name it explicitly instead. Old
  records without the field keep historical seat 0; new randomized presets
  serialize it as `null`, so a replay makes the same choice again.
- **The table's stream** (ChaCha stream 0) shuffles the opening libraries and
  supplies random choices during ordinary play.
- **Secret roles** have separate streams. [Traitor](../../crates/baylee-engine/src/state/variant/traitor.rs)
  uses stream 9. [Hidden Teams](../../crates/baylee-engine/src/state/variant/hidden.rs)
  uses 10 for the shuffle and 11 for its own random choices.
- **A seat's mulligan stream** (`GameRng::for_seat`: the same seed on stream
  `seat + 1`) shuffles that seat's library for each mulligan it takes, and is
  used for nothing else.

So a seat's hands depend only on its own answers, never on whether the seat
beside it answered first, and the table's stream leaves the mulligans at the
position it entered them however many were taken. `snapshot_hash` covers
the open mulligans: who is still deciding, and where each seat's stream
stands. `house_rules_tests` pins all three, and pins the opening deal of a
table that only keeps against the engine that asked in seat order.

A record keeps the hash after every input, so the host hashes the game after
every answer. The hash takes the arena in as one digest per chunk, and each
retained damage source as one digest, so a part nobody wrote costs eight bytes.
`GameState` remembers those digests (`state::hash::SnapshotMemo`) and feeds them
again while the chunk is the same allocation; holding the chunk is what makes
"same allocation" mean "same content", since any write to a shared chunk copies
it. The stream, and so every hash a record holds, is exactly the one digesting
every part gives (`state::tests::the_remembered_hash_is_the_written_hash`,
`hasher::tests`). A change in the digest would invalidate recorded games.

So a rule that is new writes nothing into a game that never meets it. A field
the hash reads writes nothing while it is unset, or stays out if it follows from
what the hash already covers (`Player::upkeep_began`, read off the turn clock).
`derive(Hash)` writes a variant's number, so a new variant goes at the end of its
enum and one that leaves must not move the rest: an `Effect` takes its slot, and
`DelayedAction` says the number of the first variant after its gap
(`a_delayed_action_keeps_the_number_a_written_record_holds`). A step of
`Engine::snapshot_hash` that has nothing left to fold in stays, as the
multiplication it was. `record::seen`'s acceptance record is not refreshed to
get past any of this: it is the check that a record already written still
replays, and the fixture is for a rule that changed that game.

`Engine::snapshot_hash` is not a complete comparison: it leaves out the
journal, the open question and its bookkeeping (`pending`, `pending_plan`, the
cast wizard, `priority_holder`, `awaiting_answer`, `resolve_next`,
`regrant_priority`, the activation checklist's scratch fields), the loop watch
and its latches, `delayed_queue` and most of `trigger_queue`, so two engines
that hash equal can still answer the next question differently; the complete
comparison is `Engine::fingerprint` (feature `fuzz`), which names every field.
