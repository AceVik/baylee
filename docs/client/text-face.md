# Reading a card without its picture

[Documentation](../README.md) › [Client](../client.md)

**What this is.** The face made from text and symbols. **Normative.** **For** players and graphics developers.

**In short.** Open the preview to read long text. A thumbnail has room for less. Measure the actual type before choosing where to break the lines.

### The text face

A token has no print, a printing's art can still be on its way, and a player
can ask for text over art (`face::wants_face`). The window is laid out and drawn as a card is:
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

## Measuring the print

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

**The interface lays its faces out its own way** (`textface::Layout`). The table keeps the layout above, because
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
  chips. Always fall back to the English Oracle text where the printed
  words are missing.
- **The foot credits the printing** — `set name · artist`, the set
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

## Text size and overflow

`textface::Step` is the interface's text
size (five steps, 0.790 to 1.266, `XS S M L XL`, the default `M` at 1.000;
legacy sizes ran 0.702 to 1.125 with the default called `L`, and a
stored step is read one name down so nobody's size changed, the old `XS`
reading the new `XS`, the nearest left): a face multiplies only its clamps
by the step's factor and takes the step's rules floor (13, 14, 14, 16,
18 px). On a 308 px test face even the smallest step keeps the
top clamps above the proportional sizes. The step also changes the
hand’s clamped sizes (`a_step_moves_the_clamps_and_the_floor_and_nothing_else`).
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

- **Rules text steps down, then scrolls.** It starts at 0.062 card
  widths (6–28 px, about 19 px on the 308 px test face) and steps a pixel at
  a time down to the step's floor, the last step landing on the floor itself
  (`textface::fit_body_at`; 14 px at the default step). Past the floor the
  text box scrolls, with a thin bar in the bars' colour in its right margin
  (`face::FaceScrollbar`) and a `▾` at its foot while more is below
  (`face::FaceMore`). Both stand from the frame the face is spawned on where
  the fit's model says the text runs over, and `show_scrollbars` keeps them
  true to bevy's layout after; the margin is kept whether the bar shows or
  not, so the text never reflows when it appears (`SCROLL_MARGIN`).
  Test that each card fits or shows its scrollbar. A hyphenated word
  can break differently in Bevy and make the scrollbar appear a frame
  late. See [measurements](../history/2026-12-31-client-runs.md#card-text-at-four-preview-widths).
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
  ([the table](table.md), `hud::scroll`), with one exception.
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
