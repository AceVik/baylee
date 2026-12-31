# Which cards can play?

[Documentation](../README.md) › Cards

**What this is.** How to read the state of a set. **For** card authors and
anyone checking a deck against the registry.

**In short.** Look up the card once, under its first printing. A card can
have a complete definition before it has a test of its own. Count those two
things separately.

## Read the declaration

Find the card's index and set in `crates/baylee-cards-index/src/generated.rs`.
Follow the layout in [Cards](cards.md#layout) to its definition. The
`coverage` field uses [these four values](../../crates/baylee-cards-dsl/src/lib.rs).

| Coverage | What it tells you |
| --- | --- |
| `Implemented` | All sentences are accounted for and a test plays this card. |
| `Generated` | The reader translated the full card. It still needs its own play test. |
| `Partial` | Read the reason in the declaration before relying on a particular ability. |
| `Unimplemented` | A stub reserves the identity. Its rules are missing. |

For a deck file, `cargo run -p xtask -- deck-check --verbose <file>` names
cards below `Implemented`. A `Generated` card in that list can still play.
For the evidence behind the tests, use [verification hooks](verification-hooks.md).

## Count the right set

- **One expansion.** Count the definitions in its set directory for first
  printings. A checklist of everything sold in that expansion also includes
  reprints. Match those by Oracle ID in the ledger.
- **Ordinary decks.** [The registry](../../crates/cards/src/lib.rs) exposes
  `all()` in index order. It excludes planes and includes unfinished cards.
  Check coverage and [format legality](../play/banlists-and-formats.md)
  separately.
- **Planechase.** `planes()` admits only fully tested planes. For example,
  [Glimmervoid Basin](../../crates/cards/sets/2009/src/ohop/glimmervoid_basin.rs)
  has a chaos effect but lacks the spell copies, so it stays out.
- **No definition.** Check [held-back cards](generated-held-back.md) and
  `data/unplayable.tsv` before assuming the reader missed a card.

[Registry totals by coverage](../history/2026-12-30-set-progress.md#inventory-from-the-registry-on-30-december-2026) ·
[Set reports](../history/2026-12-30-set-progress.md) ·
[Ice Age batches](../set-reports/ice.md) ·
[How to review a card](../cards/learnings.md)
