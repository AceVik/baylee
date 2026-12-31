# How a card gets into the game

[Documentation](../README.md) › Baylee in pictures

**What this is.** The way from the text on a printed card to a card you can
play. **For** players who miss a card or found one that plays wrong, and for
anybody who wants to add one.

**In short.** The rules engine cannot read English. So every card's text is
translated into a small language of building blocks, such as "deal damage" or
"draw a card". A program translates most cards; people and language models do
the rest. A card that is not translated yet is listed, but no deck may hold
it.

<picture>
  <source media="(max-width: 640px) and (prefers-color-scheme: dark)" srcset="../images/diagrams/a-card.narrow.dark.svg">
  <source media="(max-width: 640px)" srcset="../images/diagrams/a-card.narrow.light.svg">
  <source media="(prefers-color-scheme: dark)" srcset="../images/diagrams/a-card.wide.dark.svg">
  <img src="../images/diagrams/a-card.wide.light.svg" width="1040" alt="The printed sentence 'Lightning Bolt deals 3 damage to any target.' is translated into one effect with three parts: DealDamage, amount Fixed 3, target AnyTarget. Then the card is played in a test in which a 1/1 creature is hit and dies and a player at 20 life has 17; then it is compared with the printed card; then it joins the card pool of the next version.">
</picture>

## The translation

Every card is one small file. Its name, cost and type come from a public card
database, [Scryfall](https://scryfall.com). What the card *does* is said in
building blocks. There are several hundred of them, and most sentences on
cards are made of the same few.

A program, the *reader*, translates cards by the thousand. It has one strict
rule: **if it does not understand a single part of a sentence, it leaves the
whole card alone.** A card that almost works would be worse than none. When
many cards wait for the same sentence, the reader or the engine learns it, and
all of them become playable at once.

A card the reader cannot do is written by hand.

## How far a card is

| State | What it means |
| --- | --- |
| Implemented | Every sentence is translated, and a test plays the card. |
| Generated | The reader understood every sentence. The card can be played, but has no test of its own yet. |
| Partial | One part is missing, and the card says which. It can be played without that part. |
| Unimplemented | Not translated yet. It cannot be played. |

At the end of 2026 about half of the playable cards were *Implemented* and
half *Generated*; only about a hundred were *Partial*.

[The website](https://baylee.app) shows how many cards of each set can be
played. A few never will be: a card you have to throw onto the table, for
example.

## The test

A test sets up a small game, plays the card, and looks at what happened. For
Lightning Bolt it plays two of them: one at a creature, one at a player. It
then checks that the creature is gone, that the player has lost exactly 3
life, and that the first one did not hurt the player as well.

If a card played wrong, its repair begins with a test that shows the fault. So
the same fault cannot come back unnoticed.

## Old games stay as they were

Baylee keeps the record of every game and can play it again. If a repair
changed what a card does in *old* games too, their replays would no longer
fit. So the card as it was stays in the program: a game from before the repair
uses the old card, a new game the new one.

## If a card plays wrong

Report it from inside the game: the report carries the exact moment. How to
write or repair one yourself is in [Cards](../cards/cards.md); you can try
it in [your first hour](../dev/first-hour.md).

## Read on

- [Cards](../cards/cards.md): the rules for every change to a card.
- [The language of the cards](../card-dsl.md): all building blocks.
- [How a release is made](a-release.md): how the card reaches you.

<details>
<summary>Where each statement is checked</summary>

| Statement | In the code or the documents |
| --- | --- |
| The card in the picture, which shortens the names | `crates/cards/sets/1993/src/lea/lightning_bolt.rs` |
| Its test | `crates/cards/testkit/card_tests/instants/mv_1/lightning_bolt.rs` |
| The building blocks | `crates/baylee-cards-dsl` |
| The reader | `crates/baylee-cards-codegen` |
| The four states | `Coverage` in `crates/baylee-cards-dsl/src/lib.rs` |
| What a deck may hold | `crates/cards/src/formats/rules.rs` |
| Comparison with the printed card | `cargo run -p xtask -- validate` |
| Cards that will never be built | `data/unplayable.tsv` |
| Old games use the old card | `crates/cards/src/legacy/`, `RULES_REVISION` in `crates/baylee-core/src/preset/house.rs` |

</details>
