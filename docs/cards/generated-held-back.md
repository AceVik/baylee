# Cards held back from the pool

[Documentation](../README.md) › Cards

**What this is.** Where to check why a card stays out of automatic batches.
**For** card authors and reviewers.

**In short.** Read [the current exclusions](../../data/held-back.tsv) before
choosing a card. Fix the cause and play the card before considering the
gap closed. Keep the dated counts in [the batch record](../history/2026-12-30-held-back.md).

[Batch selection](../../xtask/src/batch.rs) reads the exclusions. A card
missing from the pool may also be [outside its scope](../../data/unplayable.tsv).
Look up the Oracle ID as well as the name.

## Reader gaps

Compare the printed words with what the reader produces. A missing
restriction such as “you control” can appear to work in a duel. Try a team
game where a teammate's attacker must stay unchanged.

## Engine gaps

If the reader can describe a rule but the engine cannot play it, add a
test of that rule and follow the [card brief](card-agent-brief.md).
The [mechanics roadmap](../engine/mechanics-roadmap.md) groups work by rule
family.

## Identity clashes

Before admitting another printing or a rebalanced version, check which
definition and file path it would use. Follow [card identity](card-identity.md)
when two different cards would share a path.
