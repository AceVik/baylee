ArrivalWaiting = At the table

# Second line of the card when a format has a confirmed player rating.
# Arguments: rank, elo
ArrivalStanding = { $rank } · { $elo } Elo

# Required fonts and local assets.
ArrivalWorld = Awakening the world

# All initial gateway probes, including failed replies.
ArrivalGateways = Checking gateways

# Opening snapshot and visible card textures.
ArrivalCards = Preparing cards and table

# The render thread is preparing the covered scene.
ArrivalGraphics = Setting the scene

# Local preparation has completed.
ArrivalReady = Everything is ready

# The three chapters of the game entrance.
ArrivalTableSteps = PREPARE    ·    GATHER    ·    ENTER

# The three chapters of startup.
ArrivalLoginSteps = WORLD    ·    CONNECTION    ·    ARRIVAL

# Cancel preparation, including a failed connection.
ArrivalLeave = Return to lobby  ·  Esc

# Direct seat launches have no lobby to return to.
ArrivalLeaveTable = Leave table  ·  Esc

# A recoverable preparation timeout.
ArrivalTimeout = Loading could not finish. Check the connection and try again.

# Required local files are missing; the default font keeps this readable.
ArrivalAssetsFailed = Required interface files could not load. Please restart or reinstall the client.

# A failed render pipeline cannot safely reveal the scene.
ArrivalGraphicsFailed = The graphics could not be prepared. Please restart the client.

# Taking your seat
VeilTakingSeat = Taking your seat

# Talking to the gateway
VeilTalking = Talking to the gateway

# The same veil offline, where there is nobody to talk to.
VeilWorking = One moment

# The game is over and this seat won it.
YouWon = You won

# The game is over and this seat did not.
YouLost = You lost

# The game is over and this seat's team won it.
# Arguments: team
YourTeamWon = Team { $team } wins — yours

# The game is over and another team won it.
# Arguments: team
TheirTeamWon = Team { $team } wins

# Nobody won.
TheGameIsADraw = The game is a draw

# A local engine interruption is technical, with no winner or loser.
LocalGameInterruptedVerdict = Game interrupted
LocalGameInterrupted = The local game could not continue. No win or loss was recorded. You can return to the lobby.

# Why a game ended: one seat outlived every other
# (`EndReason::LastPlayerStanding`).
EndedLastPlayer = Only one player left in the game

# The reason for a Star victory, including a shared victory.
EndedStar = Both opponents of each winner are out of the game

# Why a game ended: one team outlived every other
# (`EndReason::LastTeamStanding`).
EndedLastTeam = Only one team left in the game

# Why a game ended: a card or an emblem declared a winner
# (`EndReason::EffectWin`).
EndedByEffect = An effect decided it

# Why the reading seat lost: its life total (`LossCause::Life`,
# CR 104.3b).
#
# Every loss line is in the past tense and says only what
# `SeatView::loss` records: the rule that took the seat out, never how
# it got there.
LostLifeYou = Your life fell to 0 or less

# Why another seat lost: its life total. `$player` is the seat's name.
# Arguments: player
LostLifeOther = { $player }'s life fell to 0 or less

# Why the reading seat lost: a draw from an empty library
# (`LossCause::EmptyDraw`, CR 104.3c).
LostEmptyDrawYou = You tried to draw from an empty library

# Why another seat lost: a draw from an empty library.
# Arguments: player
LostEmptyDrawOther = { $player } tried to draw from an empty library

# Why the reading seat lost: poison (`LossCause::Poison`, CR 104.3d).
LostPoisonYou = You had ten or more poison counters

# Why another seat lost: poison.
# Arguments: player
LostPoisonOther = { $player } had ten or more poison counters

# Why the reading seat lost: one commander's combat damage
# (`LossCause::CommanderDamage`, CR 903.10a).
LostCommanderDamageYou = You took 21 or more combat damage from one commander

# Why another seat lost: one commander's combat damage.
# Arguments: player
LostCommanderDamageOther = { $player } took 21 or more combat damage from one commander

# Why the reading seat lost: it conceded (`LossCause::Conceded`,
# CR 104.3a).
LostConcededYou = You conceded

# Why another seat lost: it conceded.
# Arguments: player
LostConcededOther = { $player } conceded

# Why the reading seat lost: an effect said so (`LossCause::Effect`,
# CR 104.3e), such as a pact left unpaid.
LostEffectYou = An effect made you lose

# Why another seat lost: an effect said so.
# Arguments: player
LostEffectOther = An effect made { $player } lose

# The reading seat's clock answered its last decision
# (`HouseAnswer::Clock`): the socket was there and the time ran out.
# Beside a loss, this is a game lost to the clock.
HouseClockYou = Your time ran out, and the house answered your last decision

# Another seat's clock answered its last decision.
# Arguments: player
HouseClockOther = { $player }'s time ran out, and the house answered their last decision

# The house answered the reading seat's last decision while it had no
# socket (`HouseAnswer::StandIn`).
HouseStandInYou = You were not connected, and the house answered your last decision

# The house answered another seat's last decision while it had no
# socket.
# Arguments: player
HouseStandInOther = { $player } was not connected, and the house answered their last decision

# The gateway did not answer at all. `$error` is the transport's word.
# Arguments: error
GatewayNoAnswer = the gateway did not answer: { $error }

# It answered, but with a bare status. `$status` is that status.
# Arguments: status
GatewayAnswered = the gateway answered { $status }

# The offline duel could not be opened.
NoOfflineDuel = could not start the offline duel

# Leaving the builder would drop an edit.
UnsavedChanges = unsaved changes — press again to leave

# The deck already holds as many of that card as it may.
NoRoomForCopy = no room for another copy of that

# The table could not be reached. `$error` is what went wrong.
# Arguments: error
CouldNotReachTable = could not reach the table: { $error }

# Cards the engine is showing this seat — a search, a scry, a reveal.
BrowseLooking = Shown

# The same tab while its cards are from outside the game and may be played from there (The Holodeck).
BrowseOutside = Outside the game

# The same, on the small badge of a card's row: one short word.
BrowseOutsideShort = Outside

# The zone sheet's name for a card still in this seat's own hand.
BrowseHand = Hand

# Offered battlefield cards inside a mixed-zone question.
BrowseBattlefield = Battlefield

# A graveyard.
BrowseGraveyard = Graveyard

# A public exile pile.
BrowseExile = Exile

# A command zone.
BrowseCommand = Command

# The tab that shows every zone at once.
BrowseAll = All

# A zone with nothing in it, or a filter that matched nothing.
BrowseEmpty = nothing here

# The search box above the list.
#
# It said "by name" until the box learned the query language, which was
# a placeholder telling the player the box could do less than it can:
# a bare word reaches the type line too, and `t:creature pow>=4` works
# here. What it names is what a *bare* word looks at, because that is
# the reading a player gets without being taught anything.
BrowseFilter = Name, type…

# How much of the answer is assembled, when the question takes a range.
# `$count` is how many are chosen, `$max` the most it will take.
# Arguments: count, max
BrowseTallyUpTo = { $count } of up to { $max } chosen

# The same, for a question that names one number. `$count` of `$max`.
# Arguments: count, max
BrowseTallyExact = { $count } of { $max } chosen

# Sends the answer the dialog has assembled.
BrowseConfirm = Confirm

# The footer's word on its keys: `$tick` ticks the focused row, `$send`
# sends what is ticked; each the player's own key.
# Arguments: tick, send
BrowseKeysHint = { $tick } ticks a row · { $send } confirms

# The gear inside a search box, and the heading over what it opens.
FilterBuild = Set up the filter

# The row at the foot of the list that adds another condition.
FilterAdd = Add a condition…

# Closes the builder. The string is already in the box, so there is
# nothing for this to confirm.
FilterDone = Done

# Empties the builder, and with it the box.
FilterClear = Clear

# Beside a branch the controls cannot take apart.
FilterAsTyped = as typed

# One line under the rows when any of them asks something this list
# cannot answer. One line and not one per row: it is the same fact.
FilterUnanswerable = A condition cannot be checked here — the list stays empty while it stands.

# Chips are narrowing this list as well: $chips
# Arguments: chips
FilterAlsoChips = Chips are narrowing this list as well: { $chips }

# Arguments: types
NameOnlyTypes = This question takes only: { $types }

# Arguments: types
NameNoTypes = This question leaves out: { $types }

# Playable only
FilterChipPlayable = playable only

# mana value `$mana_value`
# Arguments: mana_value
FilterChipCmc = mana value { $mana_value }

# mana value `$mana_value` or more
# Arguments: mana_value
FilterChipCmcUp = mana value { $mana_value } or more

# The five kinds of condition, which are the five kinds of control.
FilterKindText = Text

# A condition about colours.
FilterKindColor = Colour

# A condition about a number.
FilterKindNumber = Number

# A condition about a yes-or-no property.
FilterKindFlag = Property

# A condition about a mana cost.
FilterKindCost = Cost

# A bare word, which looks at every line of the card.
FilterKeyLoose = Anywhere

# The card's name.
FilterKeyName = Name

# The whole name and nothing else.
FilterKeyExact = Exact name

# What the card says.
FilterKeyOracle = Rules text

# The type line.
FilterKeyType = Type

# The card's own colours.
FilterKeyColor = Colour

# Its colour identity (CR 903.4).
FilterKeyIdentity = Colour identity

# The symbols of its mana cost.
FilterKeyMana = Mana cost

# Its mana value.
FilterKeyManaValue = Mana value

# Printed power.
FilterKeyPower = Power

# Printed toughness.
FilterKeyToughness = Toughness

# Printed starting loyalty.
FilterKeyLoyalty = Loyalty

# A condition chosen from a list: a printing's rarity or set, or a format.
FilterKindPrinting = Printing, format and list

# A printing's rarity.
FilterKeyRarity = Rarity

# A printing's set.
FilterKeySet = Set

# The format lets the card be played. A restricted card counts.
FilterKeyFormat = Legal in

# The format bans the card.
FilterKeyBanned = Banned in

# The format allows one copy.
FilterKeyRestricted = Restricted in

# Under a row asking for rarity, set or format, and over an empty list, on a
# list without the gateway's table: offline, or at a gateway with no catalog.
FilterNoPoolFacts = Rarity, set and format need the gateway's card catalog, which is not available here. The list stays empty while such a condition stands.

# The six rarities, as a filter row offers them.
RarityCommon = Common
RarityUncommon = Uncommon
