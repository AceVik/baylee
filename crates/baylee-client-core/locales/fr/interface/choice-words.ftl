OptionTogether = { $first }, { $second }
OptionLoses = Perd : { $ability }
AbilityBanding = regroupement
AbilityFlying = vol
AbilityFirstStrike = initiative
AbilityDoubleStrike = double initiative
AbilityTrample = piétinement
AbilityHaste = célérité
AbilityVigilance = vigilance
AbilityLifelink = lien de vie
AbilityDeathtouch = contact mortel
AbilityMenace = menace
AbilityReach = portée
AbilityHexproof = défense talismanique
AbilityIndestructible = indestructible
AbilityShadow = distorsion
AbilitySwampwalk = traversée des marais
AbilityDefender = défenseur
AbilityRampage = sauvagerie { $amount }
AbilityProtectionWhite = protection contre le blanc
AbilityProtectionBlue = protection contre le bleu
AbilityProtectionBlack = protection contre le noir
AbilityProtectionRed = protection contre le rouge
AbilityProtectionGreen = protection contre le vert
AbilityProtectionArtifacts = protection contre les artefacts
AbilityProtectionColorless = protection contre l’incolore
AbilityProtectionChosen = protection contre la couleur de votre choix
OptionBaseSize = Force et endurance de base { $power }/{ $toughness }
OptionBasePower = Force de base { $power }
OptionBaseToughness = Endurance de base { $toughness }
OptionTap = Engager
OptionUntap = Dégager
OptionPutCounters = Mettre { $count } { $counter }
OptionRemoveCounters = Retirer { $count } { $counter }
OptionDestroyEnchantments = Détruire tous les enchantements
OptionDestroyNonwhiteEnchantments = Détruire tous les enchantements non-blancs
OptionDestroyLands = Détruire tous les terrains
OptionDestroyCreatures = Détruire toutes les créatures
OptionDestroyGreenCreatures = Détruire toutes les créatures vertes
OptionDestroyWhiteCreatures = Détruire toutes les créatures blanches
OptionDamageAttackers = { $amount } blessures à chaque créature attaquante
OptionDamageBlockers = { $amount } blessures à chaque créature bloqueuse
OptionColorWord = Changer un mot de couleur
OptionLandTypeWord = Changer un type de terrain de base
OptionToBattlefield = Renvoyer sur le champ de bataille
OptionToHand = Renvoyer dans la main de son propriétaire
OptionToLibraryTop = Mettre au-dessus de la bibliothèque de son propriétaire
OptionToLibraryBottom = Mettre au-dessous de la bibliothèque de son propriétaire
OptionCreateToken = Créer un jeton { $token }
OptionEnergy = Obtenir { $amount } énergie
OptionPlayExiled = Vous pouvez jouer la carte exilée ce tour-ci
OptionRevealLand = Révéler des cartes jusqu’à une carte de terrain
OptionRevealNonland = Révéler des cartes jusqu’à une carte non-terrain
OptionSacrificeLand = Sacrifier un terrain
OptionSacrificeFood = Sacrifier une Nourriture
OptionSacrificeNonland = Sacrifier un permanent non-terrain
OptionSacrificeOtherNonland = Sacrifier un autre permanent non-terrain
OptionDiscardCreature = Se défausser d’une carte de créature
OptionDiscardNonland = Se défausser d’une carte non-terrain
OptionLoseLife = Perdre { $amount } points de vie
OptionTakeDamage = Subir { $amount } blessures
OptionPayNothing = Ne rien payer
OptionErupt = La sacrifier : autant de blessures que ses { $counter } à chaque créature sans le vol et à chaque joueur
OptionSacrificeSelf = Sacrifier
# Arguments: count
OptionHandToTop =
    { $count ->
        [one] Mettre une carte de votre main au-dessus de votre bibliothèque
       *[other] Mettre { $count } cartes de votre main au-dessus de votre bibliothèque
    }
# Arguments: count
OptionHandToBottom =
    { $count ->
        [one] Mettre une carte de votre main au-dessous de votre bibliothèque
       *[other] Mettre { $count } cartes de votre main au-dessous de votre bibliothèque
    }
# Counters something enters with: "1 menace counter".
# Arguments: count, counter
OptionWithCounters = { $count } { $counter }
