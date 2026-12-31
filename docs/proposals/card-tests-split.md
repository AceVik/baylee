# Checking references when rules move

[Documentation](../README.md) › [Plans](README.md)

**What this is.** The open part of the [card test plan](../history/2026-12-30-proposals/card-tests-split.md).
**For** maintainers updating rules references.

**In short.** Card tests already [compile in separate crates](../cards/cards.md#where-a-card-test-compiles).
A rule that changes number still needs to be matched to the sentence the
test relies on.

Compare the two editions by subject. Separate a simple renumbering from a
rule that split or changed meaning. Report uncertain references for review
before updating them. Generated files need the change at their source.
