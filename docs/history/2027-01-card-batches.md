# Card batches in January 2027

Dated entries, newest first. What to ask of a card is in
[How to review a card](../cards/learnings.md).

## 2027-01-02 — The reader: emblems for another player

Four planeswalkers: Garruk, Apex Predator, Ob Nixilis Reignited, Chandra,
Awakened Inferno and Will Kenrith. "Target opponent gets an emblem with …" and
"each opponent gets …" are `Effect::CreateEmblemFor`
([the card language](../card-dsl.md)).

- **"You" in an emblem is its owner** (CR 114.2), not the player whose card made
  it. A language-model seat read such an emblem as the planeswalker's card in the
  command zone; it is told now whose it is, who "you" is and what it says. The
  house AI asks whether the emblem hurts its owner.
- **An emblem belongs to its owner when players leave.** It stays when the
  planeswalker's player leaves, goes with its own, and nobody who has left gets
  one (CR 800.4). Play such a card with three players.

## 2027-01-02 — Sixty playable cards read again

A full run keeps a playable card's definition and lists the cards it reads
differently now. All 222 of that list were compared with their printed text.
Sixty were wrong and are right from
[rules revision 10](../protocol/revision-10.md#sixty-cards-read-as-they-are-printed)
on. The others say the same in other words and stay.

- **A card on that list can also show a fault of the reader.** Seven energy cards
  ("you may pay {E}{E}. When you do") would have let a player pay a part, Lunar
  Rejection's brackets hid the word "creature", and an Aura for a creature or
  Vehicle lost its Vehicle. Read the list after each change of the reader.
- **`optional` beside a search with a stated quality says nothing**: such a search
  may always find nothing (CR 701.23b). The 124 cards that differ in that word
  alone stay as they are. None of them searches for "a card".

## 2027-01-02 — The reader: what a player or a permanent does

60 cards, all read from the scripts: "whenever you proliferate", "complete a
dungeon", "become the monarch", "get one or more {E}", "activate an exhaust
ability", "tap an untapped creature an opponent controls", "a spell you control
counters a spell", "whenever a source deals damage to this creature", "if you
chose a creature other than this as your Ring-bearer", "creatures with no
abilities", "total toughness" and "exile all … until this leaves the
battlefield". The words are in
[the card language](../card-dsl.md#things-done-at-once-22122026).

- **A cost and an attack tap too.** "Whenever you tap an untapped creature an
  opponent controls" can only be told of an effect, so the reader takes it for
  other players' creatures and refuses it for your own.
- **The counters of a creature that died are on the permanent, not on the card.**
  The event's object is the card in the graveyard, which has none. Play such a
  card with two kinds of counters.
- **A script may say one sentence twice.** The Pride of Hull Clade's effect
  carries the trigger that the creature is given on the next line. Read as
  written it drew twice. An effect is no card, so a trigger of its own about
  itself never happens.
- **A number can be right in one instruction and 0 in the next.** What died and
  how many counters it had is known only while the ability resolves. Exiling
  cards to play them asked elsewhere, and Shadow Urchin exiled nothing. So did
  Dead Man's Chest, which was playable: right from
  [rules revision 10](../protocol/revision-10.md) on. Play a counted number once
  with each instruction that takes it.
- **"Activate only once" is no exhaust ability** (CR 702.177a). Both can be used
  once, but only one of them is heard by "whenever you activate an exhaust
  ability".

## 2027-01-02 — The reader: triggers on one kind of event

26 cards, all read from the scripts: "whenever a creature you control explores",
"whenever a +1/+1 counter is put on", "whenever you copy a spell", "whenever a
player shuffles", "enters from a graveyard". The four triggers are in
[the card language](../card-dsl.md#things-done-at-once-22122026).

- **"A counter" is each counter, "one or more counters" is each time.** Three
  -1/-1 counters on one creature are three triggers for Flourishing Defenses and
  one for a card that says "one or more". Play such a card with a spell that puts
  several counters at once.
- **"Enters from your graveyard" and "you cast it from your graveyard" are two
  events.** A spell enters from the stack. No permanent does both, so the two
  halves of Prized Amalgam are two triggers and never fire together.

## 2027-01-02 — The reader: earlier steps, tested players, suspended cards

202 cards, all read from the scripts, with no definition written by hand: 85
that had been read in full without anybody admitting them, 117 from new
readings. What the reader learned: cards and players an earlier step named,
targets on the stack by their kind, a target player of whom more is said
(`TargetSpec::PlayerWho`), "that player loses the game" and "target permanent
or suspended card" (`TargetSpec::PermanentOrSuspended`). The new words are in
[the card language](../card-dsl.md).

- **"The first target" and "that permanent" are two things.** Orim's Thunder
  destroys one target and deals damage to another by the mana value of the
  first. Inside a second target every `Amount::Target…` is about the second, so
  the reading dealt the wrong damage and looked right. The card stays a stub and
  the reader refuses the sentence. Play such a card with two targets whose mana
  values differ.
- **A refusal can cost more than the fault.** The first version of that refusal
  took in every bite and fight card. The full run stopped and named 65 playable
  cards it would have lost. Make a dry run after each refusal.
- **A keyword can't follow a number that changes.** "Creatures with power 5 or
  greater can't block" as a keyword is given when the ability resolves. As
  `Modifier::CantBlock` it is asked as blockers are declared. Shrink the
  creature in between.
- **"With lesser mana value" in a resolving ability** was measured by 0 when the
  card is chosen from a graveyard without a target. Death's Oasis found nothing.
  Right from [rules revision 10](../protocol/revision-10.md) on.
- **A clause between "when" and the effect is asked twice** (CR 603.4).
  Liberator's second "if" was read for the resolution only. Once it was asked as
  the spell is cast too, nothing triggered: the trigger had not been told which
  spell its event was.
- **How a player is asked depends on who asks.** A spell asks for one target
  player with `ChoosePlayer`, an ability with `ChooseTargets`. A test that
  answers the wrong one fails before the card does anything.
