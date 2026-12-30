# Adventure format for mixed-level parties

Design notes for playtesting, 16 December 2026. See the [implemented trial](../../adventure.md#expedition-commander)
for current deck rules, exceptions and migration. Optional dungeons,
loan decks and competitive play below are future ideas.

## A commander who grows with the character

A hero can explore alone or join three friends with the same deck.
Keep the three quick slots for different strategies. A field encounter
must always accept a legal field deck, including when a hostile NPC
starts the encounter. Each seat brings its own current life, cards and
focused talents.

Begin with a commander and 39 cards. Keep commander eligibility, colour
identity, the command zone, recast tax, individual commander damage and
singleton construction. Use Adventure life and the chosen deck size.
Test a single leader first. The Tower's [limited deck builder](../../../crates/cards/src/deckgen/run.rs)
already handles a single leader and 39 library cards. Its implementation
needs a suitable collection. The 35-card Adventure catalogue cannot yet
provide a good singleton list for each colour. Expand it, build legal
starters and migrate the saved lists before enabling a new format.

| Minimum level | Total cards including the leader | Library | New options to test |
| --- | ---: | ---: | --- |
| 1 | 40 | 39 | Starter commander and common cards |
| 10 | 60 | 59 | Second copies through a talent |
| 25 | 80 | 79 | Third copies through rare equipment |
| 40 | 100 | 99 | The full Adventure pool, subject to the ban list |

Unlock the next size for each deck independently. A smaller list remains
legal while its owner assembles the next one. Offer enough eligible lands
and spells when a new size opens. Show card unlocks as a minimum level
and a minimum deck size. A card earned early stays in the collection.
The final level thresholds and starting life need playtesting. Measure when
players first cast their leader, turns until the first elimination and
downtime for eliminated teammates. Include mulligans and signature cards.

## Extra copies

Test a talent worth one additional copy. A legendary ring grants one
more and raises the limit per name from two to three. With both, the
player may double two names or triple one. Require ownership of every
copy and count by game identity across printings. Basic lands are free
of these limits. Exclude the leader, restricted singletons and cards with
incompatible printed deckbuilding rules. A ban always takes precedence.

Check the proposed gear, talents and active list together before committing
any change. Offer a replacement or a switch to an eligible saved deck if
removing a bonus makes the active list illegal. Keep affected inactive
lists editable. Never silently delete a card or let an unready list reach
a forced encounter. Each seat spends its own allowance. Lock all of it
when the realm reserves the party.

## Restrictions and group play

* Keep a versioned Adventure list by card identity. Each exception can
  raise a minimum level or list size, reduce the copy limit, exclude a
  specific opening talent, or ban the card outright. A ban always wins.
  Keep cards that enable repeatable early kills under review at every
  level. Evaluate dangerous pairs together before removing either card.
* Use the same legality function in the existing editor, on save, at
  party readiness and before launch. Freeze the revision for the whole
  encounter. Keep ownership separate from legality. Preserve a list
  affected by an update for editing and provide a legal starter fallback.
* A level 3 player with 40 cards can fight beside a level 30 player
  with 80. The party leader cannot unlock cards for others. A voluntary
  dungeon with tighter limits advertises the rules before entry, checks
  every seat privately and offers temporary loan decks. Loan cards never
  enter the collection, market or loot tables.
* A future competitive arena should use a shared ruleset for both sides
  and suspend RPG opening bonuses. Reuse [Baylee's existing format
  checks](../../banlists-and-formats.md) for events using established formats.
