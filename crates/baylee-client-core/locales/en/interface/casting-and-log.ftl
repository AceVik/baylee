# Jump-start (CR 702.133a), the keyword as the German printing names it
CastJumpStart = Jump-start

# Retrace (CR 702.81a), cast from graveyard by discarding a land card
CastRetrace = Retrace

# Alternative additional cost branch choice (CR 118.8)
ChooseFirstCostBranchAsk = Pay the first cost option? ("No" pays the second option instead.)

# Escape (CR 702.138a), the keyword as the German printing names it
CastEscape = Escape

# Cast the visible library top, paying its mana value in life instead of mana.
# Arguments: life
CastLibraryTopLife = Library top: pay { $life } life instead of its mana cost

# Choose the source of a casting permission.
CastPermission = Use this casting permission

# A casting permission without a limited allowance.
CastPermissionUnlimited = Use an unrestricted casting permission

# The permanent reached a different Class level.
# Arguments: object, level
LogClassLevel = { $object } reached Class level { $level }

# Pay $amount life? Otherwise it enters tapped
# Arguments: amount
PayLifeOrTapped = Pay { $amount } life? Otherwise it enters tapped

# Pay the additional cost?
PayAdditionalCost = Pay the additional cost?

# Optional life payment for a resolving ability.
# Arguments: amount
PayLife = Pay { $amount } life?

# Optional life payment for the one permanent named $permanent (Cleansing:
# "destroy that land unless any player pays 1 life", asked land by land).
# Arguments: amount, permanent
PayLifeFor = Pay { $amount } life for { $permanent }?

# The same life payment for another player's permanent, named with whose it is
# ($player, the seat's name): Cleansing asks every player for every land.
# Arguments: amount, permanent, player
PayLifeForTheirs = Pay { $amount } life for { $player }'s { $permanent }?

# Pay {$mana}?
# Arguments: mana
PayTax = Pay {"{"}{ $mana }{"}"}?

# Pay a price with colour in it; the cost renders its own braces.
# Arguments: cost
PayMana = Pay { $cost }?

# Pay both parts of one optional price.
# Arguments: cost, life
PayManaAndLife = Pay { $cost } and { $life } life?

# The player may activate mana abilities before paying a pact.
# Arguments: cost
PayPact = Pact: pay { $cost }. Make mana now? If you decline or finish without enough mana, you lose the game.

# Cast it for its miracle cost?
CastForMiracle = Cast it for its miracle cost?

# Cast it for its madness cost, or put it into your graveyard?
CastForMadness = Cast it for its madness cost, or put it into your graveyard?

# Cast it without paying its mana cost? (cascade)
CastWithoutPaying = Cast it without paying its mana cost?

# Cast it now, paying its mana cost? (Conduit of Worlds)
CastPaying = Cast it now, paying its mana cost? You make the mana first.

# Cast the discovered card for free, or take it into the hand?
CastDiscovered = You discovered this card. Cast it without paying its mana cost? (No puts it into your hand.)

# Attack
Attack = Attack

# Block
Block = Block

# Target selection explanation or explicit shortcut.
# Arguments: source
TargetingFor = Targets for { $source }

# Target selection explanation or explicit shortcut.
TargetingSecond = Second target clause

# The rule of a target choice whose total is limited, under its question.
TargetingTotal = Name one target at a time. Only what still fits the total is offered; name none to finish.

# Under the question for the targets of an ability that says "you may" (CR
# 603.5): nothing of it is done without a yes as it resolves.
TargetingDecideLater = Targets are chosen first. Whether to do it, you decide as it resolves.

# Target selection explanation or explicit shortcut.
# Exact target count, available choices and current selection.
# Arguments: min, max, count, selected
TargetingExactly =
    Selected: { $selected }/{ $min } • { $count } { $count ->
        [one] available target
       *[other] available targets
    }

# Permitted target range and current selection.
# Arguments: min, max, count, selected
TargetingChoices =
    Choose { $min }–{ $max } • { $count } { $count ->
        [one] legal choice
       *[other] legal choices
    } • { $selected } selected

# Target selection explanation or explicit shortcut.
# Arguments: count
TargetingBatch = Confirm for all { $count }

# Target selection explanation or explicit shortcut.
# Arguments: count
TargetingBatchHint = { $count } identical triggers waiting. Confirm once, or use this selection for all { $count }.

# Target selection explanation or explicit shortcut.
# Arguments: targets
TargetingSelected = Selected: { $targets }

# Clear the target list's controller filter.
TargetingAllSeats = All players

# Caption over the target list's controller filter, where it is shown.
TargetingShowFrom = Show the targets of

# Caption over the target list itself, under the controller filter.
TargetingTargets = Targets

# What tells two targets of the same name apart in the target list, beside
# their power and toughness: "Optimistic Scavenger (3/2, attacking) — You".
TargetAttacking = attacking
TargetBlocking = blocking
TargetTapped = tapped

# Current page and total legal choices in the filtered list.
# Arguments: first, last, total
TargetingPage = Choices { $first }–{ $last } of { $total }. You can also select on the table.

# Cast with its optional additional kicker cost paid.
CastKicked = With kicker

# Cast with its optional additional cost paid (CR 118.8b).
CastOptionalCost = With additional cost

# Cast with the optional additional cost that grants flash (CR 702.8a).
CastOptionalFlash = With flash

# Cast face down using disguise.
CastDisguise = Disguise — 2/2, ward {"{"}2{"}"}

# Cast face down using morph.
CastMorph = Morph — 2/2 face down

# Face-up special action.
TurnFaceUp = Turn face up

# Cast using prototype characteristics.
CastPrototype = Prototype

# Resolve the stack while retaining manual choices.
StackRun = Resolve stack

# Stack automation control.
StackRunTo = Resolve up to selection

# Stack automation control.
StackStopHint = Stop before the marked ability. Press again to clear.

# Stack automation control.
StackSelectHint = Select an entry to stop before it.

# Stack automation control.
StackAbilityPolicy = For this card ability

# Stack automation control.
StackAlwaysPass = Always pass

# Stack automation control.
StackAsk = Always ask

# Stack automation control.
StackAlwaysYes = Always yes

# Stack automation control.
StackAlwaysNo = Always no

# Stack automation control.
StackNoPolicy = This entry has no reusable card ability.

# Stack panel title.
# Arguments: card, number
StackRuleName = { $card } · Ability { $number }

# Stack panel title.
StackTitle = Stack

# Spell
StackSpell = Spell

# Ability
StackAbilityBare = Ability

# Ability · $source
# Arguments: source
StackAbility = Ability · { $source }

# +$count more
# Arguments: count
StackMore = +{ $count } more

# The engine no longer offers that way of casting it.
#
# The same, one level in: the card is still castable and the *mode*
# picked out of `ChooseCastMode` is not, which is a different sentence
# because the card is still worth looking at.
CastModeWithdrawn = The engine no longer offers that way of casting it

# Mana pool
ManaPool = Mana pool

# Optional energy payment.
# Arguments: count
PayEnergy =
    { $count ->
        [one] Pay { $count } energy counter?
       *[other] Pay { $count } energy counters?
    }

# Singular proliferate selection.
# Arguments: count
NounProliferatePermanents =
    { $count ->
        [one] permanent to give one more counter of each kind
       *[other] permanents to give one more counter of each kind
    }

# A card a seat may not see.
LogACard = a card

# A face-down card a seat may not look at (CR 708.5).
LogAFaceDownCard = a face-down card

# A planeswalker attacked that the reading seat's view no longer shows.
LogAPlaneswalker = a planeswalker

# A battle attacked that the reading seat's view no longer shows.
LogABattle = a battle

# A target's share of the damage a spell on the stack divides, announced as
# it was cast (CR 601.2d), drawn beside that target.
# Arguments: amount
StackDividedDamage = { $amount } damage

# The last two names of a list, joined.
# Arguments: list, last
LogAnd = { $list } and { $last }

# The reading seat inside a list of winners, never first.
LogYouInList = you

# A line that happened more than once in a row. `$line` is the line, `$count`
# how many times.
# Arguments: line, count
LogRepeated = { $line } (×{ $count })

# The heading of the reading seat's own turn. `$turn` is the turn number.
# Arguments: player, turn
LogTurnYou = Turn { $turn } · your turn

# The heading of another seat's turn.
# Arguments: player, turn
LogTurn = Turn { $turn } · { $player }

# The reading seat took a mulligan.
# Arguments: player, unused_1, unused_2, unused_3, unused_4, unused_5, unused_6, you_subject
LogMulliganYou = { $you_subject } took a mulligan

# Another seat took a mulligan.
# Arguments: player
LogMulligan = { $player } took a mulligan

# The reading seat kept one card. `$count` is the count.
# Arguments: player, count, unused_2, unused_3, unused_4, unused_5, unused_6, you_subject
LogKeptCardsYou =
    { $count ->
        [one] { $you_subject } kept { $count } card
       *[other] { $you_subject } kept { $count } cards
    }

# Another seat kept one card.
# Arguments: player, count
LogKeptCards =
    { $count ->
        [one] { $player } kept { $count } card
       *[other] { $player } kept { $count } cards
    }

# The decision clock passed priority for the reading seat.
# Arguments: player, unused_1, unused_2, unused_3, unused_4, unused_5, unused_6, you_subject
LogTimedPassedYou = { $you_subject } ran out of time and passed

# The decision clock passed priority for another seat.
# Arguments: player
LogTimedPassed = { $player } ran out of time and passed

# The decision clock kept the reading seat's opening hand.
# Arguments: player, unused_1, unused_2, unused_3, unused_4, unused_5, unused_6, you_subject
LogTimedKeptYou = { $you_subject } ran out of time and kept your hand

# The decision clock kept another seat's opening hand.
# Arguments: player
LogTimedKept = { $player } ran out of time and kept their hand

# The decision clock declared no attackers for the reading seat.
# Arguments: player, unused_1, unused_2, unused_3, unused_4, unused_5, unused_6, you_subject
LogTimedNoAttackersYou = { $you_subject } ran out of time and did not attack

# The decision clock declared no attackers for another seat.
# Arguments: player
LogTimedNoAttackers = { $player } ran out of time and did not attack

# The decision clock declared no blockers for the reading seat.
# Arguments: player, unused_1, unused_2, unused_3, unused_4, unused_5, unused_6, you_subject
LogTimedNoBlockersYou = { $you_subject } ran out of time and did not block

# The decision clock declared no blockers for another seat.
# Arguments: player
LogTimedNoBlockers = { $player } ran out of time and did not block

# The decision clock said no for the reading seat.
# Arguments: player, unused_1, unused_2, unused_3, unused_4, unused_5, unused_6, you_subject
LogTimedDeclinedYou = { $you_subject } ran out of time and declined

# The decision clock said no for another seat.
# Arguments: player
LogTimedDeclined = { $player } ran out of time and declined

# The house chose for the reading seat when its clock ran out.
# Arguments: player, unused_1, unused_2, unused_3, unused_4, unused_5, unused_6, you_subject, you_object
LogTimedChosenYou = { $you_subject } ran out of time and the house chose for { $you_object }

# The house chose for another seat when its clock ran out.
# Arguments: player
LogTimedChosen = { $player } ran out of time and the house chose for them

# The house sat down at the reading seat's chair.
# Arguments: player, unused_1, unused_2, unused_3, unused_4, unused_5, unused_6, you_subject
LogStandInYou = { $you_subject } went away and the house took over your seat

# The house sat down at another seat's chair.
# Arguments: player
LogStandIn = { $player } went away and the house took over their seat

# The reading seat lost its connection; `$wait` is how long the table
# waits (m:ss) before the house takes the chair.
# Arguments: player, wait, unused_2, unused_3, unused_4, unused_5, unused_6, you_subject
LogConnectionLostYou = { $you_subject } lost the connection – the table waited { $wait } before the house would take over

# Another seat lost its connection; `$wait` as above.
# Arguments: player, wait
LogConnectionLost = { $player } lost the connection – waiting { $wait } for them to reconnect

# The reading seat lost its connection, and nobody else is at the
# table: the game is paused.
# Arguments: player, unused_1, unused_2, unused_3, unused_4, unused_5, unused_6, you_subject
LogConnectionLostPausedYou = { $you_subject } lost the connection – the game was paused until the connection was back

# Another seat lost its connection with nobody else at the table.
# Arguments: player
LogConnectionLostPaused = { $player } lost the connection – the game is paused until they reconnect

# The reading seat is back at its chair.
# Arguments: player, unused_1, unused_2, unused_3, unused_4, unused_5, unused_6, you_subject
LogReturnedYou = { $you_subject } came back
