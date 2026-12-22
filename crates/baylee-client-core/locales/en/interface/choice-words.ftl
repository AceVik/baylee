# Two things one option does, or two facts about one shape: "-1/-1, double strike".
# Arguments: first, second
OptionTogether = { $first }, { $second }
# The option takes a keyword away.
# Arguments: ability
OptionLoses = Loses { $ability }
# Keywords as an option gives them, in the middle of a sentence.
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
OptionBaseSize = Base power and toughness { $power }/{ $toughness }
# Arguments: power
OptionBasePower = Base power { $power }
# Arguments: toughness
OptionBaseToughness = Base toughness { $toughness }
OptionTap = Tap it
OptionUntap = Untap it
# $counter is the counters' own name in the form $count takes.
# Arguments: count, counter
OptionPutCounters = Put { $count } { $counter } on it
# Arguments: count, counter
OptionRemoveCounters = Remove { $count } { $counter } from it
OptionDestroyEnchantments = Destroy all enchantments
OptionDestroyNonwhiteEnchantments = Destroy all nonwhite enchantments
OptionDestroyLands = Destroy all lands
OptionDestroyCreatures = Destroy all creatures
OptionDestroyGreenCreatures = Destroy all green creatures
OptionDestroyWhiteCreatures = Destroy all white creatures
# Arguments: amount
OptionDamageAttackers = { $amount } damage to each attacking creature
# Arguments: amount
OptionDamageBlockers = { $amount } damage to each blocking creature
# One word of a card's text is replaced by another of its kind.
OptionColorWord = Change a color word
OptionLandTypeWord = Change a basic land type
OptionToBattlefield = Return it to the battlefield
OptionToHand = Return it to its owner's hand
OptionToLibraryTop = Put it on top of its owner's library
OptionToLibraryBottom = Put it on the bottom of its owner's library
# $token is the token's name: Food, Treasure, Clue.
# Arguments: token
OptionCreateToken = Create a { $token } token
# Arguments: amount
OptionEnergy = Get { $amount } energy
OptionPlayExiled = You may play the exiled card this turn
OptionRevealLand = Reveal cards until a land card
OptionRevealNonland = Reveal cards until a nonland card
OptionSacrificeLand = Sacrifice a land
OptionSacrificeFood = Sacrifice a Food
OptionSacrificeNonland = Sacrifice a nonland permanent
OptionSacrificeOtherNonland = Sacrifice another nonland permanent
OptionDiscardCreature = Discard a creature card
OptionDiscardNonland = Discard a nonland card
# What a player accepts by paying none of the costs offered.
# Arguments: amount
OptionLoseLife = Lose { $amount } life
# Arguments: amount
OptionTakeDamage = Take { $amount } damage
OptionPayNothing = Pay nothing
# Magmasaur: $counter are the counters the damage counts.
# Arguments: counter
OptionErupt = Sacrifice it: damage equal to its { $counter } to each creature without flying and each player
OptionSacrificeSelf = Sacrifice it
# Arguments: count
OptionHandToTop =
    { $count ->
        [one] Put a card from your hand on top of your library
       *[other] Put { $count } cards from your hand on top of your library
    }
# Arguments: count
OptionHandToBottom =
    { $count ->
        [one] Put a card from your hand on the bottom of your library
       *[other] Put { $count } cards from your hand on the bottom of your library
    }
# Counters something enters with: "1 menace counter".
# Arguments: count, counter
OptionWithCounters = { $count } { $counter }
