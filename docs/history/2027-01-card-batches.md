# Card batches in January 2027

Dated entries, newest first. What to ask of a card is in
[How to review a card](../cards/learnings.md).

## 2027-01-02 — Goblin Welder, Braided Net and Carpet of Flowers

Three cards of the house decks Breya and Kenrith, by hand. The words they needed
are in [the card language](../card-dsl.md).

- **"Simultaneously" has to wait for the questions.** Goblin Welder's artifact is
  sacrificed as the other one enters, after everything its entry asks. A
  returned Clone effect may copy the artifact that is about to go, Orb of Dreams
  still taps what it is traded for, and a devouring creature can't eat it. So
  the sacrifice waits in the entry (`Entries::leaving`).
- **A card that comes back sees no sacrifice that happened with its return.**
  The test with Scrap Trawler showed the opposite, and Living Death with Blood
  Artist had the same fault. Right from
  [rules revision 10](../protocol/revision-10.md) on.
- **Two targets, one player.** The second target is a card in the graveyard of
  whoever controls the first. If the first has changed controller as the
  ability resolves, the second is no longer legal and nothing happens. Steal
  the artifact in response to see it.
- **"Remains tapped" is about the target, not about the Net.** The Net may
  untap or leave, the lock stays. `Duration::WhileSourceTapped` asks the other
  permanent, `Duration::WhileAffectedTapped` is the new one.
- **No Islands, no question.** Carpet of Flowers against no Islands adds nothing
  and keeps its go for the second main phase. The Islands are counted as the
  ability resolves.
- **The house has to know when, not only how.** It taps with the Net in the
  other player's turn, and trades with the Welder only where the returned card
  is worth more than the one given up, or less on the other side.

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
