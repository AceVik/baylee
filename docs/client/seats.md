# Where everyone sits

[Documentation](../README.md) › [Client](../client.md)

**What this is.** Seat order, scale and space for the dial. **Normative.** **For** players and layout developers.

**In short.** Start at the near edge and follow the turn order. Keep the team together when fitting a ring to a wide screen.

## Eight seats

- The plate and twelve phase steps turn with the inner rim of each seat's
  battlefield (`hud/seatbar/attached.rs`). The far plate mirrors the near
  one. Floating mana faces the mat in a separate strip, so its appearance
  leaves the plate in place. The clock and life effects follow the plate
  when the camera moves. Dragging the stack leaves every plate in place
  (`a_plate_stands_where_it_stands_whatever_the_stack_does`).
- Short projected ledges use a single line with a portrait, a larger name
  and life total. The seat details and phase controls remain available.
  `Shelf::presentation` reserves the old `Mark` fallback for ledges shorter
  than 96 or shallower than 3 logical pixels. The projection still uses the
  underlying shelf geometry to reserve the card lanes. The retained plate
  updates its life, mana and hint in place between draws.
- Seats sit on a ring, local seat at the near edge, opponents clockwise **in
  turn order** — the player on your left acts after you. Allies share a side
  and face the same way; everybody else has a side to themselves.
- The ring is shaped to the canvas, so a wide screen is actually used — except
  where that would seat a **free-for-all** as something it is not. Three seats
  each playing for themselves sit on a circle at 0°, 120° and 240°, because on
  a canvas-shaped ellipse they come out side by side across the top, which is
  the silhouette a 2v1 draws. It is offered to three seats with no allies
  and taken only when the camera can afford it (`layout::ROUND_COST`); four
  seats and up keep the canvas shape (a five-seat circle puts a seat at 72°,
  neither a flank nor across the table), and so does a canvas narrower than about
  4:5 — a phone held upright would pay more than twice the reach for a circle,
  so three seats there go on sitting where they fit. The desktop canvas only
  started affording it when the tab strip and the phase rail came off the top
  of the window: at an aspect of 2.25 the three-seat ring was an ellipse of
  12.95 × 4.99 and the circle was refused, at 1.97 it is 8.28 × 8.28 and costs
  9.3% of reach. That is why three is the one seat count whose boards got
  *smaller* when the window got taller, 34.9 → 32.0 pixels a table unit, and
  it is the circle being bought rather than anything going wrong.
- Every seat plays on a board of the same width, and focusing an opponent
  widens that one at the other opponents' expense, never at yours. From three
  seats up that width is **a duel's** on the same window
  (`layout::standard_board`). The camera pulls back so the full table fits. On a 1728×1052 window a seat is 27.4 wide at every seat count, and
  the camera stands 44.7 units off for a duel, 95 for four seats and 186 for
  eight, where it stood 59 and 81 when a ring seat was twelve units at most. The
  players' strip ([the players’ strip](players.md)) is how a
  player gets close to one of them.

## Making room for the dial

- **The table packs** (*"use the table space better"*).
  Duel-wide boards on an ellipse leave its four corners and its flat runs
  bare — eight seats on a laptop stood 5–8.5 units apart on a table of
  131.8 × 65.6, the camera 161.8 off — so `TableLayout::seated` also lays
  the sides on a **frame** (`layout/frame.rs`): mine on the near edge, then
  clockwise up the left edge, along the far edge, down the right, every two
  boards `layout::POD_GAP` (1.0, a card's width) apart, a flank of one board
  turned up to an eighth of a turn into the corner (a square flank draws its
  cards foreshortened by the lean), each board's `HEARTH_BAND` (1.25, where
  its plate and steps hang) and the dial's circle `DIAL_CLEAR` (1.75, the
  dial's `MIN_FREE_RADIUS`) kept clear. The frame is taken where it draws the
  least favoured board larger (`frame::price`, the home shot's fit at the
  default lean written in table units, held to the camera by
  `arrangement_tests::the_frame_is_taken_only_where_the_camera_draws_it_larger`)
  or where the ellipse brings two boards nearer than the gap
  (`TableLayout::keeps_clear`). Not for a focus, not for three playing for
  themselves (the circle), and with fewer than five sides every side keeps
  an edge to itself — two sides a gap apart on one edge read as a team. At
  six seats the near edge holds two boards, mine and the one before me, so
  my board stands half a step off the middle. Measured at 1708 × 1028, home,
  per seat against the ellipse (the model, the creature card; live, the
  board's projected width): eight +28–36 % (eye 161.8 → 124.9; live
  +27–35 %), seven +11–31 %, six +18–49 % (125.9 → 96.0; live +17–48 %),
  five +17–23 %, 3v3 +8–17 %, 4v4 +9–22 %, three teams of two −3–+3 %;
  three and four unchanged. A **phone** keeps the ellipse
  (`TableLayout::arranged_in`): its home frames my board and the dial and
  every other board is read by visiting, so the frame's gain is not what it
  draws. The arrangements that build their own geometry (pods, arc rail,
  Spotlight, Focus ring) take their template from the ellipse
  (`TableLayout::on_ring`); the upright ring stands up the frame or the
  ellipse, whichever it frames closer.
  A ring whose home would put a seat under the pill or the report button is
  framed below them (`camera::reaches_the_top`),
  and from five seats one whose depth binds is framed above the players'
  strip (`camera::reaches_the_strips`: seen live, six seats stood my land
  row under it). A phone's home holds the dial's hub — the turn number —
  from four seats (`a_phone_s_home_holds_the_dial_s_hub`; at three only its
  centre, where the hub's far half turns the circle's second seat under the
  report button).
- **A live ring keeps its shape**. Since 13.12 a ring at play sizes every board to its busiest
  row (`TableLayout::playing_ring`: room for an opening hand, then four
  cards a step up to a duel's width), and the camera stands back each time
  a board grows; that zoom is the point of it, and it comes back in only
  when the busiest row empties again. Two things made it move when nothing
  had grown. The row was counted as drawn, where a pile splits for a
  tapped land, a damaged or a summoning-sick creature: one Forest of two
  tapped for a spell made a ninth group on a board of eight, every board
  grew to twelve cells as the spell was cast, and stayed until the land
  untapped a round later. It is counted at rest now
  (`camera::space::stable_cells`, `at_rest`;
  `a_tapped_damaged_or_new_card_does_not_grow_the_ring`). And it chose
  ellipse or frame, and which frame, afresh at every step: five seats on a
  1920 × 1009 window went from three boards along the near edge to two
  turned flanks when one board reached thirteen groups, mid-game, every
  seat to another place. The shape (`layout::Shape`: the ellipse, a
  frame's split and tilt, or two team runs) is now chosen once per seats
  and canvas (`TableLayout::steadiest_shape`: of the opening's shape and
  the full boards' shape, the one whose worst width costs the least
  favoured board the least against the other, `frame::price`) and laid at
  every width (`frame::reframe`); only a shape that cannot seat the wider
  boards is chosen again. Five seats on a desktop keep the near edge of
  three, at most 13 % smaller cards than the turned flanks once full, where
  the flanks would have cost the opening 26 %
  (`a_growing_board_keeps_the_table_s_shape`,
  `five_seats_on_a_desktop_keep_three_boards_along_the_near_edge`).
- Lanes fan when crowded, and a row that cannot fan legibly with its merged
  cards' cells held whole scrolls (`rows.md` §"A row that does not fit
  scrolls").
- A seat's tab carries a **second life total** when one applies. Twenty-one
  combat damage from a single commander ends a game at any life total
  (CR 903.10a), so a seat facing commanders is on two clocks and only one of
  them is the number beside the heart. `client-core/src/commanderdamage.rs`
  turns the tally into a track: the worst single source as a fill over a bar
  that always stands for twenty-one, every other source as a tick on the same
  scale, and the fill turning `DANGER` five short of lethal — the life
  total's own threshold in the same panel, so a player learns one rule and
  not two. The bar is a fixed width in every tab, because its job is to be
  compared across seats. What it deliberately does not do is add the sources
  up: twenty from one commander is lethal next hit and twenty spread over
  seven is a scratch, and a total would be a number Magic does not have.
  Which tick is which commander is the tooltip's answer — the same half this
  panel already gives for a counter chip's colour.
