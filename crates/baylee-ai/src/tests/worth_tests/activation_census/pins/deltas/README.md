# Activation Census Pin Deltas

To avoid merge conflicts across parallel PRs, **never edit `../baseline.tsv` or `../../mod.rs`**
for routine pool additions or worth-table updates.

Instead, add one new `<pr-or-slug>.tsv` file in this directory with tab-separated signed deltas:

```tsv
# PR #520 — BecomesTarget cards
note	PR #520 BecomesTarget cards
read	+4
of	+6
```

## Rules
- Blank lines and lines starting with `#` are ignored.
- Valid keys: `read` (signed integer), `of` (signed integer), `note` (optional metadata text).
- Delta files are loaded in sorted filename order and summed onto `../baseline.tsv`.
- Unknown keys, duplicate keys in one file, malformed rows, or negative totals panic immediately.
