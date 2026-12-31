# Writing in the player’s language

[Documentation](../README.md) › [Client](../client.md)

**What this is.** Interface phrases, names and printed text. **Normative.** **For** translators and client developers.

**In short.** A player can change the language without changing card identity. Translate the sentence in context. Keep an identifier stable wherever it crosses the wire.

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
the single place that decides how. Four sentences want it — a zone dialog's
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

## Naming people and zones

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
- Store a refusal in its original form. For a client message use
  `Refusal::Said(Phrase)`. For words from another process use
  `Refusal::Verbatim(String)`. `LedgeRevision::error` keeps that value
  until drawing. [`Refusal::text`](../../crates/baylee-client-core/src/i18n/refusal.rs)
  asks [`server_message`](../../crates/baylee-client-core/src/i18n/server.rs)
  for a known translation. Keep unknown diagnostics intact so a new
  server can still explain a refusal to an older client.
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
tally, the zone dialog's rows, and the ability sheet's heading. It stays one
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
