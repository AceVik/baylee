# Which words belong to an ability

[Documentation](../README.md) › [Client](../client.md)

**What this is.** How a card supplies a sentence for a choice or a stack entry. **Normative.** **For** players and developers.

**In short.** Read the ability that went on the stack. A copy, a granted ability or a card that turns over can make the current face the wrong place to look.

## Which ability is on the stack

Entries expand for effect text and keep short plays compact. The effect
uses the face that supplied the spell or ability, even when the tile borrows
its art from a different object. Instants and sorceries use the same
Scryfall language fallback and symbol layout as ability text. Long entries
keep their own scroll area. The stop controls can name a stack entry, and an
answer can be remembered there (`triggers.md` §"What the client remembers").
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
`SUSPEND_COUNTDOWN`, `SUSPEND_CAST`, `REBOUND`,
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

Suspend's two triggered abilities and rebound's are named the same way (rules
revision 10, CR 702.62a and 702.88a): one printed line holds both of suspend's,
and a card that was given the keyword prints none. The rows draw
`Phrase::SuspendCountdownStackAbility`, `SuspendCastStackAbility` and
`ReboundStackAbility`. A client from before them shows the card without a
sentence.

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
printing in that language yields it (below, and `docs/protocol/catalog.md`
§"Card text (GET /catalog/text)").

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

## Matching a sentence to an ability

**A mana ability is placed and is not counted.** Use the actual printing’s text for a mana ability, including its language.
Use `LineShape::Mana` on **both** sides for the reason Karakas gives: it prints two `{T}:` lines and
only one of them is the mana, so a half-applied exclusion let the bounce
ability fit both. What it changes is only which cell the table holds, never
the denominator — a mana ability does not use the stack (CR 605.1), and
`LineShape::stackable` is the one place that says so. Two lines with the same cost are separated by what they
*make* (`lines::mana_fits`, the same job `loyalty_head` does for a walker);
Yavimaya Coast's `{T}: Add {C}` and `{T}: Add {G} or {U}` are why. The one
tap printed nowhere keeps a composed label: the CR 305.6 shortcut, which a
Bayou's text does not mention. A granted ability is printed too, only not on
the land it is granted to, and it has its own paragraph below.

**The cost column is the sentence's own head**. A row draws its cost on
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

**A granted ability is its grantor's sentence**. The land under a
Chromatic Lantern prints nothing about the `{T}` it was given; the Lantern
prints it, in the sentence saying lands "have" it (CR 113.10). The view names
that sentence per grant (`PublicObject::grants`, view version 31,
docs/protocol/payments.md §"Who granted it (view version 31)"), and the row
draws the grantor's name over it (`abilities::grant_words`): *Chromatische
Laterne* over *Länder, die du kontrollierst, haben „{T}: Erzeuge ein Mana
beliebiger Farbe."*, through `cardtext::said` like every other sentence, so
it is the player's language where the grantor's text has arrived and the
compiled English before. Both lines and not just the sentence, because the
row is on the land and the sentence is about lands: without the name, nothing
on the row says which permanent to look at. The cost column stays empty. The
engine's cost is the granted ability's and the sentence's head is the
grantor's, so no head is cut and the sentence is drawn whole.
`AbilityOption::label` is the grantor face's English name (the fallback line,
the armed shelf, the redraw fingerprint). A grantor the view names with no
sentence (nothing on its card wrote the grant by value) is its name alone. A
grantor this seat may not see (gone to a hand or a library, face down) is an
entry with nothing in it, and the row is "Granted ability", as every grant
was before. A granted *mana* ability whose output the view states
(`PublicObject::granted_mana`) is mostly not a row at all:
`abilities::pour_out` turns it into pips, which draw a colour and no words,
so the Lantern's sentence is read on a land only where the view could not
reduce the grant to colours.

**A granted trigger on the stack is its grantor's sentence too**. Sheltered by Ghosts gives the creature it enchants "ward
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
trained AI sees those games byte for byte as recorded.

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

## Language and fallback

**The text is asked for by card, and the English Oracle is under all of it**
(#212). `crates/baylee-client-table/src/cardtext.rs` asks `GET
/catalog/text?lang=…&oracle_ids=…` of the gateway the lobby is signed in
to, with that session and to no other host (`cardtext::TextGateway`, set by
`lobby::systems::text_follows_the_session`; the route answers a session
only, #270), about the cards the seat's view names
(`PlayerView::cards`: the hand, each public object's card and the card whose
rules it has, each stack ability's card), each card once per language, one
request out at a time, at most 500 ids in it. The key is the card and not the
printing because text belongs to the card (`docs/protocol/catalog.md` §"Card
text (GET /catalog/text)"): the gateway picks one printing per card and
language (`baylee_cardtext::pick`), and a copy's abilities are printed on the
copied card, which the copy's own printing says nothing about.
`PlayerView::cards` walks the same objects `prints` does, so a seat asks
about no card it has not been shown: a face-down permanent names none, and
another seat's hand is a count. Under English nothing is asked at all,
because the compiled Oracle is the English. A gateway that does not answer,
or answers `400` because it predates `oracle_ids`, is not asked again until
the language or the game changes.

A face or a row never waits on that request. `CardTexts::face` falls to
`cardtext::english` (the registry's name and cost, `pool::type_line`,
`oracle::face`). `cardtext::sentence` draws **the player's language first,
from any printing, and English last**: the served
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
most complete local printing, which is why a name-only promo no longer
hides `Basisland — Wald`. The cache is one document per language, keyed by
card and written from the whole table; an entry written before the rekey names
a printing and no `oracle_id`, and is dropped when read. Panels redraw on
`CardTexts::generation`, which moves on every filing — a count of cards does
not, since a fresher entry replaces a cached one.

## Which face the host names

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
compiled Oracle), which is what the cast chooser draws for them.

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
