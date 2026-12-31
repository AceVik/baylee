# Carrying a card with the pointer

[Documentation](../README.md) › [Client](../client.md)

**What this is.** Drag and drop at the table and in the lobby. **Normative.** **For** players and input developers.

**In short.** Lift a card and look for the lit destination. A rejected card travels back. Keep the same action available through buttons or keys so nobody has to drag.

**Cards are carried** (`tray::drag`), as one more way and never the only one.
A mouse carries from six pixels on. A finger rests 180 ms first, or takes a row
by its grip; one that moves sooner scrolls the list, and where nothing scrolls
it carries at once. A card a finger has rested on lifts (of a line its
picture), so that it is seen to come along. What was pressed is remembered
before the dialog is drawn anew (`press_the_cards`), which may fall into the
frame of the press. The dialog, the trigger sheet and the lobby share
`baylee_client_table::grasp` for the grip, touch hold and edge scrolling.

In the lobby (`lobby::carry`) the pointer lifts the card, the deck cover
or the player's portrait. A card keeps its size when its picture replaces
the drawn face. A label below says where it will go. The destination lights
up, the other choices glow faintly and a place that refuses it dims and
says why. Red means removal. Only destinations out of sight need a strip.
It takes the place of the builder's header or the book's page number or
bookmarks for the duration of the drag. Carry to its ends to scroll it.

On release the picture glides to its place and the count beats once.
A refused drop glides back. Only transforms change during the flight.
Reduced motion ends the flight and beat at once.

## What makes a carry

The [shared gesture](../../crates/baylee-client-table/src/grasp.rs) scrolls
within 40 pixels of an edge. Speed grows to 520 pixels per second at the
edge. Keep the pointer that began the press, even if a different finger
moves. The [zone handler](../../crates/baylee-client-table/src/hud/tray/drag.rs)
decides which destinations the question accepts. A drag must consume
the click so a release cannot also activate the card.

See [reordering cards](zones.md), [deck folders](../client-lobby/collection.md)
and [keyboard alternatives](../keyboard-map/defaults.md).
