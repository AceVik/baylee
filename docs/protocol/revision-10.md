# Rules revision 10

[Documentation](../README.md) › [Protocol](../protocol.md) › [Rules revision](rules-revision.md)

**What this is.** The **normative** differences from games below revision 10.
**For** anyone checking an engine hash or changing a card.

**In short.** Suspend and rebound use the stack, a mill that is too large is not
offered, the tokens for several permanents are made together, and a permanent
doesn't see what left before it entered. Each change applies from revision 10
onward. None brings a new question or a new view field.
Read [the compatibility rule](rules-revision.md#rules-revision) before adding
one.

## Suspend and rebound use the stack

Suspend's second and third abilities and rebound's delayed one are triggered
abilities (CR 702.62a, 702.88a). From revision 10 they go on the stack, so a
player can respond to them, counter them or order them among their own upkeep
triggers.

- As the upkeep begins, each suspended card of the player whose turn it is
  triggers. The ability removes one time counter if the card is still
  suspended as it resolves (CR 603.4).
- When the last time counter goes, whatever took it, a second ability
  triggers. As it resolves the owner is asked
  `YesNoPrompt::CastWithoutPaying`. If that ability is countered, the card
  stays in exile without time counters and is no longer suspended.
- A rebounding card triggers at its owner's next upkeep and asks the same
  question as it resolves.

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

## Tokens for each of several permanents are made together

"For each permanent put into a graveyard this way, its controller creates …"
(`ForEachRemembered` around one `CreateTokensFor` of the event's player) makes
the tokens of a player in one creation, from the active player on. "Those tokens
plus an additional Food token" then adds one Food. Below revision 10 each
permanent had a creation of its own (`resolve/tokens.rs`).

## A permanent doesn't see what left before it entered

An ability that triggers when something dies, is sacrificed or leaves the
battlefield looks back to right before that event (CR 603.10a). From revision 10
a permanent that the same resolution puts onto the battlefield afterwards
doesn't trigger for it: returned by Living Death, Blood Artist sees none of the
sacrificed creatures, and Goblin Welder's artifact doesn't see the one it
replaces. Below it such a permanent did trigger
(`trigger/events.rs`, `came_after`).
