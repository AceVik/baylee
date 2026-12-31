# Looking around the table

[Documentation](../README.md) › [Client](../client.md)

**What this is.** Framing the board and visiting a seat. **Normative.** **For** players and camera developers.

**In short.** Visit a seat to read its board. The camera must stay steady when a question opens so the card under your pointer stays there.

**The camera frames the table against the window it is seen through, not
against the window.** The HUD is not beside the battlefield, it is on top of
it: the hand bar is an overlay on the same full-window camera. It used to be
far more than that — a strip of seat tabs and a phase rail under it took 110
logical pixels off the top of every window, in every game, and both of them
said what [the seat bar](bar.md) now says on the seat's own mat, so `Canvas::hud`
has a `top` of zero. The rig used to be a
hard-coded twenty units aimed at the middle of the felt, and the result was
that the local seat's own mat projected *below* the hand bar — a player could
not see their own creatures, which makes every other piece of board legibility
moot. `CameraRig::home` computes the shot from `TableLayout::extent` and a
`Canvas` that reserves room for the permanent HUD. `table::frame_table`
refits the current view when the seats, focus or window change.

**A steady table**. Opening, growing or folding the
stack leaves the cards under the same screen pixels, however long a spell
waits. The answer drawer, menu, tray and log also open over the table.
The desktop hand row may slide away when empty, but keeps its reservation
through the last cast and the next draw. The phone drawer, spectator and
replay controls still determine the available space. `TableSpace` measures
the players' strip on compact rings. The framing tests in
`table::camera::space` check both the target and the rendered camera.

**Inspecting the board.** A two-finger gesture over the felt pans and
zooms about its centre. On desktop, drag with the middle button to pan or
hold Ctrl and drag vertically with that button to zoom. The wheel stays
with scrollable panels and the arrow keys stay with the focused control.
Home restores the fitted view. An explicit seat visit, arrangement change
or resize also clears the close-up (`table::camera::inspection`).

**The lean is not one number any more.** A **duel on a wide window** blends
from `CAMERA_LEAN` (0.36) towards `DUEL_LEAN` (0.62) as the window grows past
800 logical pixels, and a duel on a narrow window keeps the upright shot. It is
written as a blend and not a switch because the alternative is a camera that
jumps as a window is dragged across one pixel. A **ring of three or more
seats** takes this device's `RingLean` (DESIGN-v7 D20, `ClientSettings::table`):
the steep 0.62 by default, which draws my own board about a third larger at
three and four seats and gives up equal home widths (the visit equalises
them), or the flat 0.36 the rings had before, where every board is drawn
within the old bound (`at_the_gentle_lean_every_seat_is_drawn_a_board_of_the_same_width`).
A phone's ring takes 0.50 and frames its own pod and the dial.

**Where a visit stands** is the device's `VisitCamera` (D21), and its default
is **Automatic**.
a teammate's board seen from behind it, as if sitting beside them, an
opponent's from across, read as a duel opponent's (with no teams, every other
seat is an opponent). The relation is `Shot::teammates`, from the roster's
teams in `GameStatic`, never anything hidden. Every camera arrangement keeps
it (the ring's orbit, the upright ring's zoom at yaw π);
`visit_tests::an_opponent_is_visited_from_across_and_a_teammate_from_behind`.
Behind, behind-with-the-dial and across stay choosable. A settings file's
`"visit": "behind"` was v7's default and is written whether chosen or not,
so it reads as Automatic; an explicit Behind is written `"behind_seat"`.
`a_ring_takes_the_chosen_lean_and_a_narrow_duel_the_upright_one` holds the
cases apart, and **`CameraRig::lean` is the value everything downstream
reads** — the projection test writes it out forwards
rather than reusing the constant, which is what caught the fit when the
constant stopped being the whole answer.

The inversion is exact rather than tuned, which is why it is arithmetic and
not a magic number per screen size. With the eye at distance `D`, the lean
`L` = `CameraRig::lean` and `C = 1/√(1+L²)`, a felt point `s` units from the look
point along the screen-vertical has camera-space `depth = D + L·C·s` and
`height = C·s` — the cross terms cancel — so `s = D · ground(q)` is linear in
`D` and the fit is a division. `table.rs::camera_tests` projects the four
corners of every pod *forwards* (written out a second time on purpose: a test
that reused the inverse would agree with it however wrong both were), at two
through eight seats and on a phone-shaped window, and asserts each one lands
inside the band a player can actually see.

Sideways the measurement is taken at the table's **near** edge, not at the look
plane. A perspective camera sees less felt where the felt is closer, so the band
under the front row is narrower than the one through the middle — measuring in
the middle put a four-seat table's outermost mat past the rail. Once the far
edge is pinned the near edge's depth is linear in the eye distance as well, so
this stays one division.

The distance is clamped before the look point is computed from it, not after.
Aiming for a camera the clamp then moves is the one way this puts the table off
screen with every formula still right — the far edge gets pinned for an eye
that is not there. Clamped first, a table too big for `MAX_DISTANCE` keeps its
far edge at the top of the window and overflows in front of the local seat,
which a player can pan out of. A four-seat table on an upright phone is that
case, and no camera fixes it: at the width it needs the felt's own edge comes
into frame. It used to be said that this waited on the rail coming off the top
of the window and `Canvas` changing. That has happened, and it did not fix it:
the phone's problem is the ring's shape against a tall window, not the hundred
pixels the HUD was taking.

## The step at the centre

**The pool says which step it is.** The rim already answers *whose* turn it
is; where in the turn we are was only ever readable off the rail, in text, at
the far edge of the screen. `tabletop::phase_light` gives each of the twelve
steps a lamp — cool and low through the beginning steps, the pool's own
candlelight through a main phase, an ember rising into combat that peaks at
damage, dusk at the end — and `table::sync_phase` eases the middle of the
table towards it. Combat is the case it is for: a board going warm as
attackers are declared says "something is about to happen to you" faster than
a highlighted row.

Three things keep it from becoming noise, and all three are the kind of
mistake that is obvious only afterwards. It is a **wash**, blended over the
pool, not a multiplier into it — multiplying candlelight by a cold colour
gives grey, which is how a tint like this normally fails. It leaves the
**firewheel alone**: that is the colour wheel, the one thing on the table
that has to stay literally true, and a red cast over it would be lying about
colour identity. And it is sized against the *ring*, not against the pool's
quad — the first version was 42 units wide at alpha 0.34 and read as "the
table is red" rather than as a lamp over the middle of it. The colours
themselves are argued with in `tabletop`'s tests (combat peaks at damage, a
main phase barely washes at all, no step is a saturated filter) rather than
looked at in a screenshot.

Everything down here is `unlit`, and stays that way: card art must never be
tinted by scene lighting, because colour identity has to be readable at a
glance. The table gets its depth from shading painted into the textures
instead — so the stage has no light in it at all, and the camera carries
no tone curve: `Tonemapping::Linear`.

Naming it is worth it: in an unlit scene every number already *is* a display
value, so a tone mapper reading them as radiance would be wrong, and a future
default doing it quietly would be very hard to see. It said `None` until bevy
0.20, which made `None` a full passthrough — no deband dither, no clamp of
negative channels, and a warning next to the `DebandDither::Enabled` every
`Camera3d` carries. `Linear` is what `None` was: no curve, dither and clamp
kept.

Which is the lesson from how this table actually shipped. For a long time it
rendered as a black screen with two faint gold rings floating in it, and
every explanation offered for that was about colour: the felt is too dark,
the textures are being tone mapped, the sRGB is being decoded twice. All of
them were wrong. **The own-board overlay was an opaque panel the width of the
canvas, and it defaulted to open** — `palette::PANEL` is `srgba(0.05, 0.06,
0.08, 0.88)`, so the entire table, its mats, its cards and every animation
on them were behind a sheet of 88% black from the first frame. What finally
found it was measuring instead of reasoning: a red clear colour renders at
`(234, 51, 35)` in a stock Bevy app and at `(62, 19, 21)` in ours, and a
clear colour never touches a material, a texture or a shader.

It was made opt-in, and has since been **removed altogether**. It drew the
local seat's battlefield a second time, flat, in the half of the screen the
camera already frames that board in — so every permanent had two places to
be, two hover states and two sets of glows to keep in step, and the panel
kept the one power nothing else on screen has: covering the game. What went
with it is the whole sliding layer (`OwnBoardOverlay`, its knob, the `X`
action and `Duel::overlay_open`/`overlay_t`); `hud/overlay.rs` keeps its name
and its job, which is the retained HUD tree — tabs, prompt slip, stack.
`input::camera_controls` no longer had anything to refuse to run under, and
has since been deleted outright — see "Inspecting the board"
above.

The felt was too dark as well, and that was real: it was authored at about a
quarter of the brightness it needed, and
`the_felt_is_dark_enough_to_read_cards_against` passed every run because it
only ever bounded the bright end. It bounds both now.
