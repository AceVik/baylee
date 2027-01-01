# Placing your hand and piles

[Documentation](../README.md) › [Client](../client.md)

**What this is.** Where to look for cards outside the rows. **Normative.** **For** players and table designers.

**In short.** Scroll a full hand sideways. The counts beside the piles belong to the seat next to them. Keep those numbers upright for the reader, even across the table.

Large hands retain at least 65% of each card's width and scroll horizontally,
with page arrows and a position indicator. Hovered cards draw above their
neighbors for the duration of the hover. Mouse and trackpad scrolling use their
native units; keyboard navigation includes the spaces between groups.

Compact framed icon buttons in the actions bar offer draw order, mana value,
name, type, and color. Category
modes both sort and group, with one heading and count per contiguous group.
Artifact creatures stay in the creature group, multicolor has its own group,
and mana values above nine share a 10+ group. Narrow windows cycle the same
modes through a compact button. Ordering persists through view updates without
changing the engine's hand or reordering on playability changes. Group headings
use twelve additional pixels above the cards.

Cards sit 0.028 units above the glass with contact shadows, a narrow subdued
stock highlight, and minimal ambient sheen to retain printed contrast. The
summoning-sickness veil keeps its breathing/ring cues with only a slight cool
cast. The compass turn numeral uses bold, centered serif type.

Battlefield outlines enclose **only the three card lanes**. The reserved
centre-facing band is outside the outline: compact name/life/hand/counters
at the owner's left, and the step tiles beside it — the phase rail is gone
and `seatbar::tile` draws a turn's steps on each seat's own bar. Library, graveyard
and exile counts sit beyond their respective piles, icon above number. Life
uses a 24-point numeral with an 18-point icon. Poison, energy, radiation,
experience and counters of a kind some card names appear only when nonzero.
All these anchors follow the projected table, with upright text at every seat.

The creature lane includes a full `STAGE_STEP` of combat clearance. Permanents
use up to 1.33 times the standard card size, with clearance for keyword trim.
The shader reads the same shelf, combat and row depths as the layout, so the
support and mana rows stay centred between their dividers at every seat size.
Advancing attackers stay inside the battlefield and clear of the information
band. Identity and phases have wider separation, and wide duels frame the
table more closely. A seat without any designated commanders reclaims the
left command strip only while its command
zone is empty. A Tower consumable, emblem or dungeon reserves the same strip
as a commander; its right-hand piles and the camera's footprint remain fixed.

While choosing blockers, each pick steps forward without reshuffling the
row under the pointer. On confirmation, the ordinary card glide brings
blockers opposite their visible attackers. Several blockers fan out around
one attacker. A creature covering several attackers aims for their centre.
The formation uses the defending seat's axis and the spare width of its lane.
Section boundaries, pile footprints and attachment gaps take precedence.
Scrolling defenders keep their original cells and combat arrows. Attackers
outside their row window or on a parked mat do not pull blockers sideways.

The entire player summary accepts player targeting, including its life and
hand cells. Legal targets receive a gold outline and selected players remain
lit; an invalid target click cannot move the camera. Outside a target choice,
the existing seat-focus behavior remains available.

Target decisions now name their source and show the selected ability or
mode's printed text (the full face for a non-modal spell). The drawer lists
all legal player and object targets, the allowed count and the current
selection. Long lists have pages; board and player-summary clicks remain
available. A row selects without submitting. The ordinary confirmation
answers one decision. When the engine identifies consecutive identical
triggers, a separate **Confirm for all N** button reuses the selection for
that already waiting series only. Every occurrence is validated again;
a changed effect or illegal target stops the shortcut and asks normally.
No opponent is assumed in a duel, and no choice carries into later spells
or turns. This also keeps self-targets and teammates available when legal.

Prototype and disguise are offered as named casting forms, and modal lands
can explicitly be played as lands or cast as their spell face. Turning a
disguised permanent face up is a named special action with its printed cost.

## Looking into a pile

A hover over a graveyard or an exile pile opens its four newest cards as a
hand held over the pile (`SeatSlot::fan_pose`). The newest stays over the
pile; each older one turns a little further round a point on the owner's side
of it and opens inwards, over the strip between the pile and its seat's mat,
so every card shows about half of itself. The hand is built in the seat's own
frame: the seat across the table shows the same hand point-mirrored and a
flank seat shows it a quarter round, as their boards are. The card under the pointer rises over the rest without moving
sideways, which keeps it under the cursor. The pile's remaining cards stay
where they lie, as a stack under the hand, and a press on the card they show
opens the zone dialog as one on the top card does. A library does not fan: it has no
cards to show (CR 401.2), and the number beside it says what a fan of backs
said. Authorized search/scry cards continue to appear through the choice
interface. Command slots never fan. All movement uses the existing card
motion system and respects reduced motion.

Beside each seat's piles lie the numbers a table is counted by
(`table/pile_counts.rs`, `cardplate::Tally`):
the cards in its library, its graveyard, its exile and its hand, the time
counters of its suspended cards, and what a commander costs more to cast
from its slot. Each is a small dark plate of its own with
its shadow, on the felt and on no print, and wears a mark of this client's
own before its figures: a deck, a headstone, a barred ring, a hand of three
cards, an hourglass, a plus (`card_common.wesl`'s `pile_mark`; the headstone, the
ring and the hourglass are the marks those places wear when empty). A pile's
number lies beside its card, level with the card's middle. Where a seat's
piles stand beside its mat on the screen, at the reader's own seat and at
the seat across, it lies outside its pile on the open felt: to the right of
the library, the graveyard and exile as that seat has right („rechts vom Stapel“), and to the left of the waiting place and
the command slots („die Zahlen eher links statt
rechts“; for a day they lay between place and mat), so the seat across is
the mirror image. The left-hand column's lie there only where that felt is
open (`pile_counts::open_left`): two seats abreast, as a ring has them from
five, share the felt between them, the one on the left writes its piles'
numbers into it, and the one on the right keeps its own between place and
mat. At every table of two to four it is open at every such seat
(`the_felt_left_of_a_seat_is_open_at_every_table_of_up_to_four`). At a seat seen from the side or
turned part of the way, where that right is the window's edge or a
neighbour's piles, it lies between pile and mat (`pile_counts::beside`).
The hand's lies past the library's end on its owner's side: the pile a hand
is drawn from, at the edge its owner sits at. Each is written for the one
looking and not for its seat: it stands upright on the screen at every seat,
also while the camera goes round. Its figures are meant 9 px tall on the
screen (`cardplate::PILE_FIGURE_PX`, `pile_badge_scale`), between one and a
half and four times a merged card's count, and are that where a seat has
the felt for it: a plate with its mark is some three and a half times as
long as its figures are tall, and the felt beside a pile is nine tenths of
a card wide, to the mat on one side and to the cloth's edge or a
neighbour's piles on the other (`pile_counts::ROOM`). The hand's number
has the open felt past its seat's edge and is not held to that room, so it
is up to a pixel and a half larger than its library's. In a 1708 × 1032
window the figures are 9 px at a duel and in Spotlight; at a table of four
in a ring 7 to 9 px at one's own seat and the flanks and 6 px at the seat
across; at a table of three in a ring 7 px at one's own seat and about
6 px at the other two (5.6 at the least). A Turntable of four reads at
4.7 px at its smallest seat, and from five seats in a ring the smallest
are under 4 px. In a 1280 × 720 window a duel reads at 5.6 px
and a ring of three or four at 3.4 to 3.7 px at its smallest seat. The
seat plates and the strip say the same numbers at every size
(`the_figures_have_a_floor_at_every_table` measures the floors). No number lies
on a card, a row, another number or off the cloth at any table of two to
eight in any arrangement. A pile is a
block of cardboard, and a tall one covers the felt just behind it from
where the reader looks; a number lying that way begins past what its pile
covers (`Reader::hidden`), so none stands half behind its own pile. A library’s and
a hand's are always there, nought included; a graveyard's and exile's stand
from their first card, and exile's is the zone's count, its suspended cards
among it, as on the seat plate and the zone dialog's tab. A command slot's
is its commander's tax, written `+4` („wie oft wurde
der Commander gespielt und somit wie viel extra Mana kostet er für den
nächsten Aufruf“): CR 903.8's `{2}` for each time it has been cast from the
command zone, twice `CommanderView::casts`, carried on the slot
(`ZonePile::tax`). It stands from the first cast and for the rest of the
game, also while the commander is on the battlefield and its slot empty,
because it is what the next cast from there costs more; each partner's is
its own, and before the first cast a slot wears nothing. Each has a
material of its own that is rewritten only when its number changes and a
place that is written only when its seat, the camera or the window moved, so
a table at rest writes none, and a camera going round writes transforms;
it writes the scene's index only where a seat turning past the line between
beside and not gains or loses the lower numbers of its waiting column.

## Suspended cards

**Suspended cards wait on the table** (until then a
panel of sentences over the table's top left corner). Exile is drawn as two
places, as the command zone is: the pile, and across the mat from it and
level with it the *waiting place* (`PileKind::Waiting`, marked with an
hourglass), where a seat's suspended cards lie face up (CR 702.62), the one
with the fewest time counters on top. Beside it stand their
time counters (`Tally::Waiting`): the top three cards', the next to come
back uppermost, at the reader's seat and the seat across, outside the place
to the seat's left where that felt is open and between place and mat where
it is not; and between it and the mat the top card's alone at a seat seen
from the side. So what comes back next and in how many counters is read
off the table with no pointer on it. A hover fans the place as it fans a
pile, soonest first; a press opens the zone dialog on that seat's exile,
where every suspended card's row says its counters in the zone badge's place
(`BrowseRow::time`). A fan opens over the felt between its pile and the
mat: wherever a number lies there (`pile_counts::outside` says where it does
not), a fanned pile's number steps aside while its fan is open, a graveyard's and
exile's as well as the waiting place's
(`a_fanned_piles_numbers_step_aside_where_they_lie_under_its_fan`). The place is there only while a card waits and stands
in the one cell of the pile columns nothing else uses, so its coming and
going moves nothing. One test decides what waits
(`client-core::suspended::time_of`): suspended, named for this view, and
with a counter left. The card is in exile throughout: it is listed there,
counted there, and flies to and from the place it is drawn on
(`table::motion::pile_home`).

Proximity groups related stats; type size establishes their hierarchy. Gold
marks the active turn, with a secondary cool accent for priority. Phase groups
keep their chronological positions, offer a full name on hover, and preserve
keyboard stop toggles. Phase lighting is anchored to the game step, so a new
snapshot cannot restart its transition. `tableicons` is the audited Mana /
Font Awesome map; tests check it against the bundled font files.

## The turn dial

The centre of the table is a dial (`client-core::dial` decides, `dial.rs` packs the felt's uniforms, `felt.wesl`'s
`bezel`, `firewheel` and `clock_face` draw). **Its size is the table's**. Keep the dial as large as possible with minimal overlap. `dial::scale_for(layout)` puts its rim (`DIAL_OUTER` 1.40 at
scale 1) `DIAL_AIR` 0.35 inside the largest circle round the middle that no
drawn mat (footprint and printed border, `dial::free_radius`, seats on the
felt only) enters, between `MIN_SCALE` 1 (today's) and `MAX_SCALE` 5; the
shader draws the whole face in its own units (table ÷ scale, `pulse.z`), so
compass, stones, hub, hands and lines grow together. Read again only when the
duel changed, eased like a glide (`SCALE_RATE`), a cut under reduced motion.
At a six-seat ring the face is 5× (180 px across at 1708 × 1028, was 36);
a duel's gap, the pair arrangements', the pods' and the arc's middle are
narrower than today's dial, which stays there at scale 1 with its rim on the
mats' printed border. A grown dial is never on a board's ground; today's
size is, where the boards themselves come in to the middle — the upright
ring at four to six seats, the round ring at four on a canvas taller than
wide and at eight in two sides of four
(`the_dial_fills_the_middle_and_stays_off_the_boards`, asked at every seat
count from two to eight, five canvases, every seat of interest, free-for-all
and fourteen team layouts both seated together and dealt round: 1v2, 2v2,
1v1v2, 2v3, 1v2v2, 3v3, 2v2v2, 1v2v3, 3v4, 1v3v3, 4v4, 2v2v2v2, 1v1v1v2,
2v1v1v2). A layout that packs the boards inward keeps `dial::MIN_FREE_RADIUS`
(1.75) free to keep today's dial off every mat. A table with a parked seat
(one a tear brings across) stays at scale 1, the dial the tear's floating
dial and its height over the rising pieces were measured with; the floating
dial is cut at the slab's scale all the same. Jewels whose pods stand nearly
in line from the middle (the arc rail's far boards stood 4° apart at seven
seats) are eased apart to `dial::JEWEL_GAP` (7.4°) in order, by as little as
that takes (`dial::spread`); a ring's stay exactly on their pods
(`no_two_jewels_overlap_at_any_table`). A frame that
keeps the dial in view holds the whole compass at scale 1 and the hub of a
grown one (`dial::framed_radius`): a visit at six seats that took a grown
dial whole drew the visited board at 0.70 of a duel's, under
`a_visit_draws_the_board_larger_than_home`'s floor.

One jewel per seat stands on the compass at its pod's bearing — a cut stone
with a glint from screen-up in a dark setting (allies spread apart, a team
ring, darkened when the seat has left, a teal arc while it chooses its
opening hand), haloed in a hand's colour while that hand rests on it — in a
darker chapter band with sixty engraved ticks, inside a gilt rim, the whole
face a shade of smoked glass deeper than the cloth so the veins recede under
it. The long ivory **turn hand** is a leaf blade with a lozenge at its tip and
a gilt counterweight (a ring) past the far side of the hub; the shorter teal
**priority hand** a bar with an arrowhead; both outlined in dark ink and
bevelled along the spine, with a drop shadow toward screen-down. Both sweep
the shorter arc in 0.7 s on a damped spring (≈ 3.5 % overshoot, landing
exactly; `dial::OVERSHOOT` bounds it) and leave a fading fan behind them
(`Hand::trail`, 0.11 s back, uniform `trail`); an arrival throws a ring of
light off the tip and lifts the tip's pool, and the hub's gilt rim pulses and
sends a ripple over the face when a hand arrives at me. The priority hand
retracts into the hub when nobody is awaited and both when the game ends.
While the table rolls for the first turn the turn hand goes round clockwise
and points at nobody, the hub has no number, and the hand then runs out on
whoever begins (`dial::Search`, [dice.md](dice.md) §"Who goes first"); that
arrival is the one whose ripple everybody sees.
They are drawn beneath a dark hub plate (`HUB_R` 0.64, a dome's light toward
screen-up, an engraved inner ring) holding the turn number (0.26 of the
dial's drawn diameter, 16–56 px, fixed digit cells). The five stones stand
at 0.875, the nearest one found by bearing rather than a loop over five.
While the table moves the hands live: a highlight runs out along each blade
every 5 s, the tips' light breathes, a spark circles the arrowhead — all off,
not frozen, under reduced motion or still ambient effects (`/state.dial.effects`;
`the_dial_s_lights_stand_still_when_the_table_does`). Uniforms are written
only on change; the arrival lights fade on the shader's clock. Reduced motion
puts the hands at their targets at once. `/state.dial` adds `scale`, `radius` (the rim, table
units), `centre`, `turn_deg`/`priority_deg` and `effects`. The hands' two
colours are `dial::TURN_INK`/`PRIORITY_INK`, also the seat plates' top
border lines (one ivory, one teal on the whole table). The turn's
gear-and-catch sound is `Cue::TurnPassed`, played by the sink under the
device's volumes.

The **drawer** shares the **ledge**'s material. Its bottom remains open, and
its measured width removes the ledge rail's top tooling across the join. Both
keep their normal outer edges. (`Cloth` in `frontal.rs` holds the three
handles this is about: `skirt` is the hand well, `rail` the strip at the
ledge's top, `drawer` the extension above it.)
