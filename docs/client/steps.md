# Following the turn

[Documentation](../README.md) › [Client](../client.md)

**What this is.** Phases, steps and the pace of play. **Normative.** **For** players and table developers.

**In short.** Follow the highlighted step along a seat. The marks also show where you want to stop. Leave time to see the turn pass to the next player.

### The twelve tiles stand in five phases

A turn has five phases and they have three, none, five, none and two steps
(CR 500.1, and CR 501.1 / CR 506.1 / CR 512.1 for the three that have any).
Twelve tiles at one spacing says the opposite — twelve equal parts — and on a
duel's 1165-pixel shelf, where the tiles reach their cap long before the ends,
the leftover went into eleven equal gaps and the row read as twelve scattered
pills. `automation::RailPhase` is the grouping, and the row is drawn as five
groups: `Density::tile_gap` inside a phase, the wider `Density::phase_gap`
between, and the slack goes into the four phase gaps and never into the seven
tight ones.

Four things fell out of that and each is worth its own sentence.

**A main phase is `MAIN_SPAN` step-widths wide.** It has no steps at all — it
is a whole phase standing where a step stands, and it is where every land,
every sorcery and most of the spells of a turn happen. It is also the one
thing the grouping could not fix on its own: four of the five groups are runs
of two, three and five tiles, and the two main phases are groups of one, which
at a step's width read as exactly the stranded pills the grouping was meant to
end. Only the split form makes the claim — on the ladder the strip's length
*is* the thing being fitted, and two double-width tiles would push every rung
up by four or five tile widths.

**The tile width is a division, not a `flex_grow`.** Growth with a cap works
for twelve siblings in one row and stops working the moment they stand in
groups: flex hands each *group* its share, so a phase of one tile and a phase
of five end up with tiles of different widths and the short groups keep a
pocket of dead space once their tiles hit the cap. Twelve tiles that no longer
agree on their width is the one thing this form promised not to do, so
`Density::tile_width_on` divides once and `phase_gap_on` says where the
remainder went. `a_split_row_spans_its_shelf_and_keeps_its_two_gaps_apart`
checks both at every length the form is chosen at.

**The hinge closes the identity row.** It used to head the steps row, which is
where a hinge belongs on a bar written on one line; on two it made both rows
worse — the tiles began a turn-number's width in from the shelf's edge, and
the identity row ran out after the counts with four fifths of itself empty.
The turn number now sits at the far end of the row beneath the tiles, which
anchors that row at both ends and gives the twelve tiles the whole ledge —
and the four zone counts travel with it, so the row is a **nameplate at one
end and a tally at the other**: caret, colour, name and life on the left,
hand, library, graveyard, exile and the turn number on the right, with the
empty stretch in the middle where the eye passes over it. The strut that used
to sit in front of the hinge alone now sits in front of the first count.
The two rows are not aligned to one another's grid and must not be: the
tiles' widths follow the shelf while these cells are fixed by rule, and a
life total standing under "combat" reads as being *about* combat.

**The tiles follow the shelf, and the gap between phases has a floor.** A bar
is rebuilt when its *density* changes and re-placed every frame, which is
right for a box and was wrong for the one ink inside it whose width is not a
fixed number of pixels: the twelve tiles kept the width the mat's shelf
projected at the moment the tree was built, and a camera still easing towards its home —
every duel, for the first second of it — then left the box on the whole shelf
and the tiles a tenth short of it, with `SpaceBetween` quietly spending the
difference on the phase gaps. Photographed at 1728×1052: 66 px tiles and 45 px
phase gaps where the model says 72 and 24.5, on a shelf the bar had already
been told was 1127 long. Nothing looked broken — the bar still spanned its
ledge, in the wrong proportions — which is why it took a row profile through
the tiles to find. `hud::stretch_step_tiles` is the other half of
`place_seat_bars` and is guarded the same way, on the width already in the
node. The same photograph then showed the *far* seat, whose shorter shelf
(1069 against 1127) leaves four pixels over once its tiles reach their cap:
its phases stood ten pixels apart against three inside them, which is a
division a viewer has to look for. `PHASE_GAP` for the split form is five
times the tile gap now rather than three — a floor only this form reaches,
and one the near seat never notices, since its slack put it at 24.5 either
way.

## What a step shows

**A step tile is ink on the shelf, not a chip on it**, and the bar shipped
with that hierarchy upside down. A *skip* is what most steps are, and the
skip wore `DANGER`, so the alarm colour was painted on the ordinary case
while the deliberate one got a quiet parchment frame; every live tile was
framed and filled either way, which is twelve stadiums across a 1127 px
shelf. It also made the bar opaque, and the mat's shelf is crossed by things
the table draws — a combat line to the far seat, a card lifting under the
pointer, a permanent falling in from `ENTRANCE_RISE`. Twelve solid chips
floating over all of them is most of what "it floats over stuff" was.

So the rare state is the marked one:

- **The ground is the standing order.** A stop is `PARCHMENT` at 0.14 with
  its glyph at full ink (6.99:1 on that ground); a skip is ink at half alpha
  on bare cloth (3.75:1 over the measured shelf, which is above the 3:1 a
  graphical object needs and below what a paragraph wants — right for a label
  nobody is being asked to read). A *luminance* difference rather than a hue
  one, which is what a green felt makes of any attempt to say go/stop in
  colour.
- **A solid fill is "here, now"**, on the active seat's bar only, with
  `PARCHMENT_INK` on it — the same solid-warm-with-dark-ink the prompt slip's
  own button uses. The two-ring halo went with it: the rings existed because
  a shadow drawn through a ten-per-cent fill lit the whole tile, and a solid
  fill has no such problem. `HALO_OUT` stays as the offset of the *under-tick*
  that marks the game standing in a step that is not a control.
- **A frame is keyboard focus and nothing else**, so it appears exactly when
  a control is being operated.
- **A dead step** (untap, cleanup — `RailRow::grants_priority`, CR 502.4 and
  CR 514.3a) is the dimmest ink there is, keeps no ground at all and is
  `Pickable::IGNORE`. Its 4% ground was added when it was the only bare word
  on a row of chips; the whole row is bare words now.
- The tile's corner is 3 px rather than `btn_radius`'s 6: on a 16 px tile six
  is a stadium, and a stadium is the browser chip the row was being read as.

**Time as a fourth channel is dropped.** Position already carries it — the row
reads left to right at every seat, and the gold tile says where the game is,
so "behind" is "left of the gold one". Keeping it collided with the skip
alpha: a skipped step ahead and a stop behind would both have been half-lit.

`Feel` had to learn a second colour for this. It mixes towards white and
*keeps the alpha*, so a tile resting at `Color::NONE` was lifted to a
brighter nothing and never answered the pointer at all; `Feel::rising_to`
states the hot end, and what a skipped tile's hover shows is the ground a
click would give it.

The bar is its **own retained tree**, `SeatBarRoot`, a sibling of `HudRoot`
with its own `BarRevision`. `HudRevision` carries `hovered`, so the overlay
tree is rebuilt on every pointer move; a bar that rebuilt with it would be
rebuilt some hundreds of times a turn. `place_seat_bars` is guarded the same
way `apply_camera_rig` is — it stores the corner and tilt it last wrote and
skips the write when they have not changed, because a `Mut<Node>` marks the
node changed on any write and taffy would relay out every bar every frame
while the camera stood still.

Being a sibling root is also what makes its depth a `GlobalZIndex(-1)` rather
than a `ZIndex(0)`, and the distinction is not pedantry: **`ZIndex` orders a
node only among its own parent's children**, so a number on one tree's root
and a number on another's are never compared at all — two roots both at zero
are tied, and the tie is broken by whichever was rebuilt last. The bar carried
`ZIndex(0)` with a comment naming the overlay's own 1/2/3/10 as what stands
over it, and every one of those numbers is inside `HudRoot`, a different
stacking context. The zone dialog is what found it: the local seat's phase
tiles were being drawn straight through an opaque dialog.

**Both rows of standing orders are seen at once in the settings screen**, and
that is where they belong. A seat bar carries the twelve steps of a turn but
only the row that turn belongs to — an order about opponents' turns is
invisible on your own bar until an opponent is taking one — and a player
arranging stops wants the whole arrangement in front of them. `PhaseOrders` is
keyed by `RailSide` and not by seat, so one tile on one seat's bar sets an
order every other seat's bar then draws.

### The turn goes round at a pace a person can follow

For Two-Headed Giant the pace remembers the active partner with each
step. Both teammates' phase bars and roster chips light together. The
waiting marker still follows the one chair being asked. Both plates
show the team's life, and the seat detail identifies it as shared.
The local team's bars use the same phase stops. The casting preview,
automatic passes and camera treat either teammate's turn as their own.
The lower-numbered chair on each team declares attacks and blocks for
both players. Its detail card explains the role. The declaration drawer
names each creature's controller. Damage and lifelink estimates combine
both heads' contributions into one balance per team.

Ease the light between steps so you can follow the turn even when
automatic passes advance the engine several steps between frames.

- **The pace** (`client-core::phasepace`, `hud::StepPace`,
  `rail::pace_the_steps`): the bars draw the step the pace shows, not the
  view's. Every step a view stood in is shown for at least `STEP_HOLD`
  (0.6 s) before the next, so the light walks the row a step at a time; only
  steps a view stood in are shown, never one the game skipped (CR 508.8). It
  never stands in the way of an answer: when this seat is asked something,
  the steps still waiting run by at `CATCH_UP` (0.15 s) each, so the light
  reaches the step asked about instead of jumping there (in another seat's
  turn a seat is asked at most steps, and a jump each time was the cut this
  ends); with motion reduced it goes straight there. It never falls more
  than `MAX_BEHIND` (4) steps behind. A replay that goes back or
  jumps turns starts it over.
- **The light** (`rail::glow_the_steps`, `hud::StepLights`): kept by seat and
  step, off the tiles, it eases up on the step shown (`LIGHT_RATE` 3.5/s,
  nine tenths in 0.65 s) and down on the one left twice as fast, so the gold
  does not trail behind the step shown. It writes every part that
  wears it, a rebuilt tile on the frame it is first drawn: the gold under the
  glyph (`StepFill`, a child, because `Feel` owns the tile's own ground), the
  glyph's, label's and stop accent's ink towards the ink that reads on gold
  (`StepInk`), and the tile's glow and frame (`StepGlow`). So the gold passes
  from tile to tile instead of jumping. Only a step that grants priority is
  gilded, as before (CR 502.4, CR 514.3a). Every write is compared first;
  settled, it writes nothing (`the_gold_passes_from_the_step_left_to_the_step_shown`).
  Reduced motion cuts.
- **The wait** (the battlefield's highlight must not
  flicker while every seat passes; `client-core::phasepace::WaitPace`,
  `hud::WaitPace`, `rail::pace_the_wait`): where every seat passes, the seat
  the game waits on goes to the house and back within a few frames at every
  step, and to this seat for the frame its standing orders take to answer.
  The mats' brightness and teal, their glow, the dial's priority hand and
  the chips' and plates' teal line and breath (`players::show_the_tags`,
  `glow_the_players`) followed it and blinked at every pass. They now follow
  the settled seat (`rail::shown_awaiting`, `rail::shows_awaited`): a new seat is
  shown once the views have named it for `WAIT_SETTLE` (0.25 s), so a wait
  over before a person could see it is never drawn, and this seat's own
  question, still unanswered once the standing orders and the autopilot have
  run (`pace_the_wait` runs after `flush_outbox`, which takes the answered
  interaction away), is shown on its first frame. Several seats deciding
  their opening hands are shown as they stand. Reduced motion keeps the
  settling, which removes a flash rather than adding motion. A turn going
  backwards starts it over.
- **The mats' light** (`table::MatLight`, `sync_zones`): a mat's brightness
  (`zone_brightness`), the turn's light round its rim and the wait's teal,
  and the glow under it, ease toward the seat's mood at `MOOD_RATE` (5/s,
  nine tenths in half a second) instead of being written from it, so the
  waits that do settle fade rather than cut; a new mat is lit as its mood is.
  Both materials are compared before every write, and a settled mat writes
  nothing. Reduced motion cuts. Where the felt's lamp enters the rail
  (`FeltParams::source`, the active seat's shore) moves at the lamp's own
  `WASH_RATE` when the turn passes, instead of crossing the table in a frame.
