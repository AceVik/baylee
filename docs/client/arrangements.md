# Choosing a table layout

[Documentation](../README.md) › [Client](../client.md)

**What this is.** The arrangements menu and its views. **Normative.** **For** players and layout developers.

**In short.** Choose a layout from the corner of the table. You can follow a player or look at several boards together. A change of viewpoint cannot change who is playing.

## The arrangements (DESIGN-v8)

Offer each supported arrangement so the player can choose which boards
to see together. An arrangement consists of a layout in
`TableLayout::arranged(seats, aspect, Arrangement, interest)` plus a camera
pose (`CameraRig::home_shot` / `visit` match on `Shot::arrangement`); nothing
else in the client knows what one is. It reads the roster (`&[Seat]`) and
nothing else (`layout::tests::arrangements::arranged_reads_only_the_roster`).

- **Two kinds.** A *camera* arrangement (`Arrangement::moves_cards` false:
  the ring and its kin) answers the seat of interest — `Duel::visiting`, set
  by a strip chip, `F`/`⇧F`, `H` — by moving the camera. A *layout* one
  re-solves the slots round it: cards glide, the camera stays home.
  `arrangement::lay_the_interest` seats the table again whenever `visiting`
  differs from `Duel::interest_laid` (what `rebuild_board` last solved
  round), so every writer of the interest is covered; `Duel::camera_visit` is
  what the camera and its orbit read.
- **A duel is a duel**: at two seats every arrangement is `seated`'s duel
  (`every_arrangement_at_two_seats_is_the_duel`). The one exception is the
  free table (`free.md` §"The free table"), which starts from that same duel
  and is offered beside the ring at two seats too; so the switcher stands at a
  duel off a phone, with those two rows live and every other row saying
  *Not in a duel* (`ArrangementFrame::switchable`: wherever more than one
  arrangement is offered).
- **Which one is in effect** (`arrangement::in_effect`): this game's switch
  (`Duel::arrangement_game`), else the device's memory for the seat count
  (`TableView::arrangement_by_seats`, 2–8), else its default
  (`TableView::arrangement`); refused to the ring where it is not offered at
  this seat count and window (`Arrangement::offered(seats, TableFrame)`, every
  refusal a sentence), the Turntable with rows resolved once per table and
  latched (`Duel::arrangement_latch`). An arrangement name a newer build
  wrote reads as the ring, never refusing the settings file.
- **The switcher**: a pill at `(EDGE, EDGE)`, `CORNER_BUTTON` tall, in the
  top-left corner (`arrangement::sync_switcher`, `G_SWITCHER` 800, under the
  report button): the arrangement's pictogram, the name on a wide window, a
  caret. A pictogram is the table from above at four seats
  (`arrangement::mats`, drawn by `pictogram`): a hairline for the table's
  edge, a rectangle per board where the arrangement puts it and as large as
  it makes it, mine in the gold of what is live and at the near edge. It
  replaced an icon in a ring (a magnifier, an eye), which named an
  arrangement and showed nothing of what choosing it does;
  `every_arrangement_wears_its_own_picture_of_the_table` holds each to one
  board of mine, no board on another and no two arrangements alike. The
  pill's ground is the dialog's, opaque: it was at .88, and the pill stands
  in the table's cut corner over the sky, where the linear blend let enough
  cloud through to grey the plate and bring its quiet ink to 1.8 : 1 (the
  Focus ring's peeks stand over the same sky and are opaque for the same
  reason). Pill and menu hang from the top edge, so their shadow falls
  *down* onto the table (`hanging_shadow`), the one exception to
  `hud::upward_shadow`. Its width is set to `pill_width`, and
  `camera_tests::the_arrangement_pill_lies_on_no_seat_s_place` holds every
  built arrangement's home seats clear of it at 2–8 seats in seven windows.
  Below a wide window the pill shows the pictogram alone: at 800 × 600 the
  ring's left flank reaches where a named pill would stand. A phone draws no
  pill; the game menu's row *Anordnung › …* (on every frame) opens the same
  menu as a sheet over the window. The menu: one row per arrangement
  (pictogram, name, what it does, a greyed row's reason or the
  *experimentell* tag, its digit), then *remember for N seats* (ticked: the
  per-count memory; unticked: this game only). A veil behind it shuts it on
  a press elsewhere. Off a phone it grows out of the pill's corner on the
  HUD's one curve (`pop_the_menu`: `motion::opening` over `ZOOM_IN`, the
  top-left corner held by `motion::from_top_left`). The menu is redrawn
  whole when an arrow key moves its focus, so the arrival belongs to the
  opening and not to the panel: a panel redrawn mid-way carries on, nothing
  is written once it has arrived, and `reduce_motion` arrives at once
  (`the_menu_arrives_from_its_corner_and_then_rests`).
  *experimentell* (`Arrangement::experimental`, WA10) stays on the arc rail
  alone, whose own promise did not hold; every other built arrangement keeps
  invariant 4 wherever it is offered.
- **Keys** (`docs/keyboard-map.md`): `P` opens the menu, which then holds the
  keyboard (`↑↓`/`W S`, `Enter`/`Space`, `1`–`9`, `Esc`); `⇧P` takes the next
  offered arrangement and flashes the pill's name for 1.2 s. Both are out of
  `Keymap::legacy()`.
- **Settings › Graphics** (device): *Tischanordnung* (the default, one button
  per arrangement, those not built yet dead with the package that brings
  them), *Tisch folgt dem Zug* (on), *Dem gesteuerten
  Spieler folgen* (on; [controlling a turn](control.md)) and *Je Sitzzahl* (a
  stepper per seat count through *Default* and the built arrangements).

## Where the other boards face

- **A board squared to my chair** (*a non-teammate's
  board is rendered rotated 180° — exactly as the opponent's board is drawn
  in the 1v1 duel*): wherever an arrangement turns a board square to me
  instead of to the table's middle (the upright ring, and the Turntable's
  side mats and the pods to come), a teammate's is drawn as mine
  (`facing = 0`) and every other seat's as the duel's opponent half
  (`facing = π`: its creature row toward the middle and me, its cards
  facing their owner) — `layout::arrangement::facing_for`, from the roster's
  teams only. The ring and the arc already turn every board to the middle,
  the duel's own rule, and their across seat is the duel opponent exactly;
  their flanks stay turned along the ring (reading the rule as a 180° turn
  of a flank would be the upright ring again).
  `an_opponent_s_square_board_is_the_duel_opponent_s_and_a_teammate_s_is_mine`.
- **Upright ring** (WA2, `layout/arrangement/upright.rs`): `seated`'s places,
  every board square to my chair (`facing_for`), then each axis of the ring scaled on its own to the
  shape the camera frames closest while no two upright places meet (a pile
  strip apart). The design asked only for growth; measured, a flank pod stood
  upright is a duel's board across the ring, so at four seats the flanks come
  *in* (×0.79 × 1.30) and at three, where the round ring's two opponents
  meet upright, it grows (×1.42 × 1.29). A visit is a zoom (`zoom_visit`):
  yaw 0, the pod and its air at the duel's lean. Its seats reach the pill's
  corner at three seats, so its home and visit keep below `TOP_CLEAR`
  (`Canvas::below_the_pill`).
- **Spotlight** (WA3, `layout/arrangement/pair.rs`): my side and the seat of
  interest's side seated exactly as a duel of the two (`seated` of the pair),
  at home the side across the ring; every other seat `parked` — at its ring
  place, or further out on the same bearing where that is inside the pair's
  reach, so the dial's jewel keeps pointing the ring's way and a switch to
  the ring finds its cards home. Every reader that draws a seat asks
  `TableLayout::shown`/`on_felt` (mats, bars, row bars, combat lines, the
  light's source); `placements` hides a parked seat's cards, and `glide` puts
  any hidden card straight on its mark (a scrolled row's too: a glide nobody
  sees is a transform written for nothing). The camera shoots a pair as the
  duel it is (`on_felt().count() == 2`). The strip's chips are the roster;
  a chip, `F`, `H` bring a seat across through `lay_the_interest`. My
  blockers question in a layout arrangement brings the attacker across
  rather than home, so what attacks me is on the felt.
- **Turntable** (WA4, `layout/arrangement/turntable.rs`): the pair, and
  every other seat a **side mat** on a flank, squared to my chair
  (`facing_for`) and drawn at `side_scale` (0.55 at three and four seats,
  0.40 at five and six, 0.33 at seven and eight); the sides between mine
  and the one across, clockwise, on the left from the bottom up, the rest
  on the right from the top down, a column too tall standing up from just
  behind my seat (`the_turntable_seats_the_pair_and_stands_the_rest_on_the_flanks`).
  A duel's boards stretch to the canvas's width, so the pair is seated at
  the widest aspect that leaves pair and flanks no wider than the canvas
  (bisected): narrowed, it keeps the duel's depth and with it the duel's
  card size; its rows fan sooner. **`SeatSlot::scale`**: `half_extent` is
  the drawn footprint; `reach()` is the pod in its own units, every
  geometry method (`lane_center`, `pile_center`, `ledge_corners`,
  `lane_height`, `footprint`, `fan_pose`) answers drawn (the homothety about
  the centre, `a_scaled_pod_is_the_duel_pod_drawn_smaller`), `Lane::pack`
  packs in the pod's own units and `placements` draws the offsets at the
  scale; `card_transform`, `lying_flat` and `seat_frame` carry it, so cards,
  plates, badges and shells (children), mats, glows and piles are the
  duel's drawn smaller (`a_side_mat_draws_its_cards_and_ground_at_its_scale`),
  and a mat brought across glides there growing (`same_ground` compares
  `reach`). The change of interest is two slides, no tear
  (`Arrangement::tears`: Spotlight and the Focus ring only;
  `a_turntable_change_slides_to_the_instant_layout_without_a_tear`). On a
  phone it resolves to the Spotlight (its side mats fold into the strip's
  chips). Offered at three and four seats, and at five and six on a Vast
  window: measured (`every_board_is_on_screen_or_one_interest_away`, which
  asks only where an arrangement is offered), at five and six a 1708 window
  holds the across card at 40 px and an 1180 one does not, and seven and
  eight hold it nowhere. Measured at 1708 × 1028 (creature card, projected,
  home/as interest): four seats, mine 47, across 43, side mats 25 (44 once
  across); three seats, across 44, the side mat 26.
- **Turntable+** (`TurntableRows`, shown as "Turntable+" / "Drehteller+", WA5): a rule, not a geometry
  (`Arrangement::resolve`): Turntable up to four seats on a window that is
  not a phone's, Spotlight from five or on a phone, latched per table; the
  menu row says what it resolved to.

## Several opponents in view

- **Pods** (WA6, `layout/arrangement/pods.rs`, a camera arrangement): my
  pod near and every other seat an upright pod (`facing_for`) in a grid
  above — one row up to three others, two from four, turn order from the
  front row's left, a back row of the same odd count standing a quarter
  cell aside so no two jewels share a bearing — with the dial in the gap
  between my pod and the grid (`DIAL_GAP`), at the table's middle. The
  boards are cut at the widest aspect whose grid is no wider than the
  canvas (bisected, as the Turntable's pair): cut at the canvas's own, three
  duel-wide boards abreast drew a card 16 px at four seats on a laptop.
  Home (`CameraRig::pods_home`) is nearly straight down, `PODS_LEAN` 0.05,
  below the pill; a visit is the upright ring's zoom. Not on a phone; on a
  compact window up to three seats, a narrow one up to five
  (`the_pods_stand_in_a_grid_above_me`). Measured at 1708 × 1028 (creature
  card, projected, home/visited): 3 seats 45/89, 4 seats 31/89, 6 seats
  30/89, 8 seats 23/89.
- **Arc rail** (WA7, `layout/arrangement/arc.rs`, a camera arrangement): my
  side as the duel's, every other seat on one arc above it in turn order
  left to right, each board facing the arc's middle (the one straight
  across turned as the duel's across board); the circle is sized so
  neighbours stand a board and a gutter apart, a long arc flattened until
  its ends stay above my board. The boards are cut at the widest aspect
  whose window of `IN_VIEW` (three) boards is no wider than the canvas.
  Home (`CameraRig::rail_shot`) is the window round the arc's middle and
  my board, yaw 0, at a wide duel's lean; a visit slides the rail to the
  board it centres and frames that board alone (`rail_window(.., 1.0)`):
  three abreast hold a card 27 px at 1708, the one visited 77 — the design's
  "≤ 3 pods at scale 1 with cards ≥ 45 px" does not hold, a duel's board
  being the canvas's width. `F`/`Shift+F` walk the stops in ring order, `H`
  is stop 0. Not built: the overflow chip — every seat already has its chip
  in the strip, and the strip is how a seat off the rail is reached
  (`the_arc_rail_stands_the_others_on_one_arc`). Measured at 1180: 19 px at
  home, 54 visited.
- **Focus ring** (WA8, `hud/peeks.rs`): the Spotlight's pair, and every
  parked seat a **peek** in a column at the arena's left or right edge
  (`layout::peeks`, the Turntable's flank rule: left bottom-up, right
  top-down), 104 px wide (84 on a narrow window), between `TOP_CLEAR` and
  the hand zone. A peek is the strip's chip stood upright — the name in the
  seat's colour, its life, its hand, a sun on the active seat and an
  hourglass (and an accent edge) on the awaited one — and is a
  `PlayerTab`, so a press goes the strip's one road (a target or a
  defender while a question can point at a player, else the seat comes
  across, tearing as the Spotlight does). The camera frames the table
  between the columns (`Canvas::for_table`, `Canvas.left`/`right`, `fit`
  takes both edges): the one declared exception to invariant 5, its width
  the window's alone (`the_focus_ring_peeks_beside_the_pair_and_frames_the_table_between`,
  `the_focus_ring_peeks_at_every_parked_seat_on_its_side`). The columns cost
  the across card 1 px at 1708 (45 → 44, 2 %). Rebuilt only when what they
  say changes (`PeeksRevision`). Not on a phone or a compact window.
- **Peek chips** (WA9, `client-core::peekchips`): under its counts a peek
  shows its parked board as chips — while a question is open its legal
  targets first (outlined in the accent, never folded away), then its
  planeswalkers (`PW n`: a defender each), then its creatures as
  power/toughness (`·d` for damage, dimmed tapped), a pile as one chip with
  its count (`×30`); two chips, the rest as `+n`, its lands as `n` and the
  icon face's mountain-sun; a face-down chip names nothing. Read off the
  board model, so hidden information stays unrepresentable
  (`a_parked_board_reads_as_chips`, `a_peek_shows_its_parked_board_as_chips`).
  A chip is a `PeekChip`: a press answers with its permanent as a press on
  the card would (`input::pointing` → `activate`). Not built: the
  Spotlight's rows — the side column is
  not reserved (decided), so the Spotlight reads its parked seats from the
  strip and the Focus ring is the arrangement with chips.

## Changing the view during play

- **The tear** (on Spotlight and the Focus ring;
  `Arrangement::tears`): a change of seat of interest tears the table along
  a jagged, seeded line; the far piece sinks into a void under the table
  and only then the new seat's piece rises out of it in the same place and
  docks with a weld. `layout::transition::Tear` plans it as keyframes — my
  piece, the leaving far piece and the arriving one, each with a pose per
  stage: split to 0.18 s (the pieces part), the leaving piece back
  into its place and down `DEEP` under the void (gone at 0.40), the
  arriving one shown only then, rising from under the void turned by
  `TURN` (0.08 rad) and straight once `CLEAR` of my piece's underside
  (0.50), a little past the table's height (`LIFT` 0.4, to 0.64), down
  level (0.74), then my piece closes on it (0.88), settle to 1.06 — and
  `Tear::staged` is the layout the cards glide to, each seat's slot carried
  rigidly by its piece (an arriving seat rides its piece parked, not drawn,
  until the piece is, so its cards are already there); from the settle on
  it is the instant layout exactly
  (`the_tear_runs_its_four_phases_in_order_and_ends_on_the_instant_layout`).
  `the_pieces_never_meet` follows all three pieces as `glide` follows them,
  at three to eight seats: the leaving and the arriving piece are never both
  drawn over a common point of the table, no two drawn pieces' volumes meet, mine
  included, every drawn piece stays on the table's footprint and a margin,
  and the floating dial stays over every piece (red on a straight swap, on
  a piece turned into mine at the table's height, and on the first
  `LIFT`, which passed through the dial — each injected).

  In the client (`arrangement::lay_the_interest` / `run_the_tear`,
  `table::pieces`), the slab stands down for the tear's second and the
  tear's parts stand in, each drawn by `felt.wesl` with a copy of the
  slab's material, `rift.w` saying what it is (1 a piece, 2 the void, 3 the
  dial): the pieces are **real geometry** cut on the CPU along the line
  (`pieces::geometry::piece_mesh`: the top in strips from the rim to the
  line, the rim's wall, the cut face, my piece's seam), so their edges are
  triangle edges multisampling smooths — the first pieces discarded the
  far side of the line in the shader and were drawn in stair steps. Both
  are cut from one list of samples (`the_two_pieces_meet_on_one_line`,
  `the_two_tops_are_the_whole_table`, every face wound toward where it is
  seen from: `every_face_of_a_piece_faces_where_it_is_seen_from`). The
  line (`transition::tear_line`, its WGSL twin only reads where the cut
  meets the veins) is four octaves of a fracture — slow chunks, a middle
  swing, ridged creases at uneven spacing, a grain
  (`the_tear_line_is_jagged_and_never_a_comb`, red on the first, a triangle
  wave). **The cut face** is a solid wall: the glass layer on top with a
  bright edge, the dark body with the veins carried on into it as streaks;
  **the spill** (`rift.x`, `transition::spill`): one ribbon to a cell of
  0.7 along the cut where a vein is cut there, one colour from top to tip,
  thinning as a falling stream does (width over the root of the fall), the
  flow's phase going as the root of the fall (gravity), beads at the tip;
  lava white-hot to a dark glow, water dim with a bright rim; drawn back as
  the pieces dock. **The void** (`void_mesh`) floors the gap and the far
  half: dark, a slow mist, the spill's ember glow under the cut — the hole
  reads as a hole. **The dial** is lifted whole off the tear
  (`dial_mesh`, `transition::dial_lift`, level at 0.9 over the table,
  set down as the new piece comes down); the pieces draw its
  empty bed. **The seam** is a strip on my piece over exactly the line
  (`SEAM_HALF` 0.05 each side), emitted, white-hot at contact through orange
  and dark red to nothing (`rift.z`, `transition::seam(weld(t))`), and
  discarded once cold. The camera holds its view throughout. Each half
  slides once to open the seam and the near half slides back to close it.
  At the end, the parts stand exactly where
  the slab does and are despawned; the slab's own `rift` is never written,
  so a table not tearing pays one uniform compare. A zone part's place is
  kept in its seat's own frame (`table::Seated`) and every move targets
  that place in the seat's frame as it then stands (carrying the last
  target compounded: a mat ended a slow tear turned 20° off its place). The
  camera and the slab's cut follow `Duel::settled_layout` (the tear's end),
  the seat bars stand down for the second, and a press on a moving board or
  a card key waits until it docks. Reduced motion: the cut. Not built: the
  optional low "clunk" cue. Measured at six seats, 1708 × 1028, focused:
  frame p95 17.9 ms at rest, 18.5 ms over five tears in six seconds (60 fps
  held; the worst frame, 48 ms, is a tear's first, which cuts its meshes).
  Frames at 1/20 speed and the GIF: `.claude/ux-table/after/v8/spotlight-transition/`.
- **Tisch folgt dem Zug** (`tableview::follow`, `Duel::follow_the_turn`):
  **on** by default (a settings file without the field reads as on). The ring, upright ring and
  pods hold the overview as the active seat changes. A manual visit still
  frames the selected seat. The arc rail can bring an offscreen board into
  view and layout arrangements move the seats. Follow applies once the turn has lasted
  `FOLLOW_DWELL` (1 s; a new turn restarts the wait for its seat, so the
  house's blink-fast turns are skipped. ticked by
  `arrangement::follow_after_the_dwell`), held while a decision of mine is
  open (a bare priority grant on an empty stack is none: at a networked table
  every other seat's turn awaits me with one) or the pointer rests on a card
  of the seat shown now, never on my turn, which comes home at once; while the moved table settles a `Space` is dropped
  (`Duel::follow_settling`, cleared by `settle_the_follow` at the latest after two
  seconds, and sooner once `glide`, which leaves a flyer's endless drift out, and
  the camera are still). A seat chosen by hand holds until the next turn.
  The switch stands in Settings › Graphics and in the game menu too (`menu::switches::FollowSwitch`, "Table
  follows the turn: on/off"), so it is turned off at the table where the
  swing is seen. It is the swing to *another* seat's turn: coming home on
  my own turn and on my attackers or blockers question
  (`tableview::comes_home`) has no switch, because what those show is my
  own board, which the question is about.
- **Invariant 4** (`table::arrangement_tests`): every board whole on screen at
  home or as the seat of interest, and every other seat's creature card at
  least 36 px at home or 40 near (Wide, Vast, Narrow), or as large as a duel
  draws its across card on that window where even that is smaller (32 px at
  1180 × 816, 24 at 960 × 696). My own board and the ring's v7 numbers are
  recorded, not held (`print_the_arrangements`).

## Keeping the hand in reach

- **The hand as a drawer on a phone** (phone layout;
  `client-core::handdrawer`, `hud/hand_drawer.rs`): on a phone held
  sideways the hand zone took 202 of 386 px. Since 0.6.0 it is never quite
  shut: it **peeks**, about 45 points of its cards over the window's edge,
  and those that can be played now a little higher. The actions bar
  and every panel of the HUD's standing on the zone's top
  (`hand_drawer::rides`, read off the node) stand as much lower, and the
  table's canvas reaches down to the bar (`Canvas::with_drawer` against
  `Duel::hand_drawn_open`, through `track_canvas` and `frame_table`, so the
  table re-frames by itself). While the table is prepared under its cover
  the hand is open, or the entrance waits on cards it never draws (measured:
  the table stood in `Opening` for good). A tap or a swipe up on the peeking
  hand, the arrow beside it, or `I` (`Action::HandDrawer`, out of
  `Keymap::legacy()`) opens it; a swipe down, the arrow, a card played or a
  payment begun lets it sink. What the bar, the players and the doors look
  like there is in `docs/mobile/touch.md` §"The table on a phone". It
  opens by itself for a question **answered from the hand** — the opening
  hand (keep, mulligan, the cards to bottom), a discard, a choice of cards
  any of which is in the hand — and goes back to what the player had once
  the question is answered; a tap while one holds it open asks it shut for
  afterwards. **Not** for a priority with something castable (decided): that
  is nearly every priority of one's own main phase, and a drawer that opened
  on each would never be shut — the cards that stand higher say it
  (`the_drawer_opens_for_the_hand_s_questions_and_remembers_the_player_s_choice`).
  The slide is the client's own path: a fraction eased over `SLIDE_SECS`
  (0.28 s) written to the nodes' `UiTransform` only while it moves; reduced
  motion is the cut; off a phone nothing is written
  (`the_hand_slides_down_on_a_phone_and_up_on_its_key`). Hidden information
  is untouched: the drawer moves the hand's nodes, never what they show.
  Measured at 844 × 390 (creature card, projected, home/visited, drawer
  shut against open): a duel 16/21 against 9/19, the ring at four seats
  21/21 against 18/19, the Spotlight's across 15 against 9, the arc rail's
  visit 39 against 22 — the visited board's 40 px is not reached by the
  ring's visit (21), only by the rail's (39) nearly; recorded, not held.
- **`/state.arrangement`**: `current`, `chosen`, `game`, `default`,
  `by_seats`, `offered`, `reason`, `follow`, `interest`, `moves_cards`,
  `seats`, `frame`, `moving` (cards gliding or the camera orbiting),
  `cards_moving`, `settled_frames` (`table::GlideReport`), `menu`,
  `remember`, `flash`, the `pill` and `panel` rectangles, `parked`, and
  `free` (`free.md` §"The free table": `arranging`, `chosen`, `holding`,
  `seats`, every placement in its whole units, each seat's raise, and while
  arranging each board's `frames` — four corners, knob and middle in
  logical pixels, where a harness takes it).
