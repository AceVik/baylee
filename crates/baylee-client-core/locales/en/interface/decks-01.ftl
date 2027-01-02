DeckAppearance = Deck appearance
DeckAppearanceOffline = Sign in to Central to choose a sleeve and playmat.
DeckAppearancePrivate = Save a deck in your Central library to choose its appearance.
DeckAppearanceSleeve = Card sleeve
DeckAppearanceMat = Playmat
DeckAppearanceDefault = Standard design
DeckAppearanceNoItems = You have not collected a design for this slot yet.
DeckAppearanceApply = Apply to this deck
DeckAppearanceSaved = Saved for this deck
DeckAppearanceCurrent = Equipped on this deck
DeckAppearanceUnavailable = The selected design is unavailable.
DeckAppearanceRetry = Try again
DeckAppearanceChanged = The selection changed on another device. Reload the deck to continue.
DeckAppearanceFailed = Central could not load or save this selection.
DeckAppearancePrevious = Previous page
DeckAppearanceNext = Next page
DeckAppearanceNoDecks = Your private deck library is empty.
DeckAppearanceChooseDeck = Choose a deck

# Deck-construction choice for this physical copy.
SpiresCircles = Circle two colors for this copy

# A missing required deck choice.
SpiresNeedsCircles = Cryptic Spires needs two circled colors. Choose them in the printing picker.

# A circled pair outside the commanders' identity.
SpiresOutsideIdentity = Cryptic Spires’ circled colors exceed the commander’s color identity.

# Show or hide detailed deck statistics.
DeckStatistics = Statistics

DeckMigrateOpen = Import saved decks
DeckMigrateDevice = From this device
DeckMigrateGateway = From the selected gateway
DeckMigrateHelp = Copied to Central. The originals remain available.
# Arguments: scanned, imported
DeckMigrateProgress = Checked { $scanned } · Imported { $imported }
DeckMigrateFailed = Import paused. Check the source and connection, then retry. Saved decks stay in your collection.
DeckMigrateDone = Import complete

# Library and front-door interface.
DeckHistory = History

# Saved.
DeckSaved = deck saved

# Deleted.
DeckDeleted = deck deleted

# Saved
DeckIsSaved = Saved

# $position of $total
# Arguments: position, total
PrintingAt = { $position } of { $total }

# DECK NAME
DeckNameLabel = DECK NAME

# $lands lands · $creatures creatures · $spells other spells
# Arguments: lands, creatures, spells
DeckMakeup =
    { $lands } { $lands ->
        [one] land
       *[other] lands
    } · { $creatures } { $creatures ->
        [one] creature
       *[other] creatures
    } · { $spells } { $spells ->
        [one] other spell
       *[other] other spells
    }

# empty — tap a card on the left to add it
DeckEmptyHint = empty — tap a card on the left to add it

# The deck needs a name.
DeckNeedsName = The deck needs a name.

# That name is too long (64 characters at most).
DeckNameTooLong = That name is too long (64 characters at most).

# The deck is empty.
DeckIsEmpty = The deck is empty.

# $count cards — a constructed deck wants at least $min.
# Arguments: count, min
DeckTooSmall =
    { $count ->
        [one] { $count } card — a constructed deck wants at least { $min }.
       *[other] { $count } cards — a constructed deck wants at least { $min }.
    }

# A sideboard is usually at most $count cards.
# Arguments: count
SideboardTooBig = A sideboard is usually at most { $count } cards.

# The decks' sort: newest save first.
DecksSortSaved = last saved

# The decks' sort: by name.
DecksSortName = name

# The decks' sort: by format.
DecksSortFormat = format

# The decks' sort: by colour identity.
DecksSortColours = colours

# A tile's meta line. `$count` cards, `$sideboard` sideboard cards.
# Arguments: count, sideboard
DeckMeta = { $count } · SB { $sideboard }

# A tile's badge: the deck the next game is played with.
DecksNextGame = next game

# A tile's badge and the red line over a deck: how many of its cards cannot
# be played yet. $count copies.
# Arguments: count
DecksUnplayable =
    { $count ->
        [one] { $count } card cannot be played yet
       *[other] { $count } cards cannot be played yet
    }

# A tile's badge: the deck holds a card blocked on this gateway.
# `$card` the card's name.
# Arguments: card
DecksBlockedOne = { $card } blocked here

# A tile's badge: the deck holds several cards blocked on this
# gateway. `$count` the count.
# Arguments: count
DecksBlockedMany = { $count } cards blocked here

# The deck builder's mark on a card blocked on this gateway.
BuildBlocked = blocked here

# The shelf's search box, while empty.
DecksSearchHint = Search decks…

# The sort button. `$order` the sort.
# Arguments: order
DecksSortBy = Sort: { $order }

# The shelf, when the search matched nothing. `$query` the search.
# Arguments: query
DecksNoMatch = No deck matches “{ $query }”

# A tile's menu: a copy of the deck.
DecksDuplicate = Duplicate

# A tile's menu: the deck's saved versions.
DecksHistory = History…

# A tile's menu: star the deck.
DecksFavourite = Favourite

# A tile's menu: unstar it.
DecksUnfavourite = No longer a favourite

# The empty shelf.
DecksEmptyTitle = Your shelf is empty — start from a house deck, build one, or import a list.

# The New deck tile's line under a pointer, natively.
DecksNewTileHint = or import a list — Ctrl/Cmd+V or drop a file

# The New deck tile's line under a finger, or in a browser.
DecksNewTileTouch = or import a list ›

# The builder's title while the deck has no name yet.
BuildUntitled = New deck

# The header's save button.
BuildSave = Save

# Why Save is off: nothing has changed since the last save.
BuildNothingToSave = Nothing to save

# The save state: one edit not saved yet.
BuildUnsavedOne = Unsaved · 1 change

# The save state: `$count` edits not saved yet.
# Arguments: count
BuildUnsavedMany = Unsaved · { $count } changes

# The save state while the request is out.
BuildSaving = Saving…

# The save state a moment after a save.
BuildSavedNow = Saved · just now

# The save state `$count` minutes after a save.
# Arguments: count
BuildSavedAgo = Saved · { $count } min ago

# The save state of a deck opened and not changed.
BuildSaved = Saved

# The save state of a new deck nothing was done to yet.
BuildNotSaved = Not saved yet

# The save state after the gateway refused or did not answer.
BuildSaveFailed = Couldn't save

# The header menu: rename the deck.
BuildRename = Rename

# The header menu: empty the deck (it asks first).
BuildEmptyDeck = Empty the deck…

# The header menu: the settings screen.
BuildSettings = Builder settings

# Back with unsaved changes: the question.
BuildDiscardQuestion = Discard changes?

# Back with unsaved changes: what is at stake.
BuildDiscardBody = This deck has unsaved changes. A draft stays on this device until you save or discard it.

# Back with unsaved changes: stay.
BuildKeepEditing = Keep editing

# Back with unsaved changes: leave without saving.
BuildDiscard = Discard

# A kept draft came back when its deck was opened again.
BuildDraftRestored = Your unsaved draft is back

# The search box's syntax help, beside the box.
BuildSyntax = syntax

# The syntax help's title.
BuildSyntaxTitle = What the search understands

# Syntax help: `t:`.
BuildSyntaxType = type line contains

# Syntax help: `o:`.
BuildSyntaxText = rules text contains

# Syntax help: `c:`.
BuildSyntaxColour = at least these colours

# Syntax help: `id<=`.
BuildSyntaxIdentity = colour identity within

# Syntax help: `mv`.
BuildSyntaxMana = mana value

# Syntax help: `pow`.
BuildSyntaxPower = power (also tou, loy)

# Syntax help: `m:`.
BuildSyntaxCost = mana cost holds these symbols

# Syntax help: `is:commander`.
BuildSyntaxCommander = can lead a deck

# Syntax help: `is:partial`.
BuildSyntaxPartial = plays with a known gap

# Syntax help: a minus.
BuildSyntaxNot = not

# Syntax help: `!"…"`.
BuildSyntaxExact = exactly this name

# Syntax help: `or`.
BuildSyntaxOr = either

# Syntax help: `r:`.
BuildSyntaxRarity = a printing's rarity

# Syntax help: `s:`.
BuildSyntaxSet = printed in this set

# Syntax help: `f:`.
BuildSyntaxFormat = may be played in this format

# Syntax help: `banned:`.
BuildSyntaxBanned = banned in this format (also restricted:)

# The pool's filter disclosure. Chip budget 14.
BuildFilters = Filters
