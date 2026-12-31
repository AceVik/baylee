# Reading another seat

[Documentation](../README.md) › [Client](../client.md)

**What this is.** The players’ strip and the plate beside each mat. **Normative.** **For** players and table developers.

**In short.** Use the small tabs to find a player and the plate to read their totals. Keep the active turn, the waiting seat and the camera focus distinguishable.

## The players' strip, and the bar's right end

Show each seat’s pool beside its own plate. During payment the [pay
row](payment.md) shows what is owed. The game log’s panel
  stands on the tray's top edge.
- **The log's and the zones' doors** stand in the bar's own row, directly left
  of the burger and its size (`ledge::tray::root_node`; the right column
  reserves `tray::Doors::reserved` for them). They are still a retained node
  of their own and not the shelf's children, because the shelf is rebuilt on
  every sentence and the doors must always be there.
- **The players' strip** (`ledge::players`) hangs off the left end: one chip
  per seat, the reader's first, then the table's order with each team
  together. Between the portrait and life discs, the first line carries the
  mark for a house chair, an away one or a lost one, the crown on the monarch
  and the player's name. The second shows the hand (∞ beside it where no
  maximum hand size applies), library, graveyard and exile, and poison,
  energy and the largest single commander's damage when they are not zero,
  and last the Ring with its level once it has tempted the player.
  A chip says at most six of them: exile gives way to the seventh, and the
  plate still says them all.
  The design is Fable's, keyed to the lobby's blue hour.
- **Ranked palettes.** Equal circular frames hold the portrait and life
  total on opposite ends. The facing player's plate reverses their order,
  keeping the text upright and the life target on the correct end. The
  roster shows the reader's portrait on the left and other portraits on
  the right. Plates, chips and peeks omit the account tag. One shared
  hover card (`hud::hint::seat`) keeps the tag below the name. A long
  name shrinks to 80 percent before it ends in an ellipsis. Rest on the
  name for the full text. The player's league sets the four matching
  corners. The deck has its own inset frame. The card opens after the
  hint delay beside the plate or chip. It measures 500 × 280 and fits
  a third of the window, clear of the hand and question drawer. The
  120 ms rise and fade respect reduced motion. A short gap between
  leaving the plate and reaching the paper keeps the book button in reach.
  The foot updates life, zone counts, counters, mana, time and public
  status in place. Commander damage is separate for each source. A secret
  role or team stays off the card even when the viewer knows it.
  The two columns share a line for their badges, another for their
  results and a thin bar for the share won. A streak begins at three.
  The frame shader uses the renderer's clock from Gold on. A pass takes
  at least eight seconds. Reduced motion stops it. The material asks
  for no redraw.
  The rated match selects the format for player and deck Elo. Outside a
  rated match, a known profile supplies its highest player league. Each
  seat shows the chosen deck's public name and format. The current deck's
  exact season record includes wins, losses and draws when available.
  An inherited local rating is marked as an estimate. A profile's
  best deck cannot stand in for the deck in play. Placement progress replaces Elo
  during placement. The highest earned badge is selected across published
  seasons, tracks and formats, including Champion places in ascending order.
  Missing records leave no empty tiles.
  The player's ranking controls the palette material and battlefield corner
  work. The rank exporter packs the mirrored mounts and corners for every
  division and Champion placement into `art/baylee/ranks/table.png`.
  The nameplate and the players' strip share a bevelled rail between their
  two discs. Its lower edge repeats the loading plate's division clasp on
  either side of the seat colour where space permits. The two upper lines
  still signal turn and priority. A late player standing changes the metal,
  gems and engraving in place without moving the label or the hit area.
  The deck's rank controls
  the library corners over its sleeve. The local seat uses the frozen deck's
  rating when it is available. The opponent's decoration uses the published
  deck track in the same format. A warm travelling light marks the turn and
  a cyan pulse marks settled priority. Both fade independently and respect
  the reduced-motion preference.

## Turn, priority and focus

- **Three edges for three states**, so they can all show at once: whose turn
  it is is an ivory line along the top (wiped in from the left in 240 ms,
  faded in 120), who the table is waiting on breathes in the border (1.6 s),
  and the seat the reader is shown has a bar along the bottom (grown from the
  middle in 160 ms): the seat the camera is on, which at home is the reader's
  own, or, where an arrangement brings a seat's cards across and the camera
  stays home (Spotlight, Turntable, Focus ring), the seat across
  (`players::framed`).
  `glow_the_players` runs them; under `reduce_motion` each
  stands at its end. A changed life is lit green or red for 300 ms.
- **No ☀ or ⌛**: the two states a colour must not
  carry alone are two lines along the **top** edge of chip, plate and peek.
  The turn is ivory across the middle 64 %, 3 px (`players::TURN_H`). The table
  waiting on the seat (priority, or any question it is deciding) is teal,
  2 px (`PRIORITY_H`), set in by 22 % from both ends, just under it. The
  colours are the dial's two hands' (`felt.wesl`'s `IVORY` and `TEAL` =
  `palette::ACCENT`); place, length and weight tell them apart without
  colour, and both stand together on the seat that is both. They are
  spawned once (`players::line`, `ChipTag`) and shown by `show_the_tags`;
  the chip's and the plate's hint says *"Am Zug"* / *"Der Tisch wartet"*
  while they hold (`HintSeat`). `/state.chips[].lines` and
  `/state.plates[].lines` report `{"turn", "priority"}`.
- **A press is the rim's press**: every button is a `PlayerTab`, so your own
  seat or the one the camera is on brings the camera home, any other glides to
  that seat (`navigate_to_player`, eased by `ShownRig`), and while a question
  can target a player the press points at that player instead.
- **Narrow windows lose words, not lines** (`players::Tier`): full, middle
  (no exile), compact (hand and the threatening counters), initials, life
  and hand. Each chip is priced from what it says (`players::chip_width`),
  so a seat with poison, commander damage and three-digit counts is not
  priced like a quiet one. `owed_reserve` leaves 150 px free from 1000 px
  upwards, even between payments. Below 1000 px it reserves nothing.
  The text step scales the chips and is
  part of the fit. A wheel or trackpad
  scrolls the strip sideways if the narrowest tier still exceeds its space.
- **The drawer stands clear of it**. The
  drawer grows out of the same edge, centred, and it was read over the
  roster; but a chip is a seat to press — during an attack declaration the
  defender the waiting creatures go to (`attack::aim`), during a question
  that can target a player that player — and the open sheet, its folded
  pill and the line saying what an attack brings stood over the last chips:
  measured live, three of five at 1280 × 720 (the strip ends at 889 px) and
  the fifth at 1920 × 1080. At a ring (three seats and more; a duel's drawer
  stands as it did) `drawer::place::Clear` stands it, in this order,
  centred where that is clear of the strip as bevy laid it out
  (`players::laid_out`); narrowed, still centred, to end `STRIP_AIR` (6 px)
  clear of it while that leaves `NARROWEST` (480 px); one row high (the
  folded pill, a line of combat that fits unwrapped, `drawer::one_row`),
  right of the strip on the same edge, in the band the camera already keeps
  clear of every seat for the strip, while that leaves `BESIDE` (300 px);
  otherwise on the strip's top line at its full width, its foot closed and
  rounded (`drawer::lip`), its scroll room the shorter by as much. Lifted,
  the pill and the line lay on the near land rows at three and four seats
  on a laptop, which is why the one-row forms go beside first; at 1920 the
  pill then stands some 440 px right of the shelf's middle. The drawer
  stands still while it is open (`place::Memory`: placed by the strip's
  widest right edge since it opened, so a life total losing a digit does not
  step it sideways; a resized window's strip read moved by the change of
  height until it is laid out again), a leaving panel never moves, and
  where the reading changes how it must stand (a sheet folded to its pill, a
  declaration answered and the line of combat in its place) what hangs goes
  at once and the drawer opens afresh there
  (`the_drawer_stands_clear_of_every_chip`, laid out with the shipped fonts
  from two to eight seats; `the_drawer_s_own_nodes_stand_clear_of_the_strip`).
  A maximised zone dialog covers the strip.
- **The lost connection's banner stands beside it at a ring**. At the top it lies on the far boards wherever a ring's depth
  binds, at three and four seats on every desktop window and at five on
  1920 × 1080; keeping the ring below it would cost every board 7 to 12 %
  there. Beside the strip, on the same edge and as tall, it costs nothing:
  the camera keeps every seat's place above the strip's band at a ring
  (`camera::reaches_the_strips`, `camera::space::TableSpace`), and it
  stands by the roster naming the same seat (`lostbanner::Stands`,
  `place_lost_banner`), its text at 12 pt on up to two lines in the band.
  Where the strip leaves less room than the language's longest sentence
  needs for a long name (`lostbanner::beside_need`, at least 300 px) it
  stays at the top, which is clear there: a strip that long stands only
  where the ring's width binds and its far boards stand well down
  (`the_banner_lies_on_no_seat_and_no_chip`, three to five seats, 1280,
  1920 × 1080 and 1920 × 1009, every language). The drawer's one-row forms
  take the same room: while one stands there the banner steps aside
  (`lostbanner::DrawerBeside`), since lifted they lay on the near land rows
  at three and four seats, and the away seat's chip still says it. A duel
  keeps the banner at the top. Six to eight seats are not held to it: at
  eight on 1920 × 1080 the strip leaves less than 300 px, and the top row
  meets a far board's corner.

### Two lines, and a plate at the mat's end

- **The chips are two lines** (above): name and life, then the details. The
  strip is `PLAYERS_STRIP_H` tall (a chip and the strip's padding) and grows
  upwards out of the shelf by the second line; what it gives back is width —
  eight seats fit whole on a laptop and as initials, life and hand at 844.
- **The plate** (`seatbar::attached`, `Panel::Identity`) uses a short
  seat-coloured underline and the same lines (`client_core::seatplate::SeatPlate`, the one
  reading both surfaces share) — crown, mark, name and life, under the
  turn's and the wait's lines along its top edge;
  the details; and a third line with the pool's pips (Mana font, a count
  each, restricted mana framed) only while mana floats, for every seat. The
  counts that stood beside the piles (`Panel::Zone`) are gone into it.
- **Where it stands**: flush with the seat’s battlefield:
  its edge on the mat's drawn edge on the hearth side (where `mat.wesl`
  crops the field at the shelf: the ledge band's far line), a hairline off
  (`BAND_AIR`, the one constant the steps hang by too), square to that edge under any perspective, its end at the
  mat's corner on the seat's own left (`mat_edge`, `plate_on`). Outside the
  mat, so it covers no card and no badge. Plates are placed seat by seat in
  the table's order, each sliding along its edge (a quarter of its width at
  a time) off the window's edge, the HUD's top corners
  (`hud::hud_corners`), the strips and the hand (`STRIPS_H`), other seats'
  places and the plates already placed — so a duel's two plates, whose mats
  face each other across a narrow hearth, stand at opposite ends. A
  three-line plate grows away from the mat. The text step scales it.
  `every_plate_is_flush_with_its_battlefield_and_meets_no_other` holds all
  of it for every built arrangement, two to eight seats, a laptop's and a
  phone's window.
- **One control**: every node on the plate is `Pickable::IGNORE`, so the
  plate takes the hover and the press (`nothing_on_a_plate_takes_the_pointer_from_it`).
  A short press on the field's `PlateTab` or the strip's `PlayerTab`
  chooses a legal seat while targeting (`Interaction::toggle_player`).
  Outside targeting, the strip moves the camera and a finger tap on the
  field plate opens the seat's details. Its light
  (`PlateLight`): offered, aimed (pointer or the keyboard's `Pick::Seat`
  aim), chosen. Its `Hint` is the plate in words, reported as
  `/state.plates[].hint`.
- **Touch inspection** (`hud::hint::seat::touch`): hold either control for
  380 ms to pin the same player card the desktop shows on hover. The
  release leaves the card open, including while aiming. Swiping, pinching
  or changing the game view during a press cancels its action. The card
  opens along the right edge between camera cutouts. Its arrows cycle
  through seats, the dots
  show the current position, and Close or a tap on the full-window shade
  dismisses the card without activating the table beneath. The display
  follows the player across widget rebuilds and clears on leaving play.
- **∞**: no maximum hand size is the ∞ mark alone beside the hand, on plate
  and chip (`glyph::INFINITY`); never "7/∞", never the phrase.
- **The monarch** wears a crown before the name on plate and chip
  (`glyph::CROWN`, `view.monarch`). Commander damage, which had the crown,
  wears half a shield (`glyph::COMMANDER_DAMAGE`). The log's line for
  becoming the monarch (`LogEvent::BecameMonarch`) wears it too
  (`LogLine::crowned`).
- **The steps** hang on the same edge as the plate, by the same
  `BAND_AIR`. Align the right end with the mat’s right edge as that
  seat sees it. Across the table that is the left of the screen.
  Use `attached::steps_on`,
  from the projected mat edge, so it holds in every arrangement and frame.
  Their tiles are the panel's end that meets the battlefield and the step's
  name the end away from it (`JustifyContent::FlexEnd`, the column turned
  round by `place` where the mat is above the panel): over the tiles on my
  band, under them on the band across. A plate
  slides off every seat's steps. Keep the plate where its seat puts it even when the stack moves
  (`a_plate_stands_where_it_stands_whatever_the_stack_does`).
  `every_plate_is_flush_with_its_battlefield_and_meets_no_other`
  measures both gaps (1.5 px) and the corner (2 px) for every built
  arrangement, two to eight seats, at 1708, 1280 and 844;
  `the_steps_names_face_away_from_the_battlefield` the turn.

Anything another lane stands beside a plate (the decision clock) reads
`hud::plate_beside` → `PlateBeside`: the plate's drawn quad, turn and
scale, `along` (towards its free end) and `away` (from the mat), so the
two never place the same thing twice.

`/state.plates` reports each plate's box, whether it is drawn, its lines,
crown, ∞ and pool line and its hint; `/state.chips` each chip's lines,
crown, hint and box.
