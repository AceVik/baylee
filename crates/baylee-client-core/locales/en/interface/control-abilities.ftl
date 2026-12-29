# The badge on a controlled player's chip, for everybody.
# Arguments: player
ControlledBy = Controlled by { $player }

# The label over the hand while the table is shown from a controlled
# player's chair.
# Arguments: player
ControlHandOf = { $player }'s hand · under your control

# The hint on a controlled player's chip: what a press on it does.
# Arguments: player
ControlChipHint = Press to play from { $player }'s chair: their hand, mana and questions

# The hint on this seat's own chip while another chair is shown.
ControlChipHintBack = Press to go back to your own hand

# The hint on a turn whose player is controlled.
# Arguments: player, controller
ControlTurnOf = { $player }'s turn — controlled by { $controller }

# Settings: whether the table follows the player this seat decides for.
RowFollowControl = Follow the player you decide for

# Its help line.
HelpFollowControl = While you control another player (Mindslaver), the table shows that player's hand, mana and questions as one of their decisions arrives, and yours again as one of your own does. A chair you pick on its chip stays until the next decision. Off, the table stays where you put it.

# A device setting: lands on a touch screen
RowOneTapLands = Play lands with one tap

# Its help
HelpOneTapLands = On touch screens a tap on a land in your hand only selects it and a second tap plays it. With this on, the first tap plays it.

# The keymap: show the table from the next player you control.
ActCyclePerspective = Play from the next chair you control

# A replacement effect turns the affected face-down creature face up.
DamageTurnFaceUp = Turn face up before damage

# Compact fixed-payment guidance when temporary actions share the answer row.
GrantedPaymentHint = Produce mana or pass.

# Mana may be generated before choosing an optional amount to prevent damage.
# Arguments: amount
PrepareManaPayment = You may generate mana to prevent up to { $amount } damage. Pass to choose the amount.

# Arguments: min, max
PrepareVariableMana = You may generate mana. Pass to choose how much to pay ({ $min }–{ $max }).
# The hand zone in a source description.
SourceHand = hand

# The library zone in a source description.
SourceLibrary = library

# Incarnation still present in the game.
SourceCurrent = current

# Remembered incarnation that has left its zone.
SourceHistorical = earlier incarnation

# Secondary exact-incarnation label for otherwise similar rows.
# Arguments: version
SourceVersion = incarnation { $version }

# Publicly visible spell/ability reference count.
# Arguments: count
SourceReferences = { $count } on the stack

# Generic public label for a face-down source.
SourceFaceDown = Face-down source

# Short label for a hidden face on a card or stack entry.
CardFaceDown = Face-down

# No entitled identity is available for the offered source.
SourceUnknown = Unknown source

# Damage decision: `DamageCombat`.
DamageCombat = combat damage

# Damage decision: `DamageNoncombat`.
DamageNoncombat = noncombat damage

# Damage decision: `DamagePart`.
# Arguments: source, recipient, amount, kind
DamagePart = { $source } → { $recipient }: { $amount } ({ $kind })

# Damage decision: `DamageShield`.
# Arguments: remaining
DamageShield = Prevent the next damage; shield remaining: { $remaining }

# Damage replacement changes each indicated amount without prevention.
# Arguments: amount
DamageReplaceAmount = Set each indicated source's damage to each recipient to { $amount }; this is not prevention

# Damage replacement multiplies each indicated positive amount without prevention.
# Arguments: factor
DamageMultiplyAmount = Multiply each indicated damage amount by { $factor }; this is not prevention

# Damage replacement increases each indicated source's positive damage to each recipient without prevention.
# Arguments: extra
DamageAddAmount = Add { $extra } to each indicated source's damage to each recipient; this is not prevention

# Reflection adds damage from an exact source to a named player.
# Arguments: player
DamageReflect = This effect's source also deals the indicated damage to { $player }

# A shield counter is spent to prevent this event's damage.
DamageShieldCounter = Remove one shield counter and prevent this event's damage

# Damage decision: `DamageEventShield`.
# Arguments: remaining
DamageEventShield = Prevent this event’s damage; remaining: { $remaining }; excess expires

# Damage decision: `DamagePreventAll`.
DamagePreventAll = Prevent all indicated damage

# Damage decision: `DamagePreventCombat`.
DamagePreventCombat = Prevent all indicated combat damage

# Damage decision: `DamageProtection`.
DamageProtection = Protection prevents the indicated damage

# Damage decision: `DamageRedirect`.
# Arguments: recipient
DamageRedirect = Redirect the damage to { $recipient }

# Finite redirection names its recipient and remaining capacity.
# Arguments: recipient, remaining
DamageRedirectNext = Redirect damage to { $recipient }; remaining: { $remaining }

# Damage decision: `DamageCounter`.
# Arguments: counter, remaining
DamageCounter = Remove one { $counter } counter and try to prevent 1 damage; counters remaining: { $remaining }

# Damage decision: `DamageSourceShield`.
# Arguments: source, amount
DamageSourceShield = Use the shield against { $source }; leave { $amount } damage unprevented

# Damage decision: `DamageShieldLife`.
# Arguments: player
DamageShieldLife = ; { $player } gains life equal to the damage prevented

# Prevention assigned to one damage part.
# Arguments: part, count, max
PreventionShare = { $part } — prevent { $count } of at most { $max }

# Damage assigned to redirection rather than prevention.
# Arguments: part, count, max
RedirectionShare = { $part } — redirect { $count } of at most { $max }

# Damage decision: `DamageRule`.
DamageRule = Rule effect

# Explicitly unpreventable damage in a replacement decision.
DamageUnpreventable = ; damage cannot be prevented

# Counter removal allocation can still consume counters without preventing damage.
# Arguments: count, remaining
AllocateDamageCounters =
    Distribute { $count } { $count ->
        [one] counter removal
       *[other] counter removals
    } — { $remaining } remaining. Select a source and enter its share.

# A counter-removal share, distinct from guaranteed prevention.
# Arguments: part, count, max
DamageCounterShare =
    { $part } — apply { $count } { $count ->
        [one] counter removal
       *[other] counter removals
    } (maximum { $max })

# Exact prevention budget and its still unassigned portion.
# Arguments: count, remaining
AllocatePrevention = Distribute { $count } prevention — { $remaining } remaining. Select a source and enter its share.

# Exact redirection budget and its still unassigned portion.
# Arguments: count, remaining
AllocateRedirection = Redirect { $count } damage — { $remaining } remaining. Select a source and enter its share.

# A payment window with no fixed amount owed.
OptionalPayment = Optional payment

# Waiting
JustWaiting = Waiting

# Keep this hand? (the next mulligan is free)
MulliganFree = Keep this hand? (the next mulligan is free)

# Keep this hand? ($count taken)
# Arguments: count
MulliganTaken = Keep this hand? ({ $count } taken)

# Keep or mulligan, with what keeping costs (CR 103.5): the mulligans this
# seat has taken, and the cards keeping this hand puts on the bottom.
# Arguments: taken, count
MulliganKeepBottom =
    { $count ->
        [0] Keep this hand? Mulligans: { $taken } · keep: no card to the bottom
        [one] Keep this hand? Mulligans: { $taken } · keep: { $count } card to the bottom
       *[other] Keep this hand? Mulligans: { $taken } · keep: { $count } cards to the bottom
    }

# After the keep line, when the next mulligan costs nothing.
MulliganNextFree = · next mulligan free

# After the keep line, when the next mulligan puts one more card on the bottom.
MulliganNextCosts = · next mulligan +1 card

# Put $count card on the bottom
# Arguments: count
PutOnBottom =
    { $count ->
        [one] Put { $count } card on the bottom
       *[other] Put { $count } cards on the bottom
    }

# Declare attackers
DeclareAttackers = Declare attackers

# Declare blockers
DeclareBlockers = Declare blockers

# Discard $count card
# Arguments: count
DiscardCards =
    { $count ->
        [one] Discard { $count } card
       *[other] Discard { $count } cards
    }

# Legend rule: keep one
LegendRule = Legend rule: keep one

# A private library inspection is acknowledged without choosing a card.
InspectLibrary = Inspect the library cards, then confirm without selecting any.

# Instructions for the optional reveal-or-choose action.
BeholdInstructions = Choose a matching permanent you control or reveal a matching card from your hand.
BeholdOptionalInstructions = Choose a matching permanent you control or reveal a matching card from your hand. Confirm without a selection to decline.
# Arguments: mana
BeholdOrPayInstructions = Choose a matching permanent you control or reveal a matching card from your hand. Confirm without a selection to pay an additional { $mana } instead.

# Private hand inspection.
InspectHand = Look at the hand, then confirm when finished

# Left: $cards — the "left" pile's row of a Raging River label
# Arguments: cards
RiverLeftRow = Left: { $cards }

# Right: $cards — the "right" pile's row of a Raging River label
# Arguments: cards
RiverRightRow = Right: { $cards }

# Convoke or waterbend: tap permanents to help pay.
#
# Neutral, because the question does not say which keyword asked it:
# both arrive as `TargetPrompt::Convoke`, and they tap different things
# (CR 702.51a creatures, CR 701.67a artifacts and creatures). The
# permanents it may tap are the lit ones, and naming a type here was
# wrong for one of the two.
TapToHelpPay = Tap permanents to help pay — each pays for one

# Delve: exile cards from your graveyard to help pay
DelveToHelpPay = Exile cards from your graveyard to help pay — each pays for one

# Crew N: tap creatures with total power $power or more
# Arguments: power
CrewWithPower = Crew { $power }: tap any number of your other untapped creatures with total power { $power } or more

# Saddle N: pay by tapping creatures with enough effective power.
# Arguments: power
SaddleWithPower = Saddle { $power }: tap any number of your other untapped creatures with total power { $power } or more

# A cost paid by tapping creatures with total power $power or more (teamwork N).
# Arguments: power
TapWithPower = Tap any number of your untapped creatures with total power { $power } or more

# Beside that question: the total power of the creatures chosen so far, and the total they have to reach.
# Arguments: have, need
PowerTally = Total power chosen: { $have } of { $need }

# Collect evidence N (CR 701.59a): exile cards from your graveyard with total mana value $mv or greater.
# Arguments: mv
CollectEvidenceWithManaValue = Collect evidence { $mv }: exile any number of cards with total mana value { $mv } or greater from your graveyard

# A price counted in mana symbols (Baron Helmut Zemo): $need or more of them, all of one $color, on the cards exiled; $have are chosen so far. The color comes in small letters.
# Arguments: need, color, have
ExileForSymbols = Exile cards from your graveyard with { $need } or more { $color } mana symbols among them (chosen: { $have } of { $need })

# The same price above the cards to choose from: $have of the $need symbols are chosen. The color comes in small letters.
# Arguments: have, need, color
SymbolsTally = { $have } of { $need } { $color } mana symbols

# On the button that sends the answer, while the chosen cards have too few symbols.
# Arguments: missing
SymbolsMissing =
    { $missing ->
        [one] { $missing } more symbol
       *[other] { $missing } more symbols
    }

# Above the cards to choose from, for a price that sums mana values (collect evidence).
# Arguments: have, need
ManaValueTally = Total mana value chosen: { $have } of { $need }

# On the button that sends the answer, while any other sum is not reached (power, mana value).
# Arguments: missing
TotalMissing = { $missing } more needed

# Identifies the current target before asking whether to change it.
# Arguments: position, total, target, question
RetargetContext = Target { $position } of { $total }: { $target }. { $question }

# A target question that comes once for each player or opponent ("for each
# opponent, up to one target creature that player controls") and the one it is
# about now: only what this player has may be chosen. Not to be read like
# `ForPlayer`, which says for whom you decide.
# Arguments: player, question
TargetForPlayer = { $question } (only { $player }'s)

# Identifies the original target without repeating selection instructions.
# Arguments: position, total, target
RetargetOriginal = Previous target { $position } of { $total }: { $target }

# A former object target may no longer be visible in the current view.
PreviousTarget = previous target

# Confirm an optional retarget with no selected replacement.
KeepCurrentTarget = Keep current target

# Confirm a selected replacement target.
ChangeTarget = Change target

# The shelf's question while a copy's targets are asked one by one and
# this one may be kept. `$position` of `$total`.
# Arguments: position, total
RetargetKeepOrChange = Target { $position } of { $total }: keep it, or choose a new one

# The same, for a target that may not be kept (another target of the
# copy already holds it, or the engine asks for a new one).
# Arguments: position, total
RetargetMustChange = Target { $position } of { $total }: choose a new one

# Keep this target and every later one of the copy that may be kept;
# `$count` is how many that is at most, this one included.
# Arguments: count
KeepRemainingTargets = Keep all remaining ({ $count })

# Keep the current targets of this copy and of every later copy the same
# trigger makes (storm, replicate): one press for the whole batch of copies.
KeepTargetsForAllCopies = Keep for all copies

# Under the name chooser's box while no name is chosen.
NameChooserHint = Type a name, then click it or press Enter.

# Under the name chooser's box: which name is chosen, and how it is sent.
# Arguments: name
NameChosenHint = “{ $name }” is chosen: press Enter, or click it, to name it.

# One target's share of damage divided as the player chooses (Fury).
# Arguments: position, total, remaining, min, max
DamageShare = Damage to target { $position } of { $total }, { $remaining } left to divide ({ $min }–{ $max })

# One target's share of prevented damage divided as the player chooses (Remedy).
# Arguments: position, total, remaining, min, max
DividedShieldShare = Damage prevented for target { $position } of { $total }, { $remaining } left to divide ({ $min }–{ $max })

# Replicate $cost: pay it how many times? ($min–$max)
# Arguments: cost, min, max
ReplicateHowOften = Replicate { $cost }: pay it how many times? ({ $min }–{ $max })

# Multikicker $cost: pay it how many times? ($min–$max)
# Arguments: cost, min, max
MultikickerHowOften = Multikicker { $cost }: pay it how many times? ({ $min }–{ $max })

# Squad $price: pay it how many times? ($min–$max)
# Arguments: price, min, max
SquadHowOften = Squad { $price }: pay it how many times? ({ $min }–{ $max })

# Arguments: price
BuybackAsk = Buyback: { $price }? The spell comes back to your hand as it resolves.

# Pay one specific kicker cost of a spell with more than one kicker cost.
# Arguments: price
KickerOptionAsk = Pay kicker cost { $price }?

BargainAsk = Bargain: sacrifice an artifact, enchantment, or token?

# Offspring question (CR 702.175a).
# Arguments: price
OffspringAsk = Offspring: { $price }? Create a 1/1 token copy when it enters.

# Casualty question (CR 702.153a).
# Arguments: power
CasualtyAsk = Casualty { $power }: sacrifice a creature with power { $power } or greater to copy this spell?

# Conspire question (CR 702.78a).
ConspireAsk = Conspire: tap two matching untapped creatures to copy this spell?

# Tribute question (CR 702.104a).
# Arguments: count, counter
TributeAsk = Tribute { $count }: put { $count } { $counter } on it as it enters?

# Gift a card question (CR 702.174a).
GiftAskCard = Gift a card: promise an opponent a card?

# Gift a Food question (CR 702.174a).
GiftAskFood = Gift a Food: promise an opponent a Food token?

# Gift a tapped Fish question (CR 702.174a).
GiftAskTappedFish = Gift a tapped Fish: promise an opponent a tapped 1/1 blue Fish token?

# Gift a Treasure question (CR 702.174a).
GiftAskTreasure = Gift a Treasure: promise an opponent a Treasure token?

# Gift an Octopus question (CR 702.174a).
GiftAskOctopus = Gift an Octopus: promise an opponent an 8/8 blue Octopus token?

# Gift an extra turn question (CR 702.174a).
GiftAskExtraTurn = Gift an extra turn: promise an opponent an extra turn?

# Combat damage as though unblocked question (CR 510.1c).
AssignDamageAsThoughUnblocked = Assign combat damage as though unblocked? If the defender left combat, this assigns no damage.

# Endure N question (CR 701.63a).
# Arguments: count
EndureAsk =
    { $count ->
        [one] Endure 1: put a +1/+1 counter on it instead of creating a 1/1 white Spirit token?
       *[other] Endure { $count }: put { $count } +1/+1 counters on it instead of creating a { $count }/{ $count } white Spirit token?
    }
