# Hub navigation.
# Arguments: count
PlayerCount = { $count } players

# Library and front-door interface.
LobbyGuide = Choose your deck, then join or open a table.

# Library and front-door interface.
# Arguments: count, tables
LobbyCounts =
    { $count } { $count ->
        [one] deck
       *[other] decks
    } · { $tables } { $tables ->
        [one] matching table
       *[other] matching tables
    }

# Opens the lobby with no account and no gateway.
PlayOffline = Play offline

# The status line while offline play is on.
PlayingOffline = Offline: your decks and a table of house AI

# The one-tap game against the house AI.
PlayTheHouse = Play the house

# Localized name for an unnamed house-controlled chair. Named AI seats
# retain their roster name so the HUD, prompts and stack agree.
SeatHouse = House AI

# Caption over the room password box.
RoomPassword = ROOM PASSWORD

# Clears the table list's active filter chips from its empty state.
PlayClearFilters = Clear filters

# Sits down at a table.
Join = Join

# Turns a chair over to the AI.
SeatToAi = → AI

# Turns it back into a chair for a person.
SeatToOpen = → open

# Seats a language model in an open chair (`docs/llm-seat.md`).
SeatToLlm = → language model

# What a language-model chair plays. `$model` the model's label and id, `$effort` the effort.
# Arguments: model, effort
RoomLlmPlays = Language model: { $model }, effort { $effort }

# The effort a model picks itself.
RoomLlmEffortOwn = the model's own

# Under a model that takes no named effort.
RoomLlmNoEfforts = This model takes no effort this build can name.

# Takes the language model out of the chair.
RoomLlmRemove = Remove the model

# Before the chair's bridge has said anything.
RoomLlmStarting = Its bridge takes the chair once the room lists it open.

# An open chair's entry for a model the gateway runs.
HostedEntry = Gateway agent

# The hosted-model sheet's title.
# Arguments: seat
HostedTitle = Gateway agent for chair { $seat }

# Over the hosted-model list.
HostedIntro = Choose an agent. The gateway sends this seat’s game data to the selected provider.

# While the list is asked for.
HostedAsking = Asking the gateway…

# No profile at all.
HostedNone = This gateway offers no hosted model now.

# Under an unavailable profile with a known return.
# Arguments: time
HostedBackAt = back from { $time }

# Under an unavailable profile with no known return.
HostedNotNow = not available now

# Under the chair while its bridge starts.
HostedStarting = Starting…

# Under the chair once its bridge said ready.
HostedReady = Ready

# Under a chair whose order failed.
# Arguments: reason
HostedFailed = The hosted model failed: { $reason }

# A failure without a reason.
HostedNoReason = no reason given

# Where the game's data goes.
# Arguments: vendor
HostedDataGoesTo = Game data goes to { $vendor }

# Takes a hosted chair back.
HostedTakeBack = Take back

# The in-game panel's title (a debug build only).
GameLlmTitle = Language-model chairs (debug: from the next decision)

# Hands a language-model chair to the house during the game.
GameLlmHouse = House AI

# A chair nobody is in. `$seat` is the seat number.
# Arguments: seat
SeatOpen = seat { $seat } · open

# A chair the AI plays. `$seat` is the seat, `$difficulty` the difficulty.
# Arguments: seat, difficulty
SeatAi = seat { $seat } · AI ({ $difficulty })

# Somebody else's chair. `$seat` is the seat, `$player` their name.
# Arguments: seat, player
SeatTaken = seat { $seat } · { $player }

# This player's own chair. `$seat` is the seat, `$player` their name.
# Arguments: seat, player
SeatYours = seat { $seat } · { $player } (you)

# How full a table is. `$count` seated of `$total` chairs.
# Arguments: count, total
Seated = { $count }/{ $total } seated

# How big a table that is already playing is. `$count` chairs.
# Arguments: count
SeatCount = { $count } seats

# The other button over a finished game, and the one on a rematch room
# in the list — the same press either way, from the two screens the two
# players are looking at.
PlayAgain = Play again

# The button that plays as a new guest (#269).
PlayAsGuest = Play as guest

# While the gateway makes the guest.
JoiningAsGuest = joining as a guest…

# Just in, as a guest.
PlayingAsGuest = playing as a guest

# Asking for a chair at the next table.
PlayingAgain = playing again…

# Somebody joined it.
OpponentSatDown = an opponent sat down

# The game we were in ended and the lobby is back.
GameEnded = the game ended

# Unapplied host edits.
RoomDraft = Unsaved settings · apply your changes before starting.

# Room configuration title.
RoomTitle = Your table

# Public name input.
RoomName = Room name

# Shared configuration heading.
RoomRules = Rules & starting position

# Host authority explanation.
RoomHostHelp = You arrange the table. Players choose their own decks and confirm they are ready.

# Offline room guidance: the local player controls every seat.
RoomOfflineHelp = Choose decks and AI strength. Adjust the starting rules if you like, then start the game.

# Visitor authority explanation.
RoomGuestHelp = The host arranges the table. Choose your deck below, then mark yourself ready.

# Seats heading.
RoomPlayers = Players & seats

# Global starting life.
RoomLife = Starting life

# Permanent input label.
RoomBoard = Find starting permanents

# Expandable starting-position editor; $count counts configured permanents.
# Arguments: count
RoomStartingCards = Starting cards · { $count }

# Draft submit.
RoomApply = Apply settings

# Optional password help.
RoomLockHelp = Leave blank to keep the current password. Changes take effect with Apply settings.

# Remove lock.
RoomUnlock = Remove password

# Preset picker heading.
RoomTemplate = Starting template

# Starting-position card editor.
RoomCardAppearance = Edition & finish

# Starting-position card editor.
RoomCardCounters = Starting counters

# Starting-position card editor.
RoomCounterKind = Counter type

# Starting-position card editor.
RoomCounterHint = +1/+1, -1/-1, loyalty, lore, time, charge, poison, energy, rad, lifelink, level, flying, shadow, indestructible, hone; any +X/+Y or -X/-Y pair; custom:ID

# Starting-position card editor.
RoomAddCounter = Add counter

# Starting-position card editor.
RoomRemoveCard = Remove card

# Starting-position card editor.
RoomNoCardMatches = No matching permanent.

# Accelerated original house-rule scenario.
RoomFast = Five-land start

# Planechase honesty.
RoomPlanechase = Planechase · unavailable: planar cards and planar die are not implemented yet.

# Host handover guarantee.
RoomSuccession = If the host leaves, the longest-standing player takes over.

# Deck selector heading.
RoomPickDeck = Choose a deck

# Shared default for per-seat life.
RoomDefault = Use default

# Empty deck notice in room.
RoomNoDeck = No deck selected

# Playable only
PlayableOnly = Playable only

# The game log panel's title (#262). Not a `Log…` phrase: those are the
# book's own sentences, which `gamelog` writes; these are the panel's.
GameLogTitle = Game log

# The game log panel before its first line has arrived.
GameLogEmpty = Nothing has happened yet

# The game log panel has been scrolled up, and lines arrived under it.
GameLogNewBelow = New lines below

# The same pill on a list scrolled well up with nothing new under it:
# pressing it goes back to the newest line.
GameLogLatest = Back to the latest

# A folded turn's heading in the game log says how many lines the turn
# holds (feedback of 24.10.2026); a press on it opens the turn.
# Arguments: count
GameLogTurnLines = { $count ->
        [one] { $count } line
       *[other] { $count } lines
    }

# Seat $seat
# Arguments: seat
SeatNumbered = Seat { $seat }

# A chair that plays for nobody but itself.
SeatSideNone = no team

# A chair's team, by number.
# Arguments: team
SeatSide = team { $team }

# The end screen's verdict for a game an admin ended (beta.8): nobody
# won or lost.
GameClosedVerdict = The game was ended

# The line under it: `$reason` the admin's reason.
# Arguments: reason
GameClosedReason = An admin ended it: { $reason }
# Formats a card can be legal in, as a filter row offers them. A format the
# gateway knows and this list does not is shown by its key.
PlayFormatAlchemy = Alchemy
PlayFormatBrawl = Brawl
PlayFormatCommander = Commander
PlayFormatCompetitiveBrawl = Competitive Brawl
PlayFormatDuel = Duel Commander
PlayFormatFuture = Future Standard
PlayFormatGladiator = Gladiator
PlayFormatHistoric = Historic
PlayFormatLegacy = Legacy
PlayFormatModern = Modern
PlayFormatOathbreaker = Oathbreaker
PlayFormatOldschool = Old School
PlayFormatPauper = Pauper
PlayFormatPauperCommander = Pauper Commander
PlayFormatPenny = Penny Dreadful
HostedBusy = All slots occupied
HostedLimit = Quota reached
HostedChecking = Checking connection
HostedOff = Disabled by the gateway
HostedAuth = Gateway sign-in required
HostedCheckFailed = Connection check failed
