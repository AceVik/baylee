# Reading a printed card

[Documentation](../README.md) › [Client](../client.md)

**What this is.** Borders, protections and the area reserved for the print. **Normative.** **For** players and graphics developers.

**In short.** Look around the edges for status and protection. Keep permanent decoration clear of the print so you can still read the card.

## The card surface

Art is the texture; the *finish* is the shader. One material
(`cardmat::CardMaterial`, one WGSL file shipped inside the binary with
`embedded_asset!`) draws every card, because a board of three hundred
permanents can afford one pipeline. What the rules and this client say about
a card stands on objects of their own, each with a material of its own.

### The print fills the card

For the [table preview](../../crates/baylee-client-table/src/hud/hand.rs),
`preview_want` starts at 384 px wide, multiplies by the player’s scale
clamped to 0.5–1.75, and takes 88/63 of that width for the height.
Then fit it to the window so a small screen keeps the whole card.

**The print fills the card**, 1 × 1.397 card widths, edge to edge.
Keep the image intact. The artist, collector and copyright lines run
along its foot, and tinting that band makes them hard to read.
Draw the permitted [marks](marks.md) as separate objects with these
placement rules ([image terms](../legal.md)).

- **The strip** (`cardrail::Strip`, `marksmat.rs`, `label_strip`) lies on
  the art along the seam between the art and the type line, as a lifted
  object with its own shadow, and carries the card's **label** from the
  left: the counters' chip, the keyword marks and the identity crests. See [the strip](marks.md#the-strip-above-the-print).
- **The plate** stands at the card's bottom right, where the print says
  its power and toughness: beside the printed box over the black border,
  on the card's own foot in a fan, upright under a tapped card ([placement](marks.md#the-plate-and-its-numbers)).
- **The count badge** stands at the card's top-right corner: outside it,
  over the top edge in an ultrawide duel and beside the right edge
  elsewhere, or grown onto the corner where it must to be read ("Grouping
  and the token summary"). On the battlefield it is drawn larger than on
  the preview where its room allows. Beside the card the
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

  **Readable at every seat count**. The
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
  edge. The amber chase, the indigo chase, the
  armed gold and the blue will-tap pulse are the frame rim's own colours and
  motion; the material key is the four offers (`cardmat::glow::OFFERS`).
- **Protection** is a mark on the strip (hexproof, indestructible and shroud
  were appended to `MARK_ORDER` as slots 12–14, the index being the wire and
  the atlas cell), and a **border** round the card is its glance
  (`shellmat.rs`, `shell.wesl`; "nicht mehr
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

## What a missing protection band does not say

It does not say that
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
  was (`docs/legal/images.md` §3), beside the moonlight the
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
  **The preview wears them too**: UI nodes hanging off the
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
  what that printing *is* and
  light that passes over the whole card and leaves nothing behind: the
  table's lamp pool, the arrival sweep and the zone-change doors. Avoid a permanent coating. It lifts
  blacks from 18 to 23–26 of 255, including on the artist’s line.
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

### Printing identity and animated finishes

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
