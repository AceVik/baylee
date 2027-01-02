# Card batches in January 2027

Dated entries, newest first. What to ask of a card is in
[How to review a card](../cards/learnings.md).

## 2027-01-02 — What the review of these fifteen found

GPT-6.3 Astra reviewed the two batches below.

- **A list in our catalog is no list in the rules.** "Every land type" was
  taken from the subtype catalog and had Cloud in it, and "every creature type"
  had Chicken. Count such a list against CR 205.3, and look whether a pool card
  names what is too many: Mindless One is newer than the rules.
- **"For each player, you may cast" leaves the order to you** (CR 608.2g). The
  Ur-Sphinx went from player to player, and its test demanded that. A Counterspell
  milled by the first player has no target until the second player's card is on
  the stack.
- **"That many" counts what was done.** Rampant Frogantua's limit is the cards
  that were milled, not the damage. No card here makes a player mill more, so no
  game can tell the two apart yet.
- **A rule corrected in one place has neighbours.** The tokens of one
  instruction were grouped for "each permanent put into a graveyard this way"
  and not for the older wording of March of Souls.
- **"You" in an ability is its controller.** Rebound asked about any hand, and a
  copy of its trigger asked the owner of the card.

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

## 2027-01-02 — Seven cards the reader had refused

- **Six by hand, one by the reader.** Summary Dismissal, Storied Veteran,
  Glorious Purpose, Dragon Man, Reformed Robot, Jean-Luc, Mon Capitaine and The
  Ur-Sphinx are written by hand, Chira, All In is read from the script. Only one
  sentence had no word in the language, "exile all other spells"
  (`Effect::ExileAllSpells`). For the other five the words were there, and a
  pool card already said each of them: look for the sentence on other cards
  before adding a variant.
- **Exiling a spell is no countering.** "Counter all spells" with another
  destination would have left Loxodon Smiter on the stack. The test needs a
  spell that can't be countered, a copy of a spell and the spell's own copy,
  which exiles the original.
- **List the places where chance is used, not the cards that name it.** Chira's
  sentence has five kinds of event. Going through every draw from the game's
  random numbers found the planar die (CR 706.7), which no one had counted as a
  die. A shuffle, a creature picked at random without the word "target" and cards
  returned at random are none of the five.
- **"Already" asks for two that arrive together.** Jean-Luc's tests put two
  Faeries with different second types onto the battlefield at once, as cards and
  as tokens. Two of the same type could not have told the readings apart if one
  had been there before.
- **A card put into a graveyard by the harness is not noticed yet.** The ability
  it has there is registered with the next step of the game. Walk to the second
  main phase, or play the card that puts it there.
- **Break the change before trusting its test.** A guard for a random target
  drawn from nothing looked needed. Its test passed without it as well: such an
  ability asks no target question at all. The guard is gone, the test stayed.
