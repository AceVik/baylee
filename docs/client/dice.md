# Reading a throw

[Documentation](../README.md) › [Client](../client.md)

**What this is.** Dice, coins and the first player. **Normative.** **For** players and animation developers.

**In short.** You can keep playing while the dice roll. The game has already decided the result. A throw illustrates that decision and the log keeps the result of a game roll.

## Dice and coins on the table

A die a card rolls and a coin a card flips fall on the felt, for everybody
at the table, for watchers and in replays. The shapes, materials and the
throw are [`baylee-dice`](../../crates/baylee-dice/README.md); the table half is
`crates/baylee-client-table/src/dice/`, the half without a renderer
`baylee_client_core::dice`.

**The result is the engine's.** It comes in the log (`DiceRolled`,
`CoinFlipped`, `PlanarDieRolled`), which every seat already reads, so there is no new view field
and no other random number. The throw is worked out backwards from it. Only
lines a live socket hears happen are thrown: a telling from the log's first
line is history (the rule of `reveals`), and a jump in a replay takes the
dice with it. What one player throws of one kind in one frame is one throw.

**Play during a throw.** It takes no click, stands under every
question, sheet and plate, and the game goes on beside it. It lies for 1.7 s
(0.45 s where the next one waits or a card comes to lie under it), at most three wait, and the log has all of
them. It looks for bare felt between the dial and its player's board, then on that
board where no card lies, then on another's, smaller if it has to, and only on a table
covered from edge to edge where it covers least (`dice/spot.rs`). At most ten
dice are shown, six on a phone; the caption gives the sum and how many were
left out.

| Rolled | Shown |
| --- | --- |
| d3, d4, d6, d8, d10, d12, d20 | that die |
| d100 | two d10, tens and units |
| any other number of sides | a d20 without figures, the number under it |
| a coin | a sun for won, a broken star for lost |
| a planar die | a d6 with four blank faces and our chaos and planeswalk marks |

Under it stands whose throw it is, and the result once it lies: dice that
roll do not say yet what they will say.

**Whose dice.** A player chooses their own in the graphics settings
(`DicePrefs`: material, coin, how much of a throw is shown), kept with the
account. Everybody else's are crystal in the colour of their seat, and their
coins are gold: what a seat wears is an entitlement the gateway checks, and
the choice of a die is not worth one, so nobody else is told of it.

**Who goes first.** The engine picks the first player with its own seed and
says no more than who it is. The table shows it as a roll: each side throws a
d20, the highest begins, and a tie for the highest is thrown again
(`dice::first`). The numbers are drawn from the game's public surface seed
until a set ends as the engine decided, so every client, watcher and replay
sees the same fair roll and nothing about the engine's seed can be read from
it. Teams of one size roll once each. It is thrown once, when the
loading cover has gone and the opening hands are looked at, and the hand can
be kept meanwhile. Nobody rolls where
the first player was given: an Advent puzzle, a Tower duel, a Daily or Weekly
challenge (`outside::Behind::starter_given`), a game played back from a
record that says so, and an Archenemy game, whose rules give the first turn
away (CR 904.6). Somebody who only watches such a duel over the network
is not told, and sees a roll that ends with the player who began.

**Nothing says who begins before the dice do.** Every view names the active
player, from the first one on, and the dial, the name plates, the step light
and the turn's sound all follow it. So the name is taken out where the client
takes a view in (`Duel::hide_who_begins`), and `dice::opening::NOBODY` stands
there instead: whatever reads the view, now or later, has nothing to tell.
`dice::opening` (table) brings it back in this order:

1. The table is looked at for 0.7 seconds. The turn hand goes slowly round
   the dial and points at nobody, and the hub carries no turn number.
2. The dice fly and the hand goes round fast. A tie is thrown again.
3. The last die lies. For half a second the numbers stand alone, so that
   everybody can find the highest.
4. The hand runs out on the winner, as a wheel does, for 0.8 to 1.6 seconds
   (`dial::Search`). Twelve pegs round the dial click as it passes them, more
   slowly and a little fuller towards the end (`Dial::peg`, `bank::peg`).
5. Once it stands there, the winner's die is held up with larger words in gold,
   their plate and their step light come on, the turn's number lands on the
   hub and the turn's sound is heard. The other dice go.

The opening hands do not wait for any of this. A game whose last hand is kept
while the dice are still in the air does: what came with the first turn is
held (`Duel::keep_back`), and the dice fly faster and are read for a shorter
time. To the rest of the client that is a slow line. A replay is not held, its
first turn says at once whose it is. A table without a dial
(`TableFrame::Phone`) says it as soon as the numbers have been read. Dice that cannot be drawn within three seconds
are not waited for.

These dice stand on one ring round the turn dial (`dice::ring`), each on the
line from its middle to the thrower's board: your own below it, the others
where they sit. The ring is measured on the table, so it is seen as the
dial's rim is, and it is the closest one outside that rim on which every die
and every caption keeps clear of name plates, cards and answers. The dice may
lie over the phase tracks before they are drawn much smaller. The captions
are of one size, a long name is shortened, and one slides sideways under its
die where a neighbour needs the room. All of it lies on the table, never
over the sky beside it. Among the rings that fit, the closer one with slightly
smaller dice is taken before a wide one (`ring::TRIAL`). The room for the longest caption is
kept at every seat, so the ring does not tell who will begin. Where no such
ring exists, in a small window with more than four seats or on a phone with
more than two, everybody's die lies on their own board like any other throw.

**The planar die.** `dice::thrown` maps each live result to
`Duel::throws.throw(player, What::Planar(face))`. The die seeks bare glass
near the dial, clear of the projected mats, cards and labels. It can shrink
and its caption can move aside. The caption names the roller and, on
landing, the face. If only one fits, the face replaces the name on
landing. The passage and the local automatic pass on a plane's
trigger wait for the face to lie still for 0.45 seconds. A player can
answer immediately. The engine, the other seats and the watchers keep
their own time.

With reduced motion the dice lie at once, with one quiet tap. "Short" shows
the last tumble only, "off" leaves a throw to the log.
