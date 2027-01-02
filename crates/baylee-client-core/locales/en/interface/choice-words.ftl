# What an option does, as the rows of a chooser say it. A row begins with a
# large letter and the code sees to it, so a phrase here is written as it
# reads inside a row: "-1/-1, double strike".
# Two things one option does, or two facts about one shape.
# Arguments: first, second
OptionTogether = { $first }, { $second }
# The option takes a keyword away.
# Arguments: ability
OptionLoses = loses { $ability }
# Keywords as an option gives them.
AbilityBanding = banding
AbilityFlying = flying
AbilityFirstStrike = first strike
AbilityDoubleStrike = double strike
AbilityTrample = trample
AbilityHaste = haste
AbilityVigilance = vigilance
AbilityLifelink = lifelink
AbilityDeathtouch = deathtouch
AbilityMenace = menace
AbilityReach = reach
AbilityHexproof = hexproof
AbilityIndestructible = indestructible
AbilityShadow = shadow
AbilitySwampwalk = swampwalk
AbilityDefender = defender
# Arguments: amount
AbilityRampage = rampage { $amount }
AbilityProtectionWhite = protection from white
AbilityProtectionBlue = protection from blue
AbilityProtectionBlack = protection from black
AbilityProtectionRed = protection from red
AbilityProtectionGreen = protection from green
AbilityProtectionArtifacts = protection from artifacts
AbilityProtectionColorless = protection from colorless
# The colour is asked for next.
AbilityProtectionChosen = protection from the color of your choice
# Arguments: power, toughness
OptionBaseSize = base power and toughness { $power }/{ $toughness }
# Arguments: power
OptionBasePower = base power { $power }
# Arguments: toughness
OptionBaseToughness = base toughness { $toughness }
OptionTap = tap it
OptionUntap = untap it
# On what the ability targets. $counter is the counters' own name in the form
# $count takes.
# Arguments: count, counter
OptionPutCounters = put { $count } { $counter } on the target
# On the permanent whose ability it is.
# Arguments: count, counter
OptionPutCountersHere = put { $count } { $counter } on this permanent
# Arguments: count, counter
OptionRemoveCounters = remove { $count } { $counter } from this permanent
OptionDestroyEnchantments = destroy all enchantments
OptionDestroyNonwhiteEnchantments = destroy all nonwhite enchantments
OptionDestroyLands = destroy all lands
OptionDestroyCreatures = destroy all creatures
OptionDestroyGreenCreatures = destroy all green creatures
OptionDestroyWhiteCreatures = destroy all white creatures
# "Choose odd or even": the mana values the choice names, zero being even
# (CR 107.1). One card leaves itself out.
OptionDestroyOddCreatures = destroy all creatures with odd mana values
OptionDestroyEvenCreatures = destroy all creatures with even mana values
OptionDestroyOtherOddCreatures = destroy all other creatures with odd mana values
OptionDestroyOtherEvenCreatures = destroy all other creatures with even mana values
OptionExileOddCreatures = exile all creatures with odd mana values
OptionExileEvenCreatures = exile all creatures with even mana values
# What creatures attack is chosen anew (CR 508.7). With several, first which one
# is meant; then the planeswalker or battle it attacks, none being the player
# chosen before.
ReselectCreature = Which creature should attack something else? Choose one, or none to leave the rest as they are.
ReselectAttacked = What should it attack instead? Choose one of these, or none to have it attack the player.
# Damage.
# Arguments: count
OptionDamageAttackers = { $count } damage to each attacking creature
# Damage.
# Arguments: count
OptionDamageBlockers = { $count } damage to each blocking creature
# One word of a card's text is replaced by another of its kind.
OptionColorWord = change a color word
OptionLandTypeWord = change a basic land type
OptionToBattlefield = return it to the battlefield
OptionToHand = return it to its owner's hand
OptionToLibraryTop = put it on top of its owner's library
OptionToLibraryBottom = put it on the bottom of its owner's library
# $token is the token's name: Food, Treasure, Clue.
# Arguments: token
OptionCreateToken = create a { $token } token
# Arguments: amount
OptionScry = scry { $amount }
# Arguments: count
OptionEnergy = get { $count } energy
OptionPlayExiled = you may play the exiled card this turn
OptionRevealLand = reveal cards until you reveal a land card
OptionRevealNonland = reveal cards until you reveal a nonland card
# Prices. Each is a row of its own and is written as one.
OptionSacrificeLand = Sacrifice a land
OptionSacrificeFood = Sacrifice a Food
OptionSacrificeNonland = Sacrifice a nonland permanent
OptionSacrificeOtherNonland = Sacrifice another nonland permanent
OptionDiscardCreature = Discard a creature card
OptionDiscardNonland = Discard a nonland card
OptionSacrificePermanent = sacrifice a permanent
# Arguments: count
OptionDiscard =
    { $count ->
        [one] discard a card
       *[other] discard { $count } cards
    }
# Arguments: count
OptionDiscardRandom =
    { $count ->
        [one] discard a card at random
       *[other] discard { $count } cards at random
    }
# Arguments: count
OptionPayLife = pay { $count } life
# What a player accepts by paying none of the costs offered.
# Arguments: count
OptionLoseLife = lose { $count } life
# Arguments: count
OptionTakeDamage = take { $count } damage
# The player whose ability asks for the price draws, and not the one asked.
# Arguments: count
OptionControllerDraws =
    { $count ->
        [one] pay nothing: its controller draws a card
       *[other] pay nothing: its controller draws { $count } cards
    }
# Magmasaur: one damage for each counter it had. $counter is one of them.
# Arguments: counter
OptionErupt = sacrifice it: 1 damage per { $counter } to each player and each creature without flying
OptionSacrificeSelf = sacrifice it
OptionPayUpkeep = pay the cumulative upkeep
# Arguments: count
OptionHandToTop =
    { $count ->
        [one] put a card from your hand on top of your library
       *[other] put { $count } cards from your hand on top of your library
    }
# Arguments: count
OptionHandToBottom =
    { $count ->
        [one] put a card from your hand on the bottom of your library
       *[other] put { $count } cards from your hand on the bottom of your library
    }
# Counters something enters with: "1 menace counter".
# Arguments: count, counter
OptionWithCounters = { $count } { $counter }
# What each player may do, one row of two (Step Between Worlds).
OptionNothing = do nothing
OptionExileHand = exile your hand
OptionDiscardHand = discard your hand
OptionShuffleHandGraveyard = shuffle your hand and graveyard into your library
# Arguments: count
OptionDraw =
    { $count ->
        [one] draw a card
       *[other] draw { $count } cards
    }
# Wheel of Potential: the number is the energy paid for it.
OptionDrawPerEnergy = draw a card for each energy paid
# Imposing Grandeur.
OptionDrawCommander = draw cards equal to your commander's greatest mana value
# The names a card gives the sides of a choice, as its printing in each
# language has them where there is one.
SideKhans = Khans
SideDragons = Dragons
SideAbzan = Abzan
SideJeskai = Jeskai
SideMardu = Mardu
SideSultai = Sultai
SideTemur = Temur
SideWar = War
SidePeace = Peace
SideMoney = Money
SideFriends = Friends
SideSecrets = Secrets
SideFame = Fame
SideFortune = Fortune
SideSilence = Silence
SideSnitch = Snitch
SideBelieve = Believe
SideDoubt = Doubt
SideNcr = NCR
SideLegion = Legion
# Cumulative upkeep whose price is no mana (CR 702.24a). $price is what is
# done once for each $counter, an age counter.
# Arguments: price, counter
OptionPayUpkeepEach = pay the cumulative upkeep: { $price } per { $counter }
# Arguments: count, counter
OptionRemoveCountersTarget = remove { $count } { $counter } from the target
OptionTurnFaceUp = turn it face up
# Arguments: count, counter
OptionPutCountersOnIt = put { $count } { $counter } on it
# A side that is a creature of one color: "White Citizen".
# Arguments: color, creature
SideColoredCreature = { $color } { $creature }
OptionDestroyArtifacts = destroy all artifacts
OptionSacrificeNontokenCreature = sacrifice a nontoken creature
# What a player chooses for somebody else's card ("faces a villainous
# choice", CR 701.55), said to the player who chooses.
# Arguments: count
FacedControllerDraws =
    { $count ->
        [one] its controller draws a card
       *[other] its controller draws { $count } cards
    }
# Surveil (CR 701.25), told without the keyword.
# Arguments: count
FacedControllerSurveils =
    { $count ->
        [one] its controller looks at the top card of their library and may put it into their graveyard
       *[other] its controller looks at the top { $count } cards of their library and may put any of them into their graveyard
    }
# Arguments: count
FacedMillDamage =
    { $count ->
        [one] its controller mills a card: damage to you equal to its mana value
       *[other] its controller mills { $count } cards: damage to you equal to their total mana value
    }
# $counter is one of the counters that say how many cards.
# Arguments: counter
FacedMillLoseLife = its controller mills a card per { $counter }: lose life equal to their total mana value
FacedExileFreeCast = exile cards from your library up to a nonland card, which its controller may cast for free
# Arguments: count
FacedExileDamage =
    { $count ->
        [one] exile the top card of your library: damage to you equal to its mana value
       *[other] exile the top { $count } cards of your library: damage to you equal to their total mana value
    }
FacedControllerCastsFree = its controller may cast a spell from hand without paying its mana cost
# $kinds are subtypes, with a slash between them.
# Arguments: kinds
FacedControllerPutsFromHand = its controller may put a card from hand onto the battlefield ({ $kinds })
# Arguments: token
FacedControllerToken = its controller creates a { $token } token
# Arguments: token, count
FacedControllerTokens = its controller creates { $count } { $token } tokens
SideBrotherhood = Brotherhood
SideEnclave = Enclave
SideMirran = Mirran
SidePhyrexian = Phyrexian
SideNonAuraEnchantment = Non-Aura enchantment
# cards for the face-down pile: the player who makes the two piles is asked
# Arguments: count
NounCardsForFaceDownPile =
    { $count ->
        [one] card for the face-down pile (the rest are the face-up pile)
       *[other] cards for the face-down pile (the rest are the face-up pile)
    }
# An opponent chooses for the player who gets the cards (Steam Augury).
# Arguments: player
ChoosePileForHandOf = Choose a pile for { $player }'s hand; the other goes to their graveyard
# One row of a choice of two piles: nobody but its maker saw this one.
# Arguments: count
FaceDownPileRow =
    { $count ->
        [one] Face-down pile: { $count } card
       *[other] Face-down pile: { $count } cards
    }
# The row beside it; $cards are their names.
# Arguments: cards
FaceUpPileRow = Face-up pile: { $cards }
# What becomes of the pile chosen, by what the card does with it.
ChoosePileDestroyed = Choose the pile to be destroyed
ChoosePileSacrificed = Choose the pile to be sacrificed
ChoosePileExiled = Choose the pile to be exiled; the other goes onto the battlefield
ChooseOnePile = Choose one of the two piles
# A choice of cards for the hand whose other cards go to the graveyard (Dark
# Tutor: "put it into your hand or graveyard"); $selection is the plain line,
# "Choose up to 1 card to put into your hand".
# Arguments: selection
RestToYourGraveyard = { $selection }; what you don't choose goes to your graveyard
