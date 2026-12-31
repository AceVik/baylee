# Choosing an ability

[Documentation](../README.md) › [Client](../client.md)

**What this is.** How a card presents its activated abilities. **Normative.** **For** players and interaction developers.

**In short.** Read the choices beside the card. A mana symbol can be a direct action. An ability that needs confirmation must show which row you have armed.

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
`docs/keyboard-map/spells.md` §"The ability sheet" is normative on the keys;
`baylee_client_core::abilitysheet` is the arithmetic and
`baylee-client-table/src/hud/sheet.rs` draws it.

#### One renderer, two models

The sheet draws **both** choosers a card can open: what a permanent can do,
and the ways a card in hand can be cast. Anchor each chooser to its card.
The drawer keeps the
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
01a27b3fc058). Such a spell is drawn as its modes to tick now, which
is at most nine rows (`casting.md` §"Which way to cast it is asked before
anything is tapped"); a list of ten ways of any other kind is still where this
asks for a counter rather than losing the tenth row. `RepeatedModes` (a mode
chosen more than once) is one row per option still, and is the one shape that
can.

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

## Mana at the top of the sheet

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
the grant, and Havenwood Battleground's `{G}` never sacrifices it. A priced tap
beside any other is a row, two priced ones are two. Then to the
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

**Equal granted abilities are one row** (*several Great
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

Show each ability the player can use. Jasmine Dragon Tea Shop can
make colourless mana, or mana of a chosen colour for Allies. Showing
only the tap cost would make those options hard to tell apart.
`baylee_cards_dsl::mana_made` reads the output for the label even
where the [generic matcher](mana.md#which-sources-to-offer) must
reject it.

Show floating mana at [its seat](players.md), one pip and a numeral
for each kind, so no one has to count symbols or rely on colour.
`ManaPoolView.restricted` has six counts indexed by `ManaColor::index`.
Put a rim around each restricted pip. Keep its original colour. The
engine decides which costs it can pay. See `client-core/src/manapool.rs`.

A restricted tap counts what a triggered mana ability adds to it, as an
unrestricted one does (`baylee_ai::apply_triggered_mana_bonus`): the
permanent is tapped once, one way, and `spend::beside` keeps whichever of
its two modes makes more. For example, Kinnan’s bonus applies to both the
colourless and the restricted ability of Delighted Halfling. Ignoring
the bonus on one would hide a legal way to pay.

`BoardMana::colors` is a choice for an ordinary ability, but repeated entries in
a host-projected fixed mixture are one bundle produced together, not independent
color choices. Ice Cauldron uses this to offer its exact last noted mana. Its
`BoardMana::restricted_to` names an object identity, not a card name: the client
plans that mana only for the projected spell with that identity, never for a
same-named spell or an activated ability. The optional field is omitted when
there is no object restriction, so older payloads retain their previous shape.
