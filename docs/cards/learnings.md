# How to review a card

[Documentation](../README.md) › [Cards](README.md)

**What this is.** A checklist for finding a plausible but wrong reading of a
card. **For** people preparing a batch, writing its tests or reviewing it.

**In short.** Start from the printed sentence. Work out what a player should
see and what should change, then follow that path through the engine. A test
can pass because it shares the author's mistake.

## Process rules

Give the author the text, the corresponding input to the reader, an example
that uses the same rule and the relevant part of the [card language](../card-dsl.md).
Keep the example small enough to see which choices belong to this card.

Use the [card brief](card-agent-brief.md) for the batch order, tests,
commit trailers and independent review. Read the newest three entries in
the [batch notes](#batch-notes) first. Check each card, including a card
that looks like a copy of the one before it.

## Prompt learnings

Ask for a test that would fail on a particular wrong reading.

| Ask this | Make the difference visible |
| --- | --- |
| Who chooses? | Give the controller and the opponent different legal choices. Check whose seat gets the question. |
| Is the cost paid? | Try once without the resource. Then pay and inspect the permanent, counters and mana before resolution. |
| What if the target leaves? | Remove it in response. Return the same card and check whether it still counts as that target. |
| When does this trigger? | Cause two events together, then separately. Count the triggers and check what each remembered. |
| What did the reader skip? | Compare every instruction, including the sentence after “then” and the cost before the colon. Exercise both branches of “may”. |
| Does the test prove the effect? | Make the two possible outcomes different. A creature that dies either way cannot prove a bonus was applied. |

For examples, see the engine's `activation_target_tests` and
`target_incarnation_tests` in `crates/baylee-engine/src/engine/`.
For evidence beyond a single test see [verification hooks](verification-hooks.md).

## Batch notes

Record a batch in its month's file in `docs/history/`. Give the date, the
cards or reader rule, what went wrong, the counterexample and the checks.
Put a repeatable lesson here only if it changes what the next reviewer asks.

- [January 2027](../history/2027-01-card-batches.md)
- [December 2026](../history/2026-12-card-batches.md)
- [November 2026](../history/2026-11-card-batches.md)
- [October 2026](../history/2026-10-card-batches.md)
- [September 2026](../history/2026-09-card-batches.md)
- [August 2026](../history/2026-08-card-batches.md)
