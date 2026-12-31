# Recognising a copy or token

[Documentation](../README.md) › [Client](../client.md)

**What this is.** The picture to use when a card has changed identity or has no printing. **Normative.** **For** players and table developers.

**In short.** A copy looks like what it copied. The mark and preview help you find the original. Use only a picture that this seat can identify.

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

### Where a token's picture comes from

One door, `baylee_cards::tokens::picture`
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
that no two different tokens wear one printed card. See [token pictures](../history/2026-11-legal.md#pictures-for-generated-tokens--17-november-2026)
and [tokens with abilities](../history/2026-12-legal.md#pictures-for-tokens-with-abilities--6-december-2026).

Two consequences of putting the lookup on `TokenDef` rather than in the
client. It is a `resolve` **parameter** and not a process-wide cell, because
`baylee-client-core` does not link the card registry (the `manaplan` /
`manasources` seam) and because a cell set on one path is already a known
fault — `ART_BASE` is that, and `docs/dev/observed-faults.md` entry 2 is
where it is written down. And the same parameter shape then took the second
source that has no printing.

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
`docs/dev/observed-faults.md` entry 16 is where that half stays open.

## Marking a copy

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

The mark is a **crest** at the strip's right end: a square of paper,
verdigris for a token, violet for a copy, oxblood for a commander, with the
glyph printed on it — see "The card surface". It was the frame's own paper
while there was a frame, and an **identity slip** under the printed
name before that: the Mana font's `ms-token` (a
squirrel), `ms-ability-copy` (two cards) and `ms-commander` on those papers,
sampled out of the same atlas the keyword marks come from. Before the slips it
was two **fixed rows** in a column in the right margin, and before those a
filled disc in the card's **top-left corner**. All three homes were on the
print. The paper is what carried the distinction even then, and it is the
whole of it at table size now; `client-core/src/cardcrest.rs` holds the
papers and the glyphs. A fourth crest says a creature bears the Ring
(CR 701.54), the other way round: a gold circle the shader draws itself, no
glyph of a font, on the dark of the table's glass ([the Ring](questions.md#the-ring)).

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

Show the original at the foot of the preview. For example, hovering
a Spark Double copying Llanowar Elves shows the Elves with a copy mark
and the Spark Double below. Keep the extra picture in the preview
to leave the battlefield clear.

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
