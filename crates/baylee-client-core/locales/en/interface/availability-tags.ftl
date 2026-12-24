PlaceAvailable = Open
# Under the chair sheet's title, for a chair no model plays yet.
ChairAbout = Choose in peace: nothing starts until you press Seat.

# Under the chair sheet's title, for a chair a model already plays.
ChairAboutSeated = A change takes effect once you press Apply.

# The chair sheet with no adapter in the settings file yet.
ChairEmpty = No language model is set up on this computer yet. Add an API adapter here, or pair an agent over MCP (Pair an MCP agent).

# The chair sheet when the settings file cannot be used. `$reason` why.
# Arguments: reason
ChairFileRefused = The settings file for language models cannot be used: { $reason }

# The chair sheet's first row: what the model is played through.
ChairAdapter = Adapter

# The adapter select with no adapter to choose.
ChairAdapterNone = No adapter yet

# Why a select of the chair sheet is off while there is no adapter.
ChairAdapterFirst = Add an adapter first.

# Opens the list of ready-made adapters to add.
ChairAdd = Add

# Why Add is off: nothing is left to add.
ChairAddAll = Every adapter this build knows is already set up.

# An adapter to add that plays through an API. `$name` the provider.
# Arguments: name
ChairAddApi = { $name } · API, needs a key

# The chair sheet's second row: how the adapter gets in.
ChairAccess = Access

# An adapter that plays through a server on this computer.
ChairLocalReady = A server on this computer, no key needed.

# What a local server lists. `$url` its address, `$count` how many models.
# Arguments: url, count
ChairServerListed =
    { $count ->
        [one] { $url } lists { $count } model.
       *[other] { $url } lists { $count } models.
    }

# A local server that does not answer. `$url` its address.
# Arguments: url
ChairServerSilent = Nothing answers at { $url }. Start the server, then check again.

# A local server asked and not answered yet. `$url` its address.
# Arguments: url
ChairServerAsking = Asking { $url } for its models…

# Under a key found in the environment. `$host` where the adapter plays.
# Arguments: host
ChairApiAt = Plays through { $host }.

# A key is kept for the adapter. `$host` the host it goes to.
# Arguments: host
ChairKeyKept = A key for { $host } is kept in this computer's credential store.

# No key is kept for the adapter. `$host` the host.
# Arguments: host
ChairKeyMissing = No key for { $host } yet. One pasted here goes to this computer's credential store, never into a file.

# Keeps the chosen model and effort as the adapter's own, in the settings file.
ChairKeep = Keep as this adapter's default

# Why that is off: nothing differs.
ChairKeepNothing = Model and effort are this adapter's default already.

# The chair sheet's deck row.
ChairDeck = Deck

# A deck every install brings. `$name` its name.
# Arguments: name
ChairDeckBuiltIn = { $name } · built in

# Why Seat is off: no adapter.
ChairSeatNoAdapter = Add an adapter first: a program found on this computer, or an API with its key.

# Why Apply is off: nothing was changed.
ChairNothingChanged = Nothing changed.

# The host's Leave, asked (DESIGN-v5 §5). `$name` the table's name.
# Arguments: name
LeaveHostingQuestion = Leave “{ $name }”?

# Under it: what leaving does to the table.
LeaveHostingHint = You host this table: it passes to the player seated longest, or closes if nobody else is seated.

# The host removes a player from their waiting table.
# Arguments: name
RemovePlayerQuestion = Remove { $name } from the table?
RemovePlayerHint = The seat becomes free. The player is told and can sit down again.

# It could not be done: somebody else sits there by now, or nobody.
# Arguments: player
RemovePlayerGone = { $player } no longer has this seat.

# What the removed player reads.
# Arguments: table
RemovedFromTable = The host removed you from “{ $table }”. You are back in the lobby.
# Arguments: table, reason
TableClosedByAdmin = An administrator closed “{ $table }”. You are back in the lobby. Reason: { $reason }

# A deck's format: Commander.
FormatCommander = Commander

# A deck's format: anything without a commander.
FormatFreeform = Freeform

# A table's format: decks of every format welcome.
FormatMixed = Mixed

# A deck saved under a minute ago.
SavedJustNow = saved just now

# A deck saved minutes ago. `$count` minutes.
# Arguments: count
SavedMinutesAgo = saved { $count } min ago

# A deck saved hours ago. `$count` hours.
# Arguments: count
SavedHoursAgo = saved { $count } h ago

# A deck saved yesterday.
SavedYesterday = saved yesterday

# A deck saved days ago. `$count` days.
# Arguments: count
SavedDaysAgo = saved { $count } days ago

# Why a deck cannot be played on this gateway, or a card is marked in
# the builder: a block without an end. `$card` the card, `$reason` the
# operator's reason.
# Arguments: card, reason
CardBlocked = { $card } is blocked on this server: { $reason }

# The same, for a block that ends. `$card` the card, `$reason` the reason,
# `$until` when it ends (`2026-10-20 18:00 UTC`).
# Arguments: card, reason, until
CardBlockedUntil = { $card } is blocked on this server until { $until }: { $reason }

# A house deck: a copy to the shelf, staying here.
HouseAdd = Add

# A house deck: its cards, in a sheet.
HousePreview = Preview

# The artist's credit under a picture. `$artist` the artist.
# Arguments: artist
ArtCredit = Art · { $artist }

# The history sheet's title. `$deck` the deck.
# Arguments: deck
HistoryTitle = History · { $deck }

# A past version. `$version` the number.
# Arguments: version
HistoryRow = v{ $version }

# The current version. `$version` the number.
# Arguments: version
HistoryCurrentRow = v{ $version } · current

# Over the changes: what this version holds against the deck now.
HistoryAgainstCurrent = Against the current version

# Over the changes: this version is the deck as it is.
HistoryIsCurrent = This is the deck as it is now

# List every card of the version.
HistoryShowAll = Show all cards

# The history sheet's primary.
HistoryRestore = Restore version

# Why Restore is off: the version shown is the deck as it is.
HistoryRestoreCurrent = This is the current version

# The toast after a restore, with Undo.
HistoryRestored = Version restored

# The compare bar: the selected version against the one before it.
HistoryPrevious = Previous

# The compare bar: against the deck as it is now.
HistoryCurrent = Current

# The compare bar: against a second version picked from the list.
HistoryPick = Pick…

# Under the compare bar while the list waits for the pick.
HistoryPicking = Pick the other version in the list.

# The oldest version kept: its start is not known.
HistoryFirstSave = first save

# A version's day: today (its time follows).
HistoryToday = today

# A version's day: yesterday (its time follows).
HistoryYesterday = yesterday

# A version's change line: copies added and removed. `$added` `$removed`.
# Arguments: added, removed
HistoryDeltaCopies = +{ $added } −{ $removed }

# A version's change line: printings changed. `$count` how many.
# Arguments: count
HistoryDeltaPrinting = { $count }× printing

# A version's change line: finishes changed. `$count` how many.
# Arguments: count
HistoryDeltaFinish = { $count } foil

# A version's change line: languages changed. `$count` how many.
# Arguments: count
HistoryDeltaLanguage = { $count }× language

# A version's change line: notes changed. `$count` how many.
# Arguments: count
HistoryDeltaNote = { $count }× note

# A diff row's tag: only on the newer side.
HistoryTagAdded = added

# A diff row's tag: only on the older side.
HistoryTagRemoved = removed

# A diff row's tag: another count of the same printing.
HistoryTagCount = count

# A diff row's tag: another printing.
HistoryTagPrinting = printing

# A diff row's tag: another finish.
HistoryTagFinish = finish

# A diff row's tag: another language.
HistoryTagLanguage = language

# A diff row's tag: another note.
HistoryTagNote = note

# A diff row: the note changed. `$card` the card.
# Arguments: card
HistoryNoteChanged = { $card } · note changed

# The title's tag on a house deck's history.
HistoryHouseTag = House deck · read-only

# The history sheet's footer: the selected version in the export
# dialog.
HistoryExport = Export…

# The builder, offline, where History would be.
HistoryNeedsGateway = History needs the gateway

# The card window's primary through a row door (windows-b6 §A.3).
CardAddToDeck = Add to deck

# The card window's primary through a picture door on a deck row.
CardApplyPrinting = Apply printing

# The card window: set this card as the commander.
CardSetCommander = Set as commander

# The card window: this card is the commander.
CardIsCommander = Is commander

# The card window: turn a two-faced printing over.
CardFlip = Flip

# The card window: unlock the finishes this printing was not sold in.
CardAnyFinish = any finish

# The card window: the rules text shown is the compiled English Oracle.
CardEnglishText = English text

# The card window offline, or with no catalog: one printing only.
CardMorePrintings = More printings need the gateway

# The card window's printing section heading.
CardHeadPrinting = PRINTING

# The card window's count section heading.
CardHeadInDeck = IN THIS DECK

# The card window's main-deck stepper.
CardMain = Main

# The card window's sideboard stepper.
CardSide = Sideboard

# The card window's language chips' label.
CardLanguage = Language

# The card window's finish chips' label.
CardFinish = Finish

# The settings section: graphics.
SectionGraphics = Graphics & performance
SectionGraphicsShort = Graphics
# The settings section: sound.
SectionAudio = Audio

# The settings section: language, text, preview.
SectionDisplay = Display & Interface

# The settings section: keys.
SectionControls = Controls

# The settings section: automation.
SectionGameplay = Gameplay

# The settings section: the account.
SectionAccount = Account

# The settings section: the gateway.
SectionNetwork = Gateway & downloads

# The settings section: the language-model seat.
SectionLanguageModels = Language models

# The settings section: the updater.
SectionUpdates = Updates

# The settings section: what is kept and sent.
SectionPrivacy = Privacy & Data

# A row's storage tag: this device.
TagDevice = this device

# A row's storage tag: the account, on every device.
TagAccount = your account

# A row's storage tag: this machine's seat file.
TagMachine = this machine
