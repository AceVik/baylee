# Nonland Mana Population Pin Deltas

To avoid merge conflicts across parallel PRs, **never edit `../baseline.tsv` or `../../mod.rs`**
for routine card additions or mana-reader unlocks.

Instead, add one new `<pr-or-slug>.tsv` file in this directory with tab-separated signed deltas:

```tsv
# PR #520 — Goldspan Dragon (Treasure mana grant)
playable_eligible	+1
playable_readable	+1
granted_lines	+1
```

## Rules
- Blank lines and lines starting with `#` are ignored.
- Each active row is `<key>\t<signed-integer>` (an optional third `\t<comment>` column is ignored),
  or `note\t<free text>` for metadata.
- Delta files are loaded in sorted filename order and summed onto `../baseline.tsv`.
- Every key must match a known `OtherPermanentCensus` field; unknown keys, duplicate keys within
  one file, malformed lines, or negative totals panic immediately.
- Pure `Coverage::Generated -> Coverage::Implemented` promotions preserve `playable_eligible` and
  `playable_readable`, so they require **no delta file**.

## Valid keys
`playable_eligible`, `other_eligible`, `playable_readable`, `other_readable`, `colors`, `routes`,
`promises`, `opponents_lands`, `creatures`, `creature_promises`, `costly_lines`,
`triggered_lines`, `granted_lines`, `unparsed`, `self_granted`, `conditional`, `costly`,
`unreadable`, `dual_typed`, `self_typed`, `busy`, `not_implemented`, `note`.
