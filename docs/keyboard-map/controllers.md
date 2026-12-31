# Playing with a controller

[Documentation](../README.md) › [Controls](../keyboard-map.md)

**What this is.** How to recognise the current selection and act on it.
**For** players and developers adding a screen.

**In short.** Move the ring with the cross or left stick. Accept chooses
what it surrounds. Use the top face button to send an answer or pass.
Back closes the innermost thing first.

## From the room to the table

On the Create-table page, move over a type to read it. Press Accept to
choose it. An arrow key can choose as it moves because Tab can take you
out of the row. The controller needs its directions to leave the row too.

At the table use the shoulders to reach a different part of the screen.
An open reveal can use them to turn pages. Hold the left trigger while
changing focus there. When the game asks for a number, up and down change
the number. On a card the right stick button keeps its picture open.
Hold the left trigger and press that button for text.

To go further, hold the right trigger for 0.6 seconds for the next phase
or 1.5 seconds for the next turn. A new question cancels the hold. A new
answer also has a short guard against a Send meant for the previous one.

## What to preserve

The two sides of the face buttons can exchange Accept and Back. Show the
chosen layout in the prompt. After mouse input a missing focus ring is a
reason to establish focus before using it. See [input and
prompts](../client/input.md) for the full button table, timing and exceptions.

[The reader](../../crates/baylee-client-core/src/padmap/reader.rs) turns
axes and buttons into presses and holds. [The mapping](../../crates/baylee-client-core/src/padmap.rs)
chooses the action for the current screen. [The table adapter](../../crates/baylee-client-table/src/pad.rs)
sends it through the same checks as a key. Keep Accept on
`ActivateCard`. Routing it through `Primary` could pass priority when
you only meant to inspect a card.
