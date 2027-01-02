# Rules revision 10

[Documentation](../README.md) › [Protocol](../protocol.md) › [Rules revision](rules-revision.md)

**What this is.** The **normative** differences from games below revision 10.
**For** anyone checking an engine hash or changing a card.

**In short.** Suspend and rebound use the stack, a mill that is too large is not
offered, the tokens for several permanents are made together, a spell rebounds
only for the player whose hand it came from, and "every creature type" is the
list of the rules. Each change applies from revision 10 onward. None brings a
new question or a new view field. Read
[the compatibility rule](rules-revision.md#rules-revision) before adding one.

## Suspend and rebound use the stack

Suspend's second and third abilities and rebound's delayed one are triggered
abilities (CR 702.62a, 702.88a). From revision 10 they go on the stack, so a
player can respond to them, counter them or order them among their own upkeep
triggers.

- As the upkeep begins, each suspended card of the player whose turn it is
  triggers. The ability removes one time counter if the card is still
  suspended as it resolves (CR 603.4).
- When the last time counter goes, whatever took it, a second ability
  triggers. As it resolves, the player who controls it is asked
  `YesNoPrompt::CastWithoutPaying`. If that ability is countered, the card
  stays in exile without time counters and is no longer suspended.
- A rebounding card triggers at its owner's next upkeep and asks the same
  question as it resolves.

The player who controls one of these abilities is the owner of the card, except
for a copy: "you may cast this card" is then said to whoever controls the copy
(CR 109.5, 707.10), and that player casts the card.

Below revision 10 the counters went, and the questions were asked, with
nothing on the stack (`engine/progress/exile_keywords.rs`).

The view names the three abilities by the reserved indices
`AbilityRef::SUSPEND_COUNTDOWN`, `SUSPEND_CAST` and `REBOUND`. Which sentence a
client draws for them is in
[Which words belong to an ability](../client/sentences.md).

## A mill that is too large can't be chosen

A player who may mill a number of cards can't choose to when their library
holds fewer (CR 701.17b). From revision 10 such an offer is not made, and
"if you don't" happens. Below it the player was asked, and a yes milled what
there was (`resolve/milling.rs`). An instruction to mill goes as far as it can in
every revision.

## Rebound asks whose hand it was

Rebound is about a spell "cast from your hand" (CR 702.88a), and you are the
player who controls it as it resolves. From revision 10 a spell that somebody
took over with Aethersnatch goes to its owner's graveyard. Below it the spell
was exiled, and its owner was asked to cast it again
(`engine/progress/stack.rs`).

## Every type is a type of the rules

The subtype catalog also names types that only cards outside the rules print,
such as Chicken and Cloud (`SubtypeSet::OUTSIDE_THE_RULES`). From revision 10
"every creature type" and "every land type" leave them out, and nobody is
offered one to choose (CR 205.3i, 205.3m). That changes the types of a
changeling, a count of them and the menus. The ids stay, and below revision 10
all of them count (`every_type.rs`).

## Tokens for each of several permanents are made together

"For each permanent put into a graveyard this way, its controller creates …"
(`ForEachRemembered` or `DestroyAllThenForEachDestroyed` around one
`CreateTokensFor` of that player) makes the tokens of a player in one creation,
from the active player on. "Those tokens
plus an additional Food token" then adds one Food. Below revision 10 each
permanent had a creation of its own (`resolve/tokens.rs`).
