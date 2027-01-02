### The pages of the administration: what its sections, tables and orders say.

# The sections of the administration's page, in its list at the side.
ManageSectionGames = Finished games
ManageSectionCards = Cards
ManageSectionCardUse = Card use
ManageSectionStatistics = Statistics
ManageSectionBalance = Balance
ManageSectionHours = Play times
ManageSectionAi = AI opponents
ManageSectionNotices = Announcements
ManageSectionCentral = Baylee Central
ManageSectionLadder = Ladder
ManageSectionMatches = Ranked games
ManageSectionAiPlayers = AI players
ManageSectionReports = Reports
ManageSectionChallenges = Tasks & Tower
ManageSectionChat = Chat
ManageSectionAudit = Audit log
# What sections are about, over the list: the same six places for a server and for
# Baylee Central. The first is `ManageToday`.
ManageGroupPlay = Play
ManageGroupPeople = People
ManageGroupMachine = Server
ManageGroupNetwork = Network
ManageGroupHistory = History
ManageSectionServices = Services and updates
ManageSectionDatabase = Database and backups
ManageSectionLog = Log and errors
ManageSectionSettings = Limits and switches
ManageSectionSeasons = Seasons
# Days, seen from today, and the weekdays in short.
ManageToday = Today
ManageYesterday = Yesterday
# Arguments: count
ManageDaysAgo =
    { $count ->
        [one] { $count } day ago
       *[other] { $count } days ago
    }
ManageMonday = Mon
ManageTuesday = Tue
ManageWednesday = Wed
ManageThursday = Thu
ManageFriday = Fri
ManageSaturday = Sat
ManageSunday = Sun
# Why an answer is missing or an order was not carried out.
ManageNotNow = Not possible right now.
ManageMissing = This server does not offer that.
ManageUnfit = The answer could not be read.
ManagePasswordFirst = Sign in with your password again first.
ManageOrdersCapped = The operator of this server does not let that be done from here.
# How long something holds or stands.
ManageForOneHour = 1 hour
ManageForSixHours = 6 hours
ManageForOneDay = 1 day
ManageForSevenDays = 7 days
ManageForThirtyDays = 30 days
ManageForNinetyDays = 90 days
ManageUntilLifted = until lifted
# Arguments: moment
# Arguments: moment
ManageUntil = until { $moment }
ManageWeightNote = Note
ManageWeightWarning = Warning
ManageWeightMaintenance = Maintenance
ManageWeight = Weight
ManageHowLong = For how long
ManageStands = Stands for
ManageBegins = Begins
# Arguments: minutes
ManageInMinutes = in { $minutes } min
# What is typed into a question, and who reads it.
ManageBanReason = Reason, the player reads it
ManageBlockReason = Reason, players read it
ManageSayLine = One line for everyone at the table
ManageAnnounceText = What everyone reads
ManageNoteText = Note, players never see it
# The questions before an order, its button, and what is said once it is done.
ManageSay = Say something
# Arguments: table
ManageSayTitle = Say something to “{ $table }”?
ManageSayBody = Everyone at the table sees this line for two minutes.
# Arguments: table
ManageSaidDone = “{ $table }” has your line.
ManageRemove = Remove
# Arguments: player
ManageRemoveTitle = Remove { $player } from the table?
# Arguments: table
ManageRemoveBody = The chair at “{ $table }” is freed. They may sit down again.
# Arguments: player
ManageRemoved = { $player } is no longer at the table.
ManageBan = Ban
# Arguments: player
ManageBanTitle = Ban { $player }?
ManageBanBody = They are signed out at once and cannot sign in here while the ban holds. A game they are in goes on without them.
# Arguments: player
ManageBanned = { $player } is banned.
ManageLiftBan = Lift the ban
# Arguments: player
ManageLiftBanTitle = Lift the ban on { $player }?
ManageLiftBanBody = They can sign in again at once.
# Arguments: player
ManageBanLifted = { $player } may sign in again.
ManageBlock = Block
# Arguments: card
ManageBlockTitle = Block “{ $card }”?
ManageBlockBody = No new game takes a deck with this card. Running games go on.
# Arguments: card
ManageBlocked = “{ $card }” is blocked.
ManageLiftBlock = Lift the block
# Arguments: card
ManageLiftBlockTitle = Lift the block on “{ $card }”?
ManageLiftBlockBody = Decks with this card can be played again at once.
# Arguments: card
ManageBlockLifted = “{ $card }” can be played again.
ManageAnnounce = Announce
ManageAnnounceNew = New announcement
ManageAnnounceTitle = Tell everyone on this gateway?
ManageAnnounceBody = Everyone in the lobby and at a table sees it once. It is plain text.
ManageAnnounceMaintenance = Everyone sees a countdown until it begins. The gateway is not stopped by this.
ManageAnnounced = Everyone is being told.
ManageEndNotice = Take back
ManageEndNoticeTitle = Take this announcement back?
ManageEndNoticeBody = It disappears for everyone. Whoever has read it is told nothing.
ManageNoticeEnded = The announcement is gone.
ManageSwitchOn = Switch on
ManageSwitchOff = Switch off
# Arguments: player
ManageAiOnTitle = Switch { $player } on?
ManageAiOnBody = It gets matches again.
# Arguments: player
ManageAiOffTitle = Switch { $player } off?
ManageAiOffBody = It gets no more matches. Running ones are played to the end.
# Arguments: player
ManageAiIsOn = { $player } is switched on.
# Arguments: player
ManageAiIsOff = { $player } is switched off.
ManageAiSettingsTitle = Save the settings of all AI players?
ManageAiSettingsSaved = The settings are saved.
ManageStopAi = Stop all AI players
ManageStopAiTitle = Stop all AI players?
ManageStopAiBody = None gets another match until you change the settings again. Running matches are played to the end.
ManageAiStopped = No AI player gets another match.
ManageSet = Change
# Arguments: state
ManageReportStateTitle = Set this report to “{ $state }”?
ManageReportStateBody = The person who sent it can see the new state.
# Arguments: state
ManageReportStateSet = The report is now “{ $state }”.
ManageNoteAdd = Add a note
ManageNoteTitle = Add a note to this report?
ManageNoteBody = Only administrators read it.
ManageNoteAdded = The note is saved.
ManageApprove = Approve
# Arguments: gateway
ManageApproveTitle = Approve “{ $gateway }”?
ManageApproveBody = Every player sees it in the list of gateways and can sign in there.
# Arguments: gateway
ManageApproved = “{ $gateway }” is approved.
ManageDisable = Disable
# Arguments: gateway
ManageDisableTitle = Disable “{ $gateway }”?
ManageDisableBody = It leaves the list, and nobody can sign in there with a Baylee account.
# Arguments: gateway
ManageDisabled = “{ $gateway }” is disabled.
# The states of a report.
ManageReportNew = New
ManageReportTriaged = Read
ManageReportInProgress = In progress
ManageReportResolved = Solved
ManageReportWontFix = Not planned
ManageReportDuplicate = Duplicate
ManageNotRecorded = Not recorded
# The settings of the AI players.
ManageAiFillIn = AI players fill searches
ManageAiFillAfter = A search is filled after
ManageAiDrain = Time to finish before a restart
ManageAiSeats = Matches of all AI players at once
ManageAiReserve = Engine places kept for people
ManageAiCarousel = Matches between AI players at once
ManageAiCarouselDaily = Matches between AI players a day
ManageAiSettingsPart = Settings
ManageNothingChanged = Nothing is changed yet.
ManageDiscard = Discard
# Arguments: moment
ManageChangedAt = Last changed: { $moment }
# What every section shares.
# Arguments: count
ManageCopied =
    { $count ->
        [one] { $count } row copied.
       *[other] { $count } rows copied.
    }
# Arguments: count
ManagePeriod =
    { $count ->
        [one] { $count } day
       *[other] { $count } days
    }
# Arguments: count
ManageHours =
    { $count ->
        [one] { $count } hour
       *[other] { $count } hours
    }
ManageShare = Share
ManageChange = Change
ManageNothingYet = Nothing here yet.
# Arguments: count
ManageWaitingGames =
    { $count ->
        [one] { $count } game is still to be counted.
       *[other] { $count } games are still to be counted.
    }
ManageDay = Day
ManageWhen = When
ManageState = State
ManageKind = Kind
ManageReason = Reason
ManageHolds = Holds
ManageBy = By
ManageText = Text
ManageGames = Games
ManageGame = Game
ManageWinner = Winner
ManageOneGateway = Gateway
ManageBuild = Version
ManageThisPeriod = This period
ManagePeriodBefore = Period before
# Arguments: day
ManageCountedSince = Counted since { $day }.
ManageFindHere = Search this table…
ManageAnyDay = Any day
ManageAnyFormat = All formats
# Arguments: count
ManageInSevenDays = { $count } in 7 days
# Arguments: count
ManageADay = { $count } a day
# Arguments: span
ManageAgo = { $span } ago
# Arguments: value
# Arguments: value
ManageNineOfTen = 9 of 10: up to { $value }
# Arguments: value
ManageNineteenOfTwenty = 19 of 20: up to { $value }
# Arguments: count, share
ManageInGames = in { $count } games ({ $share })
# Arguments: count
ManageOfGames = Games counted: { $count }
# Arguments: share
ManageWonOf = { $share } won
# A share's change in points of a hundred: from 50 % to 53 % is +3.
# Arguments: points
ManagePoints = { $points } pts
# Overview.
ManageRunningGames = Games running
# Arguments: count
ManageOpenTables = Open tables: { $count }
ManageNewAccountsToday = New accounts today
# Arguments: count
ManageGuestsNow = Guests online: { $count }
ManageFailedRequests = Failed requests
# Arguments: recent, day
ManageErrorsIn = 5 min: { $recent } · 24 h: { $day }
ManageLastBackup = Last backup
# Administration: how many cards the gateway has verdicts on.
ManageCardTable = Card table
# The card table is empty and the gateway fills it by itself.
ManageCardTableFills = Empty: decks are not checked and no ranked games are hosted. The gateway is filling it.
# The card table is empty and `BAYLEE_CATALOG_UPDATES` is off.
ManageCardTableByHand = Empty: decks are not checked and no ranked games are hosted. Updates are off: fill it with baylee-catalog.
# Arguments: span
ManageCardTableTrouble = The last download failed. Next attempt in { $span }.
# The parts of a gateway, and what becomes of a newer version of it.
ManageParts = Parts of this gateway
ManagePart = Part
ManagePartFrom = Where it comes from, what to do
ManagePartAgent = Games (agent and engines)
ManagePartRanked = Ranked games
ManagePartCentral = Link to Baylee Central
ManagePartAddress = Public address
ManagePartDoor = Who comes in
ManagePartStarting = Starting
ManagePartRunning = Running
ManagePartMissing = Missing
ManagePartOff = Off
ManagePartYours = Yours
ManageUpdates = Updates
ManageUpdatesInstall = Install by itself
ManageUpdatesTell = Only tell me
ManageUpdatesOff = Do not look
ManageUpdatesTitle = Updates of this gateway
ManageUpdatesBody = A newer version is downloaded, checked against Baylee’s signature and installed. Running games go on.
ManageUpdatesLocked = Set on the server with BAYLEE_UPDATES.
ManageUpdatesOwnBuild = You built this gateway yourself: a newer version is named here, and you install it.
# Arguments: version
ManageUpdateOut = Version { $version } is out
# As `ManageUpdateOut`: a key of Baylee's signed it that the program the operator started does not know. A line of its own, not the tile's.
# Arguments: version
ManageUpdateNeedsProgram = Version { $version } needs a newer gateway program from you. Get it only from github.com/AceVik/baylee; the guide there says how to check it.
# As `ManageUpdateOut`: no known key signed what is published, or it is damaged or half uploaded.
# Arguments: version
ManageUpdateUnsigned = What is offered as version { $version } is not signed by Baylee, is damaged or is not all there yet. Nothing is installed, and there is nothing for you to do. Baylee’s programs come only from github.com/AceVik/baylee, and the gateway checks the signature of each.
# Arguments: version
ManageUpdateReady = Version { $version } waits for running games
# The same with the latest moment: it is installed then, whatever is played.
# Arguments: version, time
ManageUpdateReadyUntil = Version { $version } waits for running games, until { $time } at the latest
# Arguments: version
ManageUpdateAsks = Version { $version } waits for your yes
# Arguments: version
ManageUpdateAsksTitle = Install version { $version }?
ManageUpdateAsksBody = It changes the database for good: the version before it cannot use it any more. Make a backup first.
ManageUpdateAsksGo = Install
ManageUpdatesSaved = The choice for updates is saved.
# Arguments: version
ManageUpdateAgreed = Version { $version } will be installed.
ManageEnginesBusy = Engine places in use
ManageNoEngineHost = No engine host is connected.
# Arguments: count
ManageEngineHosts =
    { $count ->
        [one] on { $count } machine
       *[other] on { $count } machines
    }
ManageGamesADay = Games a day
ManagePlayersADay = Players a day
ManageWithoutRanked = Without ranked games
# Tables that are open now.
ManageTable = Table
ManagePlayed = Playing
ManageWaitsFor = Waiting for
ManageAway = Away
ManageSince = Duration
ManageSpectators = Spectators
# Arguments: count
ManageMoreTables =
    { $count ->
        [one] { $count } more table is not listed.
       *[other] { $count } more tables are not listed.
    }
# Arguments: count
ManageMorePlayers =
    { $count ->
        [one] { $count } more player is not listed.
       *[other] { $count } more players are not listed.
    }
ManageTableGone = This table is no longer open.
# Arguments: number
ManageSeat = Seat { $number }
ManageSeatNumber = Seat
ManageChairs = Seats
# Arguments: span
ManageAwayFor = away for { $span }
# Arguments: moment
ManageHouseFrom = the house AI plays from { $moment }
# Arguments: span
ManageThinksFor = thinking for { $span }
ManageFree = free
ManageLife = Life
ManageSayNot = A line can only be said to a table that is being played.
# Finished games.
ManageEndedAt = Ended
ManageEndHow = Outcome
ManageLength = Length
ManageTurns = Turns
ManageGivenUp = Given up
ManageAbandoned = Left alone
ManageEndClosed = Closed by an administrator
ManageCutOff = Broken off
ManageOtherEnd = Other
ManageFindFinished = Find a player by name…
ManageRankedNoNames = Baylee Central knows who plays a ranked duel, and names them only to its own administrators.
ManageRankedNamesOff = The operator of Baylee Central has not switched on the names in ranked duels.
ManageNoChat = Everything about games and players can be read here, except what people write to each other in the chat.
ManageNoDecksKept = The cards of this game are no longer on record.
ManageStillPlayed = That game is still being played. Its decks are shown once it is over.
ManageDecksSeated = You sit at a table or in a draft with somebody who plays these decks. They are shown once you no longer do.
ManageDeckElo = Deck Elo
# Players.
ManageHereNow = Here now
ManageIsBanned = Banned
ManageLastHere = Last here
ManageAccountSince = Account since
ManageBans = Bans
ManageNoBan = Never banned.
# Arguments: moment
ManageLifted = lifted { $moment }
# Arguments: moment, who
ManageLiftedBy = lifted { $moment } by { $who }
ManageYourself = This is you.
ManageLatestGames = Latest games
# Announcements.
ManageShownNow = Shown
ManageOver = Over
# Arguments: moment
ManageTakenBack = taken back { $moment }
# Arguments: moment, who
ManageTakenBackBy = taken back { $moment } by { $who }
ManageNoNotice = Nothing has been announced yet.
# Cards.
ManageCard = Card
ManageCardsFind = Search
ManageCardsBlocks = Blocks
ManageCardsSets = Sets
ManageFindCard = Find a card by name…
ManageFindCardHow = Type at least two letters of a card’s name.
ManageFindMore = Not all are listed. Type more of the name.
ManageFindBlock = Find a blocked card…
ManageFindSet = Find a set…
ManageIsBlocked = Blocked
ManageNoBlock = No card has been blocked yet.
ManageCoverage = Completeness
ManageCoverageImplemented = Complete
ManageCoverageGenerated = Generated
ManageCoveragePartial = In part
ManageCoverageUnimplemented = Not playable
ManageCoverageAbsent = Missing
ManagePlayable = Playable
ManageNotPlayable = Not playable
ManageCardsPlayable = Playable cards
ManageCardsAll = Cards
ManageMissingPart = What is missing
# How often cards are played.
ManageCoverageUse = Played cards by completeness
ManageCoverageHow = Press a row to list only its cards.
ManageCardsPlayed = Played
ManageCardsNever = Never played
ManageListPlayed = Most played
ManageListWon = Most wins
ManageListLost = Most losses
ManageListCast = Most cast
ManageListFaults = Conspicuous
ManageListNever = Never played
# Arguments: count
ManageShareFrom = A share is shown from { $count } games on.
# Arguments: day
ManageCastSince = Casts and uses are counted since { $day }.
ManageWinShare = Wins
ManageDecided = Decided
ManageCast = Cast
ManageUsed = Used
ManageCutOffGames = Broken off
ManageReported = Reported
# Statistics.
ManageMedianLength = Median length
ManageMedianTurns = Median turns
ManageNineOfTenLength = 9 of 10 up to
ManageNineOfTenTurns = Turns, 9 of 10
ManageWithoutResult = Without a result
ManageEnds = How games ended
ManageAgainst = Who people played against
ManageOpponent = Opponent
ManageAiHouse = House AI
ManageAiModel = Language model
ManageAiNet = Trained AI
ManageAlone = Nobody
ManageFormats = Formats
ManageColours = Deck colours
ManageColour = Colours
ManageCommanders = Commanders
# Arguments: count
ManageListedFrom = A commander is listed from { $count } decks on.
# Arguments: day
ManageKindsSince = The kinds of games are told apart since { $day }.
ManageLengths = Length of the games
ManageModes = Kinds of games
ManageModesHow = Shares of the games begun, as they went for the people in them.
ManageBegun = Begun
ManagePeopleWon = People won
ManagePeopleLost = People lost
# When people play.
ManageNewcomers = New players
ManageCameBack = Came back
ManageAwayTwoWeeks = Away for 2 weeks
ManageAwayMonth = Away for 30 days
ManageWeek = Games by weekday and hour
ManageWeekHow = When games began, in your time.
ManageHour = Hour
ManageWeekday = Weekday
ManageWeekdays = Games by weekday
# Arguments: day
ManageBackSince = Who came back is counted since { $day }.
# Arguments: count
ManageAwayUnknown = Accounts whose last visit is not known: { $count }
# How well games run.
ManageLost = Connections lost
ManageBackInTime = Back in time
ManageStoodIn = House AI took over
ManageGamesLost = Games lost by it
ManageClocks = Time ran out
ManageAnswersByHour = Answer time by hour
# Arguments: day
ManageAnswersSince = Answer times are kept since { $day }.
ManageMiddle = Median
ManageSlowTwentieth = 19 of 20 up to
# Who wins.
ManageAllGames = All games
ManagePeopleOnly = People only
ManageTooFew = Too few games for a share.
ManageBegan = Wins of who began
ManageBeganByFormat = Wins of who began, by format
# Arguments: day
ManageBeganSince = Who began is recorded since { $day }.
ManageDeckSizes = Wins by deck size
ManageCardsInDeck = Cards in the deck
ManageHalfOver = Half are over by turn
ManageTurnsEnded = On which turn games ended
# Arguments: turn
ManageTurnNumber = Turn { $turn }
# AIs in games with and without people.
ManageAis = The AIs
ManageAgainstPeople = Games with people
ManageAmongAis = Games among AIs
ManageAnswers = Decisions
ManageStoodInAnswers = Decided by the stand-in
ManageStoodInShare = Stand-in
ManageWinsPeople = Wins against people
ManageWinsAis = Wins against AIs
ManageAiNames = A language model’s name is what it calls itself.
# The server.
# Arguments: rate
ManageReceived = { $rate } received
ManageCallsPassedOn = Calls passed on
# Arguments: most, bytes
ManageCallsPassedOnNote = At most { $most }. Since the start: { $bytes }
ManageCarried = Connections and games
ManageSlowest = Slowest
ManageEngines = Running engines
ManageNoEngine = No engine is running.
ManageCurrentBuild = current
ManageOlderBuild = older, runs out
ManageThisMachine = This server
ManageWeekAgo = A week ago
# Arguments: value
ManageNoticeFrom = Notice from { $value }
ManagePeopleAndGames = People and games
ManageNetOut = Sent
ManageNetIn = Received
# Arguments: day
ManageMeasuredSince = Measured since { $day }, kept for 90 days.
# Arguments: load
ManageLoad = Load { $load }
# Arguments: degrees
ManageDegrees = { $degrees } °C
# Arguments: size
ManageCached = files { $size }
ManageSwap = Swap
ManageContainer = Memory of this container
ManageContainerCores = Cores of this container
# Arguments: places
ManageDiskOf = Disk: { $places }
ManagePlaceSystem = System
ManagePlaceState = State
ManagePlacePackages = Versions
ManagePlacePictures = Uploaded pictures
ManagePlaceArt = Card images
ManagePlace = Place
ManageSize = Size
ManageFiles = Files
ManageFillsDisk = What fills the disks
# Arguments: moment
ManageCountedAt = Counted: { $moment }
# Arguments: amount
ManageAtLeast = at least { $amount }
ManageCertificate = Certificate
ManageCertificateGood = Valid
ManageCertificateOver = It has expired: nobody can connect.
ManageCertificateName = It is for another address: nobody can connect.
ManageCertificateRefused = Clients do not trust it.
ManageCertificateNobody = Nobody answered at the public address.
ManageCertificateNone = No https address is set (BAYLEE_PUBLIC_URL).
ManageCertificateSoon = Not looked at yet
ManageMachineRestart = Restart of the machine
ManageRestartDue = Due, for updates of the system
ManageRestartNotDue = Not needed
ManageMachineUptime = The machine has run for
ManageSystem = Operating system
ManageTemperature = Temperature
ManageNoSensor = This machine has no sensor.
# Arguments: time
ManagePoolWait = Wait for a free connection: { $time }
# Arguments: open, busy
ManagePool = Of this gateway: { $open }, in use: { $busy }
ManageStatementsNow = Queries running
# Arguments: count
ManageLeftOpen = Left open and idle: { $count }
# Arguments: span
ManageOldest = The longest so far: { $span }
ManageBackupUntold = As far as this gateway knows, nobody makes backups here. Let pg_dump run every day, have it write a file when it is done, and name that file in BAYLEE_BACKUP_STAMP.
ManageBackupEnd = Result
ManageBackupGood = Complete
ManageBackupFailed = Failed
ManageBackupLastGood = Last complete one
ManageBackupTook = Took
ManageBackupTested = Last test restore
ManageLargest = Largest tables
# Arguments: count
ManageStoredInAll = Tables in all: { $count }
ManageStored = Table
ManageStoredMany = Tables
ManageStoredRows = Rows
ManageDeadRows = Dead rows
ManageCleared = Cleaned up
ManageAnalysed = Analysed
ManageStatements = What the gateway asks the database
# Arguments: moment
ManageStatementsHow = By what is done and in which tables. Timed since { $moment }.
ManageAllWell = All is well.
# Arguments: count
ManageWantYou =
    { $count ->
        [one] { $count } thing needs your attention.
       *[other] { $count } things need your attention.
    }
# Arguments: moment
ManageSinceMoment = since { $moment }
# Arguments: moment
ManageSinceHere = Since you were last here ({ $moment })
# Arguments: moment
ManageSinceDay = Since { $moment }
# Arguments: version
ManageUpdatesExcept = except version { $version }
ManageCopySetting = Copy setting
ManageDatabaseSlowest = Slowest database answer
ManageNotKnownYet = Not known yet
ManageBackupAwaited = Not known yet. The server's helper says once a minute how its backups stand; if this stays, baylee-orders-state.timer is not running there.
ManageDoorShut = Players with a Baylee account cannot come in yet
ManageDoorNotAll = Not everybody with a Baylee account may come in
ManageNothingNew = Nothing has happened.
# Arguments: version
ManageStarted = Started again, version { $version }
# Arguments: version
ManageUpdatedTo = Updated to version { $version }
# Arguments: count
ManageOthersOrdered =
    { $count ->
        [one] { $count } order by another administrator
       *[other] { $count } orders by other administrators
    }
# Arguments: what
ManageNewError = New error: { $what }
# Arguments: count
ManageMostPeople = Most people here at once: { $count }
ManageRoomLeft = Room left
ManageToldOfNone = The gateway is told of none
ManageFaultRequest = Failed request
ManageSameHour = Compared with the same hour yesterday.
ManageAtHand = At hand
ManageCpuAndMemory = Processor and memory
# Arguments: part
ManageWantPart = Missing: { $part }
# Arguments: share, place
ManageWantDisk = A disk is { $share } full ({ $place })
# Arguments: share
ManageWantMemory = Memory is { $share } full
# Arguments: span
ManageWantBackup = The last good backup is { $span } old
ManageWantNoBackup = There is no good backup
# Arguments: span
ManageWantCertificate = The certificate ends in { $span }
ManageWantCertificateBad = Clients refuse the certificate: nobody can connect
ManageWantAddress = Nobody answers at the public address
ManageWantCentral = Baylee Central cannot be reached
ManageWantUpdate = The last update did not come off
# Arguments: version
ManageWantUpdateProgram = Version { $version } needs a newer gateway program from you
ManageWantUpdateAsks = An update waits for your yes
# Arguments: count
ManageWantErrors = Failed requests in the last hour, more than usual: { $count }
# Arguments: time
ManageWantAnswers = Games answer slowly: { $time }
# Arguments: size
ManageWantEngine = One game’s engine uses { $size } of memory
# Arguments: span
ManageWantCards = The card table is { $span } old
ManageWantOther = Something that this version does not know needs your attention
ManageWhatFailed = What went wrong
ManageWhatFailedHow = Added up by its kind and kept for 90 days. “…” stands for a value.
ManageNothingFailed = Nothing went wrong.
ManageFirstTime = First
ManageLastTime = Last
ManageOverTime = Over time
ManageErrorsWord = Errors
ManageErrorWord = Error
ManageWarningsWord = Warnings
ManageNoteWord = Note
ManageLogAll = Every line
ManageLogWarnings = Warnings and errors
ManageLogErrors = Only errors
ManageLogTitle = Log
# Arguments: moment
ManageLogWhole = Every line since { $moment }. Of what is older, warnings and errors are kept for 7 days.
ManageLogNobody = The log names no account and no address: “[…]” stands where one was.
ManageNoLine = No such line.
ManageFindLog = Search the log…
ManageShowLines = Show its lines
ManageDoes = Action
ManageDoesRead = Reads
ManageDoesAdd = Adds
ManageDoesChange = Changes
ManageDoesDelete = Deletes
ManageTimes = How often
ManageAltogether = In all
ManageStatementsFailed = Failed
# Baylee Central.
ManageNewAccounts = New accounts
ManagePending = Waiting for approval
ManageRankedGames = Ranked games
# Arguments: count
ManageAmongAisCount = among AI players: { $count }
ManageFilledShare = Filled by AI players
ManageActive = People signed in
ManageOnTheDay = On the day
ManageOnTheWeek = In the 7 days to it
ManageRetention = Who came back
ManageRetentionHow = Of the accounts made in a week, the share seen again in the weeks after.
# Arguments: week
ManageWeekNumber = Week { $week } after
ManageWeeksAfter = Weeks after
ManageHostedBy = Where ranked games ran
ManageCountries = Countries
ManageCountry = Country
ManageMonth = Month
ManageSignIns = Sign-ins
ManageRegistrations = Registrations
ManageFewerThanFive = fewer than 5
# The ladder.
ManageMatchesPlayed = Matches played
ManageWait = Median wait
ManageWentUp = Promotions
# Arguments: count
ManageWentDown = Relegations: { $count }
ManageMeanElo = Mean Elo, people
# Arguments: elo
ManageAiMean = AI players: { $elo }
ManagePointsGained = Points gained, people
# Arguments: points
ManagePointsHow = AI players: { $points }
ManageSpread = Elo of everyone
# Arguments: people, ais
ManageSpreadHow = Median: people { $people }, AI players { $ais }
ManageElo = Elo
ManageMeans = Mean Elo of who played
ManageMoves = Points gained by people
ManageMovesHow = Above zero the ladder rises.
ManageLeagues = Leagues
ManageLeague = League
ManageLadderHow = Only the current season is counted.
ManageArranged = Arranged
ManageTwoPeople = Two people
ManageFilledIn = Filled by an AI player
ManageCarousel = Two AI players
# Accounts of Baylee Central.
ManageFindAccount = Find a name…
ManageAccountPending = Not set up
ManageAccountEnrolled = Set up
ManageAccountUsed = In use
ManageAccountMoved = Moved over
ManageAccountRegistered = Registered
ManageLastSignIn = Last sign-in
ManageOrigin = Came by
ManageAccountsHow = Rights, resets and deletions are done on the website.
ManageAddress = Address
ManageIsApproved = Approved
ManageIsPending = Waiting
ManageIsDisabled = Disabled
ManageSeen = Seen
ManageOwner = Owner
# AI players of the ladder.
ManageIsOn = On
ManageIsOff = Off
ManageBestElo = Best Elo
ManageRunningNow = Running
ManageRunner = Program
ManageRunnerCurrent = Up to date
ManageRunnerBehind = Plays older settings
ManageRunnerNever = No settings reported
ManageDidReportTokenCreated = Report token created
ManageDidReportTokenRevoked = Report token revoked
ManageDidPictureKept = Profile picture kept
ManageDidPictureRemoved = Profile picture removed
ManageDidPictureBlocked = Picture uploads blocked
ManageDidPictureUnblocked = Picture uploads allowed again
ManageDidAiDeckAdded = AI deck added
ManageDidAiDeckChanged = AI deck changed
ManageDidAiDeckRemoved = AI deck removed
ManageDidAiPrompt = AI instructions changed
ManageDidAiDeckRules = AI deck rules changed
ManageDidAiLeague = AI league changed
ManageDidRunnerTokenCreated = AI runner token created
ManageDidRunnerTokenRevoked = AI runner token revoked
ManageDidAssistantSettings = Assistant settings changed
ManageOtherAction = Other action
ManageServerOrTool = By the server or a tool
SignOutAtTable = Sign out while at a table?
SignOutTableHint = You may lose your seat when you sign out.
ManageProblemMind = Plays with another AI than chosen
ManageProblemNotReady = Its AI is not ready
ManageProblemFacts = Does not know which cards are allowed
ManageProblemDeck = Has no valid deck
ManageProblemStopping = Is stopping
ManageProblemOther = Is not offering games
ManageAiLabel = Name in the lists
ManageAiProfile = Profile
ManageRatings = Ratings
ManageLosses = Losses
# Reports.
ManageFindReport = Search the reports…
ManageReceivedAt = Received
ManagePriority = Priority
ManagePriorityCritical = Critical
ManagePriorityHigh = High
ManagePriorityNormal = Normal
ManagePriorityLow = Low
ManageNotes = Notes
ManageReportBug = Bug
ManageReportImprovement = Wish
ManageReportFeedback = Feedback
ManageReportCrash = Crash
ManageReportOther = Other
ManageReportWords = What was written
ManageChangedLast = Last changed
ManageLabels = Labels
ManageIssue = Issue
ManageRecord = Record of the game
ManageNoteByYou = Your note
ManageNoteByOther = Note of another administrator
ManageNoteByProgram = Note of a program
# Daily and Weekly tasks, and the Tower.
ManageExpeditions = Expeditions
ManageConquered = Tower conquered
ManageFloorsCleared = Floors cleared in an expedition
ManageFloors = Floors
ManageFloor = Floor
# Arguments: count
ManageFloorsCount =
    { $count ->
        [one] { $count } floor
       *[other] { $count } floors
    }
ManageFloorDuels = Duels by floor
ManageTasks = Tasks
ManageWonShare = Won
ManageWonOnTurn = Won on turn
# The chat, in numbers only.
ManageMessagesSent = Messages sent
ManageMessagesRefused = Messages refused
ManageMessagesADay = Messages a day
ManageMessagesHead = Messages
ManageWhyRefused = Why messages were refused
ManageChatAccounts = Accounts with chat
# Arguments: count
ManageChatDevices = Devices: { $count }
ManageChatRejected = Not valid
ManageChatBusy = Too many at once
ManageChatConflict = Out of order
ManageChatUnavailable = Server not ready
ManageChatHow = Messages are encrypted. Only their number is known.
# What an administrator of Baylee Central does to an account, an AI player and a
# gateway.
ManageForOneYear = 1 year
ManageSignOutAll = Sign out everywhere
# Arguments: player
ManageSignOutTitle = Sign { $player } out everywhere?
ManageSignOutBody = Every session of this account ends, in the client and on the website. The password stays, so they can sign in again at once.
# Arguments: player
ManageSignedOut = { $player } is signed out everywhere.
ManageBar = Exclude from ranked
# Arguments: player
ManageBarTitle = Exclude { $player } from ranked matches?
ManageBarBody = A search that waits ends. A match that runs is played to the end and counts.
# Arguments: player
ManageBarred = { $player } is excluded from ranked matches.
ManageLiftBar = Allow ranked again
# Arguments: player
ManageLiftBarTitle = Allow { $player } ranked matches again?
ManageLiftBarBody = They can search for a match at once.
# Arguments: player
ManageBarLifted = { $player } can play ranked matches again.
ManageBarredState = Not in ranked
ManageBarredUntil = Excluded from ranked until
# Arguments: reason
ManageBarredWhy = The player reads: “{ $reason }”
ManageAiGames = Games a day
# Arguments: player
ManageAiGamesTitle = How many games a day may { $player } play?
# Arguments: now, most
ManageAiGamesBody = Now: { $now }. At most { $most }, and 0 for none.
# Arguments: player
ManageAiGamesDone = The games a day of { $player } are changed.
ManageStopHosting = End ranked
# Arguments: gateway
ManageStopHostingTitle = Take ranked matches away from “{ $gateway }”?
# Arguments: count
ManageStopHostingBody = New matches are played elsewhere. Matches there now: { $count }.
# Arguments: count
ManageStopHostingEnds = Without a second host, ended without a rating: { $count }. The others go on at their second host.
# Arguments: gateway
ManageStoppedHosting = “{ $gateway }” hosts no more ranked matches.
ManageRankedThere = Ranked
ManageNotThereYet = This Baylee Central cannot do it yet.
# The ladder's seasons and the calendar of the tasks.
# Arguments: day
ManageReadyUntil = ready until { $day }
ManageNoneReady = none for today
ManageLadderSeasons = Seasons of the ladder
ManageEndsAt = Ends
ManageTaskCalendar = Calendar of the tasks
ManageStandsPublished = Published
ManageStandsWithdrawn = Withdrawn
ManageStandsPrepared = Prepared
ManageSeasonsHow = The operator begins and ends a season. What a task is about is not shown here.
# The audit log.
ManageWho = Who
ManageDidWhat = Did what
ManageAbout = About
ManageDidAdminGranted = made an administrator
ManageDidAdminRemoved = removed as an administrator
ManageDidResetIssued = sign-in reset issued
ManageDidTagChanged = tag changed
ManageDidLocked = account locked
ManageDidErased = account erased
ManageDidAiCreated = AI player created
ManageDidAiChanged = AI player changed
ManageDidAiEnabled = AI player switched on
ManageDidAiDisabled = AI player switched off
ManageDidAiRemoved = AI player removed
ManageDidAiSettings = AI settings changed
ManageDidAiRating = AI player’s rating set
ManageDidApproved = gateway approved
ManageDidDisabled = gateway disabled
ManageDidRankedVerified = gateway cleared for ranked
ManageDidRankedRevoked = gateway no longer ranked
ManageDidTokenRevoked = gateway’s key withdrawn
ManageDidOrderSigned = gave the gateway an order
ManageDidSignedOut = signed out everywhere
ManageDidBarred = excluded from ranked
ManageDidBarLifted = allowed ranked again
ManageDidRegistrationOpened = registration opened
ManageDidRegistrationClosed = registration closed
ManageDidReportStatus = report’s state changed
ManageDidReportNote = note added to a report
# Limits, switches and what else is set at the gateway, and the questions before
# one is changed.
ManageLimits = Limits
ManageLimitTables = Tables at once
ManageLimitTablesAPlayer = Open rooms per player
ManageLimitAiSeats = AI players per host
ManageLimitGuests = Guests at once
ManageLimitReports = Bug reports per player and hour
ManageLimitReconnect = Wait for a lost player
ManageLimitRoomGrace = Keep a lost player’s chair in a room
ManageLimitRelayedCalls = Calls passed on at once
ManageValue = Value
ManageUsual = Usual
ManageNoBound = No limit
ManageTheOperator = The operator
ManageOperatorSetIt = The operator set this on the server. It is not changed from here.
# Arguments: name
ManageLimitTitle = Change “{ $name }”?
# Arguments: value, least, most, usual
ManageLimitBody = Now: { $value }. Allowed: { $least } to { $most }. Usual: { $usual }.
ManageLimitFrom = It holds from the next one on. Nobody who is here is sent away.
ManageNewValue = New value
ManageNewSeconds = New value, in seconds
# Arguments: name
ManageLimitChanged = “{ $name }” is changed.
ManageSwitches = Switches
ManageSwitchChat = Friends and chat
ManageSwitchCardTable = Renew the card table
ManageSwitchBanLists = Renew the Highlander list
ManageSwitchCallRelay = Pass on friends’ calls
ManageChatOffBody = Everyone loses the connection to friends and chat until it is switched on again. Nothing is deleted.
ManageReadingOffBody = The gateway keeps what it has and no longer looks for a newer one.
ManageCallRelayOffBody = Calls over this gateway break off or go on over another one. Whoever reaches a friend directly notices nothing.
ManageSwitchOnBody = It works again at once.
# Arguments: name
ManageTurnOnTitle = Switch “{ $name }” on?
# Arguments: name
ManageTurnOffTitle = Switch “{ $name }” off?
# Arguments: name
ManageTurnedOn = “{ $name }”: on.
# Arguments: name
ManageTurnedOff = “{ $name }”: off.
# The language models seat agents offer here.
ManageModels = Language models
ManageSeatAgent = Seat agent
ManageNoModels = No seat agent is connected.
ManageModelReady = Ready
ManageModelBusy = All its seats are taken
ManageModelProbing = Being tested
ManageModelExhausted = Quota used up
ManageModelLogin = Needs a sign-in
ManageModelFailing = Does not answer
ManageModelOffBody = Nobody can choose it as an opponent any more. Games it is playing are played to the end.
ManageModelOnBody = It can be chosen as an opponent again at once.
# Tidying up the gateway's database.
ManageUpkeep = Tidy the database
ManageUpkeepAnalyse = Look at the tables anew
ManageUpkeepVacuum = Free unused room
ManageUpkeepTallies = Count the statistics anew
ManageAnalyseBody = The database looks at what its tables hold, so that it finds things faster. Play goes on.
ManageVacuumBody = Room that deleted rows took is used again. The database is busier meanwhile. Play goes on.
ManageTalliesBody = Every finished game is counted anew from its record. Until that is done the statistics show too little.
# Arguments: span
ManageTookLast = Last time it took { $span }.
ManageStart = Start
# Arguments: name
ManageStartTitle = Start “{ $name }”?
# Arguments: name
ManageUpkeepStarted = “{ $name }” has started.
ManageTask = Task
ManageLastRun = Last run
ManageNotYetRun = Not yet
ManageRunFailed = Failed
ManageRunDone = Done
ManageOneAtATime = Another task is running.
ManageRecordsGone = Some games can no longer be counted from their record.
# How much the gateway's own log says, on the page of its limits and switches.
ManageLogDetail = Detail in the log
ManageLogPart = Part
ManageLogGateway = The whole gateway
ManageLogPlay = Rooms and games
ManageLogCentral = Baylee Central and ranked games
ManageLogModels = Seat agents and language models
ManageLogUsual = as usual
# Arguments: moment
ManageLogUntil = more, until { $moment }
ManageLogRaise = Log more
# Arguments: part
ManageLogAsk = Log more: { $part }
ManageLogBody = For the time you choose, the log on the gateway’s machine also says the small things of this part; the page “Log and errors” here stays as it is. It falls back by itself, and with a restart.
ManageLogOnlyOne = One part at a time: another that says more now falls back.
# Arguments: part
ManageLogRaised = { $part }: the log says more now.
# What only the operator sets, on the server.
ManageOperators = Set on the server only
ManageSetting = Setting
ManageIsSet = Set
ManageNotSet = Not set
# A maintenance: what is planned, and the questions before one begins and ends.
ManageMaintenancePlan = Plan maintenance
ManageMaintenanceTitle = Plan a maintenance?
ManageMaintenanceBody = Everyone sees a countdown. From then on no new game starts, until the time is over or you end it.
# Arguments: count
ManageMaintenanceKeeps = Games being played go on. Running now: { $count }.
# Arguments: count
ManageMaintenanceEnds = Games in rooms and against the AI are ended, and nobody wins or loses. Now: { $count }.
# Arguments: count
ManageMaintenanceStays = Ranked games, challenges, the Tower, drafts and the Adventure always go on. Now: { $count }.
ManageLasts = Lasts
ManageGamesThen = Running games
ManageGamesKept = Go on
ManageGamesEnd = Are ended
ManageAtOnce = At once
ManageMaintenancePlanned = The maintenance is planned.
ManageMaintenanceEnd = End the maintenance
ManageMaintenanceEndTitle = End the maintenance?
ManageMaintenanceEndBody = The announcement disappears, and new games can start at once.
ManageMaintenanceOver = The maintenance is over. New games can start.
ManageNonePlanned = None planned
# Arguments: from, to
ManageFromTo = { $from } to { $to }
ManageCanEnd = Games it can end
ManageCanEndNote = In rooms and against the AI
ManageAlwaysStay = Games that always go on
ManageAlwaysStayNote = Ranked, tasks, drafts, Adventure
# What players read of a maintenance, in the gateway's own words.
NoticeMaintenanceKeeps = From then on no new game starts. Games that are being played go on.
NoticeMaintenanceEnds = From then on no new game starts, and games in rooms and against the AI are ended. Ranked games, challenges, the Tower, drafts and the Adventure go on.
# What was ordered at the gateway, and how it ended.
ManageDoor = From
ManageDoorClient = Game client
ManageDoorConsole = Console
ManageResult = Result
ManageNotCarriedOut = Not carried out
ManageEndNotSaid = Not known
# Arguments: count
ManageOrdersKept = Kept for { $count } days. What was typed is not in it, and an account that is deleted leaves it.
ManageOrderedBan = account banned
ManageOrderedUnban = ban lifted
ManageOrderedDelete = account deleted
ManageOrderedBlock = card blocked
ManageOrderedUnblock = block on a card lifted
ManageOrderedAnnounce = announcement made
ManageOrderedEndNotice = announcement taken back
ManageOrderedSay = line said to a table
ManageOrderedRemove = player taken from a room
ManageOrderedClose = game or table ended
ManageOrderedMaintenance = maintenance planned
ManageOrderedMaintenanceEnd = maintenance ended
ManageOrderedLimit = limit changed
ManageOrderedSwitch = switch changed
ManageOrderedThreshold = warning level changed
ManageOrderedLog = log made more detailed
ManageOrderedUpkeep = database tidied
ManageOrderedModelOn = language model switched on
ManageOrderedModelOff = language model switched off
ManageOrderedModel = language model changed
ManageOrderedUpdateLook = looked for an update
ManageOrderedUpdateInstall = update installed
ManageOrderedUpdateAgree = update agreed to
ManageOrderedUpdateHold = update held back
ManageOrderedUpdateBack = went back a version
ManageOrderedRestart = part restarted
ManageOrderedBackup = backup started
ManageOrderedDoor = changed who comes in
ManageOrderedTerms = terms published
ManageOrderedLink = linked to Baylee Central
ManageOrderedUnlink = link to Baylee Central removed
# The parts every page is made of: a table, a chart and the frame.
ManageAsTable = As a table
ManageAsChart = As a chart
ManageLoadMore = Load more
# The page of the gateway's parts, its versions and its updates, and the
# questions before one is changed.
ManageUpdateLook = Look for updates
ManageUpdateLookTitle = Look for updates now?
ManageUpdateLookBody = The gateway asks GitHub right away. What happens to a newer version stays as it is set.
ManageUpdateLooking = The gateway is looking for a newer version.
# Arguments: version
ManageInstallVersion = Install { $version }
ManageInstallBody = It is downloaded, checked against Baylee’s signature and installed, whatever is set for updates.
# Arguments: version
ManageHoldVersion = Hold { $version } back
# Arguments: version
ManageHoldTitle = Hold version { $version } back?
ManageHoldBody = It is not installed until an administrator installs it or a newer version is out. The overview shows that it is held back.
ManageHold = Hold back
# Arguments: version
ManageHeldBack = Version { $version } is held back.
# Arguments: version
ManageStayWith = Stay with { $version }
# Arguments: version
ManageStayTitle = Stay with version { $version }?
# Arguments: version
ManageStayBody = The gateway no longer goes back to version { $version }.
ManageStay = Stay
# Arguments: version
ManageStays = The gateway stays with version { $version }.
# Arguments: version
ManageGoBackTo = Go back to { $version }
# Arguments: version
ManageGoBackTitle = Go back to version { $version }?
# Arguments: from, to
ManageGoBackBody = The gateway, its agent and its engines go from version { $from } back to { $to }, checked against Baylee’s signature again.
ManageGoBackKeeps = The database stays as it is: nothing that was played or changed is lost.
# Arguments: version
ManageGoBackPasses = Automatic updates then pass over version { $version } until an administrator installs it or a newer one is out. The overview says so as long as it lasts.
ManageGoBack = Go back
# Arguments: version
ManageGoesBack = The gateway goes back to version { $version } once no game holds it up.
ManageRestart = Restart
# Arguments: name
ManageRestartTitle = Restart “{ $name }”?
ManageRestartAgentBody = The agent, its engines and the gateway around them are stopped and started again.
ManageRestartGatewayBody = The gateway is stopped and started again. Everybody loses the connection for a moment and comes back by themselves.
# Arguments: name
ManageRestarting = “{ $name }” restarts once no game holds it up.
# Arguments: count
ManageWaitsADay = It waits for running games: { $count }. After 24 hours it waits no longer, and those still played end.
# Arguments: count
ManageWaitsAnHour = It waits for running games: { $count }. If they are still played after an hour, nothing is restarted.
ManageWaitsForNone = No running game holds it up right now.
ManageBackupStart = Start a backup
ManageBackupTitle = Start a backup now?
ManageBackupBody = The server makes its backup now and not only at its usual time. Playing goes on; the database may answer more slowly meanwhile.
ManageBackupBegun = The backup has started.
# Arguments: version
ManageWantUpdateHeld = Version { $version } is held back by an administrator
# Arguments: version, time
ManageBackWaits = The gateway goes back to version { $version } once no game holds it up, at the latest { $time }
# Arguments: name
ManageRestartWaits = “{ $name }” restarts once no game holds it up. If that takes more than an hour, nothing is restarted.
ManageNothingNewer = Nothing newer is out
ManageLastLook = Last looked
ManageNeverLooked = not yet
ManageVersionBefore = Version before
ManageCanGoBack = You can go back to it
ManageNoWayBack = Nothing to go back to
ManageUpdatesSet = Set updates
# Arguments: count
ManageRestartAgainst = { $count } of them rule a restart out
# Arguments: count
ManageRestartHeldUp = A restart waits for { $count }
# Arguments: count
ManageRestartEnds = A restart now would end running games: { $count }.
ManageNoUpdatesHere = Whoever runs this gateway installs its versions; that cannot be done from here.
ManageNoRestartsHere = Whoever runs this gateway starts its programs; nothing can be restarted from here.
ManageBackupRuns = A backup is being made
ManageBackupNever = This server has a service that makes backups, and no run of it is known yet.
# A systemd unit; the names stay as they are.
ManageBackupNoUnit = This server has no service that makes backups. Set one up as baylee-backup.service, or name yours with BAYLEE_ORDERS_BACKUP_UNIT in /etc/baylee/orders.env.
ManageNoBackupsHere = This server has nobody who takes the order for a backup.
ManageUpdatesAreOff = Updates are switched off.
# Arguments: order, time
ManageHandsRefused = Not carried out ({ $time }): “{ $order }”.
ManageRefusedUnknown = Nobody here can do that.
ManageRefusedBusy = Something else is under way that rules this out.
ManageRefusedOperator = Whoever runs the server decides that.
ManageRefusedBuilt = This gateway is not a release’s own program.
ManageRefusedBarred = That version cannot read the database any more.
ManageRefusedFailed = That version did not run here.
ManageRefusedWithdrawn = That version is no longer published.
ManageRefusedGone = That version’s package is no longer on the server.
ManageRefusedUnreachable = GitHub could not be asked about that version. Try again later.
ManageRefusedGames = It would have ended running games.
ManageRefusedOften = That was ordered too often within an hour.
ManageRefusedDisk = It could not be written to the disk.
ManageRefusedSilent = Nobody answered on the server.
# Arguments: time
ManageUpdated = As of { $time }
ManageThisGateway = This gateway
# What players read of it: the countdown to a maintenance, and who speaks
# Arguments: time
MaintenanceIn = Maintenance in { $time }
MaintenanceNow = Maintenance now
SaidToEverybody = From the gateway
SaidToTheTable = To your table

ManageCodeFind = Find in text…
ManageCodeWrap = Wrap lines
ManageCodeStraight = Don’t wrap
ManageCodeAll = Copy all
ManageCodeLine = Copy line
ManageCodeFold = Fold
ManageCodeExpand = Expand
ManageCodeCut = Only the beginning is shown. Limit of 1 MiB, 20,000 lines or 4,000 characters per line.
ManageCodeBefore = Before
ManageCodeAfter = After
ManageCodePrompt = AI instructions

ManageReportAuthor = Report author’s words
ManageProseCut = Only part of this text is shown.
ManageVisitTitle = Open this address in your browser?
ManageVisitGo = Open link

ManagePictureReading = Loading picture…
ManagePictureFailed = This picture couldn’t be displayed.
ManagePictureOpen = View full picture
ManageZoomIn = Zoom in
ManageZoomOut = Zoom out
