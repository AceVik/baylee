# Choosing cards for a deck

[Documentation](../README.md) › [Client](../client.md)

**What this is.** Which cards you can find and how the builder checks the list. **Normative.** **For** players and editor developers.

**In short.** Read the format and the active filters before searching. A card can be visible and still be barred from a particular table.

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

**The pool is every real card, and says which ones play.** It is `GET /pool`,
the card ledger without the nine ante cards, and not the 118k-printing catalog:
one row a card. Most of them a game takes; the rest are found, kept in a deck
and looked at like any other, and wear a red sign
([below](#cards-nobody-can-play-yet)). The whole
pool arrives once per session, asked with it, and is forgotten at sign-out
(`DeckBuilder::forget_pool`, #270), since `/pool` answers a session and the
next one may be at another gateway. Every
filter — text, colour identity, type, mana value, sort — runs locally, so
search answers at keystroke latency and never at the gateway's.

**A guest is marked wherever another player stands**,
because `Bob#1a2b` does not say so: under a room's chair, beside the host in the
table list, over a chip (`players::GuestBadge`) and after a name in the chat
(`GuestTag`, `GuestNamed`). Adding and whispering are not offered, and
`GuestNoContact` stands in their place, in a line's menu and among the recent
players. Never on the reader's own seat. The fact comes from the gateway
(`docs/protocol/accounts.md` §"Playing as a guest").

**A deck wears the rank it earned**. `DeckPlayStats::rank_tier` gives a tier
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

**A tile's picture and its credit are two things**. The credit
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

**A card blocked on the gateway is marked, never hidden** (`docs/protocol/orders.md` §"Blocked cards"). Beside the pool the lobby asks `GET
/cards/blocked` (`http::ask_aside`, never offline) into
`DeckBuilder::blocked`: a pool row says "blocked here", a deck row's name is
drawn in the danger ink, and the card sheet gives the operator's reason and
the end. A deck tile holding one wears a danger badge (`shelf::blocked_badge`,
from the row's `blocked`); Play's next-game card says the sentence and its
deck picker the badge; a room's deck choices show such a deck off with the
same sentence; the first-run mini tiles pass blocked house decks over. Nothing in the client refuses it: the gateway does,
and a local game is not affected.

## Cards nobody can play yet

About one real card in seven has no definition yet, or one that says less than
is printed. A player who imports a list should lose none of it, so these cards
are in the pool, in decks and in every picture of a deck
(`docs/play/deck-format.md` §"Cards nobody can play yet"); only a game refuses
them. What the client does with them:

- **The mark** is one thing everywhere (`baylee_client_kit::waiting`): a red edge,
  a red corner sign with an hourglass, and from 104 px of width on the words
  "Not playable yet". A card that stays out for good (dexterity, a subgame, an
  un-set, online only) says "Will not come" instead. Colour, shape and word all
  say it, so none of the three has to be seen. Every picture drawn from a
  `HoverCard` gets it from `HoverCard::waiting`, so a new list of cards needs
  nothing of its own; the large preview says why in a sentence.
- **Finding.** Playable cards stand first under every order. A switch over the
  pool shows all of them, only what plays, or only what is missing
  (`deckbuilder::Offer`), and a chip names whichever of the two narrows the list.
  A table that asks for a card's name is lent only cards the engine knows, and so
  are a room's starting cards.
- **The deck says it once**, at its foot: "3 cards cannot be played yet", with a
  press that lists only those and one that opens the replacement. The deck board
  and the phone's rail have one red button for both, and the deck's page in the
  book leads to the replacement beside "Edit". Counts, curve, colours and covers
  take such cards as any other.
- **Nothing takes the deck to a game.** `DeckSummary::ready` is asked wherever a
  deck is chosen, `shelf::not_ready` says why, and pressing Play all the same asks
  one question that names and shows the cards, with the way to the replacement in
  it. The gateway refuses it at every door whatever a client does (`409` with
  `unplayable`), and the client says that refusal in its own words.
- **Replacing** (`deckbuilder::replace`, `buildui/replace.rs`) puts the card on the
  left and what could stand in for it on the right: cards of the same type, cost
  and colours whose words are close, legal in the deck's format, each with the
  reason it is offered. Typing searches all cards that play. One press swaps every
  copy in every zone, the next missing card comes up, and undo takes the swap back.
- **By itself.** Whether a card plays is never stored. A deck that waited for a
  card plays as soon as the gateway knows it, and says so once.
- **An older gateway** has no `keeps_unplayable` in `GET /pool`. The client then
  names the cards that stop the save, because that gateway would refuse them.

## Finding a card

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

Two details are load-bearing. The line names the switch over the pool
(`Offer`) where it hides cards although `DeckBuilder::filtered` leaves it out, and
the two are right about different questions — `filtered` answers "is there anything
for Clear to clear", which a standing preference is not, while this answers "is
something hiding cards", where that switch is the largest of the four. And the model says *what*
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

**A search matches the client's language and English, and no other**, on every surface: the deck builder, the zone dialog, the name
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
`shared_flavor_names` (`docs/protocol/lobby.md` §"From an account to a seat",
on `/pool`). It is in no language, so every client's search reads both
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

## How the deck looks and checks out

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

**The deck says how it stands, after every edit** (`docs/play/banlists-and-formats.md`).
The foot of the deck side carries the overview `DeckBuilder::overview` builds: a mark
and a headline ("Legal for Commander", "Not legal for Commander: 3 problems", "Can't
say whether this is legal for Modern"), the count against what the format takes
(`57 of 100 cards`, `52 cards, at least 60`), and the first three problems, each a
press on its card; a row wears the fault in a word (`buildui::legality::badge`) and
the card window the sentence. A deck with a commander says both its numbers,
`99 + 1 of 100 cards` (below). A standing reads by its mark as well as its ink, and
one nobody could fully check never wears legal's: without the gateway's table the
foot says bans and restrictions could not be checked, and the deck is not called
legal. *Format and list* opens a sheet: the format's chips (from the table, or
offline the shapes this build knows; a deck of no format is checked for nothing),
the lists when signed in, and everything the check found. None of this greys the
save button: a deck is never refused for being illegal.

**A commander stands once.** It has its own place at the top of
the deck, and the list, its headings (`Creatures 31`) and every number beside them
hold the other cards only, so 99 and 1 add up to the hundred a player counts. A deck
is still *stored* as a hundred rows with the commander among them, and the save, the
import, the export, the check and the wire all read it so: `DeckBuilder::entries`,
`rows` and `counts` are the stored deck, `listed`, `listed_of`, `library_counts` and
`led` (`deckbuilder/leaders.rs`) are what the screen draws, and a stored deck outside
the builder is parted by `deckled::Parted` (the preview, the history, a variant).
A size is written by `deckled::Led`: `99 + 1`, or in words `99 + 1 commander`. A
**surplus copy of the commander stays in the list**, in its own row and in the number
(`100 + 1`), because it is a mistake the player has to see; taking it out never takes
the copy that leads. The Stats page counts the same cards as the list, says
`without commander` beside its first line, and still warns when a colour only the
commander asks for has no source. New code that shows a deck uses one of the two and
never prints `counts().main` or a snapshot's rows as they are.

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
