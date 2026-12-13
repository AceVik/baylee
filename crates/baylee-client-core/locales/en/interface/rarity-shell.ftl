RarityRare = Rare
RaritySpecial = Special
RarityMythic = Mythic
RarityBonus = Bonus

# A colour reading: the card has these and may have others.
FilterAtLeast = at least

# A colour reading: the card has these and no others.
FilterExactly = exactly

# A colour reading: the card has no colour outside these.
FilterAtMost = at most

# What a colon means on a mana cost.
FilterContains = contains

# Swaps the colour pips for a number of them.
FilterCount = Count

# More than one colour, whatever they are.
FilterMulticolor = multicoloured

# An even mana value.
FilterEven = even

# An odd one.
FilterOdd = odd

# A card this build can actually play.
FlagPlayable = playable

# A card that may lead a commander deck.
#
# Not `IsCommander`, which is the deck builder saying that *this* card
# is the one — it carries a tick for that reason and a filter label
# must not.
FlagCommander = commander

# A basic land.
FlagBasic = basic land

# A card with two faces.
FlagDfc = double-faced

# Sends the *empty* answer, which is the only way out a question whose
# minimum is zero has — there is no cancel action on the wire.
#
# It said `Cancel` / `Abbrechen` until somebody read it out loud. The
# word was a small lie and the code already knew it: the handler clears
# the selection and then **confirms**, so a player who believed they had
# backed out of the question had in fact answered it, and the game had
# moved on without them. Naming the answer instead of the gesture is the
# fix — a button on a question says what it sends.
BrowseNone = None

# How an ordering is answered.
BrowseOrderHint = tap a card, then the card it goes in front of or a pile's end

# An arrangement's pile that goes back on top of the library, its
# first card the new top card.
ArrangeLibraryTop = On top of the library

# An arrangement's pile of triggered abilities going on the stack, its first
# entry the one that resolves first.
ArrangeStack = Onto the stack

# An arrangement's pile that goes under the library, its last card the
# new bottom card.
ArrangeLibraryBottom = Under the library

# An arrangement's pile that goes into the graveyard.
ArrangeGraveyard = Into the graveyard

# An arrangement's pile that goes back on top of another player's library
# (Architects of Will aimed at them), its first card the new top card.
# `$player` is whose library it is.
# Arguments: player
ArrangeLibraryTopOf = On top of { $player }'s library

# An arrangement's pile that goes under another player's library, its last
# card the new bottom card. `$player` is whose library it is.
# Arguments: player
ArrangeLibraryBottomOf = Under { $player }'s library

# The cards of an arrangement not yet put in any pile.
ArrangeUnplaced = Not placed yet

# The end of a pile, while a card is held: a tap puts it there.
ArrangePutHere = Put it here

# A pile nothing has been put in yet, while no card is held.
ArrangeEmptyPile = Empty

# A zone belonging to a seat. `$zone` is the zone, `$player` the seat.
# Arguments: zone, player
BrowseZoneOf = { $zone } · { $player }

# A zone tab with how many cards are in it. `$label` is the zone's name,
# `$count` the count.
#
# Bracketed on purpose: the sheet's own typography greys what a sentence
# says in brackets, and a count is exactly that kind of aside — a fact
# the pile itself already shows, riding along beside the name rather
# than being part of it. It is also the one thing the deleted pile chips
# said that nothing else on the sheet did.
# Arguments: label, count
BrowseTabCount = { $label } ({ $count })

# Public designation, independent of a battle's controller.
# Arguments: player
BattleProtectedBy = Protected by { $player }

# Current defense, including zero while its defeat trigger is pending.
# Arguments: defense
BattleDefense = Defense { $defense }

# Asked once, at the start after a crash.
CrashAskTitle = Baylee closed unexpectedly last time.

# Under it.
CrashAskBody = May the client send crash reports to the gateway you play on? A crash report holds the error, where in the program it happened (the backtrace) and this client's version, and system details if you allow them in the report form. Nothing about your games or your account. You can change this in the report form at any time.

# The yes.
CrashAskSend = Send crash reports

# The no.
CrashAskNever = Don't send

# Navigation: the play/lobby screen.
ShellPlay = Lobby

# Navigation: the decks screen.
ShellDecks = Decks

# A settings row kept on this device (`ClientSettings`).
ShellThisDevice = This device

# A settings row kept with the account, on every device (`Preferences`).
ShellYourAccount = Your account

# An error line's action.
ShellRetry = Retry

# A toast's action after a deletion.
ShellUndo = Undo

# A toast's action that opens more.
ShellDetails = Details

# A deck tile's primary.
ShellUseForNextGame = Use for next game

# A deck tile's second action.
ShellEdit = Edit

# A house deck: copy it and make it the next game's deck.
ShellAddAndUse = Add and use

# The gold primary while the player holds a seat.
ShellReturnToGame = Return to game

# The gold primary while the player holds a chair at a waiting table.
ShellReturnToTable = Return to table

# Why a control is off while there is no gateway.
ShellNeedsGateway = Needs the gateway

# Why the starts are off while the player holds a seat. `$table` the table.
# Arguments: table
ShellSeatedAt = You are seated at { $table }

# An error line. `$gateway` the gateway's name.
# Arguments: gateway
ShellCouldNotReach = Couldn't reach { $gateway }

# Play's empty tables list.
ShellNoOneWaiting = No one is waiting

# Gateway context and table-discovery actions.
DiscoveryGateway = YOUR GATEWAY

# Localized table-discovery interface text.
DiscoveryOnline = Online

# Localized table-discovery interface text.
DiscoveryWaiting = Open tables

# Localized table-discovery interface text.
DiscoveryPlaying = In play

# Localized table-discovery interface text.
DiscoveryLive = Live updates connected

# Localized table-discovery interface text.
DiscoveryConnecting = Connecting live updates…

# Localized table-discovery interface text.
DiscoveryRefresh = Refresh tables

# Concise button label for refreshing tables (paired with a refresh icon).
DiscoveryRefreshShort = Refresh

# Localized table-discovery interface text.
DiscoveryDetails = Gateway details

# Localized table-discovery interface text.
DiscoveryChoose = Find your next table

# Localized table-discovery interface text.
DiscoveryHelp = Join a table, then choose your deck in the room. The host sets the format and pace.

# Localized table-discovery interface text.
DiscoveryLoading = Updating tables

# Localized table-discovery interface text.
# Arguments: count
DiscoveryResults =
    { $count ->
        [one] { $count } table shown
       *[other] { $count } tables shown
    }

# Localized table-discovery interface text.
DiscoveryProtected = Password protected

# Localized table-discovery interface text.
DiscoveryOpen = Open to join

# Waiting room with no unoccupied human chair.
DiscoveryFull = Table full

# A list read a moment ago.
ShellUpdatedJustNow = updated just now

# A table filter.
ShellOpenSeats = Open seats

# A table filter.
ShellNoPassword = No password

# The decks screen's first tab.
ShellMyDecks = My decks

# The decks screen's second tab.
ShellHouseDecks = House decks

# A deck was deleted; the toast offers Undo.
ShellDeckDeleted = Deck deleted

# The account popover.
ShellCopyHandle = Copy my handle
ShellDeckRecord = Deck record
ShellProfileGames = Games
ShellProfileStreak = Best streak
ShellProfileNoGames = No games recorded yet
ShellProfileActions = Click your handle for account actions

# The text-size row (Display & Interface).
ShellTextSize = Text size

# The text-size row's help.
ShellTextSizeHelp = Ctrl/Cmd + and − change it anywhere outside a game.

# The master volume row.
ShellMasterVolume = Master volume

# An account row.
ShellHoldStill = Hold the table still

# A drawer of expert fields.
ShellAdvanced = Advanced

# The dev gallery's title.
ShellGallery = Shell components

# A shell key: focus the screen's search.
ShellKeySearch = Search

# A shell key: the shortcuts overlay.
ShellKeyOverlay = Keyboard shortcuts

# A shell key: the overlay in go-to mode.
ShellKeyQuickSwitch = Go to…

# A shell key: read this screen's data again.
ShellKeyRefresh = Refresh

# A shell key: text one step larger.
ShellKeyTextLarger = Larger text

# A shell key: text one step smaller.
ShellKeyTextSmaller = Smaller text

# A shell key: text back to the default size.
ShellKeyTextReset = Default text size

# A shell key: start the game (the room's host).
ShellKeyStart = Start the game

# A shell key: save the deck.
ShellKeySave = Save deck

# A shell key: export the deck.
ShellKeyExport = Export

# The shortcuts overlay's search field, while empty.
ShellOverlaySearch = Search shortcuts

# The shortcuts overlay's way to Settings › Controls.
ShellOverlayEditKeys = Edit keys…

# Closes a sheet.
ShellClose = Close

# The shortcuts overlay, when nothing matches the search.
ShellOverlayNoMatch = No shortcut matches

# The seated strip at a waiting table. `$table` the table, `$count` chairs
# taken, `$total` chairs, `$ready` ready.
# Arguments: table, count, total, ready
ShellSeatedStrip = Seated at “{ $table }” · { $count } of { $total } seated · { $ready } ready

# The seated strip while the game is played. `$table` the table.
# Arguments: table
ShellPlayingStrip = Playing at “{ $table }”
