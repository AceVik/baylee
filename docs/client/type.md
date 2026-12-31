# Reading text and prompts

[Documentation](../README.md) › [Client](../client.md)

**What this is.** Font families, scale and space for a question. **Normative.** **For** players and interface developers.

**In short.** Card prose and controls use different type. Measure them separately so a larger text step still leaves the answer in reach.

## Two families

The interface is set in **Alegreya Sans** and what a card *says* is set in
**Faustina**, and the split is the point: one face separated by size gave a
card's printed text and the button beside it the same voice, and a card's
rules text is a **quotation**. `hud::UiFonts` carries seven files — five
static Alegreya Sans cuts (Regular, Medium, Bold, and the italic of the first
two) and Faustina upright and italic, variable on `wght` 300–800 — beside the
icon and mana faces. This **overrides `docs/history/2026-12-30-proposals/design.md` §1.2**, which shipped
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
sheet use that surface. The zone dialog uses a panel.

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
which is why the zone dialog's current tab read fainter than the ones beside
it back when the browser was parchment too. It keeps its job as a *light* —
the card glow, the ordering badge — where it sits on its own fill.
`the_parchment_writes_no_letters_in_brass` holds it, over both parchment
surfaces.
