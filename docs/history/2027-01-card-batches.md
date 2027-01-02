# Card batches in January 2027

Dated entries, newest first. What to ask of a card is in
[How to review a card](../cards/learnings.md).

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
