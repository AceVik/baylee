# Open questions from play

[Documentation](../README.md) › Testing

**What this is.** Problems to reproduce or fix in the client, engine and
computer players. **For** someone checking a report or choosing a regression test.

**In short.** Start with a record and its rules revision. Separate a wrong
choice on screen from a wrong result in the game. The numbers below lead to
the [original reports and reproductions](../history/2026-12-30-observed-faults.md).
Early table and engine reports share some numbers, so use the subject too.

## Rules and choices

| Report | What to check |
| --- | --- |
| 86 · paying | Float mana of the same colour from creatures and lands. Can the player choose which sources count for Inga and Esika? `debit_tracked_units` in `casting/payment.rs` spends by class and order. |
| 93 · shared life | Kick Scourge of the Skyclaves. Its `RepeatEach` works out half the team's life again for the second head. Both halves should use the starting total. |
| 94 · once a turn | Use a graveyard permission, lose it and regain it. `graveyard_allowances_used` tracks the effect ID. A new ID can give the same permanent a second use. |
| 95 · first life loss | Check the amount when several sources deal damage together. Compare `LifeFirstTimeEachTurn` with `LosesLife` before relying on the amount. |
| 96 · simultaneous moves | With Yarok's Fenlurker or Mindleech Ghoul, the repeated choice moves each card straight away. All choices should precede the moves. |
| Delayed triggers without the stack | Archangel Avacyn's transform (`TransformSourceAtNextUpkeep`) and Cosmic Intervention's return (`ReturnAtNextEndStep`) happen as the step begins. Both are delayed triggered abilities (CR 603.7) and should wait on the stack, as suspend does from revision 10. |
| 99 · shared plane | In Two-Headed Giant, check a plane's triggered “you” for both heads, separately from who controls the trigger and who may roll. |

A behavioural fix needs a [rules
revision](../protocol/rules-revision.md#rules-revision). Keep the original
record as a test of the earlier behaviour.

## What the player sees

- **16, 87.** Reproduce the copy whose original is unclear and the two
  similar Arcane Denial triggers. Capture the view and the wording on screen.
- **90, 98.** Check the face and ability index passed to
  [`ability_line`](../../crates/cards/src/lines.rs). It takes no rules revision.
  An older definition may order its abilities differently. The current
  [Zoraline exception](../../crates/cards/src/tests/whose_targets.rs) concerns
  two attack triggers with different text.
- **66.** A client may lack the history needed to rule out a target before
  a cast. The engine decides. The [population test](../../crates/baylee-client-table/src/targeting/tests/population.rs)
  lists the cases in `EXPECTED_BLIND`.

## Computer players and coverage

- **74, 75, 78, 82.** Test the house separately from a seat using the shared
  planner. Try suspend, floating mana plus a scarce colour, saving a land
  for a board ability and sizing X with restricted mana. Record the house
  generation. Compare `policy::sources` with `sources_keeping` in
  [the house policy](../../crates/baylee-ai/src/policy/mod.rs).
- **85.** A simulated deal may retire a hidden card a public object still
  names. [The fork](../../crates/baylee-engine/src/engine/simulation/redeal.rs)
  refuses that deal. Count refusals separately from wrong answers.
- **65.** The [mana test](../../crates/baylee-engine/src/engine/land_mana_tests.rs)
  searches for “add ”. Check “adds ” independently before drawing conclusions
  about coverage.

## Reports that need a fresh example

For disappearing mana, a missed untap or a trigger whose source left play
(4–6, 8), include the step, the objects and the answers around the change.
For the early table reports (9–25), a duplicated basic land offer (57) or
a lobby notice covering a title, include a screenshot and the view size.
For the training audit's attacker limit, save the offered declaration and
the answer the engine refused. See also [mechanics still to build](../engine/mechanics-roadmap.md).
