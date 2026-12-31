# Keeping and comparing decks

[Documentation](../README.md) › [Lobby](../client-lobby.md)

**What this is.** Deck statistics, testing a hand, folders and history. **Normative.** **For** players and editor developers.

**In short.** Try a hand without editing the saved list. Open a previous version to compare it. Restoring it creates a new revision so the working deck can be recovered.

## What a deck can draw

The deck box on the [home table](home.md) opens Play. Pick a deck for
an online game in the [room](../client/room.md). In the collection you can
edit personal decks and copy house decks. The builder gives the working deck the
larger desktop pane, with the searchable card catalog beside it; narrow screens
use tabs. Quantity-weighted mana value, distinct cards, land share and opening
seven land probability complement the mana curve, colored pips and legality
feedback. Every one of these numbers excludes the sideboard and the commanders
in the command zone, and the page says so. The turn selector estimates the
probability of drawing at least as many lands as the chosen turn number. It
starts with seven cards and draws one per subsequent turn. The same
assumptions apply to saved variants. The estimate omits mulligans, extra
draws, ramp and play legality. Unresolved cards or too few cards for the
requested draw suppress the estimate. Source counts are estimates based on
printed production text.
Conditional sources and fetches can be missed.

The sample hand has a private copy of the shuffled library. A London mulligan
deals up to seven and increases the number to put on the bottom by one.
Select those cards in order, keep the hand and draw from the remaining
library. The histogram uses the same 1,000 seeds before mulligans, so a
change in the list can be compared on the same samples. Editing the library
invalidates the experiment. No action in this view edits a saved deck.

For a complete library of 10 to 250 cards the same button also runs a
four-turn goldfish on the play. Each trial keeps a seven with two to four
lands, reshuffles up to twice and keeps the third draw regardless. A London
mulligan puts excess lands above three on the bottom first, then the most
expensive spells. The three keep rates are the final hand sizes. Each turn
allows one land drop and payment of one spell's printed cost, favouring the
highest payable cost. The first draw is on turn two. Each simple land tap
can supply one mana. Hybrid pips can use either colour. A land that may
enter tapped waits a turn. Conditional mana, other sources, spell effects,
targets, extra costs and opponent actions are outside this model.

The colour warning counts checks of cards in hand on turns where the
number of available sources would suffice. An unplayed card can contribute
on several turns. Slow or unmodelled lands, missing named partners and
suggested card pairs open the card inspector. Named links and role matches
are inspection hints. They do not prove a combo or determine legality.

Saved decks also show results for up to 48 completed games in the current
session, grouped by deck ID across versions. Ambiguous deck names, gaps or
rewrites in the log, spectators, replays and Tower are excluded. Plays count
named spells cast and lands played by the owner, including folded repeats.
The average is the game turn in the log. The last hand counts copies held
when play ended, including returned cards. Duel records group opponents by
an estimate from visible, owned spell casts, capped at four per identity.
The estimate requires four distinct identities and at least twelve usable
spell observations under the shelf's evidence rules. Other duels appear
under the unknown label. See [retention](../privacy.md).

The replay list groups completed two-player games with a single identifiable
commander on either side by the pair of commanders. Only loaded results enter
these counts. Different builds of the same commander therefore share a record.

## Saving and submitting a revision

Personal collections follow a signed-in Central account across gateways.
The account worker reads and writes encrypted deck snapshots, checks the
revision the editor opened and preserves a newer remote save on a conflict.
The first save of a visit can archive the previous head. Later autosaves
replace the working version. House decks come from the selected host or the
bundled catalog when playing without a gateway. Local gateway accounts,
guests and offline players use their existing collection.

For a signed-in Central account, creating or joining a casual table and assigning a
deck to a chair resolve the revision shown in the shelf on the account worker.
An edit on another device during this read cannot change the submission. The client sends
the playable rows, commander names, deck name and format to the selected gateway.
A sleeve or playmat travels only to the gateway that owns it. Row notes, edit
messages, source links and library identities stay private. Gateway selection and
account session are checked again after the read. A gateway announces frozen deck
support with `submitted_decks` in `GET /auth/config`. A client selecting an account
deck at an older gateway can choose a compatible host.

Under **My decks → Import saved decks**, a Central user can copy the device's
saved decks or the selected gateway's private collection. The gateway source
requires an active session at that exact origin. Each Central worker job reads
one gateway page or publishes one deck. Cancel stops subsequent jobs. Repeating
an import reuses the per-source markers of already copied decks. The device
import keeps row notes, print choices, legacy commander names and original save
times. A damaged or unsupported source produces a visible failure and leaves
the original file untouched. Device-only cosmetics remain in the encrypted
collection and carry no online gateway authority.

House decks are read-only server publications. Copying one refreshes the account
deck list and opens its private copy. Only a persisted deck belonging to the
signed-in account offers history. Central history works before selecting a
gateway. The first list change in each editing visit saves the previous version.
Subsequent autosaves update the working copy. Opening a version leaves the
working deck alone. Diffs group additions, cuts and changed rows by zone and
show before and after pictures for changes of printing or finish. Restoring
creates another version and offers Undo. The editor asks before discarding
unsaved edits. Historical dates identify when a version was superseded.

On **My decks**, the star marks a favourite and the copy button creates a
separate deck. The folder button edits a private folder and up to eight tags.
Drag a deck by its row to file it while keeping its tags. Its cover follows
the pointer. Folders off the page appear at the page number or in place of
the bookmarks. A deck already in a folder can also go to Unfiled.
Search accepts folder names and tags, including an exact `#tag` query.
Collections combine a folder, a tag or a live condition with the current
filters. The winning collection requires at least three games and a win
rate above half. A variant stays with its parent deck. Saving the same list
again is a no-op, while a different list in the same format gets its own
number. The format sheet previews the added and removed copies.

Gallery and compact tiles sample the lead illustration for their accent
colours. The illustration itself stays intact. The same appearance picker
edits a Central deck's sleeve, playmat and private banner. A banner uses
owned cosmetic artwork with a movable focus and optional zoom. Its framing
never changes the underlying cosmetic or the images shown at a table.

## Keeping both panes usable

The editor keeps its catalog and deck panes independent. When
checking hit areas, use `lobby_controls` in the development client’s
`/state`. It gives action names and rectangles without field values.
In the editor,
search edits replace the catalog pane, quantity edits replace the deck pane, and
printing changes replace only the dialog. Identical lobby listings and account
transport bookkeeping do not invalidate the UI. Settled hover colors are not
written each frame. Small card images load only inside a scroller's visible clip,
with four new requests per frame and a bounded 256-image reuse cache.

## Editing a row

Catalog rows expose explicit main-deck and sideboard additions. Deck rows keep
quantity, printing and zone-transfer actions together. Drag a search result
to Main, Sideboard or Commander. The tabs and the open list light up in
place. The header offers any destination out of sight. Drag a deck row to
move one copy, or return it to the catalog to remove it. Dropping a
commander on Main removes the role and keeps the card. The counts change
on release. A printing edit preserves
all copies and notes in that row and records the exact image identity. If a gateway
has no catalog, the client can retrieve printing and finish metadata from Scryfall;
unavailable finishes are disabled. Deck name and search share the account fields'
text buffer, including selection, navigation and native clipboard shortcuts.

House decks are also available offline as copies of the bundled decks. Account
history is reachable from both the collection and the editor; offline/unsaved
editors explain why history is unavailable. Deleting a saved deck and emptying
both editor zones require a named confirmation dialog with Cancel/Escape.

Commander management has its own always-visible section: choose/replace,
remove a role without removing the card, and add a rules-compatible partner.
The gateway's pool exports partner compatibility computed by the existing deck
legality rules; older gateways safely default to no advertised partners.
Each commander is drawn as a deck row draws its card: the picture of
the printing the deck holds, at the row's full height, with the same hover
preview. A click on the picture opens the printing picker on the commander's
own row in the deck (`DeckBuilder::commander_row`), even while the sideboard
is on screen; a click on the rest of the line opens the card's window
(`InspectCommander`; the line is the `Tab` stop "leader"), and on a touch
screen the picture does too, since that window has the printings. This is the
only place the commander stands in: the list below it leaves out the copy
that leads (`docs/client/decks.md` §"The deck builder", "A commander stands
once"), so the line also wears what a deck row would, the check's word and the
cost. A commander moved out of the deck keeps its line with the pool's picture
and no picker.

Shared HUD buttons use the same
borders, bevels and interaction treatment as the table's draw/concede controls.
Statistics expand on demand. Card list row geometry stays mounted, while only
visible controls plus a small overscan are mounted; scrolling does not rebuild
the editor. Hover previews are larger, shadowed, and expire with their source row.
History opened from the collection compares against that deck's latest saved
snapshot, independently of any unrelated working draft.

The #195–#197 refinement adds compact quantity controls with separate main/side
counts, thumbnail-click printing selection, and a confirmed empty-deck action
inside the deck heading's overflow menu. Every row shows its type/subtypes and
larger mana symbols. Full-height thumbnails preserve the card aspect ratio.
Search offers six keyboard-selectable completions (arrows, Enter, Escape); choosing
a suggestion changes the query without adding a card. New action icons use the
existing Font Awesome asset. Muted primary buttons share one animated material
and respect reduced motion.

The entire catalog is scrollable, with native draggable scrollbar thumbs. Its
content is a single height placeholder with only visible rows plus overscan
mounted. Virtualization accounts for pending scroll offsets before layout;
returning rows receive cached image handles immediately, avoiding blank frames.
Changing language refreshes the pool while preserving the draft. Visible cards
can retrieve cached, rate-limited Scryfall translations when a gateway has no
localized catalog; responses are batched and stale-language replies discarded.
The existing type-name vocabulary supplies translated types/subtypes even when
an individual printing only supplies a translated name. Missing official card
translations retain the English name; saved card identities stay unchanged.

The printing picker now includes a five-image comparison strip, set-name filters,
language filters, left/right keyboard navigation, and a refresh action. Refresh
invalidates the selected card's metadata cache and requests current Scryfall
printings directly (including multilingual and variant editions), even when the
gateway catalog is stale. Existing metadata is retained on failure and an
unchanged selection survives successful refresh. Scryfall's default search had
omitted multilingual editions, explaining the sparse German choices.

An explicit **Enforce foil / etched** checkbox makes either cosmetic finish
available on any printing. The finish travels in the existing deck-row marker
and remains selected when the row is reopened. Animated artwork-aware materials
now render finished deck thumbnails as well as the picker and hover previews;
URL/finish material caching is bounded to 256 entries. Plain thumbnails retain
the inexpensive image path.

## Counting a saved deck

The personal deck overview displays copy counts supplied by both the gateway
and offline performer. Responses without these totals still say “rows”; the
house-library catalog retains that wording until its summary supplies totals.
