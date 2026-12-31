# Finding a card in a crowded row

[Documentation](../README.md) › [Client](../client.md)

**What this is.** Rows, attachments and overflow. **Normative.** **For** players and layout developers.

**In short.** Scroll the row to reach a distant card. A host and its attachments stay identifiable even when the row has to hide part of the group.

### A row stands in sections

Start with one group in the centre and make room for a second and
then a third. Each row lays its cards out in three
sections, **left, centre, right** (`board::Section`), a section with no
cards taking no room and the row centred as a whole, so one kind of card
sits in the middle and each further kind opens a column beside it. One
sense on every row: the many on the left, the ordinary in the centre, the
singular or the used on the right.

- **Lands**: basic lands left, in WUBRG by basic land type, Wastes last; a
  land that only makes mana in the centre; a **utility land** right. A
  utility land is one its player uses for more than mana
  (`cardart::utility_land`, the `Registry`'s `utility_land`): a
  non-mana ability activated on the battlefield (a fetchland, a creature
  land; a Triome's cycling is used from the hand), a static or replacement
  ability (Reliquary Tower, Urborg), or no mana ability at all. What
  happens *to* its player does not count: entering tapped, a shockland's
  life, City of Brass's damage, Path of Ancestry's scry. A land whose
  ability list holds an unread ability claims nothing from what is missing
  (`a_utility_land_is_one_its_player_uses`). A token land is a land.
- **Creatures and other permanents**: tokens left; ordinary cards in the
  centre; legends, planeswalkers and battles right, the commander outermost.
- Within a section, by name, then by id.

A section is what a card **is**, never what it is doing: tapping, attacking,
summoning sickness or a pump moves no card between sections, or a row would
shuffle every turn (`a_card_keeps_its_section_whatever_it_does`). Left and
right are the seat's own, as in paper. The air between two sections is half
a card, four of a comfortable row's gaps (`layout::SECTION_AIR`), and closes
with the fan to two (`SECTION_AIR_MIN`) — never to none, or three sections
would read as one row on exactly the crowded board they were meant to sort
(`each_row_stands_in_sections`,
`a_section_keeps_its_last_card_whole_and_air_after_it`).

A pile's slabs reach left of its card (`layout::pile_reach`), so the row
holds that room before it: a `×8` Forest's five slabs never lie on the card
beside it, and the row is centred with them
(`a_pile_holds_its_room_on_the_left`).

### A card lies under its host

An aura, equipment or fortification lies tucked under the permanent it is
attached to, peeking out towards the middle of the table so its name shows
(#305). It follows its host, not its controller (CR 301.5d): Pacifism lies
on the creature it enchants, on that creature's side of the table, in its
section. What hangs off an attachment lies under the same host, after it.
The board model carries them as `CardGroup::attached` and they stand in no
row of their own (`an_aura_lies_under_its_host_and_the_host_stays_out_of_the_pile`);
a host never merges, so it has no count. One whose host is not drawn
(phased out) stays in its row.

`table::tuck` measures the room from the host's front edge to what is
ahead: the ledge band before the creature row, the next row before the
others. Every card under a host peeks out a whole `ATTACH_PEEK` (0.11 of a
card) or none does, since a sliver shows no name. An unstaged creature row
shows four whole peeks under an untapped host everywhere. A staged creature
and the support and land rows of a ring, which stand 0.0185 apart, have
0.0093 of room, and at a duel's 4:3 those rows have 0.053
(`nothing_tucked_under_a_card_reaches_what_stands_ahead_of_it`). A tapped
host turns what is under it with it (client-41: upright, it would stand
0.2 into the lane air on both sides), so its peek is the card's long edge;
the name is back when the host untaps. It keeps them inside the footprint
the card has untapped, which holds one peek: a second reached into the
band where the next card's badge stands over its top edge in a duel.

Where the peeks fold, every card lies flush under the host, and the host
wears the attachment mark in its count badge's place (a host never merges,
so it has no count): two tucked cards and how many
(`cardplate::attached_word`, `BADGE_ATTACHED` in the badge word; the
shader's `tucked_mark`). An aura nobody can see is lost
information. At a ring the row holds the cell after a host for it, as
after a merged card. The sweep pins it both ways: an attachment folded
under the threshold lights the mark, one that shows leaves it dark.
Hovering the host lays its attachments beside the preview, in columns of
two under "ATTACHED", art or, for a Role, its characteristics
(`a_hovered_host_shows_what_is_attached_to_it_beside_its_preview`).
For attachments and the original under a copy, `overlay::beside_width` makes them two-thirds of the preview
and at most a revealed card's 240 (`revealed::WIDEST`), then no wider than
the roomier flank beside the preview and the window's height allow, from the
`Normal` picture. They were a third of the preview from the table's
thumbnail, and the pointer cannot reach them to ask for more: it is on the
host, and leaving it closes the preview.

A **question about a card under its host** is not answered on the table
alone. A
`ChooseCards` that offers a permanent attached to another opens the zone
browser's sheet on the battlefield's offered permanents
(`Browser::offers_what_lies_under`, locked to `BrowseZone::Battlefield`), one
row each with its picture, ticked and sent as every card question there is;
a target question keeps the drawer's list. And a click on a host the
question does not ask for, with exactly one card under it the question
does, is a click on that card (`input::activation::answer_with`): the peek
is a sliver 0.11 of a card wide or nothing. Two such cards under one host
are not guessed between; the sheet tells them apart.

The preview also says what the permanent has been **granted** (report 22:
*"when Great Divide Guide grants another Ally its ability, the other Allies
don't show they can now do it too"*): under the card, the slip the stack's
sentence stands on (`hud::slip`), headed "Granted abilities" and its
controller, one paragraph an ability — the names of its grantors and the
sentence that grants it, in the player's language where it has arrived
(`slip::granted`, from `PublicObject::grants`; nothing in the client works out
a grant). Several permanents granting an equal ability are one paragraph,
"Great Divide Guide ×2, Chromatic Lantern: …" (equal as the sheet has it,
`abilities::grants`). A hidden grantor is "Granted ability", and is neither
named nor counted beside others. Keywords a permanent gains are already on its
strip, each once (`marksmat::strip_of` reads the projected keywords).

Everything under a host lies within half the height between a face and
the top of Defender's wall (`ATTACH_DEPTH`), so the wall stays under every
print. A merged card holds its cell before a host even where its badge
stands over it, because that is where the host's peek is (`Lane::gaps`,
`no_badge_lies_on_another_cards_print`, which lays marks over their cards
and beside them). A tucked card stands where its host does along the row,
so a neighbour's plate, which stops at the host's left edge, never reaches
its peek (`lay_plates_against_the_tucked`). A tucked card wears no strip,
plate or shell, and is a print every other shell keeps off.

### A row that does not fit scrolls

A battlefield row packs its cards into its lane (`layout::pack_gaps`,
`Lane::pack`): at `CARD_SPAN + CARD_GAP` while that fits, fanned when it
does not. Keep at least two thirds of each upright card visible
(`MIN_VISIBLE_FRACTION` in [layout.rs](../../crates/baylee-client-core/src/layout.rs)).
Keep each section’s last card whole with its air after it, and at a ring table with
the gap after every merged card and every host held whole (`HELD_PITCH`,
the room of a count badge or an attachment mark standing beside its card;
`piles.md` §"Grouping and the token summary").
`Lane::gaps` says which of the three a gap is (`layout::Gap`). One
division finds the pitch, since a section's air falls linearly with it. Scroll any of the three rows if the pitch would fall below that limit.

- **Whole cards, from the lane's left edge.** `LanePacking::window(first)`
  shows the longest run of whole cards from `first` that fits the lane,
  pulled back so it never stops short of the row's end. Nothing of a card
  outside the run is drawn: its entity stays and is `Visibility::Hidden`,
  and everything lying on it or under it (strip, badge, shell, offer light,
  shadow) inherits that. It is not despawned, so a card scrolled back into
  view glides in from beside the lane instead of re-entering as if it had
  just been played. `/state.cards` lists only drawn cards, and
  `fit_the_shells` keeps no rim clear of a card that isn't drawn.
- **A card at a time.** `Duel::rows` (`rowscroll::RowScroll`) keeps the
  first card each scrolled row shows, by seat and row, and forgets rows that
  fit again. A line of the wheel is one card, and pixel travel adds up to
  one at `ROW_STEP` (60, the hand's line).
- **Which wheel.** A sideways wheel over one of the row's cards scrolls the
  row. An upright one over a card stays the card's preview's. Over
  the row's felt or its bar, either direction scrolls it. The cloth answers
  no pointer, so a scrolled row lays an invisible pad over its band, under
  its cards, and the bar has an invisible grab strip (`rowbar::Part`).
  Neither is a card or a panel, so a press on them is a press on the felt to
  every other handler. `/scroll {"x":…}` turns the wheel sideways in
  dev-control. Thumb dragging is not there yet.
- **The card cursor reaches every card.** `A`/`D` walk the whole row,
  hidden cards included, and the row scrolls to show the card the cursor
  lands on, by the smallest move (`LanePacking::reveal`). It does this once
  per card (`RowScroll::follow`), so a row the wheel has moved since is not
  pulled back every frame.
- **The bar says there is more.** It is a track the lane's width, with a
  thumb the shown share of the row (at least `THUMB_MIN`), standing where
  the shown run is. In a duel it is a hairline (`SEAM_BAR`, 0.010) in the
  seam under its own row. Round a ring the rows are 0.0185 apart, so the
  three rows' bars stand one behind another in the mat's outer margin
  (`MARGIN_FIRST` 0.12, `MARGIN_STEP` 0.09, `MARGIN_BAR` 0.03).
  The colours are the blue hour's bands (`ambience.rs`). It
  lies under every card at a share of `FLOOR_RUNG`, so nothing of it is on
  a print.
- Tests: `a_scrolled_row_shows_whole_cards_inside_its_lane_and_every_card_in_some_window`,
  `a_card_is_revealed_by_the_smallest_move`, `the_felt_under_a_row_is_that_rows`
  (client-core `layout`); `rowscroll::tests`; `every_drawn_card_stands_inside_its_lane`
  (`table::badge_tests`); `rowbar::tests` (seam and margin, the thumb, a bar
  only for a row that scrolls); `hud::scroll`'s
  `a_sideways_wheel_over_a_card_scrolls_its_row_and_an_upright_one_does_not`
  and `a_wheel_over_a_scrolled_rows_felt_scrolls_it_either_way`.

### Reading the battlefield and choosing objects

The opponent's plate, its clock and its target anchor use one eased offset
when the stack opens or closes. Available mana floats on the battlefield
side of the plate, outside its layout. A hover chooses a clear rectangle
beside the anchor in logical UI coordinates, allowing for the pointer,
the safe area and the whole strip of compact seats. The plate edge has
separate hover, press and selection feedback.

The three rows use a larger card footprint. The combat readout separates
changes to power and toughness from damage marked on the creature. A free
side gutter takes status icons when it fits. A pile's size follows it into
the large preview. A sleeve in the reverse preview carries the deck's rank
corners. A real second face keeps its own art.

Combat and targeting drawers group interchangeable choices before paging.
They retain the individual object IDs and consult the current legal offers
for every gesture. Two visually identical creatures can have different
legal attacks, blocks or targets. A thumbnail can open the same inspection
as the battlefield card without submitting a choice.
