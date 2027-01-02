# Card batches in January 2027

Dated entries, newest first. What to ask of a card is in
[How to review a card](../cards/learnings.md).

## 2027-01-02 — The precon Tricky Terrain

Omo, Queen of Vesuva, Desert Warfare, March from Velis Vel, Wonderscape Sage,
Rampant Frogantua, Hydroid Krasis, Nissa, Steward of Elements and Terastodon,
all by hand. Somebody had tried to import the deck and could not. The words
they needed are in [the card language](../card-dsl.md) under "Every land type,
returned lands and the X of a cast".

- **A trigger of the cast knows the spell's X, the spell itself is still on the
  stack.** Cast the Krasis for six and counter it: three life and three cards
  come all the same. Its controller has them before the Krasis enters, so look
  at the life total while the spell is still there.
- **What a land was, not what it is.** Wonderscape Sage returns the land as a
  cost. A Forest that was every land type beside Omo costs no discard, though
  the card in hand is only a Forest.
- **A sacrificed card is followed to one place.** Desert Warfare finds the
  Desert in the graveyard, or in exile if Rest in Peace sent it there. Take it
  out of the graveyard and put it back: it is another object and stays. The
  same Desert, exiled as it would be discarded, was never put into a graveyard.
- **Together means they can't see each other.** Mill a Vesuva and a Treetop
  Village for Rampant Frogantua. Vesuva must not be offered the Village.
  `ChooseMove::Battlefield` moves one card after the other, `MoveRemembered`
  moves them at once.
- **A player can't choose to mill more than there is** (CR 701.17b). That was
  wrong for every "you may mill" and is right from
  [rules revision 10](../protocol/revision-10.md) on.
- **"For each permanent put into a graveyard this way"** is asked of the cards
  after the destruction: an indestructible permanent and one that was exiled
  instead give no Elephant, a destroyed token does.
- **The reader held Terastodon back for its "may", the language did not.** The
  question stands in the effect (`Effect::MayDo`) and is asked on resolution,
  the targets are named before.
