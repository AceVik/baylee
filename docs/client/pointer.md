# What a click reaches

[Documentation](../README.md) › [Client](../client.md)

**What this is.** Pointer hits and the change between keyboard and pointer. **Normative.** **For** players and input developers.

**In short.** A press should reach the visible control once. A pointer resting over the table must not steal a selection you just made with keys.

## Before the pointer speaks, the table has to be pickable

Bevy's picking has one pointer and several backends, and only the **UI** one
is installed by default. The hand bar, the prompt bar and every button are UI
nodes, so they answered; the felt is `Mesh3d`, and for it `Pointer<Over>` and
`Pointer<Click>` never fired at all. Not rarely — never. The consequence was
not a missing feature but three finished ones that nothing could reach:
`Interaction::activate` was written and wired to `input.rs` and still left a
Forest inert under the cursor, a permanent had no hover preview, and the piles
beside a mat could not be opened. All three came back with one line,
`MeshPickingPlugin`, and the `mesh_picking` feature it needs.

That line is easy to lose again, so it is worth knowing what holds it: the
path names the module the cargo feature gates, so a later
`default-features = false` audit that drops the feature breaks the build
rather than the table.

The other half of "pickable" is what a button is made of. A `Text` is a
`Node`, so a label inside a button is a pickable child standing in front of
it, and `PickingInteraction` stops at the letters: the button lit up under
the pointer in its padding and went dead across the middle. Every label
inside a control is `Pickable::IGNORE` — the lobby's `button` and `chip`
always did it, the phase rail and the prompt slip did not, and the seat tabs,
the menu buttons, the armed row and both choosers were caught by the same
sweep a milestone later. It is worth
measuring rather than reading, because the symptom is indistinguishable from
an animation that was never wired: the diff over the word was 0/0/0 and the
diff over the same button's padding was 155/156/148.

## The overlay lines up with itself

Every panel that floats over the table now measures from the same two
numbers, `hud::EDGE` and `hud::ABOVE_HAND`. Before them the tab bar held its
tabs 8 from the window's edge, the phase rail under it held its steps 10, and
the mana chip and the prompt slip stood 12 — three left edges down one side
of one screen. Vertically the chip cleared the hand bar by 10 and the slip
beside it by 12. Each was defensible on its own and wrong beside the others:
the eye reads a shared margin as a decision and four near-misses as an
accident.

Three of the pass's findings are worth keeping, because each is a shape that
recurs rather than a pixel that was off.

**A state-dependent border moves the row it is in.** `bevy_ui` adds a border
to an auto-sized node's box, so the seat tab's rim — one pixel at rest, two
when active or focused — made the tab whose turn it was two pixels taller and
wider than its neighbours, and the whole strip shifted sideways as the turn
passed. The rim is two pixels always and says what it has to say in *colour*:
`ACTIVE` for the turn, the seat's own identity colour for the focus, that
same colour at 40% alpha at rest. The priority caret is the same rule from
the other side — it is drawn whatever happens and merely goes `Color::NONE`,
because a marker that appeared and vanished shoved every seat beside it. It
stands in its own column rather than inline, which is what lets the tab's two
lines share a left edge; inline, the caret indented the name by its own
advance and left the counts hanging seventeen pixels to its left.

**The strip has to state its own height.** The tab bar was auto-sized, so a
tab that grew simply grew *under* the phase rail: measured on the running
client, the active tab's gold bottom border read (72, 55, 31) where its top
read (214, 163, 79) — the same gold seen through 88% black. `hand::TAB_H`
states it now, and the number has **no slack in it**: a tab is 2 + 2 of
border, 4 + 4 of padding and two line boxes of 16.8 and 13.2 with 2 between
them, which is 44, and the strip's own 6 above and below make exactly 56.
Confirmed on screen — the tab's top border is drawn at logical y 6 and the
bottom of its bottom border at 50.

That exactness is the point, and it has a consequence worth stating on its
own: **a third line in a seat tab does not fit, and does not fail loudly
either.** The commander-damage track (CR 903.10a) was one, and it appears
only once a commander has connected — so no ordinary game showed it. Forced
on and measured, the tab stood 58.5 tall, its top border cut off by the
window's edge and its bottom border drawn over the phase rail. It sits beside
the life total now, on the same row, where it costs width instead — the
cheaper of the two on a strip that states its height and does not state its
width, and where a *second life total* belongs anyway. That is not free
either: the bar neither wraps nor clips, so eight seats all carrying a track
widen every tab by about ninety pixels, which is a thing to measure when a
table that size is playable. `nothing_new_is_stacked_into_a_seat_tab` counts
the calls that stack a row into a tab and expects two, because the layout
that would prove it exists only inside a running renderer.

**`Feel` owns `BackgroundColor` every frame, so a fill it does not know about
is a fill that lasts one frame.** That is why the answer chooser's brass
highlight belongs in `HudRevision`: `chosen_index` was the one input the
revision never compared, so the highlight followed the pointer (which rebuilds
the tree) and not the keyboard (which does not). `every_field_of_the_revision_
is_both_compared_and_assigned` reads the struct's field names out of
`hud.rs` and checks each against both halves of `overlay.rs`, so the next
field added cannot be forgotten the same way.

The fill under a control that is *off* is `palette::SLIP_GHOST` and never
`Color::NONE`, which is not "no fill" on a node carrying a drop shadow — it
is a hole with the shadow visible through it.

## What takes a pointer's hit

No press reached a card once, and how that was found is worth keeping.
Reading the HUD for a full-screen node that might be swallowing the ray found nothing — `HudRoot` has carried
`Pickable::IGNORE` since it was written. A temporary probe over `PointerHits`
answered it in one build instead:

```text
order=0.5  [772v25/ui3456x2104/d=0.00]   the full-window HUD node — reported, but
                                         neither hoverable nor blocking
order=0    [384v8/mesh-card/d=29.85]     the mesh backend, once it exists
```

Three readings, one build: whether the mesh backend produces hits, whether
anything above it blocks them, and whether `pointer_hover` consumes what
arrives. Before the plugin the second line was simply absent.

A card carries no `Pickable` of its own. That was tried and made no
difference — `MeshPickingSettings::require_markers` is `false` by default, so
every visible mesh with an `Aabb` is a target already. What the table carries
is the opposite marker: the felt slab, the generated table quads, the zone
recesses, the face-down pile backs, the counted-stack backs and every contact
shadow are `Pickable::IGNORE`, so nothing under a card can answer a click
meant for the card.

## One press of the finger is one click

A worn mouse switch bounces: one press reaches the client as press,
release, press, release, the second pair a few milliseconds after the first
(an echo could pass the next question too). `crate::chatter` drops the echo before anything can
read it: `drop_chatter` filters bevy's `PointerInput` in `First`
(`PickingSystems::PostInput`), after the backends wrote it and before
`pointer_events` turns it into `Pointer<Press>` and `Pointer<Click>`, so
`ButtonClick`, `pointing::pointer`, every observer and
`ui_button::redrawn` see one click without knowing why. A mouse press less than
`CHATTER` (35 ms) after the same button came up, within `SAME_PLACE` (4 px)
of it, is swallowed with its release; nothing here reads a double click, and
a hand clicking as fast as it can leaves some 50 ms between letting go and
pressing again. The input carries no time of its own, only the frame it is
read in, so the gap counts the release's whole frame as possibly spent: a
press is swallowed only when it was under 35 ms behind however early the
release came, and kept whenever a long or hitching frame leaves that open.
A bounce can slip through a slow frame; a click a hand made 35 ms or more
after the last is never eaten. At 60 frames a second a bounce read in the
release's frame or the next is caught (`chatter::tests`). A bounce inside a
held press leaves the first click standing, and the swallowed press is
handed back once the pointer travels `DRAG` (6 px) with the button down, so
a drag still starts. Touch is not filtered, and neither is
`ButtonInput<MouseButton>`, whose readers here close, park or start
something on a press and do it once either way. Dev-control's presses are
trusted (`Debounce::trust`): they are frames apart and meant, however fast
the frames run.

The filter keeps a cursor of its own rather than reading "this frame's"
buffer: under `TimePlugin` the buffers swap only after a fixed update, so at
120 frames a second the current one still holds input every reader has
read. On a frame with something to drop it clears the buffers and writes the
new survivors again; `clear` keeps the count, so they arrive past every
reader's cursor, once (`chatter::tests`).

## The pointer only speaks when it moves

`Pointer<Over>` fires when the *card* moves under the pointer exactly as
readily as when the pointer moves over the card — and on this table the cards
are always moving: a repacked lane, a tap, a hover lift, a permanent arriving.
A pointer left resting anywhere near the board therefore re-pinned
`Duel::hovered` every few frames, and the keyboard cursor could not walk at
all. Measured at a live table: twelve `KeyD` presses with the pointer over a
hand card moved the cursor once; with the pointer parked over empty felt the
same twelve cycled the hand cleanly. A game that had been played that way for
half an hour then stalled outright — four legal land drops on offer and the
cursor pinned to a permanent that was not one of them.

So `pointer_hover` accepts `Over` and `Out` only in the few frames following a
real `CursorMoved`, and drains them otherwise. The keyboard wins a tie, the
mouse takes the cursor back the moment it actually moves, and the grace of a
few frames covers the gap between the cursor event and the picking pass that
follows it. This is what the keymap's commitment — every choice answerable
without a pointer — costs in practice: not a key that was missing, but a
pointer that would not stay quiet.

That silence has a cost of its own, and it took a photograph of a live game to
see it: a card can *leave* while the pointer rests on it. Playing the card
under the cursor is the ordinary way — the overlay is rebuilt whole, the node
the pointer was over is despawned, and Bevy fires no `Out` for an entity that
no longer exists. Nothing moved, so nothing spoke, and the preview of the card
you had just played stood over the middle of the table until you happened to
hover something else.

So the hover is held against the **kind of entity that reported it**
(`HoverSource::{Hand, Table, Elsewhere}`), re-checked every frame *before* the
grace window — the pointer's stillness is the problem, not a reason to stay
quiet. The source is what makes the check possible: a land goes on existing
under the same `ObjectId` once it is played, so "does this object still
exist" finds it on the battlefield and keeps the preview open. The true
sentence is that it is no longer *a hand card*.

The source is only sound because the system also notices when it is **not**
the author. `Duel::hovered` has four writers — this system, `move_cursor`, the
click on nothing, and Cancel — so `pointer_hover` remembers the value it left
behind and reads any difference as somebody else's write, which resets the
source to `Elsewhere`. Without that, the keyboard cursor walking off a
permanent and onto a hand card would meet a stale `Table` source, fail to find
itself on the table and be cleared on the very next frame: the same stall as
above, through a different door. `Elsewhere` clears only when the object has
left the hand *and* the table, and that union is the keyboard cursor's own
invariant rather than a weakening of the two above. The two kinds of hover
are valid for different reasons: a *pointer* hover holds while the pointer is
over the entity that reported it, a *keyboard* cursor while its object is
anywhere in `cursor_grid` — which spans the hand and every pod's lanes. An
`ObjectId` survives a zone change, so a card played off the cursor is still in
the grid, one row down, and `move_cursor` keeps navigating from it. Clearing
it there would drop the player's cursor, not a ghost.

## When the pointer takes over again

**And the grace window is rearmed by the pointer, which is what let the
flicker back in.** `*grace = 3` on every `CursorMoved`, so a player *moving*
the mouse across their own lands holds it permanently open. What blinked there
was reported as "sometimes it flickers strangely", and the cause was not in
this file at all: **the hover preview was pickable, and a board card's preview
opens centred on the window — exactly where a player's own lands sit.** The
panel therefore landed on the pointer that opened it. `Out`, preview closed,
`Over`, preview back, for as long as the pointer kept the grace window alive.
The tooltip frame did carry `Pickable::IGNORE`; the card face inside it did
not, and `Pickable` does not inherit.

Standing still is the worse half of the same bug, and the one that made it
legible. With the pointer at rest the grace window expires mid-oscillation,
and the `Out` it discards is the only one there will ever be — the card has
left the hover map, so every later `Out` names the panel and matches no
`CardVisual`. The hover latches, and `/state` reports a card the pointer left
minutes ago.

Reading the picking code did not find this; photographing the table did.
`/state` said `hovered` never cleared, which reads as a picking failure and
sent two sessions after one. What settled it was a screenshot: an opponent's
permanent cleared perfectly and one of the player's own never did, and the
difference between them was not in their entities but in where each one's
preview panel opens. The rule that follows is worth more than the fix — **a
description of a thing must not be able to take the pointer from it**, which
is now one recursive `Pickable::IGNORE` in `hud/overlay.rs` rather than a
property each face is trusted to remember.

**That fix did not close the report, because the report had two causes.** The
owner played again and said the flickering remained, and the second one was
not a hover at all: `card_ui.wesl` coated every card in a metallic sweep on a
continuous six-second loop, so the whole hand bar changed a little on every
frame with nothing hovered, nothing moving and nobody's turn. A 24-by-16 grid
of mean absolute pixel difference over two frames of a still table read 18–30
per cell across the hand and 0 across the felt, which is the shape of the
answer: a repositioning bug moves cards, and the cards had not moved. The
sweep is one-shot now (`sheen.rs`, `f8e4350`) and the same grid reads a
maximum of 2.4 with the hand at 0–2. The lesson is the one this section
already teaches, applied to a second reading of the same report: a fix that
was measured on the fault it *found* still has to be measured against the
sentence that was reported.

A guard on the `Out` was tried first and is worth writing down, because it
looked so much like the answer: a card still gliding is the thing that moved,
so drop its `Out`. That is wrong twice over. It fires *exactly* when a pointer
leaves a card mid-lift, which is the ordinary case rather than a rare one; and
the dropped `Out` is the only one there will ever be, for the same reason as
above. Deferring rather than dropping fails identically. It also never
explained the measurement, which is what eventually sank it.

The lift geometry was a **second** defect, found while chasing the first and
fixed on its own merits rather than because it caused anything: **a hovered
card's growth must cover its own rise.** A lift of `y` shifts the footprint
along the felt by `y * CameraRig::lean`; growth moves every edge out by half
the card's *smaller* dimension times `scale - 1` — smaller, because the shift
is in world space, always straight away from the viewer, while a pod is rotated
to face its own seat. While the second covers the first, a pointer inside a
card cannot end up outside it. `covered_lift` in `table.rs` is that bound, and
the `const _: () = assert!(…)` lines under it are what make a tuning session
fail to compile rather than fail on the table — the step from hover to
selected included, since that is a rise like any other. The shipped numbers
missed it by nearly double. Both lifts came down and both scales went up,
which is the better affordance anyway: a card that grows says "this one" more
plainly than a card that rises.

A lean that varies (above) then put a second edge on that bound, and took the
margin back. Every one of those assertions divides by the lean, so each is
hardest to satisfy at the *steepest* shot — and checking them at `CAMERA_LEAN`
after `DUEL_LEAN` existed was checking them at a shot the commonest desktop
case does not use. They are written against `STEEPEST_LEAN`, the larger of the
two, and that alone does not compile: at `DUEL_LEAN` the cap is exactly
`scale - 1`, because a card is one unit wide and 0.5 is precisely the lean at
which a rise stops being covered by its growth. The shipped lifts sat *on* that
line — 0.06 against a cap of 0.06, 0.12 against 0.12 — which is not a margin,
and in `f32` the first of them fell on the wrong side of it by one part in a
million. So the lifts came down a second time, to 0.05 and 0.10: what a steeper
shot has to buy is headroom, not another equality. Steepening the shot again
is now a compile error rather than a card that slides out from under the
pointer and flickers.
