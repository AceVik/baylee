# House AI

## Profiles

### Generation 42 at tables with modes

A player with three or more lands already in play keeps an opening hand
with at least two spells, even with no land in hand. The usual floor on
hand size and the novice's automatic keep still apply.

The house considers a roll only when the engine offers one. It looks at
the face-up plane and the public board. On Shiv a Dragon is worth a free
roll. On the Academy at Tolaria West the house protects a full hand. On
the Sanctum of Serra it weighs life and the creatures lost on leaving.
It leaves mana for spells, then considers a roll for one or two mana in
the second main phase. Levels that tap for abilities can tap for a roll
too. A blank may change only the price in the next offer. The stall guard
compares that price as well as the board.

Earlier generations never roll. A roll by another head does not raise
this head's price.

### Levels

The six names in `AIProfile::NAMED` drive both the offline picker and the
network lobby. Existing `novice`, `steady`, and `sharp` keys still work.
Every level but `seer` is fair: it plays from its seat's view and its own
decklist, at any table (§"Fair by default, and the one level that peeks").
Measurements name `sharp-2026-11`, a frozen copy of `sharp` that no player
is offered (§"The frozen reference").

| Profile | Opening hand | Spell selection and mana | Combat |
| --- | --- | --- | --- |
| novice | Keeps every hand | ±400 deterministic score noise (±800 before generation 16); taps out, and casts an instant at its moment (§"When an instant is cast", from generation 14) | Individual trades |
| casual | Also checks early plays and colour access, as steady (rejected only fewer than two or more than five lands before generation 17) | ±400 noise; taps out, and casts an instant at its moment (from generation 14) | Individual trades |
| steady | Also checks early plays and colour access; bottoms excess lands | ±100 noise; casts an instant at its moment and keeps mana up for a counterspell or, before combat, a trick (§"When an instant is cast") | Individual trades; a trick once blocks are declared |
| sharp | Same opening policy as steady | ±30 seeded score noise; also makes mana for an ability worth its price (§"Mana for an ability") | Searches whole attack sets and blocking assignments, including gang blocks |
| expert | Same opening policy as sharp | ±12 seeded noise | Also simulates retaliation by surviving opponents, and prices the damage of an attack by the life it leaves |
| seer (unfair) | As expert | As expert, and is told every opponent's decklist and hand and the next three cards of every library | As expert |
