# What a seat can see

[Documentation](../README.md) › [Client](../client.md)

**What this is.** The boundary between rules and drawing. **Normative.** **For** host and client developers.

**In short.** A card back stays a back until the view identifies the card. Build the picture from what this seat received, even when the host runs on the same machine.

## The wire view

A client cannot run the layer system, so `PublicObject` carries **projected**
characteristics (name, P/T, types, colours, keywords), not the printed card.
An anthem, a clone, or an animated land arrives already resolved.

The label beside a Class permanent starts at Class level 1 and updates when
its designation changes. A higher level remains visible through a change of
type or face. The detail label identifies any level counters separately.

Stun counters are named on the same label, in full at both sizes ("1 stun
counter"): they are why a tapped permanent stays tapped (CR 122.1d), and the
counter chip carries ±1/±1 alone. An effect
that keeps a permanent tapped without a counter, such as Ojutai, Soul of
Winter's "doesn't untap during its controller's next untap step", an exert
or a Paralyze, comes as `PublicObject::does_not_untap` (view 115) and is
labelled "Doesn't untap" ("Enttappt nicht"), before the counters. The flag
is the untap step's own reading for the controller's next untap step, so the
label goes away with the step it held.

A hidden library has no list of contents in the view. Another hand
normally arrives as a count. Only show its cards when the view supplies
them, for example in `shared_hands` or `controlled_hands`. A face-down
permanent’s `card` is `None` for anyone without permission to look. `library_tops`
contains a publicly revealed top card (Courser of Kruphix) or the current top
card its owner may privately inspect (Gwenom, Remorseless), never the cards
beneath it. A newly exposed top stays hidden until the cast that exposed it
finishes. Visibility alone grants no play permission: the engine's `lands`
and `cast_ways` do. A playable top land uses the ordinary land-play gesture,
including an MDFC's land face beside its spell route. Gwenom's
`CastModeKind::LibraryTopLife` is a distinct alternative-cost route, not a
normal cast of the visible front. Its chooser preserves the announced face,
modes and kicker and plans only `CastModeDesc::cost`, the remaining mana; zero
remaining mana is a valid empty plan. The life payment itself is never
converted into mana or planned a second time.

`GameStatic` (seats + print table) is sent once; `PlayerView` is a full
snapshot per change, which makes reconnects trivial.

## 2.5D

Cards are textured quads lying on a 3D table; everything a player *reads*
(prompt, hand, stack, life, threat lines) is a 2D overlay. Tapping is a
rotation, and focusing an opponent is a camera move rather than a re-layout.

The card is a rounded slab built by hand (`table.rs::rounded_card_mesh`): a
rounded rectangle carrying the printed face, with a thin wall around its edge
and no bottom (the camera never goes under the table). The wall borrows the
UV of the face vertex above it, so a card's edge is whatever colour its
border is — black for most cards, which is exactly right. `CARD_THICKNESS` is
far more than a card's real proportion, and deliberately: at any camera
distance a player uses, a true 1/50th would be a fraction of a pixel.

Under it is a **contact shadow** — one quad a little larger than the card,
carrying a painted halo that is dense under the card and gone by its own
edge. It is a child of the card, so it follows the tap rotation and the hover
lift with nothing to keep in step. It is a shape, not a cast shadow: a real
one would need the table to be lit, and everything down there is unlit on
purpose.

Neither reads at a purely top-down camera, which is why `CAMERA_LEAN` exists.
The table is read from above — a four-seat pod ring is laid out for a plan
view — but a camera exactly overhead throws away every cue that a card is an
object: the edge projects to nothing and the shadow hides underneath. About
14° off vertical is the compromise.

It was 22°, and what moved it is that a lean is paid for by the seat furthest
from the camera and collected by the seat nearest it — which is always the
player's own. Three boards laid out at exactly the same 12.0 units were drawn
450, 381 and 378 pixels wide, so the one board a player compares every other
against was the odd one out, and a free-for-all looked like a format it was
not. Halving the lean and halving `FOV` together — the same table framed the
same way, from twice as far off through half the angle — bring that spread
from 18.9% to 6.3%, and the seats that give nothing up are the opponents': it
is the player's own board that comes back to the size of theirs.
`every_seat_is_drawn_a_board_of_the_same_width` is the bound. The few per cent
left is the foreshortening of a board turned away from the camera, and the
only way to spend that is a lean of zero, which is a table of decals.

The mesh has five tests of its own, and it is worth knowing why. It shipped
once with every corner arc sweeping the quarter turn belonging to its
neighbour: the outline folded through the middle twice and every permanent on
the battlefield drew as a small bright X. Nothing caught it, because the test
that existed — `an_untapped_card_lies_flat_on_the_table` — asks whether the
*transform* is flat, and it always was. The mesh is now checked for what
actually went wrong: that the outline turns one way and closes exactly once,
that it covers the area a card of that size should, that every face triangle
faces the printed side, that the wall closes around the card facing outwards,
and that the face sits on top of the slab rather than level with it.

## Embedding

`DuelPlugin` creates no window and no schedule of its own. An application adds
it, installs a host, and sends `DuelCommand::Open`; the duel takes the screen
and returns it on `Close`, reporting through `DuelReport`. `DuelSet::{Sync,
Input, Present}` let the host application order its own systems around it.

`Close` now really does hand the screen back: the 3D stage was always torn down
there, but the overlay was not, because nothing had ever closed a duel and come
back to something else. `hud::despawn_overlay` runs beside `table::despawn_stage`
and resets `HudRevision` with it — a revision describing a tree that no longer
exists would make the next duel's first frame skip its own rebuild.
