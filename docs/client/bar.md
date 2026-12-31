# Reading the edge of a mat

[Documentation](../README.md) › [Client](../client.md)

**What this is.** The bar shared by identity, life and turn steps. **Normative.** **For** players and layout developers.

**In short.** Look along the mat for the name and the current step. Size that bar from its own projected edge so that it still fits when the mat turns.

## Every seat's bar

The plate and step track share the long edge of the mat.
`layout::POD_DEPTH` includes three scaled card rows with their air,
0.30 unit of combat clearance (`STAGE_STEP`) and a 1.00 unit band
(`tabletop::MAT_LEDGE`). Reserve the band before sizing the rows so a
card cannot cover its seat’s labels. Two compile-time assertions fence it: wider than four rims (or the
bar is written on its own border) and narrower than three quarters of a card
(or it is a fourth row). It is veiled at `MAT_LEDGE_VALUE = 0.0060`, one shade
*below* the quietest lane, so the ink on it is the brightest thing on a seat's
ground; its own boundary is a seam 1.5 times a lane seam, because that is
where a seat's ground stops being a place cards stand and becomes a shelf they
are described on. Measured through the local mat on a running client: rim
(164, 145, 110) → ledge (26, 55, 39) → ledge seam (64, 78, 70) → creature lane
(34, 58, 44). The composited contrast is 8.7:1 for the parchment ink and 4.5:1
for its glyph edges — WCAG's 7.0 for text and 3.0 for graphical objects, and
`the_ledge_is_dark_enough_to_read_ink_against` bounds it against a *measured*
felt of (21, 63, 40) rather than against the linear `FELT_*` constant, because
the shader's lamp and the sky's tint are multiplies `tabletop` cannot see.

**Which of the two long edges is one question with one answer.**

`layout::LEDGE_IS_OUTER` is `false`, at every seat: a seat's ink sits on the
edge of its own battlefield nearest the middle of the table — the edge *that
seat* reads as above its board. On this screen that means the local bar is at
the top of the local mat and an opponent's is at the **bottom** of theirs,
below their creatures, and the two face each other across the hearth.

Keep that edge clear of cards so the labels stay close to the creatures
they describe. Leave the gap between the mats for the dial.

`every_bar_is_written_between_its_own_board_and_the_hearth` measures it rather
than restating it: at every seat of every ring from two to eight the shelf is
forward of all three lane centres, and in a duel the two shelves are between
the two boards instead of outside them.
`no_card_reaches_the_band_its_seat_writes_on` is the other half and the one
that could quietly go wrong — the band takes `MAT_LEDGE` out of the mat's
depth and `lane_center` has to spend it at the *same* end, which it did not
have to while the ink was floating past the rim rather than standing on it.

**The lanes keep their order; only where they start follows the shelf.** The
three run from the centre-facing edge outwards at every seat — creatures
nearest the middle of the table, lands at the back — because that is where
the cards stand and a card does not turn round because the ink did. So
`MatParams::ledge_outer` is a flag rather than a flipped `uv.y`: flipping the
uv would move the lane veils with the shelf and put the brightest of the
three behind the lands. What the flag *does* change is `lane_center`'s
`front`: a shelf on the centre-facing edge starts the lanes a `MAT_LEDGE`
past it, and one on the near edge starts them at the edge itself and gives
the near strip up instead. Either way a lane is exactly as tall as it was
before the bar existed, and no card is drawn where the ink is. The flag now
has one value at every seat and the shader keeps both arms, because the band
is a real thing whose end the model chooses; what has gone is the choosing.
`seat_mat` takes the same flag and
`a_flipped_shelf_takes_the_other_end_and_leaves_the_lanes_alone` reads both
mats — it has to read the shelf's *fence* rather than its veil, because a
`Texture` is eight bits a channel and the shelf's 0.0060 and the quietest
lane's 0.0080 are the same 2/255.

## Fitting the projected bar

Read [the plate and its controls](players.md) on the seat’s own left.
The step tiles sit on its right. At the opposite seat these ends look
reversed to you. Only the ink turns upright. The dial in the middle carries
the turn number. On a phone the compact phase row sits below the table.

### Where a bar is measured from

Use the drawn mat. `MAT_DRAWN_DEPTH` includes `MAT_MARGIN` on both ends.
`LEDGE_FRAC`, `COMBAT_FRAC`, three times `LANE_FRAC` and `MARGIN_FRAC` together make one.
`ledge_corners` includes the near border in the depth of the band
(`MAT_MARGIN + MAT_LEDGE`). Leaving it out shifts the ink into a lane.
Check the seams on the texture with
`the_mat_fences_its_bands_where_the_layout_put_them`.

Measure along the projected band’s own axis. At a side seat a bounding
box can give the depth in place of the length. The
[attached panels](../../crates/baylee-client-table/src/hud/seatbar/attached.rs)
use the midpoints of opposite sides. `pose_on` takes the smallest of
one, the width divided by 298 + 520 + 3 × 32, and 85% of the depth
divided by 60. Clamp the scale at zero. This leaves both ends room.

| Piece at scale one | Logical pixels and colour |
| --- | --- |
| Identity | 298 × 57. Padding 4 across and 8 vertically. Lines 22 and 17, gap 2. A 3 px spine. The ground is sRGBA (0.075, 0.115, 0.165, 0.90), the rim the player chip’s colour. |
| Phases | 520 × 60. Keep the end flush at the right corner. Both pieces stand 1 px from the battlefield (`BAND_AIR`). |
| Emblems | Centre the strip between the ends. One uses the plate width. Several use 188 px slots with 6 px gaps. Stack identical emblems with a count. |

Allow for the decision clock when placing the plate. Apply the text
step, then cap the plate to the length left after the phases and 1 px
of air. The compact row frees that phase width, centres the plate and
starts from at least half scale before the cap. A free table with
overlapping boards may relax the check against the other board. Still
keep clear of controls, previously placed plates and every step track.

### What fits on a small mat

The [seat bar](../../crates/baylee-client-table/src/hud/seatbar.rs)
measures each seat independently. Below 96 px along or 3 px deep it asks
for Mark. Below 460 along or 32 deep, or when the density calculation
alone returned Mark, it asks for Pip. Otherwise it keeps the calculated
density. Pip selects compact details. Only Mark draws the tiny overview,
and Emperor keeps the attached panels even there.

The [density model](../../crates/baylee-client-core/src/seatbar.rs)
tries Split when two rows fit. It gives the name and life 220 px with
6 px padding, 16 and 28 px rows and a 10 px gap to the other column.
Otherwise try Full, Compact, Pip and Mark in that order. Compact and
smaller allow a quarter overhang. Keep the caret, seat colour and twelve
steps even in Mark. Pip keeps name, life and hand too. The larger forms
also budget for library, graveyard, exile and the hinge.

| Density | Tile width × height, tile gap, phase gap in px |
| --- | --- |
| Split | 40 × 20, 3, 15. A stretched tile can reach 90 px. |
| Full | 40 × 24, 3, 9 |
| Compact | 30 × 24, 3, 9 |
| Pip | 11 × 12, 3, 9 |
| Mark | 8 × 10, 2, 6 |

## The bar's hinge says which turn and what the game is

For the ordinary table read the turn in the [dial](hand.md#the-turn-dial)
and the game’s day or night in the [sky](sky.md). The hinge belongs to
the density model. The tiny Mark row has no hinge.

Where the model includes a hinge, it budgets 36 px, or 52 with a
designation. On the active seat, `hinge` puts the sun in `PARCHMENT`
or the moon in `INK` beside the number. Reserve `ACTIVE` for the step.
Untap uses a rotate-back arrow so that its mark cannot be mistaken for
day. Other seats get a 1 px brass tick at half opacity, 55% of the cell
height. See [the earlier measurements](../history/2026-12-31-table.md).
