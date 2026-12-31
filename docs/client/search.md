# Finding a card by name or printing

[Documentation](../README.md) › [Client](../client.md)

**What this is.** The search language and what each list knows. **Normative.** **For** players and search developers.

**In short.** Try a name, then narrow the results with fields. A printing must meet the conditions together. Searching a zone cannot reveal a hidden card.

## One search, three lists

The deck builder, the zone dialog and the name chooser search the same way,
on the same code (`client-core::cardsearch`): a box holding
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
deck builder's and the zone dialog's. It is **Scryfall's**, or the part of it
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

| Example and aliases | Meaning |
| --- | --- |
| `r:rare`  `rarity:`, `r:r` | a printing at this rarity; `r>=rare` compares in Scryfall's order: common, uncommon, rare, special, mythic, bonus |
| `s:m21`  `set:`, `e:`, `edition:` | a printing in this set, by its code in any case |
| `f:modern`  `format:`, `legal:`, `f:edh` | the format lets the card be played, a restricted card included, as on Scryfall |
| `banned:commander`  | the format bans the card |
| `restricted:vintage`  | the format allows one copy |

None of these is in a pool row or a view. They read the gateway's table
(`docs/protocol/catalog.md` §"Pool facts (GET /pool/facts)"), which the lobby
asks for beside the pool, once a session (`lobby::poolfacts`, off the
one-request chain as the blocks are), and a table reaches for by itself when
something there wants it, because a player may sit down without ever opening
the deck builder. A copy stays on this machine, one per gateway, as a named
document of the settings store; the next session names its version, and the
copy is used only when the gateway answers `304`. `DeckBuilder::pool_facts`
holds it, forgotten with the pool at sign-out, and `lobby::lend_the_pool`
lends it to the `Duel`. So all three lists answer the same keys, through
`Surface::with_pool_facts`.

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

### The ban lists' page

The page shows what `GET /bans` says (`docs/protocol/bans.md` §"The formats' lists and their changes (GET /bans)"): the paper formats as chips, a search, where the list is from and when
it was last read, the newest six changes of the format, and its cards on trial, banned,
banned as commanders and restricted, each with its reason and days where they are
known. `client_core::bans` turns the answer into words, `client_core::lobby::bans` holds
the answer and the format shown, `lobby::bans` in the client asks and draws.

- **Two ways in.** The deck check's list row opens it at the deck's format, a table's
  choice of list at the table's official list, else at the format the table plays. A
  format the answer lacks opens the first it has. The page stands in for the sheet it
  was opened from and gives it back when it closes.
- **A day is what the gateway knows of it.** "since" is a day the source names; "seen
  on" is the day a gateway first read the change; without either the card has none. A
  format without a change says since when it has been watched.
- **Every card shows itself** to a pointer over its row, like any card row in the lobby.
  A card is called what the loaded pool calls it, else by its English name, and the
  search finds either.
- **Keys.** The caret starts in the search. `Esc` clears it, then closes the page; `Tab`
  walks close, formats, search, the source's link and Close; the arrows walk the formats.
- **The source's link reads as the host it leads to**, because the gateway names the
  address. Only an `https` address is a link, and it opens on a press alone.
- **A question that fails** says so and offers to ask again; lists read earlier in the
  session stay. Offline there is no page to open: the deck check has no list row, and an
  offline table no choice of list.

The answer is asked for beside the pool's table and once more each time the page opens.
It also gives a deck row's mark its words: the format, what it says of the card, why,
since when and the source, to a pointer over the mark. A card on trial may be played and
wears a mark of its own, in gold.
