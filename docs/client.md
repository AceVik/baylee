# Game Client (M5)

Bevy 2.5D duel client. Three crates, split by what can be tested without a GPU.

On desktop the lobby also opens [Adventure](adventure.md). The native
client owns the authenticated world socket. `baylee-world-client-core`
holds shared state, `baylee-client-world` renders the twelve regions and
avatars, and `baylee-client-world-ui` produces player intents. A private
encounter uses the ordinary duel client. Keep rules, prices, quest gates,
movement authority and encounter settlement on the server.

The recorded Adventure score has one instrumental loop per region.
Region changes blend tracks over 1.2 seconds. Each loop overlaps its own
tail by 3.5 seconds. The regular Music control also applies here. Atmosphere
controls the market, woods, vault, running water and nearby fires. Dialogue
has its own level. Both follow master volume, background mute and account
sound independently of the effects fader. Escape opens the Adventure menu
after dismissing text entry or a sheet. The menu captures local input while
the realm continues. Bloom and vignette scale each region's authored levels.
The shadow toggle applies only to the Adventure sun.
Each hero hears a recording once per visit
in the selected language. A quest offer takes priority over an introduction
when its speaker cue and visible objective match the local recording.
Personalised reunions stay in text. The [audio register](../art/baylee/world/audio/README.md)
lists the cast, takes and source terms.

The regional map reads roads, waypoint positions, discoveries and
opponent ranges from the server. It draws only the
regions in the loaded pack. A route to a distant objective highlights the
first exit in the current area. Crossing it requires the usual movement
and reach checks. Signposts identify roads. A single portal opens the
waypoint list. In a town, the map offers immediate travel to any other
discovered region. Elsewhere the client approaches the local portal
before requesting the jump. A private return turns the Sonnenhain
portal gold until departure. Town recall always leads to Sonnenhain.

On the v4 map a wilderness square measures 96 metres across. The scene
and atlas share road geometry. Ground picks use the active map's extent.
The map darkens unexplored ground and clears it around confirmed hero
positions. Fog is local to this session. Waypoints persist per hero.
Snow, sunlit dust, falling petals and storm light distinguish the four
highland regions. Reduced motion also governs these effects.

The Amberfields mill and the winding house share the same rotating
mechanism. The marsh ponds occupy the server's rectangular obstacles.
The sea replaces the ground south of the quay at both terrain detail
levels. Three piers carry the walkable paths into the harbour. Each
district combines independent building fades with distant skyline
sectors. The brass instrument in High Town shares one finish across
its rotating frames, so it fades as one when it hides the hero.

An Adventure seat supplies a game ID, the encounter zone and the names of
the opponent and any reinforcements in both languages. On opening the table,
the client applies `TableTheme::Adventure` for the town, forest or vault to
the playing surface, sky and rail decorations. The client localizes the
opposing seats in seat order. A practice duel localizes the other hero
regardless of which seat the player holds. A seat reclaimed through the
ordinary lobby uses the host's roster and standard table.

The Adventure camera has its own HDR, shadow, fog and bloom settings.
They belong to the region hierarchy and disappear on a switch to the
table. Terrain texture handles live for a visit. The ground projection
and picks stay in metres on the horizontal plane. Client animation
smooths successive server positions, turns towards the path and drives
foot placement from distance travelled. The editor and world use the
same rig. See the [art register](../art/baylee/world/README.md).

The private portrait camera frames the whole character for equipment and
the current speaker's face during dialogue. A new conversation discards
the previous portrait. NPC anatomy and wardrobe choices apply only to the
named inhabitant. The speaker and the conversation portrait share an
animation clock. The separate world editor reads the same geometry,
vertex colours, skin coordinates and joint information for its turntable.
Only the skull uses the complexion map. UVs follow the unposed head
through turns and animations. The desktop material packs linear pigment
and hair side by side and reads perceptual roughness from a second map.
The WebGL preview samples the same skin tile. Mip levels filter out pores
at a distance. Fur, eyes, brows and ornaments keep their own surfaces.

The Adventure interface owns chat focus and modal panels. It handles
these before the scene reads a pointer click, a drag or the wheel.
Click another player's avatar or nameplate to open their social actions.
Follow sends the chosen character ID to the realm. The realm uses
confirmed positions to stay nearby and stops when the target disappears.
Taking over movement or losing the target ends the follow.
The map uses the same server quest step as the journal. Both maps move
markers with the current projection. The chat composer keeps plain text
separate from structured personal events. The equipment panel displays
confirmed possessions and the cheapest local offer for a missing piece.
Each ancestry has a painted landscape, reflected light and a characteristic
idle motion. The portrait follows the pointer while facing the viewer.
Face sculpting holds the rig and hair still for precise adjustments.

Adventure motion uses the shared reduced-motion preference. The world
surface keeps separate layers for the HUD, a foreground window and
short-lived notices and enemy inspections. Inspecting a creature leaves
the other controls in place. Switching sheets retains the disabled HUD,
but opening or closing the first sheet replaces its input shield. A
realm revision invalidates the displayed character and its controls.
Opening progress follows the logical window across those rebuilds.
Closing removes the contents and their input targets immediately and
fades a non-interactive glass outline for 100 ms. Reopening cancels it.
The 3D scene continues to interpolate distant actors at the locations
approved by the server, postponing costume assembly and joint animation
outside the camera and its shadow margin. The hero, the current speaker
and portraits remain active.

The character chooser can open a saved hero or create another. Character
and guild name fields and chat own keyboard focus before steering or deck
shortcuts. The guild sheet (**G**) shows the private member list, invitations
and merchant reputation. A guild change clears the old guild's transcript.
Membership changes clear the guild draft before a new audience can read it.
The equipment sheet uses an isolated offscreen camera and the same avatar
rig as the scene. The quick bar selects one of three Adventure loadouts.
The existing lobby deck builder opens an isolated collection for the active
loadout. The visit stays connected while the shell owns the screen. Only
the realm saves a loadout, and only its confirmed counts clear pending edits.
Only a server-confirmed loadout is used on entering the existing table.
The character sheet, minimap and world draw from the same projection.
NPCs and remote players receive only equipment that should be visible.
In the Echo Vault, the client builds masonry from the same closed rectangles
and discs that the workers enforce for movement. Wind displacement also
runs in shadow passes. See [the editor](../web/world-editor/README.md)
for the separate developer client.

Supported are the desktop (Windows, macOS and Linux) and, since 0.4.4, the
browser (owner, 19.12.2026; §"In the browser"). Android is released since 0.4.4
as a test version (`docs/mobile.md`). iOS is **coming soon** (owner,
24.10.2026): what is written about it below is experimental scaffolding,
outside current release requirements.

| Crate | Contains | Depends on a renderer? |
|---|---|---|
| `baylee-view` | The wire view: projected characteristics, per-seat filtering | no — not even the rules kernel |
| `baylee-client-core` | Table layout, board model, interaction state machine, image policy | no |
| `baylee-client` | Bevy plugin: 3D stage, overlay, input, texture cache | yes |

## Table presentation (17 September 2026)

> The panels here are named as `docs/dictionary.md` names them — **bar** is
> the seat bar, **ledge** the merged hand-and-question bar, **drawer** what
> grows out of it, **tray** the put-down dialog. This section was written with
> a vocabulary of its own ("action dock", "action rail", "information
> drawer", "phase track") and none of those four was a panel anybody could
> look up. `frontal.rs` still spells its material handles `skirt` / `rail` /
> `drawer`, which is why the mapping is given where it matters rather than
> renamed out from under the code.
>
> **"Shelf" and "ledge" each name a feature that exists on two surfaces**, and
> that is deliberate rather than a collision: `tabletop::MAT_LEDGE` is the
> mat's shoulder, the shelf is the defined sum `MAT_MARGIN + MAT_LEDGE`, and
> `hud/ledge.rs` says in its own first paragraph that it took the name on
> purpose because the hand zone gets the same shoulder at its top. Renaming
> either would delete an analogy the code states twice. What the prose owes is
> the **qualifier**: *the mat's shelf* against *the hand's shelf*, *the mat
> ledge* against *the HUD ledge*, wherever both are in play. A sentence that
> needs its section heading to be read correctly is a sentence missing a word.
> Within one section about one surface the bare word is right, and mixing the
> two words for that one surface a line apart is the thing to avoid.

The current table uses warm golden-hour daylight, cool cloud shadows, and
an indigo night with moving aurora and stars. The sky's eased day/night value
also grades the glass. Rules day/night still overrides the ambient preference.
The old land-driven atmosphere renderer and its full-table blended shader have
been removed; atmosphere intensity now controls the sky's aurora and sparks.
The lobby backdrop remains separate from the duel.

`felt.wesl` draws polished smoked glass over a slab of midnight mineral that
channels are cut into, with water and molten rock standing in their beds
(`glass_at`). The cut has depth to the eye and costs no second pass: the
eye's ray is marched through the channel's own profile (`cut_hit`, six steps
and a secant), so a bank that faces the viewer is seen and one that faces
away hides behind its lip; the banks are shaded by one painted light
(`CUT_LIGHT`), lit from below by what runs in the bed, and the lip that faces
the light carries one pale line. Away from a channel the slab is its top and
none of this runs. At effects `Low` (`Effects::carved`, `FeltParams::flat`)
the march and the water's caustics are left out and the channels are drawn as
from straight above at every angle: `Low` is where a software rasteriser
starts, and `Medium` and `High` keep the carved table
(`docs/perf-client.md` §"The flat path at effects Low").
Water ripples and caustics travel faster than the molten
crust, each at **one** speed for the whole bed (a speed that differs across
it, multiplied by the time, shears the pattern without end: after ten minutes
every pixel of water was another cell). The crust is two octaves of noise and
no more, because a seam is a thin band cut out of it and every further
octave folds that band into a stipple; caustics and seams leave with the
pixels that could draw them (`fine`). Where water and rock meet, the rock
cools to black glass. Fixed banks keep the motion legible as flow. Two scales of domain-warped cellular seams form
connected trunks and fine capillaries, with spatially blended water and lava.
The pattern is vascular rather than spaced along golden-section curves. A
client-only OS-random seed chooses domain offset, orientation, and scale once
per duel; card updates, resizing, and reconnects keep that surface stable.
Everything stays in the existing opaque pass. This is a
stylised glass material, without screen-space refraction or a render target.
Table corners use 6.5% of the short axis. Wide duels use a 0.62 camera lean
and tighter framing; smaller windows and multiplayer rings retain the original
camera. Broad duel mats gain up to 1.1 world units of depth; their aspect
compensates for camera foreshortening so the extra space reaches the card lanes.
Hover lifts were lowered to keep picking stable at the steeper angle.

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
uses a 24-point numeral with an 18-point icon. Poison, energy, radiation and
experience appear only when nonzero.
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

A hover over a graveyard or an exile pile opens its four newest cards as a
hand held over the pile (`SeatSlot::fan_pose`). The newest stays over the
pile; each older one turns a little further round a point on the owner's side
of it and opens inwards, over the strip between the pile and its seat's mat,
so every card shows about half of itself. The hand is built in the seat's own
frame: the seat across the table shows the same hand point-mirrored and a
flank seat shows it a quarter round, as their boards are (the owner,
12.11.2026). The card under the pointer rises over the rest without moving
sideways, which keeps it under the cursor. The pile's remaining cards stay
where they lie, as a stack under the hand. A library does not fan: it has no
cards to show (CR 401.2), and the number beside it says what a fan of backs
said. Authorized search/scry cards continue to appear through the choice
interface. Command slots never fan. All movement uses the existing card
motion system and respects reduced motion.

Beside each seat's piles lie the numbers a table is counted by
(`table/pile_counts.rs`, `cardplate::Tally`; the owner, 12. and 13.11.2026):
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
the library, the graveyard and exile as that seat has right (the owner,
12.11.2026: „rechts vom Stapel“), and to the left of the waiting place and
the command slots (the owner, 13.11.2026: „die Zahlen eher links statt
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
covers (`Reader::hidden`), so none stands half behind its own pile (played
13.11.2026: a library of ninety-two covered the lower third of its hand's
number at the seat across). Set at its
card's size, as that count is, it was five pixels tall at a table of four
and lay on its side at the flank seats (played 12.11.2026). A library's and
a hand's are always there, nought included; a graveyard's and exile's stand
from their first card, and exile's is the zone's count, its suspended cards
among it, as on the seat plate and the zone dialog's tab. A command slot's
is its commander's tax, written `+4` (the owner, 13.11.2026: „wie oft wurde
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

**Suspended cards wait on the table** (the owner, 13.11.2026; until then a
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

The centre of the table is a dial (DESIGN-v7 §3, dial-v2 of 08.10.2026;
`client-core::dial` decides, `dial.rs` packs the felt's uniforms, `felt.wesl`'s
`bezel`, `firewheel` and `clock_face` draw). **Its size is the table's**
(the owner: *"big, but overlapping the players' battlefields as little as
possible"*): `dial::scale_for(layout)` puts its rim (`DIAL_OUTER` 1.40 at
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
They are drawn beneath a dark hub plate (`HUB_R` 0.64, a dome's light toward
screen-up, an engraved inner ring) holding the turn number (0.26 of the
dial's drawn diameter, 16–56 px, fixed digit cells). The five stones stand
at 0.875, the nearest one found by bearing rather than a loop over five.
While the table moves the hands live: a highlight runs out along each blade
every 5 s, the tips' light breathes, a spark circles the arrowhead — all off,
not frozen, under reduced motion or still ambient effects (`/state.dial.effects`;
`the_dial_s_lights_stand_still_when_the_table_does`). Uniforms are written
only on change; the arrival lights fade on the shader's clock. Reduced motion
puts the hands at their targets at once. Measured at six seats at rest (30
frames), the two shaders swapped in one process (`dev-reload`), interleaved:
1708 × 938, GPU 275–279 ms/s with v7's, 271–275 with dial-v2's (the stones
found by bearing pay for the rest); 844 × 390, 92–97 against 96–97 (+2 %).
Process CPU at rest is unchanged (19.6–21.6 % against 19.8–24.8 %, two
binaries interleaved). Under reduced motion two screenshots of a table at
rest 2 s apart are byte-identical; an ungated clock injected into the tip's
breathing changes 1 948 pixels of the face. `/state.dial` adds `scale`, `radius` (the rim, table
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

This section supersedes the older descriptions of the cloth, weather overlay,
and information panels inside the mat below.

## The wire view

A client cannot run the layer system, so `PublicObject` carries **projected**
characteristics (name, P/T, types, colours, keywords), not the printed card.
An anthem, a clone, or an animated land arrives already resolved.

The label beside a Class permanent starts at Class level 1 and updates when
its designation changes. A higher level remains visible through a change of
type or face. The detail label identifies any level counters separately.

Stun counters are named on the same label, in full at both sizes ("1 stun
counter"): they are why a tapped permanent stays tapped (CR 122.1d), and the
counter chip carries ±1/±1 alone (report 01a23845, 03.12.2026). An effect
that keeps a permanent tapped without a counter, such as Ojutai, Soul of
Winter's "doesn't untap during its controller's next untap step", an exert
or a Paralyze, comes as `PublicObject::does_not_untap` (view 115) and is
labelled "Doesn't untap" ("Enttappt nicht"), before the counters. The flag
is the untap step's own reading for the controller's next untap step, so the
label goes away with the step it held.

Hidden information is unrepresentable rather than merely omitted: library
contents have no field, another seat's hand is a count, and a face-down
permanent's `card` is `None` for anyone not entitled to look. `library_tops`
contains a publicly revealed top card (Courser of Kruphix) or the current top
card its owner may privately inspect (Gwenom, Remorseless), never the cards
beneath it. A newly exposed top stays hidden until the cast that exposed it
finishes. Visibility alone grants no play permission: the engine's `lands`
and `cast_ways` do. A playable top land uses the ordinary land-play gesture,
including an MDFC's land face beside its spell route. Gwenom's
`CastModeKind::LibraryTopLife` is a distinct alternative-cost route, not a
normal cast of the visible front. Its chooser preserves the announced face,
modes and kicker and plans only `CastModeDesc::cost`, the remaining mana; zero
remaining mana is a valid empty plan. The life payment itself is never
converted into mana or planned a second time.

`GameStatic` (seats + print table) is sent once; `PlayerView` is a full
snapshot per change, which makes reconnects trivial.

## 2.5D

Cards are textured quads lying on a 3D table; everything a player *reads*
(prompt, hand, stack, life, threat lines) is a 2D overlay. Tapping is a
rotation, and focusing an opponent is a camera move rather than a re-layout.

The card is a rounded slab built by hand (`table.rs::rounded_card_mesh`): a
rounded rectangle carrying the printed face, with a thin wall around its edge
and no bottom (the camera never goes under the table). The wall borrows the
UV of the face vertex above it, so a card's edge is whatever colour its
border is — black for most cards, which is exactly right. `CARD_THICKNESS` is
far more than a card's real proportion, and deliberately: at any camera
distance a player uses, a true 1/50th would be a fraction of a pixel.

Under it is a **contact shadow** — one quad a little larger than the card,
carrying a painted halo that is dense under the card and gone by its own
edge. It is a child of the card, so it follows the tap rotation and the hover
lift with nothing to keep in step. It is a shape, not a cast shadow: a real
one would need the table to be lit, and everything down there is unlit on
purpose.

Neither reads at a purely top-down camera, which is why `CAMERA_LEAN` exists.
The table is read from above — a four-seat pod ring is laid out for a plan
view — but a camera exactly overhead throws away every cue that a card is an
object: the edge projects to nothing and the shadow hides underneath. About
14° off vertical is the compromise.

It was 22°, and what moved it is that a lean is paid for by the seat furthest
from the camera and collected by the seat nearest it — which is always the
player's own. Three boards laid out at exactly the same 12.0 units were drawn
450, 381 and 378 pixels wide, so the one board a player compares every other
against was the odd one out, and a free-for-all looked like a format it was
not. Halving the lean and halving `FOV` together — the same table framed the
same way, from twice as far off through half the angle — bring that spread
from 18.9% to 6.3%, and the seats that give nothing up are the opponents': it
is the player's own board that comes back to the size of theirs.
`every_seat_is_drawn_a_board_of_the_same_width` is the bound. The few per cent
left is the foreshortening of a board turned away from the camera, and the
only way to spend that is a lean of zero, which is a table of decals.

The mesh has five tests of its own, and it is worth knowing why. It shipped
once with every corner arc sweeping the quarter turn belonging to its
neighbour: the outline folded through the middle twice and every permanent on
the battlefield drew as a small bright X. Nothing caught it, because the test
that existed — `an_untapped_card_lies_flat_on_the_table` — asks whether the
*transform* is flat, and it always was. The mesh is now checked for what
actually went wrong: that the outline turns one way and closes exactly once,
that it covers the area a card of that size should, that every face triangle
faces the printed side, that the wall closes around the card facing outwards,
and that the face sits on top of the slab rather than level with it.

## The table itself

### September 2026 material direction

The current treatment is **midnight mineral cloth, aged champagne metal and
five-colour inlay**, replacing the casino-green material described in the
historical rationale below. The slab and play lanes retain their measured
footprints: a material redesign must not silently move the cards, pile
hitboxes or projected seat shelves.

`felt.wesl` adds a restrained mineral vein, brushed rail, twin engraved
circuits, inset colour segments and tooling around the firewheel.
The inlay colours stay in fixed positions; only their illumination moves.
The phase lamp remains a separate semantic light. `mat.wesl` adds recessed
corner shoulders and terminates lane rules short of the frame, and draws the
field as a shallow tray of smoked glass let into the table (`TRAY_*`): it
keeps back three tenths of the cloth's light over the whole field, so a
channel under a card is quieter than one beside the mat, and the table's
edge throws a shadow into it on the side the light comes from. That side is
read on the screen (`dpdx`/`dpdy` of the mat's distance field), not in the
mat's own space, so a seat drawn turned round is shaded like every other.
The shade is folded with the mat's light into one straight-alpha colour and
fades with the seat (`accent.w`). Both resolve
fine details against the pixel footprint rather than assuming a resolution.

The sky is graded independently: open blue daylight with warm cloud edges by
day, blue-black air and distant drifting mist at night. Daylight also raises
the mineral table’s exposure; the existing night grade is preserved. It shares the table's cool shadows
and warm accents, but **there is no full-screen colour filter on card art**.
The unlit card pipeline and the existing day/night preference are unchanged.
All decorative shader clocks use the existing motion multiplier, so reduced
motion retains the material without the travel or shimmer.

The CPU generators remain references for base colours, lane boundaries,
contrast and texture—not pixel-identical renderings of the shader's added
metalwork. Shared constants are still checked by the client camera tests.

The ledge and seat furniture share `FrontalMaterial`: recessed
mineral-leather ground, thin champagne tooling and fixed five-colour inlays.
Eleven persistent handles cover the dock, its upward info extension and eight seats; the virtual clock and
reduced-motion preference govern decorative movement. Split seat bars place
a 220px identity/life plaque beside the timeline and zone/turn status, with
an honest 871×48px minimum footprint and unchanged compact fallbacks. The
library uses an original resident sleeve with matching geometric inlays;
opening a pile follows the existing motion targets, as a hand of at most
four cards (`layout::FAN_MAX`).

At an authenticated participant's table, accepted equipment can replace the
resident sleeve and add a print under each seat's lane markings. The image
catalogue notifies the table as soon as an equipped texture finishes loading.
Every hidden card with the same visible owner uses the same texture and
finish, including library slabs, concealed permanents and spells. A control change keeps the
owner's sleeve. Turning a single-faced card over in the preview shows its
owner's sleeve. A double-faced card still reveals its authorized second face.
Text mode keeps the available public rules text on concealed battlefield objects.
Spectators, replays and seats with unavailable artwork use the resident
materials. Leaving a table releases its image handles.

The inventory, deck editor and table share the same finish calculation.
Special artwork has a warm travelling reflection near the edges. Finale
artwork adds a narrow silver-blue border and a second reflection. Reduced
motion holds both reflections still. Neither finish changes card geometry,
hit targets or lane contrast. The client receives the finish alongside
authorized artwork from the server.

An artist composes a playmat for one seat in a duel. Image coordinates
start at the top left as seen from the owner's chair. The top faces the
table centre. The name and life shelf takes about 22% of the mesh depth
outside the pictured battlefield. The native renderer measures the remaining
pane after the current arrangement, hand drawer and command strip have
determined the seat's dimensions. Image pixels stay square in that plane.
On a 1920×1080 Ring with UI scale 1, a duel seat has about 4.86:1 of
paintable space with its command strip, or 5.08:1 when that space is reclaimed.
On a 390×844 canvas these values are about 2.36:1 and 2.62:1.

With no framing metadata, a centered, uniform crop fills the entire field.
An optional focus positions the print within the seat and an optional
safe rectangle limits the crop. When a wide or narrow seat cannot fill its
pane without cutting the protected region, the edges blend into a dimmed
full-field crop from the same frame. The campaign artist can supply up to eight alternate compositions keyed by total
seats, own team size including the owner, and number of sides. In a 3v2
game, the trio uses (5, 3, 2) and the pair uses (5, 2, 2). Each unteamed
seat counts as a side. Every unmatched arrangement inherits the duel
composition. Visiting a seat or folding another seat out of view preserves
the match roster. Inventory and deck previews show the entire original image.

Under the cards, everything is generated rather than shipped:
`baylee-client-core/src/tabletop.rs` computes the felt and a
seat's mat into plain RGBA8 buffers. Three reasons, and the first is the one
that decided it: `docs/legal.md` §2 rules out WotC assets, and a fantasy
table wants exactly the kind of ornament that is easiest to borrow by
accident — arithmetic borrows nothing. It also ships no bytes (a 1024² felt
is a megabyte and a half the wasm build does not have to carry), and being
pure functions over a pixel buffer it is all testable in the renderer-free
crate, with no GPU anywhere.

The noise is a hashed value-noise fbm with fixed seeds — no `rand`, no clock
— so every player at a table sees the same grain in the same place, which
starts to matter the moment anyone screenshots anything.

**Every seat gets a zone.** A shared battlefield with no divisions is a pile;
each seat now plays on its own mat, sized from its `SeatSlot` and rotated to
face it, with three bands across it for the three lanes so an opponent's rows
can be read without counting cards. The rim carries the seat's colour: the
viewing seat is gilt, matching the firewheel's rings, so "mine" is the one
edge a player never has to look for; the others take the colours of the pie
in ring order, which makes a four-way game four distinguishable places rather
than three anonymous opponents.

That rim is also the cheapest place to answer the two questions asked on
every priority pass. A seat's `Mood` is `local` plus a `Standing` — lost,
holding priority, active, waiting — and brightness follows it: the seat
everyone is waiting for is the brightest thing on the felt, and a seat that
has lost fades most of the way out, because its permanents are gone and its
zone should stop competing for attention. `Standing` is an ordered enum
rather than three booleans on purpose: holding priority and being the active
seat are true together nine times out of ten, and drawing both would mean
adding two brightnesses and hoping.

Being the local seat is a *lift* on that scale and never a rank, which is a
change the rim fix forced. While the tint was the accent scaled by the mood,
the scale could run past 1.0 harmlessly — an accent's linear channels are all
well under 1, so a local seat holding priority multiplied out to 0.749. With
the accent in the texture the tint is neutral, the number multiplies white,
and 1.0 is a ceiling: the old 1.311 and 1.0925 would have clipped to the same
flat white and drawn "holding everyone up" exactly like "taking my turn".
`zone_brightness` is bounded at 1.0 now, and three tests hold the shape — no
mood asks for more light than white, a dimmer standing is drawn dimmer, and a
standing always outranks being the local seat, so my own idle mat can never
outshine the opponent everyone is waiting for.

In the middle of the table the colour wheel burns. It is five flames in the
arrangement every player already has in their head — white at the top and
clockwise from there — so it is orientation as much as ornament, and it
stands on the one patch of felt no seat ever plays on. Around it,
`tabletop::hearth` paints a pool of lamplight with a ring of faint arcs
and tick marks inlaid in it — one texture, because they are one thing to look
at, and because a table with nothing between the seat mats reads as an
infinite green plane however good the grain is. The pool is candlelight and
the inlay is gilt; a test asserts neither ever goes cold, since a blue light
over a green table makes colour identity a guess.

### The centre inlay

Five faceted enamel stones replace the procedural flames. They sit in the
existing engraved compass and retain the eased mana-source strengths from
`baylee_client_core::firewheel`. A slow glint and a small coloured light pool
give them depth without moving their silhouettes. Black uses muted amethyst.
The shader no longer evaluates layered erosion noise per stone; ring wear
is also bounded to the centre instead of sampled across the entire table.

The sky adds sun rays, moonlit aurora curtains and distant hazy ridges.
Day/night transitions move the celestial bodies and carry the table's
lighting, dust and soft shafts through the same eased exposure. The two
speeds remain: slow ambient changes, faster rules-driven changes. Reduce
motion freezes decorative animation; atmosphere Off removes the air pass.

Seat information uses a large life total beside a two-line identity, four
quiet count cells, and a labelled phase timeline with the current step
written above it. All remain within each seat's reserved band, including
multiplayer layouts. Only the identity wears the cloth material, avoiding
different-sized panels writing competing dimensions to the same handle.

That the rim carries the colour is true as of the fix below, and was not
before it. `tabletop::seat_mat` used to write every pixel white with the mat's
shape in the alpha channel alone, and the seat colour arrived as the
material's `base_color` — which multiplies the whole texture, so the field got
the same hue as the rim and differed only in opacity. A gilt-rimmed board was
in fact a sheet of brass. `seat_mat` takes the accent now and crossfades to it
on a shallower curve than the opacity's — the hue has to reach further in than
the ink, or the colour only ever lands where the rim is already solid and
every seat's rim reads off-white — the material carries neutral brightness,
and the
glow beneath keeps the accent because putting the seat's colour on the felt is
what a glow is for. It costs a texture per seat rather than one per table;
sharing that image is precisely what made the separation impossible.

**The lamp is atmosphere, and it took three goes to make it behave like one.**
It shipped as a twenty-unit ring with twenty-four ticks on it — the largest,
brightest, most detailed object on screen, and what the eye read was a
roulette wheel. `HEARTH_TICKS` is eight (a compass, not a clock), there is one
hairline rather than two, the pool is half as strong and the wheel's own
light is dimmer.

The third go was the size, and it is the clearer lesson: `HEARTH_SIZE` went
34 → 18 and the ring still dominated four straight photographs while its test
went on passing, because the test compared the ring against the mat's **long**
edge. A seat's mat is 18.8 units across and 4.42 deep, so an 18-unit quad's
10.8-unit ring was two and a half times the depth of a player's whole board
and passed a bound of 18.8 without trouble. `SeatSlot::mat_depth` is the edge
that matters and the bound now names it, in both directions —
`lane_height < ring < mat_depth`, wider than a row of cards and narrower than
a mat — for the same reason the felt's brightness assertion goes both ways.
`HEARTH_SIZE` is 4.5.

**The camera frames the table against the window it is seen through, not
against the window.** The HUD is not beside the battlefield, it is on top of
it: the hand bar is an overlay on the same full-window camera. It used to be
far more than that — a strip of seat tabs and a phase rail under it took 110
logical pixels off the top of every window, in every game, and both of them
said what §"Every seat's bar" now says on the seat's own mat, so `Canvas::hud`
has a `top` of zero. The rig used to be a
hard-coded twenty units aimed at the middle of the felt, and the result was
that the local seat's own mat projected *below* the hand bar — a player could
not see their own creatures, which makes every other piece of board legibility
moot. `CameraRig::home` computes the shot from `TableLayout::extent` and a
`Canvas` that reserves room for the permanent HUD. `table::frame_table`
refits the current view when the seats, focus or window change.

**A steady table** (owner, 14.12.2026). Opening, growing or folding the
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
since the owner's word of 07.10.2026 (*"The current view fits for teammates;
if it is not a teammate it should be rotated 180 degrees"*) is **Automatic**:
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

### Two costs every generated surface pays

A redesign that was shown live and turned down — a granite slab with runes
breathing on `globals.time` — measured two things that outlive the look it
was measuring. Neither is visible from the arithmetic, and both apply to any
surface this client computes rather than loads:

- **Texture size is paid on the main thread, at every duel start.** The
  buffer is built where the frame is, so it is not a memory decision: a
  2048 × 1200 slab froze a debug build for ten seconds before the first card
  was drawn. The felt and the mats are the sizes they are because of that.
- **A grain whose period falls under about four pixels is aliasing, not
  stone.** Noise frequency and texture size are therefore one decision and
  not two — raising a surface's detail without growing its buffer buys
  shimmer at exactly the angle this table is seen from.

The rest of that branch is either landed or unwanted. What was structural in
it arrived by other routes — the slab cut from `TableLayout::extent` rather
than a fixed sheet, the layout built against the canvas the table is *seen*
through, and the pod depth taken from what three lanes of cards need — and
what is left is the look itself, which was the part that was turned down. The
code is at the tag `archive/table-redesign-wip` if it is ever wanted back.

## The air over the table

Six things can be in it — leaves, mist, embers, shafts of light, fog and
snow — and **the lands on the battlefield decide how much of each**. A board
of Forests gets a leaf fall; a board of Swamps gets a fog lying in the table;
Snow-Covered anything gets flakes. It is weather in the same sense the sky is
weather: it changes no legal action, nobody is meant to read it, and a player
who never notices it has lost nothing.

The split is the usual one and earns its keep twice here.
`baylee-client-core/src/atmosphere.rs` reads the board and answers a
`Weather` — six amplitudes and a three-component grade — which is arithmetic
a test can argue with. `baylee-client/src/atmosphere.rs` and
`shaders/atmosphere.wgsl` are what is left once that is taken away: one quad
and one fragment shader.

### Reading the board

Only lands are looked at, and only the five basic subtypes plus the snow
supertype. A land with *k* basic types contributes `1/k` to each of them, so
a Tundra is half a Plains and half an Island and is still one land; snow is
counted whole and separately, so a Snow-Covered Forest is a Forest **and** a
flake source. A land printing no basic type at all — most of them — says
nothing, which is why a deck of utility lands plays under still air rather
than under a grey average of everything.

Two functions of the counts decide an amplitude, and the second is the one
that matters:

- **saturation** `1 - e^(-c/3)` on the *total* count, so the air thickens
  quickly over the first few lands and then stops. The third Forest is worth
  more than ten times the twelfth, which is a test
  (`more_of_one_land_thickens_the_air_and_then_stops`).
- **share** `c² / Σc²` per kind, which sums to one by construction. So the
  six amplitudes together can never pass the player's budget, and a
  twenty-land board is not twenty times busier than a one-land board. That is
  held over every mixture the five basics and snow can make, up to four of
  each (`the_air_is_never_busier_than_its_budget`).

Squaring the share is what makes a mono-coloured board read as *one* kind of
weather and a five-colour board read as a light dusting of everything. A
linear share would give a Forest-heavy board a permanent haze of the other
four.

### The grade, and why it cannot dim the felt

Besides the six amplitudes a `Weather` answers a **grade**: a multiplier the
felt shader applies as `under_weather`, beside `under_sky` and `under_lamp`.
The stage has no lights in it and cannot have any, so every "light" on this
table is a multiply on a surface's own colour, and this is the third of them.

Each basic pulls that multiplier towards its own hue by at most
`GRADE_REACH` (0.25) — deep green for Forest, teal for Island, ember for
Mountain, pale gold for Plains, violet for Swamp, a pale chill for snow.
**Every row of the pull table has a Rec.709 luma of zero to within 0.01**,
the largest of them being about 4e-4, so however many are mixed and at
whatever amplitudes, the felt's brightness cannot move by anything a player
could see; only its hue can. That is the owner's *ohne das Spielen zu
beeinträchtigen* turned into arithmetic rather than into restraint, and two
tests hold it (`every_pull_is_a_hue_and_not_a_brightness`, which is where the
0.01 is written down, and `the_felt_keeps_its_brightness_under_any_weather`).

The grade is a separate uniform from the sky's tint rather than being folded
into it, because the sky's strength depends on the hour and the weather's
does not.

### One surface, under everything a card casts

Everything else is painted on a **single quad**, cut to the slab's own
racetrack by `table::flat_table_mesh` and laid at `table::ATMOSPHERE_LIFT` —
0.0035 of a unit above the felt. That is above every mark belonging to the
table (a seat's mat at `ZONE_LIFT`, the glow under it) and
below the contact shadow under a card at `CARD_LIFT * 0.5`, and therefore
below the card.

The promise that follows is geometric, not a matter of taste: the quad is
blended and the cards are opaque, so the cards write depth and the depth test
rejects the quad at every pixel a card occupies. **Not one card pixel can be
touched.** A future layer that wanted to be a post-process would have to give
that up explicitly, which is the point of putting it here.

A leaf is painted rather than flown. A billboard in the air would spend most
of its life in front of a card at a camera twenty degrees off vertical; the
quad is the other way round, and the shader is handed `fall`, the direction
on the table plane a falling thing appears to travel, recomputed as the
player orbits so the weather is not painted on the lens. The parallax is real
even so: a mark drawn as though it were high in the air crosses the table
faster than one near the felt, which is the whole of what sells depth here.

### The lift ladder is the draw order, which it had never been

`TableQuad::lift` used to carry a comment saying nothing on the table was
depth-sorted. It was never true. Bevy sorts the transparent phase by
`rangefinder.distance(mesh_center) + depth_bias`, ascending — so the order
was **distance to the camera**, and a seat's mat on the near half of the
table was painted over a card's contact shadow on the far half. Nothing had
noticed because every previous overlay was small enough to sit entirely
inside one lane.

`table::sort_bias(lift)` is the fix and is simply `lift * 400_000`: it turns
the lift ladder into the sort key, so the ladder finally decides what covers
what, wherever on the table the two things happen to be. It is applied to
every blended surface down there — the mats, the table quads,
the contact shadow and the air. `depth_bias` affects **only** the sort key
and never the depth buffer, which is what makes it safe to hand it a number
that large.

### A veil and a mark are priced differently

A **veil** — mist, fog, shafts — is paid for on every pixel of the table, so
it must be cheap and it must be broad: low-frequency fbm, no per-mark loop.
A **mark** — a leaf, a flake, an ember — covers almost nothing, so it may be
expensive where it lands. Marks are drawn out of a hashed cell grid with a
travel offset; amplitude buys *count* first (a gate on the cell's own keep
value) and brightness only second, so half as much weather is half as many
leaves rather than the same leaves at half opacity.

`SHAFT_PEAK` is the one constant here that is derived rather than chosen.
Shafts are the only layer that *lifts* the felt, and the felt already sits
near the top of what `the_felt_is_dark_enough_to_read_cards_against` allows,
which leaves about 0.047 of linear headroom and puts the shaft's peak alpha
at 0.031. It is 0.025. The consequence is worth stating plainly, because it
looks like a bug: **shafts are the quietest of the six**, and a Plains-heavy
board gets the most restrained weather on the table. That is the bound doing
its job.

### What looking at it changed

The numbers above were checked live through `dev-control`, one layer at a
time at full amplitude, against the same table with the air switched off.
Measured over the felt, the veils move it by about 5 of 255 (fog, over 99% of
the cloth), 7 (shafts, 93%) and 1 (mist, in blooms at the rim, 11%); the
marks cover a few tenths of a percent of the table and are strong where they
land. Leaves at their maximum are about twenty on the whole table.

One thing failed that reading and was changed. An ember was a disc: a flat
plateau of 187 red twenty pixels across, then 64 three pixels later, then a
halo nobody could see under it. On a green felt that is a counter somebody
left on the table, not something burning. The core falls off from its middle
now and meets the halo without a step, and the halo is worth seeing. It
costs the same handful of pixels and is an entirely different object.

### The setting

`Preferences::atmosphere` is `Off` / `Soft` / `Full`, a budget of 0, 0.5 and
1.0, and it lives in `Preferences` rather than in `ClientSettings` because it
is a taste and not a machine's capability: it travels with the account over
`GET`/`PUT /settings`, beside the sky. `Off` despawns the quad outright
rather than setting six amplitudes to zero — a slab-sized blended surface is
a near-fullscreen pass every frame whether or not anything is drawn on it,
and that is the difference that matters on a phone.

`reduce_motion` **freezes** the air rather than emptying it, on the same
`MOVING`/`STILL` clock the cards, the mats and the sky use. A player who
asked for a table that holds still asked for that, and a setting that quietly
removed the weather would look like a bug in the weather rather than like the
setting working.

Nothing here is shipped: no leaf sprite, no snowflake texture, no gradient
for a light shaft. `docs/legal.md` §2 decided that for the felt and the mats
and §5 decided it again for sound; ornament is the easiest thing to borrow by
accident, and arithmetic borrows nothing.

## Eight seats

- The plate and twelve phase steps turn with the inner rim of each seat's
  battlefield (`hud/seatbar/attached.rs`). The far plate mirrors the near
  one. Floating mana faces the mat in a separate strip, so its appearance
  leaves the plate in place. The clock and life effects follow the plate
  as it moves aside for the stack and returns.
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
  (`layout::standard_board`, #264): the owner asked for every table to be
  about as wide as in 1v1, the whole table growing and the camera zooming out
  for it. On a 1728×1052 window a seat is 27.4 wide at every seat count, and
  the camera stands 44.7 units off for a duel, 95 for four seats and 186 for
  eight, where it stood 59 and 81 when a ring seat was twelve units at most. The
  players' strip (§"The players' strip, and the bar's right end") is how a
  player gets close to one of them.
- **The table packs** (owner, 08.10.2026: *"use the table space better"*).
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
  framed below them (`camera::reaches_the_top`, DESIGN-v8 §2.2's fallback),
  and from five seats one whose depth binds is framed above the players'
  strip (`camera::reaches_the_strips`: seen live, six seats stood my land
  row under it). A phone's home holds the dial's hub — the turn number —
  from four seats (`a_phone_s_home_holds_the_dial_s_hub`; at three only its
  centre, where the hub's far half turns the circle's second seat under the
  report button).
- **A live ring keeps its shape** (reports 01a27b44d4ec, 01a27b892711,
  15.12.2026). Since 13.12 a ring at play sizes every board to its busiest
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
  cards' cells held whole scrolls (§"A row that does not fit scrolls").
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

## The arrangements (DESIGN-v8)

The owner (07.10.2026): every arrangement explored in the table designs is
built and switchable live, "then everyone can set it up for themselves and
also try out what works best when". An arrangement is an arm of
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
  free table (§"The free table"), which starts from that same duel and is
  offered beside the ring at two seats too; so the switcher stands at a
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
  invariant 4 wherever it is offered. The numbers, model and live:
  `.claude/ux-table/mocks/real/real8-measures.md`.
- **Keys** (`docs/keyboard-map.md`): `P` opens the menu, which then holds the
  keyboard (`↑↓`/`W S`, `Enter`/`Space`, `1`–`9`, `Esc`); `⇧P` takes the next
  offered arrangement and flashes the pill's name for 1.2 s. Both are out of
  `Keymap::legacy()`.
- **Settings › Graphics** (device): *Tischanordnung* (the default, one button
  per arrangement, those not built yet dead with the package that brings
  them), *Tisch folgt dem Zug* (on, the owner's of 07.10.), *Dem gesteuerten
  Spieler folgen* (on; §"Playing another player's turn") and *Je Sitzzahl* (a
  stepper per seat count through *Default* and the built arrangements).
- **A board squared to my chair** (the owner, 07.10.2026: *a non-teammate's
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
  (`Canvas::below_the_pill`, §2.2's fallback: the arm pays).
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
  30/89, 8 seats 23/89 (MULTIPLAYER §C's hypothesis was 32 at eight).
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
  Spotlight's rows (DESIGN-v5 §4.2 in a side column) — the side column is
  not reserved (decided), so the Spotlight reads its parked seats from the
  strip and the Focus ring is the arrangement with chips.
- **The tear** (the owner's of 07.10.2026, on Spotlight and the Focus ring;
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
  drawn over a common point of the table (the owner's *"the incoming one
  docks only into an empty slot"*), no two drawn pieces' volumes meet, mine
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
  **on** by default (the owner's of 07.10.2026 overruled D25's off; a
  settings file without the field reads as on). The ring, upright ring and
  pods hold the overview as the active seat changes. A manual visit still
  frames the selected seat. The arc rail can bring an offscreen board into
  view and layout arrangements move the seats. Follow applies once the turn has lasted
  `FOLLOW_DWELL` (1 s; a new turn restarts the wait for its seat, so the
  house's blink-fast turns are skipped — the owner, 08.10.2026; ticked by
  `arrangement::follow_after_the_dwell`), held while a decision of mine is
  open (a bare priority grant on an empty stack is none: at a networked table
  every other seat's turn awaits me with one) or the pointer rests on a card
  of the seat shown now, never on my turn, which comes home at once; while the moved table settles a `Space` is dropped
  (`Duel::follow_settling`, cleared by `settle_the_follow` at the latest after two
  seconds, and sooner once `glide`, which leaves a flyer's endless drift out, and
  the camera are still). A seat chosen by hand holds until the next turn.
  The switch stands in Settings › Graphics and, since a report of
  30.10.2026, in the game menu too (`menu::switches::FollowSwitch`, "Table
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
- **The hand as a drawer on a phone** (WA11, the owner's of 07.10.2026;
  `client-core::handdrawer`, `hud/hand_drawer.rs`): on a phone held
  sideways the hand zone took 202 of 386 px. Shut (the default once the
  table is open; open while it is prepared under its cover, or the
  entrance waits on cards it never draws — measured: the table stood in
  `Opening` for good), the hand zone, the actions bar and every panel of
  the HUD's standing on the zone's top (`hand_drawer::rides`, read off the
  node: the players' and the pool's strips, the tray's row, the burger's
  menu, the answers' drawer, the log) stand the cards' height lower — the
  bar at the bottom edge, reachable — and the table's canvas reaches down
  to the bar (`Canvas::with_drawer` against `Duel::hand_drawn_open`,
  through `track_canvas` and `frame_table`, so the table re-frames by
  itself). A tab at the bar's top right says the hand's count and, in the
  playable gold, how many of its cards are castable; a
  tap on it, a swipe up or down on it (a third of its height), or `I`
  (`Action::HandDrawer`, out of `Keymap::legacy()`) opens and shuts it. It
  opens by itself for a question **answered from the hand** — the opening
  hand (keep, mulligan, the cards to bottom), a discard, a choice of cards
  any of which is in the hand — and goes back to what the player had once
  the question is answered; a tap while one holds it open asks it shut for
  afterwards. **Not** for a priority with something castable (decided): that
  is nearly every priority of one's own main phase, and a drawer that opened
  on each would never be shut — the tab's count says it instead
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
  `free` (§"The free table": `arranging`, `chosen`, `holding`, `seats`,
  every placement in its whole units, each seat's raise, and while
  arranging each board's `frames` — four corners, knob and middle in
  logical pixels, where a harness takes it).

## The free table

The owner (16.12.2026): *"Add a table mode, 'Free' so to speak: the entire
battlefield of each individual player can be freely resized, moved and
rotated."* The ninth arrangement, `Arrangement::Free` (*Frei*), last in the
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
  ring's home at every seat count (`the_free_table_s_home_is_the_ring_s`;
  the owner, 16.12.2026: the boards are not made smaller for a control).
  A visit a player asks for (a chip, `F`) is the pods' zoom
  (`zoom_visit`) onto the board as laid — upright, or across by the visit
  camera — read from `Duel::settled_layout`, the laid table, so
  every board keeps invariant 4's 40 px near; the follow switch does not
  visit here (`Inspection::overview`), so the table never turns by
  itself. The close-up (`inspect_table`) stays.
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

## Grouping and the token summary

Identical permanents draw as one card with a **count badge** at its
top-right corner, `×N` (#261; `cardplate::count_word` and `badge_rect`,
`badgemat.rs`, `badge.wesl` and `badge_ui.wesl`, drawn by
`card_common.wesl`'s `count_badge`). It was a pill painted over the printed
cost until #274 took everything of ours off the print; the owner's placement
was "ganz oben links an der Ecke, leicht überragend mit elevation shadow",
and since 25.09 it is "the right edge and a bit higher". So it is an object
at the card, as the strip is: since #298 the plate's figures, 0.12 card
widths tall, over their own drop shadow (`BADGE_DROP`, down and a little
right, `BADGE_BLUR`) and **no plate behind them**; one quad per merged card,
a child of the card, not pickable and not a `CardShadow`; one material per
distinct count and place on the table. The `×` is load-bearing: a bare `12`
in a corner reads as twelve generic mana.

**It stands at the card's top-right corner, in one of two places**
(`cardplate::BadgePlace`, per seat: `SeatSlot::badge_place`, from the felt
the seat's rows leave above their cards):

- **Over the card** (`Above`), where the rows leave `BADGE_RISE` (0.17) of
  felt above their cards: a duel's leave 0.19. Its body ends at the card's
  right edge and grows left with its digits, and the lowest of its shadow
  stands `BADGE_AIR` (0.01) over the card's top edge, so no card of its row
  reaches it however far the row fans, and a merged card fans like any
  other. It stays upright when its card taps (`table::Upright`;
  `keep_upright` lays it again on every frame of the turn): tapping
  moves nothing in a row, and a badge turned with its card would stand
  beside it, over the next card in a fan. Like the plate, it reads upright
  to the one looking: seen from its card's far side, its count is drawn a
  half turn round its box's middle (`BadgeParams::turned`,
  `PLATE_TURNED`'s reason), and its shadow still falls where it fell.
- **Beside the card** (`Beside`), at a ring table, whose rows stand 0.019
  apart and so cannot show "higher". Its left end stands on the print's own
  black border (`BADGE_LEFT`, so the shadow's left end is at the border's
  0.045), its top 0.008 under the card's top edge, and it grows **right**
  with its digits, off the card. It turns with a tapped card, lying under
  the tapped card's right end, in the lane's own air on that side
  (`a_tapped_card_s_badge_stays_off_the_next_row`).

- **It lies on no other card's print** (the owner, 25.09). Over the card
  that is where it stands. Beside it, the gap after a merged card (and
  after a host, for its attachment mark, §"A card lies under its host") is
  held at `layout::HELD_PITCH`, a card's span, whatever the rest of the row fans
  to: the room a tapped card after it and the badge's reach need
  (`CARD_SPAN / 2 + CARD_WIDTH / 2 + BADGE_REACH`, 1.394 of 1.397, a
  constant assertion; `the_badge_reaches_as_far_as_its_quad` holds
  `BADGE_REACH` and `BADGE_RISE` to the quads). The gap before it fans with
  the row. A row that still does not fit scrolls (§"A row that does not
  fit scrolls"). Until 25.09 a fanned row laid the badge, then at the
  top-left, on the card before it, where its cost is.
- `no_badge_lies_on_another_cards_print` holds it. It lays every badge,
  spawned as the scene spawns it, against every other drawn card on the
  table, the print being the whole card. It runs at a duel and a ring of
  eight, so at both places, and counts that both occur. Rows are 2 to 72
  cards in all three lanes, every third card merged, reaching the tightest
  fan and rows that scroll. Each row is scrolled to its start, three cards
  in and past its end. Cards are untapped, all tapped or every other one
  tapped, and one run stages a merged creature forward of its row.
  `a_badge_over_its_card_stays_upright_as_the_card_taps` holds the upright
  one at rest and a quarter, half and nine tenths of the way round.
- It grows to `×99` (`BADGE_W`) and no further; three digits are set smaller
  to fit (`badge_cap`).
- It lies at the strip's height, half a row step over its card's face and a
  step under the next card's (`a_badge_lies_on_its_card_and_under_the_next_one`).
- Nothing of it reaches past the print's border onto the art
  (`nothing_of_the_badge_reaches_past_the_printed_border`).

Until #210 the count was the job of a function (`table::stack_badge`) that
nothing called: 54 Goblins drew as one Goblin, the slab under the card was
the only cue, and a pile's depth is capped. A pile never wears a count
(`Placement::badge` is zero for it); its size is the deck under it and the
seat bar's number. The hover preview wears the same badge, because it is the
table card held up larger and the count is the one thing its art cannot say:
a UI node hanging off the card's turning frame rather than off the face,
whose node clips to the card, so it turns with the front and hides at the
quarter turn. It stands over the card (`badgemat::PREVIEW`), as on a duel's
felt. The panel is placed as though it were the badge's reach taller, so a
preview opened at the window's top edge keeps its count on the screen, and
the bubble's clip lets it out as far
(`a_preview_keeps_its_count_badge_on_the_screen`). `BoardModel::group` is
how it and `/state` find the card a pointer is on.

**A merged card is a stack** (#261: "wie ein Stapel gerendert"). It stands
on its deck: the top card at the deck's height (`stack_rise`) and the cards
under it as slabs, children of the card built by `table::sync_stack`. A slab
is a card with no print — nothing under the top card carries an image — and
the slabs alternate between the back and a lighter edge (`SLAB_EDGE_COLOR`,
twenty-odd display levels over the back), so the layers stripe.

- **A merged permanent** steps its slabs out **to the left**, each
  `layout::PILE_JOG` (0.08 card widths: the owner's "about eight percent",
  25.09) past the one above it, and shows **at most five** of them
  (`PILE_SLABS`; the owner, 25.09: "bis 5 reichen aus"). The count badge says
  how many there are. Left in the seat's own frame, tapped or not: a tapped
  card is turned a quarter about its face, so its slabs are laid again along
  its own −y when it taps (`table::pile_slab_transform`,
  `a_pile_steps_out_to_the_left_five_cards_at_most`,
  `a_pile_lays_its_cards_again_when_it_taps`). The row keeps the room they
  take (`layout::pile_reach`; §"A row stands in sections").
- **A zone pile** (library, graveyard, exile) keeps one slab per card up to
  fourteen (`stack_layers`), jogged right and left in turn and further out
  the deeper it lies, from half of `PILE_JOG` to all of it
  (`table::slab_transform`, `slab_color`).

The slabs wore the top card's identity paper while the frame had a paper to
wear, and at 0.012 a card that paper was all that showed; with the frame
gone, twenty Forests read as one Forest on a dark block until #298 widened
the jog and striped the edges (`a_pile_shows_its_layers`). In a fan a pile
lies over its neighbour as its card does: a slab has no print, only an edge.
The library stays backs all the way down, face down (CR 401.2;
`a_library_is_backs_all_the_way_down`), except for an explicitly revealed top.
That face can be previewed; the library still cannot be browsed. A changed top
stays hidden through a land's entry decisions, including a shockland's life
payment (CR 401.5).

The deck follows the count. `sync_stack` rebuilds the slabs and the
contact shadow when the count changes, and nothing when it does not — rebuilt
rather than moved, because `ground_the_shadows` remembers a flier's resting
shadow by entity. Until #274 the deck was built once, when the card was
spawned: a group of Treasures growing from two to twelve under the same top
card kept one slab under a card that had risen to stand on eleven
(`the_deck_follows_the_count`).

**Identical permanents pile from two, on any row**, cards and tokens alike
(`board::group_objects`; the owner, 25.09, #263: eight Forests and three
Llanowar Elves on a roomy board are a `×8` and a `×3`, not eleven cards in a
line). It used to wait for a row to fan, because a second Forest swallowing
the first without a count was `docs/observed-faults.md` 19; the badge and
the slabs now say what that card did not.

Three guards keep the merge honest:

- objects merge only when every visible difference matches
  (`PublicObject::summary_key`): name, card or token, controller and owner,
  status (tapped, face down, …), the projected types, colours and keywords,
  P/T and the printed P/T under it, damage, loyalty, counters, Class level, what is
  attached, summoning sickness and any granted mana. So a pile splits by
  state: summoning-sick, tapped and neither are three piles, and a Soldier
  with lifelink stands beside the plain ones
  (`sick_tapped_and_ready_are_three_piles`). `a_counter_is_never_merged_away`
  holds every member of every pile to its top card's counters, damage, P/T
  and status, and goes red with counters taken out of the key;
- objects with individual identity never merge, however identical they look —
  attacking or blocking (sent), enchanted, equipped, or targeted by the stack;
- a face-down permanent never merges: two morphs look alike to the table and
  are not alike to their controller.

**In a choice, a merged card is a pool** (#210). What the answer being built
proposes for a permanent — declared at a defender, blocking an attacker,
picked as a target, or a permanent the mana plan on offer would tap
(`board::Proposal`, from `crate::proposals`) — is part of what it is merged
on, so the proposal splits the card the way a sent declaration does (five
Forests paying `{G}` are a lit `×1` beside a dark `×4`,
`the_lit_lands_are_the_ones_the_plan_names`): three of twelve Soldiers declared at a seat are a `×3`
stepping forward beside a `×9`, two sent at a planeswalker a card of their
own again. `table::track_proposals` rebuilds the board the frame the answer
changes, whichever door changed it. A click on a merged card is
`Interaction::toggle_group`: on the undeclared card it adds the next member,
on a declared one it takes the newest back. It draws past each card's first
member (`pool_order`), because a card is drawn as its first member and
taking from the back handed the declared card a new one on every click —
measured on thirty Elves as 31, then 30, then 29, a card replaced each time.
Now both cards stay the entities they were. The first split re-centres the
row once (one card becoming two moved the `×29` from x 864 to 828 on a
duel's row), so the second click lands where the card now is, and every
later one where the second did. A declared card draws one arrow, from its
first member (`combatlines::wanted_lines` finds no card for the others);
its badge says how many it carries. `⇧`-click and `⇧E`
(`Action::ActivateGroup`, `input::activate` with `whole`) take the whole card:
`toggle_all` adds members until the choice refuses one (a full answer, a
blocker the focus cannot take), and on a card with nothing left to add it
takes them all back. Until #210 a click toggled the drawn member only, so
the second click on twelve Soldiers took back the first and the whole card
stepped forward for a declaration of one. Sent attackers still stand one
card each; merging them by defender is its own change, because blocking two
of a merged five needs a focus that walks to the next unblocked member.

**Blocking with many creatures (report 31, 12.10.2026).** *"With many
creatures it's hard to click the right ones to block."* Two answers, neither
with a rule in it. The creatures a declaration can take now wear the gold
offer light on the felt (`reach::activatable` adds this seat's creatures
`Interaction::is_selectable` names while it declares attackers or blockers;
for a block that is the creatures that may block the attacker in aim, so
the flier's one possible blocker is the one lit). `table::track_proposals`
rebuilds the board when that set moves with the aim. And the block
declaration is a named list in the drawer, as the attack declaration is
(`drawer::block`, `interaction::BlockRow`): every attacker as
"Attacker: Earth Elemental · 1 blocking" (the one in aim drawn chosen), then
"Block: Grizzly Bears → Earth Elemental" for each creature that may block
it and "Take back: … → …" for each already blocking; a row is the click the
table takes (`Interaction::toggle`), the blockers page and the attackers stay,
and the ordinary confirmation still sends.

**A creature pressed before its defender (15.12.2026).** In a five-seat
Commander game three players' attacks went to the same player, whom none
of them had picked (reports 01a27b18b198, 01a27b283da7, 01a27b2b9c9b). The
record settled it: the declarations already named that seat on the wire.
A declaration starts aimed at the engine's first defender, which at a
table of several opponents is the first of them in seat order and nobody's
choice. The players pressed the creature and then the planeswalker or
player meant for it; the press only moved the aim, so the creature stayed
at the first opponent, and two creatures pressed in turn with a defender
after each went one defender late each. A seat's plate refused the press
outright, and a seat's tab moved the camera to that seat instead, a
sudden change of view in the middle of the declaration. Now
`interaction::attack::Lead`
holds the creatures sent at an aim the player did not choose, and the next
defender chosen takes them there, through `attack::aim`, the one door
every way of choosing goes through: a planeswalker or battle on the table,
a seat's plate or tab (`Interaction::toggle_player`, which aims during an
attack as it targets during a spell, so the tab leaves the camera home),
the list's *Aim* row and the aim keys. Aiming first works as it always
did: a defender chosen with nothing waiting is the aim, and creatures sent
at it wait for nothing. A creature a defender took is placed and waits no
longer: the next creature waits anew, and a defender pressed before any
new creature is the aim and moves nothing already sent (review of
16.12.2026; it used to move the placed creature along, so a player who
sent A at one seat and then pressed another to aim B there lost A's
attack unannounced). A placed creature changes defender when it is
pressed again where the aim now is (report 24's re-press). The aim key
(`C`) walks to a defender a step at a time, so a run of its steps is one
choice and carries what its first step took to where the walk stops; a
press on a defender, or a creature sent or withdrawn, ends the run. With one
player to attack the first aim is a choice already
made and nothing waits, so a duel declares as before, report 24's re-press
included. A lead the rules keep from a defender (`AttackLimit`) stays
where it is and waits on. Undo takes a carried lead back with its aim, and
the same question asked again (a re-sent view) keeps the draft, aim and
lead with it (`Interaction::new_keeping`), where it used to put the aim
back on the first defender unannounced; once the declaration is sent
(`Duel::submit` marks it, `Interaction::mark_sent`) the same question is a
new one and starts empty. Pinned by `interaction::tests::attack_lead` and,
through the real `pointer`, `input::tests::combat`'s
`at_five_seats_each_creature_attacks_what_was_pressed_after_it` and
`an_attack_re_sent_keeps_its_draft_until_it_is_sent`.

Choices this makes, for the owner to weigh: with one player to attack (a
duel, or the last opponent standing) a creature pressed before a planeswalker
stays at the player, and pressing it again moves it (report 24). At a
table of several, a creature sent and confirmed without any defender
chosen still attacks the first opponent in seat order; a creature
pressed again where it now goes is withdrawn; and while an attack is
declared a seat's tab aims instead of visiting, so a parked board in
Spotlight or the Focus ring is reached by the seat keys (`F`, `⇧F`) then.

**The three action dialogs read alike (30.10.2026).** The owner, 29.10.2026:
unify the dialogs for targets, attackers and blockers where possible, fix
their glitches, and play them several times. Played on a dealt board
(`BAYLEE_DEV_SEAT_BOARD`, six creatures a side, Lightning Bolt in hand):

- **A chooser that wraps stays in its panel.** The answer row wrapped
  without a width of its own, so the layout measured it as one line and
  sized the panel to that; the panel grows up from the shelf, so with six
  attackers the last line hung out of its foot over the shelf's own answers
  ("Declare attack", "None") and hid them. `drawer::chooser` now spans the
  panel (`a_chooser_that_wraps_stays_inside_its_panel` lays it out).
- **Chosen is drawn, never written.** The target picked, the defender or
  attacker in aim and the seat a target list is filtered to wear the taken
  row's candle edge and wash (`ChoiceOption::chosen`), as a picked row
  always did; the three dialogs wrote `[x] ` into the label instead, and
  the seat filter said nothing about which seat was in force.
- **One page, one pair of arrows.** `choices::Page` is the one reading of a
  page for targets, attackers, blockers and damage (an asked page past the
  end is the last one everywhere), and `choices::page_arrows` the one pair
  of arrows, worded "‹ Back" / "More ›" in all four (two said "←", "→").
- **Captioned groups in all three.** The attack list stood in captioned
  groups (Players, Creatures); the block list ran attackers and blockers on
  in one wrap and now stands under Attackers and Blockers (with the page's
  range, as the attack list's creatures); a long target list stands under
  Targets, its seat filter under "Show the targets of" (the seats' chips had
  read as the list's seat rows said twice).
- **The commit leads.** The combat shelf's first answer wears the candle,
  and it was "Aim next" even where one defender or one attacker left it
  nothing to aim at. The commit ("Attack", "Block") now leads once
  something is declared, "Aim next" stands only where there are two or more
  to aim at (its key `C` moves the aim wherever there is one), then "None".
- **Words.** The incoming tally says what its number is: "steady 1: 1
  attacking, 2 damage unblocked" (it read as two creatures). A target list
  names the chosen targets only where the page does not show their row.

The board model also builds a text chip row per seat (`board::TokenChip`,
`12× 1/1 Soldier · 3× Treasure`) and a one-line threat read
(`ThreatSummary`: power ready, blockers, open mana, cards in hand), meant for
an unfocused pod at eight seats. **Neither is drawn** — measured for #210,
nothing in `baylee-client` reads either.

### A row stands in sections

The owner asked for cards grouped "mit Hirn": first in the centre, then in
two columns, then in three (#263). So each row lays its cards out in three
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
shader's `tucked_mark`). The PM, on #305: an aura nobody can see is lost
information. At a ring the row holds the cell after a host for it, as
after a merged card. The sweep pins it both ways: an attachment folded
under the threshold lights the mark, one that shows leaves it dark.
Hovering the host lays its attachments beside the preview, in columns of
two under "ATTACHED", art or, for a Role, its characteristics
(`a_hovered_host_shows_what_is_attached_to_it_beside_its_preview`).
Since report 29 (12.10.2026: *"I'd like to enlarge the card under General
Tazri"*) they, and the card underneath a copy, are drawn to be read rather
than recognised: `overlay::beside_width` makes them two-thirds of the preview
and at most a revealed card's 240 (`revealed::WIDEST`), then no wider than
the roomier flank beside the preview and the window's height allow, from the
`Normal` picture. They were a third of the preview from the table's
thumbnail, and the pointer cannot reach them to ask for more: it is on the
host, and leaving it closes the preview.

A **question about a card under its host** is not answered on the table
alone (15.12.2026: Akiri, Fearless Voyager's "unattach an Equipment from a
creature you control" offered two Equipment folded under one creature, and
the shelf said "Click what you are choosing" over nothing to click). A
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
does not until a third of each card is left (`MIN_VISIBLE_FRACTION`, 0.33;
the owner, 25.09: "at least 33% of each card stays visible"), each
section's last card whole with its air after it, and at a ring table with
the gap after every merged card and every host held whole (`HELD_PITCH`,
the room of a count badge or an attachment mark standing beside its card;
§"Grouping and the token summary").
`Lane::gaps` says which of the three a gap is (`layout::Gap`). One
division finds the pitch, since a section's air falls linearly with it. A row that cannot do that **scrolls** (the owner, 25.09, for all
three rows). It used to run on past its lane into the pile strip beside it
instead, and fanned to a quarter of a card (0.26) before that.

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
  row. An upright one over a card stays the card's preview's (#259). Over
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
  (`MARGIN_FIRST` 0.12, `MARGIN_STEP` 0.09, `MARGIN_BAR` 0.03). Both are
  the PM's call. Its colours are the blue hour's bands (`ambience.rs`). It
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

## Which ability is on the stack (and how a client names it)

Entries expand for effect text and keep short plays compact. The effect
uses the face that supplied the spell or ability, even when the tile borrows
its art from a different object. Instants and sorceries use the same
Scryfall language fallback and symbol layout as ability text. Long entries
keep their own scroll area. The stop controls can name a stack entry, and an
answer can be remembered there (§"What the client remembers").
The controls recheck the selected object and ability when activated.

The engine is free of card text on purpose, but a client still has to be able
to say *"Ondu Cleric's rally trigger is resolving"* rather than *"an ability
is resolving"*. An ability on the stack is its own object with no card of its
own, so the view carries what it points at:

```rust
PublicObject.stack_item: Option<StackItem>
// StackItem::Spell
// StackItem::Ability {
//     source: ObjectId,
//     ability: Option<AbilityRef>,
//     text: Option<StackText { face: u8, line: u8, of: u8 }>,
// }
```

`AbilityRef { card: CardIndex, index: u32 }` is the stable handle. `index` is
the position in that card's `CardDef::abilities`, so a client that knows the
card pool can map it to text; the reserved indices (`SPELL`, `ENTERS`,
`ADDITIONAL_COST`, `MIRACLE`, `SYNTHETIC`, `COMMANDER_ZONE`,
all counting down from `u32::MAX`) name the questions that are not listed on
the card, and `AbilityRef::is_listed_ability` separates the two.

A revealed miracle's trigger (rules revision 1, CR 702.94a) is on the stack as
the card's `MIRACLE` handle, whether the card prints the keyword or was
granted it (Lorehold, the Historian). Neither keyword line is the trigger, so
the row draws `Phrase::MiracleStackAbility` ("you may cast the revealed card
for its miracle cost"), and the language-model seat reads the same sentence.
Its two questions are `YesNoPrompt::RevealForMiracle`, asked of the drawing
player as the card is drawn and headed with the card's name where the client
knows it, and `YesNoPrompt::Miracle`, the cast, asked as the trigger resolves.

The same handle addresses a seat's standing answers
(`PlayerAction::SetAbilityPolicy`), which is why it deliberately says nothing
about a particular game: the client keeps *"always say yes to Ondu Cleric's
rally"* in the account's preferences and sends it into the next one.

**Getting the text is the client's job, and no text crosses the engine
boundary.** The source is codegen, and what it emits is an *index* rather than
the text: `crates/cards/src/generated_lines.rs` says, per card and per
**face**, which printed sentence each ability came from, and
`crates/cards/src/lines.rs` is the reader
(`lines::ability_line(card, face, index)`). A client then takes that sentence
from the card's text in its player's language, and a loyalty ability draws as
what it does instead of as `+1`. The text is the card's and not a printing's:
no player chooses a printing for it, and the line comes from whichever
printing in that language yields it (below, and `docs/protocol.md` §"Card
text").

Three things about it are load-bearing. It is **generated**, because the
answer is read out of the English oracle text against the compiled ability
list and a running game holds neither — `xtask` is the one place that links
both, and `codegen --check` on a developer's machine is what keeps the table
from going stale (it cannot run in CI: a runner has no card-script
reference). The unit
is a **face**, because abilities are per face (`abilities_for_face`, and a
back face never inherits) while `AbilityRef` carries no face: whoever looks a
line up supplies it, and for a stack entry that is *not* the face the source
object is showing — see below. And the English sentence *count* travels beside the index
(`AbilityLine::of`), because the index is resolved against a text the host
did not count: the client's compiled Oracle, which `refresh-oracle` can move
without a view bump. `cardtext::sentence` refuses a face whose count differs
(`a_line_counted_against_other_text_draws_nothing`) — an index merely out of
range is caught by anyone, but one that is in range and off by one is shown to
the player as precise text, which is worse than `+1`. Only the stack can meet
the refusal, because only its coordinate is the host's; the ability sheet and
the cast chooser read this build's own line table. On a refusal the stack
places the ability by its `AbilityRef` in that same table (`stack_sentence`),
so the row still reads the ability's own sentence; an entry with no
`AbilityRef` keeps its source's name. A translation that
joins two lines is no longer this guard's case: `baylee_cardtext::align`
places the printed lines against the Oracle, and one that does not pair
draws the Oracle's line.

It does not reach every ability, and the misses are honest: 485 of the pool's
500 stack-capable abilities know their sentence, and every one of the fifteen
that do not is a **trigger** — an evoke trigger printed as a keyword
line rather than as a sentence, a quoted sub-ability inside a copy sentence, a
land's "when this enters untapped" beside its own enter condition.
`cargo run -p xtask -- ability-lines` is the report that names them;
`baylee_cards::lines`' tests are the floor.

A keyword line **is** a sentence where the keyword is an activated ability,
and the card's own punctuation says which: `Equip {2}` and `Cycling {1}{B}`
print their cost on the line, and `Station (Tap another creature you control:
…)` prints only the word and spells the ability out in its reminder, colon and
all. A keyword that is a *bit* never does — `Flying (This creature can't be
blocked except by creatures with flying or reach.)` has no colon anywhere in
it. Before `lines::reminder_spells_out_an_ability` read that, the two
Spacecraft in the pool had no sentence for their only activated ability and
the sheet drew the row as "Ability 1". Echo is the one with a cost on the line
that is a triggered ability (`Echo {2}{R}{R}`), so its line is read as one and
not as an activation: on the stack that line is what says what it costs.

**A mana ability is placed and is not counted.** It was neither: a mana
ability was `LineShape::Other` on both sides of `lines.rs`, so the table held
`None` for all 408 of them and the ability sheet composed a label of its own
("Tap for {G}") out of the `ManaSource` — which is what the owner asked to
stop seeing, since the card prints a better sentence than the client can
write, in the printing's own language. `LineShape::Mana` is that shape, said
on **both** sides for the reason Karakas gives: it prints two `{T}:` lines and
only one of them is the mana, so a half-applied exclusion let the bounce
ability fit both. What it changes is only which cell the table holds, never
the denominator — a mana ability does not use the stack (CR 605.1), and
`LineShape::stackable` is the one place that says so. Two lines with the same cost are separated by what they
*make* (`lines::mana_fits`, the same job `loyalty_head` does for a walker);
Yavimaya Coast's `{T}: Add {C}` and `{T}: Add {G} or {U}` are why. The one
tap printed nowhere keeps a composed label: the CR 305.6 shortcut, which a
Bayou's text does not mention. A granted ability is printed too, only not on
the land it is granted to, and it has its own paragraph below.

**The cost column is the sentence's own head** (#212). A row draws its cost on
the left and what the ability does beside it, and both halves come out of the
one printed sentence: `abilitysheet::cut` splits it at its cost colon
(`baylee_cardtext::split_cost`: the first `:` or `：` ahead of any reminder or
quotation, with no length cap), and the head is the column, in the card's
words and the player's language: `{1}, {T}, opfere dieses Artefakt`. The
ability's own cost licenses the cut and is never drawn beside a sentence.
`AbilityOption::cost` holds only its symbols, including energy
(`{2}, {T}`, `{E}{E}`, or a walker's `{L+2}`). A head that prints a symbol the
ability does not cost belongs to some other sentence, and a head in words alone
is licensed only by a cost with no symbols, so a colon inside an effect never
passes for a cost. A sentence with
no cost colon, which is every keyword line (`Equip {1}`, `Level up {1}`,
`Reconfigure {R}`, `Station`), is drawn whole with an empty column. Only a row
the card prints no sentence for draws the ability's symbols there.

**A granted ability is its grantor's sentence** (#212). The land under a
Chromatic Lantern prints nothing about the `{T}` it was given; the Lantern
prints it, in the sentence saying lands "have" it (CR 113.10). The view names
that sentence per grant (`PublicObject::grants`, view version 31,
docs/protocol.md §"Who granted it"), and the row draws the grantor's name
over it (`abilities::grant_words`): *Chromatische Laterne* over *Länder, die
du kontrollierst, haben „{T}: Erzeuge ein Mana beliebiger Farbe."*, through
`cardtext::said` like every other sentence, so it is the player's language
where the grantor's text has arrived and the compiled English before. Both
lines and not just the sentence, because the row is on the land and the
sentence is about lands: without the name, nothing on the row says which
permanent to look at. The cost column stays empty. The engine's cost is the
granted ability's and the sentence's head is the grantor's, so no head is cut
and the sentence is drawn whole. `AbilityOption::label` is the grantor
face's English name (the fallback line, the armed shelf, the redraw
fingerprint). A grantor the view names with no sentence (nothing on its card
wrote the grant by value) is its name alone. A grantor this seat may not see
(gone to a hand or a library, face down) is an entry with nothing in it, and
the row is "Granted ability", as every grant was before. A granted *mana*
ability whose output the view states (`PublicObject::granted_mana`) is mostly
not a row at all: `abilities::pour_out` turns it into pips, which draw a
colour and no words, so the Lantern's sentence is read on a land only where
the view could not reduce the grant to colours.

**A granted trigger on the stack is its grantor's sentence too** (owner's QA
06.12.2026, #17). Sheltered by Ghosts gives the creature it enchants "ward
{2}", and when a Lightning Strike targeted that Optimistic Scavenger the row
read "Ability · Optimistic Scavenger" over the Scavenger's own Eerie trigger.
The engine puts a granted trigger (and every keyword trigger it synthesises:
ward, prowess, storm) on the stack as `AbilityRef::SYNTHETIC` of the permanent
that has it; the host sent no `rules` and no `text` for it, and
`stack::sentence::ability_sentence`'s fallback for a synthetic trigger, meant
for a card's own madness or miracle line, drew the source's whole Oracle when
it found neither. The host now names the grantor
(`gamehost::view::stack::granted_trigger`, from the stack object's
`Rider::GrantedSource`, the incarnation that granted it): `rules` is the
grantor's face, `text` its granting sentence where known
(`baylee_cards::lines::ward_grant_line`: the grant table has no line for a
static that grants a *triggered* ability, so a face that grants ward and no
other trigger names the one sentence of its compiled English Oracle that says
the word, its own ward line aside, swept over the pool by
`ward_grants_name_their_one_sentence`, which names the two faces it
refuses), and `ability` stays the permanent's synthetic handle. The row then draws the
grantor's name over its sentence, as the ability sheet does
(`stack::sentence::grantor_name`: `rules` and `ability` naming two cards is
what "granted" is on the wire), and the queued heading the sentence alone,
beside the permanent's picture. A grantor the seat may not know names nothing,
and the row its source's name alone. A permanent that prints ward names its
own `Ward {2}` line (`printed_ward`: the synthetic trigger about the one spell
or ability on the stack that targeted it), not its whole card. A host from
before this still sends the old shape, and its rows still fall to the source's
Oracle. So does a game below rules revision 1 (Tower, the Daily and Weekly
packages, training and evaluation): the host keeps the old shape there so the
trained AI sees those games byte for byte as recorded (owner, 08.12.2026).

This replaced seventeen `Phrase::Cost*` wordings of `CostPart` (`Sacrifice
this`, where the card prints `Sacrifice this artifact`) and a cut at the first
`: ` under 48 bytes, which drew Gemstone Mine's fifty-byte German cost as an
effect. `every_written_row_draws_its_printed_cost_or_its_whole_sentence`
sweeps the pool offline against the compiled English Oracle. It checks that
a row preserves the whole sentence when there is no cost colon and keeps
the printed body and reminder when there is one. The armed shelf draws the same
head (`abilities::printed_words`), and where a sentence has none, which is a
keyword line that is its own cost (`Equip {2}`, `Ausrüsten {2}`), the whole
line. The stack cuts only a walker's badge
(`abilitysheet::loyalty_cut`), because it has no cost to license any other
cut with.

**The text is asked for by card, and the English Oracle is under all of it**
(#212). `crates/baylee-client-table/src/cardtext.rs` asks `GET
/catalog/text?lang=…&oracle_ids=…` of the gateway the lobby is signed in
to, with that session and to no other host (`cardtext::TextGateway`, set by
`lobby::systems::text_follows_the_session`; the route answers a session
only, #270), about the cards the seat's view names
(`PlayerView::cards`: the hand, each public object's card and the card whose
rules it has, each stack ability's card), each card once per language, one
request out at a time, at most 500 ids in it. The key is the card and not the
printing because text belongs to the card (`docs/protocol.md` §"Card text"):
the gateway picks one printing per card and language
(`baylee_cardtext::pick`), and a copy's abilities are printed on the copied
card, which the copy's own printing says nothing about. `PlayerView::cards`
walks the same objects `prints` does, so a seat asks about no card it has not
been shown: a face-down permanent names none, and another seat's hand is a
count. Under English nothing is asked at all, because the compiled Oracle is
the English. A gateway that does not answer, or answers `400` because it
predates `oracle_ids`, is not asked again until the language or the game
changes.

A face or a row never waits on that request. `CardTexts::face` falls to
`cardtext::english` (the registry's name and cost, `pool::type_line`,
`oracle::face`). `cardtext::sentence` draws **the player's language first,
from any printing, and English last** (owner, 17.11.2026): the served
printing and the entry's `candidates` (the card's other wordings in the
language, newest first) are each placed against the compiled Oracle by
`baylee_cardtext::align`, once, when the entry is filed, and
`baylee_cardtext::localized_lines` keeps one sentence per line. A face one
printing covers (every line aligns and `verify` keeps it) is read from that
one, the served printing first; only a face no single printing covers takes
each line from the first printing that yields it; and the Oracle's own line
is drawn only where none does. So a German Mind Stone whose served wording
glued its two lines still reads its other German printings' sentences
before English. `CardTexts::face` (the hover's text face) still shows the
served printing's whole text, so a row can read a wording the face beside it
does not print. An offline duel reads English on every card until Scryfall
answers — "Fallback ist immer englisch".

The Scryfall door this replaced (`POST /cards/collection`, by printing id) is
gone: a deck names English printings, so all it could fetch was the English
the Oracle now compiles in. Its successor asks by card and language. While the
gateway does not answer (offline, signed in nowhere, or not running) and the
language is not English, `cardtext::ask_scryfall` searches `oracleid:… lang:…` for one card
the view names without text, then waits `PACE` (0.3 s: Scryfall asks for ten a
second at most, and a game is a guest there) before the next.
`scryfall::printings` sorts the answer in the catalog's `ORDER BY` and
`baylee_cardtext::card_entry` builds the entry, so it is the entry the gateway
would have served. A 404 is an answer (no printing in the language); a failure
closes this door until the next game as well. A card a gateway answers
*without* (its catalog lacks it) goes through this door too, at the same
pace, while the gateway keeps answering the rest (`CardTexts::left_out`).
A gateway that answers from an English-only catalog is not second-guessed.
The door's cache document is named `…-scryfall-2` since its entries carry
`candidates`, so a cache written before them is not read as final. The deck builder sends the same
search (`scryfall::search`) and reads the answer through the same
`scryfall::entry`, so the lobby, the game and the gateway pick a printing by
one rule: where no printing in the language translates the rules text, the
most complete local printing (#239), which is why a name-only promo no longer
hides `Basisland — Wald`. The cache is one document per language, keyed by
card and written from the whole table; an entry written before the rekey names
a printing and no `oracle_id`, and is dropped when read. Panels redraw on
`CardTexts::generation`, which moves on every filing — a count of cards does
not, since a fresher entry replaces a cached one.

**The host does the lookup, and the face is the part that is easy to get
wrong.** `gamehost::view::stack_item` fills `StackText` in, which is why a
client needs neither the card registry nor the table — `baylee-client-core`
does not link `baylee-cards` and is not going to. The face it sends is
**not** the one the source object is showing: an ability on the stack is
independent of its source (CR 113.7a), so a Sheoldred who has turned back
over while her chapter ability waits would name the front face's list, the
chapter index would land *in range* on it, and a wrong sentence would be
drawn as precise text — which `of` cannot catch, both counts being English.
The right answer is already on the object for free: `own_abilities` is the
very `&'static [AbilityDef]` slice `abilities_for_face` returned, captured
when the ability was put on the stack (CR 608.2), so `ability_face`
identity-compares it against each face's list. A copy therefore answers
`None` — it carries the *copied* card's list while its object names the
physical card — and that refusal is the point: a Spark Double drawing the
double's own sentence would be a stranger's text on the stack.

The client indexes that same face's localized text, and borrows that same
face's picture, so the sentence and the art beside it are the two halves of
one card.

**The same table answers a question that is not about the stack at all.** A
*mode* and an *alternative cost* are printed sentences too, and neither is an
ability: the whole modal ability is one block of text and what a player picks
between are the sentences inside it, while an alternative cost is a field on
the face. The engine names them `CastModeKind::Mode(i)` and `Alternative(i)`
and says nothing else — there is no label in the protocol and there could not
be — so the cast chooser drew "Mode 2" while the ability sheet beside it had
been drawing the card's own sentence since it existed. `FaceLines` therefore
carries two more arrays, `modes` and `alternatives`, read by
`lines::mode_line` and `lines::alternative_line`, and they are two arrays
rather than one because they index two different lists exactly as the two
kinds do. Both are about **face 0**, which is a fact about `cast_wizard`
(it enumerates modes out of `abilities_for_face(0)` and alternative costs out
of `def.faces[0]`) rather than about the table, so the caller states it.

**A mode is not only a spell's**, and reading it as one was the whole of a
defect. `AbilityDef::ModalTriggered` is a triggered ability whose controller
picks a mode as it goes on the stack (CR 603.3c), it asks with the same
`Pending::ChooseCastMode` and the same `CastModeKind::Mode(i)`, and it carries
the same `&'static [SpellMode]` — and the walk that writes this table matched
`ModalSpell` alone, so every one of the pool's six modal triggers arrived with
an **empty** row and drew "Mode 1 / Mode 2" over a card that prints the
sentences. Nothing said so, because an empty row is also what a card with no
modal ability has. `lines::face_modes` is the one reading of both, shared by
the walk that writes the table and the tests that hold it against the pool,
because two spellings of it is how the first one went unnoticed.

It takes the **first** modal ability on the face, and that is a contract
rather than a shortcut: `Mode(i)` names a mode and not the ability it belongs
to (the pending carries an `ObjectId` and nothing else), so a face whose modal
abilities offered *different* modes could not be labelled at all, whatever
this table held. Derevi, Empyrial Tactician is the pool's face with two of
them — one printed sentence, two trigger conditions, two `modal_triggered!`
abilities over one set of modes — and `a_face_offers_one_set_of_modes` is what
keeps that true as cards are added. The trigger's face is assumed to be 0 for
the same reason the cast options' is, and with the same latency: every modal
trigger in the pool is on a front face.

The reader is `codegen::lines::map_modes` and `map_alternatives`, and both
obey the transcoder's honesty rule — one unread clause and the card is refused
whole, because a row carrying the card's own words on the *wrong* mode is
worse than the number it replaced. A modal card prints its modes one of three
ways: as **bullets** under a "Choose one —" header, where the bullet count has
to equal the mode count or nothing is claimed; as **overload**, where the
card prints its body and a keyword line and a mode with a `cost_override`
finds the line printing that cost; or under "**choose up to one** —", which
prints one bullet *fewer* than it has modes, because the mode a player
declines with is printed nowhere at all. That third one is Ertai Resurrected,
whose declining mode is `mode!(&[])`, and it was worth a rule rather than an
exception: read as an ordinary bullet count the card is one short, and
refusing it cost its two perfectly good sentences their rows as well. Both
halves are asked for — the printing says "choose up to" *and* exactly one mode
does nothing — because either alone is a guess.

What no printing of these three covers is a choice stated **inside** one
sentence: "you may tap or untap target permanent", "put your choice of a
+1/+1 counter or two charge counters". There neither mode *is* a sentence, and
the reader refuses. Derevi, Inspirit, Flagship Vessel and Tireless Provisioner
were the first three, and they are named in a hand-written table
(`lines::MODES_PRINTED_INLINE`) rather than tolerated as a count, so that the
next card reading as unknown stops a build instead of joining them in silence.
The table also carries each mode's own words, "a +1/+1 counter" and "two
charge counters", as verbatim slices of the English Oracle sentence
(`every_inline_mode_is_printed_in_its_own_sentence` holds them against the
compiled Oracle), which is what the cast chooser draws for them (#319).

An alternative cost is printed either as a sentence — and the two
templates are themselves the discriminator, "without
paying its mana cost" being the cost of nothing and "rather than pay" one that
was substituted — or as a keyword line (`Evoke {2}{U}`,
`Evoke—Exile a white card from your hand.`), held to the single word in front
of it so that an ordinary sentence cannot fit a cost with no symbols. Every
non-mana part has to be named in the printed words (`parts_fit`), and a
sentence fitting two options, or two sentences fitting one, is refused rather
than guessed at. All 9 modal-*spell* modes and all 8 alternative costs in the
pool map, and `every_mode_and_alternative_cost_knows_its_printed_sentence`
holds both as an equality: an ability may honestly have no sentence, a mode
of a spell never can. Of the 15 modes the six modal *triggers* carry, 10 map
— the other five being Ertai's decline and the four Derevi and Inspirit print
inside a sentence — and those two shapes are asserted from the side that says
which, an effect-less mode having to know *no* sentence and the inline cards
being named, so the exception cannot quietly widen.

### Combat and table panels (September 2026)

Combat arrows use the projected life-value anchor from the seat identity,
including opposite seats and camera rotation. Object defenders still use the
actual card position. Their continuous warm core, soft halo and moving current
keep attack and block paths readable without hiding card faces.

`client-core::strike::between` reads damage-step edges, using the previous
battlefield so creatures killed by that damage still participate. A first
snapshot and repeated snapshots are silent. `combatfx` sends a tapered gold
arc for first strike and an amber one for normal damage. Reciprocal strikes
pass on opposite sides. The impact ring and sound coincide with the arriving
tip. The lunge holds the visible combat poses through contact before letting
the cards glide home or into a pile. The camera stays put.
Only confirmed hits emit sparks and lifelink can send light back. Each batch
draws up to 24 strikes within a shared limit of 64 live effects. Reduced
motion keeps a stationary fading ring. Sound respects the player's preference.

The stack, zone browser and ability menu share the table's dark surface and
gold accents. The stack's plus/minus button animates a clipped, scrollable body;
its title and count remain visible. Its fold progress survives HUD rebuilds.
The zone browser opens at 1020 × 738 logical pixels, fitted to its available
band, and its entrance does not restart when filtering or receiving artwork.
A question opens the zone browser at the centre of the table. The stack panel
leaves its centre fixed, with equal space on both sides when the window allows.
Since the panel moves freely (0.4.1) the rule is the window's centre unless
the sheet would cover the panel (reports 01a266f2, 01a2667b: a trigger order
and a stack target browser stood left of the centre beside the panel). In its
column on the right edge the panel narrows the sheet evenly from both sides,
so the centre holds (`stack::stack_clearance`). Wherever else the player put
it (`stack::placed_panel`, the room it is clamped to at every read, top down
to the most it may grow), a sheet it would lie under steps sideways by the
least that clears it, 12 pixels off the panel and the window's edges, and
keeps its size (`tray::step_aside`); where neither side has that room it stays
centred over the panel. A sheet opened by hand keeps the place the player gave
it. Asked when the sheet is built, not every frame: the panel dragged over an
open sheet moves nothing until the sheet is next built.
The ability panel has a 440-pixel maximum width and high-contrast keycaps.
Where the printed text has not arrived, a row draws its **cost** and its key
and no words at all — it never composes a category of its own. It used to, and
the owner's instruction is what removed it: *„es gibt keine sondercases,
überall steht der original skryfall text in der clientsprache — fallback auf
englisch."* Two labels for one card are two wordings of it, and only one of
them is on the cardboard.

Hand hover raises a card by 12 pixels through the existing touch spring and
keeps that card in front. A known draw travels face down from the library to
its measured hand slot and shows its face as it settles. A hand card seen
entering a public graveyard or exile travels to that pile. Flying creatures
hover and bank through their motion target. Inverse-parent transforms keep shadows flat on the
table while they bank and tap. Losing flying restores the original contact
shadow. Inspection and reduced motion stop the idle banking.

### The order of a player's own triggers

Several of a seat's triggers going on the stack at once ask their order
(`docs/protocol.md` §"The order of triggers"). The question opens the zone
dialog on its own rows (`hud::tray::triggers`), the first to resolve at the top,
with no tabs and no filter: the rows are the answer. `triggersheet::keep_up`
lays the suggestion out as the question arrives, so a player who agrees only
presses Enter, and Esc goes back to the suggestion, not to the offer.

The suggestion is `client-core::triggerorder`'s, from what is public and in the
same order every time, by three kinds of knowledge, a heavier one never undone by
a lighter: an order that wins or that avoids a loss (`outcome`, an exact search
over kinds of trigger, by life, poison and an empty library, claiming nothing past
`MAX_STATES`), what the player taught (`memory`), and rules of good play (`rules`)
read off the compiled ability (`facts`). All three speak in pairs and `plan` drops
a pair that would close a circle, so contradictions cannot hang. The line over the
rows says which pair decided. The rules, heaviest first: what gets counted comes
first, a shuffle before a look, a look before a draw, seeing more before deciding,
a source's others before it leaves, removal before a boost, the opponent hit
first, life gained first. A trigger that sets off one of the player's permanents
is read with what that does.

The teaching is pairs of abilities, `TriggerMemory` in `Preferences`, so it rides
with the account and needs nothing from a server. Only pairs the player turned
around against the suggestion are kept, a later word over an earlier one, the
newest with the most say, at most `MAX_PAIRS`. A keyword's trigger and a rule's own
have no key of their own (`sheet::key_of`), and are always asked. Settings ›
Gameplay empties it, and offers going on without asking when every pair of a
question is known, off by default; a question the teaching did not decide whole is
asked anyway.

Twins (`OrderedTrigger::twin`) side by side are one row with a count, moved whole;
*Sort one by one* splits them, and the answer lists every handle either way. A row
moves by dragging, by its arrows, or from the keyboard. Its picture is the link to
the hover preview, because a preview opened from the row would stand over the words
being read. The clock's answer is the offer, so `ledge::clock_answer` names Confirm
only while the rows stand as offered; the countdown stands beside the question
otherwise, and the sheet itself shows none.

### Answering a run of equal triggers

Hagra Diabolist and Tuktuk Scrapper ("whenever this or another Ally you control
enters, you may …") ask one target for each trigger as it goes on the stack, and
several Allies entering at once ask it several times. Four rules make that one
gesture (`recall.rs`, `client-core::interaction::series`):

- **Choosing the target is the yes.** The click on a target of a single trigger
  sends it (`answer_what_is_known`). The confirm is still asked where the click is
  more likely a slip: a target on the player's own side while others are offered,
  one that costs the player the game (`second_thought` names the reason), and one
  picked within `TOO_SOON` of the question, which is the second half of a double
  click on the one before. A spell and an activated ability keep pick and confirm.
- **"Don't" is a button** (`N`), wherever no target is an answer. An empty confirm
  sends nothing: `Space` is also the key that passes priority.
- **Equal triggers are aimed together.** How many wait is what the engine calls
  the same (`targeting.batch_count`) or what the question of their order listed
  (`recall::run::Order`), whichever is more. Every click aims the next one, the
  counter says how many have a target, and `Esc`, `Ctrl`/`Cmd`+`Z` or the row's own
  undo takes the last back before anything is sent (so does `Esc` for a spell's
  targets: one at a time, never all of them). Where hits on one target add
  up and only one is named, the confirm sends all of them there; destroying one
  artifact four times is nothing, so there it sends what is aimed, and "Don't"
  declines the others.
- **The preview says what the run comes to** (`targeting::preview`): the amount as
  the table counts it now, together with this player's own triggers already on the
  stack, and the life before and after. Every tile on the sheet carries it, the
  card's preview names the same number, and where the confirm fills the run the
  counter says what that leaves. An amount nobody can count says so.

The rest of a run is a `recall::run::Plan`: ordinary answers, each checked again
when its question comes. A target that is gone, a refusal, or another question
ends the plan and asks.

### What the client remembers

One store holds every kind of answer an ability asks for
(`client-core::recall`): yes, no, no target, a target, and "pass while it is on
top of the stack". Each is filed under the ability (`Subject`, the key the order
of triggers uses too) and for one `Span`: this turn, this game, this deck, always.
The last two are the account's (`Preferences::recall`, at most `MAX_KEPT`), the
others the session's. The older standing answers (`ability_orders`) move into it
as the settings are read.

**The client answers, never the engine.** The engine's standing answer fires before
anybody has seen the question, so it can neither look at what the answer does now
nor be stopped. The only policy sent is the pass (`Session::passes`), once a game
and only for a card the table has shown.

**It answers only the situation the player spoke about** (`recall::verdict`).
Otherwise the question stands with the old answer picked and the reason said
(`Why`): the target is gone, or several fit; an earlier trigger already destroys
it; it is on the player's own side now; the hit kills, or no longer does, or takes an
amount nobody can count; it costs the player the game; an opponent has something on the stack; the player decides
for somebody else. Giving the old answer there teaches that it holds in that
situation too. Giving another is an exception and changes nothing.

**Every answer it gives is seen, and can be taken over.** The question opens with
the answer picked on the table and the shelf naming it with the life it leaves (no
sheet: it would come up only to go again), and it goes out after a beat (`BEAT`;
`BEAT_IN_A_ROW` for the same again). Anything held down, a key, a button or a
finger, stops the clock; another target takes the answer over; `Esc` or *Stop*
silences the memory until the turn ends. A note over the table then says what was
answered and how often (`hud::recallnote`), with *Stop* and the way to the list.

**It is taught where the decision is made**: the bookmark beside the answers (`⇧R`)
goes through the spans that make sense for that answer, and the answer given then
is what is kept. A seat or an object means nothing in another game, so a lasting
answer names "your opponent" (while there is one), "you", or a permanent by its
card; where that is impossible, the span ends with the game. The stack panel's
rows edit the same entries.

**One list** (`hud::ledge::menu::remembered`, from the game menu, the note and the
stack panel) shows everything that holds at this table, passes and the taught order
of triggers included: the span can be changed, an entry forgotten, all of them
forgotten after a second press. Settings › Gameplay shows what the account keeps.

### The stack panel draws it

`hud::spawn_stack_panel` is where that stops being theory. Each entry is a
card, not a line of text: the spell's own picture, or — for an ability, which
has no card at all — the picture of the permanent it came from, borrowed
through `StackKind::Ability { source, text }`, at the face `text` names.

**The entries are not peers.** The next thing to resolve is a *full* row — a
72-pixel card, the name at 16 px over up to two lines, what kind of thing it
is and whose (`Ability · Llanowar Elves — *You*`, the seat in the slant
because it is the one word that names a person), then an arrow and a picture
of everything it points at. Everything under it is a *compact* row at about
two thirds of that: a 46-pixel card, one line of name cut to fit rather than
wrapped, smaller thumbnails, no arrow and no subtitle. The size ramp **is**
the depth cue, which is why there is no numeral beside the rows — position
already carries the order and the badge already carries the count.

**On a desktop the player moves it** (the owner, 16.12.2026: *"Gib dem
Stack die Möglichkeit, frei verschoben zu werden"*). The panel's head — the
title, the count and whose answer is awaited — is its grip
(`stack::StackGrip`; the fold button on it stays a button): pressed and
dragged, the panel follows the hand anywhere over the table, held whole
there at the height it is drawn (`stack::place::placed`): edge to edge
across, and from under the corner buttons, where its column starts, down to
its column's foot over the hand zone, whose bar and hand would be drawn
over it, and over the players' strip where it stands beside it. The release keeps the place on this device (`ClientSettings::stack_panel_at`,
beside the zone browser's and the chat window's places). A window made
smaller moves the panel inside at every read and never writes that clamp
back. A double click on the head puts it back in its column. Like the
zone browser's sheet it is not a `PointerDrag`: the overlay is rebuilt on
every hover, so `stack::stack_drag` keeps the grip's offset from a press and
reads the cursor every frame, and the drag writes only the stored place,
which `stack::room_for` turns into the panel's room for both the rebuild and
`fold_the_stack`. A press that starts on the head and ends on an entry or
the table is no click on either. In return the seats' plates no longer step
aside for it (§"Two lines, and a plate at the mat's end"). The game log, the
zone browser and the Tower drawer keep left of the panel's column while
a stack is open and the panel stands in it (`stack::stack_clearance`); put
elsewhere, it leaves the column empty and they keep their own edges. A
phone's panel is not moved: it stands where `panel_room` puts it.

On a desktop the panel is capped at 76% of the window height (`stack::panel_room`). Its body scrolls through
all entries using a bounded rendering window and height-preserving spacers:
queued rows are a fixed 82 px, and the next entry is as tall as what it
draws, at least 164 px, measured from the body (`StackBody::full_height`).
Scroll position survives hover, selection and language changes.

**On a phone the panel is shaped for the height it has** (08./09.10.2026:
at 844 × 390 it showed its head and its controls and no entry at all — its
cap was 103 px, measured against the whole hand zone, which a phone's drawer
keeps shut). `stack::panel_room` decides where it stands: on a phone
(`TableFrame::Phone`) at the window's top, left of the hand drawer's tab and
of the corner's buttons (`right` = `EDGE` + the tab's width + 8), down to the
bar where the drawer has it this frame (`fold_the_stack` follows
`Duel::hand_shown`), ending beside the players' strip on the bar (measured off
its laid-out node) — or, where that would leave it narrower than 240 px,
stopping above the strip instead. The top row takes a queued row's card, its
name cut to one line with the arrow and the targets' thumbnails on that line,
and the sentence's two-line box under them; no subtitle, since the head says
whose answer is awaited (`STACK_PHONE_FULL_HEIGHT`, about 86 px). The run button and
the hints are left off (the bar already offers "resolve the stack", with the
marked stop), and the standing answers stand under the list, shown only while
they fit whole beside a top row (`StackControls`), never cut in half. So at
640 × 360 with the drawer open the top entry is whole: name, targets, the
sentence and its bar (`phone_stack_tests`).

**The next entry's sentence scrolls; its targets never do** (the owner,
08.10.2026: *"Sometimes the effects on the stack are quite long and you
can't see the target"*). The row reads name, subtitle, the arrow and the
targets, and then the printed sentence in a box (`stack::StackTextBox`)
four of its lines tall — two below a phone's height
(`shellkit::size::PHONE_HEIGHT`) — with the whole sentence inside it. It was
a 164-px row with the sentence *cut* at four lines by a character budget,
and a two-line name over those four lines filled the row before the
targets were reached. What runs over the box scrolls under Bevy's own
scrollbar (`ledge::log::scrollbar_parts`, the panel's colours, the thumb
sized to the text and draggable), which stands only while the sentence runs
over; it is hidden, never taken out of the layout, so the text does not
reflow when it comes. The box is not pickable — it would take the row's
hover, which lights the row, previews it and answers a click on the
sentence — so a wheel over the row scrolls the box while it runs over
(`scroll::scrolls`, ahead of the hovered card's preview) and the list
otherwise; at the box's end the wheel is swallowed, as a list's is. The bar
is in the row, so a press or a drag on it is never a press on the spell
(`pointer` skips a `Scrollbar`'s lineage), and moving onto it is not
leaving the row (`pointer_hover` holds a hover while anything under the
pointer still stands for its card). With the pointer or the card cursor on
the entry, `↑`/`↓` (the stepper's keys, when no number is being chosen)
scroll a line and `PgUp`/`PgDn` (`Action::TextPageUp`/`TextPageDown`) a box
less a line. The offset and whether the sentence runs over live in
`stack::StackTextScroll`, keyed on the object, because the overlay is
rebuilt on every hover change; `stack::stack_text` stands a rebuilt box and
bar back from it and writes nothing at rest.

Selecting an entry marks a stopping point. “Resolve to selection” passes
priority until that entry reaches the top, then stops **before** it resolves.
The engine pauses standing yields at this boundary and the client also suspends
its phase autopilot until a manual action. Legal target selection takes precedence
over marking a stop. Removing the marked object also cancels the hold.

**A mark already on top has been reached** (report 01a2383b, 03.12.2026). A
player clicked their own fetchland's ability, the top entry, to read it and
then pressed the run button: the bar sent "until this is on top" for the
object that already was, `Engine::expire_holds` dropped that hold before it
began, nothing passed, and the seat was asked again — which looks like a
pass the game ignored. `Duel::stack_mark_ahead` is the mark only while
something still stands above it; on top, the button reads "resolve the stack"
again and `hold_action` sends `UntilStackEmpty`. The autopilot still stops at
a reached mark (`at_marked_stack_top`), so the stop is kept and only the
press resolves (`stack_tests`).

For the selected ability (or the top ability without a selection), "Always pass"
and Ask / Always yes / Always no edit what is remembered for it (§"What the client
remembers"), across copies of that card; an ability that asks for a target says
"No target" and, once one was remembered, "Same target". Every button in the panel is one
line of words beside its mark on a 26-px button (the owner, 16.12.2026: they
stood 47 px tall with each label broken at its longest word); a set of
choices stands side by side only where all of its labels fit the panel
(`stack::controls::in_a_row`, from `hud::text_width`), else one under
another across the panel — French and Spanish "Always ask" — and "Stop
before {card}" cuts the name to fit
(`every_label_stands_on_one_line_in_every_language`, all eleven languages). Only optional, automatable yes/no prompts and the one
target of a trigger are remembered; payments and other choices remain manual.
A pass is applied to the
engine as a seat action, which moves no journal entry, and is included in
deterministic snapshots. The engine keeps a seat's automation for the whole
game, so the client sends each pass once a game: the view its card first
shows up in (`PlayerView::cards`), or when the settings change it. An order
for a card the table has not shown is not sent at all, so the host learns
nothing about the account's other decks (#285). Explicit stops and
cancellation take precedence over standing yields.

Under the title sits one more line
the prompt slip cannot carry: whose answer the table is waiting for, from
`PlayerView::awaiting`, and nothing at all once the game is over. It read
`PlayerView::priority` until `VIEW_VERSION` 23, which answered a narrower
question than the line asks — a seat picking blockers or discarding to hand
size holds no priority, so the line went blank on exactly the questions
between two of an opponent's spells that it exists for.

**The panel is 352 px wide because 296 was not wide enough for the names.**
The name column of a queued row is the panel less the padding either side, the
row's own padding, the rail, the card and the gap, which came to 187 px —
measured against the advance widths of Inter, which the client shipped then,
58 of the 1475 faces in the pool (3.9%) did not fit that at the size they are
drawn, and a further two dozen were cut short by `fit`'s estimator although
they would have. (In the Faustina that replaced it only 3 of the 1475 overrun
that column, so the widening is not what the serif needed; it is what the
estimator needed, and that half of the argument is untouched.) The estimator is the part worth knowing about: it budgets characters at
a flat `0.52 × size`, and a real name runs anywhere between 0.41 and 0.70, so
it was wrong in **both** directions at once. Widening is what makes it safe
rather than merely luckier. At 352 the queued column is 267 px at 14 px, the
budget is 36 characters, and over all 1475 faces nothing clips and nothing is
cut that would have fitted — the longest, `Okina, Temple to the
Grandfathers`, is 245 px. The full row does not call the estimator at all: its
name *wraps*, capped at two lines by a `max_height` over a clipped node, which
is a bound rather than a claim about the pool — a printing this client has
never seen gets two lines and a clean edge instead of a third line that pushes
the queue out of the panel. If a name column is ever narrowed again, `fit` is
the thing to replace with a real measurement rather than to re-tune.

**The sentence *quotes* the card, so its mana symbols are marks and not
discs.** `{T}: Add {G}.` had been drawn with its braces, which is the one
place in this client a symbol was spelled out in letters, and the obvious fix
— `manaui::spawn_rich`, which every other surface uses — is the wrong one
here. That builds a wrapping flex row of words and discs; the name and the
subtitle directly above it are a real `Text` flow, so a third surface set by a
second typesetter would sit in the reader's eye every time the panel is open,
with looser word gaps, no kerning across a word boundary and a hand-rolled
ellipsis that no longer knows what four lines are. `manapip::inline` is the
other reader over the same brace scan: a symbol with one glyph becomes a bare
`Inline::Mark`, set as a `TextSpan` in the `mana` font at `STACK_MARK` of the
prose's size and in the **prose's own ink**, so the sentence stays one flow.
A hybrid has no glyph — it is one disc with two halves — and is quoted as the
two marks with a slash, the way the oracle text writes it.

The rule behind that is worth keeping, because it decides the next case too:
**showing a card is not quoting one.** The hover preview and the deckbuilder
*show* the card, and a printed disc belongs there — colour identity is
information a player reads off it. The stack sentence is a caption that quotes
the card's text, at twelve points in the row's muted ink, where the disc is
about ten pixels across and the mark inside it — the only part carrying "tap"
— is exactly what a disc that small takes the contrast from. Colouring the
bare mark instead would put the most saturated ink on the row in a register
that is otherwise muted, and a warm red glyph would land close enough to the
candle accent to be read as a claim about what the engine is offering — one
hue, one claim, which is the rule every other border and light in this client
already answers to. So the shape is the claim here and the grey stays. The
preview is not changed to match, and that is the point rather than an omission
— the two are almost never on screen together, and consistency *within* the
panel is the one a reader experiences.

Splitting comes before budgeting, which is the one thing easy to get backwards:
`{T}` is three characters of source and one mark on screen, so the old
`cut(block.text(), room)` charged a symbol three times over and dropped text
the row had the space for.

**A row arrives rather than appearing**: it lifts 14 pixels into place, grows
from 0.96, and its ink, its fills and its accent rail come up from nothing
over about a fifth of a second (`ARRIVE_RATE`, the same `1 - e^(-rate·dt)`
everything else in this client eases with). Three things about that are
load-bearing.

The progress cannot live in the row. The HUD is retained and rebuilt whenever
`HudRevision` changes, and *hover* is part of that gate, so a pointer twitch
mid-arrival despawns the row and spawns it again; progress kept in the entity
would restart on every one of those. It lives in the `StackMotion` resource,
keyed by `(ObjectId, is the row full)` — the shape is part of the key so that
a **promotion**, which is what a resolution looks like from the panel's side,
eases into the full row instead of cutting to it. Departure is not animated at
all, and deliberately: the object that resolved is gone from the view, and
drawing a ghost of it would be drawing something the view no longer carries.

**A promotion runs the arrival backwards, and that is the resolution
animation.** It was being drawn as an arrival — lifting into the slot from
above, which is the movement of a spell *landing* on the stack and the
opposite of what happened. A promoted row now starts `PROMOTE_LIFT` below its
place and at `PROMOTE_SCALE`, so it comes up out of the slot it was queued in
and grows, and its rail lands at `INK` and cools to `ACCENT` on the slower
`SETTLE_RATE` — still settling after the row has stopped moving, so the accent
mark is seen travelling one slot down the queue. That is "a spell resolved"
told as the movement it is, with no ghost of the object that left.
`a_promoted_row_comes_up_from_the_slot_it_was_in` asserts the *sign* of the
lift, which is the one thing that tells the two apart: the alpha ramp is
identical for both, and it carries its own counter-test — a spell that is
merely cast still drops in from above.

What is **not** there is a stagger when several rows land in one frame, and the
reason is not that the depth is out of reach: `spawn_stack_panel` walks the
stack in depth order and could bake a delay into the row on the way past, and
because the progress lives in `StackMotion` rather than in the row, re-baking
that delay onto a row already at rest would change nothing. It is the **fade**
that makes it expensive. A delay has to reach every node the arrival touches,
and `Arriving` is built at nineteen places in `hud/stack.rs` — or `StackMotion`
holds seconds instead of progress and every one of those nodes remaps it. The
panel's own fade and slide already cover a panel going from empty to populated,
so this is "not worth it today" and not "impossible".

The *other* direction of that key change is carried across instead of eased,
which is the case the panel is most often in. A spell landing on a stack that
already had one demotes yesterday's top to a queued row — a new key for an
object that has been there all along — and seeded like an arrival it would
fade in beside the newcomer, so the player would watch two spells land when
one did. `ease_the_stack_in` therefore seeds a new `Entry(id, false)` at
rest whenever `Entry(id, true)` was being tracked in the frame before;
`a_row_that_steps_down_does_not_announce_itself` holds it, and
`a_row_that_is_promoted_still_arrives` holds the asymmetry.

The card picture is faded by a **veil**, not by an alpha. The art is a
`MaterialNode` on a material shared with every card that looks the same
(`a_look_is_shared_by_exactly_what_looks_the_same`), so an alpha written there
would fade the player's hand along with it; an absolutely-positioned child the
colour of the empty slot fades exactly this one card and costs one node.

And every faded node says *which* colour it fades. `Node` requires a
`BackgroundColor` and a `BorderColor`, so a line of text carries a transparent
background whether it draws one or not — a system that wrote whichever colour
it found multiplied that transparent black's alpha back up and gave every
label in the panel an opaque plate. The first live shot of the panel was eight
of them where the words should be, while every arithmetic test passed;
`fading_a_label_does_not_give_it_a_plate` is the test that would have caught
it.

**A row is a card, so it answers a click like one.** This is the one place the
panel was unfinished rather than merely plain: a duel stopped dead on a
`ChooseTargets { options: [200], min: 1 }` whose only option was a spell on
the stack, and there was no way on either device to say it. The pointer found
nothing — every node in the panel carried `Pickable::IGNORE` except the
66-pixel picture inside the row — and the keyboard found nothing either,
because `cursor_grid` was built out of the *board* and the stack is not on the
board. The model had always allowed it: `Interaction::toggle` takes "a
permanent, a card in a zone, or a spell on the stack". Both halves are wired
now. The **row** carries `HandCardVisual`, so a click on the picture, the
name or the printed sentence goes through `activate_card` and lands on
`toggle_group`, which for anything but a merged table card is `toggle` —
nothing earlier in that chain is ever true of an object on the stack — and the picture inside it is `Pickable::IGNORE`, because a pickable
child would take the row's hover for itself and the row would never light.
`cursor_grid` gains the stack as its last row, which is the topmost, because
the panel is drawn highest. `a_click_on_a_stack_row_answers_the_question_it_was_asked`
goes through the real `pointer` system and the real message rather than
calling `toggle` by hand, and `the_card_cursor_reaches_a_spell_on_the_stack`
is the keyboard's half.

What a row then says about itself is the hand bar's grammar, unchanged. A
spell the pending question would accept wears the same `ACCENT` halo a card in
hand wears, at the same three weights — 0.70 offered, 0.85 offered and
hovered, 1.0 chosen — out of the same `hand::halo`, because "the rules accept
this as an answer" is one claim and a player must not have to learn it twice.
It goes on the **picture** and not on the row, which keeps the row's own teal
honest: the rail marks a *slot* and is a bar, the halo marks an *object* and
is a glow around a card, so a counterspell aimed at the top of the stack reads
as "this card, in this slot" rather than as a louder slot. Hover is the row's
own ground one step lighter — `PANEL_HOT` for the full row, alpha 0.62 for the
second, 0.30 for a row that rests at nothing — and it is built into the tree
rather than animated by a `Feel`, because `ease_the_stack_in` writes that same
`BackgroundColor` for as long as a row is arriving, and two writers with
different opinions about the alpha would fight for a quarter of a second every
time a spell is cast. The overlay is rebuilt on every hover change anyway.

`devctl`'s `/state.cards` reports the stack as a third zone beside `table` and
`hand`, read off the `StackRowCard` marker. It is not a convenience: a driver
could read `interaction.pending`, see a `ChooseTargets` naming object 200, and
have no way at all to find object 200 on the screen.

The resolution happens in `baylee-client-core`, not in the renderer:
`BoardModel::from_view` turns each `TargetRef` into a `StackTarget { what,
name, art }` by looking the object up through `PlayerView::object`, which is
the one place that has the view. A `TargetRef` alone is a handle; a panel that
wants to *show* what is being targeted needs a name and a face, and doing that
lookup once, testably, without a GPU, is the whole reason the split exists.
Player targets keep `name: None` deliberately — seat names live in
`GameStatic`, which the board model has never carried — so the renderer spells
those out and draws them as a chip rather than as a rectangle pretending to be
a card.

Two consequences worth knowing. A target's art is added to
`BoardModel::required_images`, because a spell can point at a card in a
graveyard that nothing else on screen is drawing. And an ability whose source
has already left the battlefield (CR 113.7a) has no picture to borrow: it
draws as a name with an empty plate, never as a missing entry.

### And the hover writes it out in full

The panel abbreviates on purpose — a queued row draws no sentence and a full
row cuts one to `STACK_SENTENCE_LINES` — so **the hover is where the whole
sentence is read**. `hud::slip` hangs a sheet of parchment under the preview's
card carrying that one sentence entire: the player's own printing, in the
player's own language, with `{T}` and the pips as marks and the reminder text
in the same quieter slant the row uses.

Four decisions in that, and each is easy to get backwards.

**It is the bubble and not the row.** §8.2 of the redesign already made the
preview "the only place rules text is read at size", and a second such place
inside the panel would be two answers to one question. It also has a concrete
failure: the overlay is rebuilt on every hover change, so a row that grew
under the pointer could push the pointer out of itself, which changes the
hover, which rebuilds the row collapsed — a two-frame oscillation that
`pointer_hover`'s grace window would not suppress, because the pointer really
has moved relative to the tree.

**It is the sentence and not the card.** A card prints several abilities and
the stack holds one; `stack_sentence` already resolves which. For a *spell* it
is the cast face's whole rules text, because on the stack the object **is**
its text about to resolve — the stack is the one zone where "what does this
card look like" is never the question. The exception is the text face: when
the player has asked for it (`FaceCtx::always` — the held modifier or
`prefer_text_view`), the face is the slip and the sheet is not drawn. Asked
about the *choice*, never about `preview_face` having returned something: a
constructed face is also what fills in while art is in flight, which is the
ordinary case offline, and is exactly the case where a card scan with English
rules text on it looks as though this already worked.

**Paragraphs are split before `split_blocks` is asked, not after.** A card
prints paragraphs and `card_face::split_blocks` does not say where they ended:
it splits on the newline and on a reminder's brackets alike and hands back one
flat list. Drawn flat, Aminatou's three loyalty abilities came out as
`…oben auf deine Bibliothek.−1: Schicke…`, with the second one starting in the
middle of the first one's last line — the first thing the live shot showed. So
the printing is cut on `\n` first and each paragraph handed to `split_blocks`
on its own, which is then exactly the reminder split a paragraph wants. Each
becomes a `Text` of its own, `SLIP_PARA_GAP` apart, and the wipe stays **one**
veil over the whole page: the ink is meant to arrive down the sheet in one
movement, not once per paragraph. An ability on the stack is one sentence and
therefore one paragraph by construction, which is why only the spell branch
splits.

**The progress is a resource.** `SlipWash`, for the same reason `StackMotion`
is one: hover is part of the HUD's rebuild gate, so the slip is despawned and
respawned by the very pointer movement that opened it. The nodes are spawned
**at rest** and `wash_the_slip_in` runs after `sync_overlay` to take the ink
back off — a rebuild after the wash has finished therefore draws nothing dim,
and one mid-wash re-attaches where it was. Walking down the panel re-inks the
sheet without rebuilding it: the ground restarts only when there was no slip a
frame ago.

The wash itself is three stages, and the middle one is the only thing in this
client that is not an exponential. The sheet comes out of the card's foot at
`ambience::FEEL_RATE`; the ink fades up at the same rate under a veil whose
edge travels down the page **linearly over a duration**, because an
exponential wipe rushes the first line and crawls through the last and reading
order is the whole reason the wipe exists; and the ink lands a quarter of the
way back towards the sheet and dries to its own colour on the stack panel's
own settle rate. Wet ink is lighter and browner. Legible at about 200 ms,
finished at about 450, and `reduce_motion` collapses all of it to a sheet that
is simply there, written, on the first frame.

Two smaller things the sheet costs. It is part of the bubble's *size*, so it
is resolved before `preview_art_size` is asked how large the picture may be —
a card sized to the window with a sheet hung under it would put the sheet off
the bottom of the screen. And the resize handle is measured from the card's
foot rather than the bubble's, or it lands in the middle of a sentence.

What is deliberately **not** here: a hint on the queued rows that there is
more to read. The hover is the invitation and the full row's ellipsis is the
honest sign; a glyph saying "more" on six rows at once would be the wall of
text the ramp exists to prevent.

## Animated event sleeves and playmats

The [collection](client-lobby.md#the-advent-calendar) and table use one
authorized representation per download. A RIFF WebP contains a static VP8 or
VP8L poster and at most one animation, either an AVIF sequence in `BAV1`
or a silent HEVC MP4 in `BHVC`. The digest covers that entire file.
Both Central and the home gateway must supply a rendition that is in the
[approved inventory](dev/media.md). The client checks the independent
approval and the received bytes before parsing the poster or animation,
including on cache reads. Missing approval leaves the ordinary design in
place. The inventory includes only opaque SHA-256 values for private art.
It confers no ownership, access to a table, or right to open an asset.
Third-party card images and player avatars have separate validation paths.
On the first media job the client tests embedded synthetic frames on a worker.
Hardware AV1 selects the primary file. Only a working HEVC decoder without
hardware AV1 requests alternative metadata, then the selected file. Without
either accelerator the client uses the primary file and software AV1.
The inventory and match keep their canonical item metadata, while transfers,
cache entries and texture reuse use the chosen file's digest. Every page
requires authorization. A failed transfer or a later decoder failure never
triggers a second codec download. Mobile and browser builds use the poster.

On desktop, [the player](../crates/baylee-client/src/lobby/advent/assets/motion.rs)
keeps the poster in the original Bevy image. It selects visible designs within a
sixteen-stream budget and uploads at most 5.2 million pixels per render.
The [render system](../crates/baylee-client/src/lobby/advent/assets/motion/upload.rs)
takes ownership of the batch and writes directly into matching GPU textures
after asset preparation. Playback avoids per-frame asset clones and UI
invalidation. Stopping, reduced motion and suspension restore the poster
with one asset event. Each stream holds at most one ready frame and one
spare upload buffer. When the display lags, the decoder advances up to eight
samples per demand and copies only the last. When decoding itself takes
the whole frame interval, it resumes with a single sample to bound catch-up.
The [decoder child](../crates/baylee-client/src/cosmetic_frames.rs) receives
only media bytes on its pipe. Each frame is requested explicitly, has a
deadline and carries tightly packed 8-bit 4:2:0 samples, optional full-size
alpha and a two-bit colour tag. The parent determines every length from
the verified track and poster and rejects unknown bits. A single compute
dispatch converts the due images into pitched RGBA and writes them into
the original sRGB textures. The worker converts on the CPU if compute
is unavailable. The container is
limited to 16 MiB, each side to 2048 pixels, the area to two million pixels
and each pass to 300 frames and ten seconds. A malformed or unavailable
animation leaves the still usable.

For private acceptance runs, point `BAYLEE_E2E_COSMETICS` at an absolute
directory with `Sleeve.webp` and `Spielmatte.webp` outside the checkout.
`cargo test -p baylee-avif --test cosmetics -- --ignored` checks both
eight-second, 30 fps loops using the shipping decoder. The dev-control
`local_cosmetics` test uses offline gallery and table fixtures. Keep its
captures private alongside the original assets.

## Images and memory

Keyed by printing id — no API call is needed to render a board.

**A token is the one thing on the table with no printing**, and for a long
time that meant it had no picture: `card` was `None`, so the board model
asked for nothing, the renderer fell back to drawing the card's own face, and
a Soldier was a flat white rectangle with its name across it. An `ImageKey`
therefore names an `ImageSource` — a `Print` or a `Token` — and a token's id
is the one the engine already stamps on the object (`PublicObject::token`,
whose doc says it exists for exactly this). What it resolves through is
`TokenDef::scryfall_id`, a printed token card chosen per token in
`baylee-cards/src/tokens.rs`, and the choice is deliberate: the picture
carries the token's printed text, so a 4/4 Angel with flying may not wear the
art of the 4/4 Angel with flying *and vigilance* that most sets print.

**Where a token's picture comes from.** One door, `baylee_cards::tokens::picture`
(which `tokenart::of` is): a token's own `TokenDef::scryfall_id`, else, for a
token a reader generated (whose `generated_tokens.rs` row only codegen writes
and which therefore never carries one), the row
`baylee_cards::tokens::printings` holds for its ledger id. That table
(`crates/cards/src/tokens/printing_rows.rs`) is written by
`cargo xtask token-pictures --write`, never by hand: it holds every generated
token against the token printings MTGJSON's deck archive lists and keeps
only an exact match of name, card types, supertypes, subtypes, colours,
power, toughness and a rules box of exactly the token's keywords and the
printed sentence `tokens::ability_text` keeps for each of its abilities; of
several such printings the newest product's, except that two definitions of
one and the same token share one printing. A token with an ability that has
no sentence on record is never matched, nor one whose every candidate
differs; the tool lists each with its reason, and rows once written stay
(a run only adds). The first run
matched 60 of the 223 generated tokens; the rest keep their text face, which
a wrong picture would be worse than. The local card catalog is not a source:
it keeps no colours. The table's tests hold that every row still names a
generated token by its own name, that every id is a canonical UUID, and
that no two different tokens wear one printed card (`docs/legal.md`
§"Pictures for generated tokens", §"Pictures for tokens with abilities").

Two consequences of putting the lookup on `TokenDef` rather than in the
client. It is a `resolve` **parameter** and not a process-wide cell, because
`baylee-client-core` does not link the card registry (the `manaplan` /
`manasources` seam) and because a cell set on one path is already a known
fault — `ART_BASE` is that, and `docs/observed-faults.md` entry 2 is where it
is written down. And the same parameter shape then took the second source
that has no printing.

**A copy is drawn as the card it copies**, and the view says two things at
once for it. `PublicObject::card` is the *cardboard*: a copy effect assigns
characteristics and never a printing — CR 707.2 lists the copiable values,
CR 109.3 lists the characteristics, and art is in neither — so a Clone is a
Clone in every zone it visits. `PublicObject::name` is the *projection*, and
that is what the player is looking at. Reading the first under the second drew
a Clone with "Llanowar Elves" written beneath it, which is a card that does
not exist; a token some copy effect made was worse still, carrying neither a
print nor a registry token id, and drew as a coloured rectangle with a name
on it.

The handle both have is the name, so `board::Registry` is what a board model
is handed to turn one back into a picture — the second thing it cannot answer
for itself, beside the lane widths, and the same shape `resolve` already used
for `token_art` one paragraph up. Its `named` closure is
`baylee-client`'s `cardart::named`, which answers `board::Wears`:
`Card(index, face)` for a card in the pool, `Token(id)` for one of
`baylee_cards::tokens::ALL`, `None` for a name neither table prints.
Three details decide whether it is right:

- **The answer only counts when it disagrees.** A permanent copying nothing
  answers with its own card, so the disagreement between what the registry
  says the name is and what the object *is* is the test for a copy, and
  `board::art_of` asks it of every permanent rather than looking for a flag no
  view carries.
- **A registry token is asked about its own name, by id.** It is the one arm
  that cannot compare handles, and the paragraph on copies of tokens below is
  why.
- **The face travels with the index.** A copy of a transformed permanent takes
  the name the *back* is printed with, so the lookup answers `(index, face)`
  and a card the table is showing the back of is not drawn front-up.

What it does not do is pick the *printing*. There is none to pick: a printing
is not a characteristic, so codegen's reference printing is as true a Llanowar
Elves as any other. An exact printing would need the view to carry what the
permanent copies, which is a `VIEW_VERSION` change and gamehost's to make —
`docs/observed-faults.md` entry 16 is where that half stays open.

**And the same judgement says so on the card.** Drawing a copy correctly means
the board no longer admits that it *is* a copy, which is the fault the entry is
actually named for, so `board::worn` — the disagreement, factored out of
`art_of` — also answers `board::provenance_of`: `Printed`, `Token` or `Copy`,
one value of three, which is what makes the last two exclusive. A token some
copy effect made is a **token**: the chit is the whole truth about it and there
is no original to go and look at, so a copy mark would promise one. A
face-down permanent is `Printed` and wears nothing — its `card` is `None` for
the same reason a token's is and is not the same fact at all, and `is_token`,
which was that field, called every opponent's morph a token for as long as
nothing read it.

The mark is a **crest** at the strip's right end (#298): a square of paper,
verdigris for a token, violet for a copy, oxblood for a commander, with the
glyph printed on it — see "The card surface". It was the frame's own paper
while there was a frame (#274), and an **identity slip** under the printed
name before that: the Mana font's `ms-token` (a
squirrel), `ms-ability-copy` (two cards) and `ms-commander` on those papers,
sampled out of the same atlas the keyword marks come from. Before the slips it
was two **fixed rows** in a column in the right margin, and before those a
filled disc in the card's **top-left corner**. All three homes were on the
print. The paper is what carried the distinction even then, and it is the
whole of it at table size now; `client-core/src/cardcrest.rs` holds the
papers and the glyphs.

Proved on a running table rather than argued, in the slips' day: Llanowar
Elves, a Spark Double that entered as a copy of it and a Rite of Replication
token of it, drawn side by side — no mark, two cards, a squirrel.

The bits are `cardmat::glow::TOKEN` and `::COPY`, 20 and 21 of that word,
above the twelve bits the keyword rail rode until #274 (empty since; the
numbers stayed so the WGSL `GLOW_*` constants did not move). `glow_of` reaches the registry itself here
rather than being handed it — the opposite of the seam one crate down, and
deliberately: this crate links `baylee-cards`, and all three of its callers
would otherwise pass the same closure to get the same answer, which is three
chances for a card in the hand bar to disagree with the same card on the
table.

**And the copy's own card stands beside its preview.** The mark says *that* a
permanent is a copy; the little card at the preview's foot, captioned
`Phrase::CardUnderneath`, says of what. `board::original_of` asks
`board::art_of`'s answer rather than `worn`'s: the card underneath is offered
exactly when the picture being drawn is not the object's own. That is the same
set for every copy the registry can name, and it is the right answer for the
one it cannot — a copy of something no lookup resolves is drawn as its own
card, and a second copy of that same picture beside it would explain nothing.
A token has no cardboard to offer and is `None` on the first line.
`hud::hand::underneath_place` decides where it stands, a pure function for
`preview_place`'s reason: the preview is *already* against whichever window
edge had the room, so "beside it" is off the screen about half the time, and
on a phone there is no beside to be had at all and overlapping is the right
answer. The renderer resolves it from the view rather than reading
`CardGroup::original`, for `glow_of`'s reason one paragraph up; the field
exists so `required_images` holds the picture resident, because a hover has no
frame to spend on a fetch.

Photographed on a running table, like the mark before it: a Spark Double that
entered as a copy of Llanowar Elves, hovered — the preview is a Llanowar Elves
carrying the copy mark, and the Spark Double stands at its foot under one word.

The ask it half-answers reads, in the owner's own words, "carries the original
card as a symbol-sized card beside it, hoverable into the card preview", and
*beside it* has two readings this has not chosen between. Beside the permanent
**on the felt** is a second card entity in the scene, placed through
`sync_scene` and `Motion` like everything else down there, plus a hover path
that previews an `ImageKey` where today it previews an `ObjectId` — scene and
HUD work, no shader. **On** the card face is a second texture binding on
`CardMaterial` and both card shaders, which is a material change and the
fallback-closing kind of decision a commit has to state. Beside the *preview*
is the third reading and the one shipped: it is the cheapest, it answers the
question the ask is about, and it commits to neither of the others.

**And a copy of a token is a copy too.** The seam used to know one table. A
permanent copying a **token** — a Clone on a Soldier — projects a name no card
is printed with, so the lookup answered `None`, which is the same answer it
gives for a permanent copying nothing: the table drew a Clone, wearing no
mark, with "Soldier" written under it. `board::Registry` is the widened seam
and `board::Wears` is what it answers — `Card(index, face)` or `Token(id)` —
so one judgement covers a copy of either, and `cardart::named` asks the card
table first because a card printed with a token's name is what a player would
mean (`no_token_is_named_after_a_card` says the pool has no such card today).

The second lookup is the interesting one, and it is `tokenart::name`. The card
arm compares **indices**, because a name and an index are the same handle in a
pool where no two cards are printed alike — `7a7da76` is the test that says
so. Two *tokens* are printed alike: `ALL` holds a 1/1 and a 2/2 Shapeshifter,
a name answers with the first of them, and a token compared against that
answer would be judged a copy of its own twin and drawn as it. So a chit is
compared by the name its own **id** carries, which is the one asymmetry
between the two arms of `worn` and the reason `Registry` carries two closures
rather than one. What is left is the tie itself: a *copy* of either
Shapeshifter is drawn as the 1/1, because a projected name is the whole of
what a copy carries and two tokens with one name are one name.

Photographed on a running table: a Jasmine Dragon Tea Shop made a 1/1 white
Ally, a Spark Double entered as a copy of it, and the hover draws the Ally
token's own printing with the copy mark top-left and the Spark Double at its
foot under one word. One thing to read there and not mistake for a fault: the
type line says "Token Creature — Ally", because a preview of a copy draws the
copied *printing* and that printing is a token card. The permanent is not a
token, and the mark in the corner is what says so — the copy mark, not the
token disc.

**Where the bytes come from is one process-wide setting.** By default the
Scryfall CDN; when `GET /auth/config` says `art_cache`, the gateway's own
mirror instead (`images::use_art_base`, and `docs/protocol.md` §"Card art" for
the route). A setting rather than a parameter, deliberately: the places that
turn a printing into a picture include pure helpers in the deck builder and the
lobby preview that have no resource to read, and threading a base URL through
all of them would spread the knowledge instead of containing it. It is told
rather than guessed, because a gateway with the mirror off answers 404 for
every printing and a client that assumed wrong would draw a table of
constructed faces.

The gateway is asked at sign-in, so a client launched straight into a game with
a `SeatTicket` (`dev-table`) never asks
and keeps the CDN. That is the correct fallback rather than a gap: the pictures
still arrive, they are simply not the gateway's copies.

**Both schemes have to be registered.** A scheme with no asset source does not
fail the way a missing file does: the request never leaves, the load never
settles, and `textures::Failure` never hears about it. The table draws
constructed faces on grey slabs and looks like a slow network. A native client
registers both through its own reader (below); a browser gets them from bevy's
`http` and `https` cargo features, which only the wasm build turns on.
`textures`' `a_card_picture_can_arrive_over_either_scheme` is what stops the
pair being trimmed to one — because a development gateway is
`http://127.0.0.1:28766`, so `https` alone means every picture disappears the
moment a client signs in and adopts the mirror, while an unsigned-in client on
the CDN goes on looking perfectly healthy. That asymmetry is what made it look
like a card bug for a week.

**A native client fetches art through its own reader (#250, `artreader.rs`).**
Bevy's `web_asset_cache` kept its cache in `.web-asset-cache` under the
*working directory*, and `save_to_cache(..).await?` failed the load after a
download that had succeeded (bevy_asset 0.19.1, `io/web.rs`). A macOS app
started from Finder or the Dock runs in `/`, so every card drew its text face
and the log said only `No such file or directory`. Measured: the same binary
and config drew no art started from `/` and all of it from any writable
directory. `ArtReaderPlugin` now registers the `http` and `https` sources
before `AssetPlugin`, and:

- caches in `$XDG_CACHE_HOME/baylee/art` when that is set, else
  `~/Library/Caches/baylee/art` (macOS, iOS), `%LOCALAPPDATA%\baylee\art`
  (Windows), `~/.cache/baylee/art` elsewhere, and the app's cache directory on
  Android. It never uses the working directory;
- treats the cache as optional: a read or write that fails is one `WARN` per
  operation and error kind, and the downloaded bytes still load;
- names a cached picture by the SHA-256 of what is drawn, the URL's path below
  its base (`images::art_path`, the printed back's two shapes made one), and
  writes it to a `.part` that
  is synced and then renamed into place, so a crash cannot leave half a JPEG
  that fails to decode on every later launch;
- asks only under `https://cards.scryfall.io/`, `https://backs.scryfall.io/`
  and the art base in force (`images::art_base`, which is the gateway mirror
  after sign-in). Anything else, and any path containing `..`, is refused with
  an error naming the host before a request is sent;
- follows no redirect, and a non-success answer (a 3xx among them) is an error
  and never a picture, since a redirect could leave the allowlist;
- sends `baylee-client/<version>` as its User-Agent, gives up connecting after
  10 s and on the whole request after 30 s, reads at most 16 MB, and trusts
  certificates the way the system does (`platform-verifier`, as bevy's reader
  did).

A cache that bevy's reader left in `<repo>/.web-asset-cache` is simply no
longer read: pictures are fetched again, once, into the new place. So it went
with the cache's own old names, the hash of the whole URL (until 04.11.2026):
they cannot be turned back into a path, so they are fetched again, and the fill's
next listing removes them, since nothing reads them and they would eat the
budget. The new names end in `.jpg`, which is how a listing tells them apart.

**A gateway answers for its own table only (owner, 07.11.2026).** A gateway may
answer any valid picture for a printing, and a hostile one would, so nothing it
served is drawn anywhere else. Scryfall's own answers lie on one shelf
(`art/shelf`), which the fill writes and every gateway may read, and a mirror's
lie on a shelf of its own (`art/shelf/mirrors/<digest of its address>`). A picture is
looked for on Scryfall's shelf first, then on the mirror's. Two gateways download
the same picture twice; that is the price, and it is accepted. Pictures filed
before this say nothing of where they came from, so they are cleared at the next
start and fetched again. Card text works the same way: its documents are per
language and gateway (`card-text-<lang>-<digest>.json`), or Scryfall's alone
(`card-text-<lang>-scryfall.json`), and changing gateway starts over from that
gateway's.

**The cache fills itself in the background on a desktop (owner, 04.11.2026).**
`client-core::cachefill` decides and `crate::cachefill` does: a few threads of
its own, the HTTP and the disk. It fetches what the deck builder and the table
will ask for before they ask, so a first scroll through the pool and a first
hover find their pictures on disk.

*What it fetches*, read off what a draw reads: every card in the compiled
registry, the ones this build does not play yet too (owner, 02.12.2026: the
builder lists them and a player looks them up; until then it was
`Coverage::Implemented` only), at the printing a row that picks nothing shows,
in two rounds. First `small`, front and back, which is what a row and the table
draw. Then `normal`, which is what a preview and the card window draw.
The common printed back is fetched once at `normal`. Each round starts
with basic lands, then cards this build plays (`Source::playable`), then the
rest, each in the builder's own list order (`Sort::Name`). Printed tokens
and emblems follow in both sizes. They use the table's printing IDs, and
several tokens sharing a printing require only one download per size.
Pictures of those objects and of reverse faces count in the file total,
while each card contributes just its front to the round's card count.

The former default of 2 GB could stop a download partway through the
second round. The percentage counts files while the limit counts bytes.
At 13.6 kB per thumbnail and 97 kB per preview (one sample), 28 000 fronts
alone need about 3.1 GB. File sizes vary, and mirror shelves use part of
the same allowance. The test
`the_default_covers_the_current_pool_backs_tokens_and_emblems` checks the
actual compiled pool and reports an estimate without contacting the CDN.

Left out, with the reason. `GET /printings` and `GET /pool` are a gateway's, and
none of the fill reaches a gateway, so the builder's first opening still waits
for `/pool` as it did. `GET /catalog/text` is not read by the builder at all,
which takes its text from `/pool`. A card's other printings are many times as
many pictures, for a dialog opened now and then. Those printings and deck
art bands load on demand. Objects without a known printing keep their
locally drawn face.

*It goes straight to Scryfall*: `cards.scryfall.io` and `backs.scryfall.io`,
signed in or not, and so also at the front door. No fill traffic reaches a
gateway, the fill shows no session, and its URLs are built from ids the client
holds, so there is no call to `api.scryfall.com` either. That works because the
name of a cached picture does not depend on the host: `cachefill::plan_with_extras` builds
with the functions a draw uses, `artreader::fill_one` is the reader's own
allowlist, `download`, limits, User-Agent, `key` and `store`, and the mirror's
path is Scryfall's. Its bytes go to the file and no further: nothing is decoded
and nothing is uploaded, which is why the frame never feels it.
`the_plan_holds_what_a_row_a_preview_and_the_table_ask_for` holds the join
against the real row, preview and print-table code, and
`a_picture_filled_from_the_cdn_is_drawn_after_sign_in_with_no_request` fills a
cache from one server on loopback and draws every picture under another's
address, asking neither. A client started on a seat ticket has no lobby and
fills nothing, and neither does a `dev-control` build, because a harness's run
has to stay measurable and a driver must not start bulk traffic.

*What is wanted goes first, and nothing is in front of it.* A wanted picture goes
as it always went: no queue, no pace, no slot. It only tells the fill it is on
its way (`Courier::wanted`). The fill starts nothing while one runs and for
750 ms after the last, and a fill request already running gives way between two
16 kB reads of its body and goes back to the head of the queue. Measured on
loopback, the fill's requests taking 150 ms and a wanted picture 30,
`a_running_batch_adds_almost_nothing_to_a_wanted_picture`: a wanted picture took
31.9 ms with nothing running and 31.5 ms beside a running batch, the worst of
seven 31.5 ms. Thirty wanted pictures at once beside a fill all reach the server
within 13 ms of each other (`wanted_pictures_have_nothing_in_front_of_them`).

*How fast.* `*.scryfall.io` has no rate limit (`docs/legal.md` §3), so the fill
has none either, only a cap on requests in flight, out of courtesy and for the
player's own line: 1, 2 or 3 by pace, 2 by default. Within it the next picture
starts when the last is done.

*When a server objects.* `Retry-After`, seconds or a date, keeps the fill away for
as long as it says, up to an hour. A retry or a settings change can check
the disk again but must still wait before the next request, even if a reply
arrives after its plan was replaced. A 429 or 503 that names no time costs it at
least a minute; other failures wait 2 s, doubling to 5 min, a quarter of that
stretched per client so a server coming back up is not asked by everybody in one
second. Eight failures in a row stop the fill with the reason, and a refusal
(401, 403, a redirect) or sixteen 404s in a row stop it at once. A stop lasts
until *Try again* or the next start. None of this touches a wanted picture.

*It rests.* Any `DuelPhase` but `Closed` is a table, a replay's among them, and
from that moment no fill request starts and no cache is listed, and a request
in flight gives way to the table's own pictures. It goes on by itself. A
Pause lasts for the run. Nothing about the fill is stored: on every start, and
whenever the reach changes, it lists the cache and plans around what is there
(an empty file is missing, as the reader says). The listing also clears a
`.part` over an hour old.

*Disk limits.* The background download stops at the device limit (1, 2, 5
or 10 GB) or when the volume has 2 GB left. A device without a saved limit
starts at 5 GB. Existing limits remain in force until the player changes
them. The workers check space when planning and every minute, including
pictures fetched on demand. A draw can still fetch and keep a picture.
On Windows the volume lookup handles verbatim drive paths. A temporary
file lock on the final rename allows four short retries on the worker
thread, reusing the synced file. A persistent write failure stops the fill.

*What the player sees*: Settings › Network & Gateway, device rows
(`ClientSettings::card_fill`). The switch, on by default on a desktop, because
the owner asked for it, a picture costs the player nothing a draw would not, it
rests during a game and it stops at its budget; off keeps what is there. A
browser caches for itself and a phone's data plan is not spent behind its
owner's back, so neither is offered it. Under the switch the state and its
reason, a bar, cards done of this round's, bytes, time at work, the current speed
(the last 10 s), the time left (the last minute's pace, said only while it runs)
and the cache's size against its budget (`lobby::card_fill`, written in place
twice a second, like the update card, and not read during a game); then Pause,
Resume or Try again, *Empty the cache* (two presses), and the three choices.
The bar and percentage count pictures on disk. A provider miss leaves
the bar below 100% and the control available in amber for another attempt.
Hover shows the active round, cached and planned files, pending and missing
pictures, disk budget, speed with a 24-second history, and estimated time
remaining. It indicates when a foreground image has priority. The estimate
disappears if no new picture has arrived for ten seconds. Clicking pins the
panel and shows active requests, pictures and bytes downloaded during this
run, elapsed time and free disk space where known. The panel offers Pause,
Resume, Try again or an explicit increase of a reached budget, and a shortcut
to the network settings. Increasing the limit checks the cache again and
resumes with the missing files. The panel keeps its own UI tree while the
readings and lobby update.


Board cards are fetched `small` (146×204); only the focused card is fetched
`normal`. That is the difference between ~36 MB and ~400 MB for a large table.
A byte-budgeted LRU (`TextureBudget`) decides evictions; the browser budget is
deliberately below the desktop one and the ordering is checked at compile time.

**Everything the board draws is one size, and the hover preview is the
exception.** The stack panel used to ask for `normal` — for a card it draws 66
logical pixels wide — which made a spell cast out of a hand the player was
already looking at fetch its art a second time and draw the constructed face
until it landed. `board.rs` now asks `small` everywhere; the only key at the
readable size is the one `hud::overlay` rewrites for the preview, which is also
the only place drawing a card big enough to need it.

The duel preview wears one keyboard hint, and only where it says something
about the card (owner, 12.11.2026, replacing a 34-pixel footer under every
preview that named Shift and Alt): a small pill under a card that has another
face, or a half read the other way up, naming held Shift and what it shows
(`hud::preview_keys::turn`). A card with neither wears nothing, and Alt/Option
(the alternate view) is written in `docs/keyboard-map.md` §"Mouse". The pill
uses the Shift mark on Apple platforms and a named keycap elsewhere, drawn as
simple UI geometry so a missing glyph cannot erase it. It keeps its
orientation while the card turns, is part of the preview's bounds above the
hand's action ledge (the panel is sized with its room before the card is, so
the card keeps its aspect ratio), casts no part of the card's shadow, and does
not intercept the pointer.

**The preview comes up and goes away** (owner, 12.11.2026; `hud::overlay::pop`).
It rises from the card it describes: from `motion::ZOOM_FROM` to full size on
the HUD's opening curve in `motion::ZOOM_IN`, 12 pixels short of its place
towards the card or pointer, while the shadow under it widens from a contact
shadow to the height it is held at, with a breath of moonlight round its
edge. When the pointer leaves, it sinks back towards the card over
`motion::ZOOM_OUT` and is then gone. One preview handed straight on to the
next card (the pointer running along a hand) does not open again: that is one
panel showing another card. The opening's clock is a resource
(`PreviewPop`), so a preview rebuilt while it opens carries on from the pose
it had; a leaving preview's nodes are handed over by the rebuild
(`PreviewLeave`) instead of being swept, and give up their bounds, their
resize handle and the pointer. Only nodes move and only the shadow changes:
nothing is drawn on the print and the print is never faded (`docs/legal.md`
§3). With `reduce_motion` the preview stands and goes at once, and a preview
at rest is written by nothing (`a_preview_at_rest_is_not_written`).
For a double-faced card, including one in hand, Shift requests the reverse of
the selected printing. Both faces retain that printing's language and finish.
This inspection gesture does not change the card's state on the battlefield.

**A card is shown the way it is read, and a picture is a picture of its
card** (owner, 13.10.2026). A rules face is not a picture: an Adventure cast
as its Adventure, a split card's right half, a prepared spell and a flipped
card are face 1 of one piece of cardboard, so `ImageKey::of` /
`Face::of_card` draw them from the front and only a card in
`baylee_cards::sides::has_back_image` reaches Scryfall's `back` shelf (the
client installs that table with `images::know_second_pictures`). Scans are
always portrait, so `sides::quarter_turns` (generated with the sides table,
from the layout and the type line) says how each face is turned to be read:
a split card or a Room `[1, 1]`, a battle `[1, 0]` (its back is an upright
creature), a flip card `[0, 2]`, an Aftermath card `[0, 3]`. The duel's
preview, the deck builder's hover preview and the card window stand such a
picture in its reading (`flip::Reading`): one lying across gets a landscape
box and is turned into it; under Shift a card whose halves read differently
rotates to the other half instead of showing a back, and a split card, whose
halves read alike, does not move; a card with a back still turns over, and a
battle turns from sideways to its upright back. The frame keeps its box, and
a card turned across it is scaled to fit (`flip::fit`); `reduce_motion`
snaps. A constructed text face is never turned, and the table and the stack
draw every card as it lies.

That preview reads a size nothing else does, and it asks at the instant the
pointer arrives — too late to fetch. So `Preload` warms `normal` for the local
hand and the local command zone: the two zones the preview can point at that
the rules keep small (a hand is about seven cards, CR 514.1; a command zone at
most a pair). A battlefield has no such bound, and eighty permanents at 1.3 MB
each would spend the whole browser budget on a convenience and then thrash it —
so hovering a permanent still fetches on the spot.

**What is drawn during that fetch was the wrong thing.** `wants_face` answers
"is this key's art here yet", and with the answer "no" the preview drew the
*constructed face* — the text card, which reads "Rules text unavailable"
wherever the catalog is not wired up. So hovering an opponent's land produced
a paragraph of apology for as long as the download took, every single time,
which is a worse picture of a card than a slightly soft one. The preview now
falls back to the `small` art the board is already holding for that same
permanent: `stopgap` is taken only when the big key has *not* arrived and the
small one has, the full-size fetch is still started (asking is what starts
it, so a preview that settled would never sharpen), and `CardLook` is built
from whichever key is actually being drawn — a look naming one texture beside
a handle holding another would hand the same material two different images on
consecutive frames. The constructed face keeps its two real jobs: the
modifier held, and a card whose art is nowhere at all.

**Two things in that path could not recover, and both were invisible.** The
preload queue was built on the first frame a view existed — when the
battlefield is empty and every printing but the player's own deck is still a
hole in `GameStatic.prints` — and never again, so nothing a seat *earned*
during the game was ever warmed. And `CardTextures::failed` had no way out at
all: a printing asked for before its print entry arrived was recorded as failed
and stayed that way, so an opponent's land could draw as a blank rectangle for
the rest of the game. The set now records *why* (`Failure::Unresolved` vs
`Failure::Load`), and the two come back by different routes because different
things change their answer: a new print table forgives an unresolvable printing,
because a print table is the only thing that can resolve it; a failed fetch is
retried on a timer, three times, four seconds apart.

That second one was very nearly shipped as permanent, on the reasoning that a
URL which answered with nothing would answer the same way next time. **The
measurement says otherwise.** One offline game recorded two load failures while
a plain `curl` of all 194 printings of both decks returned 200 for every one of
them — the fetches were transient, and a transient failure believed the first
time is a card drawn blank for the rest of the game, which is what the player
reported. The attempt count is what keeps the other case honest: a printing
whose art really is gone costs three requests in a game, not one every four
seconds forever. The unresolvable path also logs now; it was the silent one,
which is the whole reason all of this hid.

## The card surface

Art is the texture; the *finish* is the shader. One material
(`cardmat::CardMaterial`, one WGSL file shipped inside the binary with
`embedded_asset!`) draws every card, because a board of three hundred
permanents can afford one pipeline. What the rules and this client say about
a card stands on objects of their own, each with a material of its own.

### The print fills the card

**Nothing this client *paints* lies on the print (#274), and since #298 the
print is the whole card.** It is the owner's rule and Scryfall's: their image
terms ask that a card image is not covered, cropped, blurred, tinted or
stamped, and the artist's name, the collector line and the © line run along
the print's bottom edge — exactly where the keyword rail and the
power/toughness plate used to lie, with the ward bands tinting the rest of
that strip (8.2:1 contrast down to 2.6:1 under shroud, measured in #270).
#274 answered with a frame: the print scaled into a window and our paper
round it. The owner did not want the frame (#298: "I really do not like the
new gray cards border. Maybe just remove it?"), so the print fills the quad
again, 1 × 1.397 card widths, edge to edge, and what the frame said stands
on objects of its own:

- **The strip** (`cardrail::Strip`, `marksmat.rs`, `label_strip`) lies on
  the art along the seam between the art and the type line, as a lifted
  object with its own shadow, and carries the card's **label** from the
  left: the counters' chip, the keyword marks and the identity crests ("The strip says what the card does in combat", below).
  The owner's okay for a wider strip carrying all of that is recorded in
  `docs/legal.md` §3.
- **The plate** stands at the card's bottom right, where the print says
  its power and toughness: beside the printed box over the black border,
  on the card's own foot in a fan, upright under a tapped card ("The plate
  says what the card *is* in numbers", below; `docs/legal.md` §3).
- **The count badge** stands at the card's top-right corner: outside it,
  over the top edge in an ultrawide duel and beside the right edge
  elsewhere, or grown onto the corner where it must to be read ("Grouping
  and the token summary"). On the battlefield it is drawn larger than on
  the preview where its room allows (the owner, 16.12.2026: *"Mach die xN
  auf den Kartenstapeln auf dem Battlefield größer"*): beside the card the
  whole badge — body, figures, shadow — grows from the printed border at
  the card's top edge into all of `cardplate::BADGE_ROOM`, the room the
  held cell after a merged card leaves past a tapped neighbour and a tapped
  card leaves under its own right end (`cardplate::table_badge_scale`,
  `table_badge_rect`; the material draws the count's own quad,
  `BadgeMaterial::on_table`, and the table stretches the one badge mesh to
  it). That is 1.34× for a count of one figure, which piles mostly are, and
  about 1.01× for two and three, whose body already filled the room. Over
  the card (an ultrawide duel) it stays as it was, since its rows leave it
  `BADGE_RISE` of felt and no more; an attachment mark stays as it was;
  the preview's badge and a pile's number beside its zone keep their own
  quads (`only_the_battlefields_count_is_drawn_larger`).

  **Readable at every seat count** (the owner's option A, 16.12.2026). The
  room alone left a ring's figures two or three pixels tall. So beside its
  card a count grows on until its figures stand `cardplate::TABLE_FIGURE_PX`
  (10 interface pixels) tall on the screen, measured each frame off how
  long one width of its card is drawn through the camera as it stands
  (`table::size_the_counts`, `CountSight`; a camera going round or a
  resized window lays it again, and at rest nothing is written). Grown past
  its room it lies wholly on its own card's top-right corner, over the
  cost: its right end on the card's right edge, its top on its top edge, no
  wider than the card and no lower than the art's foot, or than the strip's
  shadow where the card wears a strip (`cardplate::table_foot`,
  `table_badge_most`) — so it reaches no other card, tapped or not: a merged
  card holds the cell after it, and what lies under the card lies under its
  badge too (`no_badge_lies_on_another_cards_print` runs every table with
  the badges grown as for a card a few pixels wide). Where the card is
  drawn too small for the floor even so, it stops at that corner: a ring of
  five on a 1280 × 720 window, cards about 23 px wide, gets figures of about
  8 px on a land and 7 on a creature wearing a strip, up from 2. Over its
  card (an ultrawide duel) it keeps its size: the rows leave it the felt
  `BADGE_RISE` tall, and a fanned row there lays the next card over the
  card's corner. An attachment mark keeps its size. Under a tapped card the
  plate still keeps off what the badge can reach past the edge, which a
  grown badge no longer does (`a_rings_count_is_grown_to_be_read_and_rests`,
  `a_count_on_the_table_reads_at_every_size_from_its_own_corner`).
- **The offer's light** lies on the felt round the card (`floormat.rs`,
  `floor.wesl`, `floor_light`): a quad under the card, `floormat::REACH`
  (0.10 card widths) past it on every side, added to the felt at
  `table::FLOOR_RUNG`, over the contact shadows and under every card — so
  the card covers the light's middle and the next card of a fanned lane its
  edge, which the owner accepted. The amber chase, the indigo chase, the
  armed gold and the blue will-tap pulse are the frame rim's own colours and
  motion; the material key is the four offers (`cardmat::glow::OFFERS`).
- **Protection** is a mark on the strip (hexproof, indestructible and shroud
  were appended to `MARK_ORDER` as slots 12–14, the index being the wire and
  the atlas cell), and a **border** round the card is its glance
  (`shellmat.rs`, `shell.wesl`; the owner, 13.10.2026: "nicht mehr
  3D-Kuppel, nur schöner animierter schlanker Rand", replacing the
  darksteel rim, the domes of glass and defender's brick wall of #298).
  Indestructible, defender, hexproof or shroud, protection and ward each draw
  one layer of a slim band standing round the card from `RIM_RISE` (0.010) over its face
  down to the felt, `shellmat::border_margin` out (`BORDER_BASE` 0.02 plus
  `BORDER_LAYER` 0.03 a layer, 0.05 for one, capped at 0.14 for four or five), nested inside
  out in that order (`shellmat::Ward`; shroud swallows hexproof, as the
  strip's marks do). One mesh per layer count and one material per set of
  keywords, so a card wearing five is one draw. Each layer is told apart
  by its pattern and its motion as well as its colour (`shell_common.wesl`'s
  `ward_layer`), so a player who cannot tell the hues apart still can:
  **indestructible** a steady golden rim, rounded across, with one glint
  going round it every twelve seconds; **defender** a wall of slate-grey
  stone blocks (`BLOCK` 0.11 along the edge) with dark joints, still, as a
  wall is, and grey so it is never taken for the offer's gold on the felt;
  **hexproof** a thin blue line with three streaks of light flowing round
  it; **shroud** a soft violet mist with no edge, drifting. **Protection**
  uses a single chain of faceted gems in the protected colours, with sea glass
  for other qualities, on a silver wire over one dark setting. A stone's
  colour fades into the silver by the edge of its own cell (`gem_reach`), so
  two colours never meet in a hard edge. Where the band is a few pixels wide,
  as the ring on the felt is, the stones run longer and the silver steps back,
  so the colours can still be read. **Ward** weaves two turquoise strands with sparks
  drifting against them. It can coexist with hexproof. `Duel::receive_view`
  refreshes `shellmat::Protections` from the public keyword bit for protection
  from black and unconditional clauses on a visible rules face, registry
  token or attached source. It respects colour word substitutions and
  recognises ward with mana, life or waterbend costs. The bands never
  change gameplay or targeting.

  **What a missing protection band does not say.** It does not say that
  the permanent is unprotected. The view carries protection from black as a
  keyword and nothing else of protection or ward, so the client reads the
  rest from printed abilities, and only those whose recipient is the
  permanent itself or the one the source is attached to. It shows nothing yet
  for protection or ward that

  - is given to a group ("all creatures", "creatures you control", "other
    Knights"), on the giver as on every recipient,
  - holds under a condition ("as long as …"),
  - comes from a spell or ability that has resolved, until end of turn or
    longer, Mother of Runes' chosen colour included. Protection from black
    is the exception, since its keyword is in the view.

  The other direction is safe: a face-down, phased-out or ability-less
  source draws no band. What may be targeted is the engine's answer alone,
  and showing these cases needs a permanent's present protection and ward in
  the view.

  The high bits in the ward word select the gem colours. Each style's fine
  particles are analytic in that same band, using the existing pixel footprint
  and clock. No particle entities or per-frame material writes. A dark hairline
  parts the layers. Under `reduce_motion` every pattern holds where it
  stands. It is blended, not added (Bevy's `Add` is premultiplied, so alpha
  0 still adds colour), and stands under the strip and the badge
  (`BORDER_RUNG`). Summoning sickness (CR 302.6) wears a wave of moonlight
  running out over the card from its middle line to `WAVE_INSET` (0.05)
  inside its edge, a real ripple on a sheet `WAVE_LIFT` (0.003) over the
  face whose crest rises `WAVE_CREST` (0.009) as its front passes
  (`shellmat::wave_mesh`, lifted in `shell.wesl`'s vertex stage). One wave
  takes `WAVE_TRAVEL` (2.8 s) and the next follows `WAVE_PERIOD` (4.2 s)
  after it, each card at its own moment from where it lies; with motion off
  it holds still most of the way out. It passes and leaves the print as it
  was (the owner, 25.09; `docs/legal.md` §3), beside the moonlight the
  card's own print breathes while it is asleep (`veil::ASLEEP`, "A passing
  state lies on the print"). Two rules hold the shells:
  - **Exactly nothing of a border or its ring over its own print.** A
    keyword lasts as long as the keyword, so it is not a passing state.
    The vertex stage hands the fragment the camera in the shell's own space
    (`get_local_from_world`), the fragment follows its ray to the card's
    face, and where that meets the print its alpha is zero, opening over
    `MASK_FEATHER` (0.012) off it (`clear_over_print`, mirrored in Rust and
    read against the shader by `the_shader_measures_the_card_this_file_does`).
    Every `return` of the fragment but the wave's carries it
    (`every_colour_but_the_waves_carries_the_mask`). It is the real camera,
    so it holds at every yaw, hover and tap.
  - **Never on another card's print.** The mask cannot see a neighbour, so
    `table::fit_the_shells` asks, after the glide and from where every card
    and the camera are this frame, whether a shell standing round its card
    would land on any other card's print (`shellmat::shell_stands`, one
    guard over a shell's profile, `border_stands` for the border's at its
    layer count). A point of the shell above another card's face lands on
    that face further along the camera's ray, by its height over it × the
    ray's tangent; so each run of the profile lands inside a hull of its
    own card grown and carried away from the camera, and the shell stands
    if no hull meets another card's face. The border falls to the felt, so
    what reaches a neighbour at its height is only its top edge's throw,
    about 0.013 at rest; two untapped cards in neighbouring rows of a ring
    are 0.0185 apart. Where it does not fit (a fanned row, a flier over a
    neighbour, a hover in a tight row), the border lies down as a ring on
    the felt, the same layers flat from `RING_INNER` (0.10, just outside
    the offer's light) out `RING_LAYER` (0.025) a layer, at `RING_RUNG`
    under every card, held flat under its card the way a flier's shadow
    is; it stands up again only with `STAND_AGAIN` (a flier's whole bob)
    of headroom. `a_standing_border_never_lands_on_another_cards_print`
    follows the real camera's ray through every point of every standing
    border, one layer deep and four, on duels at three windows, sparse,
    comfortable, full and fanned, and rings of three, four and eight, with
    and without hovers, from every shot: none lands on a print, and both
    halves of the choice are taken hundreds of times. The wave is the same
    guard over a flat profile (`WAVE_PROFILE`, `shellmat::wave_stands`):
    where it would land on another card's print it is not drawn
    (`a_wave_never_lands_on_another_cards_print`).
  A card leaving the battlefield loses its shells at once.
  **The preview wears them too** (the PM, 25.09): UI nodes hanging off the
  card's turning frame, as its badge and plate are (`shellui.rs`,
  `shell_ui.wesl`), drawing with the table's `shell_common.wesl`
  (`ward_border`, and the wave's `crest_at`, `wave_along`, `wave_glow`), so
  the layers and the moonlight are one material in two places. It always
  stands, seen from straight over the card, so the mask is the card's own
  outline (`shellui::tests::every_colour_but_the_waves_carries_the_mask`).
  `Shells::standing` lists what the preview draws, the wave then the border,
  under the card's own objects as on the table; `Protections::shells` is the one
  door both read a card's badges and summoning sickness through. The node
  is the card grown by the widest border on every side
  (`shellui::PREVIEW_QUAD`), and the panel is placed as one that much
  bigger all round (`overlay::place_around`), so a preview at any edge of
  the window keeps its border on the screen
  (`a_preview_keeps_its_shells_on_the_screen`).

- Drawn on the print: its own **finish** (`print_finish`), because a foil is
  what that printing *is* — the one exception the owner accepted — and
  light that passes over the whole card and leaves nothing behind: the
  table's lamp pool, the arrival sweep and the zone-change doors. The
  brushed **coating** every card used to wear is gone, not moved: its floor
  lifted the print's blacks from 18 to 23–26 of 255 everywhere, the artist's
  line included, and the owner took it off entirely.
- `nothing_but_the_finish_is_drawn_on_the_print` reads both card fragments
  as text and fails if anything but the finish writes the print, anything
  but light and the corner touches the colour after it, or the card still
  reads a word the frame used to (`glow`, `plate`, `chips`). The live half,
  not yet run on #298's look, is a diff with the clock paused: the same card
  rendered with every state on and then off must be identical everywhere on the print but under the strip's
  rectangle (`cardrail::quad_rect`), the badge's and the felt round it —
  including the bottom 7% of the card, where the artist and © lines are.
- The mesh is rounded at the print's own corner radius and the sliver its
  edge antialiases through is inked the edge wall's colour, which also
  covers whatever a scan's corners were photographed against.
- A text face (a card drawn from our own text) fills the card the way a
  print does, and is laid out against it: see "The text face" below.

### The text face

A token has no print, a printing's art can still be on its way, and a player
can ask for text over art (`face::wants_face`). Until #259 the shader drew
that window as a flat dark tint under the card's metal light — the owner's
"dunkle Metall-Platte" — and a lane of text tokens read as a row of holes.
Now the window is laid out and drawn as a card is:
`baylee_client_core::textface` is the geometry, the shader's `text_face`
(`card_common.wesl`) draws its parts. Bevy's `Text2d` pipeline shapes the
lines; `face::world_text` draws its glyph atlases as unlit mesh batches in
the table's 3D phase. A 2D sprite cannot draw through the table's 3D camera.
Text and original item portraits stand above `CARD_THICKNESS`, not above the
slab's bottom plane. Glyph meshes change only with layout/color/anchor changes,
share atlas materials, and disappear with their face. The bounded material
lookup retains IDs rather than keeping unused font atlases alive.
The public text pipeline runs independently of 2D-camera visibility, with two
atlas texels per fixed logical font pixel. Mesh batches live beneath a stable
child so their creation cannot invalidate the text hierarchy that produced them.
Camera movement and settled idle frames do not rebuild glyphs.

Original Tower items reuse their shop portraits and rarity settings through
`itemart` in both table and hover views. Only compiled original visible token
identities qualify. Pictures occupy unused bands; long rules, subtypes, keywords,
names and costs keep priority. A short original-item preview gets the larger
table-style illustration band only if every rule still fits at the same font
size. Passing states affect the table portrait, and reduced motion freezes both
UI and table ornament without per-frame material uploads.

A registry token's text face can be read on its own (`face::of_object`,
`token_body`): its type line says "Token Creature — Saproling" as a printed
token card does (only an object the view marks `TOKEN`: a Tower potion in the
command zone is no permanent token and says nothing of the sort); its keywords
stand as a printed token lists them ("Flying, first strike", from
`KeywordSet::printed_words`, and a rule with no keyword as "This token can't
block."); then each ability's sentence from `tokens::ability_text` (a Tower
run's own words first), one sentence said once where it covers two abilities.
Treasure, Clue, Blood, Food and the generated card tokens with abilities have
their sentences there, each quoted from the card that makes the token. An
ability no sentence is written for (Brisela's, the Empower Jace's) is counted
in a quiet line (`Phrase::TokenAbilitiesUnwritten`); a registry token never
shows "Rules text unavailable". P/T stays on its plate, as for every face.
`TOWER_SEEDLING` still has no `itemart` portrait: a portrait is
`itemart::Portrait(Goods)`, which `towerui` builds too, and a Seedling is no
`Goods`; giving it one is a change in the Tower's own code. The portrait also
keeps to the unused band rather than the text face's art box, because the
band is what gives rules text its priority (`vacant_band`).

- A dark border (`BORDER`, 0.040 card widths) inside the card, then a name
  bar, a pinline, an art box, a type bar and a text box, in a card's order.
  The foot under the text box stays empty: a print has its collector line
  there, and there is none to write.
- A bar is one line of its text plus `BAR_PAD` above and below (`bar`):
  Alegreya Sans has no line gap and its ascender and descender add up to
  1.2 em, which is also the height bevy sets a line at. The type bar's top is
  pinned on the keyword strip's seam (`cardrail::strip_bottom`), so the strip
  lies on the art box and never on the type line
  (`the_strip_lies_on_the_art_box_and_never_on_the_type_line`); the art box
  takes what the name bar leaves.
- On the table its words lie over the card's face by the keyword strip's
  share of the step to the card over it (`table::words_z`), so the next card
  of a crowded row, or the host a card is tucked under, hides them with the
  rest of the card
  (`a_covered_card_s_words_do_not_show_through_the_card_over_it`).
- No power and toughness on the table's face: a card showing its text face
  always shows its plate (`Corner::shows_plate`), which is the P/T box. The one exception is `face::world_stats`'s — an animated
  planeswalker's body, which the plate (showing loyalty) cannot say — at the
  text box's foot, right, where a print has its P/T. The interface's faces
  (hand, preview) have no strip over them and write their own numbers.

**The table sets its text large, so its bars are deep.** A table card is
about 94 pixels wide, where a print's own name is five pixels tall and
unread. The table's name is `NAME_EM` (0.11 card widths, `Text2d`'s 11 px at
`PX_PER_UNIT` 100) and its type line and cost `SMALL_EM` (0.10), so its name
bar is 0.152 deep where a print's is about 0.08. Over the pool's 2715 names
at 11 px only 71% fit the 0.770 of a line, so a name steps down once and then
breaks (`textface::fit_name`): 11 px on one line; else 10 px on one line
(83%); else 10 px on two lines broken after the last word that fits, and the
name bar takes its two-line depth (0.260). Never a third line and never
smaller: a second line that still runs over is cut with an ellipsis. The cost
is not beside the name — there is no room — but on the art box's first line,
right, where it lies on the dark art as a print's cost lies on its field.

The type line is one line always, so the text box never moves (`fit_type`):
10 px, else 9 px, and past that it gives up words from the **front**. On the
table the subtypes are the half that says something — a Soldier matters to a
tribe, and "Creature" is already said by the plate and the frame — so first
the supertypes go ("Legendary Creature — Elf Druid" → "Creature — Elf
Druid"), then the card types and the dash ("Elf Druid"), and only then are
subtypes dropped from the end, whole, with an ellipsis. A line with no
subtypes keeps its card types. Over the pool's 2745 type lines: 71.1% fit at
10 px, 5.8% at 9 px, 1.9% give up only their supertypes, 20.1% are their
subtypes alone, and 1.1% (29, "Land — Mountain Plains Swamp" → "Mountain
Plains…") lose a subtype; cutting subtypes from the end first had cost 23%
of them one, "Creature — Human Soldier" the commonest. The preview says its
whole line where it fits and else its front (`fit_type_front_in`). A supertype is known by the English word the engine prints
(`SupertypeSet::from_word`); a translated line has none the table can tell
apart and goes from the whole line straight to its subtypes.

**The widths are read off the font, before anything is laid out.** A
two-line name bar is a different face, so the fitting has to be decided when
the card's material is — not a frame later, when bevy has laid the text out
and the card would change under the player's eyes. `face::Widths` sums the
shipped Alegreya Sans Regular's own advances out of `Assets<Font>` (with
`swash`, which the mark atlas already links): exact for German names as for
English ones, and a hair long rather than short since kerning is left out. A
character the font lacks counts a full em. Until the font has arrived — an
HTTP fetch on the web — the width is `textface::average_width`, 0.420 em a
character, the Regular's mean over the pool's names, which answers the
one-line-or-two question as the font does for all but 179 of them. A face
fitted by the average is fitted again when the font arrives
(`table::ShownFace::is`,
`a_face_fitted_by_the_average_is_fitted_again_when_the_font_arrives`).

**The material draws the parts, keyed by one word.** `textface::face_word`
packs what the shader needs into `CardParams::face`: the face is on, three
hues — the bars' and the art box's two halves — and the depths of the two
bars, a byte each in 512ths of a card width (`textface::Depths`). The depth
is the one number both halves read: `Regions` places the text by it and the
shader draws the bar by it, rounded up so a bar always holds its lines. The
overlay sizes its bars by its own em, so its depths are not the table's two;
the word carries whatever they are. The material and the text come from one
fit (`table::face_now`), so when the font's arrival moves a name onto its
other number of lines the material is keyed again with it
(`the_font_s_arrival_re_keys_the_material_with_the_text`). One material per
word and state: a mono-green board is still one material.

- **Colour is the card's colours now**, as the rules have it. One colour is
  that colour; two have gold bars and an art box running from one to the
  other, left to right in the order the colours are written; three or more
  are gold; none is grey.
- **A land's bars are grey** whatever it makes, as on a printed land, and its
  art box takes the colour of its one basic land type — the type is what taps
  for the colour (CR 305.6) — or grey with none or several.
- **The bars are light and the text box lighter**: the bars' colour mixed
  0.65 of the way to a warm white, as a printed text box is, so a row of text
  tokens beside prints is not a row of holes. The art box is the same hue
  dark (0.35 at its top, 0.20 at its foot) with a faint cloth over it, the
  same weave on every card. The bars are bevelled into raised plates; there
  is no ornament, no frame art and no symbol, only geometry (`docs/legal.md`
  §2).
- **The text is dark ink** (`textface::INK`, sRGB 0.09 0.10 0.12): at least
  4.7:1 on every bar (black's, which was lifted three hundredths for it) and
  11:1 on every paper (`the_ink_reads_on_every_bar_and_every_paper`). A
  lethal number is a dark red for the same paper. The cost stands on the art
  box, which is too dark for the dark ink on a black card and too light for a
  light one on a white card (2.3:1), so it takes whichever stands further off
  the colour under it (`textface::cost_ink`). On the mid-tones the better ink
  stands between 3.4:1 (grey) and 3.9:1 (gold): over WCAG's 3:1 for large
  text, under its 4.5:1 for body text, and the cost is 10 px.
- `the_text_face_is_the_same_face_in_both_languages` holds the shader's
  numbers to `textface`'s, the hues to `Hue::tone`, and the word's shifts to
  `face_word`'s.

**The interface lays its faces out its own way** (WP6, `textface::Layout`,
`.claude/ux-b6/DESIGN-v5.md` §9). The table keeps the layout above, because
the strip lies on its art box; the interface lays no strip over a text face,
so its faces put the type line under the name and give the art box's empty
half of the card (45 % of a 308-pixel preview held a gradient) to the rules.
The layout rides the face word in bits 1–3 (`FACE_LAYOUT_SHIFT`; the table's
is zero), and `text_face` draws each part where `Regions::laid` places it.

- **A preview** (`Layout::Preview`): name with the cost at its right end,
  the type line (set and rarity at its right end where the face knows the
  printing), the **band** — 18 % of the face, the colour identity as a
  gradient, the subtype words (`textface::subtype_words`) over the keyword
  chips — then the rules, then the foot. The type line keeps its front
  ("Legendary Creature…") and gives up its end, since the band says the
  subtypes again (`fit_type_front_in`).
- **A long preview** (`Layout::Long`): rules that would be set under 16 px
  at the full band (`LONG_PX`, times the step; or the card's own size where
  that is smaller) take a band of 12 % holding only the chips, and fit again
  there; past the floor the box scrolls.
- **The band's colour** runs from the identity's colour, darkened to 0.6 of
  itself where its words begin but never under the luminance at which the
  ink reads (`band_depth`, `BAND_LUMA` 0.23), to 0.35 of the way to white
  at its right end: a white or gold band stands off its own paper, black's
  is not darkened at all, and the ink reads at 4.5:1 or more on every hue
  and every mix of two (`the_band_s_words_and_chips_and_the_foot_read`).
- **The chips are the card's own keyword lines**, split at their commas: a
  rules block with no sentence in it — no full stop, colon, dash, bullet or
  symbol, at most 48 characters — is a line of keywords
  (`textface::keyword_chips`). Read off the printed text rather than named
  from the keyword set, so a German face says "Fliegend" because its
  printing does and nothing here translates a keyword. Light ink on a slate
  chip, over 7:1 on any band. Known edge: a keyword naming a card with a
  comma in its name ("Partner with Pir, Imaginative Rascal") splits into two
  chips. §9 asked for chips from the `AbilityList`'s kinds; those would
  need words of ours for every keyword in German, which card text never
  gets (the fallback is the English Oracle, never our own phrasing).
- **The foot credits the printing** — `Zendikar · Ryan Pancoast`, the set
  code where its name is unknown — from `CardFace::credit`, which a caller
  that has the catalog's printing (`GET /printings`) fills. A `PrintEntry`
  carries no set or artist, so the duel does not yet: its foot is empty.
- **The battlefield face** (the table's) keeps its bars and gains a colour
  disc in the art box under the cost's line — one for a card of one colour
  (or gold, or grey), two side by side for two — with the colour's Mana-font
  symbol on it (`textface::discs`), and the first sentence of its rules in
  the text box, at most two lines at 8.5 px (`SENTENCE_EM`), the second cut
  at a word, its symbols in the Mana font. The type bar stays on the seam:
  under the name, the strip would lie on it.

**Text steps move the clamps.** `textface::Step` is the interface's text
size (five steps, 0.790 to 1.266, `XS S M L XL`, the default `M` at 1.000;
until 09.10.2026 they ran 0.702 to 1.125 with the default called `L`, and a
stored step is read one name down so nobody's size changed, the old `XS`
reading the new `XS`, the nearest left): a face multiplies only its clamps
by the step's factor and takes the step's rules floor (13, 14, 14, 16,
18 px). Every
top clamp stands over its size on a 308-pixel preview even at the smallest
factor, so the default preview is the same at every step and the step bites
on the hand's clamped sizes (`a_step_moves_the_clamps_and_the_floor_and_nothing_else`).
The table's faces do not follow it. The step lives on `face::FaceMode`,
which the shell's setting writes (`ClientSettings::text_size`, through
`shellkit::face_follows_the_text_size`, at start and on every change); a
dev-control build launched with `BAYLEE_TEXT_STEP` keeps that step instead. `HudRevision::face_step`
rebuilds the overlay on a change. The lobby's preview is laid at the
default step until its owner passes one.

**The overlay draws the same face at its own em.** The hand, the preview,
the stack and the tray draw a card with no art through `CardUiMaterial` and
the same `text_face`, and lay their text out by the same rule
(`face::UiFace::lay`, then `face::spawn_ui`). Only the sizes differ:
`textface::Sizes::overlay` takes each as a share of the card's width in
pixels held between two sizes in pixels (`UI_NAME`, `UI_TYPE`, `UI_BODY`),
so a 92-pixel hand card and a 308-pixel preview keep a print's proportions
without a second table of constants, and the word carries the bars' depths
that fit makes. The overlay is near, so its cost stands where a print's
does, at the name bar's right end, and the name gives up the room the pips
take (`Sizes::name_room`). The text is placed by `Regions` from the same
depths the shader draws by; every node is `Pickable::IGNORE`, so the face
takes no hover from the card it is drawn on.

- **Rules text steps down, then scrolls.** It starts at its own size (19 px
  in a preview at the default scale, 0.062 card widths) and steps a pixel at
  a time down to the step's floor, the last step landing on the floor itself
  (`textface::fit_body_at`; 14 px at the default step). Past the floor the
  text box scrolls, with a thin bar in the bars' colour in its right margin
  (`face::FaceScrollbar`) and a `▾` at its foot while more is below
  (`face::FaceMore`). Both stand from the frame the face is spawned on where
  the fit's model says the text runs over, and `show_scrollbars` keeps them
  true to bevy's layout after; the margin is kept whether the bar shows or
  not, so the text never reflows when it appears (`SCROLL_MARGIN`).
  **WP6, 07.10.2026**, laid out by bevy over the whole pool
  (`how_much_of_the_pool_runs_over_at_the_floor`, run by name; it asserts
  that every face fits or shows its scrollbar): English, 3287 cards, runs
  over at 231/308/384/480 px on 4.1/0.1/0.0/0.1 %, at 308 px on 0.0 % at
  step 1 and 0.8 % at step 5; German, 2920 cards, 10.7/0.2/0.0/0.3 %, and
  0.0/2.5 % at steps 1/5. Before WP6 (rules from 15 px, a text box 26 % of
  the face) the same runs at 231/384/480 px gave English 34.2/2.6/0.0 % and
  German 48.3/7.1/0.4 % (06.10.2026). The model misses by a line on one
  German card (Voice of Resurgence, whose hyphenated compound bevy breaks
  where the model does not), and its bar then comes a frame late. The
  twenty longest English texts filled 25.8 % of a 308-pixel face and all
  twenty scrolled; they fill 54.1 % now and two scroll
  (`how_much_of_the_face_the_longest_texts_fill`).
- **The fit is a model of the layout, held to the layout.** It cannot wait
  for bevy to lay the text out, because the material is keyed before
  anything is spawned. So `manaui::rich_depth` models how `rich` sets a
  line: a flex row that wraps, whose items are runs of words and marks, so
  a run that will not fit beside a mark takes a line of its own, whole; and
  bevy measures a run up to the whole pixel. The body is drawn by
  `manaui::spawn_rich_in` in the face's own font at exactly the fitted
  size. Drawn through `hud::tf`, as it first was, it came out 1.2 times
  larger and a weight up, and a text fitted to its box ran over it
  (`the_rules_text_is_drawn_as_it_was_fitted`).
  `a_face_fitted_to_its_box_fits_it_in_bevy_s_layout` lays the forty pool
  cards hardest to model out in a headless bevy with the shipped fonts, at
  three widths, and none the fit says fits shows its bar. Over the whole
  pool none does either.
- **The wheel scrolls what is under the pointer, and on the table a card's
  readable surface is its preview.** The preview is a tooltip that follows
  the hovered card and is never under the pointer, so a wheel over the
  hovered table card scrolls its preview's text (`hud::scrolls`). The offset
  belongs to that preview (`hud::PreviewScroll`): it survives the overlay
  rebuilding the preview (`keep_the_preview_scrolled`) and starts at the top
  again when the hover moves to another card or off every card
  (`follow_the_hover`). A card whose text fits leaves the wheel inert; it
  nudges nothing else. The hand keeps its wheel
  (§"Table presentation", `hud::scroll`), with one exception (#289).
- **A hand card's preview scrolls while its text runs over.** An upright
  wheel over the hovered hand card scrolls its preview's text exactly while
  that text runs over, which is when its scrollbar shows (`runs_over` asks
  `face::thumb`, the bar's own predicate), and stops at either end of the
  text like any list. Text that fits leaves the upright wheel to the hand,
  so a mouse with one wheel still scrolls the hand over nearly every card,
  and a sideways wheel is always the hand's. The alternative, the hand
  preview taking the pointer as the builder's does, was not taken: the
  preview stands above the shelf, and the way to it crosses the shelf's own
  controls.
- **A card in hand draws the small face** (`Detail::Compact`,
  `Layout::Small`): name and cost, type line, the band as its keyword strip
  with the chips at its foot, and one line of rules — the first sentence,
  cut at a word with an ellipsis where it runs past the line, beside the
  numbers (`face::small_line`, `a_small_card_reads_one_line`). The whole
  text would be six pixels at the hand's 92; hovering the card opens the
  preview, which is where it is read (`a_card_in_hand_draws_no_rules_text`).
  The stack and the tray draw the same small face.
- **Not yet:** dragging the scrollbar's thumb; the bar only shows how much is
  hidden and where the box stands. And the overlay fits a face when it
  rebuilds, not when the font arrives: a face drawn before Alegreya Sans
  loaded (a web client's first frames) keeps the average width's fit until
  the next rebuild. The table re-fits on the font's arrival
  (`table::ShownFace::is`); the overlay does not yet.

Foil and etched finishes share `print_finish` in `card_common.wesl` (#198).
The existing artwork sample supplies luminance, pigment and screen-space
contours, with no extra texture fetches. A bowed reflection crosses the sheet
once per six seconds, with at least 58% of that interval completely clear.
The image filename staggers different prints while keeping both faces and
sizes in phase. Foil has a fine silver core in a pigment-shifted spectrum,
etched catches the contours, holographic bends the spectrum into rings and
glitter and galaxy flecks soften at thumbnail size. A bounded screen blend
protects dark ink and bright rules boxes. Reduced motion leaves only a faint
edge. The same treatment serves table cards and UI previews.

Materials are shared on a `CardLook` — art, finish, glow — which is exactly
what the shader draws differently and nothing more. Forty plain Islands stay
one material; a foil Island is a second; an Island the rules have made
indestructible is a third until it stops being one.

**The finish comes from the print table, never from the card.** `GameStatic`'s
print table is per seat, so a printing a seat has not earned resolves to
`None` and is drawn plain — a hole rather than a foil. Reading the finish off
the card instead would be a hidden-information leak with no game object to
hide behind.

**The marks and the glow word come from `PublicObject.keywords`**, which is
already projected — the layer system has run, so a creature that gained
indestructible this turn wears it this turn. `cardmat::glow_of` is the one gatherer for a `PublicObject`,
wherever it is drawn — battlefield, stack, command zone, tray or preview;
inside it `glow_bits` narrows the engine's `u128` to the bits the shader
reads, and a test pins each one against `KeywordSet`, because that numbering
is generated and a card glowing for the wrong keyword would be a rules lie a
player would believe.

The hand bar does not call it at all: a card in a hand is its print and its
finish and nothing else of ours (#298). What the frame said there — the armed
ring, a commander's paper — went with the frame; the hand's own halo says what
can be done with a card, and an armed card stands up out of the row. The
keywords never reached it: they say what is protected *on the battlefield*,
and a hand that wore them would be claiming something that is not yet so.

What a card *is*, what can be *done* with it and its *numbers* were three
registers of the frame #274 drew round the print — its paper, its rim and its
ledge. #298 took the frame away and gave what it said to two objects that lie
off the print: the **strip** over the art says what the card is, in marks and
numbers, and the **light on the felt** round the card says what is on offer.

- **The felt says what is on offer.** `glow::ACTIVATABLE` rides in the glow
  word but is deliberately *not* in `KEYWORD_BITS`: it comes from
  `LegalActions` rather than from the card, and is drawn as a warm light
  travelling round the card on the cloth (`floor_light`, see "The print
  fills the card") rather than as anything on the card, for exactly that
  reason (see "Tapping lands for a spell"). `glow::REACHABLE` is its twin
  for a card lying in a pile: the same chase in the hand's indigo, because
  it is this client's offer to tap lands first rather than the engine's yes
  (see "A card in a pile is reached for too"). `glow_of` draws one or the
  other, never both, and the engine's wins.
- **And the felt also says what has been decided.** Two more bits share
  that register, and the difference between them and `ACTIVATABLE` is motion.
  `glow::ARMED` is the card an armed deed is waiting on (see
  `docs/keyboard-map.md` §Arming): a bright light pulled in tight against the
  card's edge, breathing in place and **not** travelling, because the offer
  has already been accepted and a light that still moved would say it was
  still a suggestion. `glow::WILL_TAP` is what that deed would spend — the
  sources of an armed mana `Run` — cool where the other two are warm, and a
  beat behind the armed card, because the price follows the verb. `glow_of`
  drops `ACTIVATABLE` on an armed card rather than drawing both: one light
  carrying a chase *and* a ring would be saying the same thing twice with
  nothing left to read the difference from. `Offer::on` answers both from a
  `CardGroup`'s **members** rather than its representative — a plan taps one
  particular Forest and the card drawn for it may stand for four — and both
  are *any* where `CardGroup::activatable` is *all*, because that rule exists
  to stop an offer inviting a click that gets refused and these two invite
  nothing.
- **The strip says what the card does in combat.** Fifteen keywords —
  flying, first and double strike, deathtouch, haste, lifelink, menace,
  reach, trample, vigilance, defender, prowess, and since #298 hexproof,
  indestructible and shroud — are marks in a row, one place each, always in
  the same order (`client-core/src/cardrail.rs`). They
  are marks and not more paint because paint cannot *count*: a creature can
  carry six of these at once, and six colours mixed into one border is one
  colour that says nothing. **The mark is the Mana font's own ability
  glyph**, baked to a distance field at startup by `markatlas.rs` and sampled
  out of one atlas row — twelve procedural pictograms drawn in WGSL until
  September 2026, and replaced not because they were bad but because a player
  arriving here has already learned Magic's icons somewhere else and no
  drawing of ours can be the picture they already know.
  `cardrail::MARK_GLYPHS` is one of the three doors those codepoints come
  through, and `docs/legal.md` §2a is what makes that a rule rather than
  tidiness.

  Hexproof, indestructible and shroud were absent until #298, because the
  frame's paper said them — steel for indestructible, green wisps for
  hexproof, a colder, denser haze for shroud — and a mark repeating that
  would have been the same claim twice. With the frame gone they are marks
  12–14, appended rather than inserted, because a slot is a GPU bit and an
  atlas cell. A card with both hexproof and shroud wears both marks; the
  glow word lets shroud swallow hexproof (`glow_bits`, CR 702.18a against
  702.11b) for the shells that will be their glance, #298's next step.

  The row ran along the card's bottom edge as a *rail* until #274, over the
  artist's line. It is an **object** now (`marksmat.rs`, `marks.wesl`,
  `marks_ui.wesl`; the drawing is `card_common.wesl`'s `label_strip`): a
  dark plate with its own contact shadow, one quad per card with anything to
  say, a child of the card so it follows every glide, tap and lift, not
  pickable and not a `CardShadow`. Its bottom edge stands on the seam where a
  modern frame's art meets its type line — `cardrail::M15_SEAM`, measured on
  36 scans, row 378 of 680 — at the card's left, where a fanned lane leaves
  every card's edge in sight, and its shadow falls left, right and up on to
  the art, never down on to the type line. Marks never shrink (0.085 card
  widths, eight pixels on the felt); a seventh opens a row **above** the
  first, so the row a creature already wears never moves and the strip's
  foot stays on the seam. The card's own material has no dimension for
  them any more: the strip's material is keyed on `cardrail::Strip`'s three
  words alone — the marks, the chip and the label — so a table has one
  strip material per distinct label on it.

  It lies half a row step over its card's face, not a card's thickness as
  first planned: a lane's whole rise is `LANE_RISE` (0.004) shared out over
  its cards, and a strip lifted 0.055 was nearer the camera than the card
  laid over it and drew on that card's art
  (`a_strip_lies_on_its_card_and_under_the_next_one`). The shadow is what
  makes it read as lying on the card. **Accepted:** a tapped creature in a
  fanned lane turns its strip out of the exposed edge — its attack is
  declared, and the preview names its marks. The
  preview draws the same strip as a UI node over the art at the same place.
- **A wave says a creature is asleep.** A creature with summoning
  sickness (CR 302.6) has a slow wave of moonlight run over it
  (`ShellKind::Wave`, the shells above), and its plate writes in the
  moon's grey (`PLATE_NIGHT`). The plate keeps that ink because the wave
  cannot stand in a fanned row, where the next card covers it; the plate
  shows there. The strip wore a crescent until the wave (#298); its place
  in the label (bit 0, the shader's item 1) stays empty, so the marks and
  crests keep their indices. It was night falling on the frame's paper
  under #274, and a dimmed, desaturated print before that — which is the
  very thing Scryfall's terms name. `board::asleep` sets it only for
  creatures, because summoning sickness is visible on nothing else
  (`only_a_creature_is_modelled_asleep`).
- **The crests say what the card *is*.** A token, a copy and a commander
  each wear a **crest** at the strip's end: a square of paper — verdigris,
  violet, oxblood — with the Mana font's `ms-token`, `ms-ability-copy` or
  `ms-commander` printed on it (`cardcrest`, `cardrail::Item::Crest`),
  provenance first, then the commander. The answer was a crown on the top
  edge, a column in the right margin and slips under the name before #274,
  and all three were on the print; #274 made it the frame's paper, and #298
  cut that paper down to the crest. At table size the paper is the answer
  and the glyph is not relied on; in the preview it names it. The ink holds
  4.5:1 on all three papers (`the_ink_reads_on_every_paper`; the slips' ink
  measured 3.5:1 on the oxblood).
- **The plate says what the card *is* in numbers.** A creature's power and
  toughness, or a planeswalker's loyalty behind a gilt rim, on a dark plate
  of its own with its own shadow (`platemat.rs`, `plate.wesl`,
  `plate_ui.wesl`; `card_common.wesl`'s `plate_object`). It was the
  bottom-right fifth of the print until #274, then the left end of the
  frame's ledge, then the strip's first item (#298), until the owner, 25.09,
  read the numbers among the keyword marks as the fault. It stands at the
  card's bottom right now, where the print says them, by one rule for every
  pitch of its row (`cardplate::plate_rect`, from what the row leaves it,
  `LanePacking::plate_room`):
  - with room before the next card, **beside the printed box**, straddling
    the black border (`PLATE_BESIDE`), never over the box itself;
  - in a fanned row, **on its own card**, right-aligned to the part of it in
    sight, its foot at `PLATE_FOOT` (0.880 of the print's height: just above
    the box, and clear of the artist's and the ©/™ lines, which start at
    `FOOT_TEXT`, 0.92). What it covers there is the foot of its own text
    box, which the preview reads in full. No gap is held for it: a row
    scrolls no sooner for the plate;
  - under a **tapped** card, upright (`table::Upright`, as a duel's badge),
    at the card's on-screen bottom right in its lane's own air, left of a
    count badge that turned with its card. Where the prints beside it reach
    into that air — a tapped card between two untapped ones below a pitch of
    0.62, or one stepped into combat between two tapped ones that stayed,
    below 0.82, which is a row of twenty-odd in the narrowest lane — it
    shows none. **Accepted:** the preview says it.

  **It rides its card.** `Upright` turns a plate (and an upright badge)
  back only by its card's turn about its own face's normal, which is a tap
  (`table::tap_of`, the twist of a swing-twist split). A flier's bank and
  pitch it keeps, so the plate tilts with the card it lies on. Turned back
  from the whole rotation, it lay flat while its flier rocked round it, and
  with a row's step only a few thousandths over the face, half of each rock
  the print rose through the plate's end that lies on the card: a Darksteel
  Gargoyle's 4/4 read "/4" (the PM, 25.09). It was the print, not the rim,
  which sorts a rung under the plate (`RIM_RUNG`) and is painted first
  (`a_plate_rides_its_card_through_a_fliers_bank`; the old turn-back put a
  corner 0.015 off the plate's height over the face).

  **It reads upright to the one looking** (the PO, 25.09: a `6/1` upside
  down reads `1/9`, and power and toughness decide combat). A seat's cards
  face their owner, so from the local seat an opponent's across the table
  lie upside down, and the local seat's do once the camera has gone round
  to frame that opponent. Where the camera shown this frame (`ShownRig`)
  sees a plate's tops point down the screen (`table::reads_upside_down`),
  its ink word carries `PLATE_TURNED` and `plate_object` draws its face a
  half turn round the body's middle. The body maps onto itself, so what
  the plate covers, where its shadow falls and every guard above are
  unchanged; the strip stays as its card lies. A side seat's plate at a
  ring lies square to the eye and stays as it lies.
  `every_plate_and_badge_reads_upright_to_the_eye`
  (`table/plate_tests.rs`) walks every table from two seats to eight, every
  seat, tapped and not, from the opening shot and from the camera framing
  each seat.

  `no_plate_lies_on_a_print_drawn_under_it` (`layout/tests/plates.rs`) walks
  every lane width, rows to sixty, tapped and staged patterns and piles;
  `the_plate_lies_on_nothing_its_card_says` keeps it off the name and cost,
  the type line, the strip, the printed box and the bottom border's words
  (`docs/legal.md` §3), measured as `PRINTED_BOX` (0.745–0.945 by
  0.885–0.95 of the print) on the 112 Scryfall scans in the art cache. And
  it is there only when it says something the print cannot
  (`Corner::shows_plate`): a vanilla 2/2 under nothing has its own P/T box,
  and a plate beside it saying 2/2 is noise on every creature of the board.
  A body the layers changed, marked damage, a card drawn without its print,
  a print whose box the next card of a fanned lane covers, and every loyalty
  and chapter count, are written. "Changed" is against the box of the print
  the card is drawn on (`board::printed_of`, the registry's body of the face
  `art_of` draws, worked out when the board is built), not against the
  view's copiable base: an eternalized Fanatic of Rhonas, a 4/4 with a 4/4
  base on the Fanatic's 1/4 print, read 1/4 while the plate was set against
  its base (report 30.10.2026). `client-core/src/cardplate.rs` decides
  what it says and packs it into one `u32` — three ten-bit numbers and two
  kind bits — which with its ink word (the tone and `PLATE_NIGHT`,
  `Corner::plate_words`, and `PLATE_TURNED`) is the plate material's key, so a creature dealt
  three damage becomes a different plate and redraws with no second pass;
  where it stands is its transform's, so a row of twelve 2/2 Soldiers is one
  material. Marked damage is the plate **filling from the bottom** to
  `damage / toughness` rather than a third numeral: what a player needs off
  a blocked creature is how close to lethal it is. The preview stands it
  beside the box, as a roomy row does, on the flip's frame so it hangs past
  the card (`platemat::preview_quad`, `hud::overlay::plate_reach`).
- **The numerals are type, and were a stencil.** Each was a 4×6 bitmap mask
  sampled bilinearly, and two complaints came off it that turned out to be
  one fault. It looked **blurry**, because a mask that coarse smoothed up to
  eleven physical pixels is a blur with no edge to sharpen. And it looked
  **off-centre**, because every glyph was given the same four cells: `1` drew
  its flag in the left two and `/` ran corner to corner, so the ink inside a
  fixed box sat wherever the picture put it. A distance field has an edge at
  any size and an *advance* is what centring a line of type means, so the
  corner now sets `AlegreyaSans-Bold` — already shipped, already the
  interface's face — out of the same atlas `markatlas` bakes the keyword
  marks into. Two features are asked for at bake time and both are load-bearing:
  `lnum`, because this face's **default** figures are oldstyle and `3`, `4`,
  `5`, `7` and `9` would hang below the baseline; and `tnum`, so that a
  creature growing from `9/9` to `10/10` does not shunt its own slash
  sideways. `PLATE_PAD` went 0.014 → 0.020 in the same change, because a
  stencil's ink stopped short of its own box and a typeface's does not — at
  the old padding the digits and the plate's rim ran together. It went back
  to 0.012 for the frame's ledge, which was 0.125 deep, and the strip kept
  it: the figures kept their 0.075 (`PLATE_CAP`, seven physical pixels on
  the felt) and the margin paid. A sleeping creature's plate writes in
  moon-grey, its wave over the card.
- **Deathtouch greens the power, and only the power.** That is the half of
  the body the keyword acts through: a 1/1 deathtoucher trades with anything,
  and what does the trading is the 1 on the left. A colour on the number
  rather than one more mark on the strip, because the
  number *is* what the keyword changes the meaning of. `cardplate::Tone`
  reads it off the strip's own badges rather than off the raw keyword word, so
  the mark and the colour cannot disagree. Toxic is written into the enum and
  reaches nothing: `board::keyword_bits` has no toxic bit yet.
- **And the counters stand beside it, on a chip.** The net power and
  toughness a permanent's ±1/±1 counters add, on a chip 0.100 wide at the
  strip's left end (`cardrail::Item::Chip`, `chip_layer`): green stock when
  it grew, violet when it shrank, the plate's dark body for ink. It stays
  on the strip where the plate shows, and goes where the plate does not. At table size the chip is nine pixels wide and
  the **stock** is the reading; the figures are the preview's. A symmetric
  swing — every `+1/+1` and `-1/-1` counter there is — is written once
  (`+2`), and a lopsided one in full, shrinking to fit. It stood *above* the
  plate, one size down, until #274; the ledge had no room above a plate, and
  the strip kept it beside until the plate left the strip. What
  stood there before that was a column of stamped **chips**, pips to six and a colour per
  kind of counter, and the owner read it as saying nothing: a green disc with
  three pips on it is a rebus for `+3/+3`, and the plate two millimetres
  below was already writing the answer in figures. The cost is named rather
  than hidden — charge, time, level, keyword and loyalty-on-a-non-planeswalker
  counters had a chip each and now have none on the table; the badge tooltip
  names them in full, which is where the chips' colour code always had to be
  decoded anyway. Drawn large (`BASE_AA`, the same test the damage rules
  use), the chip also writes the **printed body** when it is not the body on
  the plate — under the swing when there is one — which used to hang under
  the plate because the plate covered the print's own P/T box. A **saga** is
  the exception that takes the plate itself: a square parchment page with
  the chapter in roman numerals, at the same right edge. `Corner::of` decides
  the plate and the chip together, and `Corner::of_object` does the
  same for the hover preview — which drew the *printed* numbers until it did,
  so a 2/2 under an anthem was a 3/3 on the table and a 2/2 in its own
  preview. A card drawn as text on the table (`face::spawn_world`) no longer
  writes the body under its type line when the plate already says it
  (`face::world_stats`): it said `3/3` twice. An animated planeswalker keeps
  its line, because its plate is its loyalty.
The pictograms live in a third shader file, `card_common.wesl`, together with
the printed corner both shaders cut at: it is everything the table and the
overlay have to agree about. It contains no bindings and no bevy syntax at all
— every shader-global it needs, the time and the colour underneath, arrives as
a parameter — which is what lets bevy compile it as an imported module, what
keeps it clear of the two different bind groups the two shaders read `globals`
from, and what lets the naga test parse it on its own. Which item of the strip a
fragment is inside is found by laying the label's items out in order
(`LABEL_ITEMS`, nineteen: the chip, the moon's empty place, fifteen marks, two crests), as
`cardrail::Strip::layout` does: a loop bound at compile time, no dynamic indexing, and inside the GL budget like
everything else here. *How many* marks there are is counted in that same
loop, and that is not stylistic: `countOneBits` is what WGSL offers, naga
lowers it to GLSL's `bitCount` with no version check, and `bitCount` arrived
in ES 3.10 while WebGL2 compiles ES 3.00. The browser would have rejected the
shader and the card pipeline with it, so the table would have drawn no cards
at all — a whole-client failure from one builtin, in the one target
`cargo check --target wasm32` cannot see, because WGSL is not lowered to GLSL
until the pipeline is built in the browser.

The browser build renders through **WebGPU** now (`Cargo.toml` lists
`webgpu`, not `webgl2`), which lowers nothing to GLSL and would accept
`countOneBits` — so that trap is disarmed and the loop stays anyway. It is
the same loop either way, it costs nothing, and it is what keeps `webgl2` a
one-word swap for a browser that has no WebGPU. The rule is therefore about
*this* file rather than about the backend: nothing in the shaders reaches
past the older budget until a commit says it is spending the fallback to get
something.

The card's material draws nothing past the print: the mesh is exactly the
card, and what stands past its edge — the count badge, the offer's light — is
an object with a quad of its own, so no layout in the client has to leave
room round a card for it.

**The corners are cut twice, at the printed radius, in two different ways.** A
Scryfall scan is a rectangle: the card's rounded corner is in the file as
white paper, and drawn untouched it is the single most obvious way for a card
to look like a photograph of a card. The frame #274 drew hid them; since #298
the scan fills the card again, and what is cut below is its corner. On the table the mesh is already rounded
(`table::CARD_CORNER`), so the shader only inks the sliver the mesh edge
antialiases through; in the overlay a UI node has no mesh, so `card_ui.wesl`
cuts the corner in alpha — and that is the one the player was actually looking
at, since hand, preview and printing picker all drew the scan square. Both cut with the same `corner_sdf` at the same `PRINTED_CORNER`
(4.76%, which is 3 mm on a 63 mm card, and lives in `card_common.wesl` with
the rail), and `hud::card_radius` is the same number again, because that
wrapper node clips the card and carries its shadow.
All of them used to be 10%, which took the white away by taking a tenth of the
card with it, and made every permanent read as a token.

The whole thing stays inside the WebGL2 budget: uniforms only, no storage
buffers, no texture arrays. Animation reads `globals.time` from the view bind
group, so nothing is written per frame — a material is created once and never touched again while
it is on screen.

The 2D overlay draws cards through the same surface (`CardUiMaterial`, one
shader file, one set of constants), so a foil in a player's hand looks like
the foil that will land on the table. The one difference it cannot avoid is
that a UI node has no world position and no normal, so there is no view angle
to drive the sheen with; time does it instead, and the sweep runs on its own
rather than answering the camera. A card in hand carries the finish and
nothing else of ours: the strip tells a player what is protected *on the
battlefield*, and a hand that wore it would be saying something that is not
yet true. It is the same print through the same `print_finish`, so a card
picked up off the table is the same card.

Both material stores reach their systems as `Option`. A headless test has no
render plugins and therefore no `Assets<CardUiMaterial>`, so every drawing
function falls back to a plain `ImageNode` rather than growing a second code
path — which is what keeps the overlay tests free of a GPU *and* of the
network.

The printing picker uses a second, tiny cache keyed on CDN url and finish: the
cardboard a player is choosing between is not in any game, so it has no
`PrintRef` and no print table to look one up in.

`cardmat::tests` parses and validates both shaders with naga, the same front
end wgpu uses. Without that a WGSL error would surface only when a real
pipeline is built, which on the web is the one environment that cannot be
debugged by looking at a filesystem. It caught a reserved keyword on its first
run.

## Motion

Nothing on the table is positioned directly. `sync_scene` writes a `Motion`
target and `glide` moves the card towards it, so every source of movement — a
lane repacking, a tap, a hover, a card entering play — arrives through one
door and animates without knowing it is being animated. It also cannot
desynchronise from the board model: there is nothing to keep in step, because
the target is recomputed from the model every frame.

The interpolation is exponential (`1 - e^(-rate·dt)`) rather than a fixed
duration, for two reasons. It is frame-rate independent, where the naive
`lerp(0.2)` per frame makes the whole table twice as fast on a better machine.
And the thing being animated is a *correction*: a card whose lane repacked by
half a millimetre and a card that just entered the battlefield are the same
code path, and the first must not take as long as the second.

A card appears above its mark and drops onto it. Direction-agnostic on
purpose — a card could fly in from its owner's hand, and at four seats around
a ring that means four directions and a card that crosses two other players'
boards to get home.

### Where a card came from, and where it went

The question that makes any of this possible is one a view does not answer
directly: a creature that died and a creature that was exiled both simply stop
being in `view.battlefield`, and nothing about the battlefield alone tells them
apart.

`baylee-client-core/src/zones.rs` is where the difference is read. An object
keeps its `ObjectId` across a zone change — the engine bumps a version and
clears the projection (CR 400.7) but does not renumber the handle — so two
consecutive views name the same card in two different lists, and the
difference between them *is* the event. `zones::Tracker` remembers where
everything was and answers each new view with the moves that touched the
battlefield, in object order: by id and never by discovery, because discovery
is a `HashMap` walk and two clients watching the same game would build
different scenes from it. A view it has already read answers with nothing,
which is what stops a renderer running at sixty frames a second from
reporting the same death until the next question is asked.

What it cannot answer, it says so about. A card put on the bottom of a
library, or bounced to an opponent's hand, is in a zone this seat sees as a
*count*: there is no object to find, so the move is reported as going nowhere
and the table draws the neutral exit. The alternative — watching that seat's
hand count go up in the same view — is a guess that reads exactly like a fact,
and one wrong frame of it would show a card flying to a hand it never reached.
Answering it properly means the view saying where a card went, which is a
change to the engine's side of the wire and is not this branch's to make.

**A `Place` carries its seat, and that is not decoration.** A graveyard is a
pile standing beside a particular chair, so `Place::Graveyard(PlayerId)` is
what lets a renderer answer the only question it actually has: where on the
table to send the card. Told merely "a graveyard", it would know every fact
about the move except that one.

**Most permanents that leave the battlefield are never despawned at all**, and
this is the fact to hold on to before reading anything else here. A pile's top
card *is* a placement — `placements()` pushes one for each pile whose top is an
object — so a creature that dies stays in `SceneIndex::cards` under the same
`ObjectId` and *glides* off its lane and onto the graveyard through the
update-in-place branch, inheriting the material cache, the hover lift and the
arming glow along with it. The stale branch below is reached only by a card
going somewhere with no pile drawn for it, or by a card that reached a pile and
is not its top.

So the exits are three, and which one is taken is decided by the destination's
pile first. A card bound for a pile this table draws glides *to that pile* and
slides `PILE_TUCK` under the card standing on it — the same point the top card
is gliding to on the same frame. That is the whole reason `pile_stand` exists:
two creatures dying together must not be treated differently for the accident
of which of them sorts on top, and a version that sank the second one through
the felt at its own lane would do exactly that. A bounce is the entrance run
backwards, higher and smaller, because the hand bar is an overlay and there is
no place on the felt to send it to. And a card this seat cannot follow shrinks
in place, turning nowhere and going nowhere, so it reads as neither of the
other two. A pile place whose stand cannot be resolved — a layout that has not
arrived — falls back to that same neutral exit rather than inventing a
destination.

Coming back is the exit reversed: a card returning from a pile starts *on* that
pile, at full size, because it is the card coming back and not a card being
made. This is the branch a *buried* card takes; one that was its pile's top was
already on the table and glides home through the update-in-place branch, from
the same point — which is why the two are one call to `pile_stand`. Every other
arrival is the one this table has always drawn: a creature cast from hand
arrives from the *stack*, a token arrives from nowhere at all, and both of them
belong dropping onto their mark.

A card that does leave is not despawned at once; it loses `CardVisual`, leaves
`SceneIndex::cards` and is marked `Departing`. Losing the component is what
matters — it is the thing every reader finds a permanent by, so a hover, a
preview and a combat line all stop following something on its way out of the
game — while the entity itself stays for `EXIT_LIFE` and glides to its exit
pose through the same one door as everything else. `retire` counts it down
rather than asking `glide` whether it has arrived, because one exit ends at a
scale of nearly zero and one ends behind another card: "has it arrived" is the
wrong question for a card whose destination is nowhere.

**A stale id with no move behind it is despawned on the spot**, as it always
was, and that arm is load-bearing. It is the graveyard's old top card, covered
by the one that landed on it this frame, or a group that re-keyed when its
lowest-id member went — nothing about the table changed where either stands, so
an exit played for one of them would be a card visibly sliding out from under a
pile it never left.

One case is drawn thin and is worth knowing about. `SceneIndex::cards` is
keyed by a group's *representative*, so four Islands are one entity: an Island
that leaves is not a departure at all, it is the count going from four to
three. And if the one that leaves happens to be the representative — the
lowest id, since `group_objects` sorts by name and then id — the group re-keys
to the next member, so one card plays the exit and another is spawned in its
place. Neither is wrong on screen; a mass token death is where it reads
thinnest.

**A move that both ends of are visible is a door**, and the card is dressed in
it on the way through. `zones::Passage` is the taxonomy — bounce, exiled,
flickered, destroyed, returned — read off a `Move` by `Move::passage()`, which
is `None` for an ordinary arrival and `None` again for either end the seat
cannot see, so the paragraph above about counts holds unchanged: no door is
invented for a card whose destination is a number. Three of the five are
departures (`Passage::is_departure`) and two are the same doors opening the
other way, which is the point of naming them in pairs. Exile and flicker are
one ring drawn at `mix(REACH, 0, phase)` and `mix(0, REACH, phase)`; a
screenshot of each at the two phases that should mirror came back byte for
byte identical, which is the only proof worth having that a reversal is one
figure run twice and not two figures that happen to look alike.

The wiring is split by where the card is at the moment it needs dressing, and
there is no third option. An **arrival** is still in the board model, so
`Sheen::usher` stamps the door on to the sweep `Sheen::observe` started on that
same frame. A **departure** is already gone — it has left `SceneIndex::cards`,
lost `CardVisual` and will never be handed a `CardLook` again — so
`table::dress_the_exit` writes the door on to the material the card is already
wearing, on the one frame that is possible. Both go through `cardmat::wear`,
which is where `reduce_motion` is answered once instead of at each end.

That split is what makes one ordering edge load-bearing: a view's batch of
moves exists exactly once, and `watch_for_arrivals` has to stamp it before
`sync_scene` drains it. Read in the other order the tracker answers the second
reader with nothing, because that view has already been read, and every
arrival door stops being drawn with no error anywhere.
`schedule_order_tests` asserts the edge for that reason, with a counter-test,
because nothing else in the suite would notice it going.

The three constants in `card_common.wesl` are worth their doc comments,
because all three were first written wrong in the same direction — too much of
everything. `DOOR_WIDTH` at 11 spread the band over the whole card and read as
a permanent turned amber rather than as something crossing it; `DOOR_GLOSS` at
0.85 saturated every channel it touched; `DOOR_REACH` at 1.15 kept the ring
off the card for the first third of its phase, so the exile door began by
doing nothing. 40 / 0.60 / 0.95 is what a forced door through hot shader
reload looked right at, and the ring carries `DOOR_WIDTH * 2.0` of its own
because a circle crosses a pixel twice where a line crosses it once.

The camera follows its rig the same way, but faster: a drag that lags behind
the pointer feels broken where a card that snaps feels cheap. Yaw interpolates
the short way around, or focusing the seat on your left would spin the table
three-quarters of the way to reach it. `ShownRig` is a second copy rather than
smoothing `CameraRig` in place, because the rig is *input* and everything that
writes it wants to be able to say "there".

Both outlive a table and the camera does not: each table spawns its own at a
fixed pose. So a new table forgets the last one's rig, shot and pose
(`forget_the_last_table`, on entering `Opening`) and opens with a cut, and
`apply_camera_rig` writes a camera spawned since the last frame even when the
rig has not moved. Without both, a second table framed exactly as the first
ended (same window, same seats, a networked seat whose view arrives after the
window was measured) kept its spawn pose for the whole game while
`/state.camera` reported the right rig; `/state.camera.eye` is the camera's
real position, beside `shown_eye` (the beta.6 review's broken zoom).

`Preferences::reduce_motion` turns all of it off, and it travels with the
account for the same reason the keys do: a player who cannot read a moving
board cannot read one on any machine.

It reaches the *shaders* through the material, as `CardParams::motion` — the
clock every animated term on a card is multiplied by, zero when the player
has asked for stillness. One number rather than a second pipeline, because a
board of three hundred permanents cannot afford a variant and because two
drawings of the same card drift apart the first time either is edited. The
discipline that makes one number enough is that **zero has to leave each term
somewhere it could have been**: a still card is the moving card held still,
not a different picture. A pure `a + b·sin(t·ω)` gives the strongest version
of that for free — phase zero *is* the mean — which is the armed ring. Where the term also carries
a *spatial* phase the freeze is a real frame rather than the average, and that
is still what is wanted: indestructible steel rests with its catch-light
at a fixed height (`sin(t·0.8 + uv.y·3.0)`), and a rail mark rests at whatever
its own slot offset gives it (`t·BEAT + k·0.22`). Both are the moving picture
stopped, which is the whole claim. The three that need more are the
travelling offer light (a stopped chase is a
parked hot spot, so it degrades to the ring it averages to), the will-tap
pulse (its phase offset puts zero near the bottom of the swing, so the
oscillation is scaled rather than the clock) and the hand's foil, whose
stand-in for the view angle is brightest at zero and would freeze a hand of
foils at their most garish.

The setting is not part of `CardLook`. That is the cache key, and a key
carrying a global preference holds both answers at once and evicts neither;
the caches keep the setting beside themselves and rewrite what they hold
**in place** when it changes, so the cards on the felt catch up on the frame
the switch moves rather than whenever something next redraws them.

## Hosts

The renderer never touches a socket. It talks to a `DuelHost`:

- Desktop `host::install` starts the bundled `baylee-engine-local` through
  `host::process::ProcessHost`. The local session produces the same protobuf
  seat envelopes as a hosted table. The embedded adapter serves mobile and browser builds.
- `NetworkHost` (`src/net.rs`) is a websocket to the gateway's
  `/games/{id}/ws`, drained into the same `HostMessage` stream.

Both decode with the same function, so solo play is a real test of the wire
format rather than a shortcut around it. The binary picks between them on
whether it was handed a `SeatTicket`: `BAYLEE_GAME` + `BAYLEE_SEAT_TOKEN` in
the environment; a browser is handed none. A ticket
that will not connect is a hard stop, not a quiet fall back to solo play —
somebody is waiting at that table.

A third host plays a replay: `ReplayHost` (`src/replay/host.rs`), see
§"Replays".

New ordinary and practice tables disable automatic loop detection. The Create
table sheet's Adjust box (under *Starting rules*) offers Off, break once
(house rule), or draw on a mandatory endless loop under the caption *Loops*,
with localized explanations and keyboard stops. The
setting follows the same room configuration and readiness rules online and
offline. The local engine selects the static policy once; restart and local
replay select the policy in the record. A desktop restart is reconstructed in
its worker; its hash is checked before any state is published or kept file is
opened for writing. Legacy fixtures and certified challenge presets retain
their explicit policy.

Desktop games start `baylee-engine-local` (with the `.exe` suffix on Windows)
from the renderer's installation or active update generation. The client and
engine check the build, variant, rules, AI, protocol and view in a bounded
handshake before transmitting a preset or saved game over their private pipes.
A missing or incompatible engine interrupts local play. Presets and tapes retain JSON; view messages use
the existing positional wire codec. Resume input is bounded by the existing
256 MiB tape limit plus 1 MiB metadata, ordinary messages by 16 MiB, and record
prefixes stream in 1 MiB pieces. The renderer's accumulated record shares that
256 MiB bound, so a productive worker cannot grow the parent's copy without
limit. The UI queues at most eight commands and one
unconsumed response; overflow interrupts the game instead of losing an action.

On local tables with three or more seats, `Session::watch_after_loss`
keeps normal batching while the local player is in the game. Once that
player is out, the host yields after each house answer. The desktop
supervisor allows 150 ms between those ongoing views, cancellable on
exit, so two remaining house players cannot finish in a single frame.
The same seat keeps its original projection throughout.

The parent measures startup, unresponsive work and resident memory through
`baylee-worker`, outside the rules kernel. Thinking and renderer backpressure
are idle, not engine work. Dropping the host cancels without blocking a frame;
the supervisor kills and reaps its own child. A separate child input reader
observes owner-pipe EOF even if rules work hangs. The parent supervisor appends
new record chunks to the kept file and skips the verified prefix on resume.
Only the parent opens the settings store. Forced exit can leave multiple complete gzip members, which
the existing record reader accepts. This is process containment, not a sandbox
or a hard OS memory reservation. Local replay jobs use the same owned subprocess
and budgets, streaming bounded tape lines without opening the settings store.
Cancelling or replacing a projection terminates its worker even inside a stuck
rules call; partial results are discarded. A phone runs
the local game on a thread and a browser on the one thread a page has: neither
can start a second process.

`HostMessage::Interrupted` is a technical closure, with localized words and no
winner, loss, recent-game verdict or deck statistic. Before the first snapshot
the arrival screen offers its error exit; once seated the finish sheet explains
the interruption. Administrative closure remains separately identified.

## Replays

The scroll button in the transport pauses playback and toggles the event
history. Its adjacent arrows move between phases. Selecting a history topic
changes both arrows to the previous and next matching step and adds ticks
in the topic's colour. Stops wrap around, include each step once and end
before the first unverified frame. The counts in the panel describe only
the events through the playhead. The arrows can also reach later recorded
events in the same perspective.

Press a row's portrait or card to pause at the first frame containing it.
Press the smaller earlier-damage button to revisit that hit. The lookup
uses the recorded log length at each frame, so empty frames and batches
of multiple entries keep their exact position. A changed tape or perspective
invalidates the old controls. The speed buttons cover 0.5× through 8×.
Pressing the active rate restores 1×. On narrower windows use − or +.

The bar stores bookmarks locally for the displayed timeline. A star toggles
the current step. The bookmark button seeks to the next saved step, wrapping
at the end. The bolt visits up to twelve busy steps, taking the step with
the most new log lines per turn and requiring at least three. They describe
log activity only. Seeking and changing perspective leave the index in
place while it still refers to the same timeline. Opening another recording
clears the marks. Scrubbing stays accurate when dots visually merge.

The chart button pauses a replay at the viewer's own seat. It counts
named spells cast and lands played by that seat with cards it owns,
through the current step. The sample ends before the first unverified
step. A play must have an explicit owner and card identity in the visible
log. Folded repeats count, different printings of a face share a row,
and pressing a row jumps to its latest play. The counts describe this
one replay and say nothing about resolution, deck contents or win rates.
No data is saved or sent. Switching perspective closes the review, and
manually opened files have no personal review.

`.claude/b8/REPLAY-DESIGN.md` is the design. A replay is a spectator's table
driven by a tape instead of a socket.

- **`ReplayHost`** (`src/replay/host.rs`) is a `DuelHost` with `watching()`
  true, a `submit` that sends nothing and a `ready()` answered by the duel's
  one `Curtain`. Its tape is made off the frame: a kept record is projected on
  an owned desktop worker (`src/host/process/projection.rs`, sharing the native
  projector in `src/replay/projection.rs`), a
  hosted tape is `POST {gateway}/replays/{game}/tape` with the session (the
  last three kept in memory for the session, nothing on disk; a `502` asked
  once more), a tape or record file opened with `BAYLEE_REPLAY`. Its `seq`
  is its own ever-increasing count.
- **The transport** is client-core's (`replay::{Tape, Timeline, Transport}`):
  one step on is `Out::Show`, shown as a live table shows a frame (glides,
  cues at 0.5–2×); every other move is `Out::Jump`, sent as
  **`HostMessage::Jump`** and then the static, the view and the whole log to
  that step from line 0. `poll_host` answers a jump with `Duel::rewind`
  (`src/replay/rewind.rs`: every field of `Duel` named, forgotten if the frames
  told it, kept if the player chose it), takes a finished table back to
  `Playing`, places the next board without a glide (`table::Placing`) and
  drops the cues. `Duel::replay` is the host's `ReplayStatus`, written only
  when it differs.
- **The bar** (`hud/ledge/replay_bar.rs`, the owner's redesign of
  13.10.2026) takes the actions bar's whole place (the hand's sort tools
  step aside, the shelf says no sentence) on its own root and revision: a
  timeline with a numbered cell per turn as wide as its steps (own ivory,
  others slate), `seen` steps underlined, `unverified` ones banded, a red
  mark where a tape stops early, a brass needle; under it three groups, the
  two sides as wide so the transport stands on the centre line: the speed
  pills (½ 1 2 4 8) and where the step stands; start, a turn back, a moment
  back, a round brass play/pause, a moment on, a turn on, the end; whose
  table (a chip opening the seat picker) and the hand chip. Every control
  lights under the pointer and gives under a press (`ambience::Feel`). A
  sheet over it says *Rebuilding the game…*, a refusal, or why the tape
  stops (*Play on anyway* for a divergence). The clock is `Time` (virtual),
  so `/pause` and `/step` hold a replay. A replay draws no decision clock.
- **The hand folds** where the perspective shows none (the table; a seat
  whose player did not share, the tape header's `own`) and stands open
  where it does; the hand chip or `I` folds and unfolds it until the
  perspective changes (`replay_bar::BarUi`). It is the phone's hand drawer
  on every frame (`hand_drawer::slide_the_hand`, eased, `reduce_motion` the
  cut; the bar rides it, `RidesTheHand`), and the table takes the height
  (`Canvas::with_replay_hand`).
- **Any seat's view** (REPLAY-DESIGN §18.3): the seat picker lists the
  viewer's seat, every other seat, the table, all hands; a lock beside a
  seat whose hidden cards stay hidden (its player unticked the consent; the
  house and models always share). A hosted tape is asked for that seat and
  the gateway masks it; a local record holds every hand.
- **The Replays tab** (`Hub::Replays`, `src/lobby/replays.rs`, desktop only)
  lists this computer's kept records and the account's hosted games
  (`GET /replays`, a page of 20, *Older online games*), grouped by day, newest
  first, filtered by source (All, Against the house, Online, Archived),
  result and a query over players and commanders. Nothing is deleted from
  it: a row's `⋯` *Archive*s it (a kept record moves to `records/archive/`,
  out of the retention's reach; a hosted game is `PUT
  /replays/{g}/archived`, its record stays on the gateway) and *Unarchive*
  brings it back from *Archived*. The same menu holds the consent for a
  hosted game (*Let others see my hand and deck in this game's replay*,
  On/Off, `PUT /replays/{g}/share`), which the end sheet of a hosted game
  shows ticked over its ways. A choice the gateway did not take goes back to
  what still holds there, on the sheet as in the list. The sheet hears the
  answer while it stands (`replays::hear_share`; every other answer waits for
  the lobby), sends one change at a time, and says *shared* where no answer
  came and the hand may be visible. Until the gateway has said so the box
  holds a clock and *Sending …*, never an empty square; why a change was not
  taken stands behind its words until the next press. A page of the list that
  did not come is said and can be asked for again, the first one with *Retry*
  under the list. A replay opens as `Screen::Replay`, never
  `Screen::Seated`; leaving it comes back to the tab. *Watch replay* stands
  on a finished game's end sheet (a local game, a hosted one the player sat
  in); a replay's end sheet offers *Watch again*, *Watch from…* and *Back to
  replays*.
- dev-control: `/state.replay` (step, steps, turns, playing, speed,
  perspective, check, stop, loading, problem, verify) and `POST /replay
  {"command":"seek","step":42}` (`toggle`, `step` with `by`, `turn`,
  `next_phase`, `start`, `end`, `faster`, `slower`, `perspective` with `to`
  and `seat`, `play_on`, `cancel`; the bar's own `hand` and `picker`).

### When the socket goes away

The client keeps the last board on screen while the seat reconnects.
`NetworkHost::redial` requests a new single-use ticket, then queues
`ResumeGame` and the seat's `SeatMind`. An attach supplies the current
projection even when the sequence in `ResumeGame` is already current.
The link stays `Connecting` until the client decodes a view on that socket.
Opening the socket or receiving a clock reply cannot release the old controls.

The old socket may have delivered the last move without returning its
acknowledgement. Discard outstanding local answers, one-shot seat settings
and unfinished batches and mana plans. No action crosses the reconnect in
either the renderer queue or the transport queue. The server sends the
current question again if the player still needs to answer. Protected ranked
seats retain Central's separate certified proposal journal and acquire
replacement bindings through the account worker.

For an ordinary playing seat, ten seconds without traffic prompts one
`ClockProbe`. Another ten seconds without a reply or other traffic closes
the transport and starts the usual retry schedule. The first view on a new
socket has a separate 40 s deadline covering the gateway's 30 s engine wait.
Spectators send no probes. See also [app suspension](mobile.md#returning-to-a-hosted-game).

- **`DuelHost::link()`** reports `Down` when the retry schedule may dial.
  `Connecting` prevents parallel attempts. A socket error can end a dial
  even on platforms that send no subsequent close event. `Local` and `Up`
  settle the schedule. `RankedHold` leaves recovery to Central. `Closed`
  and `Refused{table}` (#271) are final and the bar explains why.
- **`Retry`** (`baylee-client-core/src/reconnect.rs`) starts at 0.5 s,
  doubling to a 15 s cap. The table's reconnect window can extend the usual
  twelve attempts. A foreground transition can advance the next attempt
  without resetting the count, the delay for subsequent attempts or the
  record of ticket refusals.
- **`keep_the_table_connected`** runs only in `Opening` and `Playing`.
  A finished game can close its socket without causing another dial.

The banner is drawn from `link()` every frame, **not** through
`Duel::last_error` — that field clears in `Duel::submit`, a call a
disconnected player cannot make, so the words would have outlived the
disconnection they described. It is a `Phrase` on `Duel`, so the decision
stays where a test can read it and the words stay in the overlay, which is the
only thing that knows the language.

#### What the banner may claim, and why it cannot count

*Since 22.10.2026* the schedule also dials on until the table's window has
passed (`Retry::hold_for`; the window has been 180 s by default since
10.10.2026, longer than the twelve dials below). A client that stopped at
120.5 s gave up a chair the table was still holding for it, which the owner
met as a connection that was lost and never came back. When it does run out,
`reconnect::gave_up` picks the sentence: a seat whose ticket was refused
(`401`) on every dial is told its sign-in ended or the seat was taken up on
another device, and to sign in again in the lobby (`LinkSignInEnded`); a
Central session lives 30 minutes and is never renewed
(`docs/central-login.md`), and the gateway then refuses the seat. A single
refusal says nothing: the gateway answers a failed Central check `401` too.
The rest of this section is the reasoning as it stood before.

The schedule outlives the thing it was reassuring the player about. Twelve
dials land at t = 0.5, 1.5, 3.5, 7.5, 15.5 and then every fifteen seconds to
**120.5 s**. `HouseRules::reconnect_window_secs` was shorter than that on all
four presets — 30 s or 60 s — though not on every table that can be opened,
since a room may ask for anything up to an hour. When it does expire,
`Session::stand_in` gives the chair to the house, and for the rest of that
second minute the client was saying "reconnecting…" over a seat somebody else
was answering for.

Dialling on is right and did not change: `SeatAttached` runs `hand_back`, so
the twelfth dial still returns the chair. What changed is that there are two
sentences now, turning at `Retry::brief`.

**The client still cannot say when the handover happens, and now it knows
whether one is coming.** The half that cannot change is that **the client is
disconnected for exactly the window it would be counting down**, so the moment
of the handover is not observable from here however much the client is told.
That is why the second sentence is in the future tense — *"the house will
answer for your seat until you are back"* — rather than the indicative.

The half that did change is the window itself. `reconnect_window_secs` is not
60 — 60 is the `casual` preset, `blitz` is 30, and
`gateway/src/clock.rs::resolve` accepts anything from `MIN_RECONNECT_SECS`
(10) to `MAX_SECS` (3600) from whoever opened the room. The client used to be
told none of it and guessed, and the guess was a constant: `PATIENCE` was 8 s
*because* 8 is under the gateway's floor of 10, so the second sentence was
always early. `GameStatic::reconnect_secs` (`VIEW_VERSION` 26) is that number
on the wire, and `reconnect::Window` is what a client has been told about it.

**The guess was wrong in two directions and neither was the one it was written
to prevent.** The floor of ten is the *gateway's*, enforced on a room; the
engine takes any window at all, including zero — and zero there is not *at
once*, it is *never*. `EngineRunner::clock` returns no deadline for it and
`a_table_that_never_gives_up_a_chair_never_takes_one` pins that, so at a table
seated by a harness with a zero window the bar promised a handover that was
never coming, for the whole of a two-minute outage. And at a window of one to
nine seconds — which a room cannot ask for and a harness can — it promised it
late, after the chair had already gone.

Both fall to one rule: **the wording turns at whichever comes first, the cap
or the window, and does not turn at all without one.** `Window` is three
states rather than an `Option<u32>` because *nobody told me* and *this table
waits forever* are different facts that happen to want the same sentence, and
flattening them would make the agreement look like an accident. `PATIENCE`
survives as a readability cap — at an hour-long window the second sentence
would otherwise wait an hour — and stops being a claim about a constant in a
process this crate does not link. The `const` assertion that pinned that claim
is gone with it; what replaced it is a test over a range of windows that
straddles the cap, because a bound written where nothing can check it is the
`RAIL_WIDTH` defect in a different file.

Two things a `Retry` unit test cannot see, both now covered in
`reconnect_tests.rs`. The schedule **does not advance during a dial in
flight** — `tick` must not run there or a slow socket is dialled underneath
itself — so how long the player has been gone is a second accumulator
(`stayed_down`), fed from both arms; measured by the schedule alone, one
slow-failing socket would have held the short sentence up for as long as it
took to fail. And `Connecting` and `Down` **alternate** for the whole of an
outage, so both arms take their sentence from one `link_note` helper: the
`Connecting` arm named `LinkLost` outright, which on a capped schedule would
have flipped the bar between two accounts of one outage every fifteen seconds.

### The clock a player is on

A seat was given no clock at all: on the default preset a player saw nothing
for ten minutes and then lost a decision in silence. `PlayerView`
`decision_remaining_ms` is the number (`VIEW_VERSION` 25), **relative**
milliseconds from the moment its view was built, so the client counts down
from it and takes the next view as the correction — an absolute deadline
would make this machine's clock a rules question.

The owner's question on #69 was not "how many seconds" but **"does the player
ever see the clock, and from when"**, and the answer then was the warning: the
number appeared in a question's last minute. **On 08.10.2026 the owner
reversed it**: the client always shows the time, `m:ss`
(`decisionclock::mmss`: `3:00`, `0:09`, `60:00` at most), from a question's
first second, beside the question or in the button the clock presses alike.
The minute is still the first warning, flat rather than a fraction of the
table's limit (`DecisionClock::LOW_AT` 60 s, so at `blitz` every question *is*
the last minute): `Cue::ClockLow` sounds at 60 s and again at 10 s
(`LAST_CALL`), and the cell beside the question turns with
`decisionclock::Urgency` — the shelf's soft ink while calm, `CANDLE` in the
last minute, `DANGER` in the last ten seconds — since its appearing no longer
marks the minute. A number in a button keeps the button's ink: it is part of
what the button says. Both cells are reserved `60:00` wide (an hour is the
gateway's ceiling), so nothing beside them moves as the digits change.

**Every player's plate carries its own clock** (owner, 08.10.2026), at every
seat: a clock icon (Font Awesome's `clock`, `glyph::CLOCK`) and the time that
seat has left, in a small pill beside the plate. It is fed by
`PlayerView::clocks` (docs/protocol.md §"Every seat's clock, at every seat"),
counted between views by `decisionclock::SeatClocks` (no sound: the sound is
this seat's own, rung by `DecisionClock`), and drawn by
`hud/seatbar/plateclock.rs`, which is **not part of the plate**: it reads the
plates' anchor for what stands beside them (`hud::plate_beside` →
`PlateBeside { quad, tilt, scale, along, away }`) and stands its own box at
the plate's free side, along the mat's edge, turned and scaled with it
(`plateclock::beside`, the one function that says where). One `PlateClock` per
seat under its own `PlateClockRoot`, built when the seats change and never on
a view; `tick_plate_clocks` counts, places and writes past change detection,
each write guarded, so a clock costs a `Text` write once a second and a camera
standing still moves nothing. Hidden for a seat on no clock and wherever the
plate is not drawn (under the hand, a tear, off screen). Its ink follows
`Urgency` too (`INK`, `ACTIVE`, `DANGER`). A local game is untimed
(`LocalHost` runs no clock, so a limit there would only be drawn).

Three decisions worth keeping.

**The sound is latched per question, and a question is told from a correction
by size.** The view carries no question identity and `Pending` has no
equality, so `DecisionClock::RESTART` is the rule: a rise of more than a
second is a new question, because a correction is this client's count against
the engine's and differs by a network hop, while a new question restarts at
the table's limit, which `clock::resolve` will not let below ten seconds.
Without it `blitz` would ring on every view of the same question — and the
acting seat is re-sent its own question every time anybody at the table says
anything. That floor is the **gateway's**: a room cannot ask for less, a
local harness can, and at a one-second table seated by `dev-table` the sound
becomes a tick. Named rather than guarded, because the alternative is a
question identity the wire does not carry — and because a limit enforced in
one layer says nothing about the layer beneath it, which is the mistake
`PATIENCE` one section up was *making* until the table's own window reached
the client. This one stays named: `decision_secs` is on the wire too, but a
sound that fires at a fraction of the table's limit is a different decision
from a sound that fires at a minute, and nobody has asked for it.

**Every seat's time is drawn, each in its own place, and only this one's is
rung.** The view publishes the awaited seat's remainder to the whole table
deliberately, so that a long pause reads as a clock rather than as rudeness.
Since 08.10.2026 another seat's time stands beside that seat's plate, and the
shelf counts **this seat's own clock only** (`Duel::receive_view` syncs
`DecisionClock` with nothing while `awaiting` is another seat; in the
mulligans `awaiting` is this seat while it still decides): a second copy
mid-shelf read as a stray (`the_shelf_shows_no_clock_while_another_seat_decides`).
A *sound* every time an opponent thinks for a minute would be a metronome,
landing exactly when this player is reading the board — the same rule that
makes `Cue::YourMove` a flank rather than a state.

**The cell's presence is gated on the revision; its value never is.** A
`LedgeRevision` field holding the seconds would rebuild the whole shelf once a
second for the last minute of every question, taking every `Feel` on it back
to rest; so the revision carries a `bool`, the tree changes twice per question,
and `count_down_the_decision` writes the digits in place. It touches no
`Node` — the cell is given `clock_width()` when it is spawned, reserved for
the widest number it can hold, because a cell that resized as the digits
changed would shove the sentence sideways once a second. The write is guarded
on the string having moved: assigning an equal `Text` still marks it changed,
and `bevy_text` re-lays every glyph of a component it is told moved.

**The seconds stand in the button the clock will press** (#258). The owner:
*„Der countdown/timeout gehört in den Button Text von dem Button der
‚gedrückt' bzw. als choice akzeptiert wird, wenn der Countdown abläuft."* The
clock answers a timed-out seat with the answer that does nothing where the
question has one (`baylee_engine::choice::timeout_answer`,
docs/protocol.md §"What the clock answers"), and the client reads the same
function: `ledge::clock_answer` turns it into the button that sends it.
Pass priority is the priority row's Confirm ("Pass 0:12"), an empty
declaration is "None", keeping the hand is "Keep", and a declined "may" is
"No". The ledge then builds its `DecisionClockLabel` inside that button,
after its words and in their ink, at `LABEL_PT` and as wide as `60:00`
(`button_clock_width`), instead of the cell beside the question. It is still one
label, so `count_down_the_decision` writes whichever was built. The cell
remains for everything else of this seat's own: a question the house
answers (a discard, targets), an armed deed,
and the client's own cast chooser, which takes the answers off the row.
`clock_answer`'s test sends every such button through `Interaction`, so a
number on a button is an answer that button really sends.

What is **not** here is the other half of #69 — stating the limit once, in the
room and on the seat sheet. That needs the limit to reach a client at all, and
it does not: see the section above for why a client cannot be told a window
while it is inside one. It is gateway's #98, at `VIEW_VERSION` 26.

Running out reports `DuelReport::Unreachable`, once rather than once a frame.
Its own variant, because the gateway's `Error` envelope carries the engine's
refusal of a *single action* through `DuelReport::Failed` — a shell that
returned to the lobby on every `Failed` would eject a player for a misclick.
Nothing reads `DuelReport` yet; `Unreachable` exists so that whatever does can
match on it rather than on prose.

### Everyone decides their opening hand at once (#257)

Before turn 1 every seat is asked its keep-or-mulligan, and then its bottom
cards, at the same time, and turn 1 begins when the last seat has kept (a
house rule over CR 103.5's turn order; the engine's mulligan says so). The
view carries it from `VIEW_VERSION` 32: `PlayerView::deciding` is the seats
still deciding, empty from turn 1 on, and while it is not empty `awaiting` is
per view — this seat while it decides, nobody once it has kept — and
`decision_remaining_ms` is this seat's own remainder or nothing
(docs/protocol.md §"How long a seat has left"). Three readers follow.

- **Who the table waits on is one predicate.** `board::is_awaited(view,
  player)` reads `deciding` while it is not empty and `awaiting` otherwise.
  The mat's rim (`Standing::Asked`, through `SeatPod::is_awaited`) and the
  seat bar's caret both call it, so before turn 1 every seat still deciding
  glows and wears the caret at once. Read off `awaiting` alone, a seat that
  had kept saw a table waiting on nobody.
- **A seat that has kept is told who it waits on.** A host sends each seat
  only its own question and `flush_outbox` drops the interaction once the
  answer is sent, so from its keep until turn 1 a seat holds no question and
  the shelf stood empty over a hand it could not play yet.
  `Prompt::after_keeping` reads the view instead: "Waiting for {name}" for
  one seat, "Waiting for {n} players" for several (the carets say which).
  `Duel::headline` is the one chain — the cast chooser, else the question,
  else this — that the ledge draws and the overlay rebuilds on.
- **The clock needed nothing.** `DecisionClock::sync` already counts only
  when `awaiting` is this seat, which in the window is this seat's own
  question; a seat that has kept is shown no other seat's clock, because with
  several running a bare number would not say whose it is.

Two readers of `awaiting` are left alone on purpose: the stack panel's
"waiting for" line, because the panel is only drawn over a non-empty stack
and there is none before turn 1, and `compute_owed_plan`, because no payment
window opens before turn 1 either. Against the house offline none of this is
visible: the house keeps for its chair before the first view is sent, so the
wait only appears at a table of two or more players.

### The table opens for everyone at once (#256)

A networked table does not start until every seat has drawn it
(docs/protocol.md §"The curtain"). The client's half:

- **It prepares the lineup behind the cover.** The room, local deck and
  Ranked handover let the client start layout and load art early. The
  validated local room (including one-click duels) and a Ranked pairing
  with both identities can appear before the first engine view. Other
  provisional seats wait for the authoritative list before reveal. The
  client gives optional profile, deck and picture reads up to one second
  after receiving seats. A failure keeps the ordinary fallback. A late
  reply can update the existing slots without restarting the entrance.
- **It leaves five seconds to read.** The lineup dissolves in as one group.
  Five seconds of reading time start after that entrance. For a fresh network
  game, the client can signal readiness after 3.5 seconds and the server's
  1.5-second lead covers the rest. Local games, early curtain messages and
  rescheduled starts share the earliest departure time. The portal flight
  follows. Errors and cancellation remain available without this wait.
  If a late network seat sees an open curtain and its own decision clock
  already running before its first ready, it resumes with a short dissolve
  instead of replaying the opening.

- **It says so after rendering.** `arrival::prepare` calls `DuelHost::ready`
  after fonts, visible card textures, GPU images/meshes and render pipelines
  are prepared (`Duel::ready_sent`). A fresh `Static` before the table opens
  invalidates the previous acknowledgement. `poll_host` retains first-view
  acknowledgement only for an embedding with no renderer. The table's own
  shaders come to the renderer one a frame (`pipelines.rs`): a browser and
  macOS translate every shader that became due within the frame, and a dozen
  at once stopped the picture.
- **It enters on server time.** `ClockProbe` estimates the server clock;
  `TableLoading` schedules the shared portal after all human seats are ready.
  `Opening` draws the covered table and holds input throughout the flight.
- **It holds, and does not drop.** Before `HostMessage::Curtain` the engine
  reads nothing a seat sends, so `flush_outbox` keeps the outbox until the
  curtain arrives (`Duel::curtain_up`) and sends it on that frame. The outbox
  is not empty that early: `run_autopilot` sends the standing ability orders
  as soon as there is a view. No question arrives before the curtain, so a
  player has nothing to answer until then.
- **It never closes again.** `curtain_up` is cleared only by the
  `Duel::default()` a new game starts from. A reconnect or a lag resync
  leaves it set.

`LocalHost` sends `Curtain` last in its first batch: one seat, nobody else
loading, no clock.

## The lobby

Without a ticket the binary adds `LobbyPlugin` (`src/lobby.rs`) instead of
opening a duel, and the client produces its own ticket: register or sign in,
save a deck, open a table or join one. On a granted seat it builds the same
`SeatTicket`, connects the same `NetworkHost`, and sends `DuelCommand::Open` —
from there nothing above the host can tell this game from one the command line
handed it.

The split is the same one the duel uses. `baylee_client_core::lobby::Lobby` is
the whole state machine — screens, form fields, one request in flight at a
time — and answers input with a `LobbyRequest` rather than performing it; the
plugin turns that into an `ehttp` call and feeds the outcome back as a
`LobbyEvent`. So the flow is tested without a window, and the mapping onto the
gateway's routes is tested without a gateway.

**Which gateway.** An address typed into the gateway form is not saved as
typed. The client asks it `GET /info` first (`docs/protocol.md` §"Which gateway
is this? (`GET /info`)"), and saves it only if a gateway answered: one that
answers `/info`, or one from before that route that still answers
`GET /auth/config`. If nothing answered, the address stays in the field with a
refusal under it. Every saved address is asked again at startup and when it is
chosen, and its row shows the operator's name over the address and the version.
The version is green when this client's protocol and view versions match,
red with a warning mark when either differs, and amber with a mark when the
gateway is too old to say or not answering. Pointing at the mark shows why, in
a hint drawn outside the retained tree like the card preview (`lobby/hint.rs`).
The verdict is a colour and never a refusal: an incompatible gateway is still
saved, and whether a game opens is decided by the view check on its first
frame, as before. Everything a gateway sends here is untrusted, so
`client_core::lobby::gateway_info` drops control and bidi characters and caps
the name and the version before anything is drawn.

The front door's colophon ends on the source line (AGPL §13, #270): the
address the chosen gateway gave in `/info`, else this build's repository.
Since #299 it is a link (underlined, `Press::OpenSource`) that opens the
address in the player's browser through `webbrowser` (its `hardened`
feature: http(s) only), and on a tablet or a desktop the same address is a
QR code under it (`lobby::source`, two logical pixels a module, nearest
sampling, the standard's quiet zone, near-black on paper). A phone draws no
code, since it cannot read itself. Both are drawn, and the address opened,
only when it passes `gateway_info::web_address` again at the door
(`source::keep_the_code`, `source::open`), because a hostile gateway's
answer is the thing being drawn; otherwise the line stays plain text.
`docs/legal.md` §6 is the reason for the line.

**The gateway's legal notice** (13.10.2026): a gateway that names an
Impressum in `/info` (`impressum`, `docs/protocol.md` §"Which gateway is
this?") gets a link `Legal notice (Impressum) · <host>`
(`Phrase::ImpressumLink`) on the front door's About sheet (under the
source line), on the terms sheet (under its title) and in Settings →
Network (beside the gateway's facts). The host is always in the words, so
the player sees where it leads. It is kept only when it passes
`gateway_info::legal_address` (`https://`, a host, no user before it, no
whitespace, control or bidi character, at most 200 characters), and a
press (`FrontPress::OpenImpressum`, `SettingsPress::OpenImpressum`) opens
exactly that address through `lobby::source::open`, which asks
`front::impressum_link` again. A gateway that names none, or has not
answered, draws nothing.

**Framing and empty states.** The front-door composition uses vertical auto
margins above the fixed legal footer on tablet and desktop. Spare height centres
the logo and form together; when height runs out, the margins collapse and the
whole form remains reachable by scrolling. Phones start at the top. Desktop
forms are 600 logical pixels wide, with 44-pixel controls; the gateway save
button keeps its intrinsic label width instead of wrapping into a taller key.

The lobby has a centred 1480-pixel maximum width. Its heading, search tools and
room form are separate rows; captioned fields and buttons align at their bottom
edges, placeholders stay on one line, and the seat count stays together. The
non-scrolling headers do not shrink over one another. Phones scroll the whole
lobby, with panels sized to their content; desktops scroll the panel area.

`lobby::empty` draws three original geometric card backs above a centred title,
explanation and context-appropriate actions. A new collection offers house decks
or a new deck; hosting controls appear after choosing a deck. An unsuccessful
table search has a distinct explanation and `Press::ClearSearch`, which empties
the query and requests the first unfiltered page. A selected deck keeps just one
room-submit control rather than repeating it in the empty listing.

**Playing as a guest** (#269; `docs/protocol.md` §"Playing as a guest").
When the chosen gateway's `/auth/config` says `guests_enabled`, the sign-in
face draws the guest's way in first, above the tabs and ruled off from them:
a box for the name to play under (empty is the gateway's `Guest`) with
"Play as guest" beside it, the gateway form's address row in shape and
behaviour, Enter in the box pressing the button. A gateway that has said
nothing about guests is offered none: it may have no route for them.

A guest is its session, so the client keeps it: `ClientSettings::guests` holds
the token and handle per gateway address, and the entry then reads "Continue
as Guest#1a2b" and goes straight to the tables with that session, without
asking the gateway first; if the session has ended, the deck list that
follows is a `401`, the kept guest is dropped and the player told
(`Lobby::session_ended`). That makes the settings file a credential store,
so it is written `0600` on unix, new or over an old one
(`settings::store::write_at`), and `KeptGuest`'s `Debug` prints no token.
In a browser the token sits in `localStorage` under `baylee:client-settings`
with the rest of the settings, readable by any script on the client's origin
and with no mode to narrow; it is never logged, there or natively.
Removing a gateway from the list leaves its guest kept, as it leaves an
account's decks on the gateway.

For the whole of a guest's visit the tables screen says what a guest is:
deleted with its decks about thirty days after its last visit (29 to 30:
the gateway renews a guest's session at most once a day, on any call made
with its token, `docs/protocol.md` §"Playing as a guest"). Signing a guest
out asks first, because nothing signs in as a guest again; on yes the kept
guest is dropped and the session ended on the gateway, which deletes the
guest. Every sign-out now ends its session on the gateway
(`LobbyRequest::LogOut`, fire and forget: the lobby has already forgotten
the token, and a gateway that did not hear it lets the session lapse). The client has no sleeve or mat
upload yet; the gateway refuses one from a guest, and a control for it has
to be hidden from a guest (`Lobby::guest`).

**Deleting the account** (#292; `docs/protocol.md` §"Deleting an account
(#292)"). The settings screen's header carries "Delete account" while an
account or a guest is signed in. It opens a confirmation over that screen,
drawn from the lobby's own state (`Lobby::deleting_account`,
`lobby::confirm::draw_deletion`) and not from `Destructive`, because it
types into a field and answers the gateway. A registered account types its
password again, into the confirmation's own box (`Field::AccountPassword`,
never the sign-in form's), because a session left signed in on somebody
else's machine is not enough; nothing is sent without it. A guest has no
password and confirms on its session alone. The request is
`DELETE /account` signed with the session and a JSON body, `{"password":…}`
or `{}`, since the gateway refuses an empty one. A `204` forgets the session
here as a sign-out does, drops a kept guest, and says "account deleted" at
the front door. A wrong password (`403`) or too many tries (`429`) leaves the
session good: the confirmation stays up with the gateway's words under the
box, and what was typed is cleared. A `401` is the session already gone,
as everywhere, and closes it. Enter sends and Escape cancels, which gives
the caret back where it was.

**Rooms.** The table screen lists every room the gateway knows and draws each
one seat by seat: who is sitting there, whether they are a person or the AI,
at what difficulty, what they brought, and whether that chair is ready. A host
opens a room by picking a size (2 to 8) instead of pressing one "host" button,
and from then on every chair is a row of controls — the host's rows switch a
chair between a person and the AI, pick the AI's difficulty, and hand the room
to anyone else sitting at it; everyone else's row is read-only except for the
one chair that is theirs, where the only control is which deck to bring.
Sitting down is a tap on an open chair; standing up is a tap on your own, and
it no longer takes the table with it when the person standing up is the host.

Two buttons on the table's own row, because they are two different claims:
**Ready** is this player saying so and every player has one, **Start** is the
host's and is greyed until the listing says `startable`.

**The list arrives by itself.** `lobby/feed.rs` holds a websocket to
`/lobby/ws` carrying the page this client is reading, re-sent whenever anything
in the lobby moves — a chair taken, a room started, a game over. It is opened
for the *query*, not just the account, so typing in the search box or stepping
a page closes it and dials again; that is also why the URL is built from the
same `GameQuery` the HTTP route uses. A socket that could not be opened is
retried every four seconds, and `Feed::live()` is what the old two-second poll
now waits on: it runs only while nothing is pushing.

A panel takes its height from its content with the screen as a floor
(`align_self: Start` plus `min_height: 100%`). Stretched to the row instead —
what a flex item does unasked — it is exactly one screen tall while its rows
carry on past the bottom, so a scrolled list leaves its own panel behind and is
drawn straight onto the backdrop. Nine tables was the first time anything was
long enough to show it.

**SEARCH** matches a table's name and its host's, and **‹ Back / More ›**
appear only when there is more than one page — a lobby with four tables in it
should not have to explain what page it is on. Both are sent to the gateway
rather than filtered here: the client holds one page, not the lobby.

One box, two uses: **ROOM PASSWORD** locks a room as it is opened and is what
a locked one is joined with. Never two boxes — they are never both wanted at
once — and it is spent on the next open or join and then cleared, because a
password left lying in a text box is the next room's password by accident.

Both boxes on this screen are typed into for the first time: text entry used to
be the sign-in form's alone, so the room password box could be focused and not
filled. Tab rings between the two, Enter runs the search, and `typing_here()`
is what stops a keystroke landing in a field the screen on show does not draw —
the caret survives a change of screen, and without that guard a password ends
up half-typed into a search box.

The seat rows are drawn from the listing verbatim, which is why they carry no
account ids — the client is shown display names and a `you` flag, and has
nothing else to leak.

Hosting an open table is the one asymmetric case. A game against the house and
a join are both playable the moment the gateway answers; an open table holds a
seat whose game does not exist yet, so the lobby keeps the table screen up with
a banner until somebody sits down opposite — which reaches it on the feed, the
table turning `"playing"` being a lobby change like any other. Opening the seat
socket earlier would connect and close again with nothing on it.

The deck list offers *new*, *edit* and *delete*, all of which open or act on
the builder below. Two buttons stay because nothing else does their job: "add
the starter deck", which posts the acceptance file's `Allytifact` rows in one
tap, and "play the house AI offline", which installs a `LocalHost` and needs
no account at all. A finished game gets a "back to the lobby" button, which
closes the duel and drops the host with it.

That is also where an **offline table stops existing**. Offline the table *is*
the host in this process, so the game ending ends the table — and nothing used
to say so. The room went on being listed as `yours` and `"playing"`, so the
next listing made `Lobby::reclaim_a_seat` ask for the ticket to that chair,
and the offline performer, which has nobody to ask, refused it in words. A
player who had done nothing but finish a game came back to a red line in the
corner beside a table still described as running. `came_back` closes it now,
and `reclaim_a_seat` asks nothing at all offline: it exists to recover a
ticket that died while the table lived on at a gateway, and offline a seat
cannot outlive the table it belongs to.

And the end of a game is **not a refusal**. `Tone` is the only thing that
tells the two apart and the lobby draws a refusal in red, so leaving a seat
has two doors — `Lobby::unseat` for a table that could not be reached, and
`Lobby::stand_up` for one whose game is over. Every finished duel used to put
its own ending up there in the colour that means somebody has to do something.

The lobby is `DuelPhase::Closed` only, and brings its own 2D camera — the duel
brings its own and the two never coexist.

### The shell's own keys

The table's keymap (`Preferences.keymap`) holds `C`, `Tab` and most letters,
so the screens outside a game have a second one, `ShellAction` in
`Preferences.shell_keys` (`client-core/src/shellkeys.rs`; the design's
`KEYBOARD.md` is normative). It differs from the table's in three ways: a
chord is bound by the **character** a key produces (`/` is `Shift+7` on a
German keyboard) or by the physical code (digits, arrows, F-keys); `command`
stands for ⌘ on macOS and Ctrl elsewhere, so one account-wide map is right on
both; and a rebind onto a held chord is refused, naming the holder, until a
second request takes it. The map is always written to `/settings`, as the
table's is: the gateway merges per top-level key, so a key left out would
keep a rebind the player has since reset.

`shellkit::keys` resolves every key event against a context stack — text
field, menu, sheet, screen, global, innermost first — that the screen on show
writes (`ShellStack`; the lobby's in `lobby/shortcuts.rs`) and the kit
narrows (a focused kit field, the `?` overlay). A focused field owns every
printable key: only chords that edit no text pass it (`Ctrl/Cmd + = − 0`,
`Ctrl/Cmd+/`, `Ctrl/Cmd+,`, `Ctrl/Cmd+R`, F-keys). At a table the resolver
does not run at all, so the table's keymap is alone. What resolves is a
`ShellFired` message: the kit answers the text size and the overlay, the
lobby the screen moves it has doors for (`1 2 3`, `Ctrl/Cmd+,`, `/`, Refresh,
New deck); the rest resolve and are logged for the packages that build their
screens. Where the lobby types into a field today (the sign-in form, Play's
search box once it has the caret, the builder), bare keys stay text.

Focus is `bevy_input_focus`'s `InputFocus`, moved by the kit's own walker
(`shellkit::focus`), not by `TabNavigationPlugin`, whose window-wide Tab would
fight the table's next-phase key. Every focusable kit control carries a
`Stop` naming its `TabOrder` table and its place there; Tab walks the active
table in that order (a modal table — a sheet, the overlay — while any of its
stops is drawn), arrows walk a composite's items, a pointer press focuses
without the ring, a key shows it (an `Outline` in `ACCENT`, 2 px out, toggled
by colour). The tests walk the same tables the walker does, and fail on a
drawn stop the table does not name or a name nothing draws. `?` or
`Ctrl/Cmd+/` opens the overlay: every shell shortcut with its current key,
searchable, Enter runs the highlighted one, focus goes back to its opener.
`/state.shell` reports the focus, the stack, the overlay, the resolver's
count and the actions it fired; `/key` takes a `"char"` to play a layout.

### One glass for every container

Owner, 26.11.2026: the client stood in three looks (the sign-in card's
glass, the leather the lobby's big panels borrowed from the hand HUD, and
flat panels); every container now wears the sign-in card's ("dieses
Glas-Ding"), and only the Tower keeps its gilded frames. `shellkit::glass` is
the one place it is decided: smoked blue glass in three stops lit from the
head (`glass::ground`) and a cut-glass rim, warm on its upper edge, cool on
its sides, a shade darker at its foot (`glass::rim`); `glass::pane` is both
over a transparent fill (a second quad would darken it) with the card's
shadow. The material comes in three densities of the same hues
(`every_density_is_one_glass`):

- **Clear** (α .60 / .54 / .64): over the front door's vista, the sign-in
  card and its small dialogs.
- **Reading** (α .93 / .90 / .93): every panel, sheet, dialog and window over
  the lobby's painting or a scrim: the activity tiles, the tables, the
  hero, the recent games, decks, room, builder, replays, settings, the Daily
  and Weekly and Tower expedition panels, the chat window, the contacts
  drawer, the chat's sheets. Measured, not chosen: `muted` and the chat's
  soft ink keep 4.5 : 1 over the tavern fire blended in linear light at
  every stop (`the_reading_glass_keeps_quiet_ink_over_the_fire`).
- **Solid** (α .985 / .98 / .985): menus, popovers, the header's popovers,
  the bell's list, the donation sheet and the chat window while it floats,
  where the glass stands over words with nothing dimming them.

A surface whose `BackgroundColor` is animated (a hover's `Feel`: tiles,
rows, pills, toasts) keeps a flat fill, since the gradient lies over the
fill and would hide its hover; a card inside a pane stays a flat inset, not
glass on glass. A dialog keeps its own accent rim where it has one (the
donation sheet's rose, the memorial's brass).

A container's head reads the same way too: the glyph on a glowing emblem, the
title bold beside it and a short accent bar under it, as the sign-in and
gateway cards wear it (`parts::title_lockup`), on the tables, the replays and
the ranked page; a head that rewrites its words in place (the ranked page's,
as the account signs in or out) writes the title's own text, which the
lockup returns.

### The shell's header and strips

The lobby, multiplayer list, deck shelf and editor mark their padded
content with `PageBody`. Only this area slides on navigation, within its
gutter, over 160 ms. A rebuilt page continues the current transition.
Headers and modal surfaces keep their own positions. Reduced motion
places the page at its destination immediately.

Every signed-in lobby screen and the builder use the shell's shared header
frame and status controls (`shellkit::header`). The builder replaces the
navigation with its breadcrumb, editable deck name, compact icon actions
(Import, Export, History, Save), save state and overflow menu; the existing
unsaved-draft confirmation and shortcuts still apply. Both headers and the
seated strip use the same subtly translucent animated surface, with no opaque
backing behind it. The lobby adds Play · Decks · Replays. The right end
carries the gateway pill with the gateway name, online players, waiting
tables and running games. The narrow layout keeps the online count. Its
popover separates gateway totals from seats on the current page. Unknown
counts stay distinct from zero. The other controls are the settings gear, the
bell, and the account pill (`GET /me`'s handle; offline, no account: the
gateway pill's menu is the way back to the gateways). `/me` and the stats
are side questions off the lobby's one-request chain (`http::ask_aside`,
dropped by the gateway epoch, a `401` ends the session). The lobby feed
includes the three totals with its table page. `GET /lobby/stats` supplies
the fallback when the feed is down. The client checks `/info` every five
minutes so an upgrade under a running
client turns into the "Update required" strip. Only the side behind is
named (`gateway_info::Warning::behind`): a client newer than its gateway
is told that its games open once the gateway is updated, never to update
itself (04.12.2026). Each answer is written only
when it changes, since a write is a rebuild.

Below it, the seated strip ("Seated at … · 3 of 4 seated · 1 ready",
Return, Leave at a waiting table; "Playing at …", Return alone) stands on
every screen but the room itself (`strips::in_the_room`); on a Phone it
folds into the header as the gold Return pill in the gateway dot's place.
`r` is its Return. The reconnecting strip stands while a feed that was
live is down (`feed::follow_the_feed`), with Retry now. The bell rings for
somebody sitting down at or leaving the player's waiting table and for the
table filling (`strips::table_news`); each ring is a toast for fifteen
seconds, beside the lobby's own notices (`Lobby::status`), at most four,
in the bottom-right corner one gap above the `About` footer pill (`door::FOOTER_BOTTOM + door::FOOTER_PILL_H`), under the header on a Phone
(`header::toast_lane`), in a lane of its own outside the lobby's tree. The
update card holds the same corner, so the lane stands on top of it, right
edge on right edge and one gap above, and follows it as it comes, grows and
goes (`header::LaneRest::place_above`, `stand_over_the_update_card`); while a
modal scrim stands (`ModalScrim`), non-refusal notices wait behind it without
ageing and refusal toasts stand one gap above the modal's foot (`ModalFoot`),
clear of its buttons. Each toast's cross takes that toast away, named by
the number it came with (`header::ToastId`), never by its place in the lane.
The bell's press opens its list (`header::bell`, owner 25.11.2026: notifications
"schöner und besser durchdacht"): a head with the gilt bell, then **Waiting for
you**, what social keeps standing while it is true (unread chat, friend
requests, table and group invitations, each behind its mark: `header::Notice`),
then **At your table**, the rings newest first, each behind its own mark
(joined, left, filled) with how long ago it rang (`strips::ago`: "just now",
then whole minutes, hours, days). The rings unread when the list was opened are
lit and dotted (`Bell::fresh`, set by `read_all`), only in that list. It
scrolls past 380 px with its bar only while it overflows, stands on the solid
glass, and with nothing in it is an empty state (the bell struck through, what
will appear there), never a bare "nothing new".
The lane is put away when a table opens (`put_the_toasts_away`), and what it
said does not come back after the game: it ages and answers its cross only
while the lobby runs, so the toasts of the last rings before a game, which
is when a table fills, stood over the whole game with a cross that did
nothing (owner, 22.10.2026). A `401` lands on the front door with "Signed out
— your session ended · Sign in again", and the builder's draft and pool are
kept for the next sign-in.
A notice that is no news stands no toast (owner, 25.11.2026: "ich weiß, dass
ich mich eingeloggt habe"): the client's own lines in `client_core::lobby::QUIET`
(signing in, playing offline, a table being arranged or opened, a seat taken,
a deck saved, a gateway checked) stand where they are said, on the front
door's status line, and leave the lane as it was (`Lobby::status_quiet`). A
refusal and anything a gateway says always stand one.

### A wait is not a veil

`lobby/systems::waiting` says what the lobby is waiting for on every frame it
is waiting — signing in, talking to the gateway, working offline, taking a
seat — and `loading::raise` decides whether that is worth a screen. It is not,
for the first quarter of a second (`loading::GRACE`), and offline that covers
every wait there is: a request is answered in this process and its reply is
read on the next frame, so *play offline*, *edit* and every other button
raised the veil for one or two frames. Thirty milliseconds of "One moment"
over a screen that had already finished drawing is not information about a
wait, it is a flash — and a flash on every click is what the offline lobby's
flicker was. There is deliberately no minimum time to leave the veil up once
it is raised, because that would be the same lie in the other direction; a
duel taking the screen still drops it on the frame it does (`teardown`).

### The front door stands in a scene

The logo stands in a column centred on the page, and the stage under it is as tall
as its panel, so two panels of different heights would move everything above and
below them on the frame the tree changes. `front::glide_the_stage` holds the stage to
a height that travels between the two on the motion's own curve, and the column
glides with the passage (measured 06.11.2026: a 30 px step in one frame before,
nothing over about 2 px a frame after). Under `reduce_motion` it is a cut.

The existing gateway/sign-in forms stand above a sunlit garden city, river,
bridges and mountains: a first glimpse of the future **Baylees World**. This is
background artwork, not a playable world. The approved portrait of petite,
curled-up Baylee sleeps on a separate cloud with garden birds, pigeons and flowers.
Both wordmark and icon include her. Asset provenance, exact generation calls
and photo mapping are in `art/baylee/README.md`.

Press **Control + Shift + H** during sign-in, gateway selection or in the
lobby to see the artwork unobstructed. The same shortcut or Escape returns
to the retained controls and drafts. The 320 ms fade can reverse partway
and respects reduced motion. The cover shares the current animation clock
and textures. It suppresses input to the controls beneath it.

Each scene moves (`vista::loops`, updated 17.12.2026). Native builds embed
the first still of the world and tavern. An off-thread decoder test picks a
single video per scene. [The download worker](../crates/baylee-client-table/src/vista/loops/download.rs)
checks each cached file against an approved SHA-256 digest and length on
every launch. The built-in catalog supplies the minimum revision. With a
provisioned media key, one small anonymous catalog request can also update
the list independently of app releases. A cached movie starts without
waiting for this check. Changes to a running scene are staged for the next
launch. On a cold start, the worker
fetches the login movie first and hands it to playback before fetching
the tavern. Cached files take priority over network requests.
The loader uses anonymous HTTPS GETs to the public
`raw.githubusercontent.com/AceVik/baylee` repository. The first release
has immutable source paths. Later scenes use content-addressed paths on
the dedicated `media-v1` branch. The client never uses a server-supplied URL.
After a failure, later retries run in the background. A stalled request
can delay the arrival screen by at most twelve seconds. Cached movies work
offline. The bundled still remains usable on a fresh offline installation.

On the initial handoff to login, the loading mark follows the laid-out
front-door emblem in logical screen coordinates. The orbit shares its
measured centre. After the rail and captions fade and the mark comes to
rest, the orbit opens to the farthest corner. Only the narrow edge blends
with the loading scene. Inside it, the login and form are already drawn
in their final colours. An absent destination mark keeps the loading mark
still. Reduced motion uses a stationary dissolve without the moving rim.
The transition uses the existing departure time and adds no startup wait.

Desktop uses 3840 × 2160 at 60 fps,
Android and iOS use 1280 × 720 at 30 fps. The `baylee-avif` decoder fills
a lock-free SPSC ring (eight desktop slots, four phone slots) and uploads
via reusable staging buffers as three 8-bit planes into three `R8` textures that
`vista.wesl` turns into colour. The first upload seeds the running and
reference textures from one staging buffer. The ring holds frame zero
until all six textures are ready. A loop plays by the scene's own clock, not by
the renderer's frames. Each scene takes eight seconds at 30, 60 or 120 fps
and decodes nothing under `reduce_motion`, at ambient `Low`, or when the window
is minimized or occluded. Menus run up to `MENU_ACTIVE_FPS` = 120 (capped to the
monitor's refresh rate when known) for `MENU_SMOOTH_SECS` = 3 s after input,
then at `MENU_FILM_FPS` = 60, the desktop loops' own rate (a faster menu drew each
picture twice: a third of the GPU's time at the front door on a 120 Hz display,
`docs/perf-client.md`), and after 120 s at 30 fps (visible windows never drop
below 30 fps even when unfocused). A surface shows its matching 3840 × 2160 frame-0 still until the
first frame is on the GPU, then the loop comes in over 0.6 s; an unseen loop
parks at once and drops both its decoder and its ring buffers (`0` bytes held
during duels) after 4 s.

A browser plays the same films in the same player (22.12.2026): which film, its
approval, clock, pause and fade are `vista::loops`, and only the reel under it
is the page's own (`vista/loops/browser.rs`). The browser's `VideoDecoder` decodes
outside the wasm and off the page's main thread. Each picture is drawn from
where the decoder left it into one RGB texture (`vista/loops/paint.rs`): the
copy `wgpu` offers takes WebKit 15 ms of the page's one thread for a 2160p
picture, the drawing 1.4 ms, and Firefox refuses it, over which `wgpu` ends the
program. The page tries the drawing once, with four pixels on a device of its
own; a browser that cannot do it keeps the stills.
The page fetches the film from beside itself, behind everything else it loads
(`assets/loops/<SHA-256>.<ending>`, laid out by `cargo dev web-staging` and kept
by the browser for good; same origin, so the policy is unchanged), reads at most
the approved length, and compares length and SHA-256 with the catalog it was
built with before a byte of the container is read. It takes the 2160p60 film
where the machine decodes AV1 or HEVC in hardware; other machines (there the
browser's software decoder would take the page's own processors), phones and a
machine with 4 GB of memory or less, where the browser tells, take the 720p30
one. A page opens on
the still at once: a film never holds its loading screen. It fetches none, a
pair being some 33 MB, where the browser saves data or is on a mobile network
(no page learns whether a network is metered), or the system asks for less
motion. There, and where the browser decodes none of them, the stills stand and
*Settings › Graphics* says why under *Background* (`vista::Still`).

[MotionPlayer](../crates/baylee-avif/src/motion.rs) prefers hardware
AV1, then hardware HEVC, then software AV1. If AV1 hardware fails
during playback, software can resume at the same sample from the
same file. HEVC failure leaves the still visible. Unsupported layouts
such as separate alpha use software. The adapters use VideoToolbox on Apple,
Media Foundation and D3D11 on Windows, MediaCodec on Android 10+ and
system FFmpeg (libavcodec 61–63) with VA-API or CUDA on Linux. Custom
loader or driver paths can disable the Linux adapter. Hardware decode
still involves a transfer of frame planes through host memory.

Before, the client piped 3840 × 2160 RGBA from a player's own `ffmpeg`, which
players do not have (`docs/perf-client.md` has both measurements).

`vista.rs` retains two full-screen `UiMaterial` surfaces for front/interior.
`shaders/vista.wesl` fits the world with cover coordinates and supplies slow
cloud haze, warm sun rays and a dark mask following the
form. The lobby shows the tavern. The pointer moves no backdrop (the login's
since 18.11.2026, the tavern's and the wait's since 04.12.2026): there is no
pointer lean any more, `vista::paint` writes zero into `view.xy` for every
surface, and the picture is fitted without the lean's overscan (zoom 1.0 at
rest). Both loops run at 1.0× wall-clock tempo. The existing
forms, legal footer, QR and authentication logic remain unchanged. Hub panels
leave a 180-pixel strip of sky clear for Baylee and her caption, so their hit
areas cannot cover the cloud at narrow widths or XL text size.
While the startup screen is visible, the login scene and its animation
prepare in parallel. Except in a browser the initial reveal waits up to
12 seconds from the start of loading for the first uploaded animation frame.
The window and music can already start during this time. A disabled or
unavailable animation leaves the still visible without that extra wait.
The deadline applies only to initial login, never to joining a table.

A feathered light aperture reveals the lobby after accepted authentication.
The 1.65-second flight gives a pending tavern animation up to 600 ms extra
between 20% and 35% progress, before the aperture opens. The flight keeps
moving and resumes its usual speed as soon as the tavern is ready. Rejected
credentials and offline entry never start that flight. Reduced motion uses
the existing short colour change.

`lobby::memorial` draws the approved cloud as an accessible button. Its portrait
UVs remain fixed; warm contour light and botanical engraving respond to hover
and keyboard focus without a pointer ornament or enlarged hit geometry. The
shader uses the shared virtual clock; its material stays unchanged at rest.
Measured cloud geometry survives shell rebuilds.

Click/Enter opens a parchment remembrance book: the family's approved story,
37 paragraphs in eight chapters, in German and English. Faustina italic ink
sits over stationary paper fibres. On wide screens the scrolling chapter
stands to the left of a fixed gallery. Narrow screens stack the gallery above
the chapter in one scrollable viewport. Chapter controls and Close remain
visible at XL text size. The ten photographs preserve the reading position,
including a scrollbar drag. Preview-only shaders crop around per-photo anchors, round the
corners and add a subtle vignette. Selecting the preview opens its uncropped,
full-resolution photograph. Zoom is bounded from fit to 400%, with bounded drag,
wheel, explicit buttons and Fit. Full copies are loaded on demand and contain no
capture/location metadata. Originals are not retouched. No album request uses a network.

Left/Right turns photos; over the chapter row it selects chapters instead.
Alt+Left/Right changes chapters without wrapping. PageUp/PageDown scroll the
text; Home/End and Up/Down scroll when the reading column has focus. In the
viewer, +/− zoom and 0 fits. Escape closes the viewer first and restores the
preview focus, then closes the book and restores the cloud. Initial focus enters
the modal; sign-in fields cannot reclaim it. The family-approved chapter-six
wording says the tumour grew larger and wept increasingly, without rupture imagery.

A finite leaf animation retains its origin, old scroll and progress through
rapid reversals. The modal, photo frame and reading viewport stay mounted while
turning pages. Each image stays visible until its replacement loads, and the
lightbox fits the incoming image before layout. Reduced motion immediately
settles the paper and the modal entrance. The approved cloud decorates
the book header without inheriting hover from behind the modal.

`VistaArt` keeps the world, cloud and title logo resident for the startup curtain.
A missing image uses the existing asset failure path. Ambient low quality and
`reduce_motion` freeze the sky, cloud and breathing; focus feedback remains static.
No offscreen buffer, per-frame entity spawning or card-art sampling is involved.
The city is a generated raster with shader layers, not geometrically modelled.

### The front door's faces, on the kit (WP1)

The account card shows **one face at a time** (`lobby/front/faces.rs`;
`client-core::lobby::Face`): **sign in** (username, password, Sign in, then
Create account and Play as guest under a rule), **create an account**
(username and display name, the password twice, Create account) and **play
as a guest** (a display name, Play as guest); a guest this device keeps
plays at once from the sign-in face ("Continue as Guest#0013"). `‹ Back` and
Esc go back a face, and from the sign-in face back to the gateway picker.
The faces ride the existing carousel (the guest's is the create face's other
side) and the passage.

Who may make an account is the gateway's `registration`, which the client
reads from `GET /auth/config`: `open` or `off`, read by
`Registration::read`. A gateway from
before the word sends only `registration_enabled`, and that flag also
decides for a word this client does not know. An older gateway's `invite`,
from the time a key was needed, is such a word: the client offers what the
flag and the gateway's other fields say, sends no key with a new account or
guest, and says a refusal from that gateway as the gateway's own sentence
(`a_gateway_s_own_sentence_is_said_as_the_gateway_s`).

**One input per line, a wider card** (owner, 09.10.2026). The card is
720 × the text step wide on a desktop (it was 600), and the create and
guest faces stand every field on its own line, the caption above its box,
on every class but a phone, whose form still sets two to a row so it ends
above the keyboard (§2.7). A second face's head wraps rather than cuts:
`‹ Back` and the title on one line, the gateway's chip at the right end of
it, or on a line of its own when the three do not fit. A front door taller
than its window scrolls, and a bar overlaid at its right edge says so
(`scrollbars::attach_overlay`, `OnlyWhenNeeded`, so showing it never shifts the
centred column sideways).
Every list that runs over has one, at its right edge where the client's
other bars stand: Play's deck picker (Change deck) is a sheet whose body is
a `Scrollable` with its bar (`surfaces::sheet_box_listed`; before a report
of 30.10.2026 its body scrolled to no wheel and showed no bar), and the
room under its header has its bar back (lost with WP3's rebuild,
b0dd3c480), which is where a seat's long list of decks is scrolled.

**One click is one press** (owner, 09.10.2026: "buttons need 2 clicks").
A press on a button while a field held the caret moved the kit's focus
onto the button, which parked the caret, which rebuilt the face before the
button came up; bevy's `Click` goes only to the entity pressed, so the
first click was lost. `clicks::Pressing` answers a release on the control
drawn again in its place, with the same `Press`, when the pressed entity is
gone; a click bevy does send is answered once
(`one_click_on_a_button_while_a_field_has_the_caret_is_enough`).

**Keys.** Each face is built from its `TabOrder` (`lobby/front/keys.rs`)
and walked by the kit's walker. The fields stay the lobby's own editor (a
`TextBuffer` with its caret, masking, paste and the browser's `<input>`);
their boxes carry a `Stop` and a `LobbyField`, and the bridge keeps the two
notions of focus one: focus walked onto a field takes the caret there,
focus on a control **parks** the caret (`Lobby::park_caret`; a letter typed
goes nowhere), and the lobby placing its caret moves the kit's focus. Enter
on a focused control is its press through the same door a click takes
(`clicks::run`); the lobby's keyboard reads its keys before the walker, so
an Enter that opens a face is not also that face's submit. A stop the
rebuilt tree draws anew keeps the focus (`shellkit::focus::Remembered`),
including after `bevy_input_focus` clears the focus of a despawned entity.

**Around the card**, on mist plates (no text on the painting without one):
the tagline, the **text row** (the languages as one radio group, the music,
Settings, Play offline, About; a phone stands it as a column beside the
card), under it **this client's build** on a line of its own (`door::
version_line`; the whole build on Wide and Vast, the version below; it was
in the sign-in face's head and at the start of the colophon until
09.10.2026), and the **colophon**: on Wide and Vast the Fan Content notice
word for word and Scryfall's credit set as a short centred paragraph
(`door::full`, about two lines of the notice at 1920), with two **corner
tiles** (`door::corner_tiles`, owner, 09.10.2026), each one control
stacked the same way — its QR code, its label, its address — whose press
anywhere opens the address in the system browser (kit hover and press,
the hand; `source::address_of` is the one hook both go through): top left
the source offer ("Source code (AGPL-3.0)" over the address), top right
the community's Discord ("Community on Discord" over
`source::DISCORD_URL`). Only the Discord tile beckons: a one-second glow
of the accent (`BoxShadow`, `door::beckon`) about four seconds after the
door stands and every 24 s after, writing nothing between pulses and
nothing at all under `reduce_motion`; on the smaller
classes the one-line colophon, whose notice and Source open the **About**
sheet (every colophon sentence in full, the licence, the source as text,
link and code, the third-party licences). `docs/legal.md` §"The front
door's notices". Caps Lock is inferred from a letter's case against
Shift and said under the password being typed.

**Donations at the front door** (`front::donate`; owner, 18.11.2026 and
25.11.2026; `docs/legal.md` §"Donations"): at the top left of the sign-in
screen, mirroring the corner cluster at the top right (where the public
ladder's trophy now stands, out of the community's row), a button in the
cluster's style with a rose heart. It draws the eye by light and colour only:
the kit's sheen on its face and the heart's colour breathing every 2.4 s
(`donate::beat`, a colour write only, still under `reduce_motion`); it never
changes its size or place. Once Central has said a figure (`PublicFunding`,
read without an account by `baylee_account::funding_read` when the door
stands and every ten minutes, on a thread of its own), a mist plate under it
holds the month's bar and "184 € of 800 € a month"; before that there is no
bar of nothing. Its press opens a glass sheet (`door::glass_head`, the
community dialog's head): the goal and how much of it is covered as one bar
with a part per platform, who is counted and which platform is not yet, what
the money pays for, the three places to give side by side with their codes
and buttons (`client_core::funding::Platform`, the addresses of
`.github/FUNDING.yml`), and that a donation buys nothing and is not
tax-deductible. No donor is named; the Fan Content notice is not part of it.

**The kit answers the pointer** (owner, 09.10.2026). Every control the
kit draws lightens and lifts under a hover and gives and darkens under a
press, over about 120 ms (`ambience::feel`; a face behind its hit area,
`Pickable::IGNORE`, answers its hit area's interaction); a ghost, a tab and
an unchosen segment rise out of nothing to `tokens::HOVER`. A toggle's
knob slides and its track eases from `TRACK_OFF` to the accent over about
180 ms, from where the toggle under the same stop last stood
(`controls::ToggleShown`), so the rebuild a press makes does not end the
motion. A primary button wears a quiet light from its top edge and, while
hovered, a soft band sweeping across it (`shellkit::sheen`,
`kit_sheen.wesl`, uniforms only): at rest the shader reads no clock and the
material is written only while the pointer's warmth changes. The pointer
is a hand over everything a click acts on, a text bar over a field, the
arrow over a control that is off (`cursor`, over the words of
`shellkit::pointer`; at the table, the
table's buttons, a playable hand card and a card with an offer on the
felt). `reduce_motion` changes every state at once and holds the sheen's
band still. A key cap stands `controls::cap_gap` (10 × the step, never
under 8 px) after its label. The settings search is a lobby field
(`Field::SettingsSearch`) with the username's caret, selection and keys.

**The terms sheet** (WG-1; `client-core::terms`, `lobby/front/terms.rs`):
modal over whatever the sign-in led to, its own `TabOrder` (text,
Decline, Later, Accept). It is the kit's dialog (`surfaces::dialog`, the
head band with its badge, title and version line, no close) with the text
as a scroller of its own in the body, and a foot of its own
(`front::terms::foot`): Decline stands apart on the left, Later and the
primary together on the right, each as wide as its words, never the kit's
equal shares, which cut a label of 38 characters at its face (owner,
19.11.2026). The dialog is wide enough for all three German answers to stand
on one row on desktop; where a narrower viewport is too short, `WrapReverse`
keeps the primary on the upper line and puts Decline under the ways on. **Later** signs an account out with nothing
accepted (owner, 20.10.2026, replacing the 14.10 rule of no such button); a
guest has none. On a gateway's terms with a session at Central it leaves that
gateway alone, and says so ("Later (leave this gateway)"). A Baylee account's Decline deletes only its data on this
gateway ("Delete my data on this gateway", no password), and Baylee Central's
own terms offer accept and later only. Under a gateway's terms the sheet adds
the client's own chat note inside the text to read. Accept waits until the end of the text has
been in view (scroll, `End`, `Space`/`PageDown`, or a text that fits); Enter
in the text accepts once it may. **Escape never signs out or accepts**: it
returns focus to the text, or to Retry after a failed fetch.
**Decline and delete account** ("Ablehnen
und Account löschen"; for a Baylee account "Delete my data on this gateway"),
drawn while the text is up (not on a sheet still loading or failed), opens
the account deletion's own confirmation (#292, `confirm::draw_deletion`) over
the sheet: the password again for a local account, nothing for a guest or a
Baylee account, the same `DELETE /account`, the same limiter. That confirmation holds the keyboard (its box, Enter, Esc as
Cancel, Tab); no stop of the sheet keeps focus under it, and cancelled,
focus is back on Decline. Deleted, the session ends and the front door
shows. The text is asked for in the
interface's language (`GET /terms?lang=`, `terms::url`), and asked again
when the language is switched while the sheet is up (`Terms::relang`,
`front::terms::follow_the_language`): the text on it stays until the new
one comes, an answer to the language left behind is dropped, and the new
text is read to its end again. `docs/protocol.md` §"Terms of use (WG-1)"
has the wire.

### A language model in a chair

A host's room offers a language model in every chair not taken (`→ language
model`), on a desktop at a gateway only: offline the house plays alone, and a
browser or phone starts no process. The press opens the chair's sheet
(`lobby/room/chair.rs`; owner, 04.12.2026), a form like the Create-table
sheet's (`lobby::form`): the adapter with *Add* beside it, its access (the
local server answering, or the key box of an API's address), the model, the
effort and the deck.
Each choice is one dropdown (`controls::select`; its rows are a menu drawn
over the sheet by `menus::draw_select`, as wide as the select, scrolling
past ten rows, the chosen row lit and in view), where the chair's card used
to carry a chip per profile, model and effort. The client starts no agent CLI and looks for none (owner, 08.12.2026): an
agent pairs over MCP instead (`docs/client-mcp.md`). An adapter is added and
its key kept in the sheet, without a visit to Settings. The sheet chooses on
a draft (`client-core::llmseat::chair::ChairDraft`): nothing is planned and
no process starts until *Seat*, and Cancel, the cross, the scrim or `Esc`
forget it (`Esc` first leaves the key box, then closes an open menu, then
the sheet). Nothing in the sheet moves the rows under it: what cannot be
chosen yet is drawn off in its place with its reason, and a line under a
control keeps its height whether it has words or not.

The client then starts a tethered seat bridge for the chair once
the gateway lists it open, and holds it by its stdin (`tableseats.rs`;
`client-core::llmseat::seating` decides which bridges to start and stop, and
is where the tests are). Closing the room, removing the model or quitting the
client closes that stdin, and the bridge lets go of the chair. The flow, its
limits and the key are `docs/llm-seat.md` §"A language model at your table".

A debug build adds a panel to the duel (`tablellm.rs`, `TableLlmPlugin`,
added only where `seating::LIVE_CHANGES`) that changes such a chair to the
house or another profile, model or effort from its next decision
(`docs/llm-seat.md` §"Changing a chair during the game"). Every game opens
it folded to one `LLM` button in the square beside the report button
(`hud::BESIDE_CORNER`), above `hud::TOP_CLEAR` and on no seat's place at any
desktop window (`camera_tests::
the_corner_beside_the_report_button_lies_on_no_seat_s_place`); a press lays
it out below `TOP_CLEAR` at the right, over the table until pressed again.
What it lights is `TableSeats::lit`: the house alone while the house plays
the chair, else its profile, model and effort. It is rebuilt only when what
it shows changed (`TableSeats::revision`, or a fold), and the
room's systems that run the bridges touch the lobby's state only when a
bridge, a listing or a key answer moved it (`bypass_change_detection`, then
`set_changed`), so an idle room rebuilds nothing.

## The deck builder

Tower refits reuse this screen with `DeckBuilder::limited::Commander`: an
isolated owned pool, unlimited basic lands, one commander in 40 main-deck cards
and at most five sideboard cards. The standard identity, singleton, search,
preview and list machinery remains shared. Run printings and finishes are fixed;
the card window reads them without fetching a printing catalogue. A cold Tower
pool does not construct the ordinary pairwise commander-partner catalogue.

`towerprints` adapts only the presentation to the client's language using a
bundled, sorted exact-edition UUID palette. Starter/loot previews, the scoped
editor and the live Tower table share it. Missing German editions fall back to
the frozen English print. The table policy is bound to the current Tower game
and can read only prints already projected to that seat; it never mutates the
preset, replay, ordinary deck or earned-print table. It invalidates texture and
UI material caches only when this policy changes, with no runtime metadata HTTP
requests. Prints and foil treatments remain identical across loot and refits.

`Lobby::open_scoped_builder` preserves the normal editor and closes any library
sheet before entry. Ordinary pool/save replies still target that normal editor.
The Tower adapter (`lobby/echoes/builder`) saves an explicit revision-bound refit
through the authenticated Tower socket; it never writes the deck library or
ordinary autosave drafts. An ambiguous response retries the same mutation.
Only an acknowledged matching composition is clean; edits made while it was
pending remain dirty. Discard returns to the shop, and signing out drops the scope.

A screen of its own (`Screen::Build`), and the same split again: every
decision is in `baylee_client_core::deckbuilder::DeckBuilder`, tested as
arithmetic, and the plugin only draws it and forwards the taps. The drawing
is `buildui.rs`, for the same reason `settingsui.rs` exists: it is a screen,
not a lobby, and the two together were four thousand lines with no seam in
the middle. It borrows the lobby's `Metrics`, `Press` and widget helpers, so
a deck row looks like a lobby row without a second copy of either.

Two things decide its shape.

**The pool is what this build can play.** It is `GET /pool` — the compiled
card registry, not the 118k-printing catalog — because a builder offering
catalog cards would be offering cards the engine cannot put on a table. Every
row carries its `Coverage`, and "playable only" is on by default: it hides the
stubs — cards the registry knows and the engine does nothing with. Partial
cards stay, because they do play, and are marked *partial* with their author's
note in the card panel; turning the switch off brings the stubs back, marked
*stub*, which is a different thing from pretending they are fine. The whole
pool arrives once per session, asked with it, and is forgotten at sign-out
(`DeckBuilder::forget_pool`, #270), since `/pool` answers a session and the
next one may be at another gateway. Every
filter — text, colour identity, type, mana value, sort — runs locally, so
search answers at keystroke latency and never at the gateway's.

**A guest is marked wherever another player stands** (owner, 06.11.2026),
because `Bob#1a2b` does not say so: under a room's chair, beside the host in the
table list, over a chip (`players::GuestBadge`) and after a name in the chat
(`GuestTag`, `GuestNamed`). Adding and whispering are not offered, and
`GuestNoContact` stands in their place, in a line's menu and among the recent
players. Never on the reader's own seat. The fact comes from the gateway
(`docs/protocol.md` §"Playing as a guest").

**A deck wears the rank it earned** (owner, 06.11.2026:
the rarer, the more splendid). `DeckPlayStats::rank_tier` gives a tier
`0..=11`, and the tile says it three times in one colour: the title, the badge
(`decks::rank_tier_ink`) and the frame (`deck_frame.wesl`), held together by
`the_title_the_badge_and_the_frame_name_one_colour`. Each tier has a look of its
own: copper, hammered iron, engraved bronze, polished silver, cut emerald, a
standing wave in sapphire, gold guilloche, beating ruby beads, a chain of
amethyst, a mythic flame and an aurora, with corner gems from emerald up, a
halo past the tile from gold up, and comets from amethyst up. The frame lies
over the tile's bands, within its padding (`room`), so art and words stay
clear; ornament is mirrored about both axes, light moves slowly and nothing
strobes, and `quality::ambient_still` stands it still with its ornament kept.

**A tile's picture and its credit are two things** (19.11.2026). The credit
("Art · <artist>", `parts::art_credit`) is one line on its own dark ground,
never broken and never wider than what holds it: under the band's picture
and words on a gallery tile, the third line beside the picture in a list
row, a line of the card on a compact tile. So every tile's words start at
the same place and no artist's name sets a row's height (pinned to the
picture's width on 10.11., the credit stood in three lines under a list
row's thumbnail and ran out of its ground on a compact tile). Play's
pictures keep `parts::art_with_credit`, the credit under the picture in a
column at least as wide as it. A glyph of the icon face is a node of its
own (`parts::marked_line`: the crown before the commanders, the cup before
a record): written into the words it is drawn as a gap. The grid's tracks
are `minmax(304 × factor, 1fr)` and fill the shelf; on `Vast` they are
fixed, the unused ones collapsed and the rest centred
(`baylee-tools shell check centred`). The toolbar's search box asks for its
least width and grows, and Sort, New deck and Import wrap as one group to
the row's right end.

**A card blocked on the gateway is marked, never hidden** (12.10.2026,
`docs/protocol.md` §"Blocked cards"). Beside the pool the lobby asks `GET
/cards/blocked` (`http::ask_aside`, never offline) into
`DeckBuilder::blocked`: a pool row says "blocked here", a deck row's name is
drawn in the danger ink, and the card sheet gives the operator's reason and
the end. A deck tile holding one wears a danger badge (`shelf::blocked_badge`,
from the row's `blocked`); Play's next-game card says the sentence and its
deck picker the badge; a room's deck choices show such a deck off with the
same sentence; the first-run mini tiles pass blocked house decks over. Nothing in the client refuses it: the gateway does,
and a local game is not affected.

It was on by default in three comments and in `DeckBuilder::new`, and **off
in the client**, which is issue #63. `new` is called by nothing outside the
tests: `Lobby` derives `Default` and is the only thing that ever holds a
builder, so the flag shipped `false` and the builder offered every stub. The
flag is stored inverted now — `show_unplayable`, whose `Default` *is* the
intention — so the derive cannot disagree with a constructor again, and the
test that holds it asks a fresh `Lobby` rather than a `DeckBuilder` built by
hand. Asking the hand-built one is what let the whole file be green about a
configuration the client never had, and one existing test had quietly come to
depend on the wrong default: `PoolCard::default()` is a stub, so a test about
finding a card by its German name was only finding it because stubs were
shown.

**The builder filters twice, and now says so once.** Chips and a query
box, and the filter panel edits the box alone — so a player who opens the
gear, types a condition and cannot find their card is reading one of two
truths. `DeckBuilder::chips_in_force` reports what else is narrowing the list
and `filterui::build` draws it as one line under the rows, in the same `note`
shape the unanswerable-condition warning uses and after it, because that one
is about a row on the panel and this one about something off it entirely.

The chips stayed chips rather than becoming query terms, which was decided
before the line was built: three of the four map cleanly (`id<=wu`, `t:x`,
`is:playable`) and the curve bar does not — it excludes lands, so it is
`mv:3 -t:land`, and a chip that writes two terms is no longer one chip when
it is cleared.

Two details are load-bearing. The line names `playable_only` although
`DeckBuilder::filtered` leaves it out, and the two are right about different
questions — `filtered` answers "is there anything for Clear to clear", which
a standing preference is not, while this answers "is something hiding cards",
where that switch is the largest of the four. And the model says *what*
filters while `buildui` says what it is called, because a colour's and a
type's word live in `buildui`'s own tables and the type's key stays English on
purpose: it is matched against a printed type line. It matters most where it
is least visible — `chips_shown` is `!phone || filters_open`, so on a phone a
chip narrows the list while being drawn nowhere at all.

**One row per card, in the client's language and English, and on both
faces.** The pool sends the card, not its printings, and each row carries
`alt_names`, the card's other names in those two languages. So a German
player types "Blitzschlag" and finds the row a deck stores as "Lightning
Bolt", and finds it *once*: a list that repeated the card for each of the
forty sets it appeared in would be answering a question nobody asked.

**A search matches the client's language and English, and no other** (owner,
4.11.2026), on every surface: the deck builder, the zone dialog, the name
chooser and `/catalog/search`. A Spanish client finds a card by its Spanish
and its English name, never by its German one. It is written to that rule
and not to "all the languages we have", so a language added later changes
nothing here: `GET /pool` files a name in any other language in
`foreign_names`, which only a pasted deck line is read against
(`DeckBuilder::slot_of`) and no search is, and `Facts` holds nothing but the
two (`cardsearch`). `/catalog/search` drops a card it reached only through a
third language's name, and reads rules text and type words per language, the
client's row of `card_search_text` and the English one.

A two-faced card carries one more, its whole `A // B` spelling, and because
the search is a substring match that answers three things a player might
type: the front face, the back face, and the joined spelling a deck site
exports. The back face had no answer at all before — somebody who knew
Agadeem's Awakening as the land it becomes could not find it by that name.
Unlike the translations it needs no catalog, so offline play has it too. A
search may find a card by a name its *back* prints where a deck row may not:
a row has to resolve to one card and `Demonic Tutor` must stay Demonic Tutor,
while a search offers candidates and showing every card that prints a name is
what a search is for.

**A flavor name is a way in, never a way the card is shown** (0.4.2). The
in-world name a Universes Beyond or Secret Lair print carries instead of the
card's own ("Volcano of Roku's Island" is Valakut, the Molten Pinnacle on
TLE 61) arrives in `flavor_names`, and one that another card prints too in
`shared_flavor_names` (`docs/protocol.md` §"From an account to a seat", on
`/pool`). It is in no language, so every client's search reads both
(`Facts::flavor_names`), and the row it finds is still drawn by its Oracle
name and the registry's own printing, never the flavor name. A pasted deck line
resolves through `flavor_names` last (`DeckBuilder::named`, `Named::Flavor`),
after every real name in every spelling a real name answers to, so an alias
never shadows a card's own name; the row then takes the card's English name
and drops the set, number and id the line gave, which are the flavor
print's, and the report says "Read as a flavor name: … → …". A shared one, or
one two rows carry, names neither (`Named::Shared`): the review row says "A
flavor name of more than one card", gets no "Did you mean", and the report
lists it apart from the names the pool does not know. Case and a curly
apostrophe are read as for any name: another case resolves, a curly
apostrophe is offered as a near spelling; a translated name typed in another
case is never handed to the flavor tier. The flavor print is dropped wherever
a line is read through one: a held row (`Named::keeps`), the AI reading of a
paste when the planned row's print came off a flavor line
(`assistant::read_with_prints`), and a room's starting permanents
(`Lobby::starting_list`, `starting_cards`). That is the whole promise
(`deckbuilder::without_flavor_printing`): the printing picker still offers
every printing the catalog knows, and a line naming the card by its own name
with a Universes Beyond set keeps that set. Offline, and on a gateway with no
catalog, there are none.

Which piece of cardboard is the other question, and it gets its own dialog.
A row's print (or its `⋯` › Choose printing…) opens the **printing picker**: `DeckBuilder::open_picker`
fires `GET /printings?card=<index>`, the dialog opens immediately on the
printing the row already names, and the answer fills a carousel — art from the
Scryfall CDN, the set and collector number underneath, language chips, and
finish chips for plain / foil / etched. A finish the printing was never sold
in is drawn dead rather than hidden, because which finishes exist is part of
what is being chosen between; and moving the carousel onto a printing that was
only ever sold plain takes the finish back to plain, so a row can never name
cardboard that does not exist.

The pick becomes a `baylee_core::deckrow::PrintChoice`, which is why an
`Entry` is `(slot, count, print)`: two printings of one card are two rows in
the list, addressed by row (`Press::RemoveRow`) rather than by card. The copy
limit is not fooled by that — it counts every printing of the card, as the deck
check does (`formats::validate`).

The rule that keeps old decks clean: **a choice that changes nothing writes
nothing.** Picking the default printing leaves `4 Lightning Bolt` exactly as
it was, so a deck built before any of this existed can be re-saved without
gaining a single character.

**Deck appearance.** A player signed in to Central can choose a card sleeve
and playmat for each saved private deck through the builder header. From an
earned reward, *Apply to a deck* opens the same sheet with that design selected.
Previewing a design leaves the deck untouched until the player applies it.
The gallery opens on the equipped design and sorts by date or localized name.
A green check marks the equipped design, an eye marks a different preview.
Switching between sleeves, mats and the private banner remembers each draft
until the sheet closes. Undo restores the active slot, including banner framing.
Applying only commits the active slot. Four thumbnails and the large preview
reserve their space before loading. Arrival of an image fills its existing node.
*Standard design* clears just the selected slot. The account worker verifies
ownership and updates the encrypted deck revision, preserving edits to cards
or the other slot. A conflicting change to that same slot asks the player to
reload. The selected designs follow the deck across devices. Ranked uses its
existing card registration and rating pool when the appearance changes.

**Saving must not surprise.** `DeckBuilder::problems` is a mirror of what
`POST /decks` enforces, split into blocking and advisory. Blocking is the
gateway's own list (a name, a non-empty deck, 250 lines and 250 cards *per
list*, no card the pool has lost) and it is what greys the save button out;
advisory — a land count that fits the curve, cards that are not fully
implemented, and for a deck of no format 60 cards and a sideboard of 15 — is
written in the panel and never stops anything. If the button is live, the deck
saves.

**The deck says how it stands, after every edit** (`docs/banlists-and-formats.md`).
The foot of the deck side carries the overview `DeckBuilder::overview` builds: a mark
and a headline ("Legal for Commander", "Not legal for Commander: 3 problems", "Can't
say whether this is legal for Modern"), the count against what the format takes
(`57 of 100 cards`, `52 cards, at least 60`), and the first three problems, each a
press on its card; a row wears the fault in a word (`buildui::legality::badge`) and
the card window the sentence. A standing reads by its mark as well as its ink, and
one nobody could fully check never wears legal's: without the gateway's table the
foot says bans and restrictions could not be checked, and the deck is not called
legal. *Format and list* opens a sheet: the format's chips (from the table, or
offline the shapes this build knows; a deck of no format is checked for nothing),
the lists when signed in, and everything the check found. None of this greys the
save button: a deck is never refused for being illegal.

**A list is edited over the builder** (`buildui/lists.rs`, `banlist::ListEditor`): its
name, its format, a search that is the builder's own over the builder's pool (so it
reads the client's language and English and no other) with the builder's own gear
beside it (one `SearchBox`, `filterui::build`; `DeckBuilder::panel` is the panel in
front, the editor's while one is open, and `pool_panel` the toolbar's), and its cards,
whose word a press moves on through banned, restricted and banned as commander. A new list starts
empty; *Copy* starts one from an official list or one's own; an official list opens
to be read and nothing there can write it.

The rest is a deck list: two zones, a mana curve whose bars are also the mana
value filter, the coloured pips the main deck asks for, and `+`/`−` on every
row rather than "click to remove" — a list is read far more often than it is
edited. Reading a card is its own target (`?` on the row, closed with `×`),
because a touch screen has no hover to read one with and the row itself has to
stay the fast way to add.

**Hover shows the card, and it is not part of the tree.** A pointer resting on
a row — in the pool or in either deck list — draws that printing's art beside
it, at the size a card is actually read at, flipped to the other side of the
pointer when there is no room and clamped so a row near the bottom does not
push it off screen. It lives on its own entity behind its own epoch counter
(`Hovered` → `CardPreview`), spawned and despawned by a system of its own:
routing it through the retained tree would mean tearing down two hundred rows
to show one picture, on every pointer move. The row works out its own URL when
it is spawned rather than when it is hovered, because a row already knows which
printing it is showing and a hover that had to go looking would be doing it on
the pointer's schedule. A preview is `Pickable::IGNORE` — it must never eat the
click that would add the card underneath it.

**A card with no picture previews as its text face (#259).** Where a row has
no printing to fetch, or the player reads text rather than art
(`prefer_text_view`, the setting the table reads too), the preview draws the
card's text face: the same `face::UiFace` the duel's overlay draws, with its
rules text (`Detail::Full`), in the printing's finish. The face is built when
the row is hovered, from the registry index the row carries (`HoverCard::index`
→ `face::of_pool`), not for each of the rows the list spawns. Its words are the
row's — the name, type line and rules text the gateway served in the player's
language — on the printed card's body out of the registry. A gateway with no
catalog serves no rules text, and the face then carries the English Oracle
(`generated_oracle::ORACLE`), never an empty box. The rules text steps down to
10 px as it does on the table and shows its scrollbar past that
(`face::show_scrollbars` runs in the lobby too), and it scrolls (#289): a text
face's preview takes the pointer (a picture's does not, and stays out of its
way), the hover survives the pointer moving onto it, and a wheel over it
scrolls its text (`preview::scroll_the_preview`). It stands beside the
pointer and never over the row it previews, so it never eats the click that
adds the card. On the way to it the pointer crosses the rows above or below
its own, and those are passed over while the pointer is inside the triangle
between where it last was on its row and the preview's near edge
(`preview::travelling`, the way a menu lets a pointer cut across to its
submenu): heading for the preview it keeps the card, and the preview stays
where it stands; turning away, the row under the pointer takes over at once.
Straight down a list is never inside the triangle, so reading down the pool
is as quick as before. The back stays a picture, the printing's or the card
back.
The held modifier that turns a table card to its text is not read here. A
preview whose picture is still on its way waits for it, as before, rather than
drawing the text face in the meantime.

**The card sheet is where a card is moved, not just read.** A press on a
row (or Space on it) opens the card as a sheet over the builder: add it to the
main deck or to the sideboard, choose its printing, or set it as the
commander; ←→ walk the list it came from. A row's `⋯` holds the same for the
row — the other list, the printing, the card; on a deck row Move to the other
list, the printing, Remove all. Moving keeps the printing — the whole point of
having chosen one — and the sheet says what is where ("2 in the deck, 1 in the
sideboard") so the buttons are not the only way to find out. A card that cannot lead a deck is refused as
a commander rather than offered and then called illegal; naming one that is
not in the deck yet seats a copy, because a commander that is not in its own
deck is not a legal deck and the builder should not need to be told twice.

**Mana costs are symbols.** `crates/baylee-client-core/src/manapip.rs` turns a
`ManaCost` into a list of pips — renderer-free and tested as a table — and
`manaui.rs` draws them with the OFL-licensed Mana font (`docs/legal.md` §2a,
which is where the licence and the trademark are kept apart — the font file is
not a WotC asset, the symbol it draws is a WotC mark used on sufferance, and
the glyphs that policy names outright are not used at all). The font gives a
monochrome mark only, so the coloured
disc behind it is the client's, which is also what makes hybrids drawable: a
hybrid has no single glyph, so the pip is one disc with two glyphs clipped to
opposite halves. Generic costs run out of glyphs at 20 and fall back to digits
rather than drawing the wrong number.

**A loyalty cost is a badge, and the badge is the font's too** since
18.09.2026. `manapip::loyalty_glyph` is the fourth door those codepoints come
through — `E627` for a cost that adds, `E625` for one that takes, `E626` for
a zero — and it is a door for the reason §2a gives the other three. What it
replaced was a *construction*: a rounded slab with a square turned 45° behind
it, which `bevy_ui`'s paint order made into a pentagon with no clip at all.
The trick was sound and it had one shape it could not make. A zero is a flat
lozenge on a printed card and is not a slab with a point on it, so the flat
tick was given the **upward** badge and a comment conceding that no card does
that. The owner read it off a live table and said so.

Two measurements hold the replacement, and both are read off the shipped font
rather than chosen. The badge's number does not sit in the middle of its box —
a point at one end is ink that carries no digits — so
`manapip::loyalty_numeral_centre` is the ink centroid of each glyph, 0.567,
0.437 and 0.497 at 200 px, and the padding on the badge is the difference
between that and the centre a flex box would use. And the three glyphs are
1.000 em wide apiece but 0.705, 0.680 and 0.585 em **tall**, so
`LOYALTY_BOX` is the tallest of the three and the other two sit centred in it:
a card is happy to draw a zero shallower than a plus and a column of rows is
not, because a badge that changed height between rows would move the sentence
beside it.

The one thing the glyph does worse than the construction is a two-digit cost.
A `−12` is printed and a glyph is the width the font drew it at, so the badge
cannot widen the way the card's does — the digits give way instead
(`WIDE_NUMERAL`). That is the trade, and it is named here because it is the
half a reader would otherwise find by looking at Jace.

Leaving a deck with unsaved changes asks first — "Discard changes?", Keep
editing focused, the builder's one confirm — because a deck is half an hour
of work and the way out sits in the busiest corner of the screen. Esc never
leaves: it closes the innermost thing open, ends a renaming, clears the
search, and then does nothing (`editing::escape`); Back is `‹`, Alt+← or ⌘[.
While a deck is unsaved the builder keeps a recovery draft on the device
(`buildui::draft`, a second after the last edit and on leaving or closing).
Offline and local gateway sessions use `builder-drafts.json`. Each Central
account has a separate, authenticated encrypted recovery file. Signing back
in unlocks that account's edits. If another device has since changed the
saved deck, the builder opens the recovered edit as a new private copy.
Before the first cloud save, the client persists the server-issued deck ID
and its initial contents with the recovery draft. After a crash it can
confirm that same creation, including when the server saved it before the
client received its answer. A separate import or copy receives its own ID.
Saving or discarding resolves the draft.

**Every change saves itself, and only an answer says it did** (`lobby::decksave`,
`client_core::deckbuilder::saves`). An edit that has stood 0.4 s goes out, so a
word typed into the name is one save. A save carries the whole deck and the
transport runs each request on a thread of its own, so two out at once could
land in either order and leave the gateway the older list: one is out at a
time, and what is edited under it goes out behind it as one save. Save is the
same save without the wait, and it stands in the same line. Leaving sends what
is unsaved, behind whatever is out. Back leaves at once while that can be
done; a deck that may not save, or whose last save failed, asks "Discard
changes?" instead. The deck stays dirty until an answer says the gateway holds
what the builder holds now, so an edit made under a save is still unsaved when
that save lands. A failed save says why, marks the Save button, and waits for
the next edit or a press of Save rather than looping on a refusal; its draft
stays, and a deck that failed after it was left comes back with it. A `401`
ends the session as any request's does, the draft kept the same way. Offline
and on a Central account with no gateway the same saves go into the device's
store, in the call. A save belongs to the visit it was made in
(`DeckBuilder::visit`): its answer changes that visit's deck and no other, so
a deck opened under a late answer keeps its id, its favourites and its draft,
and what a new deck's first save learns (its id) reaches the saves behind it,
so leaving under a `POST` still makes one deck. Discard takes back what had
not gone out; a deck deleted under its `POST` is deleted when that lands.

**The shell's builder (WP4).** The screen follows the shell design's §7 on the
kit (`crate::shellkit`): the pool on the left, three fifths, the deck on the
right; on Narrow (960 × 700) one pane and a bottom tab bar Pool · Deck n ·
Stats; on a phone the pool and a 260-px deck rail (commander, Main n ·
Sideboard n, the last three added, Stats as a sheet), and at 640 one pane with
a Pool / Deck switch in the header. Every list row is one line per cell, cut
rather than wrapped, at the kit's row pitch (`shell.row`, 72 at the default step, `M`) and
clipped, so a row's height is its pitch whatever its words are — two-line
names had overlapped at 960 × 700 when a fixed pitch met free content
(`buildui::virtual_rows`: every item's top known before layout, rows mounted a
viewport either side of the window, `/state.ui_rebuilds.placeholders` counting
any row found visible before it was there). A pool row says name, type line ·
P/T · its front face's first keyword (never rules text), pips, how many the
deck holds, one `+` (Shift: the other list) and `⋯`. Under the search, one
chip row: the colour identity's six discs, the type and mana value chips in
force, *Filters* (a rail of card type, mana value and what to show; a sheet
on a phone — rarity, set and format are the search's and the gear's, and the
rail offers none of them), Playable only, the order, Clear; `?` in the box opens what the
search understands, a press inserting the example. The deck side has its
commander slot, tabs Main · Sideboard · Stats, the list grouped by type, mana
value or colour with folding, rows with `− n +` and `⋯`; Stats is the curve
with one type lit, the colour pips' shares, the type counts, the land share
and Draw seven (a fresh shuffle, nothing leaves the deck). Each draw scrolls
the sample into view once its geometry is ready, even when it draws the same
cards again; subsequent manual scrolling is left alone. Pool-row `+`,
deck-row `−` / `+` and the adjacent `⋯` use the same square icon-button
helper, with identical face and hit-area dimensions at every text size and
input mode. The card window's quantity controls use the same helper.
A centred box holds the quantity between the two square faces. Cost rows
retain `manaui::spawn_cost`'s scaled spacing between complete symbols;
hybrid and Phyrexian symbols stay intact.

During the first pool read, `buildui::virtual_rows::pool_geometry` supplies
the row pitch and column count for both the placeholders and the live
cards. Deck templates load inside their final grid. These passive cells
share the shell's `states::animate_skeletons` highlight, capped at 24
updates per second and static under reduced motion.

The header holds
the one save state ("Unsaved · n changes", "Saved ✓ · n min ago", "Couldn't
save · Retry"). The tree is retained section by section (`buildui::retained`):
a key typed into the search patches the toolbar and the list, and nothing is
rebuilt whole. The keyboard (`KEYBOARD.md` §7.7): `/` the search, ↓ onto the
first row (the list under the box is the search's suggestion list; there is
no second one over it), ↑↓ Home End PageUp PageDown, Enter adds, ⇧Enter to the
other list, `+ −`, Space the card, ⇧F10 the row's menu, F2 renames (the name
selected); Save, Import, Export, `/` and Back are the shell keymap's, and Tab
walks the `BUILDER_ORDER` table (Enter or Space on a focused control presses
it). Both text boxes go through the same `softkeys.rs` path as the sign-in
form, so a phone raises a real keyboard.

Every list scrolls, and that took wiring: Bevy's `Overflow::scroll_y` only
clips, so `Scrollable` + `ScrollPosition` and a wheel-and-swipe handler
are what make sixty rows reachable — and a swipe that ends over a card is a
scroll, not a tap. Where each list was left is kept in `Scrolled`, a resource
deliberately outside `LobbyState`: the tree is rebuilt whenever *that* changes,
so adding a card would otherwise throw the list back to the top, and keeping
the offsets inside it would rebuild sixty rows on every notch of the wheel. A
new search does start at the top, because it is a different list.

### Importing a deck: read, review, take

The review and the editor use the same print thumbnail and large hover.
An explicit Scryfall ID takes precedence. For visible rows giving a set
without an ID, the client checks the picker's cache and then the active
gateway's printing catalogue, one registry index at a time. A unique match
in the requested language (English by default) and collector number, when
given, updates both pictures together, including an already open hover.
Missing or ambiguous matches leave the reference picture in place. Looking
at a row never changes the imported choices.

The import dialog (owner, 4.12.2026; `buildui/transfer/import.rs`, every
decision in `client-core::deckbuilder::transfer` and `transfer::review`,
the rules in `docs/deck-format.md` §"Import into the builder") is one large
sheet with three faces. Before the report it stands as tall as the window
lets it (`surfaces::sheet_box_filled`, at most 940 units) and its list's
frame takes what everything else leaves, so there is one list to scroll and
no count, filter or search moves anything under the pointer. A filled
sheet's body scrolls by its content column's own height only (the column
clips its vertical overflow): a line that may shrink reports a height
nobody draws, and a body that ends exactly at its viewport would scroll by
it (`.claude/skills/bevy/SKILL.md`; the layout test is
`a_filled_sheet_gives_a_growing_child_the_rest_and_scrolls_by_nothing_undrawn`).

- **Nothing read yet.** The frame is an empty state: what a paste may be,
  the Paste button (`Ctrl/Cmd+V`), the formats read, and on a desktop that a
  file may be dropped on the window (`FileDragAndDrop::DroppedFile`, read in
  `buildui::transfer::act`). A text that is no deck stands in the frame as
  it came, with what is wrong with it under it.
- **The review.** The read rows stand under the headings of their lists
  (commander, main deck, sideboard, maybeboard, each with its copies) as the
  builder's own rows (`buildui/rows/import.rs`): print, rarity, name with
  the printing the file chose, coverage, cost, `− n +`, the other list, the
  crown where the card may lead, `×`. A row carries its card as a
  `HoverCard`, so hovering opens the builder's preview; the review draws no
  card a second way. A name the pool does not know is a gold row with "Did
  you mean …?" where a spelling is near, and a magnifier that opens the
  search to answer it. Above the list: the deck's name, Paste (over the
  list), Clear, and Reset, which is off while nothing was changed; then
  three filter chips with their counts (all, unknown, placeholders), the
  search box (the builder's query language over the pool: a found card is
  added with `+` or to the sideboard, a pill says how many the list already
  holds) and the mark that shows the text as it was pasted. With a deck in
  the builder a two-way switch chooses a new deck or adding the rows to
  that deck.
- **The report.** What was taken, a line each with its mark (done, warning,
  note); "Import another" and Close.

"Import n cards" takes what stands in the list and asks first, in a small
sheet over the dialog, when names would be left out or unsaved changes
replaced (`Esc` back to the list, `Enter` imports). A press beside the
sheet closes the dialog only while nothing in the list was changed; `Esc`
and the cross always do. Keys (`editing::transfer_keys`): with the caret in
one of the two boxes the builder's typing path has the keyboard (in the
search `Enter` takes the first card found, `⇧Enter` to the sideboard, `Esc`
goes back to the list; in the name both leave the box); elsewhere `Enter`
imports, `Ctrl/Cmd+V` pastes, and `Esc` puts the search away before it
closes the dialog. Both boxes raise a phone's keyboard like every other
field (`softkeys`).

## The assistant

During play and on the results screen, the log can ask Central about
the latest events or an earlier turn. Only an explicit submission sends
the question and up to 100 lines ending there (400 characters per line,
12,000 combined). Names are replaced at rendering time. No chat, full
player view, replay, roster or clipboard is passed to the model. The same
worker runs an optional check of the report draft with its frozen log.
Both answers are untrusted plain text. Neither can issue a game action,
prevent reporting or submit a report. A cancelled start reply must be
discarded even if the player has already asked another question.

The session offer selects `log_explanation` when Central has loaded its
printing catalog. Otherwise the existing `game_log` path remains available.
Both screens share one question dialog, excerpt builder and citation state.
The structured excerpt covers three turns by default. It freezes the last
included event and carries turn, phase and visible printing references.
The player can emphasize up to eight of those printings. Central resolves
the exact Oracle ID, printing ID and finish against its catalog. The client
uses only permitted art for that same tuple. UB links stay text-only.
Tokens and printings in a language Central's catalog does not hold are
never linked. Central refuses the whole question before it runs when one
link is still unknown to it (a digital or unlisted printing, or a finish
that printing never had). The client then asks the same question once more
without links and, if that is refused too, as the plain `game_log` question
about the same lines. It says why only when that fails as well; the sheet
keeps this until it closes (`log_assistant::Fallback`).

Both ends check replies against the request. Cause, effect, error and note
spans use one-based inclusive rows. The client maps them to the frozen book
before unfolding and scrolling. A changed reader or rewritten book cancels
the question. A request for older turns offers a metered follow-up only
when additional events fit, up to nine turns with the same size limits.

The player's own words become a search filter or a table's settings
(owner, 2.12.2026). Baylee Central does the work: it holds the provider,
its key and the prompts, asks the model and checks the answer against the
ask; the client sends the words and shows what comes back ("Die Assistent
Funktionen sollen vom Central bereit gestellt werden, der Client macht nur
die IO"). The wire, the limits and the provider settings are Central's
(`docs/assistant.md` in Baylee Central); the client's side is
`client-core::assistant` (the state machine, the checks, the form's
filling, the deck's reading) and `lobby::assistant` (the calls, the three
places that ask).

**What is offered decides what is live (owner, 3.12.2026).** The lobby
asks Central for the offer while the builder or the form for a new table is
up, and again every five minutes there. The controls are always drawn, and
live only for what Central offers configured; everywhere else they are off,
and their tooltip says why (`lobby::assistant::Assist::off`): without a
Central account "The assistant needs a Baylee Central account. Sign in to
use it."; with one, for a Central without the assistant (it answers the
question with a refusal), an operator who switched it off, a provider
without a key or an offer that has not come yet, "Baylee Central doesn't
offer the assistant right now.". Off, the builder's wand is dimmed and
opens nothing, and `Ctrl/Cmd+J` does nothing; the Create-table form shows
"Fill in table" off in place of its prompt; the import dialog keeps "Read with
the assistant" off, without tiers or the provider's line. The day's
requests spent: the entry stays, its button is off, and one sentence says
why.

**One job at a time, paced by the lobby.** Central runs one job per
account; the client asks once, then polls once a second, each a short call
on the account worker, so chat and saves never wait behind a job. A job
the player called off is cancelled at Central on the next frame, and an
answer for it is dropped. Leaving the builder, closing the form or
signing out calls the job off. A frame that only waits writes nothing to
the lobby's state: the screen is drawn again only when something it shows
moved (`assistant::Seen`).

**The builder's search.** A wand between the box and the gear opens a
popover: the prompt (400 characters, counted from 360), the tiers (Fast,
Balanced, Thorough, as Central offers them) and "via DeepSeek · 27 of 30
today", and "Create filter". The box's filter goes with the words, so an
ask refines what is there, and a line under the prompt says so. While the
job runs the prompt holds still, a two-pixel bar fills towards the tier's
limit with "6 s of at most 20 s", the button is Cancel, and a tap beside
the popover is swallowed. The answer is read again by this client's own
parser (`cardquery::parse`): a key or a value it does not know would narrow
the list to nothing and say nothing, so such an answer leaves the box
alone with "The answer wasn't usable". A usable one replaces the box's
filter, the popover closes, and a line under the toolbar carries what the
model said of it with Undo, which puts back exactly what the box held when
the player asked. The line goes when the box is edited or the builder is
left. `Enter` sends, `Esc` cancels a running job and otherwise closes.

**Deck roles.** The Stats tab counts nonland copies in the library after
setting aside the commanders. It compares each definition and Oracle ID
with the local registry. Only Implemented and Generated cards with complete
definitions count towards the sample. The bars show the fraction of that
sample tagged by deck generation for ramp, interaction (including burn)
or card draw. Roles can overlap. A dash means no eligible sample.

Each wand opens a draft for that role in the regular search assistant.
The draft uses the commanders' colour identity when present, otherwise the
colours in the main deck. Only the five colour letters can enter the preset
from the pool. Preparing it works locally. The player can edit the words
before sending them and the current search filter to Central. No card list
or deck name accompanies them. A pending manual draft is preserved, a changed
filter or prompt invalidates an incoming answer, and Undo only applies
while the search still holds the answer. The player chooses any additions
from the filtered pool and the normal format check still applies.

The statistics panel shows the odds of drawing colour sources by the
selected turn and the opening-hand effect of a proposed substitution.
Source counts estimate draws, not whether all mana can be spent in that
turn. The assistant can surface up to two matching cards from the local
pool after the client checks their availability and format.

**The Create-table form.** Starting life, decision time and free mulligans
each have shortcuts, step buttons and a text box. The assistant updates the
same fields. The loop rule is always visible.
For a new table only, the prompt stands first in
the form with a send mark at its end. The answer fills only the fields it
decides (template, chairs, life, free mulligans, the clock by its wire
name, spectators, loop policy, the name), each marked with the wand after its caption
until the player changes it; a field the player changed while the job ran
keeps the player's value. The password field never goes to the model.
Editing the prompt cancels the request. The client supplies the check
message beside Undo because a model note can repeat instructions from
pasted text. A response with no applicable fields leaves the prompt in
place. Undo restores the previous draft. Opening the table is a separate
player action. The form sends no levels for the house AI's chairs.

Central advertises `TableLoops` before the client opts in to loop proposals.
The three policies are off, break after one iteration and draw under the
rules. Against a server without this capability, an exact standalone
command such as “Schleifen unterbrechen” or the localized field and value
can fill this field locally. Quoted fragments in longer prompts do not
trigger that shortcut. Undo and protection for intervening edits apply
to both paths.

**The import dialog.** The player may ask for an AI reading of prose, a
partial list or a clean export under the list (`Importing::can_ask`).
An edited review is protected. A GitHub file link first offers a direct
public file download (`docs/deck-format.md` §"A pasted link"). A separate
press sends the text to Central, up to 60,000 characters. The client
recovers explicit finishes locally, matching card, copies, list and
printing where given, including foreign names known to the pool. It reports
print, foil and etched copy counts. Every locally identified row must
survive the second reading with its section, quantity and explicit printing.
A complete, resolved export also rejects additions. On a mismatch the
original review stays in place. Prose and incomplete lists still require
the player to check the model's interpretation.
Deck sites still use pasted exports
(`docs/legal.md`, 2 December 2026: Moxfield and Archidekt forbid automated
access, MTGGoldfish is a grey area). The answer's rows land in the dialog
as a read of its own, "Read by the assistant … It can misread: check the
list before you take it.", which the player reviews, takes or leaves like
any other
(`DeckBuilder::import_assisted`); a row the stored deck could not hold is
listed as skipped by its place in the answer (`assistant::deck_read`), and
the report after taking it says the assistant read it. A text with no deck
list in it is said as such. Changing the paste, closing the dialog or
leaving the builder calls the job off, and an answer for another paste
never lands.

**Privacy.** The first time a device sends words under a provider, the
sentence "Your text is sent to DeepSeek, an outside provider, to be
processed." stands above the button; afterwards it is the tooltip of the
provider's line. The device remembers which provider it was told
(`ClientSettings::assistant_told`). The words never reach a log or
dev-control's `/state` (`Job` prints without them).

## One search, three lists

The deck builder, the zone dialog and the name chooser search the same way,
on the same code (`client-core::cardsearch`, owner, 4.11.2026): a box holding
a line of the query language, a gear that takes it apart into the builder's
controls (`SearchBox`, `filterdialog`), and the keys both answer (`Gesture`,
read through `filterui::{Chords, gesture}`). A criterion is a
`cardquery::Key` with a `filterdialog::Control`, so adding a key adds it to
all three, each according to what its `Surface` can answer. What each owner
keeps is only its list: the deck builder's chips, the zone dialog's tabs.

### Naming a card

What may be named is every card the deck builder has, which is what the
engine takes; a card with no script is in no deck here. The rows are every
face of the pool in one fixed order (`choices::card_name_at`), so a row's
index is its place there and a row answers through `choices::pick` what it
says, however the list is narrowed, a controlled player's question included.

The box and its gear stand above the rows (`hud/ledge/drawer.rs`,
`name_search`), and Enter in the box still takes the highlighted row. The
question's own restriction (`types`, `excluded_types`: "nonland") narrows the
rows apart from the search and is said beneath the box as a fixed line, never
as a row of the builder, so no filter can take it away. Hovering a row opens
the card's preview, as a card named in the log does.

The rows are read against the deck builder's pool in the client's language,
asked for when a name is first asked and lent to the table
(`lobby::lend_the_pool`), so a German client finds "Blitzschlag" and the row
says both names. Until it arrives, and offline, the names are the registry's
English. The walk over the pool is kept between frames
(`choices::card_name_rows`), so it runs when the search changes.

## What the search box understands

`baylee_client_core::cardquery` is the language both search boxes read — the
deck builder's and the zone browser's. It is **Scryfall's**, or the part of it
this client has the facts to answer, and that is not a stylistic choice: it is
the language every player of this game already knows, from the site they look
their cards up on, and a second one invented here would have to be learned for
no gain.

What it covers: a loose word, `name:`, `!exact`, `o:` for rules text (with `~`
for the card's own name), `t:` for the type line, `c:` and `id:` for colours
and colour identity, `m:` for the symbols of a mana cost, `mv`/`cmc`,
`pow`/`tou`/`loy`, and `is:`/`not:` for the yes-or-no properties — the pool
answers `playable`, `partial`, `stub`, `commander`, `basic` and `dfc`, and a
zone answers the three a projection carries: `token`, `basic` and `commander`.
Every comparison Scryfall writes (`=`, `!=`, `<`, `<=`, `>`, `>=`), negation
with `-`, `or`, and brackets. And what only the gateway's table answers
(§"Rarity, set and format"): `r:` for a rarity, `s:` for a set, `f:`,
`banned:` and `restricted:` for what a format says. And `list:` for a ban list the
client holds (§"Ban lists").

Four decisions in it are worth knowing, and three of them were paid for.

**The bare colon is not a synonym.** `c:rg` is *at least* red and green and
`id:rg` is *at most* — which is what makes `id:c t:land` the lands a colourless
commander may play rather than every land there is — while on a number it is
`=` and on a mana cost it is "contains". So `Op::Colon` is kept as its own
operator rather than rewritten at the door, because rewriting it would write
`c>=rg` back into a box a player typed `c:rg` into.

**A loose word looks further here than it does on Scryfall**, where it is a
name and nothing else. This box has always searched the type line and the
rules text beside the name, and the reason it keeps doing so is that it is the
*only* box there is: Scryfall has a page of controls under its own, and a
player here who types `instant` and is told there is no card by that name has
nowhere else to go. `name:` is the narrow reading and has a prefix because it
is the one asked for on purpose.

**A parse never fails and never drops a word.** `frobnicate:yes` keeps its
place as an unknown key and is written back out exactly as it came in; it
simply matches nothing. That is not leniency — it is the property the filter
dialog stands on. A dialog that takes a string apart into controls and puts it
back together has to be able to carry the part it cannot draw, or opening it
would silently delete half of what a player typed. The same property is why
`render` is held against `parse` rather than against a string:
`parse(render(q)) == q` for every query in the test corpus, which is one line
per shape the grammar makes.

**A term the surface cannot answer matches nothing, and neither does its
negation.** The two boxes know different things, and the line between them is
`baylee_view::PublicObject`'s own fields. A zone row is a **projection**, so
every characteristic is there and is the current one — an animated Dryad Arbor
answers `t:creature` and a bear under two anthems answers `pow>=3` — while the
card's *prose* and the pool's bookkeeping are not: no rules text, no printed
mana cost (only its value), no colour identity, no coverage. So evaluation is
three-valued and `Unknown` survives a `-`. `-o:draw` in a graveyard matches
nothing, which is the honest answer; the alternative is a panel claiming every
card in the pile lacks a word it never had the text to look for.

One consequence of the projection is worth saying out loud, because it looks
like a bug and is not: `t:` answers in English in a zone and in both languages
in the pool. A pool row carries the *printed* type line beside the English type
words, so `t:kreatur` finds a creature; a zone row's only type line is built
from the projection, which the engine keeps in its one language. Translating it
would need the catalog's type dictionary, and using the catalog's printed line
instead would be worse than untranslated — that is the card's type line, and
the object on the table may no longer be that card.

The one place it deliberately says *no* rather than guessing is the colour
nicknames. Scryfall knows seventy of them and this does not, and what matters
is how it does not: read letter by letter, `esper` is `{R}` and `boros` is
`{B}{R}` — wrong answers wearing a right one's clothes. So a colour value that
is neither a colour name nor made of nothing but `wubrg` letters is refused,
and is still written back out so a player can see what was refused.

### Rarity, set and format

| Written | Also | Means |
| --- | --- | --- |
| `r:rare` | `rarity:`, `r:r` | a printing at this rarity; `r>=rare` compares in Scryfall's order: common, uncommon, rare, special, mythic, bonus |
| `s:m21` | `set:`, `e:`, `edition:` | a printing in this set, by its code in any case |
| `f:modern` | `format:`, `legal:`, `f:edh` | the format lets the card be played, a restricted card included, as on Scryfall |
| `banned:commander` | | the format bans the card |
| `restricted:vintage` | | the format allows one copy |

None of these is in a pool row or a view. They read the gateway's table
(`docs/protocol.md` §"Pool facts"), which the lobby asks for beside the pool,
once a session (`lobby::poolfacts`, off the one-request chain as the blocks
are), and a table reaches for by itself when something there wants it, because
a player may sit down without ever opening the deck builder. A copy stays on
this machine, one per gateway, as a named document of the settings store; the
next session names its version, and the copy is used only when the gateway
answers `304`. `DeckBuilder::pool_facts` holds it, forgotten with the pool at
sign-out, and `lobby::lend_the_pool` lends it to the `Duel`. So all three
lists answer the same keys, through `Surface::with_pool_facts`.

**A query is asked of one printing at a time, and a card answers if some
printing does.** So `r:rare s:m21` is a card that was rare *in M21*, not one
that was rare somewhere and printed in M21 at some other rarity, and
`-r:common` is a card with a printing that is not common, not one that never
was. That is Scryfall's reading too. `cardquery::matches` first asks with no
printing in hand, so any answer that does not depend on one stands, and walks
the card's printings only for what is left undecided.

**A row answers for the card, whichever printing it shows.** A pool row is the
card; a deck row is not searched at all; and an object in a zone names a
printing by a Scryfall id the table does not carry, because 43 887 pairs are
what the filters need and half a million printing ids are not. So `s:m21` in a
graveyard is "this card was printed in M21" even where the art on the row is
another printing's, on every surface alike. A list that shows a printing the
table can name would hand the query that one printing and nothing else
about the language would change.

**In a zone these are facts about a card already visible, never a way to learn
a hidden one.** A row hands the query `PublicObject::card`, which the view
gates on what this seat may know. A face-down card has none, nor has a token;
neither answers these keys, a term and its negation alike, and the two read the
same, so a filter cannot tell one from the other. The facts are the card's,
not the object's: a Clone that became Serra Angel answers as Clone, because
rarity is no characteristic it copied.

**Without the table a key says it is not available and matches nothing.** That
is offline, signed in nowhere, at a gateway with no catalog (it sends an empty
table, which counts as none), or an older gateway. `Surface::answers` then
refuses the five keys, so a term and its negation both answer `Unknown` and no
row is shown, and `FilterNoPoolFacts` says why where the player is looking:
under the row in the builder, in the add menu (which stops offering them), in
place of the deck builder's and the zone dialog's empty line, and under the name
chooser's box. A card the table lacks, a card with no verdict stored and a
format the table has not heard of answer `Unknown` the same way; the last is
the builder's general warning, `FilterForm::unanswerable`.

### Ban lists

| Written | Means |
| --- | --- |
| `list:"My Commander"` | a list the client holds names the card, whatever it says about it |
| `-list:modern` | the list leaves the card alone |

**What `list:` reads is what the client holds.** `GET /banlists` answers the official
lists and the caller's own, each with its cards by registry index; the lobby asks at
the moment it asks for the table (`lobby::poolfacts`), a list saved or deleted brings
a fresh answer, and the lobby lends the shelf to the table beside the table's facts
(`cardquery::ListShelf`, `Surface::with_lists`). So the deck builder, the zone dialog,
the name chooser and the list editor all have it from the one path: `cardquery` and
`filterdialog`, where it is a choice row offering the lists, a player's own first.

**A list goes by its name, case and accents aside.** An own list by what its owner
called it; an official list by its format's key or by what the format is called in
the client's language or in English, so `list:modern` and `list:"Duel Commander"`.
A player's own list comes first, so one named after a format answers to its name.

**It says what it cannot answer, as the table's keys do.** Three-valued again: a row
with no card (a token, a face-down card) answers nothing, a term and its negation
alike. A name nobody here knows answers nothing either, and is the builder's general
warning. Holding no lists at all (offline, or a gateway from before them) leaves the
key out of the add menu and says `FilterNoLists` where `FilterNoPoolFacts` would stand
(`cardsearch::lacking`, the one door). A gateway that has none to give is a shelf with
nothing on it, so a name there is a name nobody knows.

## Taking a filter string apart

The gear inside the search box opens a builder, and the builder has one
property the whole thing is designed around:

```text
FilterForm::of(&query).query() == query
```

for **every** query, not only the ones the controls understand. A dialog that
decomposes a string and recomposes it differently rewrites what the player
typed the moment it is opened — and the first thing anyone does with a builder
is open it to look.

`baylee_client_core::filterdialog::FilterForm` is a **list of parts in written
order**, and that is what buys the property. Each top-level part is either a
`Row` — a term with the minus that may stand in front of it, which a control
can draw — or an `Opaque`, a branch that has no on/off reading and is carried
whole. `t:creature (c:r or c:g) mv:3` opens as control, chip, control, and
closing it gives back that exact line.

Two shapes were rejected on the way. **A struct of named fields** — one
`name`, one `mv`, one colour rule — loses a query a player may perfectly well
have written: `mv>=2 mv<=4` is a range and `t:creature t:goblin` a pair of
types, and a single field would drop one of each on the way in. And **taking
the terms out and appending what is left** is how most builders are written,
and is why most builders reorder the line they were opened on; keeping each
part in its place means the rebuilt query is the one that came in.

What a control may stand for is the top-level conjunction and nothing deeper.
A control says *this term is on*, which is a reading a term only has where
everything beside it must also hold — `a or b` minus `a` is `b`, a different
question — so a term inside a bracket is never lifted into a ticked box. That
is the same line `FilterPart` draws, said from the other side.

`Control::of` maps a key to the widget it wants (text, colour pips, a
comparison and a number, a tri-state tick, a mana cost, a choice from a list),
and a key nothing knows gets a plain text box rather than being hidden:
`frobnicate:yes` is
still something a player can read and edit. `FilterForm::unanswerable` names
the rows the surface the dialog was opened from cannot answer — it is a
warning beside the control and never a refusal, because a term this surface
cannot answer hides every row, which reads exactly like a search that found
nothing, and this is the one place the client can say so before it happens.

### Opening it writes nothing back

`FilterPanel::written` answers `None` until a row has actually been changed,
and that is the sharpest edge in the feature. What is proved above is about
*queries*, and a box holds a **string**: `Key::render` picks one spelling out
of the several Scryfall accepts, so a builder that wrote its own reading back
on opening would turn `color:red cmc:3` into `c:r mv:3` — the same search, and
a box rewritten by nothing but being looked at.

A fresh row is written into the box straight away, though, which means every
one of them has to be a term that **narrows nothing**. Two of the five word
keys read the other way round until the builder began opening rows — `o:""`
and `!""` matched no card at all — and two were worse than wrong: `""` and
`!""` were read back as `Query::Anything`, so a row a player had just added
vanished out of the box that was holding it. `wrote_nothing` is the
distinction the parser was missing, and it is only visible before `unquote`:
`""` is a value somebody wrote and a bare nothing is somebody mid-word.
`cardquery::tests::a_value_nobody_has_typed_into_narrows_nothing` is the
guard, and it asserts the parse beside the match because the corpus round trip
cannot see this one — an `Anything` written and read again is an `Anything`.

### One caret, and the buttons carry the meanings

The builder is a **mode of the search box**, not a window: the box keeps
showing the string, the gear inside it stays lit, and a tap in the box shuts
the builder and takes the caret. At most one row of the builder holds a caret
at a time, and while it does, the whole chord set goes there — Backspace,
Delete, the arrows by character, word and line, shift-extended selection, ⌘A.
What gets typed is put through `cardquery::value_of`, the parser's own reader,
so a row arrives at exactly the value the same letters typed into the box
would have made. That is also what reaches the things a keyboard of six mana
symbols cannot spell: `{W/U}`, `{R/P}`, `{X}`.

Every button in the panel carries a `filterdialog::Act`, and
`crate::filterui` — the one drawing, in either register — calls no method on
the panel at all. The owner reads the component and hands the `Act` over. A
control added to the builder is therefore wired by being drawn, which is the
failure this crate has shipped before: `Interaction::activate` sat written and
reachable from no button, and a test that calls the method cannot tell.

The two exceptions carry a marker instead of an `Act`, and both for the same
reason: the gear and the panel's *Done* are about whether the panel is on
screen, which is its container's business and not the model's. A model that
could close itself would be a model that knew it was drawn.

### A row is drawn by what it holds

`FilterPanel::control` and not `Control::of(&term.key)`, because one key
spells more than one kind of value: `c:r` is a set of colours and `c>=2` is a
count of them, `is:token` is a flag and `is:permanent` is a word this language
does not know. Drawn by the key alone, the second of each pair was a row of
unlit buttons — saying nothing about what it held, and one press away from
overwriting it. What no control can draw is drawn as a text box, which draws
whatever was written.

Three things had to move with it, and all three are the same mistake in
different clothes: a control that knows the key but not the value. The stepper
read `Value::Number` alone, so `+` on a `c>=2` row read nought and wrote
`c>=1`; `SetNumber` *wrote* a `Value::Number` whatever the key was, which
under `c` renders the same string and parses back as a `ColorCount`, so the
box was right and the form held something the box could never have produced;
and the `gerade`/`ungerade` pair is offered only where the key itself reads a
number, because `c:even` goes through the same reader every value does and
comes back an unreadable word. The number a button writes now goes through
`cardquery::value_of`, which is the same door the caret types through.

The caret is the exception that proves it. Typing re-reads the value on every
keystroke, so its kind changes mid-word — `toke` is a word and `token` is a
flag — and a row that swapped controls on the `n` would take the box out from
under the letters while the caret still named that row. A row being typed into
is a text box until the caret is given back.

All of this was found by **photographing** the dialog, not by a test: the
round trip was green throughout, because the form was carrying the values
faithfully and only the drawing could not show them.

### A choice row

`Control::Choice` is one word out of a list (`filterdialog::choices`): a
rarity's six, with the comparison strip because a rarity has an order; a
format's, the ones a player reaches for first and then the rest of what the
table holds; a set's, a dozen at a time by code or name, a code that begins
with what was typed first, newest first within each. A format or a set row has
a box, and it is the one row that stays what it is under the caret: its value
is a word whatever the letters are, so nothing changes kind mid-word, and the
list is what the letters narrow. A press writes the word through `value_of`,
and a press on the word it holds takes the row back to nothing, because a list
has no other way of being asked for nothing. `Act::Choose` carries the word
inline (`ChoiceWord`), so it stays `Copy` and a button means what it says
however the list moved since. A value no list holds, `r:frobnicate`, is a text
box like any other.

### One drawing, two registers

`filterui::Register` is six colours — a ground, a control's ground, a line,
two inks, and one colour that means *on*. The zone browser passes
`Register::TRAY` (candle on dark oak) and the deck builder `Register::LOBBY`
(teal on slate), and nothing else about the panel differs. That both surfaces
draw from one function is the test of whether the split was made in the right
place; a second drawing would be a second set of buttons to keep in step with
the model.

The two differ in one thing that is not a colour: the `Surface` they hand it.
A zone row is a projection and a pool row is a printing, so the flags an `is:`
row offers and the rows the panel warns about are not the same on both.

## A cast paid for while it is cast (`LegalActions::payable`, 08.10.2026)

A card the pool cannot pay for is no longer paid for first and cast second.
That order put the mana's own triggers on the stack between the taps and the
cast (City of Brass; any painland beside "whenever you're dealt damage"), a
creature could no longer be cast, and the run stopped with the lands tapped
and the mana floating (`PlanSpellRefused`). `fire_cast_payment` starts
`ManaRun::cast_first` for a card in `LegalActions::payable`: the cast is sent
first, the cast's own questions (mode through `take_the_chosen_cast_mode`,
X, targets) are the player's and the run waits through them, and the payment
window the cast opens is planned the way "Pay now" plans it
(`Duel::compute_owed_plan`, against the pool as it stands), staged, and sent
as one `PlayerAction::PayWindow` (§"Paying a window: staged, then sent
whole"). A window nothing plans is left open with the reason said — never
passed on the player's behalf, which would reverse the cast in silence; the
shelf's "Don't pay — the spell goes back" and "Cancel cast" are the player's
ways out. `reachable` still
decides whether the card is lit; the plan that made it reachable is only the
promise that the window can be paid. A card already `castable` (mana floating,
or Phyrexian life alone) takes the old run. The house AI still floats first:
it casts only from `castable`.

## A payment window, and the sentence it did not have

A CR 605.3a payment window is **deliberately shaped like nothing**: an
ordinary `Pending::Priority` offering mana abilities and no plays. That shape
is what lets every client draw it and every agent answer it without a new
question — and it is exactly why neither could tell it from a quiet pass over
untapped lands, which is most windows most turns. The house agent said yes to
ward's tax, was handed the window, found nothing castable, passed, and its own
spell was countered. `PlayerView::owed` (`VIEW_VERSION` 24) is the answer, and
it is a field rather than an inference on purpose: reading "I owe something"
off an offer of mana abilities with nothing castable would tap lands in every
other quiet window too.

**The paying was never missing. Only the telling was.** A player in that
window can already tap lands one at a time and watch the mana float — mana
abilities are the documented exemption from the arming contract (one tap,
CR 605.1, because floating mana is the cheap mistake), and a payment window is
made of nothing else. So this is not the arming path pointed at a new cost. It
is three things that say what is happening:

- **The sentence.** `Prompt::headline` takes an `owing` flag and answers
  `Phrase::PayOrPass` instead of "Your move", on either player's turn — a
  payment window on an opponent's turn is still a payment window, so `owing`
  beats `Turn` rather than sitting inside it. It says what the window *is* and
  not what is owed, and stops short of what declining costs, because whether
  it is a countered spell or an unpaid tax is the engine's sentence.
- **The number** (since 09.12.2026 the pay row's pips, §"One payment
  draft"; before, a strip at the shelf's right end rather than in its middle
  column), drawn by the same `manapip` as the plates' pools (since 08.10.2026
  the strip says only this; the pool is on each seat's plate, §"Two lines, and
  a plate at the mat's end"). It is the **remainder**, not the cost: `manaplan::remainder`
  subtracts the pool by the planner's own matching (a hybrid by either half,
  `{2/C}` the cheaper way, a CR 609.4b spending permission counted,
  restricted mana not, as in the planner), so `{2}{G}` owed with a Forest
  tapped by hand says `Owed {2}`, and paid in full `Owed {0}` until the pass
  settles the window. One matching for the strip and the pay button, so the
  two cannot disagree about what the pool covers
  (`nothing_is_owed_exactly_when_the_pool_pays_without_a_tap`). It is drawn
  only in this seat's own window (`view.awaiting == view.seat`): a seat
  watching an opponent pay a ward tax is owed nothing from its own pool. The
  strip stands exactly while something is owed and folds away when the
  window closes.
- **The lands**, through the planner unchanged. `manaplan::plan` takes a cost
  it did not derive and spends the pool first by its own contract, so passing
  `owed` — which is the *total*, not the remainder — needs no arithmetic here
  at all. `glow::WILL_TAP` lights what it names.

`Duel::proposing` is what keeps those lands honest. It is an enum —
`Nothing` / `Armed` / `Owed` — and not an `Option<&Armed>` beside an
`Option<&Plan>`, because two options are four states of which two are
nonsense, and the third source this grows in a year would arrive as a third
option every reader could go on ignoring. An armed deed wins over an open
window: it is a commitment the player made, and a window opening underneath
it does not relight the board. Nothing is ever *armed* by a window, which is
its own test — arming here would be the contract growing an exception for the
one case it was written to exclude.

The plan is cached on `Duel` and refreshed on **both** edges, because it needs
both: the view carries `owed` and the pool, the pending carries the mana
abilities that could pay it, and the engine sends them in either order. A
refresh on one edge only fails silently — the lands simply never light — so
the order is asserted rather than trusted.

`a_quiet_priority_window_over_untapped_lands_lights_nothing` is the test this
whole field exists for, and it is the house-AI bug written from the client's
side. If it is ever green for the wrong reason the feature is a permanent glow
on every land a player owns, all game.

## Paying a window: staged, then sent whole (`PayWindow`, 13.10.2026)

The owner's report: a "pay or …" price (Pact of Negation's upkeep, Rhystic
Study's tax) answered Yes counted as unpaid unless the lands had been tapped
by hand first, and every tap made by hand was real at once — a painland's
damage, City of Brass's point, a land tapped by mistake that stayed tapped.
The engine now takes a window's whole payment as one all-or-nothing action
(`docs/protocol.md` §"Paying a window in one action"), and the client
stages the taps until the player confirms. One surface for every window that
owes a fixed cost (`Duel::paying`): a spell's own (the `payable` road), an
activation's, a tax, a pact, ward.

- **Staging** is `client-core::paystage::Staging` on `Duel::pay_staged`, in
  the order the player made it, one tap per permanent — since 09.12.2026 the
  draft every payment shares (§"One payment draft" below): a click on a
  source corrects it, and nothing is sent. A mana-bubble pip carries its
  colour, which is the answer the tap will ask; a written row stages only
  when the planner's reading says its tap asks nothing (`staging_step`), and
  anything else is sent one action at a time as before, which the window
  still accepts. `Esc` (above the cast's own rung) or the pay row's reset
  puts the suggestion back; nothing was sent, so nothing else changes. A
  plan that activates one permanent twice (Druids' Repository, a counter
  each) stages both (`Staging::extend`).
- **What it is planned from** is the shared planner's reading of the window
  (`baylee_ai::spend::inputs_for`, `paystage::WindowMana`): the unrestricted
  pool, every source (each restricted tap the engine names for the window),
  and the restricted mana floating that it names, earmarked for what is owed
  (`Staging::suggest_in`, `covers_in`, `remaining_in`). So the window pays
  what the reach lit: Hymn to Tourach beside Great Hall's black and Study
  Hall, which lit and then stopped (`CardCostsUnavailable`) while the window
  planned no conversion beside restricted mana (Carbon b9, c1).
- **Drawn** as `Proposal::Staged`: the permanent splits from its pile and
  lies turned (`board::card_group` sets the tapped bit on the group, never on
  the view) with `WILL_TAP` on the felt; the suggestion is lit and upright,
  as the owed plan always was (`Proposing::Paying { plan, staged, .. }`).
- **What is owed** is the pay row's pips (§"One payment draft"), filled
  where the draft pays a symbol (`Duel::draft_remaining`: the pool plus each
  tap's worth by the planner's reading of its source, `paystage::worth`,
  which never over-counts).
- **The confirm** (`Duel::confirm_payment`, `Space`/`Enter`, the pay row's
  ✓) sends the chosen taps and the suggestion's: it stages the lit plan for
  the rest (`stage_owed_plan`) and pays in the same press (QA 06.12.2026,
  #6: a "Pay now" that only staged read as a press that did nothing). How
  many taps the cost does not need (`Staging::spare_in`, #8) stands in the
  row as `+N`: every chosen tap is made and a spare one's mana floats, so
  the player sees that before pressing rather than after. It sends
  `PayWindow { steps }`: each tap as the engine offers it
  (`paystage::tap_action`), followed by `ChooseColor` exactly where the step
  carries a colour.
- **A refusal** comes back as the engine's sentence with the same window
  re-asked (`reask`, both hosts). `Duel::keep_staging` keeps the staging for
  the same window — same owed cost — and drops only the taps no longer
  offered, so the player corrects it rather than starting again; a closed
  window or a different cost empties it.
- **Declining** is the pass, labelled with what it costs where the client
  knows: a cast goes back, a pact's debt loses the game
  (`Duel::declining_costs`, from the `YesNoPrompt` the seat said yes to).

A spell paid in its own window does not stop there for a third press: the
armed card's draft was the staging, and the click that confirmed it is the
Go (`advance_cast_first`, §"One payment draft"). The tap-first runs that are
not windows (a cast not in `payable`, an `unpaid_abilities` activation, a
mana bubble outside a window) keep `ManaRun`; the house AI and the seat
bridge keep paying one action at a time. A granted mana action (a fixed
`AddMana` paid with life) is staged like a tap from its sheet — confirming
it again takes it back — and goes out after the taps as `TakeGrantedAction`
inside the same `PayWindow`; one that costs mana would spend the pool being
counted, and is still taken at once.

## One payment draft: correct the taps, then Pay (09.12.2026)

For a reachable hand spell with one unambiguous cost, inspecting the card can
light the proposed sources before the first click. The preview calls the
same planner without writing a payment comparison or submitting a decision.
An active draft owns the lighting as soon as the player arms a payment.
The spare-source row shows colour alternatives on untapped simple sources.
Follow-up names are estimates under current permissions, excluding the
original floating pool and sources that require a price, conversion or
sacrifice. Choices with multiple modes still open their own UI.

The owner (09.12.2026): after the automatic tapping there should be a step
where the player sees the proposed taps, deselects single ones, taps other
sources instead and confirms with "Bezahlen"; the variants that already
existed are to become one, with no redundancy, compact, with mana symbols
and no large labels. Two had grown apart: an armed spell lit the lands it
would tap and a click on any land **disarmed it and tapped that land for
real**, while a window staged taps one click at a time behind "Pay now (tap
N)", "Untap all" and an "Owed … left …" strip. Now every payment this
client proposes taps for is one **draft** (`paystage::Staging`,
`Duel::pay_staged`), whether it is for a deed armed before it is cast
(`Deed::Run`: a spell, an ability, suspend, foretell) or for a window the
engine holds open. `Duel::draft_owner` names whose it is (`PayFor`), an
armed deed before a window; another payment starts with an empty draft.

- **Three states of a source.** The planner's *suggestion*
  (`Duel::owed_plan`) is lit and upright. A tap the player *chose* lies
  turned (`Proposal::Staged`). A source the player *struck* is dark: the
  suggestion no longer reaches for it until the draft is reset
  (`Staging::strike`, `free`). An idle usable source keeps its amber
  `ACTIVATABLE`; one that taps drops it, because one card carries one claim
  (`cardmat::Offer::on`). No glow bit is new.
- **A click corrects, never taps** (`input::edit_draft_on_click`, before
  the disarm in `activate_card`; the card cursor's `Enter`/`E` in
  `armed_keys`). On a source that taps it strikes it; on any other source
  of the payment it chooses it. A pile stands for its members: the lit part
  strikes one, the dark part chooses one. The suggestion is planned again
  around the edit and reaches **first for a different kind** than any
  struck (`Duel::suggest_around_struck`): striking one of five Forests
  would otherwise relight its twin and read as a click that did nothing.
  Only where nothing else pays does a twin come back. An untouched armed
  draft is exactly the plan it was armed with (`compute_owed_plan`), so a
  player who never clicks pays as before.
- **What Pay lit is what Pay taps** (owner, 17.12.2026). A card the lands
  reach is cast first and paid in the window its cast opens, and that
  window planned again and paid at once: the Mana-AI's plan was lit, the
  heuristic's was tapped (0.4.1, before #614 carried the armed plan in),
  and on main still wherever the window owed another price than the plan's.
  The window now pays the corrected draft, or the armed plan (all of it at
  the same price, its first taps at a lower one), and nothing else unseen
  (`Duel::pays_what_was_shown`). Where it owes more (an X announced after
  the click, a kicker said yes to) its plan is the lit taps and the
  planner's for the rest (`carried_and_the_rest`), lit, and the window
  waits for the player's Pay (`paid_as_shown_tests`). A price the client
  read differently from the engine is mended where it is read: a mandatory
  additional cost with no other branch this seat can pay (Eaten Alive with
  no creature to sacrifice) is priced in mana by `mana_run::spell_cost`,
  `reach` and `castmodes`, as the house and the seat already price it.
- **A mana ability the draft cannot stand for opens the sheet** (report
  01a27b92c254, 15.12.2026). Baldur's Gate's `{2}, {T}: Add X mana of any
  one color` costs mana and makes a number no plan here counts, so the
  draft only ever taps the Gate for its `{C}`; a click on it could strike
  that tap or choose it again and nothing else, and the second ability,
  reachable from its sheet at free priority, was unreachable once a spell
  was armed. Now a click on such a source while an armed deed's draft does
  not tap it (dark, or struck by the click before) opens its sheet
  (`activation::leaves_the_payment`): its pip chooses the `{C}` for the
  payment as the click did, and its written row puts the deed down and arms
  the ability as it is armed outside a payment, so its mana is made first
  and the deed, one click away again, plans against what floats. In a
  window the spell is already cast and the click corrects as before.
- **Colour without a question where one answer will do**
  (`choose_by_hand`, `Staging::colour_for`, `paystage::hand_tap`). Each
  colour a hand-chosen source makes is tried by choosing it in that colour
  and asking the same matching the row and Pay read (`remaining_in`,
  `suggest_in`) — no second arithmetic. A colour is *missing* when it pays
  a symbol that is not generic, *viable* when the rest still plans beside
  it. One viable colour is taken; several open the permanent's own mana
  bubble with those and only those (`Duel::pay_colours`,
  `abilities::only_colours`, read by both the sheet and the keys so a pick
  by position picks the pip drawn there); none missing takes the free
  colour the rest of the hand wants most (`manaplan::colour_the_hand_wants`
  over `manasources::wanted`, the hand without the card being paid for, by
  the scarcity `prioritize` already ranks by). A painland's coloured,
  damaging mode is reached only where its colour is missing.
- **The pay row** (`hud/ledge/payrow.rs`, Fable's design) stands in the
  shelf's middle in place of the armed row and the window's answers: the
  way out (✕; icon alone where it takes back a cast or an armed deed,
  with its words where declining is a loss), a capsule of glass holding
  the cost as mana pips — filled where the draft pays a symbol, a ring in
  the symbol's colour where it does not (`manaui::spawn_pip_open`; shape,
  not hue alone), a generic symbol counting down — then the tap symbol and
  how many permanents Pay taps, `+N` spare in candle ink, the reset (live
  once the draft was touched), the granted actions where offered, and the
  primary ✓ with one word, dead while nothing plans the rest. Its words are
  `Hint`s; the capsule's says how the draft is corrected. The sentence beside it names what is paid for, and stands empty where nothing is named (a miracle's cost, a ward: the long sentence ran over the hand's tools at 1440 px). Below 960 px the
  primary keeps only its ✓ and the pips shrink. The "Owed … left …" strip
  and the labels "Pay now (tap N)", "Pay (tap N, 1 more than needed)" and
  "Untap all" are gone.
- **Pay** sends what the draft taps. In a window that is one `PayWindow`
  (above). An armed deed's draft is read before the deed is taken
  (`Duel::confirmed_draft`, `Confirmed`): a tap-first run taps the
  corrected plan, and a cast-first cast carries it to the window the cast
  opens (`Duel::take_confirmed`): struck stays struck, chosen stays chosen,
  the suggestion's taps the player saw are added only while the window
  still owes anything — a window owing less than the draft was priced at
  taps no land the player did not choose for nothing — and the window's
  own suggestion pays whatever it owes beyond them. An uncorrected draft is
  paid exactly as before.
- **What the player corrected** stays readable after the fact: the
  suggestion as the player saw it before touching the draft
  (`Duel::first_suggestion`, noted on every plan until the first edit and
  carried into a cast-first window as `Confirmed::first`), beside what Pay
  sends (`Duel::drafted_steps`) and what was struck (`Staging::struck`).
  Nothing reads it yet; it is the hook for recording payments (#574).
- **`Esc`** puts a corrected draft back first (`Duel::unstage_all`), and
  only then disarms or goes on down the window's rungs.

Nothing reaches the engine or the wire that did not before: the draft is
this client's, and what it sends is the actions it always sent. The
choices a player makes here are in every hosted game's record as the
`PayWindow` steps and taps they were.

## The mana stream: how the player paid, for the Mana-AI (#574, 09.12.2026)

At a hosted table the client writes what the record cannot say about each
payment (`docs/protocol.md` §"Mana payments for training", contract
`mana_payment_v1`): the suggestion as the draft first showed it, the
sources as this client read them, the hand, every edit (`stage`, `strike`,
`unstage`, the reset, granted mana staged), Pay with the taps the player
had chosen, each action as it leaves, the engine's refusals, a cast taken
back, and the times. The owner decided it is always on; there is no
switch.

- **Where it is told.** `mana_hooks.rs` is the table's side:
  `refresh_owed_plan` opens a payment (`note_mana_shown`), the draft's edits
  and Pay report themselves, `keep_staging` calls off a draft that went
  unpaid, and `flush_outbox` hands it every action it sends, because the
  engine tells a record line for each (`SeatInputs`, `HostMessage::Applied`)
  and a line has to meet its own action. `mana_stream.rs` is a pure state
  machine that builds the lines from that; its tests and
  `mana_hooks_tests.rs` (an armed ability paid against a real engine) hold
  it.
- **How a tap was chosen** is the suggestion's (`plan`), the player's own
  (`hand`, chosen before Pay), the suggestion's source answered another
  colour (`plan_edited`), or a source the draft put in after it was shown,
  sent with the draft at Pay (`replanned`: what pays instead of a struck
  land; a strike says only "not this one", so its refill is not the
  player's pick). The result is `taken_whole`, `taken_changed`,
  `declined` (no tap of the suggestion), `cancelled` or `refused`.
- **One suggestion, one Pay per payment.** The suggestion is the one the
  player saw: shown again unchanged it is no event, and once they touched
  the draft or said Pay it stands. The window a cast-first cast opens is
  paid with what they confirmed (`take_confirmed`), so its own plan is not
  a new suggestion, and the draft paying it is not a second Pay; only a
  refusal, which hands the draft back, opens both again.
- **Only where it can be joined.** A table that tells no record line (the
  client's own game against the house, Tower, an older engine) keeps no
  stream. `mana_sender.rs` in `baylee-client` sends it, one batch at a time,
  to the lobby's gateway with the lobby's session, and hands the gateway's
  count back (`ManaStream::answered`). A `404` (no collection there) stops it
  for that game; another refusal (a record not stored yet, a ranked game
  another host plays) pauses it twenty seconds, and eight in a row stop it.
  Without a session at most 256 finished lines wait; nothing is written to
  disk.

## Tapping lands for a spell

The engine offers a spell as castable only when the mana is **already
floating** — `casting::can_cast` checks the printed cost against the pool, and
the pool is empty until something is tapped. That is the correct rules answer
and a miserable one to play against: a hand of spells and five untapped lands
looks, to a client, like a hand with nothing in it.

`baylee-client-core/src/manaplan.rs` is the other half of that question. Given
a cost, what is floating, and the sources the engine *itself* listed as
tappable, it returns the taps that make the spell castable — or `None`, which
is a real answer too: it is what leaves the card unlit.

The matching is Kuhn's algorithm on a bipartite graph of demands against
available mana, not a greedy sweep, because greedy produces the classic
misplay: it pays the generic pip with the only land that makes black and then
cannot pay `{B}`. Two orderings turn "a matching" into the matching a player
would make — demands are taken most-constrained first, and each one reaches
for floating mana before any tap, then for a **clean** tap before a priced
one, then for the *least* flexible source that fits. So the Forest pays the
green pip, the Command Tower is still untapped afterwards, and Ancient Tomb's
two damage are taken only where no free land fits.

Price comes before breadth, and one case decides it: Ancient Tomb beside a
Command Tower paying `{1}`. By breadth alone the Tomb goes first (one colour
against five), and the player takes two damage with a free land untapped.
Payability does not move, since Kuhn finds a matching whenever one exists
whatever the order; only which taps it picks moves. But an order is per pip
and a plan is per permanent, so price first on its own would tap the Tower
*and* the Tomb for `{2}`, where the Tomb alone pays it for the same two
damage. So the matching is followed by `consolidate`, which gives back any
tapped source whose pips fit on mana the plan already has: floating, or the
unused half of a permanent it taps anyway. A priced source is tried first,
then the roomiest. The same pass stopped a Forest listed before a Sol Ring
from paying half of `{2}` beside it, which predates any price.

An order ranks units and a plan is the permanents it taps, and an augmenting
path frees a unit by moving the pip that holds it on to the next unit in the
order, whatever that unit is worth. With `{U}{G}` floating and `{3}{U}{G}`
owed, the floating mana went to the generic pips and the `{U}` moved onto the
only Island, where three Forests paid the `{3}` and a `{G}{U}` card in hand
needed the blue (Carbon b4, 12.11.2026). So each consolidation is followed by
`spare`, which offers the dearest tapped permanent the cheapest untapped one
ranked below it (clean before priced, then `Source::preserve`, then fewer
colours), matches its pips again over the floating mana, what the plan taps
anyway and the one offered, and keeps a trade that pays every pip and spends
no less of the floating mana. The taps never grow and payability does not
move. The frozen house plans without it (`manaplan::plan_frozen`,
`docs/observed-faults.md` entry 75).

The X question is capped by the same planner (`manaplan::greatest_x`), and a
spell with convoke, improvise or delve is paid by its creatures, artifacts
and graveyard as well: `manaplan::Assist` reads them off the view (a
permanent already counted as a mana source taps once), a coloured creature
as one more source of its colours and the rest as generic help, and
`greatest_x_assisted` counts them (CR 702.51a, 702.126a, 702.66a). Capped by
mana alone, Chord of Calling beside five Forests and three green creatures
was offered X up to 3 where 5 is paid. Improvise an effect grants for the
next spell is not in the view, and is not counted.

While that question stands, the table lights what the spell could target at
the number on the dial (`xpreview`), and turning the dial moves the light: X
is announced (CR 601.2b) before targets are chosen (CR 601.2c), so Repeal
asks for a number about permanents nothing pointed at. It is the light of a
card a question takes (`glow::CHOOSABLE`), on the felt, on a stack row, on a
graveyard holding such a card and in the zone sheet's rows
(`Reach::AtThisX`). It is a light only: a press on it answers nothing, nothing
is dimmed, no X is withheld, and what the view cannot say (protection, a
kicked spell's own targets) stays dark. A spell whose X only counts or
measures, Fireball's damage, lights nothing. An activated ability's X lights
nothing yet, since the view names the spell being cast and no ability being
activated.

A paid mana ability (a filter land's or a Signet's `{1}, {T}`) is a trade and
not a source, and the matcher above never sees one. `manaplan/convert.rs` is
asked only when it has said no, so a board that planned before plans the same
taps: at most three converters, one matching a chain, a converter's mana paying
only what stands after it, so nothing pays for itself. The steps run payers
first, the conversion next and the plain taps last, because the engine spends
a generic cost out of whatever floats, white first (colorless first at a table
whose pool says `colorless_first`, protocol.md §"Colorless mana pays generic
costs first"), and the seat does not choose: a Slough tapped ahead of Shimmering Grotto loses its `{R}` to the
Grotto's `{1}`. Each plan is walked through with the pool spent that way before
it is answered, and one the walk leaves short is no plan. A step can answer two
colours, for Mystic Gate's two picks.

Among clean sources of one breadth, `manaplan::prioritize` decides what is
kept, in three tiers that are never traded against each other: a creature
(its attack and its tap), then a permanent used for more than mana at no mana
of its own (an
ability activated on the battlefield that is not a mana ability,
`CardDef::use_beyond_mana`: Karakas;
statics like Urborg's do not count), then the colours the hand still needs.
The registry's answer comes in as a predicate, from the client
(`cardart::taps_beyond_mana`) and from the house AI alike. A Karakas beside
a Plains used to tie and fall to the object order, so it was tapped first
about as often as not (report 30.10.2026; `a_utility_land_is_tapped_last`).
An ability that costs mana of its own (Mind Stone's draw, a creature land's
animation) only breaks a tie: kept up with nothing left to pay for it, Mind
Stone cost a hand its `{U}` (report 5.11.2026;
`a_rock_with_a_paid_ability_gives_way_to_a_colour_the_hand_wants`).
What such an ability costs is a colour wanted, beside the hand's: the client
and the seat hand `prioritize` the mana costs of the abilities the engine
lists as waiting only for mana (`LegalActions::unpaid_abilities`, mana
abilities aside; `baylee_ai::board_claims`), so the only Mountain
Thornscape Apprentice's "`{R}`, `{T}`" needs is kept as a scarce colour of
the hand is. Ranked by the hand alone, Sabertooth Nishoba's one plan tapped
that Mountain and left a Forest standing (Carbon b6, 12.11.2026). The house
ranks by its hand alone (`docs/observed-faults.md` entry 78).

The client ranks a spell's sources by the hand **without that spell**
(`manasources::sources_for_spell`): its own colours are the ones being paid
now. And it ranks a permanent by **every colour its free taps make**
(`manaplan::prioritize_every_tap`), the colours of the mode one-tap-per-
permanent keeps aside (`Source::dear`) beside its own where that mode costs
nothing beyond the tap. Bleachbone Verge makes `{B}`, and `{W}` beside a
Plains; read by its `{B}` alone it tied with a Plains wherever the hand
wanted as much white as black, the tie fell to the object order, and the
Verge paid Ajani's Pridemate's `{1}` beside two Plains, leaving the Eaten
Alive in hand without black (report 01a26509, `auto_pay_tests`). A
painland's coloured tap costs a life and is not counted: Yavimaya Coast
still pays a generic pip with its `{C}` and the Island stays. The house
ranks each tap as a source of its own and keeps `prioritize`.

An activation's payment goes one step further, because there the paid
ability is not a guess about later: another permanent whose own ability taps
it and waits only for mana (`LegalActions::unpaid_abilities`; the second
Rishadan Port) is left untapped wherever the rest pays the activation and,
after it, that permanent's own price, from untapped sources alone; the
dearest is given up first, and with none kept the plan is the one above, so
nothing payable stops being so (`baylee_ai::spend::plan_keeping`; Carbon b4,
11.11.2026: two Ports paid each other's `{1}`, and both could never be used).
A mana ability paid by removing its own counters and no tap (Druids'
Repository) is read once per activation its counters pay, each its own step
(`baylee_ai::spend::repeat_counter_sources`, at most eight). Both are the
shared planner's, for the client and the seat; the frozen house keeps its
reading.

Four rules keep it honest, and they are the reason to read the module before
changing it:

1. **Every step is an action the engine offered.** A `Source` is built from
   `LegalActions` — `mana_abilities` for the CR 305.6 shortcut, `abilities`
   for a printed one — never from the client's own idea of what a land does.
   The run in `ManaRun` re-checks each step against the *current*
   `LegalActions` before sending it, so a plan that has gone stale stops and
   hands the turn back rather than pushing an action that would bounce.
2. **It never spends what a player would want to decide.** Phyrexian mana is
   read as its colour and never as two life; `{X}` is refused
   outright; `{S}` is paid only by a source marked `snow` (CR 107.4h). Restricted mana (Cavern of Souls) is not counted in the generic
   matcher. A payment's plan first tries the unrestricted sources, then adds
   every restricted tap the engine names for that payment
   (`LegalActions::restricted_taps`) and counts the restricted mana floating
   it names (`restricted_floating`), through `baylee_ai::spend` (protocol 43,
   §"What restricted mana may pay for"); the engine's own payment check
   remains authoritative. That mana is earmarked for the payment
   (`manaplan::Earmarked`, `plan_earmarked`): it pays the cost's symbols and
   never a paid mana ability's cost on the way, so Study Hall's black is
   planned while Great Hall of the Biblioplex's mana floats for instants, and
   that mana never pays Study Hall's `{1}`.
3. **It under-counts rather than over-counts.** A source that makes two mana
   *of one chosen colour* is worth one mana here, because two units that must
   match are not two independent units, and pretending otherwise builds a plan
   the engine rejects halfway through — with the land already tapped. The cost
   of being wrong in this direction is one extra land.
4. **A card with more than one way to be cast is asked about *before* it is
   paid for.** This one is newest and is the subject of the next section: a
   planner that floats a cost has already chosen which cost, and choosing is
   not a planner's to do.

Knowing that ability 2 of a Command Tower makes mana takes the compiled card
registry, which `baylee-client-core` deliberately does not link, so that half
lives in `baylee-client-table/src/manasources.rs`. It refuses an ability that costs
mana to activate, because the plan would have to recurse.

The list an ability index points into is read where the engine reads it
(`manasources::printed_abilities`): the card the object's abilities are
printed on, else the **token definition** behind `PublicObject::token`. A
token has no card and so no `rules`, and until #210 nothing on the client read
a token's abilities: a Treasure was never a source, and seventeen of them left
a four-mana spell unreachable with the lands tapped. A Treasure now plans and
clicks like Lotus Petal — a mana ability, so one tap and a colour, never armed.
It makes any colour and costs the token, so the matcher reaches for it after
every clean source that fits. A free five-colour source (a Command Tower, a
land under Chromatic Lantern) used to tie with it and fell to object order,
because `priced` ranked only the modes of one permanent. It is a field on
`manaplan::Source` now, and the matcher reads it across permanents.

An ability that does something *besides* make mana it accepts, and **ranks**
— which is the same policy reached a different way. A tap with a price beyond
the tap sorts behind every clean tap the permanent has, and the surviving
entry carries `Source::priced` into the matcher, which puts it behind every
clean tap on the board. So the priced mode is reached only where nothing else
can pay: the case in which the player would have tapped it by hand anyway. A
price is two things written in two places and `manasources::priced` weighs
both — in the cost (Havenwood Battleground's sacrifice, a Vivid land's charge
counter, Spire of Industry's life) and in the effects (Adarkar Wastes deals
you a damage and charges nothing to tap). An effect counts as a rider only if
it is not mana: counting effects made a Karoo's second `AddMana` a price. Before that ranking existed the planner read amount
and colours alone and so *always* took the expensive mode on the 25 faces that
print both: it sacrificed Havenwood every time it tapped it.

The consequence is worth knowing before it surprises you at a table: **the
expensive mode of a permanent offering two is out of reach.** Havenwood is
never planned for `{G}{G}`, Vivid Crag is never planned for blue, and Adarkar
Wastes is never planned for white — one sentence with two causes. Reaching it
needs `manaplan::Source` to carry modes and the matching to pick one per
permanent; `the_expensive_mode_is_out_of_reach_and_that_is_the_bargain` is the
test that goes red the day it does. The trade is right because the two
failures are not symmetric: a shy planner costs a player some clicks, an
over-eager one strands a half-tapped board mid-cast with no way back.

What the accepting half buys is narrower than it sounds, and for the same
reason. A card with a clean tap beside a ridered one is planned as the clean
one and gains nothing. The whole yield is the eleven faces whose *only* mana
ability carries a rider, which were not sources at all — Ancient Tomb printing
`{T}: Add {C}{C}. This land deals 2 damage to you.` counted for nothing in
every plan, and a player tapped it by hand each time.

In the hand, this is a third state and it is drawn as one:
`BoardModel::from_view` takes an `Openings { playable, reachable, activatable }`
rather than one set, because they are different claims — gold is the engine
saying yes, indigo is this client offering to tap lands first. Clicking either
casts; the difference is what happens in between.

#### An offer has to be one the engine will accept

Indigo is a promise this client makes on the engine's behalf, and the promise
is expensive to break: taking it taps the lands **first**, and the engine then
refuses the cast with the turn's mana already spent and the card still in
hand. So every rule the engine will apply to that cast has to be applied here
first, and the two that were missing cost a turn each. The timing rule is
`baylee-client-core/src/timing.rs` — a sorcery was lit on an opponent's turn
and over an unresolved stack — and the target rule is
`baylee-client-table/src/targeting.rs`, because a spell with no legal target cannot
be cast at all (CR 601.2c) and Swords to Plowshares lit up with every creature
already exiled.

The two are written to **opposite defaults**, and that is deliberate rather
than untidy. `timing` errs towards offering, because the two effects it cannot
see are rare and a sorcery withheld for one of them is only a hand the player
taps themselves. `targeting` errs towards offering *too*, but it gets there
from the other side: it withholds **only when it can positively prove that no
legal target exists**, and offers whenever it cannot tell. Written as a
symmetric check — refuse whatever cannot be read — it would darken a card for
a reason the player cannot see, which is the fault this client has already
been reported for; written as a proof, the worst it can do is fail to catch a
case.

`castmodes::parts_payable` takes the genuinely opposite default and is the
useful contrast: anything it cannot answer from the view is refused, because a
refused *alternative* cost costs nothing at all — the card falls back to the
price printed on it. What decides the direction each time is the consequence
of being wrong, not a house style.

**Before either, the engine has already answered** (NEW-04, 3.11.2026). A card
is lit indigo only if `LegalActions::castable_once_paid` holds: it is in
`castable`, or in `payable`, which lists the cards every rule but the mana
lets this seat cast — its targets among them, with protection, hexproof and
every filter the view cannot read. That is not a guess the client may be
wrong about, so it is no exception to the defaults above: a card outside both
lists is a proof. It catches what `targeting` cannot see, which reads a
filter and not what else stops a target: Terror lit beside a White Knight
(protection from black, CR 702.16b) and Righteousness ("target blocking
creature") in a main phase. It is the same gate the house and the LLM seat
read (`baylee_ai::spell_can_be_cast_now`).

`targeting::matches` is a mirror of `baylee_engine::eval::matches_projected`
held to the stricter rule every mirror here is held to: the engine may answer
from the `GameState`, and what the **view** cannot answer returns `None` and
abandons the proof. Three details carry their own reasons. One unreadable
candidate abandons the whole count, because the claim is a negative and "none
of these matches" is only true if every one of them was looked at. A permanent
this seat may not look at abandons it too, since a face-down permanent is a
2/2 creature and a perfectly legal target (CR 708.2) while its view fields say
almost nothing. And `Filter::IsToken` reads `PublicObject::token` where the
engine reads `card.is_none()`: in a view that second test is also true of a
permanent nobody is entitled to see, which is a different fact wearing the
same shape.

An X the spell has not announced is no gap. The preflight asks what the
engine's own offer asks, whether *some* X would do
(`eval::matches_for_some_x`, mirrored by `AnnouncedX::Open`): a creature of
any mana value ends the proof for Disembowel, and a table of lands alone
proves Repeal targetless. `targeting::matches` itself stays strict, because
its other callers ask about costs, which announce no X. The kind of an
ability on the stack is read where a card or a token prints it
(`targeting::stack_ability`): the row names the registry entry, and an entry
is activated or triggered (CR 602.1, CR 603.1). A granted, synthetic or
copied-in ability and a Room's keep the kind open, and so does any filter on
the ability's *source*, whose last incarnation the view does not name.

The population is measured in `targeting`'s own test rather than written down
here, because three frozen numbers stood in this paragraph until a card batch
moved the pool under them inside a week. Two sentences differ by exactly one
condition and only the second is the feature: *this filter is readable* asks
whether every arm of `matches` can read the filter tree, while *this spell can
be proved targetable or not* asks that **and** that `legal_targets` has an arm
for the spec. Reanimate sat in the first set and outside the second for as
long as `CardInGraveyard` fell to the wildcard — `Filter::CREATURE` is
trivially readable and the spec had no arm at all — which is how "the
population is closed" survived being written down. Every target-requiring
spell ability is provable, never-targetless (a spec naming a player, or naming
something the spell already holds, refused by construction rather than by a
gap), or blind; a blind one is offered and never withheld, and the test puts a
floor under the population and pins the exact blind membership. A new blind
ability, a removed member or a duplicate must be reviewed. The known gaps
require turn history, team membership or the source of an ability on the stack,
absent from `PlayerView`; marked damage and the current combat cannot substitute for
that history. The engine remains authoritative when the preflight is unknown.
Before a gift is announced, a target for either branch of `Filter::ByGift`
keeps the spell available. After the choice, use the engine's target offer.

#### A card in a pile is reached for too (#242)

The hand was the first place `reachable` read, and the command zone the
second. The third is the seat's **own graveyard**, for a card it may flash
back: the engine offers such a card in `castable` only once its cost is
floating, exactly as it does a hand card, so Snapcaster Mage's Opt ended the
turn in the graveyard beside the untapped Island that could have paid for it.
The fourth is **exile**, for a card the engine offers to cast from there (an
Adventure's creature, a foretold card, a permission's card).

The price of a pile card is the engine's, never the card's own: for each way
it may be cast from where it lies, `LegalActions::cast_ways` names the way and
its whole price (11.11.2026), and the client taps for the cheapest its lands
pay (`mana_run::named_ways`). The two differ more often than not: Think Twice
is `{1}{U}` from the hand and `{2}{U}` from the graveyard, Malevolent Hermit
is `{1}{U}` in hand and `{2}{U}` disturbed from the graveyard as Benevolent
Geist, and a foretold Doomskar is `{1}{W}{W}` against its printed `{3}{W}{W}`.
Read off the card, the Geist was lit beside two Islands that do not pay it,
and the Doomskar was dark beside three Plains that do. Against an engine that
names no way, a graveyard card falls back to `PublicObject::flashback` (the
view's price for a flashback, an escape and a graveyard permission) and an
exiled one to its printed cost. `reachable` asks `mana_for` itself whether a
pile card is in reach, so a card lit is a card the click taps for. Timing and
targets are asked exactly as for a hand card;
`targeting::provably_targetless` takes the card's identity rather than a hand
object for that reason.

A pile card is lit wherever it is drawn, by one predicate,
`Duel::reach_of`: `Reach::Offered` when the engine will play, cast or activate
it with what is floating, `Reach::Taps` when this client would tap for it
first. On the felt that is the pile's top card and the cards a hover fans out
(`glow::ACTIVATABLE` and `glow::REACHABLE`); in the zone browser it is the
hand's halo on the row's picture, gold and indigo, in all three views. The
browser's rebuild gate holds the lit list itself rather than trusting `seq`,
because the sets it reads come from the interaction as well as the view.

Two consequences worth knowing. A commander standing in the command zone with
the lands to pay for it was reachable and drawn dark; it is lit now, by the
same line. And a tap on a lit pile top is the cast, not the pile: it arms the
run as a tap on a hand card does, where it used to fall through to opening the
graveyard. The pile is still opened from the tray button and `G`, and by a tap
on any top card nothing is offered for.

### Activated abilities can make their mana first

`LegalActions.abilities` still contains only actions payable now. The separate
`unpaid_abilities` hints carry a source, ability index and engine-calculated
mana cost after timing, targets, non-mana costs and activation locks have been
checked. The client uses the existing mana planner to offer only hints it can
fund. It reserves the ability's own source, which must survive untapped when
that source is part of the activation cost.

These permanents have the same indigo reach indication as a spell needing
land taps. Even a single costly ability opens its readable ability sheet when
armed. Confirmation replans against the current pool and sources, then runs
the taps and sends the exact activation only if the engine now offers it.
Manual taps between arming and confirmation therefore do not overpay. Target
and other cost choices remain ordinary player questions after the run ends.
Cancelling the armed action spends nothing. Pure mana abilities retain their
immediate interaction.

An activation that makes mana by asking which object pays for it stays on
the ability sheet. Use that activation to make the mana, then settle the
payment with what floats. Automatic mana plans and pips carry colour
choices only, so they leave that object choice to the player.

### Which way to cast it is asked before anything is tapped

`Engine::cast_options` counts a spell's ways against the mana that is
**already floating**, which is right and unavoidable: the engine has no
planner and cannot know which lands are about to be tapped. The planner does
have one — and it used to float *exactly the printed cost* and then send
`CastSpell`. By the time the engine counted there was one way left, so it
asked nothing, and the client had chosen for the player in silence.

The silence ran both ways. An alternative cost **dearer** than the printed one
could never be picked by clicking: Reveillark's evoke is `{5}{W}` against a
printed `{4}{W}`, so seven open mana cast it the cheap way with three lands
still untapped. And a **free** alternative was taken just as quietly in the
other direction — Solitude with an empty pool is already in
`LegalActions.castable`, for its evoke, so the click exiled a white card and
the printed `{3}{W}{W}` was unreachable for a player who would rather keep it.

So the question moved in front of the floating. `Duel::cast_menu` is the same
chooser the engine's own `Pending::ChooseCastMode` opens — it *is* a
`Prompt::CastMode`, drawn by `choices::options` like any other, with the same
rows, the same costs and the same `ChoiceButton` — built one step earlier, out
of `baylee-client-table/src/castmodes.rs`. A row **arms** rather than sends, the way
the ability sheet's rows do, because there is no undo and a spell on the stack
is the least undoable thing in the game. The answer is then remembered in
`Duel::cast_answer` and spent when the engine finally asks, which is several
round trips later: the taps, the cast, and only then the question.

When a card can be cast or suspended, the same sheet offers explicit Cast
and Suspend rows with their separate costs. Suspend uses the engine's paid
or unpaid special-action offer and checks it again on confirmation. A
suspend-only card arms directly.

Three things about it are load-bearing.

It is remembered as a **`CastModeKind`, never an index**. The engine numbers
its options by position in a list it rebuilds against the pool of the moment,
and the pool of the moment is exactly what the run in between has changed.

It is **not carried on the `ManaRun`**. `advance_mana_run` clears the run on
the frame it sends `CastSpell`, so the `ChooseCastMode` arrives to no run at
all — and the free-alternative case has no run in the first place. It lives on
`Duel` and is written off when the seat gets priority back with nothing armed
and no run going, which is the shape of "the spell is on the stack and the
engine had only one way to offer".

It **refuses what it cannot read**. A row offered here that the engine will
not offer is a row that lies, so a way is listed only when every part of its
cost can be evaluated from the view: the mana through `manaplan` as always, a
life payment against the seat's own total, and a pitch (`ExileFromHand` with a
colour filter — Force of Will's blue card, Solitude's white one) against the
hand, where the card being cast is never a candidate for its own pitch.
Anything else takes the way off the list. So does everything but `Normal` and
`Alternative`: a modal spell's modes need `casting::mode_has_a_legal_target`,
which takes the `GameState` this client does not have and must not
approximate, so Damn's overload is still cast the cheap way when the click
finds one. That is a hole in *this* list and not in the chooser: a modal spell
the engine asks about — Sheoldred's Edict, which is affordable at three
different modes — opens `Pending::ChooseCastMode` and is answered through the
same rows.

A face other than the front, cast from the hand (an Adventure, CR 716.3; the
other side of a modal double-faced card, CR 712.8b), is the one way the list
reads off the engine rather than the card: whether that face may be cast now
is a question about it alone (CR 601.3e), and `LegalActions::cast_ways` asks
it and names its whole price, and what restricted mana may pay for that face
(`Spend::cast`): an Ancient Ziggurat pays for the Borrower and never for
Petty Theft. Brazen Borrower beside two Islands was dark
until it was listed (11.11.2026): the creature's `{1}{U}{U}` is out of
reach, Petty Theft's `{1}{U}` is not. Alone in reach it is a chooser of one
row, as a kicker is, so the row says which spell the click casts.

A way alone in reach that only the lands' taps reach and that is not the
printed cost was lit and then refused: the click planned the printed cost
only and found nothing (report 01a263cb: Skewer the Critics beside two
Mountains after an opponent lost life, named by the engine at `{2}{R}` and
for spectacle at `{R}`). A price the turn lowers and nothing more (spectacle,
surge, prowl, freerunning: `castmodes::lowered_by_the_turn`) and a mode with
a price of its own (an overload-only Cyclonic Rift) are armed by the click
itself (`input::sole_way`), as their row would arm them: the way is
remembered in `cast_answer` and paid at its own price. Any other alternative
cost alone in reach (an evoke, which sacrifices the creature; a pitch) is a
chooser of one row, as a dash is, so the row says what the cast costs
besides mana. The hover shows the way too (`mana_for` falls back to the
first way in reach that is not the printed cost). A card the engine already
casts off the pool keeps its own path (`auto_pay_tests`).

Flash an effect grants by a filter (Sigarda's Aid's "Aura and Equipment
spells", CR 601.3b) rides on no field of the view, so where the card's own
timing is closed the list is the engine's: the ordinary row stands where
the engine offers the ordinary way (`timing::offered_ordinary`), and every
row stands only for a way `cast_ways` names (16.12.2026). Concealed Weapon
beside Sigarda's Aid in an opponent's upkeep offered its disguise, a
face-down creature spell without flash, beside the Equipment; it is now one
way and one click (`granted_flash_tests`). The refusal under a card says
"not now" only where the engine does not offer it either.

**A spell that chooses more than one mode is ticked, then cast** (report
01a27b3fc058, 15.12.2026). The engine offers "choose one or more", "choose
two" and spree (CR 700.2a, 702.172a) as one option per **set** of modes,
`CastModeKind::Modes(mask)`, each at that set's price. Drawn one row per
option, Farewell was fifteen rows that all said `{4}{W}{W}`, the sheet drew the
first nine, and the cursor stood on "Exile all artifacts" alone, which a
player who meant two modes cast. The sheet now draws one row per **mode** in
the card's own words with a box to tick, any other way to cast the card as an
ordinary row, and one row that casts what is ticked, with the price once: the
ticked set's, or before anything is ticked the cheapest set's, so the row
never changes width. `client-core::modepick` is the arithmetic and reads
nothing but the offer: the ticks are the option whose mask is exactly them; a
mode may be ticked only where some offered set holds it beside what is
already ticked, so "choose two" refuses a third tick, a mode whose targets
the board lacks cannot be ticked at all and is drawn dim, and a spree set the
mana does not reach cannot be built. Nothing is ticked at first unless the
offer is one set. `crate::modesheet` reads the question from either end — this
client's `CastMenu` and the engine's own `Prompt::CastMode` (a free cast, a
cast from a pile) — and the cast row answers through the door a row always
did: the set's kind is remembered in `cast_answer` and the cast is armed, or
the engine's option is picked. Ticks live on `Duel::mode_ticks` for one card
and start over when a chooser opens. The rows, their words and spree's
`+ {N}` are read off the face whose modal spell is cast (`modesheet::spell_face`:
the face the card shows if it prints one, else the first that does), not
always the front (review of 16.12.2026); a `Modes` option names no face, so
a card with such a spell on both faces cast by its back from exile would
still read the front. A spell's mode line in the log and its
stack row already named the modes' words; the report's own log did not (its
lookup had no `mode` and wrote "mode: Mode 1") and reads the compiled Oracle
now. `RepeatedModes` (a mode chosen more than once, CR 700.2d) is a count per
mode, not a tick, and stays one row per option.

One way is not a question, and the click then does exactly what it always did.
`fire_armed` had to learn one thing for this: a chosen way with taps left to
make goes to the run and **never** to the engine's standing offer, because
that offer is the wrong answer by construction — Solitude is `castable` the
whole time, for the way the player just declined.

While it stands it takes the prompt bar **whole**, answers included. Every
other row there reads `interaction.pending`, which is the ordinary priority
window the chooser was opened inside, so the bar drew "Choose how it is cast"
as its headline with a gilt "Pass priority" underneath — two primary buttons
on one sheet saying opposite things, and the one the keyboard would press was
not the one drawn as primary. The engine's own `ChooseCastMode` draws no
answer row either, a row there *being* the answer, so this is the same chooser
in the same clothes rather than a special case. `Esc` is the way back out.

The **rows** left the bar in AX step 6c and stand on the card's own parchment
now, beside the card in hand — §"A question about a card is a sheet" below,
where the two models and the three things that tell them apart are set out.
What stayed on the shelf is the sentence and the answers it takes away.

And a tap on **another card** puts it away, which is the change of mind that
already disarms. Only `activate_card` opens either menu, and it now closes the
other before it takes any branch — without that line a card with one way, a
land, or a permanent with abilities each left the previous card's question
standing over the new card's deed, and a row press then armed the card the
player had stopped looking at. The chosen way goes with it, and with an `Esc`
that disarms: `cast_answer` outlives the run that spends it by design, so
every gesture that *is* a player leaving a card has to say so, or the engine's
next `ChooseCastMode` about that card is answered by a decision that was
abandoned.

**A row says what the card says.** `Mode(i)` and `Alternative(i)` are the
whole of what the engine tells anyone about a mode or an alternative cost, so
the chooser drew "Mode 2" and "Alternative cost" — a player picking between
numbers on a card they may never have seen, while the ability sheet two
inches away had been drawing printed sentences since it existed. Both kinds
now read their sentence out of the generated line table (§"Which ability is on
the stack"), in the printing and language the player chose: Sheoldred's Edict
offers its three bullets, Solitude offers "Evoke—Exile a white card from your
hand". The same chooser asks a modal **trigger** — `Pending::ChooseCastMode`
is the one question for both — so Charming Prince and Aether Channeler read
theirs too, once the table stopped being silent about a trigger's modes.
Where it cannot, the number stays and is the right answer: Derevi prints one
sentence for two modes, and no row could draw words that tell them apart.
Reminder text is dropped — it is the card explaining itself, which is
worth a line on a card and is not what a button says — and the bullet a modal
card lists its modes under goes with it, the row already being one of several.
Four marks, and they are read off the catalog rather than guessed: `•` in
English, Portuguese and Chinese — which leaves no space after it — `*` in
German, French, Spanish and Italian, and `・` in Japanese. Only the drawing
is affected; the index is computed against Scryfall's English and every one
of those printings splits into the same number of lines.
The cost stays drawn beside the words even where the sentence prints it too,
because that is what the ability sheet does with "Cycling {B}" and the two
choosers are meant to be indistinguishable. A printing that does not pair,
or no text at all, reads the compiled English Oracle (`cardtext::sentence`).

**The normal way is its cost and no words** (#212). It said "Printed cost",
which is the client describing a button rather than the card saying
anything; the row now draws the face's mana cost as pips beside an empty
label, and a spell cast for nothing draws `{0}` rather than an empty row.
A sheet that also offers Suspend labels the normal row Cast. An
alternative cost whose card the view cannot name has no words either (it
said "Alternative cost"). A **mode printed inside a sentence** (Inspirit,
Tireless Provisioner) draws the card's own English words for it,
"a +1/+1 counter" (`lines::inline_mode_words`): English, because nothing can
say where inside a translated sentence the choice sits, and English is the
fallback everywhere card text cannot be paired. It drew "Modus 1" and
"Modus 2" until the owner reported it (#319). Only a mode that is neither
keeps its number, "Mode 2": one whose card the view cannot name, and the
effect-less mode that declines "choose up to one", which no card prints.
`choices::tests::every_mode_in_the_pool_is_a_row_in_the_card_s_words` walks
every modal ability in the pool and holds each row to words its card prints.

**A choice made while something resolves or enters says what it does.**
"Target creature gains your choice of flying or haste" (`Effect::ChooseOne`,
CR 608.2d) and "it becomes your choice of a 3/3 or a 2/2 with flying"
(`EnterModifier::ChooseShape`, CR 614.12) are asked with the same
`Pending::ChooseCastMode` as a mode, and no card prints a sentence per
option, so Emeria Shepherd's two ways back were "Mode 1" and "Mode 2".
`baylee_client_core::choicewords::option_words` writes each option from its
effects, through the locale files (`interface/choice-words.ftl`), for the
chooser and for the language-model seat's menu alike. The card's own words
are never the row: they are part of a longer sentence and lie without it,
as "first strike" did for Urborg, which takes first strike away. A row
begins with a large letter and the locale files hold what follows a comma in
small ones, so each phrase reads inside a row ("-1/-1, double strike").

The sides a card names itself (a Siege's two clans, "fame" and "fortune")
are told by name in the player's language (`choicewords/sides.rs`), and a
side the definition describes in an English sentence is told by what it does.
Declining a price says what follows ("Pay nothing: its controller draws a
card"), which is why a player would pay.

Which ability asks is in the note beside the question
(`docs/protocol.md` §"What a question is about"), which the host's message
carries to the table (`HostMessage::Choice`, `Interaction::note`,
`choices::Search::asks`) as the language-model seat reads it, so both are
told the same. Without a note it is read from the view: the ability on top of
the stack where the asking object is its source (CR 608.1), a grant's rules
face where another card gave the ability, and else the object's own face.
Where a card also prints modes of its own and nothing says which question is
asked, the row keeps its number: a wrong word is worse.

The engine drops an option that is impossible and numbers the rest anew, so
the words are matched against the numbers offered. Of two prices it offers
the one that can be paid without saying which, and the table mostly does: an
empty hand has nothing to discard, and lands alone are no nonland permanent.
Where neither is out of reach as far as the view shows, the row names both.
`choicewords::tests::every_option_of_the_pool_says_what_it_does` walks every
such choice in the pool, granted ones and those of earlier rules revisions
included, in every language, and fails for an option without words of its
own. A new effect inside a choice is an arm in `choicewords/words.rs`, a new
name for a side a line in `choicewords/sides.rs`.

**A prepared cast is the spell it casts** (#212). Emeritus of Woe offers a
copy of Demonic Tutor under the reserved `PREPARED_CAST`, which is no
ability on the card, and the row said "Cast the prepared spell". It now
draws the linked card (`AbilityDef::Prepared { card }`,
`abilities::prepared_of`) the way a card is drawn: its name over its whole
text, in the player's language where it has arrived and in English before
(`abilities::prepared_words` over `CardTexts::face`), with the spell's
printed mana cost in the cost column. The linked card is asked for with the
cards the view names (`cardtext::wanted`), since no view ever names it; the
link is printed on the permanent, so asking tells the gateway nothing new. A
permanent's printed row with neither sentence nor cost symbols has no label
either: it said "Ability 4".

Drawing a sentence where two words used to go is what found the slip's other
half. A row was a button with no width of its own, and Force of Will's
alternative cost is 143 characters in German: it came out as one unbroken line
**914 logical pixels** wide, hanging 147 px past each edge of the 620-wide
parchment it was drawn on. `max_width` binds a node's own box and not its
children's, so the sheet stayed 620 and the answer walked out of it. An answer
is now capped at `SLIP_INNER_W` — the slip's content box, edge to edge — with
a `min_width` of zero under it, and both are needed: without the floor a flex
item's automatic minimum size is its own content, so it refuses to shrink and
the cap only moves the overflow. The line inside wraps on its own once
something narrower than the sentence tells it where, `manaui::rich` being a
wrapping row of words and marks. Measured: 914 × 31 before, 574 × 49.5 after,
two lines on one sheet, and a press on the second line still answers.

`activatable` is the board's half of the same idea, and it is the engine's own
answer: every source named in `LegalActions.mana_abilities` or `.abilities`.
It reaches the shader as a fourth glow bit, and is drawn as a *moving* warm
light running round the border rather than as a steady sheath — the keyword
glows say what a card **is**, this one says what a player **could do**, and
two different kinds of claim must not read as the same light. It rides on
`CardLook` like everything else, so a Forest that becomes tappable becomes a
different material and stops being one the moment priority moves on.

`CardGroup::activatable` is true only when *every* permanent the card stands
for can act — all, not any. A card standing for three identical creatures that
lit up because one of them could be tapped would be inviting a click that is
refused.

Manual activation is the other half, and the half that did not exist at all:
`Interaction::activate` was written and nothing called it, so a Forest, a mana
dork and a planeswalker were equally inert under the pointer.
`baylee-client-table/src/abilities.rs` is the list — built only from `LegalActions`,
in a stable order, each entry labelled from the registry, because "Ability 2"
is a label a player has to guess at and "Tap for {G}", "+1" and
"{T}, Sacrifice this, Pay 1 life" are not — a printed ability with neither a
colour nor a loyalty cost is named by what it costs to activate, which is the
half of it a player is actually deciding about. One
option activates on the click that found it; several open the **sheet** below.
Either way the answer goes out by *position*: the list is rebuilt from the
current `LegalActions` when the row is pressed, so a sheet drawn a frame ago
cannot send an ability the engine has since withdrawn.

### A question about a card is a sheet

It was a row of buttons in the prompt bar, which sat at the far side of the
screen from the card it was about and could only say "Ability 2" about the
ones it had no words for. It is now a piece of parchment anchored beside the
card itself: **cost, sentence, key** across each row — the cost drawn as
pips on the left, the ability's own printed sentence in the player's language
in the middle, and a numbered keycap on the right. That is the order the row
is *used* in: what a player checks first, then what they are choosing between,
then what they press. Both ends hold a fixed width, which leaves the sentence
one straight left edge down the whole sheet.
`docs/keyboard-map.md` §"The ability sheet" is normative on the keys;
`baylee_client_core::abilitysheet` is the arithmetic and
`baylee-client-table/src/hud/sheet.rs` draws it.

#### One renderer, two models

The sheet draws **both** choosers a card can open: what a permanent can do,
and the ways a card in hand can be cast. AX §5 had put every indexed chooser
in the drawer and left the ability one beside the card, and the sentence §5
gave for that exception — *it belongs to the card, not to the question* — is
just as true of the other one. So the owner's answer of 14.09.2026 is that
they are the same piece of paper (AX step 6c), and the drawer keeps the
questions with **no card to stand beside**: a colour, a seat, a target, the
number stepper, the subtype filter, combat's two lines. A colour is the case
that fixes the line — it comes off a mana ability that is already resolving,
so there is nothing on the table to hang parchment beside.

`sheet::Opening` is the seam. Two readers — `ability_opening` and
`cast_opening` — produce one struct of precomputed `SheetRow`s (an answer
index, the printed blocks, the one fallback line, the cost) and everything
below them draws rows without knowing which model it got. That direction is
deliberate: the renderer used to take an `abilities::AbilityOption` and reach
back into the `Duel` for the card's text, which is a shape only one model can
satisfy.

What a `Source` decides is exactly three things, and each of them is a control
that would otherwise be wrong rather than a style choice.

**Which button a row wears.** An ability row arms and is then sent, and is an
`AbilityButton`. A cast row answers by index and is one row of an indexed
choice, which is what `hud::ChoiceButton` is everywhere else in this client —
so a row that moved onto this sheet kept its click path (`input::pick_choice`
already routed both cast sources), its keys and its `/state` shape, and a
reader asking for *abilities* rightly does not see it. It is not a field on
`AbilityButton`: nothing downstream wanted to tell them apart.

**Whether there is a pager.** `abilitysheet::paged` counts against
`Duel::ability_page`, which `turn_the_page` writes and `ability_menu_keys`
turns with `0`. A cast list has no counter of its own, so a pager there would
claim there is more to see and then refuse to show it. A spell that chooses
more than one mode was the card that reached ten: Farewell's four modes were
fifteen ways, and the six past the ninth were quietly never drawn (report
01a27b3fc058, 15.12.2026). Such a spell is drawn as its modes to tick now, which
is at most nine rows (§"Which way to cast it is asked before anything is
tapped"); a list of ten ways of any other kind is still where this asks for a
counter rather than losing the tenth row. `RepeatedModes` (a mode chosen more
than once) is one row per option still, and is the one shape that can.

**Whether the head carries its cross.** Every door out of this sheet — the
cross, `Esc`, a press outside it, the row itself — works by clearing the menu
that opened it. A `Prompt::CastMode` the **engine** asked is a question the
table is waiting on and nothing on the paper can withdraw it, so the cross is
refused there. The name and the hairline stay: those say whose list this is,
which is as true of a question that must be answered as of one that can be put
down.

Two things about that last route are easy to get backwards, and both were
found by building it. `cast_opening` reads the engine's `Prompt::CastMode`
**as well as** `Duel::cast_menu` — the drawer dropped both, so a sheet that
read only this client's own would draw the engine's question *nowhere*. And
the head's name needs two lookups: `PlayerView::object` is the one zone-blind
spot in the view and does not look in the **hand**, which is the whole case a
cast chooser is about, so it falls back to `face::face_name`, which searches
the hand first. Without it the rows stood under a blank line.

**A permanent that makes mana gets a header of pips**, one per colour it can
pour, centred above the written rows and carrying no digit —
`abilities::Split` is where a sheet's pips end and its numbered rows begin,
and the digits count only the rows, so `1` is always the first sentence and
never the first disc. Where there are no rows left the header *is* the sheet,
which is the mana bubble a Plains or a Tundra opens.

Which taps the header stands for is the whole of the judgement, and it is
`manaplan::pours`: **a permanent taps once**, so the pips are a colour-wise
union over its taps rather than a list of abilities, and a colour offered
twice is one pip. It goes to a tap that costs the tap and nothing more, since
a disc shows no price: Mana Confluence under a Chromatic Lantern pours through
the grant, and Havenwood Battleground's `{G}` never sacrifices it. Then to the
tap a player can foresee — an `Offer` carries whether what one press pours is
a number at all, and a pip promises one mana of the colour pressed — and then
to the tap that will not stop to ask. Harabaz
Druid under a Great Divide Guide is the card that settled it: the grant makes
one mana of any colour and the Druid's own ability makes X, where X is a count
of the battlefield nothing this side of the engine reads.

And **a tap the header does not stand for keeps its sentence**. That is the
partition in `abilities::pour_out`: a mana row goes where the pips say all it
does (`manaplan::stands_for`), each of its colours in the same amount for the
same tap and nothing else. A land under three Great Divide Guides is one
bubble, asked with one click. What stays written is a real difference: no
offer at all (Jasmine Dragon Tea Shop's any-colour tap is restricted to
Allies, a painland's deals damage; a pip can say neither), another amount
(the Druid above), or a price or a rider the pips do not have (`Offer::plain`:
the Confluence's life, Gemstone Mine's counter, Path of Ancestry's scry), which
its row names. The automatic payment takes the free tap of such a permanent
too (`manasources::sources`). A pip that pours more than one mana says so, `2×` before
its disc.

**Equal granted abilities are one row** (the owner, 22.12.2026: *several Great
Divide Guides list the same ability once per copy*). `abilities::grants::same`
compares what the abilities do and never their words: mana by colours and
amount, everything else by the granting modifier the card writes, by value.
Not equal is what reads its own grantor ("Sacrifice Deconstruction Hammer"),
and what cannot be compared: an ability inherited from another card, and a
hidden grantor's unless it is plain mana, whose colours and amount the view
states whoever grants it. The row sends the first of the equal ones; none is safer than
another, since an ability on the stack no longer needs its source (CR 113.7a)
and a mana ability never waits there. Where the grantor of what is lit, armed
or being tapped leaves while an equal grant stays, it moves to that one
(`Duel::follow_moved_grants`).

**A written mana row that is a number nobody here can count is a step, not a
send.** Pressing the Druid's row would otherwise tap the card and hand the
colour to the engine's own chooser; what it does instead is step *into* that
tap — `Duel::ability_tap`, read through `asking_tap`, so a value that outlives
its sheet is inert — and `abilities::options_for` then answers with that one
tap's pips and nothing else. The sheet is a bubble, the card is untapped, and
the press that answers is what taps it, which is the bargain every bubble has
always struck. `Esc` is one step back to the sheet.

Such a bubble carries a **prefix**, and by one rule rather than a special
case: *a bubble whose pips all stand for one tap whose pour is not a number
says how many as well as which colour.* `abilities::bubble_prefix` is the
rule, and it covers the Druid alone — whose bubble opens straight off a click,
and which is the same question — as well as the Druid under a Guide. It is
`X×` and not the number: counting the Allies means evaluating a `Filter`
against a `PlayerView`, and no such evaluator exists this side of the wire,
while a wrong count drawn as a fact would be worse than the letter the card
itself prints.

The sheet is answerable without a pointer, which the old chooser was not: it
opened, took the keyboard hostage and let go of it only for `Esc`, while
confirm reached `Interaction::confirm` — which during priority means *pass* —
and the cursor keys walked the table behind it. It owns the keyboard while it
stands, the row the keyboard is on is drawn as the chosen one so the two ways
of answering are visibly the same sheet, and the cursor is **two-dimensional**
because this sheet is the only one with two directions on it: `W`/`S` walk the
whole column, `A`/`D` are the pip strip and arrive on it from a written row in
one press.

**It is anchored to the card, and a card stands in two different kinds of
place.** A permanent is a pose in the 3D scene and has to be *projected*
(`table::card_box` through a `Lens`); a card in the player's own hand is
`bevy_ui`, and the layout has already put its node somewhere — in physical
pixels, which `ComputedNode::inverse_scale_factor` is the way back from. Both
ends of `place_ability_sheet` reduce to the same pair, a centre and a box in
logical pixels, and `corner_for` takes it from there, so there is one rule
about where a sheet goes rather than two. The camera is asked for *inside* the
table's half: a sheet standing beside a card in the hand has no business
waiting for a rig that has not settled.

The hand half was a defect before it was groundwork.
`abilities::options_for` reads `LegalActions::abilities`, which names a source
and an index and says **nothing about the zone** — so a card in hand offering
two activated abilities could always open this sheet, and the placer looked for
it among the table's cards, found nothing, and hid it. What the player saw was
a sheet that never appeared. The query is `HandRowCard` and not the wider
`HandCardVisual`, which the stack panel puts on every row: a spell on the stack
is not a card in the hand.

**Anything that grows out of the hand is a sibling in the HUD root, never a
child of it.** `spawn_hand_zone` stands on `Overflow::clip()`, and a child
whose bottom edge sits a pixel under the parent's *top* edge and grows upward
is clipped to exactly that pixel — nothing about it looks misconfigured, the
panel is simply *gone*. That measurement is what moved the drawer out of the
zone in AX step 6a, and the chooser that stands beside a hand card is the same
trap a second time.

### The pool, and the land that always tapped for the wrong thing

Rule 2 above — the *generic* matcher refuses restricted mana — is correct
and was, for one card, the entire user-visible bug. Jasmine Dragon Tea Shop
prints *two* mana abilities: `{T}: Add {C}`, and `{T}: Add one mana of any
color` spendable only on Allies. `manasources` used to reduce a permanent to
the one tap it could read, so the land resolved to `{C}` — every time,
whatever the player wanted, and the Ally spell the land is in the deck *for*
stayed unlit.

Three things were wrong and only one of them was the planner:

- The restricted ability **was** in the chooser and was labelled `{T}`, which
  is its activation cost and says nothing about what it makes. Beside a "Tap
  for C" that is two offers a player cannot tell apart.
  `baylee_cards_dsl::mana_made` is `simple_mana` without the restriction
  filter, and that filter is the whole difference between the two questions: a
  *planner* must refuse restricted mana, a *label* must not. Both readings
  stay in `manaread.rs`, because two copies of the rule would be two answers.
- The mana pool was **drawn nowhere**. It is the one zone with no card in it,
  which is why it had no place on screen — and with no place on screen there
  was no evidence a tap had done anything at all. It is now a bar at the
  prompt bar's height on the opposite side, one pip and a numeral per kind,
  visible whenever the seat has something to answer so it is a place a player
  learns rather than a badge that comes and goes.
- `ManaPoolView.restricted` was **one uncoloured total**, so even once drawn,
  naming white off a Cavern of Souls produced a number with no colour on it.
  `VIEW_VERSION` 14 makes it `[u16; 6]`, indexed as `ManaColor::index` indexes
  — the engine's `RestrictedMana` carried the colour all along. *What* the
  restriction permits stays an engine question, answered at the payment; which
  colour is under it is a fact the player chose a moment ago and is owed back.
  It is drawn as a rim round the pip rather than as a different symbol,
  because the mana *is* white and simply cannot pay for everything white pays
  for.

The count is always a numeral beside the pip, never a row of repeated pips:
colour alone must not carry meaning, and five discs is a number the player has
to stop and count. `baylee-client-core/src/manapool.rs` decides the row and is
tested without a renderer, like everything else in that crate.

The generic matcher still refuses restricted mana: what it may pay for is a
rules question about one payment. A payment's plan tries the ordinary sources
first and then every restricted tap the engine names for that payment, as
many as the price needs, with the restricted mana floating the engine says it
may spend counted as mana (`baylee_ai::spend`, protocol 43). It used to add
one restricted tap, judged off the view, and count nothing that floated: two
Ancient Ziggurats never lit Grizzly Bears, and a Cavern of Souls' green
tapped by hand left the Elf it was tapped for dark. The engine still makes the
final payment check.

A restricted tap counts what a triggered mana ability adds to it, as an
unrestricted one does (`baylee_ai::apply_triggered_mana_bonus`): the
permanent is tapped once, one way, and `spend::beside` keeps whichever of
its two modes makes more. Under Kinnan, Bonder Prodigy, Delighted
Halfling's `{C}` read as two mana and its legendary mana as one, so the
`{C}{C}` stood in for the Halfling, and Koma, Cosmos Serpent stayed dark
beside a pool, the Halfling and Dryad Arbor that paid it (report
01a23c32, 08.12.2026). The client, the seat's reach and its payment window
read it so; the house reads its restricted taps as it was frozen.

`BoardMana::colors` is a choice for an ordinary ability, but repeated entries in
a host-projected fixed mixture are one bundle produced together, not independent
color choices. Ice Cauldron uses this to offer its exact last noted mana. Its
`BoardMana::restricted_to` names an object identity, not a card name: the client
plans that mana only for the projected spell with that identity, never for a
same-named spell or an activated ability. The optional field is omitted when
there is no object restriction, so older payloads retain their previous shape.

## Ordering triggers

`docs/protocol.md` §"The order of triggers" is the contract. Until its own sheet
stands, the question is an arrangement like any other: the browser locks to the
Stack tab and draws `PlayerView::trigger_order` as its rows, named by source and
what each is about (`Browser::rows`), one pile, the first row resolving first.
Public token-ability identities take precedence over printed-card art, just as
on the stack, including when the source no longer exists. Run items therefore
use their shared icon, rarity frame and item detail hover in this dialog.
The log shows up to four distinct public run-item portraits per sentence, with
the same details, while preserving all names in the text. Equipment names do not
open fabricated card previews. The virtual log still measures mounted row height.
Opening an item's ordinary ability chooser keeps its visible portrait as the
shared `AbilityAnchor`; a single offered ability remains keyboard-operable and
uses the normal arm/confirm/current-legality path before spending anything.

## The Tower item overlay, and its levels

Every run item's detail hover is one overlay (`towerui::detail`), wherever the
item is shown: the shop, the bag, the completed run, the table's equipment
drawer, the stack, the trigger order and the log. Its head is the portrait, the
name and the rarity in the interface's language (`words::rarity`, the deck
builder's Rarity phrases), then the per-turn pill where there is a cap; under a
hairline its effect lines. It is placed only by the measured path
(`shellkit::tooltip::place_detail_tooltips`): hidden until its real size is
known, never at a guessed box.

A relic has four levels, its rarity tiers. Its overlay ends in one quiet line,
the Shift key and "Compare levels" ("Stufen vergleichen"), in muted ink; a
potion, the mythic ingredient and a card offer have no levels and wear none.
While Shift is held (`towerui::ladder::compare_levels`) the overlay widens to
two columns and shows the item's level ladder under its description, past a
hairline: the four levels two by two (1 2 / 3 4), each headed by its rarity's
pip and "Level N · rarity". The item's own level heads in the kit's accent with
a "current" tag, and levels below it are drawn quieter. Level 1 says all its
lines; every later level says what it changes and what it adds against the
level before: a number that changed is bold in the accent (a changed cost's pip
is underlined in it), a line the level before lacks stands behind a `+` in the
accent, and the lines it keeps word for word are folded into one quiet "and N
lines as before". The hint is put away while the key it names is held, and
releasing Shift returns the overlay to rest.

What changed is read from the levels' own sentences
(`baylee_client_core::echoes::ladder::step`), never from a second copy of the
balance numbers: lines pair by equal text, then by equal text with every digit
run and `{…}` cost masked, then by the most alike leftover (so a plural or a
once-per-turn tail dropped at the top level is a change, not a new line); the
newer line's tokens outside the longest common run are the change. A test walks
all 178 families in both languages and holds that every level changes or adds
something and drops no line, since the ladder would not show a dropped one.

The ladder is built the first time Shift is held over its overlay and then only
shown or hidden. Either way the overlay changes size, so it is set hidden in
that frame and the measured path places it again from the new geometry before
it is drawn: no frame at the old anchor, none off screen. At rest, and while
Shift stays held, the system writes nothing (`towerui::tests`). There is no
animation, as the overlay has none, so reduced motion changes nothing here.
Every item's open overlay fits a 1280 × 720 window at the default text step
(a test measures all 178 in German); at larger text steps or smaller windows
the tallest can run past the window's foot. While a ladder stands it claims
Shift (`flip::ShiftClaimed`), so a card preview open at the same time does not
also turn over; a run item's own hover opens no card preview.

## A choice you answer by picking, not by clicking the table

Four of the engine's seventeen pending choices name something that is not on
the table: a colour, a seat, one of several ways to cast a spell, and a
creature type. The prompt bar drew the headline for all four and nothing else
— no button, no hint — and `Interaction::choose_index`, which is how all four
are answered, was never called by anything in the client. A tapped Underground
Sea therefore printed **Choose a colour** and the game stopped there. For
good — in any deck with a dual land, the first time one was tapped for its
mana.

`crates/baylee-client-table/src/choices.rs` is the list, and it is a sibling of
`abilities.rs` for the same reason: the *label* needs mana symbols and seat
names, which `baylee-client-core` does not carry. It reads `Prompt`, never
`Pending` — the prompt already carries every option the engine offered, in the
engine's order, and **that order is the answer**, so nothing there may sort. A
colour is drawn as its mana pip and no word beside it, because a `{U}` disc
says "blue" in every language there is.

Picking sends. There is no second "OK" for these, because there is nothing to
combine — one colour, one seat, one way to cast — and the list is rebuilt from
the *current* prompt when the button is pressed, so a bar drawn a frame ago
answers nothing rather than the wrong thing. That is the same rule the ability
chooser follows, and for the same reason.

A creature type is the same list with a filter in front of it, because the
engine offers all three hundred and fifty and three hundred and fifty buttons
is not a chooser. A box takes what is typed, twelve matching rows are drawn,
the cursor walks them and Confirm takes the highlighted one. Cavern of Souls
is why this is not a nicety: it asks its question **as it enters**, so the
lock it caused was a land drop rather than a deliberate tap, and the card is
`Coverage::Implemented`, so the deckbuilder offers it.

A card name (Pithing Needle) is the same box over a longer list, and one the
engine does not send: `Prompt::ChooseCardName` carries no options, because any
card's name may be chosen and the pool is the list. `choices::card_name_at`
is every face of this build's pool in one fixed order, alphabetized, and a row
is its place there; typing narrows it to names that begin with what was typed
and then names with a later word that does ("needle" finds Pithing Needle), in
the pool's English. Every press goes through `choices::pick`, which tells the
model the card and face the row stands for (`Interaction::choose_card_name`)
where an indexed choice is told a position, and `choices::picked` is the row
the highlight stands on. The permanent then carries a label with the name
(`hud::chosen_type`, `Phrase::ChosenName`), as a named creature type does.

Typing chooses the first row it leaves without sending it, and a press on a
row or `Enter` names the card. A line under the box says which: "Type a name,
then click it or press Enter." until a row is chosen, then "“Forest” is
chosen: press Enter, or click it, to name it." (`choices::naming_hint`,
`Phrase::NameChosenHint`; QA 06.12.2026, #16, where a highlighted name stood
with nothing saying how it is sent).

A Room's locked doors are the same kind of label: "Locked: Forgotten Cellar"
(`Phrase::LockedDoors`, the halves by their English names as a named card
is), gone once every door is open. Unlocking one is a row on the permanent's
ability sheet, as turning a permanent face up is: "Unlock Forgotten Cellar"
(`Phrase::UnlockDoor`) at that half's mana cost (`abilities::unlock_label`,
`offered_cost`), never a mana ability and never a printed index.

The number stepper answers two questions, and the headline tells them apart.
`Prompt::ChooseNumber` carries the engine's `reason`: an X reads "Choose a
number (0–50)", and a replicate cost reads "Replicate {U}: pay it how many
times? (0–2)" (`Phrase::ReplicateHowOften`), because over a Lose Focus
"choose a number" did not say what the number bought. A multikicker reads the
same (`Phrase::MultikickerHowOften`), and its top is capped at what the seat's
own mana pays as an X's is (`Duel::cap_x`, `manaplan::greatest_repeat`): the
engine leaves it open, up to its ceiling of 50, while a land is untapped.

The damage sheet names the source and current recipient, the share's position,
and how much damage is still available. Minimum, lethal and all set the
displayed number within the bounds of the question. Confirm sends the selected
number. When trample still applies, the sheet identifies the player,
planeswalker or battle it attacks. On the final blocker it previews the exact
overflow for the chosen amount. "Assign the rest automatically" takes lethal
from the question when supplied and respects its bounds (`CombatAuto`,
`docs/protocol.md` §"What a number counts").

A resolved spell two "instead"s want asks where it goes (`docs/protocol.md`,
"Where a resolved spell goes"): "Where does the spell go?" over one row per
ending, each saying what it does ("Back to your hand (buyback)", "Exile it, cast
it free next upkeep (rebound)"; `Phrase::SpellEnding*`). It is a
`Prompt::CastMode`, drawn on the decision sheet like the other resolution
choices and not beside a card (`hud::sheet::casts_beside_card`), because no card
in hand or on the table is being cast.

Buyback is the sheet's yes-or-no, with the whole price in the question:
"Buyback: {3}? The spell comes back to your hand as it resolves.", or "pay 3
life, discard a card at random" where the card asks that
(`headline::buyback_price`, from `YesNoPrompt::Buyback`'s `parts`). A yes the
pool does not cover opens the payment window, as a kicker's does. What a spell
was cast with stands under it on the stack, a line each, for every seat
(`StackItem::announced_costs`): "Kicked 3 times", "Buyback paid: returns to
hand as it resolves".

The filter forces one thing that is easy to get wrong and silent when you do:
**a row's position stops being its answer.** Twelve rows out of three hundred
and fifty are on screen, so `ChoiceOption` carries the engine's own `index`,
the button is keyed on that, and both the overlay and the click handler get
their rows from the same `choices::options` call. A chooser that sent the
position would name the wrong creature type — only for players who typed, and
without ever erroring.

What is typed lives on `Duel`, not on the `Interaction`. The interaction is
rebuilt from scratch on every `HostMessage::Choice` (`lib.rs`), and a re-sent
snapshot — a print table earned, a seat reattaching — would empty the box under
the player's fingers. It is cleared when an action is sent and when a choice
arrives that is not asking for a type.

The keyboard is swallowed whole while the box is up, and that is not caution:
letters *are* chords. `W` walks the cursor and `E` activates a card, so a
player spelling "Elemental" would otherwise play half their turn. Only the
keys that mean something to a list survive. The gate also sits **before** the
`Fired::quiet()` early return, because a letter typed into a filter is usually
bound to no action at all — `Fired` is empty for exactly the keys the box cares
about most.

The half of this that has nothing to do with buttons: a choice answered by
**clicking** has to say so. "Discard 1 card(s)" stood alone at every cleanup —
no button, because nothing is submittable until a card is picked, and no hint,
because none existed. A player who did not already know to click their hand
had no way to find out. That sentence is twice history: the bracket in it is
gone as well, and §"The interface's own words" says why a counted sentence is
written twice instead. There is a line under the headline now, and the cards
the choice would accept glow, from `Interaction::is_selectable` rather than
from the board model: `selectable()` is empty for a discard *by design* (the
engine does not enumerate a seat's own hand, which is already private), so the
per-card question is the only one with an answer.

The reason this survived a green test suite is worth writing down.
`tests/duel_flow.rs` plays whole games through the client's own path and it
answered a colour with `PlayerAction::ChooseColor(options[0])` — built by
hand, in the test. So the suite proved that the *engine* accepts an answer,
never that anybody could give one. Those arms go through
`choices::options` → `choose_index` → `confirm` now, and
`a_dual_land_can_be_tapped_and_the_colour_answered` seats an Underground Sea,
taps it, and answers the question the way a click does.

What the tests do not cover is the row on screen, and no live game reached it
either: `manaplan` pays a dual's pip without ever asking, so the only route to
that question is tapping the land by hand. The row is `abilities.rs`'s chooser
node for node on the same prompt bar, and the test walks the identical path up
to the spawn — which is the claim, and all of it.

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

## Every seat's bar

A seat used to be described twice from the top of the window: a tab in a strip
saying who it is, how much life it has and what is in its zones, and a rail
under that strip saying where the turn had got to. Between them they took 110
logical pixels off every window in every game to describe seats that were
already drawn on the table, each on its own mat. Both are gone. What they said
is written on the seat's own ground.

**The mat grew a shelf to write it on.** `tabletop::MAT_LEDGE` is a fourth
band along one long edge of the mat, 0.95 table units, *added* to
`layout::POD_DEPTH` rather than taken out of it — three lanes stay exactly a
card tall each, because a lane is where a card stands and the ledge is
furniture. Two compile-time assertions fence it: wider than four rims (or the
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

That is the owner's decision and it is the mirror of what the table did
before. Which edge used to be *two* questions with `is_local` as the seam.
Every other seat's was the viewer's: `ledge_is_outer` fell through to
`facing.cos() < -SIDE_SEAT_TILT`, whose whole content is that a bar is drawn
above the board it describes *on the one screen there is* — so a seat across
the table took its outer edge, behind its land row. The local seat's was
pinned to its near edge, the bottom of the screen, on the argument that what
a player reads about themselves belongs between their board and their hand.
What the two have in common is where they put an opponent: beyond their far
rim, at the very top of the window, as far from their own creatures as the
mat allows. The seat it describes has to read it upside-down and across a
whole board; the viewer reads it nowhere near what it is about.

Before those two it *was* the centre-facing edge for every seat, and it was
given up because two bars ended up back-to-back across the middle of the
table with an opponent's sitting under their creatures. Both halves of that
have since stopped being true, and neither by accident. The ink is no longer
in the gap between the mats — it is on the ledge strip inside each seat's own
rim, which `lane_center` keeps clear of cards — and the gap it vacated is the
firewheel's, which is the one thing at this table that wants the middle.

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

**Three panels on one band, and one scale for all three.** `hud::seatbar`'s
`attached` module writes identity at the end of the band that projects
leftmost, public counts at the other, and the twelve phase steps between
them; `pose_on` is the whole of the arithmetic and takes nothing but the
projected `ledge_corners` and which panel is being asked about. The scale is
chosen once from the band and handed to all three, because each panel is
placed by its own call and a panel that sized itself would grow into its
neighbours at exactly the width where it matters — the middle one is the only
one that can meet another, and it can meet two.

The steps are **horizontal** and in the middle of that band. They used to be
a vertical column of twelve beside the command-zone rim, which is the one
place on the mat nothing else wants; the owner asked for them at the top and
in the middle, and the middle of the *table* is not available — a track laid
across the gap between two mats would be drawn over the firewheel. The middle
of a seat's own band is, and it puts the phase a seat is in on the same line
as its name and its life.

Both bounds are measured against the band as a **trapezoid** and not as the
rectangle its mean makes it look like: one end of a mat is further from the
camera than the other, and `every_panel_stays_on_its_own_seats_band` projects
each table for real and asks how far past its own band each panel corner is,
on the side it is on. It is tight rather than a formality — the closest any
corner comes is 13.3 px at a duel, 4.9 at three seats, 3.6 at six and 2.4 at
eight, all of them the inset the end panels are placed with, shrunk with the
scale.

**The bar cannot ask the camera where the shelf is.** `bevy_ui` orders
`UiSystems::Layout` `.before(TransformSystems::Propagate)`, so a system that
reads a camera's propagated `GlobalTransform` in `PostUpdate` and writes a
`Node` position is writing one the layout has already read past — a bar a
frame behind the camera, forever. `table::Lens` is the answer: it builds
`clip_from_world` from the same `CameraRig::eye` the camera itself is set
from, and `hud::measure_shelves` projects each mat's four `ledge_corners`
through it. `the_lens_and_the_written_out_projection_agree` checks it against
the hand-derived closed form already in `camera_tests`, under half a pixel at
every ledge corner of a four-seat table.

**A shelf is measured along its own axis, not by its bounding box.** A side
seat at a four-player table is turned ninety degrees to the camera, so the box
round its ledge reported 60 pixels of usable length where the ledge itself has
430. `hud::Shelf::of` takes the four corners and reads `along`, `depth` and
`tilt` off them, and the bar is rotated to match with
`UiTransform::from_rotation`. Rotation carries picking: Bevy 0.19's UI backend
tests the cursor with `UiGlobalTransform::inverse().transform_point2`.

**Four densities, and the fourth is not decoration.** The same shelf projects
1141 pixels at a duel and 151 on an eight-player ring.
`seatbar::Density::for_length` takes the densest form that fits — Full (924),
Compact (788), Pip (348), Mark (143) — where "fits" allows a quarter of
overhang for everything below Full, because a bar may hang a little past a mat
it belongs to but must not be wider than the seat beside it. Three densities
would have put a 348-pixel bar on a 310-pixel shelf at five seats. `Mark` is a
caret, the seat's colour and twelve 8×10 pips: where the game is, and whose
seat, and nothing else. What a density drops, the seat sheet carries on hover.
Two invariants hold the set together and are tested: a thinner form never
carries a cell a denser one drops (four sizes of one bar, not four designs),
and no form ever drops the caret, the colour or the steps.

**A fifth form, chosen on the other measurement.** `Density::Split` writes the
bar on two rows — the twelve steps alone along the mat's top edge, spread
across its whole width, and the seat's identity beneath them — which is what
the owner asked the phase line to be. It is not a rung of that ladder and
could not be: it asks for a *shorter* shelf than the full bar (585 against
948, because stacked rows are as long as the longer of them) and a *deeper*
one than any single-row form (34 of ink against 28). So `Density::for_shelf`
takes both numbers, and `Shelf::depth` — which the ladder never consulted and
`camera_tests` only asserted about — is finally what decides something.
Three consequences worth knowing. Its tiles **grow**: they have the row to
themselves, so `Density::tile_width_on` widens them to `tile_width_max` and
`SpaceBetween` puts the slack past that into the phase gaps, which is the only
ink on any bar that is not a fixed number of pixels — and it is allowed because
they grow *together*, so nothing on the row moves relative to anything else.
Its box is therefore measured from the **shelf** rather than from the form
(`Shelf::box_size`), and `SeatBar::placed` carries that width so a camera
dollying straight in — which changes a ledge's length without moving its
middle — does not leave the bar at the width it was born with. And the box's
*top* is the shelf's outer edge at every seat: `ledge_corners` winds the
rectangle from that edge inwards, and `Shelf::of`'s half-turn fold flips
exactly the seats that needed flipping, so the steps are the row furthest
from the board at a near seat, a far seat and a side seat alike.
It reaches a duel and stops there, and what stops it is **length**.
`a_duel_is_written_on_two_rows` is the test, and it reports both shelves
rather than the first, because the number that decides the mat's shelf is
the *shallower* of the two. Those two are about a tenth apart (55.0 against 61.1
at 1728), so there is a band of window sizes — roughly 1280 to 1366 at this
aspect — where a duel writes its local bar on two rows and its opponent's on
one. It was 1150 to 1250 until the identity row grew from 14 px to 18 and took
the form's ink from 34 to 40: fourteen made that row a *caption*, cutting the
name and the life total to 12 pt to keep their descenders inside, so the half
of the bar that says **who** was drawn smaller than the half that says *when*,
with no gap between them. Eleven more pixels of row cost four hundred pixels
of window, and `camera_tests::DUEL_BARS` carries the measurement either side
of it. That band is the per-seat answer the ladder already gives a four-seat
table,
where a side seat and the seat across get different forms; a duel showing two
is the same rule and not an exception to it.

Three seats and up have shelves that are deep enough and far too short: at
1728 they project 372×46, 337×44 and 337×44 against the 585 px the two-row
bar is wide, so the length ladder takes over untouched. Both halves of that
sentence used to read the other way — the depth was the thing that ran out —
and that was the shelf being measured a printed border short of the one the
mat draws. See "Where a bar is measured from", below.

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
stacking context. The zone browser is what found it: the local seat's phase
tiles were being drawn straight through an opaque dialog.

**Both rows of standing orders are seen at once in the settings screen**, and
that is where they belong. A seat bar carries the twelve steps of a turn but
only the row that turn belongs to — an order about opponents' turns is
invisible on your own bar until an opponent is taking one — and a player
arranging stops wants the whole arrangement in front of them. `PhaseOrders` is
keyed by `RailSide` and not by seat, so one tile on one seat's bar sets an
order every other seat's bar then draws.

### Who is answering for a chair

A seat is one of three things, and until 19.09.2026 no table could tell them
apart: a player answering for themselves, the house playing that chair by
arrangement, and a player's chair the house is **holding** because nobody is on
the other end of it. `SeatIdentity` keeps `is_ai` and `away` as two fields for
a reason worth restating — a chair held for thirty seconds must not rename
itself to the house, or it would still be saying so after the player came back
— and its own rule is that the two are never both set.

`board::SeatRole` is those three as one enum, which is the collapse and not a
convenience: a pair of bools on a `SeatPod` is a shape with a fourth state
nothing can produce and every reader has to decide what to do about.
`SeatRole::of` asks them as an ordered pair rather than matching on both, so a
roster that broke its own rule gives one of the three answers — `Away`, which
is the more urgent and the only one that can stop being true. It comes off the
**roster** and not the view, because a held chair still has its player's life,
their hand and their name, and it lives on the pod because three surfaces ask
it: the bar, the mat's rim, and the seat sheet after them.

**The role is said as a mark in the name cell, and that is arithmetic rather
than taste.** `docs/proposals/game-log-design.md` §"The seat that stepped away" asked for
a `MUTED` role line under the name, written for a strip of seat tabs that no
longer exists. The identity plaque that replaced it is `HEADER_H` = 60 logical
pixels and its two rows already spend 56 of them, and the plaque's size is what
`Panel::Identity` is fitted to the mat's band with — so a third row is a taller
plaque is a band fit that two tests hold. A mark costs nothing instead: the
name cell is a `cell_node`, a fixed width that does not shrink, so everything
inside it spends the name's room and never the bar's. That is the caret rule
one level down.

The two states are drawn as two different things, because they are different
in kind. A chair the house plays is **named** the house, in the player's own
language — off the flag and never by matching the string, which is safe for a
plain reason: neither `LocalHost` nor the gateway has any other name for such
a chair, both write the literal `"House AI"`, so there is no host-chosen name
to hide and only an English word a German player was being shown. A chair that
is merely held keeps its player's name and wears a **clock**, which says "for
a while" without any words — the caveat the design's sentence carried. At
`Density::Mark` there is no name cell at all, and the rim is the whole answer;
that density's own contract is that framing the seat widens it back to a bar
that can talk.

Two things decide whether any of it is ever seen, and both were wrong before.
A flex item's `min-width` is `auto`, which for a `NoWrap` text resolves to the
whole string — so a name long enough to fill the cell refuses to shrink and
anything after it is pushed past the `clip_x` edge. The mark had been in this
tree since the bar was written and was invisible for exactly the names that
matter; the name now carries `min_width: 0` and the mark `flex_shrink: 0`.
That claim is asserted on the two `Node`s rather than on a measured layout,
because nothing in this repository runs `bevy_ui`'s layout in a test — every
other `ComputedNode` here is hand-written by the test that reads it.

And `BarRevision` gained the roles, because a roster is **its own payload**.
The host marks every seat's roster stale when a chair changes hands and the
fresh `GameStatic` arrives as a separate message, so a bar gated on the view's
`seq` alone is built from whichever roster was in hand and goes on saying so.
The direction that matters is the second one: a clock arriving late is a
nuisance, and a clock still there after the player has returned is the bar
telling the table something untrue. The revision is now compared and assigned
**whole** rather than field by field, which is what makes the next field
added to it a compile error instead of a gate that quietly stops watching one
of seven things.

**A ranked AI player is a fourth answer, and it is not the house's chair**
(`docs/proposals/ai-players.md`, 27.11.2026). It plays from a remote seat like
any person, so the host's roster says `is_ai: false` and the role stays
`Present`; only Central says that the seat is an AI and what kind. Its badge
travels beside the handles in `participant_names::Roster` (seeded from the
assignment's `opponent_ai` the moment the table opens, then confirmed by
Central's list of participants, which is never believed for the reader's own
seat) and is read through `Duel::ai_badge`, never written into the roster the
game reads. An AI player is a full player with its own name, so the seat is
named by its handle as a person's is (the log, the prompts, the result's
verdict), and the badge stands beside it. The plate and the players' strip draw the kind's mark in the mark
slot where a house chair wears the robot (`aibadge::glyph`: the robot for a
house level, a speech bubble for a language model, linked circles for Baylee
AI, a chip for a kind this build does not know), and their hint adds the
badge read out ("KI-Spieler: Haus-KI · Expert (Haus-KI)"). A badge arriving
changes `roster_revision`, which the bar's revision carries.

Delegated models carry the speech bubble before their name in the room,
loading roster and table. The room uses the seat's controller. In the
game the gateway preserves the `LLM-` disclosure, and local games preserve
the translated MCP seat label. A tagged player handle does not qualify.
An MCP profile's chosen symbol stays a portrait decoration. A seat that
is away or out of play retains its status mark in the compact HUD.

#### The rim says it where the bar cannot

`Density::Mark` is 151 projected pixels of shelf and has no name cell in it, so
the mark above has nowhere to stand — and that is the density an eight-seat
ring puts every chair at, which is exactly the table where a player is most
likely to have gone. The mat's rim is the surface left. `MatParams::held` is
the flag, `Mood::held` carries it, and `SeatRole::Away` is what sets it:
`House` does not, because an AI chair was always an AI chair and there is
nothing provisional about it.

**It is a dash and not a dimmer**, and that is forced rather than chosen.
`table::zone_brightness` already spends the whole range 0.22 to 1.0 on what a
seat is *doing* — 0.22 for a seat that has lost, 0.62 for one waiting, 1.0 for
the seat being asked — so a held chair drawn quieter would land inside that
ladder and be read as a seat losing interest. `tabletop::rim_dash` is a gain
of mean **exactly** one instead: `1 + 0.55·cos(24·2π·turn)`, a whole number of
periods so the pattern closes across the seam `atan2` leaves at the mat's
right-hand edge, and a cosine rather than a square wave because a hard edge 17
pixels away aliases and crawls as the camera settles. The exactness is what
picking a cosine bought — the mean needs no tolerance argued about, and the
test is an integral rather than a threshold. Twenty-four is a length: the mats
this table draws run about 2800 screen pixels round at a duel and about 400 on
an eight-seat ring, so a dash every 117 px at the near end and every 17 at the
far one.

**The gain multiplies the whole rim signal — `border·RIM_LIGHT + running` —
and not the border alone**, which is a measurement and not a preference. Both
were built, and the second draws *nothing*. `value` is clamped at 1, and for a
seat on turn **and** being asked the undashed rim already reaches 1.98 at its
outer edge and is still at 1.16 half way in. Modelled over the rim's width at
the swell's crest, the contrast a gain on the border alone produces is
**0.000 across three quarters of it** — the crest and the trough both flatten
against the same ceiling — against 0.10 at the outer edge rising to 0.62
deeper in for the whole signal. A held chair is often exactly that chair,
because the house answers the moment it is asked. Taking the running light
down with the seat's own rim also says the right thing: a held chair's turn
and a held chair's question are the house's, so the whole rim is provisional.
The **hue** is untouched, so the mat still says which seat it is.

Two consequences of that ceiling are worth having in writing, because neither
is visible from the tests. Where the rim saturates the gain has **no crests**,
only troughs: the mark is read entirely as gaps cut into a rim that is already
at full, and the "mean exactly one" property is what the *base* rim gets —
which is all it has to be, since what that property is for is keeping the mark
out of the brightness ladder. And where there is no turn light at all — a held
seat simply waiting — the two applications are **identical**, at 0.68 contrast.
That is precisely the case `tabletop::seat_mat` models and the pixel tests
measure, so the suite is silent on the one configuration the choice was made
for. It was settled by a photograph instead, and the photograph is below.

##### What the shader actually draws

Taken through `dev-control` against an offline duel, with a throwaway probe
holding the far chair — once idle, once forced on turn **and** being asked so
the rim saturates. Read as the **periodic component at the dash's own
frequency** and not as a row's peak-to-peak, which is the trap here: the felt
under a mat carries lava veins that swing any row's min and max by more than
the mark does, so a naive contrast number measures the table rather than the
rim. Six dash periods fall across the sampled span of the far mat's edge.

- an **unheld** rim is flat at *every* frequency — amplitude 0.00, which is a
  zero that could have been otherwise and is what makes the rest a comparison;
- **held and idle**: k=6, amplitude 19.6 levels on a mean of 89, 3.2× the next
  strongest component;
- **held, on turn and asked**: the same k=6, amplitude 7.0 on a mean of 148,
  2.2× the next.

Two things the picture settled that the arithmetic only predicted. The first
is that it survives the size it is for, and that was **rendered rather than
resampled** — the first answer here was a Lanczos downsample of the duel, and
a filter over finished pixels is the one thing that cannot answer "does a
high-frequency pattern survive being made small", because the GPU's own
minification is what is being asked about. So: an offline table for eight,
every shelf reporting `Density::Mark` at 160–178 logical pixels, photographed
twice at the same seat with one variable changed —

| seat 4's rim, 380 px | mean | strongest period | ratio to background |
|---|---|---|---|
| shipped code, no chair held | 72.3 | k=4 at **0.67** | 1.07 |
| the same seat, chair held | 71.0 | k=7 at **16.50** | **4.13** |

which says three things at once. The dash survives real minification with a
quarter of its brightness as modulation. An unheld rim of the *same* mat at
the *same* brightness has no periodic structure at all — 0.67 against a
background of 0.62 is nothing, and that is the counter-test the duel could not
give, because there the only unheld mat was the local seat's and its rim is
clipped at its ceiling, which would read flat whatever was done to it. And the
**mean survives**: 72.3 against 71.0, 1.8% apart, which is the mean-of-one
property holding in the shader at the density it is for rather than only in
the generator a test can measure.

And the mark is
**weakest at the rim's outer contour** — 33 levels across the outermost bright
row against about 62 two rows in — so where the rim saturates it reads as a
scalloping of the glow rather than as breaks in the silhouette, and the
silhouette is what is read from across the table.

The cause of that is the **clamp and not `MAT_RIM_FALL`**, which was the wrong
diagnosis offered before the photograph: at the outer edge the crest is cut
off at 1 while the trough is not, so only half the gain survives there.

It is left as it is, and that is a deferral rather than a settlement — **#95**
holds it. Seven levels of modulation is under the twenty a still mark on this
table already swings from its own ink, so in the saturated case the contour is
at or below the noise floor and only the coherence of the pattern carries it.
Whether that is good enough is a thing to be *looked at* by whoever is sitting
at an eight-seat table, not decided from a duel's screenshot. Deepening the gain would clip the *base* rim too and cost the
mean-one property, which is the thing keeping the mark out of the brightness
ladder; dashing `running` harder than `border` is the change that would buy
the contour back, and it is a second constant nobody has needed yet. The
saturated case is also the rarer one for a held chair, because the house
answers the moment it is asked.

Measured on a 512 × 196 mat: along a straight run of rim an ordinary mat is
flat to the last bit, and a held one swings 0.141 to 0.475 about the 0.310 the
plain one holds. Over the whole mat the net comes to 1.3% of the light the
gain moves about rather than 0%, and that is geometry — `turn` is an angle
normalised by the mat's aspect, not an arc length, so the corners weigh a
little differently from the sides. `tabletop::rim_dash` is the arithmetic in
Rust and `mat.wesl` spells the same one; `camera_tests::the_shader_and_the_
generator_agree_about_the_mat` carries both constants, and
`the_mat_shader_compiles` is what stops a typo in it becoming a mat that
simply does not draw.

`held` rides on `Mood` and is not passed beside it, which is the half that
would have been easy to lose. `sync_zones` skips a seat whose `mood` and
`accent` are both unchanged, so a flag outside that struct is written once
when the mat is built and never again — a chair going to the house would keep
a solid rim until something else about the seat happened to move. That is
`BarRevision`'s finding one layer down, and it is asserted as two moods that
differ rather than taken on the reading.

One trap found on the way, and it is #91: `PlayerView::object` answers for the
battlefield, the stack, graveyards, exile, the command zone and `looking_at` —
and **not** the hand, which is a `Vec<HandObject>` of a different type
entirely. It is a type split rather than a forgotten zone, so it will be found
again by the next panel that asks a question about a card in hand;
`face::face_name` is the door that searches both.

### Where a bar is measured from

A mat is drawn larger than the board it carries: `tabletop::MAT_MARGIN` past
the playing extent on all four sides, a printed border like the one round a
real playmat. That constant used to be `table::ZONE_MARGIN` and lived in the
renderer, where nothing else could see it — and everything else about a mat
is a *fraction* of its depth. So the shelf and the three lanes were laid out
over `layout::POD_DEPTH` and painted over `POD_DEPTH + 2·MAT_MARGIN`: every
band stretched by 18.5%, the shelf 0.46 units from where the geometry had
reserved it, the two lane seams 0.06 and 0.25 units off the rows of cards
they fence.

Nothing failed. The bar followed `SeatSlot::ledge_corners` to the pixel and
`ledge_corners` was not describing the band on screen, which is a defect no
screenshot can name and no assertion about the drawing can catch. What found
it was `/state.shelves` against a photograph: the model reported `mid_y` 605.9
over a 49.0 px shelf, the picture put the drawn ledge at 560..611 and the ink
at 591..620. Ink where the model says, model where the mat does not — so the
projection was the half that was wrong, and the seat's identity row was
standing on its own creature lane.

There is one rectangle now. `MAT_MARGIN` is in `client-core::tabletop`,
`LEDGE_FRAC`, `LANE_FRAC` and `MARGIN_FRAC` are fractions of
`MAT_DRAWN_DEPTH`, and they sum to 1 under a `const _` — the shelf, three
lanes and the border beyond the last of them are the whole mat, so a band
left over is a band in the wrong place. The border at the shelf's own end is
part of the shelf: nothing stands on either, they are contiguous, and the only
other reading paints a stripe of creature lane outside the shelf at the very
edge of the mat, which says a card could stand there. `ledge_corners` returns
that same rectangle, `MAT_MARGIN + MAT_LEDGE` deep. Its *length* still stops
at the playing extent, deliberately — the border is a margin for the ink to
stop inside, and a bar written out to the corner would be written across the
rim that carries the seat's colour.

`tabletop::the_mat_fences_its_bands_where_the_layout_put_them` is what would
have caught it, and it reads the fences out of the **texture** rather than out
of the constants the texture was built from: a number written down twice is
the whole of the fault, so asking one copy whether it equals itself proves
nothing. Its mutant is the old lane arithmetic — split what the shelf leaves
in three instead of taking `SeatSlot::lane_height` — which moves the first
seam 0.06 units and fails it.

It sweeps **both** mats, because the shelf changes ends and the lanes do not:
a near seat spends a border *and* a shelf before its creature row starts, a
far seat spends only the border and meets its shelf at the other end. Sampling
one of them is what let a second mutant through — reading the lanes' start as
a plain `LEDGE_FRAC`-or-zero, which is algebraically the same thing on a near
mat and half a card out on a far one. The far mat's branch exists in the
shader too, where no unit test reaches it, so it was read off the running
client instead: `/state.shelves` puts the opponent's shelf at 105.4..162.2
logical, and a column through the photograph finds the mat's rim at 106 and
the ledge fence at 162, the two lane seams following at 224 and 286 against
222.5 and 283 predicted from the ledge's own scale.

The bar the shelf can hold changed with it, and in the direction the owner
asked for: a duel's local shelf projects 61.1 px deep at 1728 where it read
40.3, so the two-row bar now reaches any laptop rather than only a wide
window. `MAT_LEDGE` was moved from 0.95 to 1.00 to buy that bar under the old
reading and would probably not have needed to be; it is left where it is,
because the tables were tuned there and a shelf's depth is a look rather than
an arithmetic.

### The turn goes round at a pace a person can follow (30.10.2026)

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

The owner, 29.10.2026: phase transitions at the table should be smooth,
good-looking animations, and slower, so a person can follow what happened.
The engine moves through the steps as fast as the seats pass, and when the
house or a standing order passed, three steps went by between two frames:
the gold jumped from the upkeep to the end of combat, cut on the new tile and
gone at once from the old one, because the bars are rebuilt whole with every
step and the light lived on the tile.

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
- **The wait** (owner, 09.12.2026: the battlefield's highlight must not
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

## The players' strip, and the bar's right end (#264)

On 25.09.2026 the owner rearranged the bar's two ends: *"At time the Manazone
is placed at the left side over the actions bar, put it to the right. On the
right there are the log and zones dialog buttons, put them left from the menu
button at the right side (sticked to right) into the actions bar AND finally:
Put the player ettiketes there where the Manazone was above the actions bar at
the left side."*

- **The mana pool** hung off the shelf's right end (`ledge::pool`, still
  `strip_node`, `StripSide::Right`, grown from its bottom-right corner) until
  08.10.2026, when it moved onto every seat's plate; the strip now stands only
  while this seat owed in a payment window, and since 09.12.2026 not at all:
  the pay row says what is owed (§"One payment draft"). The game log's panel
  stands on the tray's top edge.
- **The log's and the zones' doors** stand in the bar's own row, directly left
  of the burger and its size (`ledge::tray::root_node`; the right column
  reserves `tray::WIDTH` for them). They are still a retained node of their
  own and not the shelf's children, because the shelf is rebuilt on every
  sentence and the doors must always be there.
- **The players' strip** (`ledge::players`) hangs off the left end: one chip
  per seat, the reader's first, then the table's order with each team
  together. Between the portrait and life discs, the first line carries the
  mark for a house chair, an away one or a lost one, the crown on the monarch
  and the player's name. The second shows the hand (∞ beside it where no
  maximum hand size applies), library, graveyard and exile, and poison,
  energy and the largest single commander's damage when they are not zero.
  The design is Fable's, keyed to the lobby's blue hour.
- **Ranked palettes.** Equal circular frames hold the portrait and life
  total on opposite ends. The facing player's plate reverses their order,
  keeping the text upright and the life target on the correct end. The
  roster shows the reader's portrait on the left and other portraits on
  the right. Plates, chips and peeks omit the account tag. One shared
  hover card (`hud::hint::seat`) shows the full name with its contrasting
  inline #tag, seat state, counters and mana, with social information when
  available. Its four corners use the player's engraving. It opens and
  closes on the HUD's zoom curves, respects reduced motion and lets the
  pointer pass through to the seat.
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
- **Three edges for three states**, so they can all show at once: whose turn
  it is is an ivory line along the top (wiped in from the left in 240 ms,
  faded in 120), who the table is waiting on breathes in the border (1.6 s),
  and the seat the reader is shown has a bar along the bottom (grown from the
  middle in 160 ms): the seat the camera is on, which at home is the reader's
  own, or, where an arrangement brings a seat's cards across and the camera
  stays home (Spotlight, Turntable, Focus ring), the seat across
  (`players::framed`; the owner asked for the Spotlight's polish on
  12.11.2026, and nothing had said which opponent the far board was).
  `glow_the_players` runs them; under `reduce_motion` each
  stands at its end. A changed life is lit green or red for 300 ms.
- **No ☀ or ⌛** (the owner, 08.10.2026): the two states a colour must not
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
  priced like a quiet one (D20). The row keeps 150 px free for the owed strip
  on a laptop whether or not a payment is open, so it does not change tier
  when one opens; below 1000 px it keeps none and the strip stands over the
  last chips while a payment is open. The text step scales the chips and is
  part of the fit. A wheel or trackpad
  scrolls the strip sideways if the narrowest tier still exceeds its space.
- **The drawer stands clear of it** (report 01a27b892711, 16.12.2026). The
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
  A maximised zone dialog covers the strip, while the owed strip stays at
  `Z_TRAY` over both, because a payment is read while it is made.
- **The lost connection's banner stands beside it at a ring** (report
  01a27b892711, 16.12.2026: "The house AI plays for …" lay on two far
  boards). At the top it lies on the far boards wherever a ring's depth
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

### Two lines, and a plate at the mat's end (08.10.2026)

The owner's six requests for the table, and what each became:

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
- **Where it stands**: flush with the seat's battlefield (the owner's second
  word of 08.10.2026, after a first cut stood the plates out by the rim):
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
  fits between camera cutouts. Its arrows cycle through seats, the dots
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
  `BAND_AIR` (the owner's first alignment rule: plate and bar *"at the same
  distance from the battlefield"*), with the panel's end on the seat's
  right at the mat's drawn corner there (the second: *"the phases bar's
  right edge on the same line as the battlefield's right edge"*, which for
  a seat across the table is on the screen's left) — `attached::steps_on`,
  from the projected mat edge, so it holds in every arrangement and frame.
  Their tiles are the panel's end that meets the battlefield and the step's
  name the end away from it (`JustifyContent::FlexEnd`, the column turned
  round by `place` where the mat is above the panel): over the tiles on my
  band, under them on the band across (the owner's third word). A plate
  slides off every seat's steps. It no longer steps aside for an open
  stack (the owner, 16.12.2026: the stack panel is dragged where the player
  wants it, and "in return" the plates stay put; QA 06.12.2026, #7 had them
  slide off the panel's column): a plate stands where its seat puts it
  whatever the stack does
  (`a_plate_stands_where_it_stands_whatever_the_stack_does`).
  `every_plate_is_flush_with_its_battlefield_and_meets_no_other`
  measures both gaps (1.5 px) and the corner (2 px) for every built
  arrangement, two to eight seats, at 1708, 1280 and 844;
  `the_steps_names_face_away_from_the_battlefield` the turn.
- **The pool's old strip** says only what is owed now (above).

Anything another lane stands beside a plate (the decision clock) reads
`hud::plate_beside` → `PlateBeside`: the plate's drawn quad, turn and
scale, `along` (towards its free end) and `away` (from the mat), so the
two never place the same thing twice.

`/state.plates` reports each plate's box, whether it is drawn, its lines,
crown, ∞ and pool line and its hint; `/state.chips` each chip's lines,
crown, hint and box.

### The question's sheet, and its fold (08.10.2026)

The owner's item 7: *"the dialog/overlay for target decisions looks
unordered. Make it clean and structured … minimisable … it never
auto-dismisses the question."* The drawer is now a **decision sheet** for
every question it draws that is this seat's own (`drawer::sheet::is_sheet`:
targets, a creature type, a card name, a colour, a number, a player, a pile,
the legend rule, cards to choose, a mana ability, damage sources and
effects, prevention, a word change, a discard or the cards to the bottom;
combat stays on the creatures and the cast choosers on the parchment beside
the card):

- **Head**: the question as the shelf would say it (`shelf_headline`), the
  source's own words under it (`choices::target_question`: whose question,
  the sentence), and at its left the source's picture — a `ChoicePreview`,
  so the pointer on it opens the table's preview of that object and a press
  answers nothing. The source is what the view names
  (`PlayerView::targeting`); the view names none for the other questions
  (a creature type chosen as a land enters has no object on the stack), so
  their head has no picture rather than a guessed one.
- **Foot**: the shelf. The sheet grows out of the shelf, so the shelf's row
  of answers with their key caps is its foot for every question; while the
  sheet stands the shelf drops its own sentence (`sheet_up`).
- **Cancel cast**: while the view names a cast (`PlayerView::casting`,
  only in the caster's own view, through the cast's mode, X, target and
  extra-cost questions and its payment window), the shelf's last answer is
  *"Abbrechen"* / *"Cancel cast"* with `Esc`'s cap, and `Esc` is its last
  rung, under a half-built answer and a visit (`Duel::cancel_cast`). It
  sends `PlayerAction::CancelCast` and ends the client's `ManaRun` for the
  card, so a cast-first run never taps the lands the engine just untapped.
  A cast an effect made, or a mana ability's colour asked in the window,
  names no cast and offers no cancel.
- **A discard and the cards to the bottom** are sheets too (`is_sheet`:
  `Prompt::Discard`, `Prompt::BottomCards`, and a discard asked as
  `ChooseCards`): the same head with its fold, so the hand under a folded
  sheet is all there is to pick from
  (`a_discard_and_the_cards_to_the_bottom_fold_like_a_target_question`).
- **Fold.** The head control and the `X` key (`Action::FoldDecision`) slide
  the sheet into a centred one-line bar. The bar carries the question, a
  category icon, the selection count where applicable, and a restore control
  with its key cap. The shelf still holds the answers, and every eligible
  target on the table takes a press
  (`a_fold_leaves_the_table_to_pick_on_and_the_question_standing`). The fold
  belongs to the question it was made on (`client-core::decisionfold`, keyed
  on the view's `seq`), so the next question opens unfolded; folding sends
  nothing. What hangs from the drawer is decided from its reading alone
  (`decisionfold::reconcile`): with no question the pill goes at once and
  an open sheet runs its way out, whatever ended the question (beta.6: a
  resolved Path to Exile's and Swords to Plowshares's pill stood for
  turns), and a pill whose reading changes while it stands is rewritten,
  never left an empty blob
  (`a_folded_pill_whose_reading_changes_keeps_its_words`).
- **A fixed centre.** Expanded and compact views share the same horizontal
  anchor throughout the animation. Player, planeswalker and creature rows
  carry their own symbols. Combat rows use action symbols with full tooltips
  and keep the named choices available above the shelf.

### A copy's new targets, one at a time (report 10, 13.10.2026)

A copy of a spell may be given new targets (CR 707.10c), and the engine asks
for them target by target (`TargetPrompt::Retarget { current, index, of }`):
an empty answer keeps the target where `min` is 0, and a target the engine
will not let stay (another target of the copy already holds that object, so
moving one target can make the next one a must) comes with `min` 1. Correct
and, at ten targets (Jin-Gitaxias copying a ten-target spell), ten questions
that did not say where they were. The shelf now says "Target 3 of 10: keep
it, or choose a new one" or "Target 3 of 10: choose a new one"
(`Phrase::RetargetKeepOrChange`, `RetargetMustChange`), the sheet still names
the current target ("Previous target 3 of 10: …"), the confirmation still
reads "Keep current target" with nothing picked, and beside it stands "Keep
all remaining (n)" wherever the question may be kept and more follow
(`keep_targets::KeepTargets::offered`). That is a standing instruction for
this run alone, driven as `combat_auto` is: it answers this question and
every later one of the run with the empty answer, and a question that must
change waits for the player and does not end the run. A different question,
a new turn or a run of another size ends it.

**Every copy of a batch at once** (owner's QA 06.12.2026, #25). A storm
trigger makes its copies one at a time, and each asks about its own targets:
Brain Freeze after seven spells asked "Keep current target" seven times, one
target each, so no copy's run was longer than one and "Keep all remaining"
never stood. Beside it now stands "Keep for all copies"
(`Phrase::KeepTargetsForAllCopies`, `PromptAction::KeepCopies`) wherever the
question may be kept and is about a copy a trigger of the copied spell is
making (`KeepTargets::offered_for_copies`): the top of the stack a spell with
the rules of the question's source (`PlayerView::targeting`), over only more
of them, over an ability of that source (storm, replicate, casualty). That is
not a spell changing another's targets as it resolves, nor a single copy
another spell makes (Twincast lies under its copy). The view does not say how
many copies are still to come, so the button names no number. A press is a
standing instruction for that batch alone (`KeepTargets::begin_copies`): it
keeps this question and every later one whose source is the same and whose
stack is the stack the batch began over with copies added on top
(`Batch::place`), every target of every copy, once per question. Whatever is
not that ends it: the priority round after the last copy, a copy that
resolved, another trigger's batch over a stack that has moved, a new turn.
A copy's target that must change is left to the player, and the batch ends
once they have answered it; picking a target anywhere undoes it at once
(`requested_batch_answer`, `KeepTargets::is_batch`). The engine still asks
copy by copy, so a record and its replay hold the same answers the player
would have given (`a_storm_asks_once_per_copy_from_one_source_with_each_copy_on_the_last`
holds the view's half on a real storm). A language-model seat answers each
copy's question as its own, as before.

**One question for each opponent.** "For each opponent, … up to one target
creature that player controls" (Mass Mutiny) asks opponent by opponent, with
the same words each time; only what may be chosen differs. The headline
therefore names the one it is about, "Choose a target (only Ben's)"
(`Phrase::TargetForPlayer`, `targeting::asked_for`: the source's card asks
player by player, and every object offered is one player's). It is not "For
Ben: …", which says for whom you decide. A language-model seat is told the
same in its question.

### The creature type (08.10.2026)

The owner's item 8. The type chooser in the sheet is three things over the
filter box (where `Space` types a space and `Enter` takes the highlighted
chip; arrows walk the chips, quick list first):

- **The quick list** (`client-core::typechooser::quick`, `choices::type_lists`):
  the offered types the seat's deck's creatures carry most, each chip with
  its count (`Elf · 8`), at most eight, ties by name, none at zero. The deck
  is the seat's decklist where this client hosts the game itself
  (`DuelHost::own_deck`, `Duel::own_deck`); a networked seat is never sent
  its list, so there it counts the seat's own cards the view has shown it
  (hand, permanents, graveyard, exile, command zone). **A changeling counts
  for no type**: it is every type at once (CR 702.73a), would raise all of
  them alike and only push the deck's real tribes down.
- **The letter groups** `A–D · E–H · I–L · M–P · R–T · U–Z` (Q under R–T,
  umlauts under their base letter): with nothing typed the full list shows
  one group, so every offered type is reachable without a scrolling list of
  three hundred; typing filters across all of them instead.
- **The full list**: alphabetical in the player's language
  (`type_names`), filtered by the shown or the English name. Only offered
  types appear anywhere, and every chip answers with the offer's own index
  (`a_creature_type_is_answered_from_the_decks_quick_list`).

## Playing another player's turn (CR 724)

A seat may control another player: for that player's whole next turn
(Mindslaver, CR 724.1) or for one instruction (Word of Command, Opposition
Agent, CR 724.2). The engine routes every decision of the controlled player
to the controller (`Engine::decision_actor`); the question still names the
controlled player (`Pending::asked`), the controller's view waits for it
(`awaiting == seat`) with `decision_player` naming the controlled player,
and `controlled_hands` carries that player's hand (CR 724.4). Every other
seat's view says the same pair (`awaiting` the controller, `decision_player`
the controlled player), because control of a player is public.

**Every decision, with their resources.** The controller makes every
decision the controlled player makes (CR 724.5), against that player's
interest too, with only that player's cards, mana and permanents
(CR 724.5a). `client-core::decision::resource_player` names the deciding
player and `Duel::actor` is the client's door to it: the hand the client
plays from (`decision::hand`), the pool and lands a run taps (`ManaRun`),
the X cap, the reach (`reachable`, with its commander, flashback and
foretell halves), the alternative costs, the sorcery window
(`timing::sorcery_window`), the creatures a combat question lights, the
"may" batch, the retarget and damage-division shortcuts, the targeting
proofs' "you" (`targeting::you`) and the standing orders' "my turn" all read
it. `Duel::seat` stays where the meaning is this client's own chair: the
camera, cues, results. Nothing here filters an option the engine offers:
their removal at their own creature, their Mind Rot at themselves, their
attack at any defender offered are answered as the engine asks them
(`controlled_turn_tests`, played against the engine). The controller's own
decisions in that turn (CR 724.8: its blocks, its own priority) are its own
again, and a "may" batch approved for the controlled player never passes
the controller's own priority.

**The perspective.** Which chair the bottom of the table shows is
`client-core::perspective::Perspective` (`Duel::perspective`): this seat's
own or one it controls (`perspective::seats`: its own, then every player
the view carries a controlled hand for, in seat order), never any other,
and a hand is read only from where the view put it (`decision::hand_of`),
so a perspective shows nothing the view does not carry. The hand row is the
shown chair's (`BoardModel::show_hand`, `Duel::shown_hand`).

- **Auto-follow.** A decision *arrives* when a question is installed where
  none stood (the last was answered) or one for another player replaced it;
  the same question asked again is not one. With *Dem gesteuerten Spieler
  folgen* / *Follow the player you decide for* on (Settings → Graphics,
  `TableView::follow_control`, per device, default on), a decision arriving
  for a controlled player shows that player's chair, and one of this seat's
  own shows its own (`Perspective::decision`).
- **By hand.** A press on a controlled player's chip, or on the seat's own,
  shows that chair (`Duel::show_from`; the chip's camera press still
  happens, and a target question takes the press first); `U`
  (`Action::CyclePerspective`) walks the chairs round, the seat's own
  included. A chair chosen by hand holds until the next decision arrives.
- **Control ending** mid-perspective (the view no longer carries that hand)
  shows the seat's own chair again (`Perspective::read`).
- **The question is never hidden by the perspective.** It stands on the
  shelf and the sheet whichever chair is shown, named for the player it is
  asked for.
- **The change is seen.** The hand of the new chair rises 22 px into place
  over 0.24 s, an ease-out on a fixed clock so it takes as long at any frame
  rate (`hud::hand::arrive_the_hand`, `HandArrival`, kept outside the
  retained tree so a rebuild mid-rise does not restart it), and stands still
  under `reduce_motion`. Nothing is written at rest.

**What every seat is told.**

- **The question names its player**: "For Mia: Your move" / "Für Mia: Du
  bist dran" (`Phrase::ForPlayer`, `ledge::shelf_headline`; the target
  sheet's first line likewise). It is Mia's move on Mia's turn: the turn a
  headline reads is the deciding player's.
- **The banner** (`hud::controlbanner`, under the lost-connection banner,
  built once, written when the line changes): "You decide for Mia" at the
  controller's table, "Ben controls your turn" at the controlled player's
  own (outside its turn, "Ben decides for you"), "Ben decides for Mia" at
  every other table (`perspective::ControlLine`). It stands while the
  question in hand is one player's made by another; the controller's own
  decisions take it down.
- **The chips**: a badge over the chip of every player who is controlled, one
  short word because the chip clips sideways: "Controlled", or "Shown" on
  the chair shown. Its hint carries the sentence: for this seat's own, that a
  press plays from that chair; for a player somebody else decides for,
  "Controlled by Ben", with "Mia's turn — controlled by Ben" on Mia's turn
  (`players::control_badge`, `show_the_control_badges`), and every hint names
  the card that gave the control. The pointer on a badge opens that card in
  its own printing and finish (owner, 06.11.2026): the view names the card and
  `perspective::control_source` finds its object, a sacrificed Mindslaver in a
  graveyard; where no object shows it, no printing is guessed and nothing
  opens. The badge stands over the chip on the table's edge, never on a print.
- **The controlled hand** wears a frame of its own: a rose edge and a faint
  rose ground under the cards, and in the headroom over them the brain mark
  and "Mia's hand · under your control" (`hud::hand::control_frame`).
- **Colour is never the only cue**: the brain mark (`glyph::CONTROL`) and
  the words stand beside the rose (`palette::CONTROL`) everywhere.
- **The controlled player's own table** is sent no question while its
  controller decides, so it has nothing to answer; the banner says why.
- **Conceding** stays every player's own (CR 724.6): `PlayerAction::Concede`
  is its sender's, and while this seat decides for another player the game
  menu's row reads "Concede yourself" / "Selbst aufgeben".
- `/state.control` reports the chairs, the one shown, whether by hand, the
  setting and the banner's line.

**What the view does not carry** (a gap, reported, not worked around): the
source of the control (Mindslaver, Word of Command) is not projected, so the
banner names the players and not the card; who controls a player is known
to third seats only while one of that player's decisions is in hand, not
between them; `view.casting` (the cast chooser's and the X cap's anchor) and
`sorcery_lock`/`sorceries_have_flash` are projected for the viewing seat,
not for the player it decides for; and the game log does not say who made a
decision taken for a controlled player.

## The bar's hinge says which turn and what the game is

The day/night designation (CR 732) is drawn beside the turn number, on the
hinge between a seat's counts and its steps. It is not drawn
at all when the game has neither designation, which is every game with no
daybound card in it, and no slot is held for one: a game that has become day
or night has exactly one of the two from that point forward (CR 732.1), so
the block appears once and its arrival *is* the announcement — which is why
the hinge *widens* when it comes rather than reserving room for it. The caret
rule above — draw it always and let it go `Color::NONE` — is for a marker that
toggles, and this one never does.

The two shapes below were photographed while this stood in the phase rail's
head. The rail is gone; the lessons are about drawing two things side by side
and about a fill needing something to be a fill against, and they moved with
the block.

Two shapes came out of photographing it, and both are the same lesson from
opposite sides.

**Two things side by side have to be the same size, and content will not make
them so.** Built as a column — the glyph over its word — the block stood 30.5
logical tall next to a turn number of 19.5, so the head read as two objects
rather than one line. Laid out as a row both are `rail::HEAD_H`, measured
identical at logical 73.0 to 92.5. The turn number carries a one-pixel
`Color::NONE` border it has no use for, because the designation needs one for
its flash to write into and a border is layout: without it the two would
differ by exactly two pixels forever.

**A fill is only a fill against something.** Night was drawn on
`palette::PANEL` to sit a shade below the turn number, which is true — but
the rail underneath is `PANEL` too, so the pill measured (13, 15, 21) on a
(12, 14, 20) strip and was not there: a pill by day, a glyph floating beside
one by night. The two states differ by what the block *says* — a sun in
`PARCHMENT`, a moon in `INK`, from `seatbar::designation_of`. Neither is
`ACTIVE`, which lights the current step a few cells to the right; a
designation wearing it would read as a step the game was in. The untap step
gave up the sun for a rotate-back arrow on the way past, because two suns on
one bar would have said the untap step is the daytime, and
`the_designation_does_not_borrow_a_step_glyph` reads both files to hold it.

The change is marked by a flash on the block's border and shadow, and it is
anchored to the **change** rather than to the entity. `PhaseNow` could ease
from zero at spawn because the tree is rebuilt when the step changes (until
30.10.2026, when the step light moved off the tiles, §"The turn goes round
at a pace a person can follow"); the
overlay tree is rebuilt on every hover, so a light born with the block would
fire whenever the pointer crossed a card. `rail::DesignationFlash` keeps the
last designation it saw beside the clock, and
`a_rebuild_does_not_restart_the_flash` despawns and respawns the block
mid-decay to prove it.

Both of those systems are **waiting** as this is written. `light_the_current_
step` and `flash_the_designation` outlived the rail because what they know is
not the rail's shape; nothing spawns a `PhaseNow` or a `Designation` between
the commit that retired it and the one that gives the bar its baton and its
hinge-light, so both run over an empty query. Their tests spawn the markers by
hand and still hold what the systems are for.

## Two families

The interface is set in **Alegreya Sans** and what a card *says* is set in
**Faustina**, and the split is the point: one face separated by size gave a
card's printed text and the button beside it the same voice, and a card's
rules text is a **quotation**. `hud::UiFonts` carries seven files — five
static Alegreya Sans cuts (Regular, Medium, Bold, and the italic of the first
two) and Faustina upright and italic, variable on `wght` 300–800 — beside the
icon and mana faces. This **overrides `docs/proposals/design.md` §1.2**, which shipped
three cuts of Inter and said there was no fourth; the override is recorded
there.

The Bold is the newest of them and it draws one line: **a word a player can
press is set in Bold, and a word a player can only read is not.** So the
label on a button, a chip, a tray tab, an answer on the prompt slip, a phase
tile and the digit in an ability row's keycap are bold; the ability's own
printed sentence beside that digit, a card's name in a browser row and the
slip's prose are not — a sentence *quoted* inside a control is still a
quotation, which is why the ability chooser's `{T}: Add {G}` stays as it was
while the menu button's "Play {0}" beside it does not. `hud::tf_bold` is the
one door, and two more exist for exactly the reason it does:
`manaui::spawn_rich_label` and the tray's `dialog_label`, each a second
function rather than a `bool` on an existing one, because a flag in that
position is a thing to get backwards and both of those functions have callers
on **both** sides of the line.

It has to be a file. `TextFont::weight` reaches a variable font and these
cuts are static, so a bold label is a bold `.ttf` or it is nothing — and
Medium was already spent on the small sizes, where it is the reading weight
rather than emphasis. Three tests hold the asset itself
(`hud::tests::faces`): every face `setup_fonts` names is a file in the tree,
the bold cut's `OS/2.usWeightClass` really is 700, and nothing sits under
`assets/fonts/` that the client does not name — the last because
`AssetServer::load` is lazy and infallible, so a renamed `.ttf` is an
interface drawn in nothing and no test that says so.

No width estimate moved with it. Bold measures **0.4610** of the em on lower
case against the Regular's 0.4453 — 3.5% wider, read out of the shipped files
— and `stack::CHAR_WIDTH` budgets card *names*, which are never a control's
label.

Two scales carry the whole change, and the reason they are scales is the
reason they exist at all. Every size in this client was chosen against
Inter's x-height of 0.546 em. Alegreya Sans is authored at 0.458 and Faustina
at 0.494, so at the same nominal number the interface would read about two
steps smaller — `hud::UI_SCALE` and `hud::SERIF_SCALE` multiply a
caller's nominal size on the way into `TextFont`, and three hundred call
sites keep the numbers they had. They were 1.2 and 1.1 (0.494 × 1.1 is
0.543, which is Inter's own to three places); the readability pass added a
tenth to each, 1.32 and 1.21.

The second effect is what makes it safe. `stack::CHAR_WIDTH` budgets a
character at 0.52 of the nominal size, measured on Inter's 0.531 mean
lower-case advance. Alegreya Sans measures 0.445 of the size it is *rendered*
at and Faustina 0.473 — 0.534 and 0.520 against the nominal, which brackets
the same 0.52. Every width estimate in the client therefore survived the
change of family untouched.

What did **not** survive is every number a font produced, and those were
re-measured one at a time rather than assumed: the verdict sheet's longest
line (585 px, was 598 claimed against Inter's real 561), the stack panel's
widest name (`Okina, Temple to the Grandfathers`, 202 px against 245), the
tray's zone badge (`Kommandozone`, 70.0 px against 68.8 — one clipped letter
if it had been left), and the mana mark's 0.72, which lands within a pixel of
the prose's cap in both faces by luck and is documented as luck so a third
face is measured rather than assumed to inherit it.

Three smaller decisions are in `hud.rs` and are easy to lose:

- **`SMALL_TEXT` (14 px) switches cut, not weight.** Alegreya Sans has a
  light Regular whose stems go grey under a 12 px raster, so anything below
  14 asks for the Medium *file*. `TextFont::weight` cannot do this job — it
  only reaches a variable font, and these four cuts are static.
- **Lining figures, always.** Alegreya Sans defaults to old-style figures,
  whose 3, 4, 7 and 9 hang below the baseline. That is right in a paragraph
  and wrong in a life total, a mana value, a turn number and a power. Every
  `tf` sets `lnum`.
- **`hud::bleed` is the ink halo and it answers `None` under 12 px.** A pen
  set down on parchment spreads, and the halo is that spread — but below 12
  px a second coloured copy of a stem *is* the stem, so the halo would be a
  blur rather than a bleed. Faustina's `wght` 500 (`hud::INK_WEIGHT`) is the
  other half of the same idea, and it works because Faustina is variable
  where the sans is not.

## The prompt slip is a sheet, and a sheet is a child

`hud::sheet()` inserted on a panel paints that panel's **content box**, so
any panel with padding drew parchment in the middle and flat
`palette::PARCHMENT` in a ring around it, with the sheet's own corners cut
inside the panel's. `hud::sheet_surface()` is the parchment as an
absolutely-positioned first child instead — an absolute child is measured
against its parent's *padding* box, which is exactly the ring that was
missing — carrying `Pickable::IGNORE` and a radius one pixel tighter than
the panel's so the two curves are concentric. The prompt slip and the ability
sheet go through it; the zone browser did too, until §1.3 made it a panel.

The slip's prose is set in **Faustina Italic**, which is a second font file
and has to be: Faustina is variable on `wght` alone, `TextFont` in Bevy 0.19
does carry a `style` field, and nothing synthesises an oblique from an
upright — so a slant this client cannot ask for is a slant it has to ship.
(It was Inter Italic for the same reason, one file down.) Bracketed
asides are greyed, and which stretches those are is
`baylee_client_core::prose::bracketed` — in the model, with a test, and
deliberately refusing to grey an **unclosed** bracket, because one stray
character must not drain the rest of a line.

The answers underneath share the sheet's width: `flex_grow: 1.0` with a
`flex_basis` of **zero**, since grow alone divides only the slack left over
after the labels and three answers with three different words would still
come out three different widths.

Four decisions make the slip's prose what it is, and only one of them is
about the slip. Ink with a little parchment showing through, the faint warm
shadow a letter lying on a sheet casts, and a grey for whatever the line says
in brackets are all about the *parchment*; the slant is the slip's own voice,
which is that of a question being asked. `slip_line` is
`slip_text(.., italic)` and only the slip is italic, so there is one
treatment rather than two that drift apart the first time either is adjusted.

Brass does not appear as **text** on parchment anywhere: measured, it carries
1.9:1 against `PARCHMENT` (`SLIP_ASIDE` carries 4.9, `PARCHMENT_INK` 13.7),
which is why the zone browser's current tab read fainter than the ones beside
it back when the browser was parchment too. It keeps its job as a *light* —
the card glow, the ordering badge — where it sits on its own fill.
`the_parchment_writes_no_letters_in_brass` holds it, over both parchment
surfaces.

## The end of a game

`elimination::Bursts` observes a previously active seat acquiring a public
`SeatView::loss`. Each new loss takes the last measured nameplate position
before the HUD rebuilds. A seat already out on first observation makes no
wave. Closing the table and jumping in a replay reset this history.
The inward spiral and the low swell start 780 ms before impact. One
sound covers simultaneous losses. A single loss pans towards the plate,
and a group plays in the centre. The verdict cue waits for the sheet to
start its reveal.

The light and the visible 3D cards share an impact time based on their
projected distance from the plate. A wave crosses 1.5 screen diagonals per
second. `table::sync_scene` detaches the existing faces by their last public
owner, including a card controlled by someone else. The temporary meshes
have no input and expire within 1.25 seconds of impact. The animation neither alters
the view nor uncovers a hidden card. Other seats can keep playing.

At a free-for-all with at least two survivors, `arrangement::roster`
removes the eliminated mats in turn order. `Regroup` holds the surviving
positions until 190 ms after impact, then eases the mats into the ordinary layout for the
new seat count over 540 ms. A second loss starts from those intermediate
positions. The camera, player strip, peeks and controls use that seated
roster. A team game retains its sides. A terminal view with fewer than two
survivors keeps the previous playable arrangement under the verdict.

An eliminated player at a continuing multiplayer table can choose *Keep
watching* (also the primary key) or *Leave the table*. Staying dismisses
the invitation and leaves *Stop watching* in the action row. The original
seat stays the reader even if another mat now occupies the near edge.
There is no new spectator ticket, reconnect privilege or shared hand.
The client silences outgoing seat traffic and keeps receiving the public
view, the log and the actual final result over the existing connection.
Stopping closes this stream without an account-wide departure.

`hud::finish` builds the sheet once on `OnEnter(DuelPhase::Finished)`.
The input shield appears immediately. When a wave is still travelling, its
clock sets the reveal of the sheet and its veil, beginning at 0.53 seconds
and overlapping the flight. A draw without a wave starts revealing right
away. Reduced motion skips the flight and both transitions.

The 1090 px sheet places a 32 px verdict, a Baylee landscape and public
seat statistics beside the interactive log. Each pane scrolls independently.
Below 838 UI pixels the panes stack without replacing the log. Spectators
get a neutral account of the result. A technical interruption has no winner.
On the way back to the lobby `arrival::return_trip` closes the same aperture
used on arrival. It sends a single close request at full coverage and
reveals the next scene after the duel reaches `Closed`.

### The verdict says who, the line under it says how

`interaction::verdict` was already there and already read the winner off the
prompt; `interaction::ending_reason` is its second half and answers *how* the
game was decided — one line per `EndReason`, and `None` for a draw, whose
only available reason is the verdict's own sentence written twice.

It takes **no seat**. The winner and everyone who lost read the same second
line, so "every opponent has left the game" would be true from exactly one
chair at the table and false from the others; the reason is a fact about the
table.

What a player actually wants after a loss — zero life, an empty library, ten
poison — is **not in that line**, because it is not about the table: it is
one seat's, and the view carries it per seat (`SeatView::loss`, with
`SeatView::house_answered` telling a loss to the clock from one played out;
#83). Deriving it from the last view's life totals instead would be the
client deciding a rules fact, which is the line `docs/architecture.md` draws.

### Under both, why each seat went out (#83)

`interaction::loss_lines` says one seat's loss: a line per `LossCause`, in
the second person to the seat that lost ("Your life fell to 0 or less") and
naming it to anyone else ("Bob#1a2b conceded"). Where the view records that
the house answered the seat's last decision it adds a second line: "Your
time ran out, and the house answered your last decision" for
`HouseAnswer::Clock`, "You were not connected, …" for `StandIn`. Together
the two are a game lost to the clock, the reading `docs/protocol.md` §"Why a
seat lost, and who answered for it (#83)" gives: `house_answered` freezes at
the loss, so it names the last decision before the seat went out. A seat
still in the game gets nothing, whoever answered for it.

Every line is in the past tense and claims only what the view records: the
rule that took the seat out, and who answered its last decision. Not how
the life was lost, not how many decisions the clock took, not whether the
player was really away (`StandIn` is a missing socket, so it says "not
connected").

`interaction::table_losses` puts the reading seat's lines first and then
every other seat's that is out, in seat order, named through `seat_name`.
Every seat's and not only the reader's, because a loss is public: the winner
of a duel has as much reason to read "Bob#1a2b conceded" as the loser has to
read their own line. The sheet sets them under the reason, upright at
`LOSS_PT` (15) in the reason's soft ink, and a draw, which has no reason
line, still gets them. The lobby's note after the game (#155) appends the
reading seat's own lines to the verdict and the reason; the others' stay on
the sheet, which has a line apiece for them.

### Two plugins, one composition

The verdict is the *duel's* to say and the way out is the *shell's*, and
`DuelPlugin` is meant to be embeddable in an application that already has a
front door — it cannot know whether there is a lobby behind it. So the sheet
leaves one row marked `hud::FinishExits`, and `lobby::ui::spawn_leave_button`
puts its buttons in it.

That seam is a **marker and nothing else**: no call, no shared resource, no
ordering between the two plugins. Which is why the lobby's system had to move
to `Update`. `spawn_finish` runs on the same state edge, its `Commands` are
applied at the end of that schedule, and a system merely ordered *after* it
would query a row that does not exist yet — while an explicit sync point
between two plugins that do not know each other is exactly the coupling the
marker exists to avoid. It runs every frame the game is over and stops the
moment its buttons are standing. The row reserves 40 px so the sheet does
not reflow as they land.

The exits use the slip's `hud::answer_sized` with the shell's glass gradients
and an icon for each route. Only the lead answer has the candle colour.
A lone "back to the lobby" is therefore a lead answer.

Two things fall out of that, and both were found by putting the buttons where
someone would look at them. A launch handed a `SeatTicket` adds no
`LobbyPlugin` at all, so its row simply stays empty — honest, because that
client has nowhere to go either. And *play again* asked
`matches!(screen, Screen::Seated(_))` while its own comment said "only for a
game reached through the gateway": an offline duel is seated too, so playing
the house offered a rematch that would have asked a gateway for another of a
table it has never heard of.

### It settles on the veil's own number

There is no second fade. `dim_the_table` already eases `Veil::lit` towards
whatever wants the table dark, at rate 9.0, taking the whole step at once
under `reduce_motion` — and a finished game is now its second reason to
darken a table, the stronger of the two: a dialog holds the whole answer, and
a game that is over has no answer left anywhere. `settle_the_sheet` reads
that number and paints the sheet with it, and lowers the sheet the last
twelve pixels onto the table. One rate, one resting point, one
`reduce_motion`, and nothing had to be told a transition is happening — the
shape `sky::table_light` already uses for the felt.

The colours have to be *remembered* rather than read back off the node, which
is what `finish::Settling` is: one frame into a fade the node is carrying the
faded value, and taking that as the base is how a thing fades to nothing and
stays there. The exits are deliberately left out of it — they carry
`ambience::Feel`, which owns their `BackgroundColor` from their first frame,
and two systems writing one component would be two answers to what colour a
button is.

Measured live at `0.08` timescale, over four frames of one concession: the
patch where the headline sits goes (44, 70, 58) → (69, 73, 57) → (106, 98,
80) → (103, 96, 78) while the felt beside it goes (33, 56, 46) → (19, 47, 37)
→ (10, 27, 23) → (10, 26, 23). One number, read twice.

Those four frames were taken while the sheet was still *under* the veil (the
next section), so the values it rises through are the veiled ones and the
patch now rests at (215, 200, 163) instead of (103, 96, 78). What they were
measuring is unaffected: the sheet and the felt move together, on one clock,
in opposite directions.

### The sheet shipped on the wrong side of its own veil

The `Z` ladder in `hud` says what the order is for — "a surface that is
answering a question stands over a surface that is merely showing one. The
veil is the hinge: what is below it goes dark, what is above it stays lit" —
and the end sheet shipped **below** it. The veil is its sibling under
`FinishRoot`, carrying `Z_VEIL`; the sheet carried no `ZIndex` at all, which
is a zero against that three, so the veil was painted over the whole screen
and the verdict was read through it.

It did not look like a bug, which is the point of recording the arithmetic.
Parchment (224, 212, 176) reached the window as **(125, 116, 94)** and the
lobby button's brass (201, 162, 39) as **(117, 93, 24)** — each within a
unit of what `TABLE_VEIL` at 0.70 predicts when the compositing is done in
linear light, and both a perfectly plausible *choice* of colour for a muted
end screen. What gave it away was that the numbers were predictable at all.
The sheet now carries `ZIndex(Z_SHEET)` and the ladder is asserted rather
than merely written down. Re-photographed after the fix, the same two
patches read **(215, 200, 163)** and **(201, 162, 39)** — brass to the unit,
and parchment a few counts under its own constant because the grain lies
over it — while the felt beside the sheet stayed at (14, 18, 22). The veil
is doing exactly what it did; it is doing it to the table only.

### The bar stops whole

`Duel::ending()` silenced the *question*, and the prompt slip is drawn for a
question **or** a refusal **or** a word about the connection — so two ways
back onto the screen were left open, and both of them are answers to a game
that is still being played. A refusal is the engine turning down an action
and there are no actions left, `DuelSet::Input` not running in `Finished`; a
word about the connection is a table waiting for you, and the gateway drops
the socket after `GameEnded`, so a red "the connection to the table was lost"
under "You won" would be reporting a loss that cost the player nothing.

The draw and concede pills were the same mistake one level up. They are the
two controls that belong to no seat, they are both *ways to end a game*, and
they went on being drawn over the end screen at full strength — lit,
hovering under the pointer through `ambience::Feel`, which runs ungated —
answering nothing. `overlay::spawn_menu_row` existed so that "not once the
game is over" was one `if` at the call site rather than an indent around
seventy lines. Measured at the same corner across the same concession: the
pill patch read (54, 61, 68) while the game was on and (18, 20, 29) once it
was over, which is the veiled night sky with nothing in front of it.

The pair is no longer in that corner. AX §4.3 put both of them in the shelf's
right-hand column (`ledge::ways_out`), where the rule is the same sentence
and one line shorter: after `GameOver` the column is **empty**. The corner is
the stack panel's own now, and `MENU_BAND` — the one inset in this client
that was not `EDGE`, stated rather than measured because a stack panel that
discovered the pills by overlapping them would only ever have done so in the
games that have a stack — retired with them.

## The sounds are decided before anything can play them

Every moment worth hearing is named, decided on the edge it happens on,
deduplicated against what the eye is already being shown, and handed to a
sink. `baylee-client-core/src/cue.rs` is the deciding half and
`crates/baylee-client-table/src/sound.rs` is the sink; between them there is a queue
and no audio API anywhere, which is what lets the whole model be tested
without a device and proved by a **read** of `/state` rather than by somebody
listening at the right moment.

### Shared recordings for short effects

The client embeds 29 short stereo WAV masters. The effect sources, edits
and attribution are listed in `NOTICE` and `docs/legal.md`. The table,
Tower and chat map events to clips in `sound::bank`. They share the same
lazy Bevy audio cache and respect the interface volume, device mix, focus
and mute controls. A clip enters the cache on its first audible use. Silent
and headless runs drain events without decoding audio. The existing music
stream, score and soundtrack preferences remain independent.

The table distinguishes a land drop, a spell cast and an activated ability
by their log events. `Cues::note_plays` reads only the new suffix of the
log. Loading an opening snapshot, replaying history or receiving the same
update again must not sound like new play. Counted draws and changes to
creatures use timed sections of the same recording. Their playback limits
and small pitch changes apply per voice. Repeated events share the cached
source. Chat uses one notification per batch and confirms an outgoing line
only after acceptance.

### One event, one cue

The rule the model is built on: *what the eye is shown and what the ear is
told are the same event, answered by the same arithmetic.* A triple block
sends three views a frame apart and `lifeflash` merges them into one `−7`;
`Ledger::note` says whether it started a flash or joined the one standing,
`Change` carries that as `started`, and the ear is told once. Two opponents
losing life on the same view are two numbers on two bars and **one** sound,
because two copies of a sound on one frame are not two sounds — they are one
sound played louder, which is why `Cues::push` deduplicates within the frame.

The number hangs above the life cell and rises towards the top of the window.
Beside a plate that stands at the side of a ring it stands on the plate's
inner side instead, towards the middle of the table: above the cell it would
lie on the player's name and on the edge of a card
(`lifeflash::a_standing_plates_number_stands_beside_it`).

The same discipline decides how a game ending sounds. `interaction::Outcome`
is the five *sentences* the end sheet can write, `Cue::of_outcome` collapses
them into the three *sounds* through `Outcome::won`, and `verdict` is that
same `Outcome` under a language. A table that chimed differently for team 1
and team 2 would be saying something the game does not mean — and a second
reading of `GameResult` is how the ear and the sheet would come to different
conclusions about who lost.

An ending plays alone. On other frames `sound::audible` gives priority
to refusals, time pressure and combat. It selects cues within a shared gain
budget and plays them in event order. The diagnostics still report the full
drained events, including those a muted device never played.

### A cue is a flank, and it can be taken back

Nothing in the model is asked "is it my turn"; it is told "it has become my
turn", once. `Cues` remembers one bit — whether the last question was this
seat's — because the acting seat is re-sent its own question every time
anybody at the table says anything, and a client that chimed on each of those
would be a metronome. That is the backlog's AC1, "keine Frage → Frage".

`Cues::retract` is the other half of the same idea and is why the schedule is
shaped the way it is. The standing orders and the autopilot answer in the
same half-frame that installs a question — `poll_host` → `run_autopilot`,
both in `DuelSet::Sync` — and a question the player never saw is not a
question. Every action goes out through one door, so `Duel::submit` withdraws
the chime; the drain is `sound::play_the_cues` in `DuelSet::Present`, after
everything that could decide on a cue and everything that could answer one.
A player answering a question they *did* hear reaches `submit` frames later,
when the queue no longer holds it, and the call is the no-op it should be.

The refusal cue is gated the way the prompt bar's refusal line is: `!over`. A
game that has ended keeps none of the things that answer a question, and a
refusal chiming over the end screen would be the client objecting to
something nobody can still do.

### What `/state` says

`last_cue` is a flat string — `"MyLifeLost"`, `"YourMove"`, `"GameLost"`,
`null` before anything has happened — written from `Cue::name`, which is
spelled out rather than derived from `Debug` because a `Debug` rendering is
allowed to change and a harness reads this. Conceding an offline duel and
reading `/state.last_cue` is the end-to-end proof that the whole chain is
wired, and it needs no speakers.

`last_count` beside it is the half a name cannot carry: `1` for every cue with
no amount in it, `0` before anything has been heard, and for the counted three
the number the sink was actually given. Drawing three cards and drawing one
are the same `last_cue` and two different sounds, so a harness reading only
the name could not tell a burst from a tap — which is precisely the thing the
counted cues exist to do.

### One soundtrack follows the player

The client plays one recorded soundtrack (18.11.2026) and nothing else. The
fifteen synthesised suites and the two instrument banks that could be chosen
instead left on 22.12.2026, with their settings rows, their samples and the
tools that built them. A settings file that still names a suite or a bank
keeps its volume and its mute and plays the soundtrack
(`music::MusicLevel`).

Every scene plays a recording (`client-core::music::recorded`; provenance in
`docs/legal.md` §5): the sign-in screen the title theme, the lobby and the
deck builder the lobby bed, a game on the table the combat bed, a Tower run's
screens outside a duel (overview, shop, reward and every page while a run is
open: `Place::Tower`) the Tower's bed, each Adventure region its own, and the
three results their endings, played once and then silent until the scene
changes. The loading screen fades the bed out. Beds loop: the head starts
under the tail (title 6 s, Tower 5 s, lobby and combat 4 s). At most two bed
voices sound; a scene change cross-fades with equal power over 1.2 s, an
ending comes in over 0.25 s, and coming back to a bed that is still fading
out fades it back up from where it stands in the music, without a restart.

At a game's epic moments the title melody returns as one of two stingers cut
from the title recording. `music::direct` decides it from the screen and the
`PlayerView` alone: on the rising edge of a board that reads lethal, a player
about to lose or the game's epicness at its top, the epic stinger, each of
those causes once a game (a stalled board reads lethal anew every turn); on a
big spell at high tension or this seat's own attack on a player at low life,
the call. Never in a game's first 20 seconds and at most once in 45; an edge
inside either is dropped, so a quiet game hears none and one lethal swing
exactly one. While a stinger sounds the combat bed ducks by 7 dB (80 ms down,
1.2 s back); stingers play only at the table.

One persistent `AudioPlayer` pulls one endless stream (`music::Tune`). It
spawns at zero gain after the first visible frame, and its gain envelope then
brings the music in at the player's level; volume, mute, background silence
and the priority cue's duck all act on that one player, and a silent player is
paused rather than decoded at volume 0. The Opus decoder allocates, so a
worker thread decodes into a fixed ring of about 170 ms that the audio thread
only reads; that ring is also how late the music answers a scene change. Which
recordings sound at one moment and how loud each is, `music::desk` decides for
every build, from plain data (`music::track`): a player tells it how far each
voice's track is and does what it says.

A browser is the other player (23.12.2026, `baylee-client::music::page`). Its build
holds no recording, because they are 25 MB: they lie beside the page
(`assets/music`, laid out by `cargo dev web-staging`, without Adventure's), and
the browser itself fetches one when it is first to be heard and decodes it as it
plays, so no long frame of the page's one thread is a gap in the music. Nothing is
fetched before the player's first press, which is when a browser lets a page
sound, nor while the music is off. A hidden tab plays on like a window in the
background, or falls silent where the settings say so. While a recording is still
to come (`music::loading`), the music's row in the settings says so. Rows and
levels are the same in every build.

`POST /music` of the harness plays any scene by its name.

## The zone browser is a dialog, which is a different material

`docs/proposals/redesign-proposal.md` §1.3 draws the line and §6 applies it:
**parchment is a sheet you read from, a panel is a place you work in.** The
browser was parchment, and a grid of ten card columns, on the argument that a
graveyard is something a player *reads*. It is not — §6 puts a checkbox, a
tally and a Confirm on it, and that is work — so it is a dark panel in its
own warm near-black (`palette::DIALOG` and the four inks beside it; the HUD's
older `PANEL` is a cool near-black and is the one surface in this client that
was never on a candlelit table).

What is in it is a **list by default, and a grid on request**. A row is a
checkbox, a thumbnail, the name, the cost in pips, the type line and a badge
saying which pile it is in. The chosen row goes **candle** — a wash rather
than a fill, because a chosen row is still a row being read — and never the
teal §1 retires; `the_dialog_says_nothing_in_teal` reads the file back.

The list is the default because **choosing is reading**: a fetchland offers
the whole library, and which of ninety lands is answered in the type line and
the cost, which are words. A grid answers "show me more at once" by growing
sideways, which buys nothing for those three facts — they fit in one measure
and everything past it is blank — while a list grows down, which is where a
hundred cards are. That argument used to end with the grid deleted, and it was
one step short: *not every opening of this panel is a choice*. A player
tapping their own graveyard to see what is in it is browsing, and browsing a
pile of cards is what a grid is for. So `browser::ViewMode` is three shapes
for the same rows — `Detailed`, `Large`, `Grid` — chosen by three icon
segments at the right end of the controls row, and the sideways axis is a
click rather than a refusal.

Only the name gives way on a `Detailed` row. Where the sheet is too narrow for
a name of twenty characters with the type line beside it (`tray::type_beside`,
a window 1280 wide with the stack open), the type line stands under the name
in the same row height.

Three things fix those three shapes, and none of them is a taste. **The
picture has one size.** Card art is fetched at `ArtSize::Small`, 146 × 204
device pixels, so a 73-logical-pixel card is one texel to one pixel at
scale 2 and the next size up costs eleven times the texture — a hundred-card
library at `ArtSize::Normal` is 133 MB against a 96 MB budget on a phone. So
the large row's thumbnail *is* 73 and a grid tile grows to at most 100, and
no view asks for a different image than the row it replaces: switching shape
costs no fetch and no VRAM at all.
**The grid packs at that floor and grows into the gaps**, never into the
picture (`browser::grid_across`, the same rule `seatbar::Density::for_length`
uses on a mat): as many tiles as fit at 73, then shared out to fill the
measure. What is shared out is the **tile** and not the picture in it, which
is the one piece of this arithmetic that has already been wrong once: a tile
is `TRAY_TILE_CHROME` wider than its art — the focus rail on both sides and
the air that keeps the picture off it — so packing pictures and then drawing
each of them eight pixels wider puts every full row over its measure by a
whole tile, which `bevy_ui` answers by wrapping the last one onto a line of
its own. A zone holding two cards cannot show that and a graveyard always
would. The sheet's own `MIN_W` guarantees three columns, and three is exactly
the count at which the 100 cap can still be reached: the grid draws its
widest pictures in a ten-pixel window around a 380-pixel sheet and packs at
the art's own floor at every width above it. The two tests say which of them
checks which — the tray counts the widths where the cap binds, and the core
test holds `grid_across` at a measure narrow enough that it binds outright.
And **the sheet's arithmetic stays the detailed row's**: `TRAY_ROWS`,
`DEFAULT_H` and `MIN_H` describe the panel a player opens, so changing view
changes the flow inside it and never the rectangle it stands in.

What each shape drops is the interesting half. The **large** list loses the
type line and nothing else — it was the widest fixed column, and at 73 pixels
a frame's colour and a creature's silhouette are legible off the art itself —
and puts the name (one step larger, with the cost beside it) over the pile
badge on a second line. The badge stays because a merged multi-zone list is
the whole reason it exists. The **grid** writes nothing at all: a name under a
73-pixel column clips on most of the pool, and the hover preview already says
which card this is in full. What a tile still has to carry is the two things
a picture cannot say for itself, and they are the same colour at two
geometries — chosen is the art's own edge going candle, focus is a rail
standing outside the tile — so a tile that is both reads as two concentric
rings. An ordering's place number is the list's own candle disc moved into the
tile's corner, because a player who changes view mid-ordering must not have to
learn the mark again. Tiles run in one flow under a single ticked tab and in
headed runs when several are ticked, which needs no regrouping: `BrowseZone`'s
`Ord` *is* the tab order and `Browser::rows` already emits zone by zone in it.

An **arrangement** (`Pending::Arrange` — "put them back in any order", "the
rest on the bottom in any order") is answered by *moving* cards rather than
naming them, and `client-core/src/arrange.rs` is the whole model. It starts
as an answer — every card in the first pile that can take them all, in the
order they were offered — so a player who is content sends at once, and no
card can go missing from the answer on the way. A tap takes a card up (the
candle edge, because held is what `is_selected` means here); the next tap
puts it down in front of the card tapped; the same tap again lets go of it
where it is. The number in each tile's corner is its place in its pile, top
first, and the rows stand in that order, because a number and a position
that disagreed would shuffle under a player's pointer. The keyboard has the
same three gestures and one more: the focus keys walk the cards, the tick
takes one up and puts it down, and while a card is held the cursor keys
nudge it one place along its pile or to the end of the pile above or below —
the move a pointer makes by tapping the neighbour. `Esc` lets go of a held
card before it undoes anything, and only a second one puts every card back.
A choice is re-sent whole with every view, so `Interaction::new_keeping`
keeps a half-built arrangement when the same seat is asked the same cards
into the same piles again.

The sheet draws an arrangement **pile by pile** in every view — a heading
naming where the cards go and how many are there ("Unter die Bibliothek
(1)"), the pile's cards, then the pile's **end**. The end is a control only
while a card is held that could go there (`Arrangement::can_place`), and a
tap on it puts that card last in the pile: a tap on a card puts the held one
*in front of* it, so without the end the last place of a pile, and every
place in an empty one, were reachable from the keyboard alone. With nothing
held an empty pile still shows its end as a quiet "Leer", so a scry's bottom
reads as somewhere to put a card before anything has been put there. The
place numbers restart in each pile, the graveyard's pile carries none (its
order is not the player's), and the sort control is not drawn: the order on
the sheet *is* the answer and `Browser::rows` sorts it by nothing else.
`TrayRevision` holds the arrangement itself, because neither `selected` (an
arrangement keeps no picks) nor `aim` (a position a nudged card can keep)
sees every move.

The mode lives in `ClientSettings` beside the sheet's rectangle, and its
reader is hand-written for the reason `Keymap`'s is: the store is
`from_str(…).ok().unwrap_or_default()`, so a view mode retired in a later
build would refuse the whole file and take that player's sheet placement,
their language and their remembered username with it. An unknown name reads as
the default instead.

The footer is two buttons and both of them send what `PromptAction::Confirm`
sends. **Confirm is lit only when the answer is complete, and Cancel is drawn
only when the minimum is zero**, which is `Interaction::bounds` answering both
questions: there is no cancel action on the wire, so a question that will take
an empty answer is answered by *sending* one and a question that will not has
no way out to offer. Cancel is not Confirm with different words, though —
`Interaction::cancel` clears the answer first, because a player who ticked a
card and then changed their mind must not have that card sent under the word
"Cancel".

Two sizes are derived from all of that rather than chosen. `TRAY_PANEL_W` is
**one row** — the fixed columns plus a measure for the name and one for the
type line — and `Placement::DEFAULT_H` is the chrome plus eight rows **and a
half**, the half being what says the list continues without a scrollbar. The
grid before it was cut to four *whole* rows for the opposite reason: most of a
fifth row of cards was space nothing could ever be put in. `MIN_W` and `MIN_H`
are the same arithmetic at the floor — ten characters of name, and two whole
rows.

**The dialog is drawn on a revision of its own**, and that is the answer to
the owner's second report about it: *„Das Zonen-Dialog ist noch sehr instabil!
Beim Hover flackert alles"*. `HudRevision` carries `hovered`, so the overlay
tree is torn down and written again on every pointer move that changes which
object is under the cursor — and the dialog is a hundred rows that the pointer
moves *across*. What a player sees is the row they are reaching for going out
as they reach it: the replacement is a new entity whose `Feel` starts at
`warmth: 0`, and picking needs a frame to send `Over` to something that did
not exist when it last looked. `tray::TrayRevision` counts what the dialog
actually draws from — the `BrowserGate`, the snapshot, what is ticked, where
the keyboard is standing, arrivals, the text-face latch, the window — and no
hover at all, because the dialog reads none: `Feel` lights a row through
picking frame by frame with nothing rebuilt, and a row's focus ring is
`Interaction::aim`, the keyboard's row rather than the pointer's. The
placement is deliberately not in the gate either; `input::tray_drag` writes
the panel's `Node` directly so that dragging the sheet does not rebuild it.

**A tick still rebuilds the rows, so the rows hand their warmth on (report
11, 12.10.2026).** What is ticked is in the gate, as it must be, and so the
row just clicked — the row under the pointer — came back as a new entity at
`warmth: 0` with no picking state: it went dark and lit again on every
choice, and a tile shrank and grew back. Measured at a twentieth of the
clock: the clicked row read `(89, 61, 27)` right after the click and rose to
`(111, 76, 31)`; now it reads `(110, 75, 31)` on the first frame. `sync_tray`
writes each row's `Feel::warmth` and `PickingInteraction` into `TrayCarry`
before it tears them down, and `tray::carry_the_rows` (after `sync_tray`,
before `ambience::feel`) gives them to the new rows by object. The table's
veil is kept rather than spawned again (a new one stood clear until
`dim_the_table` painted it), and `dim_the_table` runs after `sync_tray`.

**A gate field may not be a projection that throws state away.** Naming every
field closed the hole the sort buttons fell into; it did not close the one a
field's *type* can open. `BrowserGate::filter` was the box's `String`, and the
box draws more than its string — `tray::filter_runs` asks
`TextBuffer::segments` for head, selection and tail and puts the caret bar
between two of them — so every caret move was invisible to the comparison and
the box stood still until the text changed. Measured in the running client on
14.09.2026: `abcdef`, then five `ArrowLeft`s, three of them holding shift,
moved the box by **zero** pixels, and the `Backspace` after them deleted the
**b**, which is the model saying the caret had been standing at 2 the whole
time. The gate holds the `TextBuffer` now, whose own `PartialEq` carries the
caret and the anchor; the type change is its own counter-test, because the
expression that dropped them no longer compiles.

**The builder the gear opens is in the gate too (report 01a2385f,
03.12.2026).** It floats over the sheet (`filterui::floating_popover`) and is
drawn out of the same `Browser`, but the gate held nothing of it, so every
press in it that left the box's text alone — the gear itself when the box was
not typing, "Bedingung hinzufügen…" unfolding its menu, ✕ and "Fertig" —
changed the model and drew nothing until another seat's move rebuilt the sheet
by chance. `BrowserGate::builder` holds the whole `FilterPanel`, as the
drawer's `Naming::panel` already did for the card-name chooser;
`sheet_tests::every_press_in_the_filter_builder_is_drawn` presses all three
and reads what `sync_tray` draws.

It is the **sixth** retained tree and it is *not* a sixth root: the veil
stands at `Z_VEIL` and the panel at `Z_SHEET` with the shelf's `Z_LEDGE`
between them, and a `ZIndex` orders a node only among its own parent's
children — so the two are two children of `HudRoot` which `sync_overlay`
passes over by marker, the same bargain the shelf and the drawer already have.
Wrapping them in one node to make a single root would put the shelf behind the
veil, and the shelf is where the question the dialog is answering is written.
The marker on the outer one is `TrayBand` rather than `TrayPanel`: the sheet
is the rectangle a drag writes and has to stay the inner node, and a sweep
told to keep the inner one despawns the band and takes the sheet with it.

**The sheet is minimised into a tray, and is not closed at all.** The owner
asked for the strip on 19.09.2026 — *"Baue den Tray ein. Die Actions Bar ist
voll, aber an der Actions Bar hängt manchmal so ein Info text. Auf eine
ähnliche Art und Weise ist der Tray so ein Attachement an die Actions Bar nur
rechtsbündig und kleiner von der Höhe her"*, and then the rule that gives it
its job: *"Er wird aber nicht mehr geschlossen sondern in den Tray minimiert.
Demnach ist der Button im Tray immer sichtbar und öffnet beim Klick den Zonen
Dialog."* `hud::ledge::tray` was that strip — the **third** retained
attachment on this ledge after the drawer and the mana pool, hanging off the
same top edge with the same one pixel of overlap, right-aligned where the
drawer is centred, and shorter than the shelf by the four pixels the shelf
spends on breathing room around its own button row. Since #264 its two doors
stand in the bar itself, left of the burger, and the mana pool has its strip
(§"The players' strip, and the bar's right end (#264)").

What changed to make "minimised" true is **nothing about the state**.
`Browser::close` has always kept the ticks, the filter and the placement; the
sheet has always come back exactly as it was left. What it never had was
anything that said so. A window with an `✕` and no taskbar entry has been
dismissed, and the same window with a button still standing on the shelf has
been put down — so the button is the whole difference, and
`Browser::toggle_by_hand` is one method rather than two because there is no
third state to name.

**Four doors, and two of them had been lying.** `G`, `Escape`, the button on
the sheet's own head and now the tray's each decided for themselves whether
the sheet could be put away, and the head's button and `Escape` decided it
wrong: on a sheet a *question* opened they closed it, `Browser::follow`
re-opened it on the very next frame, and both were indistinguishable from
controls nobody had wired — which is what they had looked like for as long as
they had existed. `Browser::may_be_put_away` is the one predicate now. The
head's button is drawn only on a hand-opened sheet, exactly as the resize
corner beside it already was; the tray's is drawn always and **held** on a
question, because a button that is there and does nothing is worse than one
that is visibly not now; and `Escape` falls through to clearing a half-built
selection, which is what a player pressing it in front of a question means.

**The strip is over the sheet, and that rung is a requirement.** A sheet is
placed in a band that stops `EDGE` — twelve pixels — above the hand zone,
which was exactly enough while the shelf was the only thing on that edge. The
tray is seventeen pixels taller than that gap, so a **maximised** sheet covers
more than half of its button, and *"Demnach ist der Button im Tray immer
sichtbar"* was asked in the same breath as the strip itself. So `Z_TRAY` is a
new rung between `Z_SHEET` and `Z_PREVIEW`: the strip is lifted over the
sheet, rather than the band being shortened for every sheet by the height of a
strip that stands at one end of it. It stays under the preview because a
preview describes what is under the pointer and the button is something a
pointer can be over.

**Putting the sheet down is a movement, and so is bringing it back.** The
owner asked for it with the strip — *"Mit minimize Animation (und reverse
Animation)"* — and the shape it needed is the one `sync_drawer` and
`zoom_the_drawer` already use one panel along: `sync_tray` does not despawn a
sheet whose browser has shut, it sets `TrayReveal::closing` and returns, and
`reveal_tray` flies the sheet into the tray and takes it off the tree at the
end. Two details are load-bearing. The gate is on `showing = drawn &&
!closing` rather than on `drawn`, or a standing sheet beside a shut browser
fails the early return on every frame and the body despawns the thing that is
still moving. And the despawn is in `reveal_tray` and not in `sync_tray`,
`.after` it, because a sheet reopened on the frame its `t` reaches 1 would
otherwise be despawned by one system and rebuilt by the other in the same
frame.

What travels is a `UiTransform`, and where it travels to is arithmetic rather
than a guess: `ledge::tray::zones_button_centre` derives the button's middle
from `root_node`'s own numbers, the panel's middle is read off its `Node`, and
the scale falls to 8% — not the button's own 2.4%, at which the last third of
the movement is a dot sliding along the shelf rather than a sheet arriving.
`the_sheet_is_aimed_at_the_button_the_layout_actually_draws` reads the layout
back out of the node instead of restating it, because nothing in a running
client would notice the two disagreeing.

The veil goes with it, and that is what made `TrayVeil` necessary. `TableVeil`
is worn by two surfaces — this dialog's and the end screen's — painted by one
system on purpose, and the dialog's teardown used to despawn every one of
them. It could not tell them apart, so a game that ended while anything about
the dialog changed lost its darkening and `dim_the_table` had no node left to
paint. Now the dialog owns a marked veil, tears down only that, and the veil
outlives the browser being shut so that it can fade while the sheet is in the
air.

**The maximise button moved into the head, and it is a move rather than a new
control.** *"Der maximieren Button wandert neben den minimieren Button"*, and
the gesture it names already existed: a press and a release on the resize
corner that travelled less than four pixels between them. It could not be a
`Pointer<Click>` — a resize *ends* over the corner, because the corner travels
under the hand, so every drag would have fired one — and it existed at all
because the corner drew a `⤢`, which is an argument from a mark rather than
from a control. The mark and the gesture both moved; the corner now wears a
double-headed diagonal arrow and does one thing. The button joined
`tray_drag`'s press-exclusion list beside the minimise button and the zone
tabs, which is the third time that list has grown with the header.

It is animated as well — *"Das Maximiere und reverse soll auch schön animiert
sein"* — and what travels there is the **rectangle**, not a transform.
`Placement::lerp` is written into the `Node` on every frame by
`input::glide_the_sheet`, so the sheet is re-laid-out the whole way across and
its rows stay rows; a `UiTransform` stretched from 1020×738 to the band's
shape would carry the type column, the thumbnails and the row heights with it
and arrive as a distorted picture that snapped straight at the end. The store
holds the **target** from the first frame, which is the same split
`input::tray_drag` already keeps and the reason `write_placement` exists: a
rebuild mid-flight has to land where the sheet is going.

**The sheet opens wider, and the height is what did not move.** *"Der Zonen
Dialog bleibt wie er ist, er soll nur etwas größer werden"*, and the
arithmetic decided which axis. Measured at the 1728 × 1052 window this was
asked on, the band is 1728 wide and 837 tall: the sheet was taking 52% of the
one and 88% of the other, and a list has no size between two halves of a row
— the next stop up is a ninth and a half at 808, which is 96% of that band and
the dialog-reads-as-a-screen that `DEFAULT_H` has refused twice. So
`DEFAULT_W` went 900 → 1020 and `DEFAULT_H` stayed, with all 120 new pixels
reaching the two columns that carry words.

Reading those two constants side by side found three sentences that had gone
stale without a test noticing, which is worth recording because each was
invisible in the same way. `DEFAULT_W`'s doc opened "One row wide — what
`TRAY_PANEL_W` in the renderer computes", and the sheet had been 198 px wider
than a row since it went 702 → 900 with nothing written down; the seam's test
is a **floor**, and 900 passed it by not being the number the prose claimed.
`DEFAULT_H`'s said "seven rows and a half" and so did `TRAY_ROWS`' own doc,
with `8.5` written directly underneath it — the zone tabs moving into the
title row handed 30 px of chrome back and the sheet spent them on the row it
had just given up, which is the opposite of what both paragraphs said. In
every case the *constant* was right and the test read the constant.

**The mana pool is the same strip on the other side.** *"Der Manavorrat soll
auch ein repositioneng bekommen. Es soll symetrisch zum Tray aussehen nur auf
der linken Seite"* (19.09.2026), so `ledge::strip_node` is now one function
and both attachments spawn it — the four numbers that decide a strip's shape
(height, the pixel of overlap with the lip, the corner and the inset) live one
level up from either, and the whole of the difference is which side is
`EDGE` and which is `Val::Auto`. A copy in the second file would have been
symmetric on the day it was typed and only then; a strip one pixel taller than
its twin is visible at a glance, which is exactly the kind of drift a shared
constant is cheap insurance against.

What moved is *which* sweep it has to survive, and that is the half worth
writing down. The pool has always been retained — a mana that arrives is drawn
arriving, and the shelf's own children are despawned on every sentence, so an
entry that came and went with the question could never be seen to pop. It was
a retained child **of the shelf**, exempted from `sync_ledge`'s rebuild by
marker; it is now a child of `HudRoot`, exempted from `sync_overlay`'s sweep
by marker, which is the bargain the drawer and the tray already had. The
argument did not change and the node it hangs from did.

It stands at `Z_TRAY` with the tray rather than at `Z_LEDGE` with the drawer.
That is a judgment by symmetry with an argument of its own: a maximised sheet
reaches across the whole band, and the mana a player is holding is most worth
reading exactly while they are spending it — which is when a zone dialog may
well be open in front of them.

**It grows out of the shelf and folds back into it**, rather than being put
on the screen and taken off it. `StripZoom` is the tray's own pair one level
down — a `t` and which way it is going — and `grow_the_pool` is the only
thing that touches the strip's `Visibility`: it shows it on the first frame of
an arrival and hides it on the *last* frame of a fold, so the strip is never
taken away around a movement of its own that has not finished. The anchor is
the one number that is not the drawer's: `motion::from_bottom_left`, because
a node pinned at the left margin that shrinks toward its own middle slides
right as it grows, and the pool would arrive sliding out from under the
sorting buttons instead of out of the shelf.

Photographed with the clock stopped (`/pause`, then `/step` a counted few
frames at a time), the arrival is 52 physical pixels tall on its first frame
against 60 at rest, and 210 wide against 239 — 0.867 and 0.879 against the
0.88 `ZOOM_FROM` asks for. The two numbers that do **not** move are the point:
the left edge is at 24 and the bottom at 1701 in every frame of both
movements, where the drawer's `from_bottom` would have started the strip 14 px
to the right of where it ends.

That movement is also where the harness's still clock stopped being free.
`bar_of` runs with no time in it, which is right for everything that is a
layout and wrong for anything with two movements in series: the strip cannot
start folding until the last pip has finished fading, and a pip fades on
`delta`. Written without advancing `Time` the fold test read as a test,
passed, and asserted nothing — it survived a `grow_the_pool` that hid the
strip the instant the pool emptied, which is the exact fault it was written
for. It walks the two movements through in order now, each with the clock
pushed past its own span.

**The hand's sorting buttons took the shelf's left column, and got smaller.**
*"Dafür verschiebe die Hand Sorting Buttons in der Actions-Bar ganz nach links
und mache sie etwas kleiner"*, which is the other half of the same request:
the pool's 365 px of reservation left the shelf with it, the tools moved from
`LEFT_RESERVED` to `EDGE`, and `TOOL_H` is `BUTTON_H` less the eight pixels
that make a row of standing preferences read as quieter than a row of answers.
`LEFT_RESERVED` is gone and `tools_reserved(window_w)` is what `arrange` is
fed — 296 at a window wide enough for all five buttons and 128 at one that
cycles through them, against 675 and 510 before. The left neighbour is a third
of what it was, and every pixel of that goes to the question in the middle.

The reservation stayed a reservation and stopped being a refusal. §2.3 will
not centre the question between its neighbours, so that it does not move when
a mana pip arrives; the pool's contents changed *inside* one question and a
reservation that followed them would have undone that one level down. The
tools' width changes with the interface language and with whether the window
is wide enough for five buttons, neither of which can move while a question
stands — so reserving the wider language is caution here rather than a
requirement.

**The two ways out became a burger, and its panel is the fourth retained
attachment.** *"Aus den zwei Buttons rechts wird ein Burger Menü. Es geht auf
und dort ist ein schönes Menü (animationen zum auf und zu gehen etc.), hier
kommen noch mehr Buttons rein, aber erst Mal die Zwei nur und eine
Versionsanzeige+build des aktuellen Clients"* (19.09.2026).
`hud::ledge::menu` is the panel; the burger is a `BUTTON_H` square standing in
the shelf's **right column**, where the two labels used to be.

That column and not the tray's strip, which was the one decision in it. The
shelf's left column already holds the hand's sorting buttons and the two
strips hold the game's own state — so a column is where a *player's* controls
live, a strip is a door to something the game is holding, and the middle is
the engine's question. Hanging the burger off a strip would have made the two
strips asymmetric in kind on the day they were made symmetric in shape, and
it is the further of the two readings of *"die zwei Buttons rechts"*.

What it is worth is `RIGHT_RESERVED`, **222 px down to 40**. The old number
was "Remis anbieten" beside "Aufgeben" — measured, and paid on every window at
every question, because §2.3 reserves what the neighbours take whether or not
they are drawn. An armed concession is wider than both buttons together and
was drawn alone for exactly that reason; that knot is not smaller now, it is
**gone**, because a 28-pixel square is the same width whatever it is about to
say. The corresponding rung in `client-core`'s own `arrange` tests keeps 222
as a historical worst case, the way `LEFT` kept the mana pool's 365.

**It grows out of the corner its own button is in**, which is `grow_the_menu`
and `motion::from_bottom_right` — the mirror that file predicted when the
pool needed `from_bottom_left`, written out under its own name rather than as
a signed parameter, because a caller gets a sign backwards and does not get a
name backwards. `MenuZoom` is `StripZoom` one level down again and `sync_menu`
never despawns the panel: it writes `closing` and lets the fold finish.

The panel is retained for an argument **neither strip has**. The concession
takes two presses, the arming press changes `LedgeRevision` and rebuilds the
hand's shelf and its columns — so a panel that lived among them would be despawned between
the two presses of the one decision in this client that has no undo. The
second press would land on a button built half a frame earlier, at a position
nothing guaranteed was the same.

The version line is `baylee_build::short()`, the same string the lobby draws,
and it is what fixes `MENU_W`. The first draft was sized against the widest
row label and was six pixels too narrow: a label is bounded by the phrase
table and a build string is not — `0.1.0+build.1042 (d17af60d08)` grows a
digit per thousand builds and seven characters when the tree is dirty — so
the test bounds the panel over the worst shape that string can take, and then
asserts the real one is no longer than that shape.

`Esc` gained a rung between the preview and the zone browser, and a press
anywhere outside puts the menu away (`close_the_menu_on_a_press_outside_it`).
That system spares the panel's lineage *and* the burger, and the burger is
why it needs a list at all: a press and a click land on different frames, so
the press would shut the panel and `menu_click` would re-open it a frame
later, leaving a button that looked busy and did nothing.

Photographed with the clock stopped, three frames into the arrival the panel
is **552 physical pixels wide and 239 tall**, against **544 by 236** at rest —
and its right edge is at 3431 and its bottom at 1700 in both. So the corner
its button is in holds still to the pixel while the panel comes out of it, and
544 is exactly `2 · MENU_W`, which is what says the thing measured is the
panel. The 1.0147 it is drawn at there is the **overshoot**, not an
unfinished arrival: `opening(3/60 / 0.16)` is 1.0142, and `ZOOM_BACK`'s whole
point is that the curve passes 1 and comes back.

Two things about measuring it are worth more than the numbers. The first
attempt matched on the panel's ground colour over a loose window and got 871
wide with its right edge at 3395 — the hand's shelf has that same ground, so
what came back was the shelf, and it was committed before anyone held it
against `2 · MENU_W` or against `2 · (1728 − EDGE)`. Either check would have
refused it in one line, and one of them was already contradicted out loud: the
same reading said 0.986 while the narration beside it said the overshoot was
visible. And a **whole-window** diff cannot stand in for the tight crop:
`/pause` stops `Time<Virtual>`, which every movement here reads, but a
shader's `globals.time` runs off the render clock — measured, the felt away
from the panel differs by up to 52 levels between two frames separated by a
`/step` — so a diff of the window answers "everything moved", and a threshold
under that floor quietly reads the noise as the thing.

**Writing it found that the sweep's exemptions were held by nothing.**
`sync_overlay` spares six markers under `HudRoot`, and taking the tray's, the
pool's or the menu's condition out left all 27 tests in `hud::overlay`
passing. The reason is that the sweep leaves no hole behind it: a strip
despawned there is spawned again by the branch that rebuilds the root, on the
same frame, so the count is one either way and the picture is right on the
next frame. What is actually lost is the `StripZoom` or `MenuZoom` that was on
the **old entity** — a movement stopping dead mid-flight, not a node
disappearing, which is the one symptom a count can never see. The test that
reads as though it covered this checked the shelf and the drawer by identity
and the three strips not at all; it is
`the_shelf_and_its_attachments_outlive_a_rebuild_and_nothing_else_does` now,
checks all five, and fails for each of the three exemptions taken out.

The strip's icon is an archive box and deliberately not the layer-group a
seat bar draws for a library: two identical icons on one screen meaning two
things is worse than a less obvious one meaning its own, and what this dialog
shows is the cards a game has put *away* — graveyards, exile, the command
zone, the stack. The head's button draws a window's bottom rule rather than
the `-` the drawer's stepper spends on arithmetic. Both codepoints were read
out of the shipped icon font's own cmap and rasterised before they were
written down.

**A place you work in is a place the keyboard is already in.** The filter box
takes the keyboard as the panel opens (`input::browser_takes_the_keyboard`)
and gives it back on `Esc` or `Enter`, after which the sheet can stand open
through a turn with the letters at the table again. It was the other way
round — the box took the keyboard only on a click — and the owner found the
cost the first time they used the search: fifteen of the twenty-six bare
letters are bound actions, so a term typed into a freshly opened panel was
fifteen keystrokes fired at the game. One of them is `T`, which latches the
text view on and **persists it**, which is why the report came back as *"Alle
Karten sind falsch rum"* a session later rather than as anything about
searching. `K`/`B` and `Y`/`N` are worse and quieter: they reach the engine,
and there is no undo.

Three details hold it. The keystroke that *opened* the panel is not a
keystroke for the box — `G` opens the sheet on a frame where nothing reads the
message queue and a `KeyboardInput` outlives its frame, so `keyboard` advances
its reader past whatever is standing on the frame the box gains the keyboard,
or the panel opens with `g` already typed into it. The shell refuses to take
the keyboard at all where the platform owns its own typing (a phone's
`<input>` is raised by a tap and by nothing else) or while an ordering is
being made, which draws no filter box. And `Browser::start_typing` promotes
only a sheet that was **shut**: writing `Opening::ByHand` over one a question
opened would set `answers_here()` false and kill that question's own keys on a
dialog still standing, which is what clicking the filter box did to a search
prompt for as long as the box could be clicked.

**A zone tab is a box to tick, and the boxes are the title bar.** The owner
asked for both on 14.09.2026 — a checkbox at the start of each zone's name so
that ticking several *merges* them, and the chips moved up into the title row
with the word "Zonen" dropped, because the chips say what the panel is better
than a label repeating the name of the thing that was just opened. So
`Browser::tabs` is a `BTreeSet` and **the empty set is what "Alle" means**:
there is no fourth state to remember, unticking the last pile lands back on
everything instead of on a panel showing nothing, and `Browser::shows` is the
one place that meaning lives. It is a `BTreeSet` and not a `HashSet` because
`BrowseZone`'s `Ord` *is* the tab order, and a set that iterated differently
each run would be a second opinion about it. Two rules keep a tick honest: a
tap on a pile and a reveal **replace** the ticks rather than joining them — a
reveal merged into a graveyard is a reveal nobody can find — and a tick does
not outlive its pile, so a graveyard that empties takes its own tick with it.
Tabs in the title row means the row is also the drag grip, which is settled
the way the minimise button already settles it: `input::tray_drag` lets the
specific control claim the press before the row it stands on.

Every zone tab says how many cards are in it, in brackets, which is not
decoration: `bracketed` is what greys a run, so `Graveyard (12)` draws as a
name with a grey aside and reads as one. It is also the only thing the
deleted pile-chip strip said that nothing else on the sheet did — and the
dialog keeps the rule in its own two inks (`dialog_text`), rather than
borrowing `slip_text`, whose aside grey and warm letter-shadow are both about
lifting ink off parchment.

**The tabs are grouped by seat, and they wrap.** The row was one line cut at
the sheet's edge: at four seats the last seat's piles were tabs nobody could
reach, and a pile's name said whose it was only by a word in front of it
(played 12.11.2026; the owner asked the same day for a dialog that is
"thought through and complete"). "All" and what no seat owns (a reveal, the
stack, a battlefield a question asks about) come first. Then every seat is a
group, the viewer's first and the others in turn order: its name once, a tab
for each of its piles that holds a card, and two numbers, the cards in its
library and in its hand. Those two are numbers and not tabs because nobody
may look through them (CR 401.2, CR 402.3), and a seat whose piles are all
empty is still there with them, so the sheet says where every card at the
table is. A group never breaks: it goes to the next line whole
(`TRAY_SEAT_GAP` between groups), the title row grows by that line and the
list gives it up, and the minimise button stays on the first line.

**The sheet moves and resizes, and remembers where it was put.**
`browser::Placement` is a rectangle inside the *band* — everything between the
window's top edge and the hand bar; it used to start under the phase rail, a
hundred and ten pixels down — in logical pixels rather than fractions of it,
because the grid inside is cards at a fixed size and a sheet that scaled with
the window would show a different number of columns on every screen. `fit`
shrinks before it moves (a sheet moved first can be pushed off the far edge
by its own width) and never writes itself back, so a window briefly dragged
narrow does not overwrite where the player put it. The geometry lives in
`ClientSettings` and not `Preferences`: it is a fact about this screen, not
about the account.

**A sheet a question opened is not furniture, and reads none of that.**
`Opening::ForChoice` is the client's own doing — it arrives with the question
and is taken away with it — so `Browser::placement` centres it on whatever
window it meets and `input::tray_drag` refuses to move it. Both halves are
needed and the writing half is the one easy to miss: the remembered rectangle
that sent the dialog to the left third of a window was 854 wide at `left:
437`, which is *centred* in a 1728-pixel band and 164 pixels left of centre
in the 2056-pixel one it was drawn in. `fit` clamps a rectangle inside a band
and has no opinion about the middle of it, so a sheet placed by one window
kept that place in the next. A drag that still wrote to the store would put
the panel back there a rebuild later, and would leave the *hand-opened*
sheet standing somewhere nobody chose.

The same opening pins the tab. `Browser::locked` is beside `tabs` rather than
inside it because the two answer different questions — `tabs` is which piles
are showing, `locked` is whether the player may change that — and it is
decided by
the **offer** and never by the prompt kind: every id in
`Interaction::selectable` living in one `BrowseZone` pins that zone, and an
id on the battlefield or in hand pins nothing, which is right, because a
question answerable by clicking a permanent must not lock the sheet to a
pile. A pinned tab is drawn without `Button` or `Feel` and with
`Pickable::IGNORE`: a control that lights under the pointer and then refuses
the click is worse than one that never invited it.

A `ForChoice` sheet also draws **no resize corner**. The drag is refused
there, so the handle would be a control that lights under the pointer and
then does nothing — the same rule the pinned tabs obey, applied to the one
piece of furniture left inviting a gesture nobody can make.

**The table goes dark behind a dialog that holds the whole answer**, and
behind no other. `Browser::dims_the_table` is `locked().is_some()` and
deliberately not `for_choice()`: a question opens this sheet whenever *any*
of its answers is somewhere the table cannot show, which is not the same as
every answer being in here. A `ChooseCards` spanning the cards being revealed
and the player's own hand opens the sheet and locks no tab, and a veil over
that question would be darkening the hand the player has to click. A reveal
with no choice attached falls out the same way and is right for the same
reason: cards being shown are not a question.

The veil is one full-window node, `Pickable::IGNORE`, painting
`palette::TABLE_VEIL`. Darkening is the whole of the ask — a veil that also
swallowed clicks would be making a claim the model does not make — so a click
on it falls through to `input::pointer`'s "nothing interactive" branch, which
clears the preview, which is what a click on empty felt has always done. Its
colour is **cold**, and that is an argument rather than a taste: the dialog
is srgb8 (28, 25, 19) and the veiled cloth is (13, 20, 25) — `TABLE_VEIL`
over `tabletop::FELT_CLOTH` at the veil's own alpha — so the two stand
within a dozen levels of each other on every channel and separate on
temperature rather than on brightness. The second number was (15, 29, 26)
while the cloth was green, and the argument it was written for survived the
redesign because it was never about the hue the cloth happened to be: a warm
panel over a cold table reads as two things whatever the table is made of.

The veil used to be the same blue-black the hand bar's own
ground was, and that is no longer true of the ground: the owner asked for a
container on 14.09.2026, and the hand zone is now `frontal`'s cloth in
`palette::DIALOG` — the dialog's own colour, with nothing cool about it. The
veil is over the *table* and the container is the dialog's register, so the
two no longer have to match. The alpha was measured on screen either side of one
`Confirm`, because a `BackgroundColor` composites in **linear** space where
an alpha buys far less darkening than sRGB arithmetic predicts: 0.70 takes
the felt (29, 53, 43) → (15, 29, 26) and a seat bar's ink 173 → 100 — a
little over half everywhere, and everything still legible. 0.60 read as
weather rather than as a table that had been put down.

How far the fade has risen lives in the `hud::Veil` **resource** and not on
the node, and that is load-bearing: the overlay is a retained tree, every
tick of a checkbox rebuilds it, and a fade held on the node would start again
at each of them — a table that flickered while a player chose a card. It
rises and never falls on screen, because the dialog is torn down the instant
it is answered and the veil goes with it; the number still eases back down
with nothing to draw, which is what makes the next question fade in from
nothing rather than snap from wherever the last one stopped.

**One question gets one Confirm, and the dialog's footer is the one that
stays.** `Browser::answers_here` is the single predicate both surfaces read:
the sheet draws its tally and its footer exactly when it is true, and the
prompt slip draws no answer row and no pick hint exactly then. Without it a
player ticking a fetchland's target was shown "Bestätigen" twice on one
screen — once under the rows the answer is made of, once out on the slip —
and had to work out whether the two meant the same thing. They do; §6 of *A
Table You Want To Sit At* says a dialog is a place you **work**, so the
button belongs under the work. The slip's pick hint goes with it for the
same reason from the other side: for a `ChooseCards` it reads "click a card
on the board", and the board is behind a veil with nothing on it to click.

The footer also names the two keys, in the player's own key map: "Space
ticks a row · Enter confirms" (`tray::keys_hint`; QA 06.12.2026, #4, where
`Space` un-ticked the card meant to be confirmed), but not on an ordering,
whose `Space` takes a card up.

The predicate is `for_choice()` and **not** `dims_the_table()` — a choice
spanning this sheet and the hand is still sent from here, there being nowhere
else to send it from, even while the table behind it stays lit. And it is
narrower than the interaction's own `bounds()`, which is what the footer read
before: a graveyard opened *by hand* while the engine asks about the
battlefield is not that question's dialog, and grew a tally and a Confirm for
a question none of its rows could answer. Nothing else on the sheet narrows
with it — a row is drawn as selected because it *is*, whoever draws the send.
The keyboard is unaffected either way: `Action::Confirm` reaches
`Interaction::confirm` in `input::answer_the_question` and has never been
gated on a drawn button.

`hud::Z_STACK` through `hud::Z_PREVIEW` are the six numbers that order is
written in, in one place, for the reason the seat bars gave: a `ZIndex`
orders a node only among its own parent's children, so these mean something
only against each other. The prompt slip stands *above* the veil — dimming
the sentence that states the question would be the veil contradicting itself
— and the hover preview above the dialog, because a card held up to the
light is held over whatever raised it. They order nothing outside `HudRoot`:
bevy sorts root nodes by `(GlobalZIndex, ZIndex)` and only then walks each
subtree, so the seat bars are wholly below all six and the departing card,
the ability sheet and a life flash wholly above them.

Two things about the mechanics are worth knowing before touching them. The
drag is a `Pointer<Press>` that records *what* is held plus a per-frame read
of `Window::cursor_position`, **not** `Pointer<Drag>` — the duel HUD is a
retained tree rebuilt on every snapshot, hover and selection, so a drag chain
bound to the header entity dies when that entity is despawned mid-gesture
(the lobby can use the gesture because its tree is not rebuilt per hover).
And the geometry is kept *out* of `HudRevision` for the same reason from the
other side: a rebuild per pixel of a drag would make the sheet unusable. The
system writes the sheet's own `Node` and the in-memory settings; only the
release touches disk.

`HudRevision` did gain the window's logical size, which nothing in it
followed before — a HUD built for one size simply stayed that way through a
resize, latent everywhere the overlay reads `windows` and not latent at all
once the sheet is placed from a band whose height is the window's.

A drag cannot be proved through `dev-control`: `/pointer` presses and
releases in one call, so there is no frame in the middle with the cursor
somewhere else. `input::dragging` proves it headlessly on the sheet's own
`Node` instead. That test also found the first reason a test must not reach
the settings store: releasing the pointer wrote the developer's real
`~/.config/baylee/client-settings.json`, moving the sheet in their own client
by the delta the test had invented. The store is now shut in every test
process (§"In the browser", "Only the player's client opens that store").

The diagnosis is the part worth keeping. Reading the HUD for a full-screen
node that might be swallowing the ray found nothing — `HudRoot` has carried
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
(the owner, report 01a2389b, 02.12.2026, on "Passen", where the echo passes
the next window too). `crate::chatter` drops the echo before anything can
read it: `drop_chatter` filters bevy's `PointerInput` in `First`
(`PickingSystems::PostInput`), after the backends wrote it and before
`pointer_events` turns it into `Pointer<Press>` and `Pointer<Click>`, so
`ButtonClick`, `pointing::pointer`, every observer and the lobby's
`Pressing` see one click without knowing why. A mouse press less than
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

## Settings, and what belongs to whom

Two stores, split on one question: is this about the *player* or about *this
screen*?

`baylee_client_core::prefs::Preferences` is the player's — the keymap, the
phase rail, and the `AutoRules` switches. It follows the account: the client
`PUT`s it to the gateway (`docs/protocol.md` §"Client preferences"), which
keeps it as an opaque blob because knowing what a keymap is would mean
linking the client's brain. `crate::prefs::Prefs` holds it, and every change
goes through `Prefs::edit`, a borrow that marks the value dirty when it is
dropped — a `pub` field would let one caller forget, and the symptom would be
a setting that survives until the next restart and then silently reverts.
Writes are debounced, so dragging a slider costs one request rather than
twenty.

**The shipped defaults are a round an account takes once.** A fresh account
starts on the owner's own stops and automation, read off his account on the
live server on 12.11.2026 (`RailPreset::Standard`, `AutoRules::default`), and
by his word of that day the open betas' start (`0.2.0-beta.o1`) puts every
existing account there too. `Preferences::defaults_epoch` is the mark, stored
with the account, and `Preferences::adopt_defaults` brings an account below
`DEFAULTS_EPOCH` to it: the stops and the `AutoRules` go back to a fresh
account's, the mark is written, and nothing else moves. It is keyed to that
number and not to the client's version, so it happens once per account, not
once per device or per update. `Prefs` calls it wherever a copy becomes the
truth (this machine's file at start, the gateway's answer, Central's restore)
and, where it changed something, writes the account at once; a device that
finds the mark leaves the player's rail alone, and a client from before the
mark carries it through as a key it does not know.

The rail on that screen has four **presets** above it (`RailPreset`), and they
are buttons rather than a mode: a preset writes twenty-four buttons and then
has nothing more to do with them. Its chip is drawn lit only while the rail
still matches, so the first correction by hand puts every chip out and none
goes on claiming a rail the player has since edited. Which rows
`Competitive` keeps as stops is a rules question rather than a taste one — see
`docs/keyboard-map.md` §Automation for why a declaration step can never be one
of the skipped ones.

**A button has three orders** (`RailStop`, report 01a23872, 03.12.2026): skip
(dim), stop (lit), and a hard stop (red), which holds even while the client is
skipping ahead for the player. Every press of a rail button, on the table, by
keyboard or on this page, goes through `PhaseOrders::toggle` and moves it on:
skip, stop, hard stop, skip. In `automation::auto_answer` a hard stop takes the
autopilot (`Tab`, `⇧Tab`, "Skip turn", the declined attack included) and
`skip_opponent_turns` off that window, except in the window the autopilot was
pressed in (`AutoPilot::pressed_in`): that press was the answer to it. One
answer still outranks it, `pass_when_nothing_to_do` on a window with nothing
to answer with, and it cannot reach an `F6`/`F7` hold, which the engine keeps
without asking. The table washes its tile and
bar in `palette::DANGER` instead of `SEAT_STOP`, and this page rims its chip
red (`controls::hard_chip`). The pair is stored beside `skip` as `hard`, read
only where `skip` is off and left out of a blob that has none: a client from
before it reads a hard stop as a stop, and drops it when it saves the
account's preferences, after which it is a stop.

**The shelf's two switches** (owner, 15.12.2026; `docs/keyboard-map.md`
§"The shelf's two switches"). While this seat is not being asked, the
answers' row holds *Auto-pass turns* (`skip_opponent_turns`, the row above
on this page) and *Auto-pass stack* (`AutoRules::pass_stack`, appended last
to the stored blob, so a client from before reads it as off and drops it
when it saves, as with `hard`), each drawn on or off and flipped on its
press (`hud/ledge/switches.rs`, `Says::Switch` in the row, `ShelfSwitch`,
`press_switches`). They take the answers' height (`BUTTON_H`, the touch
hit), so the shelf neither grows nor moves when the question comes back,
and their state is in `LedgeRevision::switches`, so a press on this page
redraws them. `automation::auto_answer` passes for them only
`Pending::Priority`, above the opposing-stack guard and below the payment
and run-item ones; every decision is still asked
(`automation::shelf_switches`).

**A fresh account starts with three red steps** (owner, 09.12.2026, for
0.3.4): its own two main phases and an opponent's end step
(`automation::STANDARD_HARD`, part of `RailPreset::Standard`, so the default
still lights that chip). Only as the start: a blob without `hard` reads back
with none (`#[serde(default)]` on the field, not the struct's default), so a
rail a player has stored, every rail from before and every one whose red
steps were put out, keeps its own (`the_default_red_steps_never_reach_a_stored_rail`).
An account still below `DEFAULTS_EPOCH` takes the whole default, red steps
included, as it always did; the epoch was not raised.

`settings::ClientSettings` is the screen's: preview size, interface language,
the text-view latch, and the gateway address. Those are properties of a
device, and putting them in the account would mean a phone and a desktop
fighting over one number.

A client that is *not* signed in still has all of it — an offline duel
against the house AI is played with the same keys — kept in the same local
file or `localStorage` as the client settings. Signing in replaces the local
copy with the account's, which is the only ordering that does not quietly
upload one machine's defaults over a player's real bindings.

The screen itself is `settingsui/`, drawn over the lobby rather than beside
it: coming back has to land exactly where the player left, including halfway
through a deck. Its shape is §"The settings screen's ten sections" below.
`SettingsPane` is an enum rather than a flag plus an
`Option<Action>`, because "waiting for a key while closed" is not a state —
and a pair of fields would let it happen, with the symptom that the next key
pressed anywhere rebinds something.

Rebinding takes every key while a row is armed, including the ones that mean
something everywhere else: a player who wants `Esc` on some other action has
to be able to press it. Escape backs out, backspace unbinds, and unbinding is
a real answer because a pointer still reaches everything.

An unbound action is a row with no chords, and that difference is what lets a
new action reach players who saved their keys before it existed. A stored map
replaces the standard one whole, so `⇧E` (take a whole merged card, #210) was
dead on the first machine it was tried on: that machine's keymap had been
saved a week earlier and had no row for it. `Keymap::migrated` now gives each
*missing* row its standard chords, keeping only the ones no row in the map
already holds. An empty row is the player's decision and stays empty, and no
key the player bound is taken or shadowed.

In the Language models section, on a desktop only, is the language-model
seat's panel (`seatpanel.rs`, `docs/llm-seat.md` §"The settings panel"): the
profiles as a list, one row each, and a profile's fields on its sheet. What it edits is
neither the account's nor the screen's: `llm-seat.json` belongs to the machine
the seat bridge runs on, so it is in neither store, never leaves the machine,
and is written only through `llmseat::store::save`. Its boxes type like the
lobby's (the caret, `Tab`, `Enter` saves, `Escape` puts the caret away). Its
one box for a key is sealed (`ui::Masked::sealed`): what is typed or pasted
into it is drawn only as dots and it has no eye, `Keep` hands it to
`baylee-seat key set` on that child's stdin, off the frame
(`seatbin::KeyRunner`), and empties it, and the panel never holds a kept key
to show back (`docs/llm-seat.md` §"Where a key is kept"). A key typed into
any other box is refused there. In a test no key job runs: the panel is
answered that there is no store.

### The settings screen's ten sections (WP5)

`.claude/ux-b6/DESIGN-v5.md` §12 is the design; this is how it stands.
What decides is pure and tested in client-core: `settings_map` names the
ten sections, every row with its section, its storage (`Scope`: this
device, your account, this machine — the tag drawn beside it) and the
builds it is drawn on (`Builds`: no Updates in a browser or on a phone,
no VSync, frame limits or display mode in a browser), and the search over the rows' words in either language
(umlauts folded). A row without a mechanism is not drawn (principle 5):
there is no Interface slider, because no lobby cue exists.

The screen is a sidebar (Wide, Vast; 180 px on a phone, which keeps the
list and three rows in view at 844 × 390) or a chip row (Narrow, Compact)
of sections with the search at its top. The sidebar separates play and
appearance from account and services. Each section has an icon and a
panel with its title, scope badge,
**Reset this section** (Graphics, Audio, Display, Controls, Gameplay; asks in the confirmation modal first, and stays disabled when no row in the section is editable),
the rows in a scroll, and the save line. It is readable before sign-in;
the account's rows then say "sign in to change". The nav is one stop
walked with the arrows, letters typed there are type-ahead; focus
walking onto a section shows it. `settingsui/keys.rs` holds its
`TabOrder` and the systems that read controls back (the search field,
the sliders, the display trial, the copies).

Graphics and Audio bind to `client-core::graphics` and `audiomix` in
`ClientSettings` — the one model `quality.rs` applies, never a copy. A
preset writes device rows only (`a_preset_never_writes_an_account_field`)
and *Custom* is derived, never stored. Display mode changes run a 15-s
trial (`quality::DisplayTrial`): Keep, or the old mode comes back. The
backdrop's share scales the painting behind the panels (Plain draws
none). A settings file from before the backdrop takes its preset's.
**Mute all audio** is a persistent device switch. It silences playing
music and sound effects while preserving their levels. A background-only
mute and the turn cue keep their own controls. The desktop login's power
button and the gateway and lobby account menus can quit Baylee, and an
active account can sign out through the same account menu.
*Frame rate at rest* (Bildrate in Ruhe, 30 · 60; Low and Medium 30, High
and Ultra 60) is what a table eases to two seconds after the last input
and the last thing the game did; at or above the frame limit it does not
ease at all, so 60 under Medium is the table as it paced before the row
(`graphics::RestLimit`, `at_a_rest_rate_of_sixty_the_table_never_eases_down`);
a file from before it takes its preset's, and it is drawn where the frame
limit is. Show frame rate is a corner counter. Controls rebinds the shell's keys
(`KEYBOARD.md` §5): a chord another live action holds is refused naming
it, nothing written, and the same key again (or *Take it*) moves it
(`a_rebind_conflict_is_refused_with_its_reason_and_then_taken`).

Every press a section draws is a `SettingsPress`; a device row's press is
answered by `SettingsPress::on_device` (written and saved only when it
differs, the redraw asked only then), the screen's own by `on_screen`.
Nothing the screen's systems run every frame may take `&mut` of the
lobby: a changed `LobbyState` is a rebuilt tree, and a tree rebuilt every
frame eats every click and every Tab (it did, once — the display trial's
watcher; `idle_frames_rebuild_nothing`).

The language models' section lists the profiles (name · protocol ·
model; Make default, Duplicate, Remove; Add and the ready-made adapters;
the caps across games; what was spent; Save and Discard). A row opens the
profile's **sheet**, a modal `TabOrder` (`PROFILE_SHEET`): name, model
and its priced suggestions, the key's variable and the sealed key box,
effort; behind **Advanced** the protocol, how it answers, the reply's
limits, the five money fields and the address or command. Advanced opens
by itself where a fault or the caret is, so nothing wrong is hidden. Add,
an adapter and Duplicate open the new profile's sheet; Close and `Esc`
(the second, once the caret has left its box) put it away. A box pressed
or entered with `Enter` takes the keys itself and walks with `Tab`
(`WalkerYields` keeps the kit's walker out of it meanwhile).

Updates (desktop builds) is the updater's own face (`update::controls`):
both switches, Check now, why it does not install, and Move to
Applications where macOS runs a translocated copy — each a stop of the
screen, so `Enter` and `Space` press them. `baylee-tools shell settings`
walks every section at the seven sizes in English and German with the
kit's checks.

**Over a table** (report of 30.10.2026): the game menu's *Settings* row
(`MenuAction::Settings` → `Duel::settings_asked`) asks the lobby, which
stands the same screen over the playing table in a root of its own
(`lobby::table_settings`, `OverTable`; the lobby's own tree stays down).
Its root lies over the HUD and under the screen's own popovers
(`tokens::z::POPOVER - 2`), on a scrim the table shows dimly through, so
a graphics knob turned there shows on the table; it is measured as the
report form is (`ShellMetrics::under`), never scaled twice. The table's
controls that stand above that root — the arrangement pill and menu
(`G_SWITCHER`), the peeks, a phone's hand tab — stand down while it
does (`table_settings::covers_the_table`, told to the table as
`outside::OuterKeys::settings_over_table`), or a press through them would
answer the question under the screen; the report corner, the chat window
and the update card stand over it as they stand over the lobby's.
Only what leaves the table where it is is offered (`Section::at_table`:
Graphics, Audio, Display, Controls, Gameplay, Privacy): the account, the
gateway, the language models and the updater stay in the lobby, and
`LobbyState::set_settings_section` refuses them there, from the nav, the
type-ahead or a search result alike. The lobby's clicks, typing, wheel,
focus, the screen's key systems and the header's `carry_out` (Report a
problem, Chat privacy) run for it (`table_settings::lobby_or_over_table`);
the rest of the lobby does not. The kit's walker and activation count it
as the shell's screen (`shellkit::focus::table_open`), so Tab, the arrows
and Enter work it as in the lobby. While it stands the table's keys are
held: the table's `KeyClaims`, the chat's key doors (`/`, `R`,
`Ctrl`/`Cmd`+`Enter`), the replay bar's keys and the preview's resize
chord all stand aside.
`Esc` empties the search, closes a
sheet, then puts it away, taken off the keys before the table could hear
it; a report form or the chat's composer over it
has its `Esc` first. Back does the same. The table being put down
(finished, or left) puts it down with it, and the lobby comes back on its
own screen. A client seated straight into its game has no lobby: the row
is dead there and says so.

## The interface's own words

Card text has been translated for as long as `/pool?lang=` existed — the
gateway reads it out of the catalog, field by field, and falls back to English
per field rather than per card. The *interface* was English and only English,
every button and status line a literal at the point it was drawn.
`baylee-client-core/src/i18n.rs` is the other half.

The words live in Project Fluent fragments under
`crates/baylee-client-core/locales/<lang>/interface/` (`Phrase`),
`replay/` (`ReplayPhrase`), `chat/` (`ChatPhrase`) and `server/`
(`ServerPhrase`: the gateway's and engine's refusals, matched by their
English text), all embedded at build time. Each language uses the same
fragment names and puts each message in the same fragment. The `.order`
files beside the language directories preserve each enum's existing order;
append new message IDs to the relevant manifest. The English files decide what exists: `build.rs` makes each
message a variant of its table's enum, named by its id, documented by its `#`
comment, and its `# Arguments: a, b` line is the order a caller passes
`fill`'s arguments in (`Phrase::Hello.fill(lang, &[name])` sets `$name`).
Another language only translates; a new one copies the fragment tree beside
`en` and `de`, and adds a line in `Lang`.

A runtime table answers a missing key with a fallback, and a fallback is a
screen that is half English, so the guarantee the old compiled tables gave
is now a test, `every_language_says_every_phrase_with_the_same_arguments`:
every file parses whole, says every English id once and nothing else, and
uses the same arguments as English — `$count` moving is what translation is,
`$count` vanishing is a bug. At runtime a missing message still reads in
English rather than as an id. `fill` leaves an argument a caller did not pass
standing as `{N}`, because a visible `{2}` is a bug report and a silently
dropped one is a sentence that means something else, and `text` gives the
phrase with every argument as `{0}`, `{1}`, ….

**No phrase fakes a plural with a bracket** (a test as well).

A sentence whose subject is counted is **one message with a selector** on
`$count`, and `Phrase::fill_count(lang, n, args)` passes the number, so each
language picks its own forms by its CLDR plural rules — English and German
split at exactly one, and zero takes the plural in both; Polish has three
forms, Japanese one, and neither needs a line of code. A caller that fills the
slots itself (the game log) asks `Phrase::text_count(lang, n)`, which writes
the count and leaves every other argument a slot. Where the number shown is
not the number that picks (life can be negative), the message has both: the
shown one under its own name, `$count` only selecting. `card(s)` and
`Karte(n)` are not plurals, and the sheet's own typography greys what a
sentence says in brackets (`prose::bracketed`), so the broken form was drawn
as an editorial aside, in grey, beside the number it disagreed with. A suffix
would not have been enough either: German wants a relative clause here —
"Karte, die nach unten geht" against "Karten, die nach unten gehen" — and the
verb inside it agrees too, which only a whole variant can say.

The noun is also where a card choice says what it is **for**. `ChoicePrompt`
has six variants; the prompt bar read one, so a library search, a scry, a
put-back and a wish were four copies of "Choose 1 card". `choice_noun` gives
each its own counted noun, which fits inside the counting frame without a
second sentence: "Wähle bis zu 2 Karten, die nach unten gehen". `Delve` is
answered a line earlier (it is part of a cost, not a selection) and
`Generic` stays the plain noun, which is honest — the engine did not say
what it was for either.

A vote (`ChoicePrompt::Vote`, CR 701.38a) is no counted noun but a whole
sentence, `CastYourVote`, since the answer is a ballot the table is told and
not a card that moves. While a vote is in progress the shelf's sentence ends
with its tally, `VotesSoFar` over one `BallotFor` per ballot
(`interaction::ballots_line`, from `PlayerView::ballots`), for the voter and
for every seat waiting on it alike: each vote is announced as it is cast (CR
608.2d), and the log says the same line by line (`LogVoted`).

A line that talks about **another chair** names it, and `i18n::seat_name` is
the single place that decides how. Four sentences want it — a zone browser's
tab, the player chooser's rows, "waiting for …", and a draw offer — and three
spellings had grown between them: `Phrase::SeatNumbered`, a developer's `#1`,
and a bare `PlayerId` printed straight into the sentence, which is how the
best the prompt bar could say at a table where everyone has a name was "Warte
auf Platz 1". The roster is an `Option` because `GameStatic` arrives once and
frames are drawn before it does, and a seat it does not describe is
**numbered, not dropped** — the sentence is about a chair that exists either
way. The viewing seat's own name is the other function, `own_seat_name`, and
no caller has to choose between the two: a line that says "waiting for" or
"offers a draw" is never about the seat reading it.

That is also what finally put the proposer into a draw offer.
`YesNoPrompt::DrawOffer` carries `proposer` and the line dropped it in a `..`,
so the question read "Ein Remis wurde angeboten. Annehmen?" — obvious at a
duel, and not a question anybody can answer at a table of four.

**Another player's library** is named the same way. An ordering, a look in
a scry's shape, a search or a put-back can be about an opponent's library
(Architects of Will, Jace's +2, Bribery), and a line that names no library,
or says "deine Bibliothek", reads as the player's own. The question names no
library; the cards do, since a card goes only into its owner's (CR 400.3), so
`Interaction::prompt_in(view)` fills `Prompt::{Arrange, ChooseCards}::library`
from the cards the view shows (`Interaction::library_in`,
`decision::cards_owner`) when that owner is not the deciding player. The
shelf then says `OrderOnTopOf`, `OrderOnBottomOf`, `LookAtTopOf` or a
`Noun…Of` noun, and the tray's pile headings `ArrangeLibraryTopOf` /
`ArrangeLibraryBottomOf` (`Arrangement::label_text`). The player's own
library keeps the words it had. `prompt()` alone leaves `library` empty,
which is the own library's wording, so only a reader with the view names it.

Who says what:

- The lobby's own status lines go through `Lobby::note`, which reads the
  language off the lobby. The shell has sentences too (`could not reach the
  table: …`), and says them with `Lobby::tell` / `unseat_because` so it never
  has to know which language it is in.
- The gateway's refusals (`{"error":"…"}`) are shown in the words the gateway
  sent. It is the gateway that knows why it said no, and translating those
  means a code beside the prose — a protocol change, and deliberately separate
  work. That is about the **lobby**, and it is the whole of what this bullet
  ever said: `ErrorBody` in `crates/baylee-gateway/src/main.rs` is one `error`
  field, so the code really is a field that does not exist.
- **A duel's refusals are a different channel, and eight of them are this
  client's own sentences.** Nothing the gateway says reaches the prompt bar —
  it forwards `SeatFrame` bytes it never decodes. Two writers reach that slot
  and they are shaped differently, which is the argument for the type having
  two arms. This client's half is a **closed set of eight**: one stale-deed
  line at six call sites, one cast-mode line, and the six a mana run gives up
  with. They were English on a German screen for as long as
  `Duel::last_error` was a `String`, which is a type that can hold prose and
  nothing else. The engine's half **cannot be enumerated** — three fixed
  lines, and four call sites of `error(reason)` forwarding whatever the rules
  kernel refused with — so there is no list there to translate.
  `i18n::Refusal` is the pair instead: `Said(Phrase)` for a sentence this
  client owns, translated like every other word on the screen, and
  `Verbatim(String)` for one another process sent, drawn as it came.
  `LedgeRevision::error` carries the `Refusal` unrendered and `sync_ledge`
  renders it, which is the shape `link_note` beside it already had.
  `Verbatim` is not a deficiency to drive to zero: an engine refusing for a
  reason this client has never heard of renders its English rather than
  nothing, so the two sides need no lockstep deploy. And should a *named*
  engine refusal ever want translating, that is not a protocol change either —
  `v1::Error` has carried a `code` field the whole time, hard-coded to `1` by
  both writers, so the wire is already there and what is missing is a
  taxonomy. The two claims are independent and both are written down, because
  either one alone leaves "it is a protocol change" available to be re-argued.
- **A status line gets its capital where it is shown.** Most of the lobby's
  lines, and nearly every line in the `server/` fragments, start small, because the
  servers write them that way and the table matches them by their English. So
  `i18n::sentence_case` runs at the toast and at the front door's banner, and
  nowhere else: `Lobby::status` keeps the words it was told, and whatever
  compares them compares those. It changes a first word of small letters only,
  so a line led by an address, a handle, a number or `macOS` stands as it came.
  The prompt bar's `Refusal::Verbatim` does not pass through it.
- Values that are also identifiers stay identifiers. A house AI's difficulty is
  `"sharp"` on the wire and in `SeatSpec`; only its label is translated, by
  `lobby::ui::ai_name`.
  The same line runs through the builder: `KINDS` is `(&str, Phrase)` because
  the key is matched against a printed type line, and `Action::group` is a
  `Phrase` because it is *also* the key the keymap panel groups by — a
  `Phrase` compares as itself in every language, where the English string
  would have been a key that changed meaning when the screen did.
- A whole sentence is one phrase, never a translated verb with a translated
  noun pasted on. `choose_line` takes the noun as an argument to
  `Phrase::ChooseUpTo` for exactly that reason: a count and a noun agree
  differently in different languages. It takes **both forms** of it and picks
  by `max`, because `max` is the number the noun stands next to in all three
  frames — "up to 2 cards", "1 card", "1–3 cards".
- `input.rs` asks for ability labels in English on purpose and says so: that
  path reads only each option's `action` — it picks by position or takes the
  only one there is — and never draws a label.

One setting feeds two readers. `ClientSettings.lang` is both the code the
catalog is asked for and, through `Lang::of`, the language the interface draws
itself in — `Lang::of` reads `de-DE` and `en_GB` by their first part and
answers English for anything it does not know, because a client that refused
to start over a settings file would be worse than one that speaks English. The
picker is a chip per language at the top of the settings screen, each naming
itself in its own words, and it is written to the store on the click: the
settings screen has no way out but a click, and a language that reverted on
the next launch would read as a button that did nothing.

### A card's own name is translated in one place

`Phrase` covers the words the client writes. A **card name** is not one of
them: it comes out of the catalog with the card's text, beside the sentence,
and for a long time only one thing ever read it. `CardFace::build` merged the
printed text over the projection and translated the name on the way past — so
anything drawing a whole card face got a German name, and the seven other
places that wrote a name got `PublicObject::name`, which is the compiled card
registry and is therefore always English. The stack panel is where that read
worst: a German sentence under an English title, on the same row.

The guard those seven needed already existed, inline in `build`. It is now
`card_face::describes` and `card_face::shown_name`, and it is the **clone
guard** rather than a lookup: a Clone carries its own cardboard into every
zone, so the printing beside it is the Clone's while the projected name is what
the object has become, and naming the object after its printing would be a lie
about what is on the table. `shown_name` compares against *both* the served
name and the English one, so an ordinary card matches whichever end asks.

`face::name_of` is the renderer's half — it finds the printing, which is the
part `baylee-client-core` cannot do because it links neither the catalog nor a
socket to fetch it over. For an **ability** that printing is the *source's*,
because an ability has no card of its own, and the face is the one the host
says the sentence is printed on rather than the one the source is showing now:
a Sheoldred who has turned back over while her chapter ability waits on the
stack must not lend that ability the other side's name. An ability whose
source has already left (CR 113.7a) keeps the projected name, because then
there is nothing else to call it by.

The seven callers are the stack panel's title, its `Ability · <name>`
subtitle and its target chips, the combat line's aim, the ends of a combat
tally, the zone browser's rows, and the ability sheet's heading. It stays one
function: a new place that writes a card name calls `face::name_of`, and if it
cannot reach a `PlayerView` it is drawing the wrong thing.

"Anything drawing a whole card face" had one exception, and it took a live
ability on the stack to find it. The **picture** beside a stack entry is built
by `face::of_object`, which merged the printed text over the object's own
`card` — and an ability has no card (`StackKind::Ability`), so there was
nothing to merge: the thumbnail fell back to the compiled registry's English
while the title above it, drawn by `name_of`, read German. `of_object` takes
the view for that one face alone, and finds the printing the same way
`name_of` does — the source permanent's, on the face the host says the
sentence is printed on. Picture and title are now named by one lookup instead
of two that agreed only for a card.

The lookup has to happen at draw time and not in `BoardModel`, and the reason
is one line up: `BoardModel` is built in `baylee-client-core`. A name is
therefore *not* part of what `HudRevision` compares — but `texts` is, counting
how many printings have text, so a name that turns German when the catalog
answers mid-game redraws with the sentence it belongs to.

### And the type line under it, which stayed English

The name was one of two things a translated client got wrong on the same card.
The **type line** was the other: "Nistende Falkentaube / Creature — Bird", in a
client whose catalog had been serving `Kreatur — Vogel` the whole time —
`baylee-catalog` sends `printed_type_line` where a printing has one, so the
right words were sitting in `CardText::type_line` and were thrown away.

They were thrown away by a guard that is right and was asked in the wrong
language. The printed line may only be drawn while nothing has **changed** the
object's types — an animated land *is* a creature and its own card would
contradict the board — and `build` asked that by comparing the printed line
against a line it built out of the projection. That comparison is only
meaningful when both are English. In German the word sets can never be equal,
so every card fell back, every time; in English it worked, which is exactly why
nothing noticed.

The question is not "do the two lines read alike" but "did anything change the
types", and that is a comparison of **bitsets**: `card_face::PrintedTypes` —
supertypes, types and subtypes as the compiled registry has them — against the
projected `Characteristics`. Exact, language-free, and no protocol change. The
renderer supplies it, because `baylee-cards` is not a dependency of
`baylee-client-core`: `face::printed_types` reads the `FaceDef` that
`of_object` and `of_hand` already look up for the mana cost.

`None` is the honest answer for anything the registry cannot be asked about,
and it keeps the projected line: a token has no printed type line to be right
or wrong about, and an ability on the stack borrows its source's *text* but not
its types. Changeling lands on the same side for a better reason — CR 702.73
sets every creature type, so the projected subtypes genuinely differ from the
printed ones and the card's own `— Shapeshifter` would be a lie; the fallback
collapses to `All creature types` as it always has.

The bug had a test named after it. `a_localized_type_line_survives_when_
nothing_changed_the_types` asserted the **name** and never the line, so it was
green throughout — a reminder that a test's title is not one of its
assertions.

## The game log (#262)

Four controls above the list filter damage, life changes, battlefield to
graveyard moves and triggered abilities. Pressing the selected control
clears that filter. Whole-game counts come from the reading seat's projected
log. The heart shows net life change, with separate gains and losses in
the detail. Damage includes every recipient, with combat damage broken out
in the detail. A turn heading gives that turn's figures. Folded life changes
use their endpoints once. Other repeated events count each occurrence.
Trigger detail uses the stack's translated text and English fallback only
when the projected source is known.

Only mounted rows request thumbnails. Each row shows up to two distinct
visible printings or tokens and a portrait for its subject. Hovering a row
lights its referenced cards still present on the battlefield, including the
representative of a grouped stack. A hidden object has no link or art.
The history icon beside a life loss or graveyard move points to an earlier
hit on the same recipient within the previous 32 lines of the same step.
It gives context without guessing whether damage caused a permanent to leave.

Open the log, then press Ctrl/Cmd+F or tap the search field. Tab cycles
between all events, the reading seat and card links. Escape clears a query
before releasing focus. Search only reads the sentences visible to the
current seat, with the same virtualized list as the unfiltered log. Filtered
lines stay visible even when their turn was folded. Reset the search when
the game or reading perspective changes.

The host sends a seat its log beside the view, never inside it. Every
`StateDelta` carries a `LogTail`, the lines this socket has not been sent
(`docs/protocol.md` §"The game log (view version 33, #262)").
`baylee-client-core/src/gamelog.rs` is the client's half and needs no
renderer. `LogBook` keeps the lines and writes them in the reader's language;
the panel and the end screen draw what it writes.

**Every frame's tail goes into the book, with that frame's view**
(`LogBook::append`). A seat with more lines waiting than one frame carries is
sent several frames with the same view and `seq`. A client that reads the log
only from the frames whose view it takes misses lines. Empty `log` bytes
mean nothing new and are not a tail to decode. The book appends by `from` and
skips what it already holds, so a chunk sent twice, a snapshot that tells the
log from the start and a reconnect that tells it all again add only what is
missing. An empty tail changes nothing, wherever it says it starts: a question
asked again carries `{from: 0, entries: []}`, and a book that reset on
`from == 0` would empty itself on every refusal. A tail that starts past the
end is refused whole and counted (`gaps`); the next tail from 0 fills the gap.
A tail that disagrees with what the book holds is another game's log, because
the host never changes a line it has sent. It replaces the book from where the
two part, and the book counts it (`rewrites`). The fix for that is a fresh
`LogBook` per game, which is the renderer's to make.

**The renderer keeps one book per game, in `Duel::log`.** `HostMessage::View`
carries a frame's tail beside its view, and `poll_host` appends it before
`Duel::receive_view` takes the view, against that frame's own view.
`DuelCommand::Open` replaces the whole `Duel`, so every game starts with an
empty book; a reconnect keeps it. A frame that only carries the next part of
the log repeats the view the client holds. `receive_view` reads its edges
against the view it replaces, so a repeat strikes no blow, plays no sound and
reopens no reveal the player put away (`log_feed_tests`). Log bytes that do
not decode are dropped with a warning and the view is kept: the next snapshot
or reconnect tells the log again. `LocalHost` hands a refused answer back with
`Session::reask`, which carries no log.

**The book keeps entries, never sentences.** A line is written each time it is
read (`line`, `lines`, `lines_since`, `take_unread`), because two things under
it change mid-game: the language, and the card text, which arrives from the
catalog after the line that names the card. A card is named by
`card_face::shown_name` over the text the renderer's lookup returns
(`CardTextLookup`; a closure over `CardTexts::face` is one). That is the
catalog's name in the reader's language, else the English name the line
carries, so a copy keeps the name it shows. No name is empty: an empty catalog
name falls back to the line's, and an object with no name at all is "a card".
A card the seat may not see is "a card" and carries no handle. A face-down one
is "a face-down card" and points at its object on the table, as the view
already lets it. No line prints a handle.

**The reading seat is "you"**, in the verb's own form. Every sentence about a
player is written twice, the `…You` phrase and the other with the seat's name
as `{0}` (`i18n::seat_name`), because the verb agrees with its subject in both
languages. The "you" itself is an argument too, so a panel can set it in bold
like a name: `{7}` as a subject, `{8}` as a direct object, `{9}` as an
indirect one, which German says as "du", "dich" and "dir"; `Writer::phrase`
passes all three to every phrase. Every line is in the past tense (#300),
as the loss lines always were; a loss the end screen words without a "you"
to mark ("Your life fell to 0") is told in its words, the others in the log's
own `LogLost…You` phrases. No line ends in a full stop, as the loss lines
never did. A line that opens
with our own words ("a card") capitalizes them, and a seat's name keeps the
case its player gave it.

A `LogLine` carries:

- the sentence;
- when the host wrote it (`at`, Unix milliseconds; 0 when the host was never
  told the time), for a panel that shows the time;
- its `NameSpan`s, as byte range, object, card and registry token, for hover
  and preview; the card is the printing the view showed, so a preview wears
  the same finish;
- its `PlayerSpan`s, as byte range and seat, for every player it names: a
  seat's name wherever it stands, and "you" where the sentence says it to
  the reader, never "your". None overlaps a `NameSpan`;
- whether it opens a turn (`header`);
- the ability an ability line names, as the stack names it, so a panel can show
  the printed sentence;
- the seat the line is about (`subject`), for a panel that marks each line
  with its seat: the player the sentence names, "you" included, or whose card
  moved between zones. A line about the table has none: a spell countered or
  not resolving, counters, a block, damage to a permanent, a transform, day
  and night, a loop, and the end of the game, whoever won it;
- `times`, how often a folded line happened. A life total or counters folded
  into one line say 1, because their "was" already spans every change.
  `plain()` adds "(×N)" for a reader that draws plain text.

**The panel** (`hud::ledge::log`) is the scroll button in the bar, `L`, and
a column that stands on the right strip against the right margin, a share of
the window from 360 by 420 up to 540 by 640 where the window has room (below,
beta.8) and the room there is where it has not. It stands
on the strip's top edge and not over the strip the way the game menu does:
the menu goes away on the next press, and the log stays up while the game
goes on. The strip was the tray's when this was written, and the panel must
not bury the zones button or its own; since #264 the doors are in the bar and
the strip is the mana pool's, which the panel must not bury either. It is the shelf's
z-rung (`Z_LOG`), under a zone dialog answering a question and under the
menu. `Esc` shuts it after the menu and before the browser; a question never
does, and neither does a press outside it. The game's end shuts it, because
the end screen shows the whole log (below).

It reads every line when it opens, when the language changes, when card text
arrives (the catalog's generation) and when the book is rewritten. Otherwise
it appends only the lines that arrived since it last drew (`LogRevision`):
a line the host sent never changes, and redrawing thousands of lines for
each new one would write the whole log once per action. The list follows
its newest line until the player scrolls up (`LogFollow`), and lines that
arrive under a list scrolled up light a pill at its bottom that takes it
back. A card's text that arrives writes the lines again in place: whoever
reads further up stays on their line, here and in the result sheet
(`VirtualLog::reword`). The scrollbar is Bevy's own (`ScrollbarPlugin`), so its thumb drags.
A line's sentence clips y on its own node (`TEXT_OWN_HEIGHT`). Bevy reports
a text's content as the text set one word to a line, and taffy carries that
into the list's scroll range: measured, the panel's range came to 776 pixels
against 620 of lines, and the list scrolled past its last line into blank
space. The clip stops the report at the row and clips none of the glyphs.

A turn's heading is a quieter line under a rule. Every other line reads
like a chat (#300): its time, the seat swatch, then the sentence, and
"(×N)" in the quieter ink after a line that happened more than once.

**Turns fold** (feedback of 24.10.2026: the log is huge, fold what can be
grouped, folded by default). The panel, the chat window's Log tab and the
end screen show every turn but the newest as its heading alone, a chevron
and "· 135 lines" (`virtual_list::fold`, `Entry::Turn`); a press on a heading
opens or folds it (`LogFolds`, `spawn_turn`), and the choice holds for that
turn for the rest of the game in all three lists, forgotten at the next game
or a replay's jump (`keep_the_folds`). A new turn folds the one before it
unless the player opened that one. The list keeps the whole book beside what
it shows, so a refold keeps every measured row height and the row being
read; a press on a heading stops the list following its end, so the heading
stays under the pointer and the turn opens below it. A line of the newest,
open turn is appended as before, mounting nothing again; only a new turn or
a press refolds. The chat window's All tab does not fold.

- **The time** is `LogLine::at` on the device's own clock, "14:05", in a
  column `CLOCK_W` wide so the sentences start in one place
  (`ledge::log::local_clock`, `LogLine::clock`). It is set a step smaller
  than the sentence (`CLOCK_SCALE`), in lining figures of one width, in the
  quieter ink faded further (`CLOCK_FADE`), lowered onto the sentence's
  first line, with `CLOCK_AIR` of room before the swatch (feedback of
  24.10.2026: "room between the time and the line; the time apart, but
  quieter"). The chat window's lines take the same column
  (`ledge::log::clock_bundle`). The offset is asked of the
  platform for the moment the line was written (`time`'s `local-offset`:
  `localtime_r`, Windows' zone information, the browser's `Date`), so a line
  from before the clocks changed keeps its hour; where the platform will not
  say, it is UTC, which is what the host stamped. A game whose host never
  told the time (0) has no column.
- **Players** (`LogLine::players`), "you" included, are set in bold.
- **A card or token the line showed the seat** is a link: "[Lightning
  Bolt]", in brackets and the link's ink (`LineInks::link`: the candle on
  the panel, a darkened candle on the sheet). The pointer on it opens the
  table's own preview (`Duel::hovered_log`, `hud::hover_log_links`), drawn
  from the printing and finish the line named (`LogLink`) and not from the
  object as it is now, beside the pointer as a zone-browser row's is. While
  it lasts it stands in for `Duel::hovered`, so the preview asks the table's
  object for nothing (strip, count, sheen, the stack's sentence). The
  sentence is hoverable only on a line with a link, and blocks nothing under
  it, so the list still scrolls under the pointer.
- **The hidden-information guard:** a card the line did not show the seat
  is no link. A hidden card names no span at all, and a face-down one a span
  with neither a card nor a token (`LogLink::of` makes none), set one weight
  up and nothing more (`ledge::log::Piece::Name`);
  `a_card_the_seat_was_not_shown_is_no_link` holds both halves, the pieces
  and the spawned row.

The
swatch is the colour of the seat the line is about (`LogLine::subject`):
`hud::seat_colour`, the one the seat bar's own swatch wears, so the reader's
lines are gold and another seat's are its team's. A line about the table
(a block, counters, day and night, the end of the game) keeps the swatch's
width and draws it empty, so every sentence starts at one edge
(`ledge::log::subject_ink`). The panel's words are `GameLog…` phrases,
because every `Log…` phrase is a sentence of the book's; the one exception
is the log assistant's sheet, whose words live in `log-question.ftl`.

**The end screen** (`hud::finish::write_the_log`) carries the whole log
beside the result. The header shows the projected entry
count and the same assistant button as the live log. A press requests the
outer client's dialog via `OpenLogAssistant`. The button itself sends no data.
The dark glass inset uses the live log's search controls, topic totals,
player swatches, thumbnails, hover previews, fold choices and virtual rows.
The viewport shrinks with the window. It starts at the top and
preserves the live filters. Ctrl/Cmd+F works on the result too. While the
search owns the keyboard, including the key that closes it, the result's
shortcuts stay silent. A game that logged nothing gets no box.

The same assistant window offers three question starters, turn navigation,
paginated preview, selection editing and answer copying in either log. The
preview and character count use the bounded, anonymised lines of the
selected task. The local turn totals reuse `LogBook::impact` and stay out
of the request. Choosing a starter or inspecting a page costs no quota.

The assistant and both searches use `shellkit::entry`, backed by the same
`TextBuffer` and 530 ms caret cycle as sign-in. Pointer placement, dragging,
double-clicking a word and vertical navigation in the composer use Bevy's
shaped text. Shift extends a selection. Ctrl/Cmd+A, C, X, V and Z select
all, copy, cut, paste and undo. Shift+Ctrl/Cmd+Z and Ctrl/Cmd+Y redo.
Only the field owns its bounded edit history. A changed reading perspective
clears the search history, and a new question starts with a fresh editor.
Moving the caret never remounts rows or resets scrolling. Search edits
replace just the results. The assistant updates the text and counter in
place until an action or message needs to change.

After a checked reply the composer becomes a blank follow-up field. The
last answer stays readable while editing or retrying. Four older exchanges
can be unfolded locally. Closing the sheet, switching books, seats, accounts
or turns, and starting a new topic discard this history. A transition from
the table to its result retains the same book.

Follow-ups use the same offered task, frozen excerpt, chosen prints, secret
check, validation and one explicit quota-bearing request. Of Central’s 400
characters, 280 are available for the new question, with space reserved for
the previous anonymised question and checked line numbers. Earlier events
renumber those references from their absolute book positions. No previous
model prose is replayed automatically. Quote inserts an editable excerpt
in the draft and never submits it. A request to widen the excerpt remains
a separate explicit choice when the follow-up field is empty.

**Manual placement** (`ledge::log::frame`) applies to the live panel.
Drag the header's move handle or resize from the upper left against the
docked corner. A double press on either grip restores automatic placement.
Manual dimensions survive panel redraws within the duel. A smaller window
clips the chosen rectangle to the space beneath the report button and
restores it when the window grows again. Turn folds animate only the
mounted rows and leave the layout anchor intact. Reduced motion skips
the transitions.

Known limits, each a later view version:

- `Defender::Planeswalker` names the planeswalker by handle only. The book
  remembers each one's name from the view that arrived with the attack, and
  says "a planeswalker" for one it never saw.
- `CounterKind::badge` is English, so the counter nouns are written here.

### Wider, grouped, and saying what was chosen (beta.8)

The owner, 12.10.2026: *"Der Spiellog muss verbessert werden und auch etwas
breiter gemacht werden."* Read against real games (the beta.6 reports'
records, replayed for one seat), the log said "Bo put an ability of X on the
stack" for every fetch, trigger and planeswalker, "Bo played a card" and then
a move for every shockland, and nothing at all about which mode a charm was
cast with or what a removal spell was aimed at (report 23). What changed:

- **The panel is a share of the window** (`log_size`): 27 % of its width
  between `LOG_W` (360) and `LOG_W_MAX` (540), 72 % of the band above the
  hand zone between `LOG_H` (420) and `LOG_H_MAX` (640). Past 1920 × 1080
  the HUD's `UiScale` draws every window as that one, so 1080p to 4K show
  the same proportion; it still stands on the right strip's top edge.
- **A turn's lines are grouped by phase.** `LogLine::phase` (the host's
  `LogEntry::phase`) puts a small caption ("COMBAT", "SECOND MAIN PHASE")
  before the first line of each later phase (`PhaseRun`); the beginning
  phase has the turn's heading, and a phase where nothing happened has
  nothing. The end screen groups the same way.
- **Modes and targets** (`LogEvent::Aimed`, docs/protocol.md §"Modes,
  targets, phases and the kind of an ability"): right under the cast or the
  ability it belongs to, the line carries on without naming it again
  (`LogLine::follows`): no time, a "→" in the quieter ink, then `mode:
  “…”` and/or `targeting X and Bo`. Elsewhere (a trigger's targets chosen in
  a later question, a retarget) it is a line of its own, "Spell: targeting
  X" or "Ability of X: …". A mode is said in the card's own words: the
  lookup's `CardTextLookup::mode`, which the client answers through the
  cast chooser's door (`choices::mode_words`), so the log, the chooser and
  the stack say one sentence; its number where neither is known.
- **The stack shows the chosen modes** under a modal spell or a modal
  trigger, as "• …" blocks after the printed sentence
  (`BoardModel::take_modes` reads them off the log's latest `Aimed` line of
  the turn; `stack_sentence`). A queued row keeps its heading.
- **Abilities say what they were**: "Bo activated [Windswept Heath]",
  "[Smothering Tithe] triggered for Bo" (`LogEvent::Ability::activated`);
  the old sentence only where the host cannot say.
- **Damage to a player and the life it left** read as one: the life line
  right under the damage to that player (the host writes the damage first, `GameLog::cause_before_effect`) carries on it when the two amounts agree, "→ now at 17 life
  (from 20)". A permanent getting counters it had none of "got 4 loyalty
  counters" rather than "went to 4 (from 0)".
- **A land played is one line** even when its entry asked first (the
  host's change; "Bo played a card" before was a card still in a hand).

### Another seat's reveal is held up (07.10.2026)

A reveal shows a card to every player "for a brief time" (CR 701.20a), and
the host tells every seat which card: the log names it `Known` to all of them.
The client showed it only to the seat its question was about, because the
zone browser draws `PlayerView::looking_at` and the host fills that for the
searcher alone. Everyone else got a line in a log they might not have open
(the owner's report: Mystical Tutor, General Tazri, Vendilion Clique, a wish,
a reveal-land).

`baylee-client-core/src/reveals.rs` decides, without a renderer.
`Reveals::take` is the one door the log comes in by: `poll_host` hands it
every frame's tail with that frame's view, it appends to the book
(`LogBook::append`) and hears the entries that were new. From those it keeps
each `LogEvent::Revealed` by **another** seat, with only the cards the line
named `Known` with a card or a token. A `Hidden` card and a `FaceDown` one
(CR 708.5) are never shown, and a line naming nothing else shows nothing.
A card the seat's own `looking_at` already shows is left out, because the
sheet its question opened draws it. The seat's own reveal is not echoed:
it chose the card and saw it.

**Only news stands up.** The host tells a socket the whole log again on
every attach, reattach and rebuild, and every such telling starts at line 0;
a live socket's tails start where the last ended. So a tail from 0 is history,
and so is every further chunk of the same telling, which repeats its view's
`seq` (`LOG_TAIL_CAP`). A reveal from before the socket attached, or one it
missed while it was down, is in the log and never stands up. An empty tail
from 0 (a question asked again) tells nothing and marks nothing.

**A frame's reveals by one seat are one picture**; reveals by different seats
queue, oldest first, at most `WAITING_CAP` (6) waiting, and the oldest
waiting one is let go past that (never the one standing). **It has no
clock** (owner, 10.10.2026: *"must not close by itself: it stays until the
player reacts"*; it stood 7 to 15 s before): only `Reveals::dismiss`, the
player's own answer, takes it away. It does **not** go when this seat answers something: the
autopilot and standing orders answer for it, and an opponent's tutor on their
own turn would close on the pass that follows it before anybody saw it.

`hud::revealed` draws `Reveals::current` and nothing else: since 10.10.2026
the decision sheet's paper in the decision sheet's place, grown out of the
shelf (`ledge::drawer::root_node`, open at its foot, its shadow upward, like
the cast's target sheet), with "Bo reveals" (and
"N more to come" while others wait) over the cards. Each card is drawn the
way a log link previews it (#300), from the printing the line named
(`LogLink::art`, `ArtSize::Normal`) and not from an object on the table,
since a card revealed out of a library or a hand is no object the seat's
view holds. Every card is drawn, at one size: `reveals::fit` finds the widest
(at most 240 logical pixels) at which all of them fit the room between the
report corner and the hand zone, in one row where that costs nothing. Nothing
is drawn on a print, and the sheet does not move, so `reduce_motion` has
nothing to hold.

It stands on the log's rung (`Z_LOG`), a sheet only showing the game. While a
decision sheet of this seat's own is asked (`drawer::sheet_asked`) the reveal
steps aside, still queued, and stands up again once the question is answered.
A zone dialog answering a question stands over it, the hover preview over that, and
the band across the window lets the pointer through. It takes no key but
`Esc`, which puts it away first among the standing panels, one reveal a
press (docs/keyboard-map.md), and a press on the sheet does the same
(`MenuAction::DismissReveal`). Nothing is held up over the end screen, which
shows the whole log. Tests: `reveals::tests` (the edge, the filter, the
queue, no clock, the fit), `log_feed_tests::another_seat_s_reveal_…` (the
join through `poll_host`), `hud::revealed::tests` (the sheet), and
`input::tests::menu` (`Esc`, and a question in front of a reveal answered
by its own key).

**In the decision sheet's style (08.10.2026).** The owner: *"the card reveal
… in the same sheet style as discard/target selection … also minimisable,
and closable by click or Esc."* The sheet is now the decision sheet's paper
(the drawer's dock ground and edge) built from its own parts
(`ledge::drawer::sheet`): the head (*"Bo reveals"*, *"N more to come"* under
it, the fold and a close cross), the cards large, and a foot with *"Close"*
and `Esc`'s cap (`sheet::footer_button`). Each card carries the log's own
`LogLink` on a node over its picture, so the pointer on it opens the table's
large preview of that printing (`hover_log_links`), as a [link] in the log
does. The fold (`MenuAction::FoldReveal`, `Duel::reveal_fold` keyed on the
reveal's number) folds it to the sheet's pill at the top centre; the pill
opens it again, and the next reveal stands up open. Its rules are as
before: news only, at `Z_LOG` under anything this seat answers, queued, and
timed — folded or not. The whole paper is no longer a button: the cross,
the foot's answer and `Esc` put it away, and a press on a card previews it.
Tests: `a_reveal_is_the_sheet_with_its_fold_its_close_and_a_preview_on_every_card`,
`a_folded_reveal_is_a_pill_and_the_next_one_opens`.

**It holds still under the pointer (12.10.2026).** The owner: *"the revealed
cards view, the hover preview flickers then"*. Measured with dev-control's
`/reveal` (a reveal by another seat of this seat's first hand cards, the sheet
only) and `/state.reveal` (the sheet's entity and `hovered_log`): with the
pointer resting on a card the sheet's entity was a different one on every
read and `hovered_log` came and went. The overlay's rebuild sweeps every
child of `HudRoot` it does not name, the reveal sheet was not named, and the
preview a pointer on a revealed card opens is part of that tree: the rebuild
took the sheet, `revealed::sync` stood it up again, the card under the
pointer was a new entity, `hover_log_links` let the hover go, the preview
closed, the pointer found the new card, and round again. The sheet is now
named (`OverlayTree::reveal`) and survives the sweep; its own gate redraws it
for its own pictures only (the count of its cards' arrivals, not the
textures' epoch, which every picture landing anywhere moved). The card under
the pointer wears the candle edge (`revealed::light_the_hovered`), its
preview opens at that card's edge (`LogHover::card`, set for a link that is a
`CardLens` over a whole picture) rather than wherever the pointer came in,
the head says *"Point at a card to enlarge it"* while nothing waits, and the
foot's answer says what it does: *Next* while another reveal waits, *Done*
for the last.

## Reporting a problem (#309, #310)

One form, `src/report.rs` and `src/report/`, stands over the lobby and the
table alike (`GlobalZIndex(1000)`, a shade that blocks the pointer). It is
opened by `Action::Report` (F8), the table's corner button, the game menu's
row and a button beside the music controls in the lobby's gear menu and
settings. The corner button (`src/report/corner.rs`) stands in the window's
top-right corner while a table is up, playing or finished, as a root at
`GlobalZIndex(900)`: over the end screen (1) and a preview opened from it
(2), under the form. Every panel that reached that corner (the stack, the
zone dialog's band, the log, the ability sheet, the hover preview) stands
under `hud::TOP_CLEAR` instead, and no seat's place on the table reaches it
at two to eight seats down to a phone's window (`camera_tests`).

While the form is up it has every key: `ReportDesk::holds_keyboard` is the first thing the lobby's and
the table's key handlers ask, and it stays true for the frame `Esc` closes
it, so that `Esc` does not also cancel something underneath.

What it decides is in `client-core::bugreport`: the categories and the
per-device `Consent`, `Gathered::report` (a part is copied in only when its
box is ticked), `seat_log` (the seat's log written in English against a
roster already reading "You", "Player A", "Player B"), `Submission::sealed`
(20 000 characters, the `client` object fitted under 2 MB by dropping the
picture and then the oldest log lines, and `seal` last), and `outcome`, the
table of the gateway's answers (`201`, the gateway's own words for `400`, a
sentence of ours for `401`, `413`, `429`, `502`, `503` and for no answer). The
preview is the same fitted submission pretty-printed, the picture written
as its size and the text cut at 20 000 characters on screen.

The screenshot is asked for as the form opens and the form waits up to
30 frames for renderer readback before drawing itself, so the picture is of
the screen and not of the form. A timed-out request is cancelled and its late
answer ignored. PNG encoding and local-record compression run on the compute
pool; encoding does not delay drawing the form. Send waits for record
preparation and, when selected, screenshot preparation. The PNG is at most
1280 pixels wide, smaller until it is under 900 kB, and dropped if it never
is. A browser build links no encoder and takes none.

**A game hosted here, and a client signed in nowhere.** `LocalHost` plays
through `Session::new_recorded`, so a game against the house is recorded
as a hosted engine records one; the host takes the session's lines after
every step (`DuelHost::local_record`, `None` for a networked host) and
`crate::records::LiveRecord` appends each step's lines at once to
`records/` beside the settings, one gzip member per step (members one
after another are one gzip stream, as the engine's record pieces are), so
a crash, which a release build answers with an abort and no `Drop`, loses
at most the step it happened in. At the game's end or when the host is
dropped the file is rewritten as one member, and the oldest past
`bugreport::retention` (20 games, 64 MiB) are deleted. The writer holds an
advisory lock on its file; at start `records::recover` cuts a file a crash
tore in the middle of an append back to its whole lines
(`bugreport::read_back`), removes one with nothing past its header, and
leaves alone a file another running client holds. The crash courier does
not carry the record: a record leaves only with a report it was ticked
for. A browser keeps none. `gather` packs the record once per opening (`LocalRecord::pack`:
gzip and base64 then, never per keystroke) and the form offers it in a box
ticked at every opening (`ReportForm::opened`; owner, 10.10.2026: every
box starts ticked and the player takes out what should stay home; a record
always goes through the confirmation), with "Never offer…"
beside it (`RecordConsent::Never`, the one standing answer). The record
never rides under a game id, and `seal` reads its own lines
(`seal_record`), which the gzip would hide. `report::route` picks the
road: the gateway signed in to, else the report address the settings
(`report_url`, `""` = off) or the build (`BAYLEE_REPORT_PUBLIC_URL`, the
official gateway in a release) name, else the feedback service the settings
(`feedback_url`) or the build (`BAYLEE_FEEDBACK_PUBLIC_URL`) name
(`bugreport::report_address`, held to `bugreport::feedback_service`'s rules:
`https`, or `http` to this machine), else none: the form then says it needs a gateway and has no
Send. A direct report goes under `report_device`, a random id made with
the first (`kept_device_id`, `getrandom`), fitted to the service's 1 MiB
(`Submission::sealed_direct`). Direct reports, account-linked bugs and
reports carrying a record first show a confirmation (`form::confirmation`, from
`ReportForm::parts`: where it goes, the words, each ticked part, the
record in the danger colour, the device id); keys do not edit the words
under it, `Esc` goes back, and only "Send now" sends
(`docs/feedback.md` §"Straight from a client").

A manual Bug filed through the official gateway while signed in with
an active Central account has a separate account notice. The form shows
the notice below the destination and repeats it at the top of the required
review. Only the reviewed submission sends `bughunter_request_id`, a UUIDv7
outside the diagnostic `client` object. The preview shows the same field.
The client sends no account identifier in the report. The gateway determines
the account from the authenticated session. A change of login invalidates
the review. A failed or ambiguous response keeps the draft's ID for retry
in that session. A valid receipt retires the ID. Guests, direct reports,
other gateways, other topics and automatic crash reports keep the previous
envelope.

Central decides the cutoff for the account counter. New eligible reports
count once from 1 January 2027 at 00:00 in Berlin (31 December 2026 at
23:00 UTC). An earlier submission cannot gain credit by a later retry.
See [reports and crash reports](privacy.md#reports-and-crash-reports-309-310-314).

Crashes: `report::install_panic_hook`, called by `standalone::run` right
after the store opens, writes `crash-report.json` and chains the previous
hook. It reads a static (`SIGNED_IN_AT`) and nothing from the world. At
start `crash_step` reads the file against `CrashConsent`: ask once, send,
or discard. A send waits for a session at `CrashFile::sends_to`'s gateway
and is tried once per start.

**The text box wraps, and its caret is a bar of its own (#320).** Until then
it was one text node with `▏` spliced in at the caret: neither shipped face
has that glyph, so no caret was drawn, and the node would not shrink below its
widest line, so the text ran out of the box to the right. Now the box
(`form::text_box`) is a paragraph as wide as the box that breaks lines
(`LineBreak::WordOrCharacter`), as three spans (before the selection, the
selection, after it; the last ends in one space nobody sees), with the caret
as an absolute node beside it. The box grows from four lines to ten and
then scrolls (`Overflow::scroll_y`); where it was scrolled is carried across the
rebuild every keystroke makes (`ReportDesk::box_scroll`), and so is whether
the sheet's own scrollbar stood (`ReportDesk::panel_bar`, read by
`scrollbars::BarWasUp`): rebuilt without it, a form taller than its window
laid its rows out a bar's gutter wider for the keystroke's frame and then
jumped back (feedback 01a23646, 02.12.2026). After layout,
`form::place_the_caret` reads the spans' laid-out runs and asks
`client-core::caretspot` where the caret stands. The answer is the start of the
first run after it, except before a line break: a blank line lays out no run,
so there the caret ends the text before it, or starts the line that text's own
breaks open (`Seam`). Then `caretspot::follow` scrolls the box just far enough
to keep the caret in it. The caret blinks at the lobby's rate and holds still
under `reduce_motion` (`lobby::caret_lit`). The box has no Up/Down: the buffer
moves by character, word and line end only, as it did before.

### The report as one sheet (WP5)

The form keeps one sheet (§12): the kind (Bug, Improvement, Feedback,
Other), the text, then the attachments behind one disclosure —
**Attachments ▾** with "n of m" beside it, ticked of those this report
has — open until a player closes it, and then closed on this device's
next report too (`ClientSettings.report_attachments_closed`). The count
is redrawn in place with a tick, like the ticks themselves, so a tick
never rebuilds the form. Signed in, a line says where it goes ("Goes to
<gateway> with your session"). "Show what is sent" previews the body,
with image and recording data represented by their sizes.

Category and description have their own headings on larger displays.
The attachment count stays visible while packing runs. A spinner marks
preparation and delivery. A direct submission or a local record first
offers Review with a bounded excerpt and the destination. A status card
above the category shows the outcome. Both sending and receiving a reply
return the sheet to the top once. A valid receipt clears the draft and
offers a button to copy its ID. A refusal or a malformed receipt keeps
the draft. Closing during delivery keeps the same request locked across
reopens. A reply received in the background gets a five-second notice
without the report text, ID or server response. Reopening shows the details.
Reduced motion leaves both indicators and transitions still.

### The report sheet on the kit, and its references (window B)

The form is a kit sheet now (`report/form.rs`, `windows-b6/DESIGN.md`
§B.3): `shellkit::surfaces::sheet_box_with(Medium)` over the scrim at
`GlobalZIndex(1000)`, the kind a segmented control, the text field
(`report/field.rs`: six lines growing to twelve, two to four on a phone),
one small line under it (`n / 20000 characters · # a card · @ a player`),
the route line, the Attachments disclosure with its attachment boxes (a choice before
sending, not a consent; `docs/privacy.md`), and a
sticky footer: **What is sent** (the body, with the "Always sent" sentence
it replaced in the form), **Copy as text** where a report can go nowhere,
Close and Send (disabled with its reason). The confirmation replaces the
body in the same sheet and gains one line, "2 card references · 1 player
name". It is the one kit sheet sized at the fixed step (`TextSize::L`, the
lobby's `Metrics::of` values) rather than the text step, because it stands
over the table too (Q-B5). Its focus order is `report::REPORT` and
`REPORT_CONFIRM` (`KEYBOARD.md` §7.11): the text first; a click on a
control leaves typing in the text, Tab moves the ring and then Enter and
Space are the control's (`report::keys`, the kit's `Activated`); a press is
answered by one observer on every entity (`keys::pressed`). Named section
rects stand on the sheet, the disclosure, the record's row and the route
line (`ReportAnchor`; `/state.report.anchors`).

**References.** A run `#` + a letter (or `@` + a character) with the caret
at its end, read off the text after each change and never off a key,
offers suggestions (`client-core::bugreport::refs::trigger`, `best`):
under a pointer a popover under the caret, under a finger a row of chips
under the field. `↑ ↓` move, `Enter` or `Tab` take (`[Name] ` over the
run), `Esc` puts them away and leaves what was typed; the next `Esc` closes
the sheet with the draft kept. At a table `#` offers only the seat's own
view through `PlayerView::identities`, the walk the print table is built
from, never a shared or controlled hand and never a face-down card, its
controller's own included (`refs::zone_of`; the hidden-information test is
`baylee-gamehost`'s `view/tests/report_refs.rs`); away from a table the
compiled pool, loaded on the first `#`, the deck's cards first in the
builder (`report::refs::fill_the_pool`). `@` offers the other seats by
their roster name, or in a room the room's players as the room shows them
(`Name#tag`). A finished reference is a span of the paragraph — a card's
in the accent carrying a `ReportLink`, a player's bold — and hovering a
card's span (a finger holds it 400 ms) shows its printing beside the
pointer (`report::refs::show_the_preview`, at `GlobalZIndex(1002)`: the
table's own preview stands under the sheet). On Send the brackets that
name a candidate become `client.refs` (`docs/feedback.md` §"References in
the text").

## Friends and chat (beta.8)

The saved filter list from before the global channel had six positions.
Insert Global after All during loading so that a private tab still selects
whispers. A tab that deliberately hides the selected channel offers to
show it without resetting the other filters. A clock marks a pending send,
a single check means server acceptance and makes no claim about the
recipient's connection or whether they read it. Draft edits retain the
input field, selection and scrollback. Private drafts stay with their
recipient even if the contact disappears.

`crates/baylee-client/src/social/` draws and carries out what
`baylee_client_core::social::Social` decides (the beta.8 social design §11;
the chat window design). The renderer never builds a frame or an HTTP body.

- **The host.** `SocialHost` starts the machine once the lobby is signed in at
  a gateway whose `GET /info` names `social` (version and `keep_days`), and
  drops it at sign-out. Every `/social/ws` dial buys a fresh ticket with the
  session (`POST /ws-ticket {"socket":"social"}`); a `403` stops dialling for
  good, any other failure redials after 0.5 s doubling to 15 s. Standalone
  gateway accounts unlock a password-encrypted local vault off the render
  thread before chat starts; session resume may require **Unlock chat**.
  Guests and browser tabs keep chat keys/history only in memory. Normal
  startup never reads the OS keychain, and `BAYLEE_KEY_STORE=off` does not
  enable a plaintext chat fallback. The desktop migration removes old key
  sources without reading them. See [password-vault.md](password-vault.md) for the key
  hierarchy, password changes/reset recovery, and migration. The sealed state
  file is written 2 s after its last change.
- **One window, two frames.** At a table the log's panel is the chat window
  while a social session exists (`sync_log` leaves the panel to
  `social::window`): fixed tabs All · Log · Table · Team · Private · Group,
  the log one of them and drawn incrementally as before; All merges log and
  chat lines in arrival order (`Arrivals`), never by time, and drops phase
  captions. The tray carries a bubble left of the scroll with the unread
  count outside its corner (rose for a whisper or a mention). The scroll and
  `L` open the panel on Log; the bubble on the last chat tab; `Esc` never
  closes it. Shut, new chat lines peek above the strip for 10 s and fade.
  In the lobby the same window docks bottom-left (default 560 × 38 % of the
  height, 320–520), beside the friends drawer, minimises to its tab row or
  hides to the chat pill. Its top-right corner resizes it upward and right;
  the chosen size is saved per device and clamped to the available window. It grows from its corner and shrinks back before the pill
  takes its place (`window::Pop`, `hud::motion`'s curve); a line more is
  appended rather than the list redrawn, and a row newer than the list
  showed rises 10 px into place (`window::Arrive`, 0.18 s). A line is drawn
  only once `Arrivals` has stamped it (the socket is read after the stamps).
  A tab opened on unread lines draws a "New" divider above the first,
  noted before `Intent::Panel` reads the tab; every way of hiding the
  window tells the machine `Intent::Panel(None)`. A lock line under the
  tabs says the conversation is end-to-end encrypted and opens the safety
  numbers. Whispers read `To Bob:` / `From Bob:`. A list scrolled more than
  half its height up shows the log's pill as "Back to the latest".
  `reduce_motion` ends every movement on its first frame.
- **Per-tab filters** (`⚙`) ride in `Preferences.chat` (`ChatPrefs.tabs`), so
  they follow the account; the Group tab shows one group at a time
  (its dropdown), All shows every group with its name as the prefix.
- **Keys.** The composer holds every key but the F-keys while it has the
  caret (`ChatUi::holds_keyboard`, told to the table as
  `outside::OuterKeys::chat` and asked by `KeyClaims`, `KitHolds`, the
  shell's walker and stack). A press outside the chat's surfaces
  (`ChatSurface`) gives the keys back.
- **Presses act on release** (`social::released`): a panel that closes on a
  click is still standing when the pointer comes up, so the release cannot
  land on the lobby control under it.
- **Drawer, toasts, sheets.** The friends drawer (requests, table and group
  invites, friends by presence with Whisper/Watch/Invite and a `⋯` menu,
  groups with their menu, recent players, blocked, the status menu of
  §"The contact status", Chat & privacy)
  (owner, 02.12.2026) offers as recent players only people a game was
  played with (not watched, not a waiting room), newest first, and none
  who is a friend, blocked or on either side of a request: a request sent
  shows as outgoing at once and the suggestion stays away until it is
  withdrawn. Its rows never wrap: a name and its muted second line end in
  "…" beside the row's buttons, which have the dialogs' 8 px corners. It
  is open by default and docks at the right below the header, full height,
  with a scrollbar; it slides in and out (0.18 s) while the header's
  siblings give it their room (each lets go of a fixed width, `Squeezed`,
  and gets it back), and slides over the table at a table. Card links in
  the chat (history and composer) preview as a pool row does, from the
  compiled pool until the builder's has come. Toasts with buttons stay until answered. A
  message's toast shows the line that raised it (`ChatToast::line`), never a
  later or hidden one, as one line of at most 80 characters
  (`Body::preview`), and its words stand at most five lines high. The
  encryption notice stands the first time the chat opens on a device, and
  from every lock; Chat & privacy holds the server settings, history length,
  sounds, this account's devices and Forget this device.
- **Light** (owner, 29.10.2026: a more attractive chat input and window,
  with light shader animations): one small UI material
  (`chatglass`, which the chat cues and the table's glass panels wear too;
  `shaders/chat_glass.wesl`, uniforms only) laid as light
  over the window and the composer's box, never over the middle of what is
  read. The window wears a rim of light just inside its rounded edge (on
  the edge itself the 1 px border covered it), brightest along the top, and
  for 0.9 s after a **chat** line arrives a band climbs its sides from the
  foot, where new lines appear, washing a little way in (a game log line
  arriving in the table's window moves its row and lights nothing). The
  composer's box lights its rim and carries a glint round it every 3.2 s
  while it has the caret; without the caret, a faint rim and nothing that
  moves. Two
  materials serve every surface, written only when the caret comes or goes,
  `reduce_motion` changes or a chat line arrives; the band and the glint
  move on `globals.time`, so a resting chat writes nothing
  (`a_resting_chat_writes_no_light`), and `reduce_motion` holds the glint
  still and draws no band. Its cost is under what a GPU trace tells apart:
  the lobby with the window open and the glint running drew 2.54 and
  3.68 ms of fragment work a frame with it and 3.59 and 3.56 ms without
  (`/hide chat_glass`, two interleaved rounds of Metal System Trace at
  Retina, 30.10.2026), the rounds differing more than the switch.
- **What counts as unread** (owner, 15.12.2026). The public lobby channel adds
  to no count (header bubble, pill, tab, bell) unless the line mentions this
  player (`Body::mentions_tag`): whispers, team, groups and table chat do.
  Opening a tab clears its count. A line in a group the window is not
  reading toasts as well (`ChatPhrase::ToastGroupLine`; at a table the peek
  line stands for it). The head's minus folds the lobby window to its head
  and unfolds it again, and a tab pressed on the folded head opens it
  (`ChatUi::toggle_minimised`, `unfold`); before, the folded head had no way
  back. Seen on screen 16.12.2026 (local stack, whisper, group and mention
  arriving with the chat closed): the count pills were 14 px with 9 px
  digits and read poorly, so they are 18 px with 11 px digits and a dark rim
  (`window::COUNT_PILL`, the header's bubble and bell badges likewise), and
  the header bubble's badge beats once, 1 to 1.35 and back in 0.6 s, when
  its count rises (`BadgePulse`; a transform, so no layout moves). The
  dev-control seed takes `{"arrivals":[{"kind":"whisper|group|team|lobby",
  "text":"..","mention":true}]}`: lines filed as a sealed one would be
  (the seed has no keys), unread and with their toasts.
- **Where things stand** (played 29.10.2026). The header's chat count is a
  badge on the bubble's shoulder, out of the row (it lay over the word's
  last letter). Unlocked, nothing floats and nothing locks the chat again:
  a "Lock chat" pill stood free at 42 % of the width, over the lobby and
  over the hand at a table, then in the composer, and is gone since
  12.11.2026 (the owner: security must not make the interface worse; the
  keys go with sign-out, account switch and quitting). Locked, **Unlock chat**
  stands where the chat's pill would: the lobby's bottom-left corner, beside
  the memorial's caption where the window is short enough to share its band
  (`window::pill_left`; the pill had covered half of it), and at a table
  under the arrangement pill. At a table the friends drawer ends above the
  hand zone, whose top is the bar with the HUD's own doors (#389: run to the
  window's foot it covered them and a press on one answered nothing).
- **Sounds** use the shared short-effect bank. Chat preferences and quiet
  status apply before playback.
- `/state.chat` reports the machine and the window and every chat control
  where a pointer would press it (`controls[].press`).
- **A person's disc.** Wherever a person is shown they wear one disc
  (`shellkit::avatar::disc`): their picture where the client holds one
  (`avatar::Portraits`, kept by the account's tag and worn only by the
  whole handle Baylee Central knows it by), else a monogram on a
  tinted ground. Letters and tint are Baylee Central's own rule
  (`client-core::avatar`: the first letter of the name, or of its first two
  words; one of six tints by Central's hash over the tag in decimal), so one
  person has one colour in the client and on the website. A friend who is
  offline keeps theirs at half strength. `avatar::wear_portraits` gives a
  disc its face when it is spawned and again only when `Portraits` changes.
  The header's account pill is the disc, the name, and the tag quieter
  after it.
- **Profile pictures** (owner, 19.11.2026; desktop only, `src/portraits.rs`,
  decisions in `client-core::portrait`). A picture uploaded on Baylee
  Central's website is drawn in every disc of its account, moving where it
  moves; a disc without one keeps its monogram, and so does every failure,
  without a word above `debug`.
  - *Keys.* Central names a picture only by a random key, new at every
    upload, in answer to `SocialRequest::Pictures` (at most 300 tags). The
    client asks for the near tags only: the account itself, its contacts and
    requests, and its groups' members, which cost Central no lookup. It asks
    a new tag when it appears, everything again every 10 minutes and after a
    push from Central's socket (contacts, chat, presence; at most every 2
    minutes), one request at a time on the account worker and never through
    the chat bridge, so a refusal or a silence touches no chat poll, backoff
    or session. A refusal (a Central whose native listener does not answer
    the request, as before its M6) is quiet for 30 minutes; no answer backs
    off from 30 s to 10 minutes. A game gateway's tags (a recent player, a
    ranking's row) are not asked: they need not be Central's. The assigned
    opponent in a ranked curtain can use the stranger budget when Central
    verifies their handle. That budget is shared with "find or add". A disc wears
    a picture only under the whole handle Central knows the account by: a
    gateway keeps its own accounts' tags, which may equal a Central
    account's, and such a stranger keeps the monogram it already shares
    with that account. The answer is
    the only authority: a tag it leaves out (no picture, a block either way,
    a removed picture) wears its monogram whatever the cache holds, and a
    sign-out or another account forgets every key and picture.
  - *Bytes.* From the website's origin (`portraits::picture_origin`:
    `https://baylee.app`, or the loopback website a development build is
    pointed at), at Central's own path (`/api/v1/pictures/{key}.png`,
    `.sequence.avif`), on a thread of its own (`portraits/fetch.rs`), one at
    a time: no bearer, cookie or `Sec-Fetch-Site`, no redirect, no proxy,
    `https` except numeric loopback, the type the file is, a still at most
    400 KiB and a sequence at most 512 KiB (`Content-Length` and the body
    both). Only an account with a disc drawn is fetched. The raw bytes are
    kept in the cache directory by key (`pictures/`, 64 MiB, oldest first)
    and read back through the same decode.
  - *Decode.* A still is Central's PNG master, exactly 256 px square, read
    by the `image` crate with limits. A moving picture's sequence is read by
    the parent with `baylee-avif`'s safe `Sequence::read` under
    `Bounds::PICTURE` (256 px, 100 frames, 512 KiB, 10 s), which also gives
    the frames' durations, and decoded by this executable started again as
    `--picture-frames` (`portraits/helper.rs`, the PM's decision of
    19.11.2026 that the review of 12.11.2026 asked for): the file on stdin,
    exactly 256 × 256 × 4 bytes of RGBA per frame on stdout, an empty
    environment, killed and reaped at 10 s; a crash, a hang, a byte too many
    or too few or a failed exit refuses the picture and its still stands.
    Everything is kept at 128 px, alpha-weighted (`portrait::halve`); a clip
    is decoded once per key and only while one of its discs is seen, and
    the clips held are bound to 48 MiB, those seen longest ago let go first.
  - *Drawing and pacing.* One `Image` per picture, laid into `Portraits`
    for every tag that wears it. `portraits::play` writes that image's
    pixels only when the frame shown changes, by the picture's own
    durations (a frame under 20 ms plays 100 ms, as browsers play it; the
    passes repeat for ever, as `baylee-avif` does not read the loop count
    Central keeps), so a playing picture writes no disc, no `Node` and not
    `Portraits`; only bevy's own `mark_images_as_changed_if_their_assets_changed`
    marks each of its discs' `ImageNode` once per frame change (`/changed`,
    19.11.2026: 11 in 120 frames with one disc playing, none with it
    unseen). It asks for no frame: it rides the frames the pacer draws
    anyway (§"Frames and graphics settings"; at least 30 a second while the
    window is seen).
    Under `reduce_motion`, with none of its discs seen
    (`InheritedVisibility`), and while the window is minimised or occluded,
    the still stands.
  - `/state.portraits` says the lookup (`asked`, `asking`, `quiet_until`,
    `origin`) and every disc drawn: `handle`, `visible`, `picture` (its face
    is the picture), `moving`, `frames` and `frame` (`null`: the still).
    `/seed {"portraits":{"af03":"moving"}}` (dev-control) lays a picture in
    without Central's lookup and keeps it: `"still"` and `"moving"` write
    fixtures to the cache directory (the moving one is the client's test
    sequence), a real key's 32 hex digits (`":moving"` after them for one
    that moves) is fetched from the development Central's website; the rest
    of the path is the shipped one.
- **A person's card.** The pointer resting 0.32 s on a name (a chat line's
  `ChatName`, a friend's or a recent player's row, the account pill; any
  node carrying `shellkit::avatar::PersonLink`) opens that person's card
  (`social::card`): the disc on a band of their tint, the name and tag (a
  nickname first, the handle under it), a friend's presence and place, how
  the account stands to them ("Friends for 3 months", a request either
  way, blocked, a guest) and when it last played with them (the recent
  players list). `client-core::social::card` decides every line from what
  the client already holds. The gateway tells nobody another player's games
  or wins, so the one statistic is on the account's own card: its decks'
  games and wins on this device. One node outside every retained tree, as
  `lobby::hint` is; once a card stands the next name is handed it at once,
  and a gap of 0.12 s between two rows does not take it down. It opens and
  leaves on the HUD's curves (`hud::motion`) about the corner it hangs
  from, the disc a beat after the card; `reduce_motion` cuts both. A row's
  card stands beside the row, never over the next one. It is never
  pickable, any press puts it away, and nothing is written once it stands.
  Names are plain text on one line, cut at 28 characters.
- **The window's glass.** The lobby chat window, the contacts drawer and
  the chat's sheets wear the client's one glass in its reading density
  (§"One glass for every container"): glass over the painting, where the
  flat ground before it was a slab. The field a line is written in is
  opaque, so nothing behind the window reads through the words being
  typed.
- **The window moves** (owner, 26.11.2026: "es soll bitte auch
  dragable/moveable sein"). In the lobby the player drags the window by
  its head's free band (a tab or a tool is a press, never a grip; the
  pointer is an open hand there and a closed one while it moves). The
  place is the window's lower-left corner in unscaled interface pixels
  (`social::window::place`, `ClientSettings::chat_window_at`), kept per
  device beside its size and written once when the drag ends; the
  default, and a window dropped within 10 px of the foot, docks on the
  window's foot with only its upper corners round, and anywhere else all
  four are and it stands on the solid glass, since it may then lie over
  other panels' words. Every frame holds the whole window inside the screen, less the
  contacts drawer's room, so a place kept from a larger screen or a window
  grown by its corner is moved in, never cut. Minimised, the head docks on
  the foot at the same left; at a table the window keeps its place by the
  log and does not move.
- **Nothing listed is an empty state** (owner, 25.11.2026: empty states for
  lists). The contacts list with nobody in it says how a contact comes in
  (type a Name#tag above, or click a name in the chat), or, for a guest,
  that contacts come with an account; a search that finds nobody says so
  with the words searched (`drawer::nothing_listed`), never a bare hole under
  the search box.
- **Asked first** (owner, 25.11.2026: confirmations where they matter).
  Removing a friend, blocking someone (from the contacts' menu or a chat
  line's), leaving a group and deleting one stand a question first
  (`social::sheet::Ask`, a narrower chat sheet on the reading glass): its
  head names who or what, its body says what follows (blocking can be lifted
  under Chat & privacy, a deleted group cannot come back), and it offers
  Cancel beside the step's own word in the danger ink. `Esc` and a press
  beside the sheet are Cancel; nothing is sent before the step's button.
- **Framed as the shell's windows are** (owner, 19.11.2026: "Das Layout von
  Kontakte, Chat und Profil passt nicht zum Layout der anderen Fenster und
  Dialoge"). The chat's surfaces take their frame from `shellkit`, not from
  numbers of their own:
  - *Rim and rules.* Every chat surface, menu, dropdown and person's card
    wears the glass's rim (`glass::rim`); `rows::GLASS_EDGE`
    (`tokens::SHEET_EDGE`) edges the pills and the light rules inside, and
    `rows::GLASS_RULE` is `tokens::BORDER` (the hairline under a sheet's
    head and over its foot).
  - *Radii.* `RADIUS_PANEL` (14) for the lobby window's upper corners (it is
    docked on the window's foot, so the lower ones are square; at a table it
    keeps the log strip's), for every menu and for the card; `RADIUS_CONTROL`
    (8) for every button, field and menu row. A surface's clip is a
    rectangle, so the band at its top rounds itself to the radius less the
    border (the window's head, the card's tint band).
  - *Elevation.* The kit's tiers: `elevation_floating` under the window,
    `elevation_popover` under menus, dropdowns and the card (which adds the
    person's tint as a breath of light), `sheet_shadow` under the chat's
    sheets, `elevation_control` under the pills. The chat keeps no shadow of
    its own but the drawer's, which falls to the left because the drawer
    stands on the right edge.
  - *Head and foot.* The drawer's head is `surfaces::dialog_header`: the
    badge, "Friends" at the panel heading's size, the account's handle as
    the second line, and `surfaces::sheet_close_button`. The window's tab row
    and the drawer's head have no ground of their own, one rule under them;
    the composer's band and the drawer's foot wear `surfaces::FOOT_WASH`.
    Head, list and foot of the drawer share the kit's panel padding
    (`ShellMetrics::pad`).
  - *Buttons.* The drawer's actions (Accept, Decline, Status, Chat &
    privacy, New group, OK, Cancel) are `controls::button_compact`, pressed
    as the chat's controls are (`UiButton` and a `DrawerPress` on the kit's
    hit wrapper); a row of them shares the width through
    `surfaces::dialog_button_row`. Under a pointer the wrapper is let down
    to its face, so a request's row keeps its height.
  - *Grounds.* Menus and the card stand on the solid glass, as the kit's
    menus and popovers do; the window, the drawer and the chat's sheets on
    the reading glass, as every other panel does (§"One glass for every
    container"). The Tower's panel at a table keeps its own ground under
    its gilded rim.
  - *Sizes.* `social::zoom::Shell` holds the kit's `ShellMetrics` for the
    chat (the lobby's window and text step; at a table the default step on
    1920 × 1080, since `UiScale` grows the chat there), and its factor is
    the chat's zoom, so a kit control and a chat row grow together.

### The contact status

The owner's decision of 19.11.2026: a player chooses how friends see them,
**Online**, **AFK** or **Offline**, and the client says on its own whether
they are **playing** or **at a table**. Baylee Central keeps the choice, for
every device and gateway of the account, and never stores what the account is
doing (Central's `docs/push-socket.md` §"Status"; types in
`central_api::presence`, re-exported as `client_core::social::presence`).

- **The choice** is made in the drawer's status menu (`DrawerPress::Status`:
  three rows with a check on the chosen one) or by `/online`, `/away` (`/afk`)
  and `/offline` (`/invisible`). `Social` shows it at once and hands the
  bridge `Effect::Choose { choice, was }`; `social/central/status.rs` sends
  one request at a time on the account's worker, the latest choice winning.
  Central's answer is the stored choice. A refusal puts back what Central last
  kept and says so in a toast (`ToastStatusRefused`; `ToastStatusTerms` when
  Central's terms changed under a running session: no chat session starts
  while terms wait at a sign-in, so only then can the choice meet them, and
  the toast does not open their sheet, which stands at the next sign-in).
  The choice is also kept in the chat's state file, so the menu is right
  before Central has answered.
- **Until Central has said the choice** after a sign-in (`Social::await_choice`;
  it comes as the push socket's `me`, or from `presence_choice`, asked again
  a minute after a failure), the client tells its game gateway `invisible`:
  an account that chose Offline on another device is never shown by a
  gateway in between.
- **Offline is offline everywhere.** Once its push socket has said who is
  online, Central alone decides whether a friend
  is shown and whether as away (`contacts::shown_by_central`); a game
  gateway's presence only adds the table's name where it agrees with what
  Central says the friend is doing, or Central says nothing. A friend Central
  does not list is offline whatever a gateway says. Until the socket has
  spoken (it is down, or a Central without one), the gateway's word stands as
  before the status: a friend who chose Offline tells its gateway so too.
  The gateway is told the
  choice as its own `Status` (`Social::status`): Online → `online`, AFK or
  ten idle minutes → `away`, Offline → `invisible`. An older Central whose
  frames carry no `states` reads every listed friend as online; one that
  rejects the reading of the choice while the session still stands
  (`check_active`) keeps none, so what this device kept stands and the
  account is uncovered (a choice sent there is refused). A rejection alone
  is no answer: an ended session is rejected too.
- **What the client reports** (`social::doing::doing`, said by
  `Session::report_presence`): `Playing` from the moment a seat is handed
  over, online or against the house AI, until the result stands; `Table`
  while the player has a chair at a table that has not started; nothing while
  watching, in a replay or in the deck builder. With it goes whether ten
  minutes passed without input (`AWAY_AFTER_MS`). It is said after every
  `ready` of the push socket, since Central forgets it with the socket, and
  then only on a change, at most once in 2.5 s (Central takes 30 a minute).
- **The table goes with it** (owner, 19.11.2026: a friend sees which table a
  friend sits at through Central; Central's `docs/push-socket.md`
  §"Tables"). `social::doing::shared_table` names the game the player plays,
  or the table it waits at, as the lobby lists it: the gateway's origin
  (`doing::origin_of`: canonical, so a friend can compare it), the game id,
  the name (invisible characters dropped, at most 64 characters), the seats
  and how many are taken. It names none for a game against the house AI, a
  game the listing does not hold (whether it has a password is then not
  known), a table with a password, or one outside Central's bounds
  (`presence::Table::valid`). The bridge sends it (`central/status.rs`,
  `shared`) only while the game gateway's `share_table` is on, and only once
  the gateway's snapshot or the player has said that setting: before, it is
  the default, which shares, so nothing is sent (the side to err on). A
  setting the player changes reaches the merged snapshot at once
  (`central::request`), so a report without the table follows within 2.5 s
  and a later snapshot cannot put back the gateway's earlier word. And only
  after the socket's `ready` said `"tables":true`: Central's requests refuse
  unknown fields, so an older Central would refuse the whole report, activity
  and all; there the client sends none and friends read "At a table" as
  before. A taken seat, a rename, a password set or the player getting up
  changes the report and is said again.
- **A friend's row** reads "Playing" or "At a table" where only Central knows
  (`PlaceInGame`, `PlaceAtTable`; an unnamed place is `Place` with an empty
  name, read through `contacts::place_name`), and the table's name where the
  friend shares it. The push socket's `table` frames (`lobby/central.rs`,
  `take_frame`) keep each friend's table in `Seen::tables`, only within
  Central's bounds, forgotten when a frame clears it, a `presence` frame no
  longer lists the friend or the socket goes, and at most 300 at once.
  `contacts::shown_by_central` takes, in this order, the game gateway's own
  place of the friend where it agrees with Central, then the shared table,
  then a place without a name; the shared table gives the place its name,
  seats and taken, and its game (to join or watch) only when its origin is
  the gateway this client is signed in to. At another gateway the row shows
  the name and nothing to press; nothing is ever dialled because a friend
  named a gateway, and the name is drawn as plain text. Both sides spell the
  gateway's address as `gateway_list::moved` does before taking its origin,
  so once the live gateway's former address is listed there (#402) friends at
  its old and new address meet; an address that list does not know counts
  as another gateway (the safe side).
- **While a game runs** the lobby's feed rests (the seat has its own socket),
  so the table a running game names is the listing's row from before the
  seat was handed over; a game the listing never held (a page or a search
  that did not show it) is reported as playing without a table.
- **Join table and Watch game** appear in the friend's drawer menu and on
  their chat messages (`social/friend_table.rs`). Both require a shared id
  at this gateway and an online lobby outside a duel. An open menu tracks
  changes and the press checks the same friend, game and action again.
  A waiting table needs a free human chair (house chairs count as occupied)
  and the player must have no seat. A running game offers Watch. A local
  listing can rule out a locked, finished, full or already held table, a
  reserved rematch chair or a game closed to spectators. A filtered page
  may omit a shared table entirely, so the gateway still decides access.
  Both use the normal lobby paths (`Intent::Join` → `ChatJoins` without
  an invite, or `Intent::Watch` → `Lobby::watch_table`).
- **Do not disturb is no status** (owner, 19.11.2026: a mute switch). It is
  the menu's fourth row and `/dnd`, kept on this device (`Social::quiet`):
  the chat's pop-ups and sounds rest, friends see nothing of it. `/busy` is
  gone, and the client no longer tells a gateway `dnd`.
- **Without a Central session** the three choices go to the gateway alone, as
  its `online`, `away` and `invisible`.

### Inviting friends

The owner, 26.11.2026: Baylee Central's friend invites in the client, "schön
und sauber umgesetzt", deep links allowed. A single-use link a player hands
to someone, who becomes their friend by opening it, also while Central's
registration is closed (its wire is `central_api::social`'s `FriendInvites`,
`CreateFriendInvite`, `RevokeFriendInvite`, `RedeemFriendInvite` and the
public `FriendInviteInfo`). The account's calls are `baylee-account`'s
(`account/invites.rs`); the sheet's words and decisions are
`client-core::social::invites`; the sheet is `lobby::invites`.

- **The door.** The contacts drawer's foot carries "Invite a friend…" beside
  New group, sharing that row, in the lobby and only while Baylee Central
  is signed in: the invites are Central's, and their sheet is the lobby's.
  Where invites reach, the empty contacts list (`drawer::nothing_listed`)
  names the link from the foot beside a `Name#tag` and a name in the chat
  (`ContactsEmptyHintInvite`); the foot carries the button, and the empty
  state does not repeat it.
- **The sheet** (`SheetWidth::Small`, a fixed height whose body scrolls, so
  nothing in it moves as rows arrive). The head names it and says what an
  invite is. The form: how long the link holds (1, 3, 7 or 14 days, 7 to
  begin with), a name only the player sees, a greeting for the invite's
  page and, where Central says it can mail (`mail_available`), an address
  Central mails the invite to; where it cannot, a quiet line stands in the
  address's place, the same height. Create stays held while every invite
  the account may have open is open (`active_limit`, "All 10 invites are
  open…"), and a refusal is said in the line under it, which is always
  there. The fields are the kit's (`ShellField`), capped at Central's own
  bounds, and the first takes the keys when the sheet opens; Enter in a
  field makes the link.
- **The link, once.** Central keeps only a digest of the code, so the link
  is shown once: over the form it came from (the form is hidden, not
  removed, so the list under it never shifts), with its QR code
  (`shellkit::qr`), the address in full, Copy link, Make another, until
  when it holds and that it is shown only this once; with an address, that
  the mail went out (or did not). It pops in on the kit's curve; "Copied"
  fades in under Copy and out again in its own line. The link is the
  website's invite page in the player's language
  (`invites::share_url`: `{website}/{lang}/invite/{code}`), which anyone can
  open with or without an account or the client. It lives only while the
  sheet shows it and is wiped when it goes (`Zeroizing`).
- **The list** under the form: the account's invites, newest first (Central
  lists at most 100), filtered Open, Accepted or All, with how many are
  open of how many may be. An open one shows its name (or the day it was
  made), how long it still holds and Withdraw; an accepted one wears the
  disc of who took it up and says who and when; a withdrawn or expired one
  is quiet. Withdraw asks first ("Withdraw this invite?", Cancel and
  Withdraw; `Esc` and a press beside it are Cancel) and holds Withdraw while
  Central withdraws it. A skeleton stands until the first list came, a line
  with Retry if it could not be read, and an empty state otherwise; a list
  read before stands while it is read again.
- **Requests.** One at a time on the account worker (`central::Handle`),
  never through the chat's bridge: the list when the sheet opens and after
  every change. A worker that stopped is an answer (unreachable). Signing
  out or another account closes the sheet and forgets the list.
- **Keys.** The sheet's focus order is `invites` (close, validity, the
  three fields, Create, Copy, Make another, the filter, each Withdraw), the
  question's `invites-withdraw`; while the sheet stands it holds the keys
  (`KitHolds`). `Esc` closes the question, then clears a field with text,
  then closes the sheet. Entering a game closes it.

## Embedding (the open-world plan)

`DuelPlugin` creates no window and no schedule of its own. An application adds
it, installs a host, and sends `DuelCommand::Open`; the duel takes the screen
and returns it on `Close`, reporting through `DuelReport`. `DuelSet::{Sync,
Input, Present}` let the host application order its own systems around it.

`Close` now really does hand the screen back: the 3D stage was always torn down
there, but the overlay was not, because nothing had ever closed a duel and come
back to something else. `hud::despawn_overlay` runs beside `table::despawn_stage`
and resets `HudRevision` with it — a revision describing a tree that no longer
exists would make the next duel's first frame skip its own rebuild.

## Updating

A desktop build updates itself (#326). An Android build checks the same way
and links to the download page, because only its player can install the new
version (`update::phone`, `docs/mobile.md` §"Updates on Android"). A browser
build has no updater (the page is the update), and neither has an iOS one;
both compile `baylee-update` out. `update::controls` draws its switches on a
desktop alone.

**Checking.** A thread of its own (`baylee_update::service`) asks
`https://api.github.com/repos/AceVik/baylee/releases?per_page=10` at start
and every six hours: no account, `User-Agent: Baylee/<version>`, the last
`ETag` sent back (a `304` does not count against GitHub's limit), and after a
`403`/`429` nothing until the limit's reset. Drafts are skipped; a stable
build is offered stable releases only, a pre-release build both, ordered by
semver precedence (`0.1.0-beta.10` after `beta.9`).

The first check leaves as early as the client can (owner, 22.10.2026:
"check as quickly as possible"): `update::native::begin` runs in
`standalone::run` right after the settings store opens, before the window,
the renderer and the lobby are built, and starts the thread, whose first
request leaves at once. The log says how soon: in the live check of
22.10.2026, a debug build, "begun 3 ms after the process started" and "first
check asked 5 ms after", where the plugin's build (the old start) came at
317–356 ms. `begin` runs before Bevy's logger exists, so what it says is kept
and logged once the plugin is built. With automatic checks off it still
makes no request at all.

**Staging.** For a newer release it fetches the archive's `.sig` and
`.sha256` (two short lines) and then the archive for its own target
(`baylee_build::TARGET`, which names a fallback build's variant too, `docs/releasing.md`
§"The fallback build")
into its per-user state directory, and checks the size, the `.sha256` (a
sanity check against a broken download, nothing more) and the Ed25519
`.sig` against the keys compiled into the client (`sign::TRUSTED_KEYS`, a
list so a key can be rotated). Only an archive whose signature verifies is
unpacked (no path out of the folder, no link out of it) into `new/`, and
the signed internal folder must name the exact offered version and target;
only then is `staged.json` written. An unsigned archive is never
downloaded, and a refused one is deleted with its part; the notice then only
links to the release page.

The signature and the checksum are computed as the bytes arrive when one
connection fetches the archive from its first byte, and in one pass of
1 MiB reads after it otherwise (`sign::Verifier`): the archive is no longer
read whole into memory for the signature, as it was. `ed25519-dalek` offers its
streaming verifier only under `hazmat` and with the plain equation, so the
two refusals `verify_strict` adds are made before any byte is fed: a key of
small order is never used, and a signature whose `R` is not a point or of
small order is refused (`strict_stream_agrees_with_verify_strict` and the
small-order forgery test hold the stream to `verify_strict`).

**Downloading** (`baylee_update::download`, 29.11.2026). Until then a
download had one connection, no retry and a 60 s budget for the whole body
(ureq 3's `timeout_recv_body` is a total, not a silence timeout): any line
slower than about 2.5 MB/s failed a 150 MB archive every time, and a dropped
connection threw away what had arrived. Now:

- The archive goes into `<name>.part`, sized to the whole archive at once,
  with a record beside it (`<name>.part.json`: the release's own stable
  download address, never the storage address it redirects to, the tag, the
  asset, its size, `ETag`/`Last-Modified`, and how far each segment has
  got), written every 2 s after the part's data is flushed.
- A later attempt at the same asset (the next check, the next start, a
  resume) continues with `Range` and `If-Range`. A `206` with the expected
  `Content-Range` sends only what is missing; anything else (the file
  changed, ranges not honoured) begins again from nothing, as one stream.
- An archive of 16 MiB or more is cut into 8 MiB segments. The first request
  asks for the first one alone: a `206` naming the listed size proves the
  server honours ranges, and four connections (at most six) share the rest,
  each writing at its own offsets. A `200` is the whole archive in one
  answer and is read as one stream, with no request spent on asking first.
  "Parallel downloads" in the settings switches this off.
- A connection that drops, stalls (no byte for 30 s, ureq's per-read
  timeout) or is answered `408`/`425`/`429`/`5xx` is tried again from
  where it was, after 0.5 s doubling to at most 15 s with jitter, or as long
  as a `Retry-After` says (at most a minute); six attempts in a row without
  a byte, and the download fails, keeping what arrived. Reasons are a few
  words (`HTTP 503`, `stalled: no data arrived`), never an address or a
  header, so a storage token never reaches the log.
- Before the first byte the volume must have room for what is missing plus
  64 MiB, and before unpacking for what the archive unpacks to (the zip's
  directory, the gzip trailer); a full disk is said as such.
- A zip is unpacked in two passes: names, folders and links in order, then
  the files, largest first, over up to four threads, each through its own
  buffered handle.

**Reporting.** The thread says how far it has got (`service::Report`):
a check begun (with when), what is offered (`Stage::Offered`: version,
release notes, size, asset, target, before anything is fetched and whether
or not it may install), found, the download as it arrives, every retry
(`Stage::Retrying`: attempt, of how many, the pause, why), verifying,
unpacking, and the check's end (`Report::Done(Outcome)`). `progress::Meter`
turns the reads into at most four readings a second, always the first and
the last, so the readings a client sees add up to the archive; its rate is
smoothed over a 3 s time constant and said only after 0.75 s of download,
and the time left follows it. A reading also carries the average and peak
rate, the time since the attempt began, how many connections are reading,
the bytes resumed rather than fetched (`reused_bytes`) and the retries; a
client keeps the rate's last sixteen seconds in a `progress::History` for a
small graph.

**Pause, resume, cancel.** `service::Command::Pause` stops a download at
once (the door sets the shared `download::Control`, read between reads) and
keeps the part; `Cancel` stops it and deletes the part. Either holds the
thread: no automatic check starts until `Resume` or "Check for updates".
A client that quits in the middle is a pause: the next start continues the
download. A download that fails is said as such ("tried again at the next
check"); the next check, or "Try again", continues it.

The update card keeps its four steps and controls in place across progress
samples. Only the fill transform animates between samples and reduced motion
applies immediately. Pausing freezes the speed graph. During a retry the
wait replaces the previous rate and time estimate. Open details follow
the transfer. Paused downloads can be discarded, and a failed check on
resume returns to a recoverable state. A manual check reveals a hidden
transfer without queuing a duplicate.

**Installing on exit.** The public executable is a permanent launcher; the
real client is `baylee-runtime`. On exit the updater places the verified
release in an immutable generation and atomically selects it with
`current.json`. The original executable and macOS bundle are never renamed
or modified. `activation.json` lets the launcher resume an interrupted
activation before starting the runtime; failed recovery retains its records
and leaves the previous client launchable. State and payloads are per-user,
isolated by the original package's canonical path (`docs/releasing.md`
§"Desktop launcher and recovery"). A read-only package still starts, with
automatic installation disabled.
The launcher in the package is only the first stage: it starts the selected
generation's own launcher, which does all this, so the launcher updates with
the client (`baylee_update::bootstrap`, the same section).

OS locks serialize staging and activation. Launcher and runtime both retain
a lifetime lease, including if the launcher dies first. A second launch is
refused while either is active. Once neither is active, the next launcher
may delete obsolete generations; it keeps the selected version, its
predecessor, and the untouched original package. The legacy rename journal
is not used for new installations; its rollback remains retryable on error.

**When it only links.** The notice says why: installing switched off, a
development build, a folder this user cannot write (the client never asks
for elevated rights; the `.deb`'s `/opt/baylee` is such a folder, and so is
a read-only folder holding an AppImage file, `docs/releasing.md`
§"Installers"; the notice names the folder and the system's error,
from the launcher's `launch::Blocked::ReadOnly`), an app macOS runs from a
read-only copy whose original it would not name, a missing or refused
signature, or a failed download.

**App Translocation (macOS).** A quarantined app opened where it was
unpacked (never moved by the Finder) runs from a read-only, randomised mount
under `…/AppTranslocation/<id>/`, new each time it is registered. Updates
never write the package, so the mount being read-only does not matter; what
did was the state key: the launcher hashed the mount's path, so every start
had a new, empty state directory (the owner's machine had two by 06.10.2026)
and installing was switched off outright. Now the launcher asks the Security
framework where the original is (`SecTranslocateIsTranslocatedURL`,
`SecTranslocateCreateOriginalPathForURL`, looked up with `dlsym`;
`baylee_update::translocation`) and keys the state by the original bundle,
the same key as when the app runs in place. Such an app is the player's own
download, so it installs updates; its folder is not probed, because that is
usually `~/Downloads`, which macOS guards with a privacy prompt. Only when
the framework would not answer does a `/AppTranslocation/` path still switch
installing off (`Blocked::Translocated`).

**Moving the app (macOS).** Where installing is off because of where the app
lies, and whenever macOS translocates it, the notice and the settings screen
offer "Move to my Applications folder" (`~/Applications`, always this user's)
and, where this user may write it, "Move to Applications for all users"
(`baylee_update::relocate`). The client copies the bundle it runs from (the
original package, or the update generation the launcher selected, which is
a whole release bundle with its own launcher) into a hidden temporary beside
the destination, keeping links, modes and the signature's files; removes
`com.apple.quarantine` from every entry of the copy; runs `codesign --verify
--deep --strict` on it; renames it into place (never over an existing app);
opens it with `open -n`; and quits. The copy's state is new, keyed by its own
path: it needs nothing of the old one, being a copy of the newest client.
The copy reads `moved.json` (beside the settings) at its first start and
offers the old package to the Trash (`NSFileManager` `trashItemAtURL:`, so the
Finder can put it back and no Full Disk Access is needed, which a rename into
`~/.Trash` would), or keeps it; nothing is deleted unasked.
Packages up to 0.1.0-beta.5 carry the old launcher, which switches
installing off when translocated; they are moved by hand once.

Live check, 06.10.2026, a packaged release build unpacked into a fresh
folder (a temporary one, and one in `~/Downloads`) with
`com.apple.quarantine` on every file: `open` ran it from
`AppTranslocation/<id>/d/Baylee.app`; the session named the original,
`translocated: true`, `writable: true`, and the state directory was
`sha256(original path)`. A staged update was installed on ⌘Q, and the next
start (a new mount id) ran the new generation from the same state directory
without a prompt. Files the translocated client wrote carried no quarantine,
and no privacy prompt for Downloads was logged. The copy made from the mount
had no quarantine left, passed `codesign --verify --deep --strict`, and
`open -n` ran it in place, not translocated, without a Gatekeeper prompt
(`spctl -a` still says "rejected" for an ad hoc signature; macOS only
assesses a quarantined app at launch).

**Development builds.** Only a build the release workflow made
(`BAYLEE_RELEASE_BUILD=1` at compile time, optimised, clean commit;
`update::native::is_release_build`) replaces itself. Any other build checks
and shows what it found, with "development build" as the reason, because the
folder it runs from is `target/release`, not an installation. Under
`dev-control` only, `BAYLEE_UPDATE_API`, `BAYLEE_UPDATE_VERSION` and
`BAYLEE_UPDATE_KEY` point it at a stub, make it pretend to be an older
version and make it trust a test key.

**The card.** `update::UpdateNotice` is what is shown, and `update::card`
draws it on the shell's kit: one card in the lobby's bottom-right corner,
408 px wide at the default text step and opaque, with an accent edge on its
left. Its title names the version beside a mark in the accent; while an
update is staged or fetched in the lobby, a four-step indicator
(Download → Verify → Unpack → Ready) stands under the title, followed by:

- **Downloading**: a slim bar, the share beside "Downloading…" ("45%",
  German "45 %"), and "45 of 150 MB · 3.2 MB/s · about 30 s left" under it
  (SI megabytes; what has arrived rounded down, so it never reads the whole
  early; the time left in steps of 5 s, then whole minutes, then "more than
  an hour"; `update/words.rs`). Below the bar sits a 32-bar rolling speed
  sparkline beside live statistics (average/peak speed, parallel connection
  count, resumed offset) or a gold retry status line ("Connection trouble …
  – retrying in 2 s, attempt 2 of 6"), with **Pause** and **Cancel** actions.
- **Paused**: gold accent, the bar frozen at what arrived ("45 of 150 MB"),
  with **Resume** and **Cancel** (keeping or discarding the `.part`).
- **Verifying**, **unpacking**: the full bar, "Verifying…" over "150 MB
  downloaded", then "Unpacking…" over "Signature verified".
- **Ready**: "Update X is ready", "Restart now and carry on right where you
  are – or later: it installs when you quit", **Restart to update** (the
  screen's one primary), **Install on quit** (hides the card, still installs
  on exit), and in the lobby **Remind me later** (`UpdateRequest::Defer`:
  hides the card and skips installing on this exit, keeping the update
  staged for the next start).
- **Failed**: why, in the system's words (or disk space needed vs free for
  `Manual::NoSpace`), a brief diagnosis hint for network or server trouble,
  **Try again**, **Copy details** (copies plain-text version/target/archive/
  transfer diagnostics to the clipboard without URLs or headers), and the
  release notes link.
- **Only a link** (installing off, a development build, a folder this user
  cannot write, a refused signature, or a cancelled download): why, the
  moves where one helps ("Moving the app", above), **Download** when
  cancelled, and the release notes; **Updated to X** after an update, with
  its release notes.

In the lobby **What's new** shows up to 40 lines of simplified release
notes. **Details** lists the installed and offered versions, build target,
archive size and publication date. Its transfer summary follows elapsed
time, average and peak speeds, parallel streams, resumed bytes and retries
while open. The final sample stays visible at restart. The signature badge
appears only once verification succeeds.

Each section can open independently. Toggling it keeps its header, the
other section, the meter and the buttons in place in the UI tree. Opening
an overflowing section reveals its start once. The slim scrollbar uses the
existing padding, so it leaves line widths unchanged. A stage or scale
change preserves the reading position for the same release. Closing a
section or enlarging the window clamps that position to the new range.
The restart and install-on-quit actions share a row where they fit, with
the reminder below in the lobby. Narrow windows stack the buttons, and
short windows let the pinned footer scroll separately from the text.

Every card but the ready one has a close mark, which hides it for the
session; **Install on quit** and **Remind me later** do that for the ready
one. It comes back only for news: another version, or one that has become
ready (`UpdateNotice::show`), so a card hidden during the download stays
hidden through its stages and returns once there is something to restart
into. Nothing plays a sound, takes the keyboard or covers the screen. At a
table no card stands but the ready one (§"Restarting into an update"); the
table menu's line says the rest and follows a download's share ("Downloading
update X · 45%"), and the settings' status line says the whole download line
or how long ago the last check finished. The pages open only over `https`,
or a loopback stub.

A reading updates the bar's width in tenths of a percent, its caption,
the statistics, the sparkline and any open transfer summary. Each part
compares before writing. Between readings a transform eases the fill
from its last visible position unless reduced motion is enabled. The card
reserves space for the first percentage and graph captions. An unknown
archive size shows a connecting state. During a retry the stale rate and
ETA disappear and the countdown advances even without a new reading.
`UpdateNotice::progress`, `speeds` and `retry` live separately from
`shown` so samples leave the card and table-menu controls intact.

The settings
screen has "Check for updates automatically" (off: no request at all, until
"Check for updates" is pressed), "Update automatically", "Parallel
downloads" (on by default; off forces a single stream), and "Check for
updates" with the last-checked timestamp, kept per device in `update.json`.

**Showing every state without a release** (`dev-control` only):
`POST /shell {"update":{"stage":…}}` feeds the card the reports the thread
would send, by the same path (`update/native/dev.rs`): `offered` (`size`,
`notes`), `found`, `downloading` (`received`, `total`, `rate`, `left`,
`average`, `peak`, `elapsed_ms`, `streams`, `reused`, `retries`, `sparkline`),
`retrying` (`attempt`, `of`,
`wait_secs`, `why`), `paused` (`received`, `total`), `cancelled`,
`verifying`, `unpacking`, `staged`, `failed` (`reason`), `nospace` (`need`,
`free`), `available` (`why`: `dev`, `off`, `unsigned`, `folder`, `cancelled`,
`other`), `updated`, `moved` and `kept` (the start's own cards, set
directly), and `simulate` (`size`, `ms`): a whole download in real time
through the updater's own meter on a line whose speed wanders (filling the
sparkline with a simulated retry around 40%), then verifying, unpacking and
ready. Point `BAYLEE_UPDATE_API` at a closed loopback port, and the real
check makes no request off the machine.

**macOS quarantine.** Files the client writes are not quarantined: macOS
marks a download with `com.apple.quarantine` only when the program that
wrote it opted in (browsers do), so the new `Baylee.app` starts without the
first-start warning the downloaded archive gave. What the live check of
27.09.2026 showed is in #326.

## Restarting into an update

Closing the native window or application is a disconnect, including macOS
Quit's direct `World::clear_all`: it never sends `POST /lobby/depart`.
There is no shutdown resource retaining a second session-token copy and no
global restart exception flag. The hosted game's reconnect policy applies
to both ordinary shutdown and updater relaunch; explicit table actions
remain separate. Native lobby tests exercise the real window-close systems
and direct world teardown against a bounded loopback HTTP recorder.

The owner, 09.10.2026 (beta.6): when an update is ready, the client
suggests a restart, and after it the player goes on at exactly the same
point, in a game too.

**The offer.** `Shown::Ready` (staged and verified) draws the ready card
("Restart now and carry on right where you are – or later: it installs when
you quit", **Restart to update** and **Later**; §"Updating"): in the
lobby's corner, and at a table at the top of the window. At a table it never appears in the middle of a question
of this player's (`client-core::resume::RestartOffer`): an update that
becomes ready while the player owes an answer is held until that question
is answered, and appears then, between that answer and whatever comes
next, or at once while nothing is asked. Against the house the player is
asked almost every frame, so "only while nothing is asked" would never show
it. Once it stands it stays (a panel, never a question, and it takes no
key) until "Later", which puts it away for the session. A download, a
failure or a link never stands over a table; the table's menu line says
them (§"Updating").

**Leaving** (`lobby/resume.rs`, `restart_on_request`). "Restart to update"
writes where the player is to `resume.json` beside the settings (`0600`,
atomically), leaves the relaunch helper behind with the handoff on its
pipe (`update::native::restart`, `baylee_update::relaunch`), and quits; the
staged update installs on the way out exactly as on any quit (`Updater`'s
`Drop`). The helper is the client's own executable run with
`--baylee-relaunch` (`main` returns before anything else for it): it reads
its stdin to the end, which is the old client ending, waits for the
installation's lifetime lock (the old launcher gone too; the launcher is
permanent in every package and refuses a second launch, so an older one
cannot be taught to wait), then starts the package's launcher with
`--resume` and the handoff on its stdin, and exits. The launcher passes
both to the runtime it starts, every launcher ever shipped included. A
client the launcher did not start (a development build) is started again
directly. `crates/baylee-update/tests/launcher.rs` runs the whole chain
through the real launcher, installed update included.

**What crosses** (`client-core::resume`). The file holds no secret: the
gateway, the username or that it was a guest, the lobby's screen, the
hub's tab, the open settings section, the deck open in the builder (its
unsaved rows are the builder's own draft, restored when the same deck
opens), a waiting room, the game (hosted: its id and seat; the house's:
its record file, the seat, the seat names and the engine's hash), and how
the table was being looked at (this game's arrangement, the visited seat,
the hand drawer, the question's fold, the zone browser). The handoff holds
the file's nonce and the session, and travels only through pipes; never a
file, an argument, the environment or a log. A hosted seat's own token
does not travel at all.

**Coming back** (`take_resume`, `drive`, `restore_the_look`). Only with
`--resume` is the file read; it is deleted as it is read, taken or not, and
a leftover file of a start without `--resume` is removed. It is taken only
with a handoff carrying its nonce and while it is ten minutes old at most
(`resume::accept`); anything else is a normal start with "Could not
continue where you left off". Then:

- **The house's game** is rebuilt from its kept record
  (`records::read_kept`, `host::LocalHost::resume`,
  `Session::resume_recorded`): every recorded input applied through the
  live answer path (log, counters, policy windows), every hash the record
  wrote checked, and the end compared with the hash the restart wrote
  down; a difference refuses it ("The game could not be rebuilt exactly as
  it was"), and the offline lobby opens instead. The record goes on in the
  same file. The house's answers are replayed, not asked again; what it
  plays from there on is its own. Local games are untimed, so no clock
  crosses.
- **A hosted game**: the gateway is chosen again, the session taken up
  again (a guest's from the settings, as ever; a Central account's bearer
  renewed on the first frame, its gateway found by the session that crossed
  since its list comes with the sign-in, and the old client leaving without
  signing out at Central, which would end the session here; Central itself
  asks for the password again, so chat stays locked and the session ends with
  its gateway token), and the first listing asks
  for the chair (`Lobby::resume_seat`, before any other chair, listed or
  not): `POST /lobby/games/{id}/seat`, which hands the signed-in account a
  fresh ticket for its own chair and only to it (`docs/protocol.md`; no new
  route). The engine held the chair meanwhile (`Deadline::StandIn`, the
  reconnect window, 180 s by default; the house stands in only after it,
  and only while another player is at the table: alone with the house the
  game was paused; `docs/protocol.md` §"Leaving, and losing the connection"),
  and the table says "Back at your table – your seat was held while you
  restarted" for eight seconds, or, where the seat's own view says the
  house stood in (the window had run out), that the house played for the
  player meanwhile. The lobby's screen is not put back under a game. A
  waiting room comes back as the room.
- **The lobby**: the hub's tab, the settings section and the builder with
  its deck, once the lobby has settled (at most 30 s).
- **The table**: once it has a view, its arrangement switch, the visit,
  the drawer, the fold and the zone browser, written once and only where
  they differ.

**What it does not do.** A browser or phone build replaces nothing and so
has no restart. A restart the player starts by hand (not through "Restart
now") comes back to the normal start; a hosted chair is then still found
by the listing as before (`reclaim_a_seat`). Windows hands the pipe through
a launcher started with `CREATE_NO_WINDOW` by inheritance, which is
untested on a Windows desktop as of this writing; a lost handoff is only a
normal start.

**Tests.** `client-core::resume` (the file's round trip, stale and foreign
files, the offer's timing), `gamehost::session::resume` (a record resumes
to the same game and goes on as one record; a lost line refuses),
`host::tests::a_house_game_restarted_in_process_resumes_to_the_same_hash`
(through the kept file, a lost step refuses), `lobby::tests::seating`
(the restart's chair first, a room as a room, the house's table offline),
`update::tests::the_restart_offer_never_interrupts_my_pending_decision`,
the launcher chain above, and the gateway's
`e2e_resume::a_restarted_client_takes_its_chair_back_with_its_session`
(socket closed mid-game, the chair handed back to the session, a stranger
refused, the old token dead, the same table). Live check, 09.10.2026, own
gateway, agent and database, dev-control (`/shell {"update_ready":…}`
fakes a ready update in a `dev-control` build, whose restart starts the
same build again): a hosted game against the house, the offer held through
the player's question and shown after the answer, Restart now, and the new
process back at the same table, seat, `seq` and hand, the zone browser
open as it was, with the held-seat note; an offline game at turn 5 back at
the same `seq`, hand and visit, and played on.

## The live gateway's address, and its move (30.10.2026)

The live gateway, Baylee Sanctuary, serves at `https://gateway.baylee.app`
since 30.10.2026 and at `https://baylee.acevik.de`, its first address, as an
alias. The client still pins the first address (`gateway_list::PINNED`): it
follows once Baylee Central takes tickets for the new origin, in a step of
its own (#402) that makes the new address `PINNED` and the old one `FORMER`.
Until then `FORMER` is empty, the mapping below leaves every address as it
is, and the tests that need the old spelling are ignored with that reason.
The old host stays an alias until a release with the new address is widely
installed; after that it only redirects. Nothing a player kept under the old address may be lost, and an
installed client must keep working beside a new one on the account's other
devices, so what holds the address is moved in one of two ways.

- **Read under the new address** (`gateway_list::moved`), because the
  device's own files are read by one client version at a time:
  `client-settings.json`'s list, uses, guest tokens and accepted terms
  (`ClientSettings::moved` on load; a guest kept under both addresses keeps
  both, neither token is overwritten), `resume.json` and the crash report
  written by the client an update replaced, the account's synced list as
  this client shows it (`renamed`), and an address typed or proposed by a
  link (`gateway::normalize`, `links::propose`).
- **Kept under the first address** (`gateway_list::keyed`, `KEYED`), because
  they cannot move without loss: the vault's scope, which is both its folder
  name and its AEAD associated data, the legacy chat folder, the keychain
  slot, and the account's chat records, which an installed client on another
  device matches with `==` (a miss there makes it generate a second chat
  identity). The account's synced gateway list is written in this spelling
  too (`filed`), so an installed client shows its own pinned row and no
  second one.

A Central sign-in gives chat the authenticated account archive. Chat never
unlocks local password vaults. Both official gateway addresses share the
same Central chat scope (`gateway_list::chat_origins`). A browser's
`localStorage` belongs to the page's origin: `/play/` on the new host starts
empty, and a browser guest kept on the old host stays there. Tests:
`gateway_list` (the mapping), `settings` (a file from before the move),
`vault::password` and `restore` (the vault and the chat records),
`lobby::central` (the account's list). The gateway's side is in
`docs/central-login.md` §"The official gateway's aliases" (#402 is the switch that ends it).

## Links from the website

The owner, 30.10.2026: baylee.app's gateway list links into the client,
the client handles the player being signed in or not, and a link never
does anything with consequences before the player confirms. The design and
its open questions are `docs/proposals/deep-links.md`; this is slice 1 of
it, and the client's half of slice 3, signing in from the website (owner,
10.11.2026; §"Signing in from the website").

**The links.** `baylee://open` starts the client or brings it forward.
`baylee://signin` does that, and opens Baylee Central's sign-in where
nobody is signed in. `baylee://gateway/add?origin=<origin>` proposes a
gateway: the origin percent-encoded, `https` and a DNS name with an
optional port, nothing else (a `dev-control` build also takes a numeric
loopback `http` origin, for tests). `baylee://pair?h=<handle>&s=<S>` signs
in from baylee.app (below). `baylee://invite/<code>` takes up a friend
invite (§"Taking up an invite from a link"). `client-core::deeplink::read`
reads a link strictly: anything that is not exactly one of these, a link
over 2 KiB, a second or unknown parameter, is dropped without a word to
the player. A link carries no text the client shows, and only the pairing
link and the invite link carry a secret; the website puts nothing else
into one. The log names a link's
kind, never its text.

**How a link arrives** (`src/links.rs`). Windows and Linux start the
launcher with the link as its argument (the setup's `HKCU\Software\Classes\baylee`,
the desktop entry's `MimeType=x-scheme-handler/baylee;` and `%u`). With no
client running, the launcher passes it to the client it starts. With one
running, the second launcher meets the lifetime lock and, instead of
refusing, knocks on the running client's **door** (`baylee_update::link`:
a Unix socket in a `0700` directory of the state root, a named pipe
refusing remote clients on Windows, one per installation, named after its
state directory; its frame is frozen because the launcher is permanent),
hands the link over and ends: no second window. On Windows it first lets
the client take the foreground. macOS sends the link to the running client
itself as an Apple Event, on a cold start too (`src/links/macos.rs`;
winit owns the app delegate, so the event is asked for from
`NSAppleEventManager`, before the event loop runs and again on
`willFinishLaunching`). A client started without a launcher (`cargo run`,
a terminal) with a link as its argument knocks on its own door first,
named by its program and settings folder, and ends if a client took it.

**What the client does** (`lobby/links.rs`). At most ten links a minute
are read; the latest waits (`links::Arrived`) and the window comes
forward, never in a passive dev-control run. The lobby follows it only
at rest: not in a game or replay (the lobby's systems do not run there),
not over another question, the terms or About, not while a request or an
address check is under way. `open` does nothing more. `signin` opens
Central's sign-in when nobody is signed in anywhere, with `‹` back to the
device's gateways, and no gateway is entered after it: the account's list
is shown. A gateway link:

- signed in at Central: asks at once, and the gateway joins the account's
  list (`sync_gateways`, `Account::save`; refused when it holds 128);
- signed out: opens Central's sign-in first and keeps the link; after the
  sign-in (and Central's terms) it asks for the account's list; back with
  `‹` instead, it asks for this device's list;
- signed in at a gateway with its own accounts, or offline: asks for this
  device's list;
- already in that list: says so and asks nothing.

The question (`confirm::Destructive::AddGateway`) shows the address in
full as it would be saved, says that gateways are run by other people and
that the Central password never goes to one, and which list it joins.
"Not now" is what `Esc` and a tap beside the panel do; "Add gateway" needs
a press. Nothing contacts the address before the yes; then it is asked
about itself exactly as a typed address is (`ask_gateway`,
`http::probe_gateway`), and saved only when a gateway answers. Nothing is
selected or entered by itself.

**This device's list stays the device's.** `keep_gateways` writes
`state.device_gateways()` to the settings file: while Central is signed
in, the list on screen is the account's, and before 30.10.2026 a Central
sign-in wrote it into the device's settings, where it stayed after signing
out.

**Not yet.** Phones (no release build; on a phone a verified `https` link
is the safer road), and Wayland raising the window (the launcher carries
the activation token; winit 0.30 cannot apply it to a window that exists).

### Signing in from the website

A person signed in on baylee.app starts the client signed in, without
typing the password again (owner, 10.11.2026: "Jetzt bauen und dem Client
beibringen"). The contract is `docs/proposals/deep-links.md` §"Protocol
specification"; Central's half is baylee-central `docs/web-accounts.md`
§"Pairing"; the account's side is `docs/central-login.md` §"Signing in from
the website".

**The link.** `baylee://pair?h=<handle>&s=<S>[&origin=<origin>]`, written
exactly so: `h` first, then `s`, each 43 characters of URL-safe base64 without
padding, optionally followed by `&origin=<origin>` naming a target gateway
origin (validated as for `baylee://gateway/add`) to save into the account's
gateway list and enter once pairing completes
that decode to 32 bytes (no bit set past the last byte), read as written
and never percent-decoded. `S` is the page's one-time secret, a bearer for
the two minutes the pairing may be claimed in, so the link is the one that
carries a secret: `deeplink::PairLink` wipes both values when dropped and
prints `[REDACTED]`, the inbox's texts are wiped once read, and a pairing
link that waits for the lobby (a game, a question) is dropped after those
two minutes (`links::PAIR_WAIT`). The ten-a-minute pace is the other
links'. A link read is printable ASCII only (no space, tab or line break,
which a URL parser would strip), for every link. A pairing link this
client claimed already is dropped without a word (a second click on the
page, or the link again after the sign-in it gave), since a second claim
would read at Central as another program's: the last sixteen claimed
handles are kept in the lobby (`central::pairing::Claimed`), across
sign-in and sign-out. A link only read, or refused because someone was
signed in, is not used up. A pairing link that comes while a pairing runs
is dropped: one pairing at a time.

**Who it is for.** The lobby follows it at rest, only while nobody is
signed in (not at Central, not at a gateway, not offline): Central's
sign-in comes up as for `signin`, with `‹` back, and the pairing starts
over it. Signed in anywhere, the client says so and drops the link; the
pairing then runs out on the page.

**The pairing** (`lobby/central/pairing.rs`, on a worker of its own;
`baylee-account`'s `Account::claim_pairing`, `PairingClaim`,
`PairedSession` over Central's SDK):

1. The claim, sent once: the SDK makes the key pair and verifier, and a
   second claim would be another program's to Central.
2. While the page is asked (about once a second, at most five minutes), a
   panel shows the comparison code the page shows beside its Approve, and
   says to approve only that code. Central out of reach is asked again
   until the five minutes are over.
3. Approved, the pairing is redeemed once: a native session (which, as any
   sign-in, ends the account's other native session) and the master key
   opened from the seal under the link's secret.
4. The panel asks "Sign in as `Name#tag` (`username`)?", the username alone
   without both, with the names Central's redeem gave. Only the Sign in
   button says yes, and only once the question has stood 0.7 s (the page's
   approval brings it up when the page likes, under a pointer that may be
   on its way to Cancel); Cancel, `Esc` and a tap beside the panel say no,
   and no key says yes.
5. Yes restores the account as a password sign-in does (document, restore
   confirmed, Central's terms, a waiting move) and the lobby is signed in
   at Central, the form's name the account's username. The header's
   `Name#tag` comes from the redeem: Central's export, which a password
   sign-in reads it from, wants a password proof of the last 30 minutes.

Every ending is said on Central's sign-in form: cancelled, out of time,
claimed by another program first (with "do not approve it on baylee.app"),
ended at Central (cancelled on the page, used, expired), refused at the
redeem, Central out of reach, or an update required. The pairing lives in
Central's state (`central::State::pairing`): whatever ends the form ends
it, and its worker reads the dropped channel as a no and signs out a
session it redeemed. A client that quits while the question stands sends
nothing; that session runs out at Central, as a password session does. While the panel stands it takes every press and key
but its own (`clicks::run`, `keyboard`, `shortcuts::modal_by`), and other
links wait. dev-control's `/state` names its stage (`pairing-waiting`,
`pairing-question`, …), never the code or the name. A unit test's Central
is a loopback port nobody answers on (`central::endpoint`), so no test
reaches the live one.

### Taking up an invite from a link

Someone signed in at Baylee Central opens a friend's invite (§"Inviting
friends") and takes it up in the client (owner, 26.11.2026). The invite's
page on baylee.app offers "Open in Baylee" beside its own actions, signed in
or out (baylee-central `islands/invite.rs`).

**The link.** `baylee://invite/<code>`: the code exactly as Central writes
it, 22 characters of canonical URL-safe base64
(`central_api::social::valid_friend_invite_code`), read as written and
never percent-decoded; no query, no other path. Whoever holds the code can
take the invite up, so it is the second link that carries a secret:
`deeplink::InviteLink` wipes it when dropped and prints `[REDACTED]`, it goes
to Central and nowhere else, and neither the log nor `/state` names it.

**What the client does** (`lobby/invites/link.rs`), never on arrival:

- Signed in at Central, at rest: it reads the invite's public preview from
  its own Central (`Account::friend_invite_preview`, the answer the
  invite's page reads; a link names no address, so nothing else is asked).
  An open invite of someone else who is not a friend yet brings the
  question (`confirm::Destructive::FriendInvite`): "Mara#002a wants to be
  friends with you", their disc, until when the invite holds, what being
  friends means, and their greeting in quotes as plain text; "Not now" and
  Accept. `Esc` and a tap beside the panel say no, no key says yes, and
  Accept is held while Central takes it up. The question waits, as a link
  does, while anything else is open.
- Used, withdrawn, expired (by Central's word or past its end), the
  player's own, or a friend's already: one sentence, nothing asked and
  nothing spent. A code Central does not know: "This invite link does not
  work."
- Accepted: Central makes the two friends (`RedeemFriendInvite`, never
  linking an address), and "You and Mara#002a are friends now." The
  contacts follow from Central's push as any new friend does.
- Signed out: Central's sign-in comes first (with `‹` back), as for a
  challenge's link, and the question after it. A guest, a gateway's own
  account or offline play: "Sign in with your Baylee account to accept a
  friend invite", and the link is dropped.

## Where a packaged desktop build finds its fonts

`standalone::asset_root` takes the `assets` directory **beside the executable**
when one exists, and the crate's own `assets` directory otherwise. The second
is baked in at build time as an absolute path, which is what `cargo run` needs
from any working directory, and it used to be the only answer. On a player's
machine that answer points into the build machine's checkout: a release built
on CI would look for its fonts under the runner's workspace. On the owner's Mac
a packaged `.app` started identically with and without its bundled assets,
because both runs read the source tree (#216). `target/debug/` has no `assets`
beside the binary, so a development build still takes the baked path.
`BEVY_ASSET_ROOT` and `dev-reload`'s check on it are untouched.

The choice is logged once at info, `assets from <path>`, after `LogPlugin` is
installed. That line is how a smoke test tells the two apart, because both
builds start and look the same. Measured on 24.09.2026 with a copy of the
debug binary: with `assets` beside it the log names that directory, and
without it the log names the crate's directory. The true negative, where the
baked path does not exist either, is a CI-built artifact on another machine.

## One client on every platform

The aim is one client: desktop, browser and Android run the same code and show
the same features (owner, 22.12.2026). Every `cfg` that separates them is a
place where they can come apart, because a change made on one side compiles
without the other. So:

- **A new feature takes the same path everywhere.** What a platform cannot do is
  asked at run time, as an account that is not signed in is, and not compiled
  away: the types, the match arms and the buttons then exist once.
- **Asked at run time also answers at run time.** What a page cannot do refuses
  there by itself, before it starts a thread, a process or a system clock
  (`seatbin::KeyRunner`), so that a caller who forgets to ask gets the refusal
  and not a panic.
- **What stays out for safety stays out of the build.** Asking at run time is for
  types, states and interfaces. Code that signs in at Central or opens the
  system's keyring is native only, and a page gets a back end that answers "not
  available here" (§"In the browser", "What a browser leaves out"):
  `the_page_links_no_sign_in_and_no_keyring` in `baylee-tools` holds the page's
  dependencies to that. The chat's encryption and its password vault
  (`client-core::social`) are linked into the page today and switched off there
  (`LobbyState::can_use_contacts`).
- **Where a platform must differ,** the difference stands behind one interface
  with one implementation per platform (`softkeys`, `transport`, `settings`'s
  `store`), so that its callers have no condition.
- **A place that stays says why,** in one line directly above it or on it:

  ```rust
  // PLATFORM(browser): a page has no second process.
  // PLATFORM-TODO(browser): replays are left out; one record store unites them.
  ```

  `PLATFORM` marks a difference the platform needs, `PLATFORM-TODO` one that is
  missing or doubled for now, for whoever works there next. In the parentheses
  stand one or more of `browser`, `android`, `ios` and `mobile`. One marker
  serves a pair (`#[cfg(a)]` … `#[cfg(not(a))]`) and a row of neighbours with the
  same condition.

`cargo tools platform` counts the places per crate and `cargo tools platform
list` shows each with where it stands. An import, a manifest's target table, a
silenced lint, the second half of a pair and a test follow another place and are
not counted.
`baylee-tools`' test `the_platforms_only_grow_together` holds
`platform/ceilings.toml` against the count from both sides: more places, or more
without a marker, are refused, and fewer have to be written down with
`cargo tools platform lower`. A place that swaps an old unmarked one for a new
unmarked one passes; a review has to see that. A ceiling that has to rise above
`main`'s says why in its own entry (`raised = "<reason>"`), in words `main` does not have
yet, and the test names the old number until it does. A crate new to the file rises
from zero. Without a `main` to compare with, the command says so. After a merge of two branches that both lowered a
number, take either side and run `lower`.

What the browser still leaves out is in §"In the browser".

## In the browser

`trunk serve index.html --release` from `crates/baylee-client/` serves the
client on <http://127.0.0.1:8080> (card art streams from the Scryfall CDN on
first use, so the first minute needs a network connection). The build that
ships is §"Serving it at /play/"'s. Two notes: always build `--release` (a
dev-profile wasm is ~350 MB), and the acceptance deck file is embedded with `include_str!` because a browser
has no filesystem.

Fonts are not embedded, and that is what `<link data-trunk rel="copy-dir"
href="assets">` in `index.html` is for. Bevy's asset server resolves
`fonts/Faustina.ttf` against `./assets/` in a browser exactly as it does
natively, but nothing puts that directory into `dist/` unless trunk is told
to — and the failure is silent: no error, just every glyph the client draws
rendering as nothing. The icons and the mana symbols are that; a native run
never shows it, because a native run reads the directory in place.

**Which gateway.** The one that served the page, always (#327):
`gateway_list::page_gateway` is its origin, the gateway list holds it and
nothing else (`with_page`), the client chooses it at the start
(`lobby::websign::enter`) and there is no way back to a list. The page's policy
lets it reach no other gateway, and a list of addresses that can never answer
would only promise one.

**Nothing in the address is obeyed** (`client-core::webpage`, 19.12.2026). An
address is something a stranger can hand a player. `?gateway=…` used to point
the client elsewhere and was remembered, and `?game=…&token=…` put a player in a
chair of somebody's choosing and left the seat's token in the browser's history.
A served page now drops both unread, and `boot.js` takes the query out of the
address. Only a page off this very machine, which is a developer's, may name
another gateway (`?gateway=http://127.0.0.1:28766` for a `trunk serve` build) or
another website to sign in at (`?website=`, loopback only).

The same missing filesystem is why settings take a second back end. Natively
they are JSON files in the client's config directory; in a browser the identical
JSON lives in `localStorage` under `baylee:client-settings`, scoped to the
origin the client is served from. Both are best-effort — a corrupt file, a
private window, a browser set to block site data — so `ClientSettings::load`
falls back to defaults rather than failing a launch.

**Where the files live** (`client-settings.json`, `preferences.json`,
`offline-decks.json`, `crash-report.json`, …) starts with
`client-core::userdirs::user_dir`, a pure function of the operating system
and environment. On Android the settings store also checks the app directory
provided by NativeActivity. Both decisions have platform-independent tests.

| System | Settings | Card-art cache |
|---|---|---|
| any, when set | `$XDG_CONFIG_HOME/baylee` (app-private only on Android) | `$XDG_CACHE_HOME/baylee` (absolute only) |
| Windows | `%APPDATA%\Baylee`, else `%USERPROFILE%\AppData\Roaming\Baylee` | `%LOCALAPPDATA%\baylee` |
| macOS, iOS | `~/.config/baylee` | `~/Library/Caches/baylee` |
| Linux | `~/.config/baylee` | `~/.cache/baylee` |
| Android | app-private `~/.config/baylee` when available, otherwise the app's `no_backup/baylee` | the app's cache directory |

Android may start without a home directory or with `HOME=/`. The client
resolves the fallback relative to the app's internal files directory. Settings,
offline decks and chat use the same guarded location across restarts and updates.

Until #324 the settings read only `XDG_CONFIG_HOME` and `HOME`, which Windows
normally sets neither of, so a Windows client saved nothing: no settings, no
kept guest, no saved gateway, no report consent, no crash report. Every other
system answers what it did before, so no player's files move.

**Only the player's client opens that store.** Both back ends answer nothing
and write nothing until `settings::open_store()` is called, and only
`standalone::run` calls it. A unit test, an integration test and a bench never
pass through `run`, so none of them reads or writes the player's settings,
preferences, hand-built offline decks or card-text cache, on any machine. The
door used to be `cfg!(test)` at two of five callers, which missed both ways:
`cfg(test)` does not reach a test under `tests/`, and `Prefs::local` had no
guard at all. A settings test passed on the owner's machine (their
`preferences.json` had `skip_empty_blocks: false`) and failed on CI, where
there was no file to read, and the same unguarded path saved. A test that needs
a starting state sets it, or asserts relative to what it found.
`settings::store::tests::a_process_that_never_opened_the_store_reads_and_writes_nothing`
is the proof, and goes red when the door is taken out.

### Serving it at /play/

The live gateway's host serves the browser client at
**<https://gateway.baylee.app/play/>** (#327). Caddy terminates TLS there and
hands every path to the gateway except `/play`, which
`scripts/server/play.caddy` answers from `/opt/baylee/web/play`; the gateway
has no route under `/play` and a test keeps it so
(`crates/baylee-gateway/tests/e2e_play.rs`).

- **Build.** `trunk build index.html --release --locked --public-url /play/`
  in `crates/baylee-client/`. `baylee-deploy stage` runs exactly that on the
  server when trunk and the `wasm32-unknown-unknown` target are installed
  (`rust-toolchain.toml` lists the target, so rustup adds it on the first
  cargo run in the tree), before it stops the agent; `finish` installs the
  build with the gateway (a copy beside the old directory, then one rename),
  because gateway and clients ship as one build. Without the toolchain, or
  when the build fails, the client installed last stays and the backend
  deploys all the same. Trunk is pinned at **0.21.14** and installed once by
  hand, never by the script: `cargo install --locked trunk@0.21.14`. Its
  first build downloads `wasm-bindgen` and `wasm-opt` into `~/.cache/trunk`,
  so the server needs to reach GitHub then. A release build is
  237 MB of wasm (20.12.2026: 76 MB of code, 126 MB of the cards' tables, which
  are nearly all zeros, 11 MB of instrument samples, the rest fonts, card text
  and sounds), 44 MB as gzip. `baylee_ops::webclient` holds both numbers to a
  budget and then has `zstd -19` and `brotli` pack the file beside itself, where
  the machine has them: 32 and 34 MB, which Caddy hands out as they are
  (`precompressed`) instead of packing 44 anew for each visitor. The first
  picture also waits for a painting and the logo, 10.7 MB of PNG, and the lobby
  for its own, 7.6. On an M-series Mac with an empty cache and the file beside it the
  first picture took 5.3 s in Chrome, 2.1 of them the download, and 1.7 s from
  the cache; a frame takes 2.5 ms of the main thread and a game holds 1.4 GB.
  `opt-level = "s"` makes it 39 MB and a frame 2.7 ms, which was not worth a
  profile of its own.
- **Caddy.** `play.caddy` goes into the gateway's site block, imported ahead
  of the proxy, with the proxy in a `handle` of its own; its header says how.
  `/play` redirects to `/play/`; trunk's content-hashed files
  (the client JS, wasm and page CSS with 1–16 lowercase hex digits,
  since Trunk skips leading zeroes) are cached for a year as `immutable`,
  everything else (the page, `boot.js`, `assets/`) is `no-cache` and
  revalidated; `.wasm` is served as `application/wasm`; answers are zstd or
  gzip compressed; and nothing is logged. So a new release reaches a player with
  the next load of the page: the page is never cached, names its files by their
  content, and there is no service worker to serve an old one. A page that was
  open across a deploy speaks the old protocol until then; the gateway refuses
  it with `update_required`, and the client says to load the page again
  (`refusal::say`).
- **The bare address.** `scripts/server/start.caddy` sends exactly
  `https://gateway.baylee.app/` to `/play/` (302, never permanent: a browser
  would keep a 308 for good) and touches no other path. It is a file of its own
  because it goes live on its own: only once a player can sign in there. Until
  then the bare address leads to baylee.app.
- **The policy.** `default-src 'self'; script-src 'self' 'wasm-unsafe-eval';
  style-src 'self'; connect-src 'self' wss://{host}` and the three Scryfall
  hosts (`images::SCRYFALL_CDN`, `SCRYFALL_BACKS_CDN`, `SCRYFALL_API`), plus
  `object-src`, `base-uri`, `form-action` and `frame-ancestors` shut.
  `'wasm-unsafe-eval'` compiles the client and allows no JavaScript `eval`.
  So the page carries nothing inline: its stylesheet is `web/page.css`, and
  `Trunk.toml`'s `pattern_script` writes, where trunk's inline loader would
  stand, a tag loading `web/boot.js` with the hashed file names on it.
  `boot.js` wakes sound on the first press (#296), then starts the wasm.
  `softkeys.rs` styles its input through the CSSOM, which the policy allows,
  and not with a `style` attribute, which it refuses.
  `crates/baylee-client-core/tests/play_caddy.rs` holds all of this: the
  policy against the client's host constants, the constants against every
  Scryfall address in the client's source, the snippet against the deploy,
  the page against inline code, and (ignored, it builds the wasm) a real
  trunk build against the snippet's hash pattern.
- **One gateway per page.** `connect-src` names this gateway only, so a page
  served by one gateway cannot play on another, and the client lists no other.
  Another gateway serves the same build under its own `/play/`, and a player
  who wants several uses the native client.
- **One tab plays.** `boot.js` holds a Web Lock named `baylee-play`. A second
  tab says that Baylee is open in another one and offers *Play here*, which
  stops the first; two would share one session and one table and take both away
  from each other. A page the browser brings back from its back cache starts
  over.
- **A phone is asked first** (the owner's PM, 20.12.2026). The game takes 1 to
  1.6 GB in a browser (measured at a phone's size, in Chrome and in WebKit on a
  Mac), and a phone without that throws the page away and loads it again. So
  where the first pointer is a finger (`(pointer: coarse)`, as
  `shellkit::size::touch_first`), `boot.js` says so in the browser's language,
  with what a first visit downloads, and fetches the WebAssembly only after
  *Start anyway*. A device that has drawn the game once goes straight in
  (`baylee:drawn` in its local storage). A page that went without being left
  (`baylee:playing` is still in the tab's storage) died, and the next one asks
  again instead of dying in turn. A desktop is asked nothing.
- **WebGPU or a sentence.** The client renders through WebGPU only. Trunk
  preloads the JavaScript module. The post-build hook moves the wasm
  SHA-384 digest from the fetch preload to the bootstrap tag so Safari
  does not download the game twice. After finding a compatible adapter,
  `boot.js` makes one same-origin request with that integrity check.
  The browser requests the cloud portrait when the front door begins to leave
  or the memorial is opened, instead of holding the initial screen for a
  picture it does not yet show. Native builds retain it at startup.
  A loading indicator stays until Bevy's
  `PostStartup` event. On startup and render failures the page offers
  a reload without including exception data. It uses the browser's first
  supported interface language. If no adapter is available it explains why
  (no WebGPU, not a
  secure context, no usable adapter) and which browsers run it, instead of
  leaving a black page. As of the gpuweb implementation-status page
  (13.08.2026): Chrome and Edge from 113 (Linux: Intel Gen12+ from 144,
  NVIDIA on Wayland from 147, others behind a flag), Chrome on Android from
  121, Safari 26 on macOS, iOS and iPadOS, Firefox 141 on Windows and 145
  (Apple silicon) or 147 on macOS; Firefox on Linux and Android not yet.
  WebGPU exists only in a secure context, so over plain http the page works
  on `localhost` alone.
- **Signing in** (`docs/proposals/browser-sign-in.md`,
  `docs/central-login.md` §"Signing in from a browser"). The player signs in on
  baylee.app and comes back with a code; the page never asks for a password.
  `boot.js` takes the code out of the address before anything loads and trades
  it for the gateway's session: a cookie no script can read, which is good for a
  new bearer and nothing else. The bearer stays in memory. While the gateway's
  Central does not serve this (`web_sign_in` in `GET /auth/config` is false),
  the door says so and leads to the desktop client.
- **A guest's** token is in `localStorage` (§"Playing as a guest"), where any
  script of the page's origin can read it. Sockets open with tickets bought
  over `POST /ws-ticket` (#294), because a browser cannot put a header on a
  WebSocket.
- **What a browser leaves out**, and says so where it would stand: Ranked,
  friends, chat, the account's own deck collection (encrypted under a key that
  never reaches the page), the Tower, Daily and Weekly, Advent, Adventure, the
  assistant, language-model seats, updates. The table's chat is left out too
  (`LobbyState::can_use_contacts`): a page keeps its chat keys in memory, so
  every visit registered another device, and after five the account had none
  left for its desktop, while everybody at the table had to verify each one. The
  others at a table are told that this player does not see the chat. A device
  that stays in the browser would change that and is not built. Offline play
  works, on the one thread a page has. Decks built in a browser are the gateway's collection,
  which the desktop client can import.
- **Safari's WGSL** (20.12.2026). Bevy 0.20 writes `let texture = binding;` in
  its material, the language feature `texture_and_sampler_let`, which Safari 26
  and Firefox 162 do not list. Safari refuses the shader, every frame after it
  fails, and the picture stands still where the table should open. Where a
  browser lacks the feature, `web/wgsl.js` puts the binding in the place of its
  name before a shader module is made.
- **Its pace and its quality** (22.12.2026, `quality/page.rs`). A page has to find
  out three things a window is told. Whether the player is there: while they
  type, the page's text field has the keyboard and not the canvas, so the page
  is asked and never `Window::focused`, or every form ran at the background's
  30 pictures a second. The display's refresh rate: it is read from two dozen
  refreshes every half minute; a rate the display has is then drawn at the
  display's own beat, and a slower one asks for its picture half a refresh
  early, because a page's timer can only ask for the next one. The graphics
  card: WebGPU keeps its name back and WebGL tells it, so a new player's
  machine starts at the same level as in the desktop client.
- **Work beside the frames** (23.12.2026, `beside.rs`). A page has one thread, so
  what the desktop hands to its thread pool would stand in the way of the next
  frame. `Beside` runs the same work in slices of 2 ms between the frames of a page.
  The table cloth's slow fields are baked that way: until then a page worked them
  out for every pixel of every frame, for as long as the table stood.
- **The keys.** winit keeps every key the canvas hears from the browser.
  `boot.js` gives some back: F5, F11, F12, and Ctrl or Cmd with R and L. With
  Ctrl or Cmd+V the browser goes first, so that pasting needs no permission for
  the clipboard; the client hears the key once the text is there.
- **On a phone** the first pointer is a finger (`shellkit::size::touch_first`):
  the touch layout stands from the first frame, and the notice that this is a
  test version with it ([mobile.md](mobile.md) §"A test version, and saying so").
- **The smoke test.** `cargo tools web smoke <dist>` serves a build under the
  snippet's own headers, opens it in headless Chrome and checks that it draws,
  that the browser refused nothing and no file is missing, that a sign-in's way
  back reaches the gateway with the address clean and a spent code goes
  nowhere, that one tab plays, and that a phone is asked before it downloads
  anything while a desktop is not. The release runs it before the server
  package is packed (`server-package` in `ci.yml`).
- **The first turns.** `cargo tools web play <dist> --gateway 127.0.0.1:PORT`
  plays them on a test gateway of this machine that takes guests: a guest signs
  in, takes a starter deck, opens a table with three house players and passes
  until turn 5. It believes no press: each step has to lead to its request, and
  the game is followed by the views its socket brings the page. An error in the
  console, a file the build does not hold, a refusal at the table or the clock
  (`--seconds`) fails it, with a picture of where it stood.

## On a phone

One binary, three shapes. The lobby lays itself out from the window width in
three frames — phone below 760 logical pixels, tablet below 1180, desktop above
— and `Metrics` is the single place every size comes from: text, headings, tap
targets, padding, gaps. Breakpoints rather than a continuous scale, because
what changes is the *shape* (one column or two, a card that fills the width or
one that floats) and shape does not interpolate. Resizing inside a frame is
left to flexbox; crossing into another one rebuilds the tree.

Nothing meant to be tapped is under 44 logical pixels on a touch frame, the
smallest target a finger hits reliably. A phone drops what it has no room for
rather than shrinking it — the gateway address goes, the deck and table panels
stack, the top bar and the table rows wrap.

**Text entry is the hard part.** A canvas never raises a soft keyboard, which
would make the sign-in form unusable on a phone and would cost desktop web its
autofill, password managers, IME and paste. `softkeys/web.rs` keeps one real,
invisible `<input>` over the page: tapping a lobby field focuses it, the
browser does the typing, and the client reads the value back and draws it
itself. Invisible, never hidden — neither `display:none` nor
`visibility:hidden` can hold focus, and focus is the whole point. The field's
`FieldKind` picks the input type, the `inputmode` and the `autocomplete` hint,
so the phone raises a text keyboard marked `username` for the sign-in name and
the password manager knows which box is which. The keyboard is not raised on arrival, only when a
field is tapped, and `Lobby::focus_epoch` counts *placements* rather than
changes so tapping the field you are already in still opens it.

Enter and Escape belong to the IME while a candidate is being chosen,
including the [composition boundary](https://developer.mozilla.org/en-US/docs/Web/API/Element/keydown_event#keydown_events_with_ime).
Outside composition the field emits one action after the current text.
Cancellation takes precedence and holding a key cannot submit the next field.

Where the platform owns the typing, the client's own key handling is skipped
outright — the browser's input has focus, so the canvas sees nothing, and
anything it did see would be entered twice.

`index.html` carries the rest: `touch-action: none` so a swipe is the game's
and not the page's, `overscroll-behavior: none` against iOS rubber-banding, no
tap highlight, and deliberately *no* `viewport-fit=cover` — the browser then
keeps the canvas inside the safe area on its own, and the client needs no notch
arithmetic it has no way to test.

The duel's own overlay is still written in fixed pixels and has not had this
pass yet.

## Driving the client without its window

The [client MCP guide](client-mcp.md) covers the offline Game Seat companion
and the separate development-only MCP adapter for this harness.

For native Central login tests, a `dev-control` build accepts
`BAYLEE_CENTRAL_DEV_ENDPOINT=http://127.0.0.1:<port>`. The origin must be an
explicit numeric loopback address; invalid overrides fail closed. This does not
enable legacy login fallback or skip authentication. Use the synthetic fixture
in `cargo dev central integration`; see `docs/central-login.md` for the
protocol and deployment gates. Do not test with production accounts.
The `account` field of `GET /state` reports Central pending/ready,
gateway-authenticated, offline and front-panel-transition booleans plus
the saved-gateway count. It contains no username, saved URL, password or token.
`cargo dev central client` uses this state and live control rectangles to
test login, restoration and admission, then verifies owned client/backend cleanup.
Build `baylee-client --features dev-control` first; the script defaults to this
workstation's left display (native index 0) and rejects a non-left monitor.

`crates/baylee-client/src/devctl.rs` is a loopback HTTP harness that presses
keys, moves and clicks the pointer, dumps what the client believes, and saves a
screenshot — with input injected independently of OS focus. Agent runs use a passive,
unfocused window that stands behind the owner's windows; on macOS it comes
above them only while it captures, so the renderer can obtain a drawable
surface, and it closes itself after ten minutes without a request.
It exists because the alternative is bringing a window to the front, pressing a
key by hand and looking at it, which is neither repeatable nor available to
anything automated.

```bash
XDG_CONFIG_HOME=/tmp/baylee-qa/config XDG_CACHE_HOME=/tmp/baylee-qa/cache \
XDG_DATA_HOME=/tmp/baylee-qa/data BAYLEE_DEV_PASSIVE=1 \
BAYLEE_DEV_CONTROL=28770 cargo run -p baylee-client --features dev-control
curl -s localhost:28770/health        # {"ok":true,"frame":1183,"width":1728,"height":1052,"scale":2}
curl -s localhost:28770/state         # the view, the pending choice, the interaction
curl -s -XPOST localhost:28770/pointer   -d '{"x":864,"y":655,"press":true}'
curl -s -XPOST localhost:28770/pointer   -d '{"x":509,"y":966,"press":true,"hold":true}'
curl -s -XPOST localhost:28770/pointer   -d '{"release":true}'
curl -s -XPOST localhost:28770/key       -d '{"name":"Space","shift":false}'
curl -s -XPOST localhost:28770/scroll    -d '{"y":-6}'
curl -s -XPOST localhost:28770/screenshot -d '{"path":"/tmp/table.png"}'
curl -s -XPOST localhost:28770/timescale -d '{"speed":0.1}'
curl -s -XPOST localhost:28770/pause     -d '{}'
curl -s -XPOST localhost:28770/step      -d '{"frames":6}'
curl -s -XPOST localhost:28770/perf      -d '{"reset":true}'   # then again: the window's numbers
curl -s -XPOST localhost:28770/hide      -d '{"what":"felt"}'  # {"hidden":false} gives it back
curl -s -XPOST localhost:28770/msaa      -d '{"samples":1}'
curl -s -XPOST localhost:28770/executor  -d '{"single":true}'
```

Use a fresh isolated configuration for each test client; never point agent
runs at production gateways, crash reporting or feedback. Dev-control runs
are silent unless `BAYLEE_DEV_SOUND=1` explicitly opts in. The native Rust
helpers (`cargo run --profile tools -p baylee-tools -- shell …` and `recording …`) replace
the Python drivers; see `docs/dev-tools.md` for the command mapping.

`/key` and `/text` inject Bevy input, bypassing the Windows message queue.
They cannot reproduce an OS keyboard beep on their own. For such a report,
use native input in an isolated, silent client that is not passive (passive
sets `Window::focused` to false). Record the output device through WASAPI
loopback (not the microphone), and validate that capture with one explicitly
announced Windows control tone. Silence without that positive control is
inconclusive, and so is a run with an elevated window in front: Windows then
drops a normal process's input, `SendInput` still reports success and only
`SetCursorPos` fails. `EVENT_SYSTEM_SOUND` does not fire for `MessageBeep`, so
it proves nothing either way.

The beep on every key (reported for `0.1.1-beta.9b`, found 7.11.2026) needs a
client that starts without the right to the foreground, as one does when the
player goes on working in another program while it loads. A client that starts
in front has the focus and stays silent, which is why the comparison of
19.10.2026 at `d33b0b51d` heard nothing (no audio for `/text`, posted keys,
`SendInput` or 45 seconds of physical typing; control tone peak 0.346).

To reproduce it, let a small window hold the foreground under
`LockSetForegroundWindow` while the client starts. `GetGUIThreadInfo` for the
client's thread reads `hwndActive` = the window and `hwndFocus` = null, and a
real click brings the window to the front and leaves the focus empty. Traced in
milliseconds on that start: `SW_MAXIMIZE` shows the hidden window (about 700 ms),
`SW_HIDE` hides it 12–20 ms later and takes the focus but not the activation, and
the last `SW_SHOW` (about 1,140 ms) activates nothing. Started in front, the same
`SW_HIDE` takes both, and `SW_SHOW` gives them back.

Without the focus Windows sends each key as a system key. Measured at 150%
on the shipped window path, 1.6 s per key so that no tone runs into the next:
`Q`, `1`, Space, Backspace, Tab and `ß` beeped (loopback peak 0.3457, the control
tone's), and Delete, the arrows, Home, the function keys, Shift, Ctrl and the
dead key `^` did not. A posted `WM_SYSKEYDOWN` beeps the same way and a posted
`WM_KEYDOWN` does not. The front door, the offline lobby, the deck list and its
search, the deck builder and the table all beeped. Minimising and restoring,
or going to another window and coming back, ended it. It cost no frames at the
front door: 30 frames a second in both states.

`keyboard_focus` gives the window in front its focus back, and only in front:
a focus taken behind another program reaches bevy's `focus_window`, whose
made-up Alt press took the foreground from the program in use (measured on the
first version of the fix, 550 ms after the window appeared). With the check the
other program keeps the foreground, the focus follows 4 ms after the click
brings the window to the front, and the same start and the same keys read peak
0.0000 on all those screens. `Alt+Q`, `Alt+1`, `AltGr+Q` and `Ctrl+A` are silent
with the focus in place. Through the launcher, started from a shell, the old
client came up in front and silent too; a double click in Explorer was not
tried, because Explorer would not pass the isolated environment on.

When worktrees share a Cargo target directory, copy the finished client and
helper into a directory for that test run: another build can replace the
shared executable. Pass the matching checkout as the helper's `--root`.
Gallery keyboard checks start in an offline or signed-in lobby. Shell panel
contrast measurements exclude the separately rendered social controls;
scroll checks aim around them rather than sending their wheel events to chat.

The last four are for measuring, and `docs/perf-client.md` says how: `/perf`
reports frame time, main-schedule time, entities, systems and allocations per
frame (a `dev-control` build counts allocations through its own global
allocator) over the window since the last reset; `/hide` takes every entity
of one material away (`felt`, `mat`, `card`, `floor`, `shell`, `plate`,
`badge`, `marks`, `arrow`, `sky`, `vista`, `ambience`, `frontal`, `card_ui`,
`shell_ui`, `chat_glass`), so one switch gives both a drawing's GPU cost and, by a
full-frame diff, what it contributes to the picture.

Three rows of `/state` measure the lobby rather than the table.
`ui_rebuilds` counts how often the lobby despawned and redrew its whole tree,
by cause (`state`, `prefs`, `cast`, `frame`), beside the builder's in-place
`patches` and the report form's `report` redraws; it only grows, so a caller
reads it before and after what it measures. An idle screen reads zero, a
keystroke one, a moving caret or a ticked report box zero (§10 of the shell
design). `shell_nodes` is every node under the lobby's root in tree order —
depth, rect in logical pixels, its text, `"i"` where it carries a `Press` —
and nothing a behaviour-free refactor may change (no entity index, no `Press`
spelling): two dumps of the same screen compare byte for byte. A row includes
`"stack"` for its computed drawing order; text rows include `"alpha"`, so
renderer diagnosis can distinguish invisible ink from a missing or covered node.
A row says
`"cx"`/`"cy"` (`"scroll"` or `"cut"`) where the node clips its children
across or down, so a check can tell a row scrolled out of its list from a
control cut off at the window's edge. `ui_nodes` is every other UI tree in
the same rows — the table's HUD, the chat, the updater's card — each
root `"r":"ui"`, roots top to bottom then left to right; the end-to-end
tests read both (`docs/dev/e2e.md`).
`desk_controls` lists the report form's buttons as `lobby_controls` lists the
lobby's. `BAYLEE_DEV_SCALE=1` beside `BAYLEE_DEV_WINDOW` sets the window's
scale factor, so a 2560 × 1440 logical window fits a Retina display and the
layout under test is the one asked for (`/health` says what was granted), and
`/window {"width":844,"height":390}` resizes it without a relaunch.
`BAYLEE_DEV_PASSIVE=1` opens a window to be watched, not touched: no focus,
and hit testing off, so the real pointer passes through to what lies beneath
and a person watching an agent's run cannot hover or click into its checks
(the injected input never came from the OS and is unaffected), and an
injected move never warps the real mouse. Agents start their dev-control
clients with it. Covered by other windows, a passive window is not paced as
hidden (`quality::note_hidden`):
it is meant to stand behind, and at one frame a second a click was five
seconds and a two-frame comparison a guess (12.10.2026).

Since bevy 0.20 it no longer stands behind (13.10.2026): a passive window
stays **above** other windows (`WindowLevel::AlwaysOnTop`), still unfocused
and still letting the pointer through. bevy 0.20 activates the app only when
a window opens focused, so a passive one opened behind the owner's windows,
and wgpu acquires no drawable for a window macOS reports occluded: covered,
it drew nothing, and every `/screenshot` came back black (measured: a 0.20
client black where a 0.19 client started beside it, activated and in front,
drew the table). Never the active app, it was also napped (priority 4,
under a frame a second, once a hang of minutes), so it holds a process
activity against App Nap for the run (`devctl::keep_a_passive_window_awake`).

Since 29.10.2026 it stays on top only while it captures (owner: the window
over everything was in the way). A passive window opens at the normal level,
behind whatever the owner is using, and `devctl::window::lift_while_capturing`
lifts it to `AlwaysOnTop` while a screenshot is pending or a recording takes
frames, still unfocused and still letting the pointer through, then lets it
sink back one second after the last capture (`LIFT_LINGER`), so a run of
screenshots does not bob it up and down. `/health` says which it is
(`"on_top"`). Measured on the M1 Max: 60 frames a second at rest behind the
owner's windows, a `/screenshot` of the lobby drawn (mean luma 141 of 255),
`"on_top":true` right after it and `false` two seconds later.

That measurement had the window only partly covered. Wholly covered (live QA
09.12.2026: a full-screen window over it on the MacBook's only screen), the
first `/screenshot` after the lift came back black every time, the Dev MCP's
`dev_screenshot` included, while a second one taken at once, the window still
up, drew the table; a recording's first sample was black the same way. A
screenshot asked while a passive window stands at the normal level
(`window::lift_first`) now waits in `DevControl::held_shots`: the request lifts
the window, and `window::release_held_shots` hands it to the renderer once the
window has stood above the others for three frames and 250 ms
(`SETTLE_FRAMES`, `SETTLE`). A screenshot of a window still up from the last
capture is taken at once, as before.

**A forgotten client closes itself.** Agents close every client they start
(owner, 19.10.2026), and still left them open between iterations
(29.10.2026). A passive client that has been sent no request for
`BAYLEE_DEV_IDLE_EXIT` seconds (600 when unset, `0` never) logs "no request
for … s" and exits (`devctl::exit_when_idle`); every request starts the wait
afresh. Measured with 45 s: exited 46 s after its last request, port closed.
A client a person drives is not passive and never closes itself. This is the
backstop, not the rule: close the client when the test is done.

**Large data for a scene.** `/seed {"friends":500,"lines":450,"stack":80}` makes the
rows a measurement of a long list or a scene of `cargo tools pgo client` stands on,
without a gateway: friends and lobby chat lines go into the social machine as frames,
and copies of a permanent onto the stack of the view the table holds. Every field is
optional. Offline the shipped client has no social machine (contacts are for
accounts), so a seed of friends or lines first stands up the harness's own
memory-only session (`LobbyState::seeded_social`, `SocialHost::start_seeded`): no
gateway, no token, nothing sent, and the contacts open as for an account. It exists
in `dev-control` builds alone. The engine knows nothing of that stack, and its next view takes it away.
`"away": 2` marks that seat away in the roster the table holds, so the house plays
for it and the banner says so (`hud::lostbanner`; beside the players' strip at a
ring); a later roster from the host takes it back.
`/images` lists what the image assets hold, largest first, for telling a texture
budget from a render target.

**Virtual pointer and dedicated display (Windows and native desktop).**
`POST /pointer` keeps its coordinates inside the client, whether passive mode
is enabled or not. `devctl/window.rs` restores the virtual position before
`PreUpdate` and clears it after `PostUpdate`, before winit's `Last` window
synchronisation. Merely bypassing change detection was insufficient: resizing
or changing another `Window` field could still cause winit to warp the OS
cursor to the injected coordinates. Picking and hit testing see the virtual
position; winit never receives it. The position persists until another
`/pointer` request or `POST /pointer/native {}`. The latter refuses pending
clicks or held mouse buttons: finish the requests and send
`/pointer {"release":true}` first, then move the physical mouse once after
switching back. Passive mode remains click-through. Use it for isolated
automation; physical input can still enter an interactive client.

Set `BAYLEE_DEV_MONITOR=1` before starting the harness to centre its window
on native monitor index 1, including when maximized. `primary` selects the
primary display; leaving it unset preserves the platform default. With
`BAYLEE_DEV_WINDOW=1280x800`, the requested non-maximized viewport is centred
on the chosen screen. `GET /monitors` returns `{"monitors":[...]}`, with each
entry's `index`, `name`, physical desktop `x`, `y`, `width`, `height`, and
`scale`. Negative desktop coordinates are valid. Indices use winit's native
ordering, not Windows Settings numbering or ECS entity order, and may change
when displays are reconnected. Query the inventory again after such changes.
Malformed selections are rejected before startup; an unavailable numeric
index closes the running harness during startup while its window is hidden,
instead of showing a fallback on the owner's working screen.

For PowerShell, after setting the isolated XDG directories shown above:

```powershell
$env:BAYLEE_DEV_PASSIVE = '1'
$env:BAYLEE_DEV_CONTROL = '28770'
$env:BAYLEE_DEV_MONITOR = '1'
$env:BAYLEE_DEV_WINDOW = '1280x800'
cargo run -p baylee-client --features dev-control
# From another terminal:
Invoke-RestMethod http://127.0.0.1:28770/monitors
```

Screen selection does not itself suppress focus; keep passive mode enabled.
These settings and routes exist only in builds with `dev-control`.

Windows verification (19.10.2026, 150% scale): native index 0 was the owner's
preferred left screen, `\\.\DISPLAY2`, physical rectangle
`(-2560, 864, 2560, 1600)`. Both maximized startup and a 1280 × 800 logical
startup selected that screen; after `/window` the native window remained
wholly on it. Three virtual moves,
resizes and an actual "Play offline" click left `GetCursorPos` at
`(2260, 883)` and `GetForegroundWindow` unchanged, while the click opened
the offline lobby. Index 999 logged a refusal and exited before showing a
window. The dev-control tests cover pointer staging, held/released buttons,
the winit boundary during unrelated window changes, native-pointer return,
and monitor-selection parsing.

Seven things about it are load-bearing.

**It is a compile-time feature, not a runtime switch.** A remote-control socket
inside a game binary is a cheat vector, and the only guarantee worth having is
that the code is absent from the shipped build. `BAYLEE_DEV_CONTROL` being
unset is the second lock and loopback the third, never the first.

**Keys are written into `ButtonInput<KeyCode>`, not synthesised as OS events.**
That is both simpler and *more* faithful: `keys.rs` reads exactly that
resource, so an injected press travels through the account's `Keymap` like any
other — and focus stops mattering, which is the whole point. What does not
stop mattering is the **card cursor**: `KeyA`/`KeyD`/`KeyW`/`KeyS` are
`Action::CursorLeft/Right/Up/Down` and are the only thing that sets `hovered`
without a pointer. A harness that never presses one leaves `hovered` at
`None`, where `Enter` ("the card under the cursor, else pass") rightly does
nothing and `Space` has nothing to confirm — which is indistinguishable from
a dead screen, and at a cleanup `DiscardChoice` is indistinguishable from a
hung game.

**A click is five frames, and this is where the first version was wrong.**
Bevy's picking backend does not read `ButtonInput` at all: it reads
`WindowEvent` messages, keeps the last cursor location in a `Local`, and only
turns a press into a `Pointer<Click>` once a press and a release have landed on
the same hovered entity. Setting `Window::cursor_position` and pressing the
resource in one frame therefore answered `{"ok":true}` while nothing whatsoever
was clicked — the screenshot after the click was byte-identical to the one
before it. `/pointer` writes a `CursorMoved` on the frame it arrives, the press
and the release on frames of their own, mirrored into `WindowEvent` exactly as
`bevy_winit` does.

Two of the five came later, and each is a fault this harness had been
reporting as silence. **The move is written twice**, a whole frame apart,
because a single one is sometimes simply lost: measured with a click helper as
a pointer put on Palace Jailer and `hovered` read fifteen times running as
`None`, where sending the *same* move again named the object on the first
read. Repeated reading never repaired it and repeated sending always did,
which is the shape of an event that did not arrive rather than a state that
had not settled — so the harness sends it twice and stops guessing. **And the
answer waits one frame past the release**, which is written on the frame
*before* anything reads it: a caller that clicked Sheoldred's Edict and then
asked `/state` was shown `armed: None`, with the arming standing there a
moment later and no second click sent. A harness that answers before its deed
has been read has every measurement off by one.
`a_click_is_the_move_twice_then_a_press_a_release_and_a_frame_to_read_it` is
the sequence as a test.

A bare move rides the same machine — sent twice, answered on the third frame —
because the lost move was a bare one, and a `/pointer` whose answer does not
mean *the pointer is there* is the one call a caller cannot build on.

**A press can also be held, and that is a different tool.** `{"hold":true}`
presses and stops there; `{"release":true}` is the call that lets go, and the
answer says which of the three it did (`"clicked"`, `"held"`, `"released"`) so
a script cannot mistake one for another. Each of those two implies the press
it is a stage of, which this paragraph claimed before it was true: a body that
said only `hold` fell through to the bare-move return and answered
`{"ok":true,"clicked":false}`, a `200` that reads like a press that happened
— on the one route whose purpose is photographing what lives *between* a
press and a release. `devctl::button_deed` is where that is decided now, and
`a_held_press_does_not_have_to_say_press_as_well` holds it along with the two
halves that make it safe: a bare move stays a bare move, and `release` still
wins over `press`. It is the pointer's half of the pair
`/key` has always had, and it exists because press and release in one call
cannot photograph anything that lives *between* them: a drag, which this
document used to record as unprovable through the harness, and a card giving
way under the finger. That second one is what it was built for — a held press
on a hand card measured its top edge six physical pixels lower and its face
dimmer, and the screenshot after the release was byte-identical to the one
before the press.

**A wheel is written twice, for the same reason a click is.** `/scroll` sends a
`MouseWheel` *and* the `WindowEvent::MouseWheel` beside it, because it is
picking that turns a wheel into the `Pointer<Scroll>` a list listens for, and
picking reads the window event. Written only as the plain message, the wheel
reached everything except the lists. It lands wherever `/pointer` last put the
cursor, the way a real wheel picks the list under it — and without it the
harness cannot reach a control below the fold, which is how a lobby pager stays
untested.

Touch input also goes to both readers. In a native `dev-control` build,
`POST /touch {"id":1,"phase":"start","x":100,"y":200}` puts one finger
down in logical window pixels. Send `move`, `end` or `cancel` with that
same ID and absolute coordinates. Up to ten IDs may be down together.
Duplicate starts and unknown contacts fail. Cancellation can use the last
position even after a resize moves it outside the window.

The harness delivers one sample per frame in `First` before picking,
as both `TouchInput` and `WindowEvent::TouchInput`. Bevy creates and moves
the corresponding `PointerId::Touch` itself. Delivering a release in
`PreUpdate` would let `Last` retire the pointer before picking could
process the release. A successful response leaves in `Last` after the
input frame. This tests the client from the window event onward. The
operating system's gesture recognition still needs a device test.

**Coordinates are logical pixels, screenshots are physical.** `/health` reports
`width`, `height` and `scale` so the ratio between the two is read rather than
guessed; on a Retina display a guess is wrong by a factor of two.

**The position is dealt, not played into.** `BAYLEE_DEV_SEAT_BOARD`,
`BAYLEE_DEV_SEAT_HAND` and `BAYLEE_DEV_SEAT_COMMANDER` are semicolon-separated
lists of card names, each optionally prefixed `<seat>:`, that fill a seat's
`starting_battlefield`, its opening hand and its command zone before turn one
— a semicolon because a comma is part of a card's name far too often. A
singleton in a ninety-card deck is not something a game reaches on request,
and ten turns of the offline duel put four lands and no creature on the table,
so anything about how a card is drawn or clicked would otherwise be
unprovable. The board and command variables append; the hand variable
**replaces** the deal, because a `starting_hand` is the whole hand.

The third one names a card no amount of playing can reach: a seat either
started with a commander or it did not. What it does **not** claim is that a
commander was unphotographable before — a deck names its own, and the
acceptance file's Allytifact sits down with General Tazri in the command zone
whether or not the variable is set. What it buys is *which* commander: the
measurement that wanted one wanted it castable on turn one out of a dealt
board and cheap enough to copy, and Tazri costs six.

All three are behind the `dev-control` feature — a shipped binary that seats
cards from the environment is a cheat — and all three are loud on a name they
cannot find, because a typo that quietly dealt nothing turns "this does not
happen" into a conclusion about the code. `host::deal_the_dev_board` is the
reader and `decks::deal_named` does the dealing, which is what keeps a board
dealt here from being a different board than the gateway's `dev-table` deals.

A dealt card wears the printing its seat's own deck pins
(`host::wear_the_decks_printings`; the registry's only where the deck names
none), so a board never draws a card unlike the same card in its deck. With
`BAYLEE_DEV_DECKS`, which lists the showcase decks offline in place of the
built-in ones (`lobby::offline::showcase`), a room's own starting board is
held to the decks too, and a card its seat's deck does not hold stops the
client: a picture we publish is dealt from those decks because their
printings are known to be no Universes Beyond card
(`docs/dev/media.md` §"Pictures for publication").

**What a filmed scene stages beyond the deal** lives in this client alone.
`/seed {"past":{…}}` (`staged::Past`) lays a past over each view and roster as
it arrives: turns gone by, cards of the deal that lie in their owner's
graveyard, and the chairs' names, drawn as people's. The engine still has a
buried card in play, so only one that does nothing while it is shown belongs
there, and no creature of the own seat, which the attack would ask about.
`/shell {"filming":"true"}` hides the controls that are only tools
(`devctl/filming.rs`), gives a name plate the step panel's room on its board's
edge, and lets nothing of ours lie on a print: a hit is drawn between the
cards, and a keyword strip without room beside its card is left out
(`staged::filmed`). `/advent` takes `example_gallery` and `example_table` for
the designs of `BAYLEE_DEV_LOOKS`, and `gifts` for two personal gifts the lobby
then presents as after a sign-in. `/images {"pictures":true}` lists every
card picture the client holds and how many it still waits for;
`{"start_over":true}` first drops those no screen shows any more.

**The clock is a lever, because almost nothing worth photographing here waits.**
A card's exit lives 0.55 s, a sheen sweep less, and one `/screenshot` round trip
is a frame plus a file write — so the harness could prove an animation had
*finished* and never that it had happened. `/timescale` sets
`Time<Virtual>`'s relative speed, `/pause` stops and starts it, and `/step`
lets it go for a fixed number of frames and answers once they have run. Three
things make that the right lever rather than a knob per system. The whole
picture reads through the virtual clock — `table::glide`, `table::retire`, the
sheen clock and every shader's `globals.time` all take `Res<Time>`, which bevy
sets from it each frame — so a tenth speed slows the parts of one movement
together instead of pulling them apart. `pump` counts frames rather than
seconds, so the harness keeps answering while the picture is stopped. And a
step is counted in **frames**, because the request after a step is always a
screenshot and a screenshot is a frame; asking for a tenth of a second would
leave the caller to work out how many frames that was and get a different
answer on a different machine. Zero is refused by `/timescale` rather than
taken as a pause: a caller who could stop the clock two ways would have to
remember which one to undo. `/health` reports `speed` and `paused` for the same
reason it reports the scale factor — a harness that reconnected would otherwise
have no way to ask what it had left running.

**And `/step` cannot photograph anything shorter than a quarter second**, which
is the one trap in that lever and looks exactly like an animation that does not
exist. `Time<Virtual>` clamps its own delta at `max_delta`, 0.25 s by default,
and the first frame after a pause is handed that clamp rather than the
sixteen milliseconds a running frame would carry. So a `/pause` followed by
`/step {"frames":3}` advances the picture by a quarter of a second at the first
of the three — and the zone sheet's flight into the tray, which lives 0.16 s,
was over before the second. Measured on 19.09.2026: the sheet stood in one
screenshot and was off the tree in the next, with three frames between them and
no intermediate position to photograph at all.

`/timescale` is the route for anything under that, and it is not a worse one:
at a twentieth speed the same 0.16 s flight is 3.2 s of wall time, which is
four unhurried `/screenshot` round trips with the picture still moving between
them. Reserve `/step` for what it is good at — a counted number of frames
through something that lasts, and the frame-exact before-and-after of an edit
to a shader. A caller who reaches for `/pause` first and finds nothing moving
should suspect this before concluding the code does nothing.

`/state` is deliberately the *client's* answer and not the engine's — the view
it last received, beside the interaction state it built from it. A disagreement
between the two is exactly the class of bug the endpoint exists to show, and
one a screenshot cannot report.

Four of its fields are there because they answer silently. `outbox`,
`mana_run` and `ability_menu` all look exactly like "the key did nothing" — an
action queued but never sent, a mana run that owns the next few keys, an
ability chooser that swallows the keyboard whole. `departing` is the opposite
problem: it counts the cards playing their way off the table, and they are gone
in half a second, so a caller that wants to photograph one has to be told when
to look. It also answers a question no screenshot can — whether the exit path
ran at all — and that is what it was added for. Three runs failed to catch a
graveyard sink before `departing` said, flatly, that the count never left zero;
the cause was that a card going to a pile is never stale in the first place.

`cast_menu` and `cast_answer` are one more of the same, read at its two ends.
The cast chooser swallows the keyboard exactly as the ability sheet does, so
without the first a standing chooser is indistinguishable from a click that
did nothing. The second is the way the player picked, and it travels through a
whole mana run before it is spent — several round trips with nothing on the
screen to say so — which makes it the only way to tell "the evoke was chosen"
from "the engine picked for us again", the distinction §"Which way to cast it
is asked before anything is tapped" exists to make.

`shelves` is the fifth, and it answers a different kind of question again: not
a state that hides, but an *arithmetic* a picture can only ever suggest. A
seat's bar is placed by projecting its mat's ledge corners rather than by a
layout pass, so "the bar is in the wrong place" is a claim about numbers — the
centre the box is hung on, the projected length and depth of that ledge, and
the `ink` the depth has to be able to hold — and the route reports the numbers
the placement was actually made from, in the same logical pixels `/pointer`
takes. A mat's shelf whose `ink` is close to its `depth` is a bar about to stand on
the creature lane behind it. It was added to settle exactly that question: a
duel's bar reported `mid_y` 605.9 over a depth of 49.0, while the screenshot
put the drawn ledge at 560..611 and the bar's ink at 591..620 — so the drawing
follows the model to the pixel, and it is the projection that disagrees with
the mat under it.

`cards` is the sixth, and it exists because of what driving this client
actually costs: **finding a card to click**. It is every card drawn on the
table, with its object, the name the board model gives it, and
`at_x`/`at_y`/`w`/`h` in the same logical pixels `/pointer` takes. `at_x` and
`at_y` are the box's **centre**, not its corner, here and in `buttons`: send
them to `/pointer` as they come. A driver that added half of `w` and `h` to
them clicked beside `Keep` and sat in the mulligan for six minutes (#284). The
box is measured from the transform `glide` has the card at *this* frame, and
through the card's own four corners put through that transform — so a card
mid-flight reports where it is rather than where it is going, and a tapped
permanent reports the wider, shorter box it really covers. The height a card
is drawn at is not part of it: `CARD_LIFT` moves a card 0.14 px at a duel,
which is why aiming at the felt underneath has worked all along. Before this,
a click meant three lookups — the object out of the view, the lane out of the
board, the pixels off a downscaled screenshot — and all three again after the
lane repacked.

`buttons` is the same answer for the HUD's controls: the prompt bar's answers
by name (`Yes`, `No`, `Keep`, `Confirm`, `DeclareNothing`, `Step(1)`) and the
ability and choice rows by index, which is the handle those two carry
themselves because both are rebuilt from the current `LegalActions` when
pressed. A pointer harness needs a button's position the way a keyboard one
needs its action, and reading it back beats measuring it off a screenshot for
the same reason `cards` does.

Browser rows join that same measured list as `kind: "browser-card"`, with the
object slot in `object` and `label`; the search field and decline control use
`kind: "browser-control"` with `Filter` and `Decline` labels. Their centres and
sizes come from the actual computed UI nodes in logical pixels, not from a
second layout model. A mixed battlefield/stack target sheet can cover the table
card, so using that card's `cards` coordinates would click the sheet instead.
Read the current row coordinates, narrow the list through the measured filter
when needed, and answer with its actual Confirm button.

`browser` reports `open`, `typing`, `filter`, `for_choice` and `dismissible` from
the panel's own model. It distinguishes a key intercepted by text entry from
one reaching the choice; a photograph of the same pinned sheet cannot. Both
these diagnostic additions exist only with the `dev-control` feature and its
loopback runtime opt-in, not in a shipped Client build.

An ability row also says what it reads: `words` (the whole sentence the row
draws, cost and all, or the one-line name of a row the card prints nothing
for; `null` for neither), `head` (the cost column as drawn) and `source`,
where the words came from: `localized` (the player's printing), `oracle` (the
compiled English), `token` or `none` (the CR 305.6 tap, a grant whose
grantor is hidden, a sentence the count guard refused; also a pour pip, which
draws a colour and no words). A prepared cast reports the spell's name and
text and where they came from; a grant its grantor's name and sentence, and
where the sentence came from. All three go through the sheet's own doors,
`cardtext::said`, `abilities::printed_words`, `abilities::prepared_words` and
`abilities::grant_words`, so the field cannot say German while the row draws
English. Before them, "is this row
localised" was a screenshot and a reader of German (#212).

It was built, though, on a claim that turned out to be false — that a yes/no
question has no keyboard answer at all, `docs/observed-faults.md` 36, since
withdrawn. `Y` and `N` answer one. What did not answer was `POST /key
{"name":"Y"}`: the harness spells a letter `KeyY`, and a refused key is a
`200` with an error in it. The field is kept because it earns its place
either way, and the story is kept because the next tool built to get past a
wall is worth asking that question about first.

`sources` is the newest, and it is here because the field beside it was a
number that could refuse nothing. `reachable` is a *count* — how many cards in
hand this client is offering to tap lands for — and when it comes back lower
than the board says it should, the count cannot tell you whether the planner
refused the costs or never saw a land to pay with. Those are two different
faults in two different crates, and on #127 the pair cost three round trips
and four probe arms to separate. `sources` is the list the count is derived
from: one row per permanent the client believes it may tap, with the object,
which action taps it (`Intrinsic` for the engine's CR 305.6 shortcut,
`Ability(n)` for a printed one), the colours it may make and how much. It is
built through `manasources::sources`, the same call `fn reachable` makes, so
the endpoint cannot photograph a list nothing acts on.

It is `null` rather than `[]` when no priority question is standing, and the
difference is the whole point: an empty list is the client saying it has
nothing to tap, and `null` is the client not having been asked. Read beside
`interaction.pending.Priority.legal`, the two answer the question this route
exists for in one read — the engine's enumeration on one side, what this
client made of it on the other, and a shortfall attributable to exactly one
of them.

`armed` and `interaction.assignments` are the last two, and both answer a
question that looks like silence. `armed` is the tap that has been made and
not sent: there is no undo in the engine, so the first tap on anything
irreversible only arms it, and a caller that does not know that reads the
*second* tap as the one that did nothing. `assignments` is the pairs a combat
declaration is being built from, beside the `focus` they are aimed at —
necessary because `selected` is **empty** in both combat modes, an attack and
a block being pairs rather than a set. A caller watching `selected` watches a
whole declaration go together and sees nothing move.

`pay` is the payment's draft while one is drafted (§"One payment draft"),
`null` otherwise: the slots of the taps the player `chosen`, the
`suggested` ones beside them, the `struck` sources, and how many symbols
are still `open`. A click on a land while a spell is armed changes these
and sends nothing, which a caller watching `outbox` alone would read as a
dead click.

`focus` is combat's own, and `aim` is the same question asked of every mode
that has an answer to it — including the row a dialog's keyboard is standing
on, which `focus` is silent about because `Interaction::combat_focus` returns
`CombatFocus::None` outside the two combat modes. Both are reported rather
than the second in place of the first: `CombatFocus` says whether the thing
aimed at is a defender or an attacker, and `Pick` drops that. Without `aim`,
proving that a key moved the focus inside the zone browser takes two
screenshots and a pixel diff, which is what it took the once.

### Recording real render frames

A native `dev-control` client can sample its rendered window through Bevy's
`Screenshot` observer. Start it normally, then use the native Rust helper. GIF,
lossless animated WebP, and Baseline H.264 `.mp4` video encoding (`I_PCM` + `P_Skip`)
run locally in pure Rust; neither Python nor an external encoder is required:

```bash
cargo run --profile tools -p baylee-tools -- recording record --duration-ms 3000 --fps 15 --format all --diff
# Or start (with optional "video": true to emit recording.mp4 + recording-step.mp4 on the worker),
# perform a /pointer or /key action, then poll separately:
curl -s -XPOST http://127.0.0.1:28770/recording/start \
  -H 'Content-Type: application/json' -d '{"duration_ms":3000,"fps":15,"video":true}'
curl -s http://127.0.0.1:28770/recording/status
curl -s -XPOST http://127.0.0.1:28770/recording/stop -d '{}'
# The helper also exposes status and stop/cancel:
cargo run --profile tools -p baylee-tools -- recording status
cargo run --profile tools -p baylee-tools -- recording stop --cancel
cargo run --profile tools -p baylee-tools -- recording encode /tmp/baylee-recording-UUID --format all
```

Use the returned `recording.directory` (the platform's temporary directory,
not necessarily `/tmp`). Start answers `starting`, then status shows
`capturing`, `draining`, and finally `complete`, `cancelled`, or `failed`.
Stop answers immediately; poll until draining finishes before encoding.
`record` polls for completion and encodes automatically; Ctrl-C cancels capture
and preserves already saved frames. `--port` selects another loopback port.
A 30-second drain grace period bounds the wait after the requested duration.
`reason` distinguishes duration, manual stop, cancellation, size budget,
resize and failure. As with the other routes, inspect JSON `error` even on
HTTP 200. These three routes require the indicated verb, one loopback Host,
no Origin or Sec-Fetch headers, and at most 1 KiB of strict JSON; unknown
start/stop fields are rejected. The whole harness bounds HTTP heads to 8 KiB,
bodies to 16 KiB, and socket reads/writes have timeouts.

Only one recording runs at once. `duration_ms` is 1–30000, `fps` is 1–60,
and their product may request at most 900 nominal samples. There are two
outstanding permits total, covering renderer readback, the bounded writer
queue, and the PNG currently being written. A frame may contain at most
32 MiB of RGBA8 pixels (4K fits); a run reserves at most 2 GiB of raw pixels
across requests and ends early at that budget. This is a raw-pixel budget,
not an exact PNG disk-size limit. A window resized during readback ends the
capture instead of bypassing the limit. Slow rendering or writing drops
nominal slots with `cadence_missed` or `backpressure` in `gaps`; it never
issues a burst to catch up. Recorder scheduling runs after `Last` and its
deferred commands: an existing screenshot for the primary window (including
an explicit window target from feedback or `/screenshot`) takes priority,
with the recorder's slot counted as `target_busy`. Submission and delivery
markers are tracked separately. A rejected request that was never submitted,
or a delivered readback whose callback was lost, releases its permit and
records `callback_lost`. Each callback checks both the recording UUID and
request entity so a late old callback cannot write into a restarted run.
After a 10-second stall, scheduling stops and status reports the error.
Actually submitted readbacks without confirmed delivery and outstanding
writes keep their permits; if the renderer never responds, restart the client rather
than stacking more readbacks. No PNG encoding, filesystem writes or joins
block the app thread. Readback and background encoding still add GPU, CPU and
I/O overhead and can change observed cadence: record for animation QA, then
measure performance again with recording off. Synthetic helper fixtures prove
conversion and timing bookkeeping only, not gameplay or performance. A stop
or cancel before worker initialization completes produces a zero-frame run
with no capture clock (`started_unix_ms: 0`, `capture_end_us: 0`).

The directory is fresh, UUID-v7 named and owner-only on Unix. It contains
lossless, full-resolution `frame-NNNNNN.png` files, an append-only
`frames.jsonl` ledger of successfully saved samples, and `recording.json`
with final counts, limits, gaps and stop reason. PNGs are renamed into place
before their ledger rows are appended. Cancellation never deletes existing
captures. An interrupted client can leave the initial manifest and a partial
ledger. A write error permanently stops frame writes on that worker, including
frames already queued, so nothing is appended behind a damaged row.
`encode --allow-incomplete` recovers only the valid, newline-terminated prefix
up to the first malformed, partial or invalid-UTF-8 row; it never resumes at
later rows or edits the original ledger. `ledger_recovery` in the preview
report states the recovered row count and ignored bytes. Strict encoding
rejects that corruption and requires the explicit recovery option.
Treat these as sensitive local captures, including any account or card state
visible in the window. Nothing uploads them or sends them to feedback; no
audio or desktop screenshot is recorded. Keep them outside the repository.

**Cadence is real monotonic request time.** `nominal_us` names the requested
FPS slot, `requested_us` the actual screenshot request relative to the run,
`request_frame` the main-world frame, and `virtual_us` the absolute game
clock at that request, with its speed and pause state. `received_us` and
`received_frame` name async readback delivery, **not presentation time**;
`started_unix_ms` supplies the wall-clock anchor. The image is a real rendered
frame, but async capture cannot promise every displayed frame or identify its
exact display timestamp. Pausing or slowing the virtual clock does not slow
the recorder. Use `/timescale` to make a short animation easier to sample.

The helper produces animated WebP (lossless after preview scaling), GIF,
and `contact-sheet.png`, with labels below each sampled tile. Its default
`--cadence real` preserves gaps between actual requests; `nominal` uses slot
times and `virtual` uses game time, refusing a paused/non-increasing timeline.
GIF delays are rounded to 10 ms, WebP to 1 ms; cumulative rounding limits
drift. `preview-CADENCE.json` records the chosen delays and contact-sheet
slots. Agents inspect individual frames and the contact sheet; opening an
animation does not guarantee real-time playback or observation of every frame.
Use the original PNGs and ledger for exact flicker/pixel analysis; preview scaling and GIF palettes can change
pixels. Optional `--diff` writes `differences.csv`: consecutive full-resolution
RGB peak/mean channel deltas, changed-pixel fraction, and real/virtual time gaps.
This is a heuristic for finding frames to inspect, not automatic flicker or
bug proof; legitimate motion also changes pixels. It reads two raw frames at
a time. `--width` (default 640) controls preview size; conversion refuses more
than 64 million preview pixels in memory rather than silently dropping frames.
`--sheet-frames` selects 1–48 evenly spaced tiles (default 12). Metadata and
ledger reads are capped at 1 and 2 MiB; each input PNG is capped at 128 MiB
and 8 million pixels, with a bounded decoder. Filenames, dimensions, slots,
timestamps and paths are validated. Preview outputs are replaced atomically;
a failed individual output leaves its previous complete version intact.

Isolated helper checks (no running client):

```bash
# Coordinate with the shared Cargo owner before running checks:
cargo test -p baylee-tools recording::tests
cargo test -p baylee-client --features dev-control devctl::recording::tests
```

## Editing a shader without stopping the game

`--features dev-reload` puts bevy's embedded-asset watcher behind every shader
registered with `embedded_asset!` — all eight in `src/shaders/`, `arrow.wesl`
included — so saving `felt.wesl` repaints the table in the
client already on screen — no rebuild, no restart, no reconnect, and the game
keeps its position. Together with `/pause` it is how a look is worked on: stop
the picture, edit, look, edit again.

```bash
BAYLEE_DEV_CONTROL=28770 BEVY_ASSET_ROOT=$PWD \
    cargo run -p baylee-client --features dev-control,dev-reload
```

`BEVY_ASSET_ROOT` is not optional and the binary refuses to start without it,
which is the interesting part. `embedded_asset!` files each shader under the path
`file!()` gives it, and cargo writes that relative to the **workspace** root;
bevy's watcher strips its *own* base path off every changed file before looking
it up, and that base is `CARGO_MANIFEST_DIR` — this package, two directories
deeper — unless `BEVY_ASSET_ROOT` overrides it. Every lookup would miss, and
the failure is completely silent: a client that watches, notices, and reloads
nothing. A hard stop naming the right value is the only honest answer, since
the reload is the whole feature. Nothing else changes: the asset root proper is
already an absolute path, and an absolute join replaces the base rather than
extending it.

`BAYLEE_DEV_CONTROL` is on that line for a reason of its own and is the piece
most easily dropped: `--features dev-control` builds the harness in but opens
no socket without it, so a launch missing it hot-reloads perfectly and has
nothing to stop the picture with — and stopping the picture is half of what
the line is for.

The proof is the counter-test, because "the picture changed" is worth nothing
on a table that animates on its own. Pause the clock, screenshot twice, and the
two files are byte-identical; then turn `FELT_CLOTH` magenta and the felt is
magenta in the next screenshot; then put the colour back and the frame returns
byte for byte. The middle step is the claim, and the two outer ones are what
make it a measurement.

`--features dev-dylink` is the neighbouring feature and it is documented here
mostly to stop it being rediscovered: it links bevy as one shared library, and
on this crate a one-line edit to `main.rs` rebuilds in 2.0 s statically against
1.6 s through the dylib, for a two-minute first build. The workspace's
`[profile.dev] debug = "line-tables-only"` had already taken the link cost this
would have saved.

Both features were written up as impossible at bevy 0.19.1, with a resolver
error to prove it — `bevy_dylib ^0.19.1` and `notify-debouncer-full ^0.7.0`
each "could not be selected". Both crates had been on crates.io the whole time.
What had stopped was this machine's registry index cache, a year stale for
those two entries and never revalidated, so an error naming crates.io was
describing one laptop. Cargo's manifest carries the longer version of that;
the short one is that a resolver failure against a crate that plainly exists
is a claim about the local index until a `curl https://index.crates.io/…` says
otherwise.

## Playing it in a browser

A `wasm32-unknown-unknown` check says the client *compiles* for a browser. It
says nothing about whether it runs in one, and until 16.09.2026 nobody had
played a game there. Two things were broken, neither of them in the renderer,
and no gate this repo has could have seen either.

**Every font failed to load, so the browser client drew no text at all.**
Bevy's asset server asks for an `<asset>.meta` sibling before the asset
itself, and this repo ships none — natively that is a 404 and the default
meta is used. A static host for a single-page application answers an unknown
path with `index.html` and a **200**, so bevy read a page of HTML as a RON
`AssetMetaMinimal`, failed, and failed the *asset* with it. Measured against
`trunk serve`: `GET /assets/fonts/AlegreyaSans-Regular.ttf` is 200 and
263 804 bytes, the same path plus `.meta` is 200 and `text/html`, and all
eight fonts error. What that looks like from the outside is the part worth
keeping: the felt, the mats, the cards and their Scryfall art all draw
perfectly — those come over HTTP and never through the asset server — and
every glyph the client renders itself is simply not there, life totals,
button labels and prompt bar included. `AssetPlugin::meta_check` is
`AssetMetaCheck::Never` now, set for every platform rather than behind a
`cfg`: it is what a repo with no `.meta` file means everywhere, and a browser
is only where it was noticed.

**The gateway answered no CORS at all, so nothing it said could be read.**
The page is a `trunk serve` on :8080 and the gateway is not — that is the
whole reason `?gateway=…` exists — so every request the client makes is
cross-origin. The two halves fail differently, which is why the test checks
both: a request carrying `Authorization` is preflighted and was never sent,
because `OPTIONS /auth/login` was answered `405 Method Not Allowed` (axum
resolves a path to the methods a handler registered, and none registers
`OPTIONS`); a plain `GET` is a *simple* request that was sent, answered, and
then discarded by the browser for want of an `Access-Control-Allow-Origin`.
The gateway now carries one middleware that answers every preflight `204` and
puts `Access-Control-Allow-Origin: *` on everything. `*` is a decision:
this gateway authenticates with a bearer token in a header and sets no cookie
anywhere, so a cross-origin request brings nothing ambient with it and a
stranger's page can reach these routes as an anonymous client and no further.
`Allow-Credentials` is therefore never sent, and
`crates/baylee-gateway/tests/e2e_cors.rs` asserts its absence beside the
wildcard — the two are only defensible together.

**The page is not in fullscreen, and never asks to be.** It looks like it:
`index.html` gives `html`, `body` and the canvas `height: 100%` with
`overflow: hidden`, so the game occupies the entire viewport with no page
around it. Measured in Chrome, `document.fullscreenElement` is `null` and the
console carries no gesture refusal, and `Window::set_maximized` — which the
native build calls — is an explicit no-op in winit's web backend. So a
browser window that fills the screen is Chrome's own window doing it. Framing
the canvas is a change to that stylesheet and to nothing in Rust.

**The desktop waits for a rendered arrival screen** (`standalone::opening`).
The window opens hidden so winit can position and maximise it first. On
Windows and Linux, the renderer checks for a presented frame with a drawable
arrival material and a compiled blit to the window format. A GPU queue
completion callback then releases the window. Metal skips drawable acquisition
for an invisible window, so macOS shows a native Baylee logo on that same
window during startup. The callback crossfades it into the rendered arrival
screen over 140 ms, immediately with reduced motion. Neither path waits on
network probes or the animated background. Drivers that need a mapped window
get one within three seconds. The GPU watchdog gives them eight seconds from
the first visible update to finish drawing before releasing the cover and
music. Stalled frames that outlast the crossfade skip it. Logs distinguish `window
shown on frame N`, `arrival visible on frame N` and the watchdog warning.

A browser's canvas and a phone's surface are the page's and the system's
to show, and keep `visible` as bevy sets it. A minimised window
draws no frames: Windows sends no occlusion for it but resizes it to
nothing, which `quality::window_minimised` reads (`docs/perf-client.md`
§"Windows"). The hidden window is never paced as minimised or occluded
(`quality::pace`): Windows sends a hidden window no event at all, not even
the redraw winit asks for, so a loop paused at 0 fps before first paint
could sleep for good with the window hidden. The pause came with 84b743bca
(15.11.2026); 0.2.3-beta.o1, the first release with it, was seen that way on
Windows: music, a process in the Task Manager, no window and no taskbar
button (28.11.2026;
`standalone::tests::the_pacer_never_parks_the_window_before_it_is_shown`).

## Verification

- `cargo test -p baylee-client --test integration duel_flow::` plays real games headlessly
  through the client's own path (host → view → board model → interaction).
- `cargo dev gate wasm`, part of `cargo dev land`, type-checks the crates that
  must keep compiling for `wasm32-unknown-unknown` (`gate::wasm` in `baylee-dev`
  names them). The browser-only paths (settings storage, entropy) compile
  nowhere else, so without that check they rot silently until the release's
  server package builds the page.
- Browser entropy is the `wasm_js` feature on `getrandom`, and nothing else.
  It used to need a `getrandom_backend` cfg in `.cargo/config.toml` beside it —
  `getrandom` 0.4 dropped that value from the ones it declares, so the flag
  stopped selecting anything and was removed. A stale rustflag is worse than
  no rustflag: it reads as load-bearing and is not, and cargo says nothing
  about a cfg value a dependency no longer knows.

### Dock extension and discard feedback (September 2026)

The occasional drawer uses the ledge rail’s mineral material,
champagne tooling and ivory text, with an open foot joining the rail. Its
material handle is separate because its measured dimensions differ. Forced
hand-size discard keeps a live selected/required count in that extension;
selected hand cards carry checkmarks and the confirmation names the number
of cards to discard instead of saying “OK”.

Ambient sky changes retain the slow six-second crossfade. An active game
day/night designation overrides the ambient preference and settles in about
1.2 seconds, including a warm dawn/dusk between endpoints. Reduced motion
switches immediately. With no designation, the ambient preference applies.


### Printing identity and animated finishes (September 2026)

Print references are local to a game. Closing a duel now clears print-keyed
textures, their arrival/failure state, preloads, and both UI and board material
caches. Previously a second game could reuse the first game's image for the
same numeric print reference, including in the hand. URL-keyed deck previews
and the shared card back remain independent of that reset.

Both card shaders use the same artwork-aware finish function. Foil shifts its
interference hue with sampled pigment and a slowly travelling light; etched
highlights image contours and filtered metallic grain. Both catch light along
the rounded edge, preserve dark ink and bright text boxes, and honor reduced
motion. The same material path covers the hand, board, duel hover preview,
printing picker, deck thumbnails and builder hover preview.


### Prepared startup and table entrances (26.09.2026)

`arrival.rs` owns a persistent full-screen cover across lobby/table camera
handoff. Startup waits for all nine shipped fonts, terminal results of the
initial saved-gateway probes and optional auth-config request, and renderer
preparation of the login behind it. A failed gateway probe is a terminal result:
the login can show that gateway as unavailable and still offer offline play.
Auth configuration has the same bounded timeout as the gateway probes.

On macOS an AppKit panel draws the sky, mountains, logo and renderer
milestones while Metal warms up. The login cover carries the same theme
through gateway and scene preparation, with a shortcut hint. Real events
advance the indicators. The music waits for the visible window and the
first submission callback, with a recovery timeout for an occluded drawable.
The login reveal starts only once the native cover has stepped aside.
The orbit opens, the landscape appears from the edges and the logo moves
to the measured position and size of the login mark. Reduced motion fades
the stationary logo away before revealing the form.

For a game, the cover appears on the frame that grants a seat. The actual table
renders beneath it in `DuelPhase::Opening`; required opening art must either
arrive or produce its established constructed-face fallback. GPU image/mesh
preparation and pipeline completion are acknowledged from `RenderApp`, tagged
with a scene generation and checked across three submitted frames. Only then
is `SeatReady` sent. Server timing and the strict multiplayer barrier are
specified in `docs/protocol.md` under “The curtain”.

The original `loading.wesl` draws a suspended brass instrument, etched rings,
converging particles and three readiness lights. The shared portal accelerates
into that centre and reveals the already rendered destination. The same UI
material briefly covers the roster during its entrance and exit so every
slot fades together. This needs no extra render target or blur.
It stops drawing after entry. Reduced motion keeps the artwork still and uses
a fade over the same synchronized interval. Text is in the regular EN/DE phrase
catalogue. A preparation failure offers return to the lobby; Escape works
throughout preparation. The ordinary short-request veil remains debounced.

The table cover introduces the whole seated roster. The viewer stays on the
left of the instrument. Up to four players fit on each side. When the roster
changes, compare at most 128 placements in order of fewest split teams, most
balanced columns and then seat order. An unassigned player counts as a side
of their own. Seven against one can spill across the instrument, so each
player keeps their team label and colour on both sides. The display uses
the table's public seat roster, Central's public player standings and portraits
when available, and deck names and formats published by the waiting room.
Ranked shows both seats' match-scoped deck titles and exact standings
from Central. Only the local seat can use its queue preview while waiting.
The cover and hover card receive no opponent deck lists or card identities.
Portraits, ratings and deck information can settle while the cover is
up. None is required for entry. Own render readiness and the confirmed total
are shown separately, with the shared departure countdown once scheduled.

The `dev-control` `/state` response includes `loading` with destination,
milestone, ready/total, monotonic departure, progress and error, allowing
screenshots to be matched to actual preparation rather than a guessed delay.
The offline `POST /seed` preview accepts `arrival_preview: "seats:12132000"`
with optional `arrival_names` and `arrival_teams` arrays. Team numbers run
from one to eight and zero denotes an independent seat. Release the held
cover with `arrival_preview: "clear"` before waiting for a settled screen.

**A pin does not hold an image in its store** (09.10.2026). The cover pins
every image and mesh it waits on with a strong handle, and that stops a drop,
not `Assets::remove`. A table opened at a phone's size sat on *"Der letzte
Feinschliff"* for ever (3 of 4 starts at 844 × 390, either scale factor):
its slab widens from 40.2 to 46.2 once the phone's layout settles, the felt
was recut under the cover, and the recut *removed* its old vein image. The
render world dropped the `GpuImage` with it, and the acknowledgement waited
for an image that no longer existed — resizing could not help. The recut now
only replaces the handle (the old points go with their last handle), and
`prepare` stops waiting on an image the store no longer holds
(`Prepared::forget_the_gone`), so no later removal can hold a cover up.

### Dedicated waiting room (2026-09-26)

The table search has one Create table action. Creation and joining no longer
require picking a deck beforehand. A granted waiting seat renders a dedicated
room inside the sanctuary frame, with host configuration on the left and seat
cards on the right. Smartphones target landscape orientation; shorter windows
scroll the room. Legal notices remain fixed and readable in the login area.
Each player chooses their
own deck in their seat; the host chooses AI decks. Deck name and format remain
visible. Shared rules are a draft with an explicit Apply action; unsaved rules
prevent starting. Configuration changes invalidate readiness. The live listing
follows the room id, so paging and a previous search cannot lose a seated room.

The host can set 2–8 chairs, teams, five AI profiles, room name, optional password,
0–7 free mulligans, 1–999 global/per-seat starting life, and up to 32 named extra
permanents per seat. Commander, 20-life duel and five-basic-land starting templates
populate these settings. These are starting-state templates, not deck legality
formats. Planechase remains unavailable for rooms. Play offers a separate
[Planechase practice board](planechase.md) with two seats on one device.

A fourth template, **Mixed** (owner, 10.10.2026), opens a table for decks of
different formats (`RoomSetup.format = mixed`, `docs/protocol.md` §"A mixed
table"): 20 life for every seat unless starting life or a seat's own life says
otherwise, no format warning before a Join (`play::format_warning`), every
seat's deck marked as fitting (`play::fits`), the Commander chip admitting the
table, and *Mixed*/*Gemischt* where the list, the room's title and its rules
rail name a table's format (`play::table_format`, `shelf::format_label`).
Edit rules over a mixed room reads it back as Mixed, and Apply keeps or clears
it with the template chosen.

**Waiting-room controls (12.12.2026).** Seats run clockwise in two arcs
of up to four tiles. The table keeps its order during a team edit.
The host can drag a portrait or name onto a team, the new team target
or the solo target. Empty teams disappear when the listing updates.
The same choices are available by tapping a player or a target. Wheel
scrolling and swipes outside the drag handles still move the room.
The circular seat map highlights the viewer and the represented seat.
It opens the seat picker. Decks, starting positions and player details
open in sheets with a separate scroll position.

The rail counts occupied seats, decks and readiness. A registered
player's avatar and public rank share the profile cache and use the
same best player standing. The ribbon in the detail sheet opens the
profile. Its hint gives the format and career record for that standing.
Automatic splits alternate seats and send
one ordinary team change at a time. A changed listing or a failed request
stops the batch, leaving acknowledged changes visible.

The host can target one chair, several, a team or all in Starting position.
Quick changes and copying (including printings and counters) work locally.
Enter or Local preview reads a life total, exact counted deck rows or a
local card filter in the respective tab. Only Ask AI submits the prompt.
The optional Central assistant takes only the text entered for the chosen
task. A table answer may set life, shared mulligans or five basics. Card
lists must resolve completely to permanents in the local pool. Search
results need a further pick. Recipient selection stays local. A preview
can enter the draft only while its source is current. A change of player
or team at a selected seat discards an outstanding suggestion, even if
the starting cards stayed in place. Readiness alone keeps the preview.
Undo restores the previous draft and Save sends the room update.

The table assistant belongs to the current host. Guests have no entry,
keyboard target or editor. Handing over the table clears the request,
prompt and preview. Its examples populate an editable field and preview
the corresponding change locally, including team membership. Ask AI
sends just that field and the number of seats to Central's optional
`room` task. No roster, deck catalogue, credential or pairing token is
attached. The answer can suggest one existing control or draft change.
Seat numbers start at one. An untargeted starting position covers everyone.
Deck, list and profile names must have a unique local match. Protected
credentials stay in their ordinary forms. Before confirmation the client
resolves the target again, including the table, draft, pending pairing and
selection identity. Ordinary consent and host decisions still apply.

Pairing opens a per-chair MCP setup sheet with registration commands,
JSON, a game prompt and the current approval request. The public address
and executable path come from the live pairing and current client. The
prompt refers only to the server name. Closing the sheet keeps the grant.
See [Game Seat setup](client-mcp.md) for all six registration options.

The Seating view selects a destination on the numbered roster. The host
can select a different source, lock or release an assignment, or exchange
only the setups. Incoming human offers and host decisions appear inline.
The host sees both starting positions before choosing which should move.
The authenticated listing supplies the current seat for the existing
handover. Offline the local keyboard follows the player into the game.
The roster reserves its scrollbar gutter across rebuilds. Local tables
refresh on edits and MCP events, without the network fallback timer.
Legacy gateways omit `places`, so their clients keep the usual roster.

**The Create-table sheet (owner, 12.12.2026).** Two sections share the
caption column of `lobby::form`. The table section holds name, chairs and
access. For new online tables a sliding eye switch at the right of the chair
count allows spectators by default. Offline there is no switch or password.
The game section holds template, starting life, the new online table's
decision clock, free mulligans and the loop rule with its explanation.
The four template tiles keep their hover hints. The assistant stands above
the form and marks the fields it filled. Compact frames stack captions
above their controls and put two tiles in each row.

On wide desktops the draft also previews the seat count and opening
rules. The waiting room tracks deck choice and readiness by seat. Its
grid centres incomplete rows and keeps the seats the same size. A change
of team, occupancy, deck availability or readiness briefly lights the
edge. The room clock survives a listing refresh, so changing one slot
does not animate the whole room again. Reduced motion skips the entry
and pulse.

Waiting-room player tiles and the player plates on the loading screen
share the [rank engravings](../art/baylee/ranks/README.md) with the
table. Their corner ornaments, metal, centre gem and light follow the
player's league, division and Champion podium place. An unplaced or guest
seat keeps its ordinary rim. Casual games show the strongest published
player standing across formats. Ranked games use the match's format.
Deck selection never changes the player's frame. Changes to a public
profile update its tile in place. The frame uses no extra hit region.

On the loading cover the same material enlarges the engraved corners and
sets a pair of facets per earned division step into a double rail. The
player clasp sits above the name and the deck clasp below the record.
Each plate supplies its own clearance, so a four-row table can keep its
text height. The Champion deck fan is shared across podium positions.
Its frame takes the exact position directly from the confirmed rating.

The selected deck has its own frame in the room, picker, ranked desk
and loading lineup. Only a recorded rating of this exact deck revision
earns the corresponding league metal and division clasp. Placement,
unknown and estimated decks use a plain card mount. The best deck in a
public profile is a separate historical statistic. A public deck title
and format alone cannot identify a revision or earn a frame.

On an ordinary table the client's private rating is bound to the local
seat and a confirmed account deck revision. Reuse a rating of the same
cards and format from the same account session when available. Opening the picker sends no
card information. The owner can request a preview there after reading
the disclosure about card identities and copy counts.

The three direct-entry fields select their contents on focus. Life takes
1–999, free mulligans 0–7. The clock accepts seconds, minutes with an
`m` or `min` suffix (including decimal minutes that give whole seconds),
and minutes with seconds (`1:17`, `1m17s`). Zero means untimed. Any whole
duration from 10 to 3600 seconds is valid. Matching presets use their wire
names. Other values go directly into `decision_timeout_secs` without rounding.
From any duration the step buttons select the next shorter or longer preset,
with untimed last. Invalid entries keep the form
open. Enter in a number field confirms that field. The primary button
checks all three values before opening or applying.

**A sheet's scrollbar never changes the sheet's width.** A sheet body that
may scroll (`surfaces::sheet_box_headed`, `sheet_box_with`) used to stand its
bar beside the content and take it out of the layout while nothing ran over
(`scrollbars::band_when_needed`). A sheet is rebuilt at every press in it,
and each rebuild began with the bar out, so for one frame the content was a
bar wider: the sheet "flickered in width" at every click (owner,
04.12.2026). The bar now lies over the content's own right padding
(`scrollbars::band_overlaid`: absolute, `StableGutter`), shown and hidden by
`Visibility` alone, so no frame lays the content out at another width.

The sheet's clock (create only) is a stepper over the gateway's fourteen
clocks (`GET /auth/config`, `docs/protocol.md` §"Which clock a table plays
at"), not a segmented row: fourteen labels fit no phone. It keeps room for the
widest label (`controls::stepper_room`), stops at both ends
(`play::step_clock`), and its buttons are not a radio group for the arrows.
Every clock this build knows has a label and a help line in each language;
one it does not know shows the wire's name and the gateway's blurb.
The earliest joined remaining human inherits the host role when the host leaves.

The login's stone frame, Baylee and lantern positions no longer receive pointer
parallax; only the deep scenery and water camera do. The deliberate portal
transition is retained. Gateway status and compatibility marks form one left
column; symmetric tile padding replaces the empty warning column on the right.

### Room card editor and full-width lobby (2026-09-26)

The lobby and waiting room use the viewport width. Table results have their own
scrollbar; the room's two panel edges start together. Host consent is the Start
action itself. A host with a deck is ready automatically, while guests still
confirm after changing a deck or after shared rules change. Each seat carries an
explicit readiness badge.

Starting permanents are per-copy badges with thumbnails, hover previews and a
remove action. The search dropdown matches localized and English permanent
names; Enter accepts its first suggestion. Each copy opens the existing catalog
picker for edition, language and finish without changing the saved deck. The
expanded badge editor adds/removes initial counter types and adjusts their
amounts. Counter names use the engine vocabulary: signed P/T pairs, loyalty,
lore, time, charge, poison, energy, rad, lifelink, level and numeric custom IDs.
Amounts are bounded to 1–999 and there are at most 32 counter types per copy.
These are initial-state counters, not an in-game effect or extra capabilities.

Login forms now place the named submit action and the switch to the other form
below their fields. Baylee and the lantern stand lower on the foreground floor.
The gateway-selection zoom affects the distant scenery, not the stone frame or
foreground props. Legal notices remain exclusively in the login area.

The native window and in-client app name are `Baylee`. On macOS the standalone
client also installs the bundled `brand/baylee.icns` into AppKit at startup,
so Cargo/direct launches use the same Dock icon as the packaged `.app`.
The setter runs on the main thread and accepts only a decoded, non-null image;
the installed image is read back to verify the assignment.

On Windows and Linux X11 the client sets its window's icon itself
(`window_icon.rs`), since Bevy (0.19, and 0.20 still) has none: once winit has made the primary
window, a main-thread system reaches it through `bevy::winit::WINIT_WINDOWS`.
Windows loads the executable's own icon resource (ordinal 1, `build.rs`) at
the title bar's and the taskbar's size; X11 takes `brand/baylee-window.png`.
The window is named `baylee` (`Window::name`): Wayland's `app_id` and X11's
`WM_CLASS`, matching `baylee.desktop`, from which a Wayland shell takes the
icon. On Windows the process claims the `AppUserModelID` of the setup's
shortcuts before its first window. Where each package puts the icon:
`docs/releasing.md` §"Installers".

### Token abilities after their source disappears

A sacrificed Food keeps its image and exact English Oracle ability sentence
on the stack. The engine captures its token provenance with the ability list;
the host sends `StackItem::Ability.token`, and the board requests that token's
existing full-image key without looking the vanished source up. The sentence
comes from the verified token/index entry in `baylee_cards::tokens::ability_text`,
which the activation sheet also reads. Unknown token/index pairs have no
invented text. Food uses the normal English fallback even in a German UI.

The provenance survives a fresh view/reconnect. It is stored in the same
four-byte `AbilityOrigin` that carries a copied card face, so `GameObject`
remains within its measured 312-byte memory budget.


### Readability pass, 2 October 2026

Crowded battlefield rows now retain two thirds of each upright card rather
than one third. They reach the existing scrolling threshold sooner; identity,
marks, targeting and grouping rules are unchanged. A wide duel's scrollbar
uses the available seam up to its grab strip's width, instead of a 0.010-unit
hairline. Narrow seams and ring-table margins retain their safe bounds.

The default hover picture is 384 pixels wide (previously 308), fitted to the
viewport with the original aspect ratio. The preview scale setting still
multiplies this base, including existing saved settings. Constructed text
faces cap name/type/body at 26/19/18 pixels. Long rules stop shrinking at
14 pixels and remain scrollable; smaller thumbnail faces keep their own
proportional type. The shared preferred-size function is also exercised by
window-edge and report-button placement tests.

Wide desktop duels now frame the playmats with a 0.65-unit gutter instead
of 1.55, keeping the mat borders visible and enlarging the projected cards
by about six percent at 1440×900. Lane geometry and centered packing remain
shared with the hit regions. Small windows and ring tables retain their
framing. General HUD/lobby type is ten percent larger through the shared
Alegreya Sans/Faustina scales; menu width, hand-tool reservations and stack
text budgets follow the increase. Life totals continue fitting all digits.


### Login transition and score follow-up, 2 October 2026

Primary button shader surfaces now follow the front-panel fade. An individual
surface acquires its own material only when it first fades; the shared
resting material stays unchanged. Reversing the passage restores opacity
from the original alpha rather than compounding it. This removes the solid
blue/gray bars that remained after the button's text and frame disappeared.

### Compact gameplay annotations and offline lobby

Chosen creature types are displayed by their localized name, without a
“Chosen:” prefix. Charge counters use a number and the existing Font Awesome
battery-half glyph; card hover expands them to the full localized wording.
Card interaction and image notices remain unobstructed.

The empty offline play area provides the single direct house-AI start action
and explains the alternative room setup; it does not ask for online invites.
An empty table list no longer creates a scrollbar. UX evidence and follow-up
observations live in `docs/history/ux-review-2026-10-02.md`.

### Compact room preparation (2026-10-02)

Seat cards put player/readiness and deck/deck-picker on shared wrapping rows;
readiness is a non-interactive text badge. Team and AI selectors share a row.
Starting permanents are behind a per-seat expander with their count visible
when collapsed. Switching or closing an editor retains the draft and search
buffer but moves focus out of hidden card/counter inputs. The desktop/tablet
room header stays above the scroller so Start and Leave remain reachable;
the room now has a scrollbar. Offline guidance describes local deck/AI setup
and omits the online host-succession explanation.

Permanent annotations use renderer-independent collision placement, measured
logical text size after layout, and occupied rectangles for card prints,
preview bubbles and already placed labels. They stay within the window and
prefer beside, then below, then above their card; subpixel projection changes
do not alternate otherwise equivalent labels across a row. If no free bounded
position exists, the label is hidden rather than covering a printing.

The personal deck overview displays copy counts supplied by both the gateway
and offline performer. Responses without these totals still say “rows”; the
house-library catalog retains that wording until its summary supplies totals.

## The table's beta.8 reports (12.10.2026)

Players' reports from the beta.6 games, the table's half (`.claude/b8`
lists them; the game log's are under §"Wider, grouped, and saying what was
chosen").

- **A side seat's plate reads (reports 04, 19).** At a ring a seat's
  plate lies along its mat's edge, turned most of a quarter for the seats
  at the sides. Bevy clips a node to its *unturned* rectangle moved to where
  the node is (`bevy_ui::update::update_clipping`), so the plate's clip lay
  across it and cut every letter of the name, the life and the counts to a
  sliver. A plate's nodes clip as they were built only while it reads level
  or upside down, and not at all while it is turned
  (`seatbar::attached::TurnedClip`, `clip_only_level`).
- **A press on an attacker sends it where the aim is (report 24).** A
  creature already sent at one defender, pressed again with the aim on
  another (a planeswalker tapped on the table, or its *Aim* row), was taken
  out of the attack, and a player who meant "attack Oko" sent nothing.
  `Interaction::toggle` now reassigns it to the aimed defender; only a
  press on one aimed where it already goes withdraws it.
- **A copy wears its original's printing (report 02).** `board::art_in`
  draws a permanent that has become a copy of a card (`worn`) with the
  printing, and so the finish, of that card where the seat's own view shows
  it face up, the battlefield's first (`shown_print`); only where the view
  shows none is it the registry's reference printing as before. The board
  (`wear_shown_prints`, after grouping) and the texture preloader ask the
  same function, so the picture warmed is the one drawn. Nothing new crosses
  the wire and nothing hidden is read: the printing is one the seat was
  shown.
- **What a question will take is lit (report 09).** A card the pending
  choice accepts and has not taken yet wears `glow::CHOOSABLE`, a pale
  breathing ring of light on the felt (`floor_light`), chosen over every
  other offer but the armed one (`table::placement::choosable`). The report
  asked for the others darkened, which was first refused as tinting a
  Scryfall image; the owner has since ruled that the image rule is about
  lasting alteration (13.10.2026, `docs/legal.md` §3), so the others are
  now dimmed too, for as long as the question is open ("A passing state lies
  on the print", below). A press on one the choice will not take answers
  nothing, as it did (`activate_card` falls through to `Answer::Refused`).
- **A question about one permanent lights it (protocol 45, the owner,
  12.11.2026).** Cleansing ("for each land, destroy that land unless any
  player pays 1 life") asks land by land (CR 608.2d), and since protocol 45
  `YesNoPrompt::PayLife` names the land (`permanent`). While this seat's
  question is open that land wears `CHOOSABLE`'s light and every other
  permanent is dimmed (`Interaction::asked_about`, `leaves_out`), so the
  light walks from land to land as the questions come; a press on it
  answers nothing, the question is answered on the shelf. The line names the
  land and, where it is another player's, whose: its controller off the
  view (`Interaction::prompt_in`, `Prompt::YesNo::whose`), named by
  `i18n::seat_name` — "Pay 1 life for Mira's Plains?" / "1 Lebenspunkt für
  Plains von Mira zahlen?", the seat's own land by its name alone
  (`PayLifeFor`, `PayLifeForTheirs`). `/state` gives the land as
  `interaction.asked_about`. A life payment about no permanent (ward, a
  resolving "you may pay N life") lights and dims nothing, as before.
- **A passing state lies on the print (the owner, 13.10.2026).** A state
  that comes and goes with the game is one term in each card shader after
  the finish (`card_common.wesl`'s `veiled`), weighed by the card's
  `CardParams::veil` and zero on every other card, which then draws exactly
  as before; the guard `cardmat::nothing_but_the_finish_is_drawn_on_the_print`
  allows that term and nothing else. Its bits (`cardmat::veil`): **dimmed**
  (`DIM`), a permanent this seat's own question leaves out
  (`Interaction::leaves_out`: not a legal choice and not chosen; in combat
  neither a creature the declaration may take nor what it is declared
  against, and in a block every creature that may block some attacker, so
  nothing darkens and lights again as the aim walks), keeping 0.38 of its
  light and losing a third of its colour. Only the asking seat's table dims,
  only permanents (the hand has its own halo), not for a choice whose
  options are left implicit or an ordering. It comes on over
  `veil::DIM_FADE` (0.18 s) and goes at once when the question is answered.
  The state rides in the material key (`CardLook::veil`), on its way as a
  transient look like a sweep (`VeilTrack`, per card in
  `SceneIndex::veils`, the clock `globals.time` is written from), then
  settled, the one look every card in that state shares; a still table
  (`reduce_motion`) cuts. A card drawn before in no state fades in; one drawn
  for the first time is already in its states.
- **A phased-out permanent is drawn, grey (the owner, 13.10.2026).** Until
  then the board model dropped it. CR 702.26b treats it as though it does
  not exist, but it is still on the battlefield and comes back, so the rows
  now draw it where it lies (`board::build_pod`), never piled with phased-in
  ones (the summary key carries the status), with what phased out with it
  (CR 702.26g) still tucked under it, and it counts in no summary (threat,
  token chips). On the table it is `veil::PHASED`: its colour gone, faded
  0.6 of the way to the blue hour's felt tone, a pale band drifting slowly
  down it; it fades over `veil::SLOW_FADE` (0.6 s) out and back in, and
  wears no shell, no sleep and no keyword marks (`table::placement`). The
  view always carried the status (`ObjectStatus::PHASED_OUT`); no
  `VIEW_VERSION` change.
- **Summoning sickness reads at a glance (the owner, 13.10.2026: "deutlich
  sichtbarer").** The wave alone was too quiet: a crest every six seconds,
  at most 0.35 of moonlight, and not drawn at all where it would land on
  another card's print (a fanned row). The card itself now wears
  `veil::ASLEEP` while `CardGroup::summoning_sick` (CR 302.6; haste already
  answers it): the print a shade cooler and moonlight breathing in from its
  edge, `ASLEEP_REACH` (0.11 card widths) deep, between 0.22 and 0.52 once
  every `ASLEEP_PERIOD` (3.6 s), held at its mean under `reduce_motion`. It
  is the card's own surface, so it shows in a fanned row as far as the card
  does and on every seat's board alike, and it fades out over
  `veil::SLOW_FADE` as the creature wakes at its controller's turn. The wave
  runs on top, quicker and brighter (`WAVE_TRAVEL` 2.8 s, `WAVE_PERIOD`
  4.2 s, up to 0.6). The plate's moon-grey ink stays.
- **The name and type choosers' box looks like a search box (report 16):**
  a magnifier, the words typed or "type to search…" in the quieter ink, a
  caret, at least 280 wide (`drawer::filter_field`).
- **The attack chooser folds (report 25).** Its last row hides the list,
  leaving one row that opens it again with how many rows it holds
  (`attack::FOLD`, `Duel::attack_list_folded`, for the whole game): with
  many defenders and creatures the list stood over the player's own board,
  and every creature can be sent from the table as well.
- **A leveler's level and a permanent with no abilities (reports 30,
  21)** are labels beside the card, the persistent ones that already say
  what a Pithing Needle named or how many charge counters a permanent has
  (`hud::chosen_type`): "LV 5" ("Level 5" under the pointer) from its level
  counters, and "No abilities" from the view's new
  `ObjectStatus::NO_ABILITIES` (the host sets it where the projection says
  every ability is gone, `Characteristics::abilities_lost`, never on a
  face-down permanent). A label lies beside the print and never on it, as
  every annotation does. The strip's marks stay keywords only: a new mark is
  a new glyph through `MARK_GLYPHS`, which docs/legal.md §2a would have to
  allow first.
- **A permanent whose card types changed says so (report 01a27b3afa14,
  15.12.2026).** A creature card Vraska, the Silencer returned as a Treasure
  artifact stood in the support row, as it should, under a creature's print,
  and the owner asked why it was not with the creatures. The row is decided
  by the view's types (`board::lane_of`), which were right; what was missing
  is the sentence. Where an object's card types differ from its face's
  printed ones, the same label says "Now: Artifact — Treasure"
  (`Phrase::HudNowTypes`, `card_face::changed_type_line`, the line
  translated by `type_names`): a crewed Vehicle and an animated land say it
  too. Card types only, never a subtype gained, and nothing on a face-down
  permanent.
- **A type the table gains together is said once (report 01a280a4,
  16.12.2026).** Under a Mycosynth Lattice every permanent wore its own
  "Jetzt: Artefaktkreatur — …" plate, and the owner found the table buried:
  "Das mit den Infotexten müssen wir grundlegend eleganter hin kriegen."
  `client-core::typechange` reads the view for card types permanents gained
  together: a type a visible permanent's static ability adds to more than
  itself or its host (`Modifier::AddType`, the animating modifiers; never
  `Filter::This` or `AttachedToBySource`, never a permanent that lost its
  abilities), counted for a permanent only where that ability's filter
  provably takes it in as the view shows it (`typechange::reaches`: types,
  supertypes, subtypes, "you control", "another"; anything else answers
  nothing and the label stays). A crewed Vehicle beside Living Lands, a
  one-shot effect whose spell is gone, keep their labels. Each such change
  is one capsule of the client's glass beside the dial, the table's common
  ground (`hud::type_notice`, the layers' mark `glyph::LAYERS`): "Jetzt auch
  Artefakt: alle Permanents · Mycosynth Lattice", or "… : 5 Permanents ·
  Living Lands" where it reaches only some. It is placed by
  `chosen_type::sync` before the labels, clear of every print, label and
  standing panel; the hover preview passes over it rather than move it, and a
  notice with no place at all says nothing, so the permanents it spoke for
  say their own lines again (`TypeChanges::unsay`). A permanent whose whole
  change that is (a type gained with others, none lost) says nothing of it
  on its own label; where the notice does not
  say "every permanent" it wears a short "+Kreatur" instead, so the cards it
  means can be found. The whole line comes back where the player asks about a
  card: on the hovered one, and on every one while the reading key (Cmd/Alt)
  is held, whose preview face reads the line too. A change that is the
  card's own keeps its label as before: a type lost (a god under its
  devotion), a type nobody else gained (a crewed Vehicle beside a Lattice).
- **A type line no card prints is still the player's language (report
  01a280a4).** "Basic Artifact Land — Forest" stood in English beside
  "Artefakt, Land": `type_names` translated a head only where some printing
  had it whole, and returned the whole line, subtypes too, where none did.
  Such a head is now composed of heads printings have (`composed_head`): the
  supertypes with the longest run of card types they are printed with
  ("Standardland"), the rest by the longest runs the vocabulary names, joined
  as the language joins two names ("Artefakt, Standardland — Wald"); a head
  that is not English type words is left as it came. The preview's text face
  of a permanent whose types changed reads its line the same way
  (`face::of_object`), where it used to read the engine's English words.
- **Leaving a table (report 33).** The game menu's *Leave the table*
  (`MenuAction::LeaveGame`, two presses like the concession, disarmed by the
  same things) closes the table without conceding. At a networked table the
  lobby says so on the way back (`LobbyRequest::Depart`, `POST
  /lobby/depart`, docs/protocol.md §"Leaving, and losing the connection"),
  so the house takes the chair at once rather than after the reconnect
  window, and the lobby says "You left the table". Offline the game this
  client hosts ends with it. Armed, the row says only *Leave? Press again*,
  as short as the concession's, and what leaving costs stands in a quiet
  line under the row (*The house plays on for you.* / *This game ends.*),
  armed or not, as the host's Leave says it under its question (owner,
  22.10.2026: the armed words were too long for the row;
  `the_panel_is_wide_enough_for_everything_it_can_ever_say` now measures
  every row the menu draws). Arming adds no row: the panel grows upward
  from the burger, and a line that came with the arming slid the armed row
  out from under the pointer. A spectator's way
  out stays *Stop watching*; a finished game's stays the end screen's.

The October 14 real-client check recorded five seconds at 20 samples/s,
with hover-preview opening/closing, three concurrent one-shot screenshots,
pause/resume, cancellation and restart. It saved 99 frames and reported
one `target_busy` gap; all permits drained. Twelve paused raw frame pairs
were pixel-identical. GIF/WebP conversion, contact-sheet generation and
raw difference reporting succeeded. This is functional evidence, not a
performance measurement; see
[`perf-data/beta8-recording-qa.json`](perf-data/beta8-recording-qa.json).

### Minimum desktop layout canvas

Desktop UI layout uses at least **1280 × 720 logical pixels**. Below either
edge the complete UI shrinks uniformly by the smaller window-to-canvas ratio;
the other axis keeps its available space. Layout remains responsive above
that floor. Text-size preferences still apply within the canvas. This is a
layout floor, not a hard OS window-size restriction.

The fit is applied centrally through Bevy's `UiScale`; OS DPI, screenshot
resolution and dev-control input coordinates remain unchanged. Shell layout
uses `hud::scale::desktop_space`, table HUD placement uses `space`, and
pointer coordinates are converted at placement/drag boundaries. Dev-control
continues to report and accept logical **window** pixels, including below
the floor and on Retina displays. Native mobile and web layouts are unchanged.

Speed is public seat state (`SeatView::speed`, `VIEW_VERSION` 78): zero means
engines have not started and adds no HUD detail. Once started, the seat plate
and player chip show an S and the current speed; their accessible description
says “Speed N/4”, or “Max speed (4/4)” at four, in the selected language.
The agent narrator also names speed and max speed. Speed is not a counter
and does not enter proliferate choices.

### Stable table discovery (18.10.2026)

The lobby retains the header subtree across search, list refreshes and popover
changes when its visible identity is unchanged. Page teardown detaches it first;
changes to language, layout, account or navigation redraw it. Header materials
are attached before layout in PostUpdate, so a fresh bar never renders a plain
fallback frame before its surface arrives. Header ghost controls use eased tint
rather than a separate resting sheen.

Header menus measure the trigger relative to the safe area's origin. They use
the unrounded panel width to avoid feeding pixel rounding back into layout.
The first measured frame moves the panel, pointer and hit targets together
before display, including when a camera cutout shifts the header.

Table discovery shows gateway context, live counts and room actions. Online deck
selection belongs to the room; offline play keeps its deck-and-house controls.
A protected room requests its password in a modal identified by game id, with
Enter/Cancel/Escape and a modal tab order. A changing listing cannot redirect
that prompt to another table by index.

Loading stays in a reserved status row inside the table panel (150 ms appearance
delay, 300 ms minimum dwell). Normal websocket query resubscription is not a
connection failure. An empty pending listing shows skeletons rather than a
premature no-results claim. Rows have aligned occupancy/action columns, fixed
virtual-list pitch and eased hover tint/rim without changing their hit areas.
All new motion follows reduced-motion preferences.

Visual verification used four isolated native `dev-control` iterations on a local
gateway, with four waiting rooms (including a protected room). Iterations covered
1728 × 1052, 1280 × 800 and 1280 × 720, selected menu options, the protected-room
modal, search, hover and sidebar scrolling. A local HTTP/WebSocket proxy delayed
listing delivery by 1.2 seconds: the fourth run showed the list-local spinner
while pending and removed it after delivery. Header entity and control geometry
were unchanged across search when visible header facts stayed the same. Earlier
recordings dropped samples and are not evidence that every render frame is free
of flicker; the retained-subtree regression tests check the underlying teardown
bug directly.
