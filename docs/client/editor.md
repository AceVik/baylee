# Editing or importing a deck

[Documentation](../README.md) › [Client](../client.md)

**What this is.** How card rows, previews and saved changes work. **Normative.** **For** players and editor developers.

**In short.** Open a card to move it. Review an import before taking it. A save is complete when the store confirms it.

**Hover shows the card, and it is not part of the tree.** A pointer resting on
a row — in the pool or in either deck list — draws that printing's art beside
it, at the size a card is actually read at, flipped to the other side of the
pointer when there is no room and clamped so a row near the bottom does not
push it off screen. It lives on its own entity behind its own epoch counter
(`Hovered` → `CardPreview`), spawned and despawned by a system of its own:
routing it through the retained tree would mean tearing down two hundred rows
to show one picture, on every pointer move. The row works out its own URL when
it is spawned rather than when it is hovered, because a row already knows which
printing it is showing and a hover that had to go looking would be doing it on
the pointer's schedule. A preview is `Pickable::IGNORE` — it must never eat the
click that would add the card underneath it.

**A card with no picture previews as its text face.** Where a row has
no printing to fetch, or the player reads text rather than art
(`prefer_text_view`, the setting the table reads too), the preview draws the
card's text face: the same `face::UiFace` the duel's overlay draws, with its
rules text (`Detail::Full`), in the printing's finish. The face is built when
the row is hovered, from the registry index the row carries (`HoverCard::index`
→ `face::of_pool`), not for each of the rows the list spawns. Its words are the
row's — the name, type line and rules text the gateway served in the player's
language — on the printed card's body out of the registry. A gateway with no
catalog serves no rules text, and the face then carries the English Oracle
(`generated_oracle::ORACLE`), never an empty box. The rules text steps down to
10 px as it does on the table and shows its scrollbar past that
(`face::show_scrollbars` runs in the lobby too), and it scrolls: a text
face's preview takes the pointer (a picture's does not, and stays out of its
way), the hover survives the pointer moving onto it, and a wheel over it
scrolls its text (`preview::scroll_the_preview`). It stands beside the
pointer and never over the row it previews, so it never eats the click that
adds the card. On the way to it the pointer crosses the rows above or below
its own, and those are passed over while the pointer is inside the triangle
between where it last was on its row and the preview's near edge
(`preview::travelling`, the way a menu lets a pointer cut across to its
submenu): heading for the preview it keeps the card, and the preview stays
where it stands; turning away, the row under the pointer takes over at once.
Straight down a list is never inside the triangle, so reading down the pool
is as quick as before. The back stays a picture, the printing's or the card
back.
The held modifier that turns a table card to its text is not read here. A
preview whose picture is still on its way waits for it, as before, rather than
drawing the text face in the meantime.

**The card sheet is where a card is moved, not just read.** A press on a
row (or Space on it) opens the card as a sheet over the builder: add it to the
main deck or to the sideboard, choose its printing, or set it as the
commander; ←→ walk the list it came from. A row's `⋯` holds the same for the
row — the other list, the printing, the card; on a deck row Move to the other
list, the printing, Remove all. Moving keeps the printing — the whole point of
having chosen one — and the sheet says what is where ("2 in the deck, 1 in the
sideboard") so the buttons are not the only way to find out. A card that cannot lead a deck is refused as
a commander rather than offered and then called illegal; naming one that is
not in the deck yet seats a copy, because a commander that is not in its own
deck is not a legal deck and the builder should not need to be told twice.

## Reading the cost

**Mana costs are symbols.** `crates/baylee-client-core/src/manapip.rs` turns a
`ManaCost` into a list of pips — renderer-free and tested as a table — and
`manaui.rs` draws them with the OFL-licensed Mana font
(`docs/legal/symbols.md` §2a, which is where the licence and the trademark are
kept apart — the font file is not a WotC asset, the symbol it draws is a WotC
mark used on sufferance, and the glyphs that policy names outright are not
used at all). The font gives a monochrome mark only, so the coloured
disc behind it is the client's, which is also what makes hybrids drawable: a
hybrid has no single glyph, so the pip is one disc with two glyphs clipped to
opposite halves. Generic costs run out of glyphs at 20 and fall back to digits
rather than drawing the wrong number.

**A loyalty cost is a badge, and the badge is the font's too**. `manapip::loyalty_glyph` is the fourth door those codepoints come
through — `E627` for a cost that adds, `E625` for one that takes, `E626` for
a zero. Use the flat glyph for zero so players can tell it from a gain.

Two measurements hold the replacement, and both are read off the shipped font
rather than chosen. The badge's number does not sit in the middle of its box —
a point at one end is ink that carries no digits — so
`manapip::loyalty_numeral_centre` is the ink centroid of each glyph, 0.567,
0.437 and 0.497 at 200 px, and the padding on the badge is the difference
between that and the centre a flex box would use. And the three glyphs are
1.000 em wide apiece but 0.705, 0.680 and 0.585 em **tall**, so
`LOYALTY_BOX` is the tallest of the three and the other two sit centred in it:
a card is happy to draw a zero shallower than a plus and a column of rows is
not, because a badge that changed height between rows would move the sentence
beside it.

The one thing the glyph does worse than the construction is a two-digit cost.
A `−12` is printed and a glyph is the width the font drew it at, so the badge
cannot widen the way the card's does — the digits give way instead
(`WIDE_NUMERAL`). That is the trade, and it is named here because it is the
half a reader would otherwise find by looking at Jace.

Leaving a deck with unsaved changes asks first — "Discard changes?", Keep
editing focused, the builder's one confirm — because a deck is half an hour
of work and the way out sits in the busiest corner of the screen. Esc never
leaves: it closes the innermost thing open, ends a renaming, clears the
search, and then does nothing (`editing::escape`); Back is `‹`, Alt+← or ⌘[.
While a deck is unsaved the builder keeps a recovery draft on the device
(`buildui::draft`, a second after the last edit and on leaving or closing).
Offline and local gateway sessions use `builder-drafts.json`. Each Central
account has a separate, authenticated encrypted recovery file. Signing back
in unlocks that account's edits. If another device has since changed the
saved deck, the builder opens the recovered edit as a new private copy.
Before the first cloud save, the client persists the server-issued deck ID
and its initial contents with the recovery draft. After a crash it can
confirm that same creation, including when the server saved it before the
client received its answer. A separate import or copy receives its own ID.
Saving or discarding resolves the draft.

**Every change saves itself, and only an answer says it did** (`lobby::decksave`,
`client_core::deckbuilder::saves`). An edit that has stood 0.4 s goes out, so a
word typed into the name is one save. A save carries the whole deck and the
transport runs each request on a thread of its own, so two out at once could
land in either order and leave the gateway the older list: one is out at a
time, and what is edited under it goes out behind it as one save. Save is the
same save without the wait, and it stands in the same line. Leaving sends what
is unsaved, behind whatever is out. Back leaves at once while that can be
done; a deck that may not save, or whose last save failed, asks "Discard
changes?" instead. The deck stays dirty until an answer says the gateway holds
what the builder holds now, so an edit made under a save is still unsaved when
that save lands. A failed save says why, marks the Save button, and waits for
the next edit or a press of Save rather than looping on a refusal; its draft
stays, and a deck that failed after it was left comes back with it. A `401`
ends the session as any request's does, the draft kept the same way. Offline
and on a Central account with no gateway the same saves go into the device's
store, in the call. A save belongs to the visit it was made in
(`DeckBuilder::visit`): its answer changes that visit's deck and no other, so
a deck opened under a late answer keeps its id, its favourites and its draft,
and what a new deck's first save learns (its id) reaches the saves behind it,
so leaving under a `POST` still makes one deck. Discard takes back what had
not gone out; a deck deleted under its `POST` is deleted when that lands.

## Laying out the deck

Use the two pictures in the header to switch between list and board. The
device remembers this choice for ordinary decks. Both views work on the same
open deck. The undo and redo arrows tell you which card or name would change.
They keep up to 64 edits during this visit, including edits already saved.

The board starts with the mana curve. The number in each heading counts
copies and the line below it shows their share of the deck. A commander
stands separately on the left. Lands come last. The five pictures beside
the search group the deck by mana value, type, colour or rarity, or lay it
out as a flat grid. Point at a card to lift it out of its column.
The sideboard opens under the main deck as one fanned row. The summary
compares coloured mana symbols in costs with lands that can supply each
colour. Press the legality mark for the deck check.

Fit uses spare width to continue long columns. Once a name would be too
short to press, scroll down for the rest. Drag the size control, pinch or
hold Ctrl and turn the wheel to change size. Press Fit or double-press the
size control to return.

* **Find in deck** takes the [pool search language](filter.md). Other
  cards dim in place. Press the hit count to step through matches, including
  the sideboard.
* **Add** opens the pool on the right, or below on a phone. Press a picture
  for one copy, or drag it to the main deck, sideboard or commander. The
  tray stays open. Drag a card from the deck to the other list to move it,
  or to the removal target to take one copy out.
* Press a card for its copy controls. Double-press opens its sheet.
  A right press, long press or the three dots opens its row menu.
  To edit several rows, turn on multiple selection and press the cards,
  or draw a rectangle from an empty space. The selection bar moves or
  removes all selected copies or sets their finish together. A refused
  change leaves the whole selection in place.

See the [keyboard map](../keyboard-map.md#editing-a-deck) for the shortcuts.

## The editor in the shell

The list view uses `crate::shellkit` with the pool on the left, three fifths, the deck on the
right; on Narrow (960 × 700) one pane and a bottom tab bar Pool · Deck n ·
Stats; on a phone the pool and a 260-px deck rail (commander, Main n ·
Sideboard n, the last three added, Stats as a sheet), and at 640 one pane with
a Pool / Deck switch in the header. Every list row is one line per cell, cut
rather than wrapped, at the kit's row pitch (`shell.row`, 72 at the default step, `M`) and
clipped, so a row's height is its pitch whatever its words are — two-line
names had overlapped at 960 × 700 when a fixed pitch met free content
(`buildui::virtual_rows`: every item's top known before layout, rows mounted a
viewport either side of the window, `/state.ui_rebuilds.placeholders` counting
any row found visible before it was there). A pool row says name, type line ·
P/T · its front face's first keyword (never rules text), pips, how many the
deck holds, one `+` (Shift: the other list) and `⋯`. Under the search, one
chip row: the colour identity's six discs, the type and mana value chips in
force, *Filters* (a rail of card type, mana value and what to show; a sheet
on a phone — rarity, set and format are the search's and the gear's, and the
rail offers none of them), the switch between all cards, those that play and those
that are missing, the order, Clear; `?` in the box opens what the
search understands, a press inserting the example. The deck side has its
commander slot, tabs Main · Sideboard · Stats, the list grouped by type, mana
value or colour with folding, rows with `− n +` and `⋯`; Stats is the curve
with one type lit, the colour pips' shares, the type counts, the land share
and Draw seven (a fresh shuffle, nothing leaves the deck). Each draw scrolls
the sample into view once its geometry is ready, even when it draws the same
cards again; subsequent manual scrolling is left alone. Pool-row `+`,
deck-row `−` / `+` and the adjacent `⋯` use the same square icon-button
helper, with identical face and hit-area dimensions at every text size and
input mode. The card window's quantity controls use the same helper.
A centred box holds the quantity between the two square faces. Cost rows
retain `manaui::spawn_cost`'s scaled spacing between complete symbols;
hybrid and Phyrexian symbols stay intact.

During the first pool read, `buildui::virtual_rows::pool_geometry` supplies
the row pitch and column count for both the placeholders and the live
cards. Deck templates load inside their final grid. These passive cells
share the shell's `states::animate_skeletons` highlight, capped at 24
updates per second and static under reduced motion.

The header holds
the one save state ("Unsaved · n changes", "Saved ✓ · n min ago", "Couldn't
save · Retry"). The tree is retained section by section (`buildui::retained`):
a key typed into the search patches the toolbar and the list, and nothing is
rebuilt whole. On the keyboard, `/` goes to search and ↓ goes to the
first row (the list under the box is the search's suggestion list; there is
no second one over it), ↑↓ Home End PageUp PageDown, Enter adds, ⇧Enter to the
other list, `+ −`, Space the card, ⇧F10 the row's menu, F2 renames (the name
selected); Save, Import, Export, `/` and Back are the shell keymap's, and Tab
walks the `BUILDER_ORDER` table (Enter or Space on a focused control presses
it). Both text boxes go through the same `softkeys.rs` path as the sign-in
form, so a phone raises a real keyboard.

Every list scrolls, and that took wiring: Bevy's `Overflow::scroll_y` only
clips, so `Scrollable` + `ScrollPosition` and a wheel-and-swipe handler
are what make sixty rows reachable — and a swipe that ends over a card is a
scroll, not a tap. Where each list was left is kept in `Scrolled`, a resource
deliberately outside `LobbyState`: the tree is rebuilt whenever *that* changes,
so adding a card would otherwise throw the list back to the top, and keeping
the offsets inside it would rebuild sixty rows on every notch of the wheel. A
new search does start at the top, because it is a different list.

### Importing a deck: read, review, take

The review and the editor use the same print thumbnail and large hover.
An explicit Scryfall ID takes precedence. For visible rows giving a set
without an ID, the client checks the picker's cache and then the active
gateway's printing catalogue, one registry index at a time. A unique match
in the requested language (English by default) and collector number, when
given, updates both pictures together, including an already open hover.
Missing or ambiguous matches leave the reference picture in place. Looking
at a row never changes the imported choices.

The import dialog (`buildui/transfer/import.rs`, every
decision in `client-core::deckbuilder::transfer` and `transfer::review`,
the rules in `docs/play/deck-format.md` §"Import into the builder") is one large
sheet with three faces. Before the report it stands as tall as the window
lets it (`surfaces::sheet_box_filled`, at most 940 units) and its list's
frame takes what everything else leaves, so there is one list to scroll and
no count, filter or search moves anything under the pointer. A filled
sheet's body scrolls by its content column's own height only (the column
clips its vertical overflow): a line that may shrink reports a height
nobody draws, and a body that ends exactly at its viewport would scroll by
it (`.claude/skills/bevy/SKILL.md`; the layout test is
`a_filled_sheet_gives_a_growing_child_the_rest_and_scrolls_by_nothing_undrawn`).

- **Nothing read yet.** The frame is an empty state: what a paste may be,
  the Paste button (`Ctrl/Cmd+V`), *Choose file…* (`filepick`: desktop and
  browser), the formats read, and on a desktop that a file may be dropped on
  the window (`FileDragAndDrop::DroppedFile`, read in `buildui::transfer::act`). A text that is no deck stands in the frame as
  it came, with what is wrong with it under it.
- **The review.** The read rows stand under the headings of their lists
  (commander, main deck, sideboard, maybeboard, each with its copies) as the
  builder's own rows (`buildui/rows/import.rs`): print, rarity, name with
  the printing the file chose, coverage, cost, `− n +`, the other list, the
  crown where the card may lead, `×`. A row carries its card as a
  `HoverCard`, so hovering opens the builder's preview; the review draws no
  card a second way. A name the pool does not know is a gold row with "Did
  you mean …?" where a spelling is near, and a magnifier that opens the
  search to answer it. Above the list: the deck's name, Paste (over the
  list), Clear, and Reset, which is off while nothing was changed; then
  three filter chips with their counts (all, unknown, not playable yet), the
  search box (the builder's query language over the pool: a found card is
  added with `+` or to the sideboard, a pill says how many the list already
  holds) and the mark that shows the text as it was pasted. With a deck in
  the builder a two-way switch chooses a new deck or adding the rows to
  that deck.
- **The report.** What was taken, a line each with its mark (done, warning,
  note); "Import another" and Close.

"Import n cards" takes what stands in the list and asks first, in a small
sheet over the dialog, when names would be left out or unsaved changes
replaced (`Esc` back to the list, `Enter` imports). A press beside the
sheet closes the dialog only while nothing in the list was changed; `Esc`
and the cross always do. Keys (`editing::transfer_keys`): with the caret in
one of the two boxes the builder's typing path has the keyboard (in the
search `Enter` takes the first card found, `⇧Enter` to the sideboard, `Esc`
goes back to the list; in the name both leave the box); elsewhere `Enter`
imports, `Ctrl/Cmd+V` pastes, and `Esc` puts the search away before it
closes the dialog. Both boxes raise a phone's keyboard like every other
field (`softkeys`).
