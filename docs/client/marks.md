# Marks, finishes and corners

[Documentation](../README.md) › [Client](../client.md)

**What this is.** What changes the appearance of a card. **Normative.** **For** players and graphics developers.

**In short.** A finish follows the printing. A mark follows the current view of the card. Keep those two sources separate when several cards share artwork.

Foil and etched finishes share `print_finish` in `card_common.wesl`.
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
finish and nothing else of ours. What the frame said there — the armed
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
  `docs/keyboard-map/spells.md` §Arming): a bright light pulled in tight
  against the card's edge, breathing in place and **not** travelling, because
  the offer has already been accepted and a light that still moved would say
  it was still a suggestion. `glow::WILL_TAP` is what that deed would spend —
  the sources of an armed mana `Run` — cool where the other two are warm, and
  a beat behind the armed card, because the price follows the verb. `glow_of`
  drops `ACTIVATABLE` on an armed card rather than drawing both: one light
  carrying a chase *and* a ring would be saying the same thing twice with
  nothing left to read the difference from. `Offer::on` answers both from a
  `CardGroup`'s **members** rather than its representative — a plan taps one
  particular Forest and the card drawn for it may stand for four — and both
  are *any* where `CardGroup::activatable` is *all*, because that rule exists
  to stop an offer inviting a click that gets refused and these two invite
  nothing.

## The strip above the print

- **The strip says what the card does in combat.** Fifteen keywords —
  flying, first and double strike, deathtouch, haste, lifelink, menace,
  reach, trample, vigilance, defender, prowess, and since #298 hexproof,
  indestructible and shroud — are marks in a row, one place each, always in
  the same order (`client-core/src/cardrail.rs`). They
  are marks and not more paint because paint cannot *count*: a creature can
  carry six of these at once, and six colours mixed into one border is one
  colour that says nothing. **The mark is the Mana font's own ability
  glyph**, baked to a distance field at startup by `markatlas.rs` and sampled
  out of one atlas row. Use the familiar glyph to make each ability
  recognisable at a glance.
  `cardrail::MARK_GLYPHS` is one of the three doors those codepoints come
  through, and `docs/legal/symbols.md` §2a is what makes that a rule rather
  than tidiness.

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
  shows there. The strip wore a crescent until the wave; its place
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
  provenance first, then the commander, then the Ring-bearer's brass with its
  circle. The answer was a crown on the top
  edge, a column in the right margin and slips under the name before #274,
  and all three were on the print; #274 made it the frame's paper, and #298
  cut that paper down to the crest. At table size the paper is the answer
  and the glyph is not relied on; in the preview it names it. The ink holds
  4.5:1 on all the papers (`the_ink_reads_on_every_paper`; the slips' ink
  measured 3.5:1 on the oxblood).

## The plate and its numbers

- **The plate says what the card *is* in numbers.** A creature's power and
  toughness, or a planeswalker's loyalty behind a gilt rim, on a dark plate
  of its own with its own shadow (`platemat.rs`, `plate.wesl`,
  `plate_ui.wesl`; `card_common.wesl`'s `plate_object`). Keep it at the
  bottom right of the card, where the print says them, by one rule for every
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
  Gargoyle's 4/4 read "/4". It was the print, not the rim,
  which sorts a rung under the plate (`RIM_RUNG`) and is painted first
  (`a_plate_rides_its_card_through_a_fliers_bank`; the old turn-back put a
  corner 0.015 off the plate's height over the face).

## Which way the numbers face

**It reads upright to the one looking** (a `6/1` upside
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
  (`docs/legal/images.md` §3), measured as `PRINTED_BOX` (0.745–0.945 by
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
  its base. `client-core/src/cardplate.rs` decides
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
  (`+2`), and a lopsided one in full, shrinking to fit. Use figures because pips would
  make a player decode a counter before reading its effect. Keep charge, time, level, keyword and
  loyalty counters on a non-planeswalker off this chip. Use the tooltip and
  [labels beside the card](#labels-beside-a-permanent) for the details. Drawn large (`BASE_AA`, the same test the damage rules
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

## Pictograms and the shader budget

The pictograms live in a third shader file, `card_common.wesl`, together with
the printed corner both shaders cut at: it is everything the table and the
overlay have to agree about. It contains no bindings and no bevy syntax at all
— every shader-global it needs, the time and the colour underneath, arrives as
a parameter — which is what lets bevy compile it as an imported module, what
keeps it clear of the two different bind groups the two shaders read `globals`
from, and what lets the naga test parse it on its own. Which item of the strip a
fragment is inside is found by laying the label's items out in order
(`LABEL_ITEMS`, twenty: the chip, the moon's empty place, fifteen marks, three crests), as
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

## Labels beside a permanent

Chosen creature types are displayed by their localized name, without a
“Chosen:” prefix. Charge counters use a number and the existing Font Awesome
battery-half glyph; card hover expands them to the full localized wording.
Card interaction and image notices remain unobstructed.
Permanent annotations use renderer-independent collision placement, measured
logical text size after layout, and occupied rectangles for card prints,
preview bubbles and already placed labels. They stay within the window and
prefer beside, then below, then above their card; subpixel projection changes
do not alternate otherwise equivalent labels across a row. If no free bounded
position exists, the label is hidden rather than covering a printing.
