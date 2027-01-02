# Rules revision 10

[Documentation](../README.md) › [Protocol](../protocol.md) › [Rules revision](rules-revision.md)

**What this is.** The **normative** differences from games below revision 10.
**For** anyone checking an engine hash or changing a card.

**In short.** Each change applies from revision 10 onward. Read
[the compatibility rule](rules-revision.md#rules-revision) before adding one.

## A token that copies a card is a created token

"A token you created this turn" and "the first time you would create one or
more tokens each turn" count a token that copies a card (CR 111.1, 707.2).
Below revision 10 only a token with a definition of its own was counted, so
Bennie Bracks, Ellyn Harbreeze, Idol of Oblivion and Thalisse missed copies.
What a copied permanent spell becomes is not created in any revision
(CR 111.13).

## A target measured by the number of the event

"Target creature card with mana value X or less, where X is the amount of
damage": the trigger's targets are chosen, and looked at again as it resolves,
by the number its event had (CR 603.3d, 608.2b). Below revision 10 that number
was 0 there, so Venerable Warsinger found only cards with mana value 0.

The same holds for "with lesser mana value" when something enters: the death
of a creature and the casting of a spell kept the mana value for the trigger,
an arrival did not, and its target was measured by 0.

The same holds for a card chosen in a graveyard as an ability resolves:
"return a creature card with lesser mana value than the creature that died".

## A number only the resolution knows

Cards exiled to be played, a surveil and a scry of another player's library
take their number from what died, from a target or from a payment like every
other instruction (CR 608.2h). Below revision 10 such a number was 0 there, so
Dead Man's Chest exiled nothing.

## A creature without a power

A permanent that became a creature and lost the ability that gave it a power
and toughness is a 0/0 that counters and other effects add to (CR 208.5). Below
revision 10 they added to nothing. Beorn's Hospitality, read as it is printed
(next section), needs it: with a +1/+1 counter it survives Dress Down.

## Sixty cards read as they are printed

Their old definitions are in `crates/cards/src/legacy/r9_*.rs`.

- **"Warriors" are all permanents of that type**, kindred ones included
  (CR 109.2, 308.2): The Curse of Fenric's third chapter may choose one that is no
  creature. In the other 28 the subject is always a creature.
- **"Your hand" is yours**: a card cast from another player's hand was cast
  "from anywhere other than your hand" (Vega, the Watcher and 12 more).
- **"Activate only once" is no exhaust ability** (CR 702.177a): Possessed Goat,
  Goblin Ski Patrol and 7 more.
- Sun Droplet triggers without a counter on it, and Killian, Ink Duelist makes
  no spell cheaper that targets a creature card in a graveyard.
- Jace's Mindseeker asks about the spell, so the sorcery half of a creature card
  may be cast.
- Nobody who can't draw that many cards chooses to (CR 121.3): Will of the
  Jeskai, Arc of Fortune.
- Myth Realized and Beorn's Hospitality gain the ability that sets their power
  and toughness, and can lose it.
- Floodpits Drowner and its target are shuffled in as one event, which is one
  shuffle where both have the same owner, and the players of Hired Giant choose
  before anybody searches (CR 101.4).

No question is new.
