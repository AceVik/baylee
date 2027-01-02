# Part of a buyback price: life.
# Arguments: amount
BuybackPriceLife = pay { $amount } life

# Part of a buyback price: permanents to sacrifice.
# Arguments: count
BuybackPriceSacrifice =
    { $count ->
        [one] sacrifice a permanent
       *[other] sacrifice { $count } permanents
    }

# Part of a buyback price: cards the player chooses.
# Arguments: count
BuybackPriceDiscard =
    { $count ->
        [one] discard a card
       *[other] discard { $count } cards
    }

# Part of a buyback price: cards discarded at random.
# Arguments: count
BuybackPriceDiscardRandom =
    { $count ->
        [one] discard a card at random
       *[other] discard { $count } cards at random
    }

SuspendCard = Suspend

# Pile $pile: $cards — one row of a pile choice
# Arguments: pile, cards
PileRow = Pile { $pile }: { $cards }

# no cards — an empty pile's row
EmptyPile = no cards

# Agadeem's Awakening target constraint.
DifferentManaValues = Choose targets with different mana values

# Riot as-enters choice (CR 702.136a), unnamed permanent fallback
RiotAsk = Riot: enter with a +1/+1 counter? (No gives haste instead)

# Riot as-enters choice (CR 702.136a), naming the entering permanent
# Arguments: permanent
RiotAskNamed = Riot ({ $permanent }): enter with a +1/+1 counter? (No gives haste instead)

# Unleash as-enters choice (CR 702.98a), unnamed permanent fallback
UnleashAsk = Unleash: enter with a +1/+1 counter? (Can't block with a +1/+1 counter)

# Unleash as-enters choice (CR 702.98a), naming the entering permanent
# Arguments: permanent
UnleashAskNamed = Unleash ({ $permanent }): enter with a +1/+1 counter? (Can't block with a +1/+1 counter)

# Suspected battlefield designation label (CR 701.60)
HudSuspected = Suspected

# A mark the rules put on a permanent (CR 701.37b, 702.112b, 702.171b, 720.3b, 701.64b), on its label.
HudMonstrous = Monstrous
HudRenowned = Renowned
HudSaddled = Saddled
HudSolved = Solved
HudHarnessed = Harnessed
HudGoaded = Goaded

# The same with the pointer on the creature: what goaded means (CR 701.15b).
HudGoadedRule = Goaded: attacks each combat if able, and a player other than the one who goaded it if able

# On a card in exile that a delayed ability returns to the battlefield.
HudReturning = Returns by itself

# Under an ability that would put on a mark the permanent has already (CR 701.37b, 701.64b).
AlreadyMonstrous = Already monstrous: this does nothing
AlreadyHarnessed = Already harnessed: this does nothing

# A permanent an effect keeps from untapping during its controller's next
# untap step (CR 502.3), such as after Ojutai, Soul of Winter's trigger
HudDoesNotUntap = Doesn't untap

# Pre-game opening-hand battlefield action (CR 103.6a)
OpeningHandBattlefieldAsk = Opening hand: begin the game with this card on the battlefield?

# Pre-game opening-hand reveal action (CR 103.6b)
OpeningHandRevealAsk = Opening hand: reveal this card from your opening hand?

# Click a card in your hand
HintClickHand = Choose a card in your hand

# Click what you are choosing
HintClickBoard = Choose directly on the table

# Type to narrow the list
HintTypeToFilter = Type to narrow the list

# A permanent's label: it has lost all its abilities (report 21).
NoAbilities = No abilities

# A leveler's label, short (report 30). `$level` is its level.
# Arguments: level
LevelShort = LV { $level }

# A generic level, in full.
# Arguments: level
LevelLong = Level { $level }

# A permanent's Class designation (CR 717).
# Arguments: level
ClassLevel = Class level { $level }

# Optional additional vote (`Modifier::AdditionalVotes { optional: true }`, CR 701.38c).
AdditionalVoteAsk = Vote an additional time?
SearchLibraryAsk = Search your library and shuffle it afterward? Choose No to search only your graveyard.

# What an empty search box in the question's sheet says (report 16).
FilterPlaceholder = type to search…

# Put these in order
PutInOrder = Put these in order

# The first card in a graveyard ordering will be on top of the others.
OrderGraveyard = Order graveyard cards: first card on top

# Put these back on top: the first is the new top card
OrderOnTop = Put these back on top: the first is the new top card

# Put these on the bottom: the last is the bottom card
OrderOnBottom = Put these on the bottom: the last is the bottom card

# Put these back on top of another player's library (Architects of Will
# aimed at them): the first is the new top card. `$player` is whose
# library it is, named as every other seat is named.
# Arguments: player
OrderOnTopOf = Put these back on top of { $player }'s library: the first is the new top card

# Put these on the bottom of another player's library: the last is the
# bottom card. `$player` is whose library it is.
# Arguments: player
OrderOnBottomOf = Put these on the bottom of { $player }'s library: the last is the bottom card

# CR 603.3b: several triggered abilities go on the stack at once, and their
# controller chooses the order. The first in the row resolves first.
TriggerOrderPrompt = Order your triggers: the first resolves first

# A scry (CR 701.22a): the looked-at cards go back on top or under the
# library, each pile in an order.
ScryPrompt = Scry: keep cards on top or put them on the bottom

# The top of another player's library, asked the way a scry is asked
# (Jace, the Mind Sculptor's +2) but no scry, which is of one's own
# library (CR 701.22a): the cards stay on top of it or go under it.
# `$player` is whose library it is.
# Arguments: player
LookAtTopOf = { $player }'s library: keep cards on top or put them on the bottom

# The shared surveil/explore choice: keep cards on top or put them into
# the graveyard, without labeling either operation as the other mechanic.
SurveilPrompt = Keep cards on top or put them into your graveyard

# Library of Leng: cards an effect makes you discard go into the
# graveyard, or on top of your library in an order.
DiscardToLibraryPrompt = Discard: into your graveyard, or on top of your library instead

# The game is over
TheGameIsOver = The game is over

# One-spell spending permission, restricted to the printed mana cost.
UseManaAnyType = Use North Star to pay this spell’s mana cost with mana of any type? Additional costs still apply normally.

# Choose one replacement; declining does not permit untapping.
# Arguments: count, counters
RemoveCountersInsteadOfUntapping = Remove { $count } { $counters } instead of untapping? No chooses another replacement.

# A revealed miracle card's trigger on the stack, whether the card prints the keyword or was granted it.
MiracleStackAbility = Miracle. You may cast the revealed card for its miracle cost.

# A suspended card loses a time counter: its ability on the stack as its
# owner's upkeep begins (CR 702.62a).
SuspendCountdownStackAbility = Suspend. Remove a time counter from the card.

# The ability that triggers as its last time counter goes (CR 702.62a).
SuspendCastStackAbility = Suspend. You may cast the card from exile without paying its mana cost.

# Rebound's ability at the next upkeep (CR 702.88a).
ReboundStackAbility = Rebound. You may cast the card from exile without paying its mana cost.

# The first card drawn this turn may be revealed as it is drawn; the cast is a later, separate question.
RevealForMiracle = Reveal the drawn card for miracle? You choose whether to cast it later.

# Arguments: card
RevealNamedForMiracle = Reveal { $card } for miracle? You choose whether to cast it later.

# $player offers a draw. Accept?
#
# Named rather than passive, and the name is the whole of the repair:
# at a duel "a draw was offered" is obvious, and at a table of four it
# is a question nobody can answer.
# Arguments: player
DrawOfferedBy = { $player } offers a draw. Accept?

# Put your commander into the command zone?
CommanderToCommandZone = Put your commander into the command zone?

# The same of a commander in exile that a delayed ability returns to the battlefield (Flickerwisp): the command zone ends that.
ReturningCommanderToCommandZone = Put your commander into the command zone? In exile, it returns to the battlefield by itself.

# Command zone instead of your hand? (CR 903.9b)
CommanderInsteadOfHand = Your commander would go to your hand. Command zone instead?

# Command zone instead of your library? (CR 903.9b)
CommanderInsteadOfLibrary = Your commander would go into your library. Command zone instead?

# Choose a one-shot regeneration shield instead of the permanent's own regeneration.
UseRegenerationShield = Use up a regeneration shield? No uses the permanent's own regeneration and keeps the shield.

# Choose a shield counter instead of an applicable regeneration replacement.
UseShieldCounter = Use a shield counter instead of regeneration?

# Choose damage clearing instead of another destruction replacement.
UseDamageClearingReplacement = Replace destruction by removing all marked damage? No uses another applicable replacement.

# Choose what another card does instead of a destruction. $card is its name.
# Arguments: card
ReplaceDestructionBy = Replace the destruction with what { $card } does? No uses another applicable replacement.

# Choose which card says what unspent mana becomes. $card is its name.
# Arguments: card
UnspentManaBy = Change unspent mana as { $card } says instead of losing it? No uses the other effect.

# A creature that enters attacking: a planeswalker or battle instead of the player.
AttackInstead = What does it attack? Choose one of these, or none to attack the player.

# Order an additive counter replacement; declining applies another replacement first.
# Arguments: count
ApplyAdditionalCountersNext =
    Apply { $count } { $count ->
        [one] additional counter
       *[other] additional counters
    } of each kind next? No applies another replacement first.

# Apply an entry replacement that adds a specified counter kind.
# Arguments: count, kind
ApplyAdditionalCountersOfKindNext = Apply { $count } additional { $kind } next? No applies another replacement first.

# Continue removing counters of another kind, or stop the instruction.
# Arguments: count
ContinueRemovingCounters =
    Remove up to { $count ->
        [one] one more counter
       *[other] { $count } more counters
    }? No stops the removal.

# Use the optional part of this ability? ("you may …")
UseTheOptionalAbility = This ability is optional. Use it?

# Yes or no: other tokens in place of those about to be created. Both are lists of the phrases below.
# Arguments: accepted, declined
TokenOffer = Create { $accepted } instead of { $declined }?

# The same offer where the tokens become copies of a permanent the player chooses.
# Arguments: accepted, declined
TokenOfferCopy = Choose a permanent to create { $accepted } instead of { $declined }, or choose none.

# One of the two questions above, when a no is followed by the same offer behind the other replacement effects.
# Arguments: question
TokenOfferAgain = { $question } (If you decline, you are asked again after the other replacements.)

# One kind of token in those lists. The name comes in its dictionary form.
# Arguments: token, count
TokenOfferKind =
    { $count ->
        [one] { $count } { $token } token
       *[other] { $count } { $token } tokens
    }

# Tokens that are copies of a card.
# Arguments: card, count
TokenOfferCard =
    { $count ->
        [one] { $count } copy of { $card }
       *[other] { $count } copies of { $card }
    }

# Tokens that are copies of the permanent the player is choosing.
# Arguments: count
TokenOfferChosen =
    { $count ->
        [one] { $count } copy of it
       *[other] { $count } copies of it
    }

# Tokens without a name, or all the kinds past the first few. It can be the only entry of a list.
# Arguments: count
TokenOfferOthers =
    { $count ->
        [one] { $count } other token
       *[other] { $count } other tokens
    }

# Your card goes into your library: the top, or the bottom? (Subtlety)
TopOfLibraryOrBottom = Your card goes into your library. On top? (No puts it on the bottom.)
# Your card goes into your library: second from the top, or the bottom? (Temporal Cleansing)
SecondFromTopOrBottom = Your card goes into your library. Second from the top? (No puts it on the bottom.)
ClashPutOnBottom = Put the revealed card on the bottom of your library? (No leaves it on top.)

# One card of a named card type into the hand, or none (Atraxa).
# Arguments: card_type
TakeOneOfType = Put up to one { $card_type } card into your hand

# A turn replacement with an explicit turn cost, not a free optional effect.
SkipTurnToUntap = Skip this turn to untap this permanent?

# Liar's Pendulum: the guess whether the player has a card with the name
# just chosen in hand. Yes guesses it is there.
# Arguments: player
GuessNamedCardInHand = Guess: does { $player } have a card with the chosen name in hand?

# Liar's Pendulum: reveal your hand after $player guessed you have the chosen
# card in hand; if that guess was wrong, you draw a card.
# Arguments: player
RevealHandForGuessInHand = { $player } guessed you have the named card in hand. Reveal your hand? (If wrong, you draw a card.)

# Liar's Pendulum: reveal your hand after $player guessed you do not have the
# chosen card in hand; if that guess was wrong, you draw a card.
# Arguments: player
RevealHandForGuessNotInHand = { $player } guessed you do not have the named card in hand. Reveal your hand? (If wrong, you draw a card.)

# Yes or no?
YesOrNo = Yes or no?

# Offer a draw
OfferADraw = Offer a draw

# Concede
Concede = Concede

# A lobby row's button: watch a running table
# (`docs/protocol/watching.md` §"Spectators (protocol 26)").
Watch = Watch

# The game menu's way out for a spectator.
StopWatching = Stop watching

# How many watch a table. `$count` the count.
# Arguments: count
SpectatorCount = { $count } watching

# A new room's option: whether players without a chair may watch.
TableWatchOn = Spectators allowed
# Spectator toggle, disabled.
TableWatchOff = Spectators not allowed

# The lobby's line after a spectator leaves a table.
StoppedWatching = You stopped watching

# The table's badge for a spectator: nothing here is theirs to play.
YouAreWatching = You are watching

# Concede, armed and waiting for the second press.
ConcedeConfirm = Concede? Press again

# Concede while this seat makes another player's decisions (CR 724.5):
# it concedes only this seat's own game, never the controlled player's
# (CR 724.6), and says so.
ConcedeYourself = Concede yourself

# The same, armed and waiting for the second press.
ConcedeYourselfConfirm = Concede yourself? Press again

# The game menu's way up from a running table without conceding
# (report 33).
LeaveTable = Leave the table

# The lobby's note after a player left a running table from its menu.
LeftTheTable = You left the table

# Leaving the table, armed: the second press leaves. As short as
# `ConcedeConfirm`; what leaving does stands under it.
LeaveTableConfirm = Leave? Press again

# Under it at a networked table: the house plays the chair on.
LeaveTableCost = The house plays on for you.

# Under it in a game this client hosts offline: it ends with it.
LeaveTableCostOffline = This game ends.

# Under it in a Tower Mode duel: leaving pauses the table without conceding.
LeaveTableCostTower = The duel pauses. You can return anytime.

# The lobby’s note after a player stepped away from an active Tower duel.
LeftTowerTable = Tower duel paused — you can return to the table anytime.

# The head of the sheet that holds up cards another seat revealed.
# `$player` is the seat's name. Present tense, unlike the log's line: the
# sheet stands while the cards are being shown (CR 701.20a).
# Arguments: player
RevealedBy = { $player } reveals

# Under that head: how many more reveals wait behind this one.
# Arguments: count
RevealedWaiting = { $count } more to come

# Under that head, while nothing waits: how to see a card larger.
RevealedHint = Point at a card to enlarge it

# The reveal sheet's answer while more reveals wait behind it: puts
# this one away and stands the next one up.
RevealNext = Next

# The reveal sheet's answer for the last reveal standing: puts it away.
RevealDone = Done

# The indicator that says this seat is not being asked right now.
HoldingPriority = Not asking you

# The button that cancels a running hold.
HoldRelease = Ask me again

# The armed button for a spell or a land: pressing it sends the card.
ArmedPlay = Play this card

# Explicit confirmation of the ability shown in the retained dialog.
ArmedActivate = Activate ability

# The armed button for suspending a card whose cost still has to be tapped.
#
# `$cost` is the suspend cost, drawn as pips — and it is the *suspend* cost, which is a different number from the
# card's own: Ancestral Vision prints no mana cost and suspends for
# `{U}`.
# Arguments: cost
ArmedSuspend = Pay { $cost } and suspend

# The zone dialog's badge on a suspended card in exile, in the zone's
# place: how many time counters it still has. As long as the longest zone
# name at most, the badge is that wide.
# Arguments: count
TraySuspended = Suspended { $count }

# Confirm a suspend action with no outstanding mana payment.
ArmedSuspendNow = Suspend this card

# Confirm foretell's {2} special action, with or without automatic taps.
# Arguments: cost
ArmedForetell = Pay { $cost } and foretell
ArmedForetellNow = Foretell this card

# The button that puts an armed deed back, with nothing sent.
ArmedCancel = Not yet

# Aim next
AimNext = Aim next

# None
DeclareNone = None

# Keep
KeepHand = Keep

# Mulligan
TakeMulligan = Mulligan

# Gemstone Caverns' offer from the opening hand (CR 103.6a, report 01a27940):
# what yes does and what it costs, named by the card
# Arguments: card
LuckOfferAsk = Opening hand: begin the game with { $card } on the battlefield with a luck counter on it? If you do, you exile a card from your hand.

# The answer that begins the game with that land on the battlefield
LuckOfferYes = Onto the battlefield, exile a card

# The answer that keeps that land in the hand
LuckOfferNo = Keep it in my hand

# Optional attack cost (CR 701.43).
ExertAttacker = Exert this attacker? It won’t untap during your next untap step.

# Arguments: card
ExertNamedAttacker = Exert { $card }? It won’t untap during your next untap step.

SearchAndShuffleAsk = Search your library and shuffle it afterward?

# The owner chooses a library end for each permanent and orders both piles.
OrderBothEnds = Put each card on the top or bottom of your library. Order each pile from the top down.
