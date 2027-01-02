# Rules revision 10

[Documentation](../README.md) › [Protocol](../protocol.md) › [Rules revision](rules-revision.md)

**What this is.** The **normative** differences from games below revision 10.
**For** anyone checking an engine hash or changing a card.

**In short.** Each change applies from revision 10 onward. Read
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
  triggers. As it resolves the owner is asked
  `YesNoPrompt::CastWithoutPaying`. If that ability is countered, the card
  stays in exile without time counters and is no longer suspended.
- A rebounding card triggers at its owner's next upkeep and asks the same
  question as it resolves.

Below revision 10 the counters went, and the questions were asked, with
nothing on the stack (`engine/progress/exile_keywords.rs`).

No question is new and no view field is. The view names the three abilities by
the reserved indices `AbilityRef::SUSPEND_COUNTDOWN`, `SUSPEND_CAST` and
`REBOUND`. Which sentence a client draws for them is in
[Which words belong to an ability](../client/sentences.md).
