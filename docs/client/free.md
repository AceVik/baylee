# Moving a whole board

[Documentation](../README.md) › [Client](../client.md)

**What this is.** The Free arrangement. **Normative.** **For** players and layout developers.

**In short.** Move, turn or resize a board. Its mat, cards and controls travel together. Start from the ring so a first visit leaves every seat in a familiar place.

## The free table

The ninth arrangement, `Arrangement::Free` (*Frei*), last in the
enum, in `ALL` and in the menu (digit `9`), offered at every seat count on
every window but a phone's.

- **It starts as the ring.** `TableLayout::arranged` seats the ring for it,
  and `table::playing_layout` the live ring at play, so a first switch
  changes nothing on the table (`the_free_table_starts_as_the_ring`,
  `a_free_table_with_nothing_placed_is_the_ring`). What the player did to
  each board is a `layout::free::Placed` — moved by a share of the table's
  width and depth, turned, sized between `MIN_SCALE` (½) and `MAX_SCALE`
  (2) — laid over that ring by `free::lay` in `rebuild_board`, after the
  command strips are given back. A placement is a similarity about the
  board's footprint centre carried through the slot's own fields
  (`center`, `facing`, `scale`, `half_extent`), so the mat, the rows, the
  piles, the ledge with its plate and steps, a pile's fan and every card
  are one rigid piece (`a_placed_board_is_carried_rigidly`), and every
  reader that draws a seat where it **is** follows without knowing the free
  table exists: picking (the cards are meshes where the slot puts them),
  glides, combat, target and blocker lines (`an_attack_line_ends_on_the_moved_board`),
  plates and steps, pile counts, the hover preview's anchor, the dial, the
  sound's pan. The arm reads the roster and the device's settings, never a
  view (`arranged_reads_only_the_roster` holds the arm; the placements are
  this device's own numbers).
- **The camera frames the ring, not the boards** (`Duel::framed_layout`:
  the camera, the slab, a theme's dressing and the close-up's bounds). A
  board moved under the pointer moves on a table that holds still — a
  camera refitting every frame to the board in the hand would slide the
  table out from under it — and every board's footprint centre is kept on
  that ring's felt, at every read (`Placed::carry`) and as it is dragged,
  so every board is at least half on the table and on screen
  (`a_board_never_leaves_the_felt`). A board moved to the rim, or sized
  past it, may hang over the sky: the player's choice. The home shot is
  the ring's, so it stays where it is while boards move, and the first
  switch moves nothing on screen: the free table's pill is as narrow as the
  ring's and nothing stands beside it, so it keeps the ring's corner and the
  ring's home at every seat count (`the_free_table_s_home_is_the_ring_s`; the boards are not made smaller for a control).
  A visit a player asks for (a chip, `F`) is the pods' zoom
  (`zoom_visit`) onto the board as laid — upright, or across by the visit
  camera — read from `Duel::settled_layout`, the laid table, so
  every board keeps invariant 4's 40 px near; the follow switch does not
  visit here (`Inspection::overview`), so the table never turns by
  itself. The close-up (`inspect_table`) stays.

## Choosing and positioning a board

- **Arranging** is an explicit state (`Duel::free.arranging`), so editing
  never touches play. The menu's last row at a free table, *Bretter
  anordnen* (the four arrows, `ARRANGE_ROW`, after *remember*), or `M`
  (`Action::ArrangeBoards`, last in the enum, out of `Keymap::legacy()`),
  turns it on and off, and the pill stands in the candle's light while it
  is on. Nothing stands beside the pill: a button there pushed the table's
  home 60 px down wherever a seat reached it, or would have stood on a
  seat. `M` or the row with a board still in the hand ends the arranging
  and keeps that drag, as letting go would (`free::let_go`); `Esc` (its
  first rung) ends it and throws the drag away, the board back where it
  was; *Done* ends it too, and it ends by itself when the arrangement is
  no longer the free table or the game ends. While it is on:
  - every board on the felt wears a **frame** (`free::sync_the_frames`,
    `place_the_frames`, from the rig the seats' ink is placed from, written
    only where it changed): its footprint's outline, a square at each
    corner, and a round **knob** on a stalk 26 px off the edge toward the
    middle of the table. The board last taken is framed in the live gold,
    the others in the HUD's ivory, brightened under the pointer;
  - a press takes the highest board's knob (turn) or corner (size) within
    13 px, else the body of the highest board under the pointer, read on
    the plane that board lies at (`free::pick`, by geometry, never by an
    entity: `a_turned_and_sized_board_is_taken_where_it_is_drawn`). The
    body moves with the pointer; a corner sizes the board about its middle
    by the pointer's distance from it; the knob turns it by the pointer's
    bearing round it, and with `Shift` held the board's own facing lands
    on a 15° step (the four square turns are on it). A double click on a
    body puts that board back: a click (pressed and let go within 4 px,
    the board not carried) and a second press on the same body within
    0.4 s of its release, so a drag and a quick grab after it never are
    (`a_drag_and_a_quick_grab_after_it_keep_the_board`);
  - the bar over the hand, centred in the zone along the bottom the camera
    never frames the table into, so it covers no seat: *Brett zurücksetzen*
    (the board last taken), *Alle zurücksetzen*, *Fertig*, a reset with
    nothing to put back drawn quiet, and under them the line that says what
    each part does. The ledge's question above it stays;
  - the table's own presses — a card, a pile, the felt, a seat's plate or
    step — answer nothing (`input::pointer` asks `free::OverTheHud::on_the_table`),
    no card on the table opens its preview and no pile its fan
    (`while_arranging_the_table_s_presses_answer_nothing`); the HUD around
    the table plays on, because a clocked question can arrive mid-edit and
    its answers are on the shelf, and so do the keys (`Space` passes);
  - a press the HUD takes (any interface node but the seats' ink and the
    frames) is never a board's.
- **Overlap** is allowed. Where two boards meet, the one taken last lies
  `free::RAISE` (0.25) over the other, its mat and cards and piles with it
  (`table::placement`, `mats`; above a chosen card on a board twice the
  ring's size), so it is drawn on top and is the board the pointer takes.
  Playing, too: a card of the board underneath is drawn under the one on
  top, and a press, a hover or an aim there reaches neither it nor its
  preview (`free::covered`, from where picking met the card and the plane
  each higher board lies at: the mats take no press, so the cards' meshes
  are what picking finds); the card answers again where its board lies
  bare (`a_press_on_the_board_on_top_never_reaches_a_card_under_it`,
  `a_card_under_a_board_laid_over_it_opens_no_preview`). Boards kept
  apart lie on the felt exactly as the ring lays them
  (`boards_kept_apart_lie_on_the_felt_and_overlapping_ones_stack`). The
  order is each placement's `rank`. A seat's plate keeps clear of other
  seats' places as it always has (`attached::plate_on`); a board laid
  over another, where that leaves its plate no room, stands the plate over
  the other board's felt rather than hiding it (still clear of the HUD,
  the plates placed before it and every seat's steps; no other
  arrangement lets two boards meet). Where even that finds no room the
  plate stands down, and the seat's chip in the players' strip says the
  same and takes the same presses.
- **Kept per device** in `ClientSettings::table.free` (`free::FreeBoards`):
  by the number of seats (two to eight) and each seat's place counted from
  mine in turn order (`SeatSlot::ring_index`), so the next table of that
  size is laid the same way. Whole numbers (hundred-thousandths of the
  table, hundredths of a degree, thousandths of size), so the table
  settings stay `Copy` and `Eq`; written on the release of a hold and on a
  reset, never per frame; read leniently, entry by entry — a file from
  before it reads every board untouched and keeps the rest of the table's
  settings (`a_file_from_before_the_free_table_still_loads`). The
  per-count memory of the arrangement (`BySeats`) now starts at two seats.
- **Not on a phone**: the arrangement is refused there (*Not on a phone*)
  and the ring stands; a phone's two fingers already pinch the table's
  close-up. A tablet's touch does not drive the frames (the hands read the
  mouse); not built.
