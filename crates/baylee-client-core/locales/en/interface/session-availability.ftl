# How long a running table has gone. `$count` hours, `$minutes` minutes.
# Arguments: count, minutes
RunningHours = { $count } h { $minutes } min

# A clock's span in seconds. `$count` seconds.
# Arguments: count
ClockSeconds = { $count } s

# The `classic` clock's name: three minutes, the default.
ClockClassic = classic

# The `casual` clock's name.
ClockCasual = casual

# The `standard` clock's name.
ClockStandard = standard

# The `blitz` clock's name.
ClockBlitz = blitz

# The `untimed` clock's name.
ClockUntimed = untimed

# The `bullet` clock's name: fifteen seconds.
ClockBullet = bullet

# The `rapid` clock's name: forty-five seconds.
ClockRapid = rapid

# The `quick` clock's name: one minute.
ClockQuick = quick

# The `brisk` clock's name: ninety seconds.
ClockBrisk = brisk

# The `relaxed` clock's name: five minutes.
ClockRelaxed = relaxed

# The `leisurely` clock's name: fifteen minutes.
ClockLeisurely = leisurely

# The `patient` clock's name: twenty minutes.
ClockPatient = patient

# The `unhurried` clock's name: half an hour.
ClockUnhurried = unhurried

# The `marathon` clock's name: an hour.
ClockMarathon = marathon

# The `bullet` clock's help line.
ClockBulletHelp = Fifteen seconds a decision: no time to think twice.

# The `rapid` clock's help line.
ClockRapidHelp = Forty-five seconds a decision.

# The `quick` clock's help line.
ClockQuickHelp = One minute a decision.

# The `brisk` clock's help line.
ClockBriskHelp = Ninety seconds a decision.

# The `relaxed` clock's help line.
ClockRelaxedHelp = Five minutes a decision.

# The `leisurely` clock's help line.
ClockLeisurelyHelp = Fifteen minutes a decision.

# The `patient` clock's help line.
ClockPatientHelp = Twenty minutes a decision.

# The `unhurried` clock's help line.
ClockUnhurriedHelp = Half an hour a decision.

# The `marathon` clock's help line.
ClockMarathonHelp = An hour a decision, the longest there is.

# The `casual` clock's help line.
ClockCasualHelp = Ten minutes a decision.

# The `classic` clock's help line.
ClockClassicHelp = Three minutes a decision; the default.

# The `standard` clock's help line.
ClockStandardHelp = Two minutes a decision.

# The `blitz` clock's help line.
ClockBlitzHelp = Thirty seconds a decision.

# The `untimed` clock's help line.
ClockUntimedHelp = No decision clock; an absent player can still be stood in for.

# A template card: Commander.
TemplateCommander = Commander

# A template card: a twenty-life duel.
TemplateDuel = Duel 20

# A template card: every seat starts with five lands.
TemplateFiveLand = Five-land start

# A template card: decks of every format at one table.
TemplateMixed = Mixed

# The rules line: starting life. `$amount` life.
# Arguments: amount
RulesLife = { $amount } life

# The rules line: one free mulligan. `$count` the count.
# Arguments: count
RulesMulligans =
    { $count ->
        [one] { $count } free mulligan
       *[other] { $count } free mulligans
    }

# The rules line: the five-land start.
RulesFiveLands = five lands in play

# The rules line: a mixed table takes a deck of any format.
RulesMixed = decks of any format

# The sheet's name field.
SheetName = Name

# The sheet's players control.
SheetPlayers = Players

# The sheet's templates.
SheetTemplate = Template

# The sheet's empty password box.
SheetNoPassword = No password

# The sheet's clock control.
SheetClock = Clock

# The sheet's way out.
SheetCancel = Cancel

# The sheet's primary over a room.
SheetApply = Apply

# The sheet's primary.
SheetOpenTable = Open table

# The sheet's title over a room.
SheetEditRules = Edit rules

# A new table's name. `$player` the host's name.
# Arguments: player
SheetDefaultName = { $player }’s table

StartOpen = Starting positions
StartClose = Close editor
StartTargets = Seats
StartAll = All
StartQuick = Shortcuts
StartReset = Table defaults
StartCopy = Copy starting position from
StartLands = + 5 basic lands
StartAssistant = AI assistant
StartValues = Starting rules
StartList = Card list
StartFind = Find cards
StartExample = e.g. 35 life and five basic lands
StartCardsExample = e.g. 2 Forest, 1 Sol Ring, 1 Llanowar Elves
StartFindExample = e.g. one-mana green creatures that make mana
StartAsk = Ask AI
StartLocal = Local preview
StartLocalHint = Enter 1–999 life, a list such as 2 Forest, 1 Sol Ring or a card filter in the matching tab. Nothing is sent to Central.
StartReview = Preview · Starting position after applying
StartTake = Add to draft
StartInvalid = Check the selection. Each seat can start with up to 32 permanents.
StartChanged = The room has changed. Preview the changes again.
StartAllOnly = Free mulligans affect the entire table. Select all seats to set them.
StartNoResult = No matching suggestion. Check your input and use only permanent cards from the pool for starting cards.

PlaceOpen = Seating
PlaceClose = Close seating
PlacePick = Choose destination
PlaceAt = Current seat
PlaceTo = Destination
PlaceNote = Choose a destination. The host can also choose which player to move.
PlaceSource = Move
PlaceGo = Take seat
PlaceSwap = Request swap
PlaceHouse = Swap with AI
PlaceMove = Assign and lock
PlaceLock = Lock seat
PlaceUnlock = Unlock seat
PlaceSwapSetup = Swap starting positions only
PlaceChooseSetup = What happens to the starting positions?
PlaceKeep = Keep at seats
PlaceFollow = Follow players
PlaceCopy = Copy
PlaceWaiting = Awaiting reply
PlaceIncoming = Swap request
PlaceAccept = Accept
PlaceDecline = Decline
PlaceCancel = Withdraw
PlaceFixed = Locked by the host
PlaceBound = Bound to this seat
PlaceExplain = Deck and profile move with the player. Team and seat number stay at the seat.
PlaceSaveFirst = Save your table changes first.
PlaceChanged = The seating plan changed. Choose a seat again.
