# One counter of a kind this client has no name for.
# Arguments: count
LogCountersOther =
    { $count ->
        [one] counter
       *[other] counters
    }

# A creature attacks the reading seat. `$attacker` is the attacker.
# Arguments: defender, attacker, unused_2, unused_3, unused_4, unused_5, unused_6, you_subject, you_object
LogAttackedYou = { $attacker } attacked { $you_object }

# A creature attacks another seat or a planeswalker, `$defender`.
# Arguments: defender, attacker
LogAttacked = { $attacker } attacked { $defender }

# A creature blocks. `$blocker` is the blocker, `$attacker` the attacker.
# Arguments: unused_0, blocker, attacker
LogBlocked = { $blocker } blocked { $attacker }

# An attacker joined a band (banding). `$attacker` joined the band of `$leader`.
# Arguments: unused_0, attacker, leader
LogBanded = { $attacker } attacks in a band with { $leader }

# The reading seat gained control of a permanent. `$object` is it.
# Arguments: player, object, unused_2, unused_3, unused_4, unused_5, unused_6, you_subject
LogControlYou = { $you_subject } gained control of { $object }

# Another seat gained control of a permanent.
# Arguments: player, object
LogControl = { $player } gained control of { $object }

# A face-down permanent becomes public.
# Arguments: unused_0, object
LogTurnedFaceUp = { $object } turned face up

# A permanent transforms.
# Arguments: unused_0, object
LogTransformed = { $object } transformed

# The reading seat chose which permanents to keep. `$cards` is the list.
# Arguments: player, cards, unused_2, unused_3, unused_4, unused_5, unused_6, you_subject
LogCardsKeptYou = { $you_subject } chose to keep { $cards }

# Another seat chose which permanents to keep.
# Arguments: player, cards
LogCardsKept = { $player } chose to keep { $cards }

# The reading seat chose permanents to sacrifice for a simultaneous effect (CR 101.4b).
# Arguments: player, cards, unused_2, unused_3, unused_4, unused_5, unused_6, you_subject
LogCardsChosenSacrificeYou = { $you_subject } chose { $cards } to sacrifice

# Another seat chose permanents to sacrifice for a simultaneous effect.
# Arguments: player, cards
LogCardsChosenSacrifice = { $player } chose { $cards } to sacrifice

# The reading seat chose cards to discard for a simultaneous effect (CR 101.4d).
# Arguments: player, cards, unused_2, unused_3, unused_4, unused_5, unused_6, you_subject
LogCardsChosenDiscardYou = { $you_subject } chose { $cards } to discard

# Another seat chose cards to discard for a simultaneous effect (CR 101.4d).
# Arguments: player, cards
LogCardsChosenDiscard = { $player } chose { $cards } to discard

# The reading seat chose permanents to destroy for a simultaneous effect (CR 101.4b).
# Arguments: player, cards, unused_2, unused_3, unused_4, unused_5, unused_6, you_subject
LogCardsChosenDestroyYou = { $you_subject } chose { $cards } to destroy

# Another seat chose permanents to destroy for a simultaneous effect.
# Arguments: player, cards
LogCardsChosenDestroy = { $player } chose { $cards } to destroy

# The reading seat chose permanents to return to hand for a simultaneous effect (CR 101.4b).
# Arguments: player, cards, unused_2, unused_3, unused_4, unused_5, unused_6, you_subject
LogCardsChosenReturnYou = { $you_subject } chose { $cards } to return to hand

# Another seat chose permanents to return to hand for a simultaneous effect.
# Arguments: player, cards
LogCardsChosenReturn = { $player } chose { $cards } to return to hand

# The reading seat voted (CR 701.38a). `$object` is what it voted for.
# Arguments: player, object, unused_2, unused_3, unused_4, unused_5, unused_6, you_subject
LogVotedYou = { $you_subject } voted for { $object }

# Another seat voted.
# Arguments: player, object
LogVoted = { $player } voted for { $object }

# The reading seat does what a card lets each player do. `$object` is the card.
# Arguments: player, object, unused_2, unused_3, unused_4, unused_5, unused_6, you_subject
LogSaidYesYou = { $you_subject } said yes to { $object }

# Another seat does what a card lets each player do.
# Arguments: player, object
LogSaidYes = { $player } said yes to { $object }

# The reading seat does not do what a card lets each player do.
# Arguments: player, object, unused_2, unused_3, unused_4, unused_5, unused_6, you_subject
LogSaidNoYou = { $you_subject } said no to { $object }

# Another seat does not do what a card lets each player do.
# Arguments: player, object
LogSaidNo = { $player } said no to { $object }

# The reading seat revealed cards. `$cards` is the list.
# Arguments: player, cards, unused_2, unused_3, unused_4, unused_5, unused_6, you_subject
LogRevealedYou = { $you_subject } revealed { $cards }

# Another seat revealed cards.
# Arguments: player, cards
LogRevealed = { $player } revealed { $cards }

# The reading seat shuffled its library.
# Arguments: player, unused_1, unused_2, unused_3, unused_4, unused_5, unused_6, you_subject
LogShuffledYou = { $you_subject } shuffled your library

# Another seat shuffled its library.
# Arguments: player
LogShuffled = { $player } shuffled their library

# The reading seat rolled a die. `$sides` is its sides, `$result` the result.
# Arguments: player, sides, result, unused_3, unused_4, unused_5, unused_6, you_subject
LogRolledYou = { $you_subject } rolled a d{ $sides } and got { $result }

# Another seat rolled a die.
# Arguments: player, sides, result
LogRolled = { $player } rolled a d{ $sides } and got { $result }

# The reading seat flipped a coin and won the flip.
# Arguments: player, unused_1, unused_2, unused_3, unused_4, unused_5, unused_6, you_subject
LogFlipWonYou = { $you_subject } flipped a coin and won the flip

# The reading seat flipped a coin and lost the flip.
# Arguments: player, unused_1, unused_2, unused_3, unused_4, unused_5, unused_6, you_subject
LogFlipLostYou = { $you_subject } flipped a coin and lost the flip

# Another seat won a coin flip.
# Arguments: player
LogFlipWon = { $player } flipped a coin and won the flip

# Another seat lost a coin flip.
# Arguments: player
LogFlipLost = { $player } flipped a coin and lost the flip

# The reading seat won.
# Arguments: unused_0, unused_1, unused_2, unused_3, unused_4, unused_5, unused_6, you_subject
LogWonYou = { $you_subject } won the game

# One other seat won. `$player` is it.
# Arguments: player
LogWonOne = { $player } won the game

# A team won. `$players` is the list of its seats.
# Arguments: players
LogWonMany = { $players } won the game

# Nobody won.
LogDrawn = The game was a draw

# The host found a loop and broke it.
LogLoopBroken = A loop was found and broken

# The host found a loop.
LogLoop = A loop was found

# It became day (CR 732).
LogDay = It became day

# It became night (CR 732).
LogNight = It became night

# The reading seat became the monarch (CR 726.3).
# Arguments: player, unused_1, unused_2, unused_3, unused_4, unused_5, unused_6, you_subject
LogMonarchYou = { $you_subject } became the monarch

# Another seat became the monarch.
# Arguments: player
LogMonarch = { $player } became the monarch

# The reading seat took the initiative (CR 725).
# Arguments: player, unused_1, unused_2, unused_3, unused_4, unused_5, unused_6, you_subject
LogInitiativeYou = { $you_subject } took the initiative

# Another seat took the initiative.
# Arguments: player
LogInitiative = { $player } took the initiative

# The one mode chosen for a spell or an ability (CR 601.2b, 603.3c).
# `$modes` is it: the card's own words in quotes ([`Phrase::LogQuoted`]),
# or its number.
# Arguments: unused_0, modes
LogAimedMode = mode: { $modes }

# Several modes chosen at once. `$modes` is them, joined by " + ".
# Arguments: unused_0, modes
LogAimedModes = modes: { $modes }

# The one target of a spell or an ability (CR 601.2c). `$targets` is it.
# Arguments: unused_0, targets
LogAimedTarget = targeting { $targets }

# Several targets. `$targets` is the list.
# Arguments: unused_0, targets
LogAimedTargets = targeting { $targets }

# A spell's modes or targets, on a line of their own (changed while it
# was on the stack). `$source` is the spell, `$details` what it was announced
# with: [`Phrase::LogAimedMode`] and [`Phrase::LogAimedTarget`] parts.
# Arguments: unused_0, source, details
LogAimedSpell = { $source }: { $details }

# The same for an ability. `$source` is its source.
# Arguments: unused_0, source, details
LogAimedAbility = Ability of { $source }: { $details }

# A card's own words, quoted. `$text` is them.
# Arguments: text
LogQuoted = “{ $text }”

# A turn's phase, as the log groups a turn's lines under it.
LogPhaseBeginning = Beginning

# The precombat main phase.
LogPhaseFirstMain = Main phase

# The combat phase.
LogPhaseCombat = Combat

# The postcombat main phase.
LogPhaseSecondMain = Second main phase

# The ending phase.
LogPhaseEnding = End of turn

# The hand toolbar's order button: as drawn.
HandOrderDraw = Draw order

# The hand toolbar's order button: by card type.
HandOrderType = Type

# The hand toolbar's order button: by colour.
HandOrderColor = Color

# Share this seat's hand continuously with a teammate for the rest of the game.
# Arguments: player
HandShareWithTeammate = Share hand with { $player } (whole game)

# Show a one-time snapshot of this seat's current hand to a teammate.
# Arguments: player
HandShareOnceWithTeammate = Show current hand to { $player } (once)

# Revoke continuous hand sharing with a teammate.
# Arguments: player
HandStopSharingWithTeammate = Stop sharing hand with { $player }

# Ask a teammate to share or show their hand.
# Arguments: player
HandRequestFromTeammate = Ask to see { $player }’s hand

# Decline a teammate's pending request to see this seat's hand.
# Arguments: player
HandDeclineRequestFromTeammate = Decline { $player }’s hand request

# Notice shown when a teammate asks to see this seat's hand.
# Arguments: player
HandRequestedByTeammate = { $player } asks to see your hand

# Status badge when this seat is continuously sharing its hand with a teammate.
# Arguments: player
HandSharingActiveWithTeammate = Sharing hand with { $player }

# Share this seat's hand continuously with every living teammate.
HandShareAllContinuous = Share hand with all teammates (whole game)

# Show a one-time snapshot of this seat's current hand to every living teammate.
HandShareAllOnce = Show current hand to all teammates (once)
