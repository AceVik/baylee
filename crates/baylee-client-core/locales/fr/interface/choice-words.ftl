OptionTogether = { $first }, { $second }
OptionLoses = perd : { $ability }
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
OptionBaseSize = force et endurance de base { $power }/{ $toughness }
OptionBasePower = force de base { $power }
OptionBaseToughness = endurance de base { $toughness }
OptionTap = engager
OptionUntap = dégager
OptionPutCounters = mettre { $count } { $counter } sur la cible
OptionPutCountersHere = mettre { $count } { $counter } sur ce permanent
OptionRemoveCounters = retirer { $count } { $counter } de ce permanent
OptionDestroyEnchantments = détruire tous les enchantements
OptionDestroyNonwhiteEnchantments = détruire tous les enchantements non-blancs
OptionDestroyLands = détruire tous les terrains
OptionDestroyCreatures = détruire toutes les créatures
OptionDestroyGreenCreatures = détruire toutes les créatures vertes
OptionDestroyWhiteCreatures = détruire toutes les créatures blanches
OptionDestroyOddCreatures = détruire toutes les créatures de valeur de mana impaire
OptionDestroyEvenCreatures = détruire toutes les créatures de valeur de mana paire
OptionDestroyOtherOddCreatures = détruire toutes les autres créatures de valeur de mana impaire
OptionDestroyOtherEvenCreatures = détruire toutes les autres créatures de valeur de mana paire
OptionExileOddCreatures = exiler toutes les créatures de valeur de mana impaire
OptionExileEvenCreatures = exiler toutes les créatures de valeur de mana paire
ReselectCreature = Quelle créature doit attaquer autre chose ? Choisissez-en une, ou aucune pour laisser les autres telles quelles.
ReselectAttacked = Que doit-elle attaquer à la place ? Choisissez l’un d’eux, ou aucun pour qu’elle attaque le joueur.
OptionDamageAttackers =
    { $count ->
        [one] { $count } blessure à chaque créature attaquante
       *[other] { $count } blessures à chaque créature attaquante
    }
OptionDamageBlockers =
    { $count ->
        [one] { $count } blessure à chaque créature bloqueuse
       *[other] { $count } blessures à chaque créature bloqueuse
    }
OptionColorWord = changer un mot de couleur
OptionLandTypeWord = changer un type de terrain de base
OptionToBattlefield = renvoyer sur le champ de bataille
OptionToHand = renvoyer dans la main de son propriétaire
OptionToLibraryTop = mettre au-dessus de la bibliothèque de son propriétaire
OptionToLibraryBottom = mettre au-dessous de la bibliothèque de son propriétaire
OptionCreateToken = créer un jeton { $token }
OptionScry = regard { $amount }
OptionEnergy =
    { $count ->
        [one] gagner { $count } marqueur « énergie »
       *[other] gagner { $count } marqueurs « énergie »
    }
OptionPlayExiled = pouvoir jouer la carte exilée ce tour-ci
OptionRevealLand = révéler des cartes jusqu’à révéler une carte de terrain
OptionRevealNonland = révéler des cartes jusqu’à révéler une carte non-terrain
OptionSacrificeLand = Sacrifier un terrain
OptionSacrificeFood = Sacrifier une Nourriture
OptionSacrificeNonland = Sacrifier un permanent non-terrain
OptionSacrificeOtherNonland = Sacrifier un autre permanent non-terrain
OptionDiscardCreature = Se défausser d’une carte de créature
OptionDiscardNonland = Se défausser d’une carte non-terrain
OptionSacrificePermanent = sacrifier un permanent
OptionDiscard =
    { $count ->
        [one] se défausser d’une carte
       *[other] se défausser de { $count } cartes
    }
OptionDiscardRandom =
    { $count ->
        [one] se défausser d’une carte au hasard
       *[other] se défausser de { $count } cartes au hasard
    }
OptionPayLife =
    { $count ->
        [one] payer { $count } point de vie
       *[other] payer { $count } points de vie
    }
OptionLoseLife =
    { $count ->
        [one] perdre { $count } point de vie
       *[other] perdre { $count } points de vie
    }
OptionTakeDamage =
    { $count ->
        [one] subir { $count } blessure
       *[other] subir { $count } blessures
    }
OptionControllerDraws =
    { $count ->
        [one] ne rien payer : son contrôleur pioche une carte
       *[other] ne rien payer : son contrôleur pioche { $count } cartes
    }
OptionErupt = sacrifier : 1 blessure par { $counter } à chaque joueur et à chaque créature sans le vol
OptionSacrificeSelf = sacrifier
OptionPayUpkeep = payer l’entretien cumulatif
OptionHandToTop =
    { $count ->
        [one] mettre une carte de votre main au-dessus de votre bibliothèque
       *[other] mettre { $count } cartes de votre main au-dessus de votre bibliothèque
    }
OptionHandToBottom =
    { $count ->
        [one] mettre une carte de votre main au-dessous de votre bibliothèque
       *[other] mettre { $count } cartes de votre main au-dessous de votre bibliothèque
    }
OptionWithCounters = { $count } { $counter }
OptionNothing = ne rien faire
OptionExileHand = exiler votre main
OptionDiscardHand = vous défausser de votre main
OptionShuffleHandGraveyard = mélanger votre main et votre cimetière dans votre bibliothèque
OptionDraw =
    { $count ->
        [one] piocher une carte
       *[other] piocher { $count } cartes
    }
OptionDrawPerEnergy = piocher une carte par énergie payée
OptionDrawCommander = piocher autant de cartes que la plus grande valeur de mana de votre commander
SideKhans = Khans
SideDragons = Dragons
SideAbzan = Abzan
SideJeskai = Jeskaï
SideMardu = Mardu
SideSultai = Sultaï
SideTemur = Temur
SideWar = Guerre
SidePeace = Paix
SideMoney = Argent
SideFriends = Amis
SideSecrets = Secrets
SideFame = Célébrité
SideFortune = Fortune
SideSilence = Silence
SideSnitch = Mouchardage
SideBelieve = Croire
SideDoubt = Douter
SideNcr = RNC
SideLegion = Légion
OptionPayUpkeepEach = payer l’entretien cumulatif : { $price } par { $counter }
OptionRemoveCountersTarget = retirer { $count } { $counter } de la cible
OptionTurnFaceUp = la retourner face visible
OptionPutCountersOnIt = mettre { $count } { $counter } sur elle
SideColoredCreature = { $creature } ({ $color })
OptionDestroyArtifacts = détruire tous les artefacts
OptionSacrificeNontokenCreature = sacrifier une créature non-jeton
FacedControllerDraws =
    { $count ->
        [one] son contrôleur pioche une carte
       *[other] son contrôleur pioche { $count } cartes
    }
FacedControllerSurveils =
    { $count ->
        [one] son contrôleur regarde sa carte du dessus et peut la mettre dans son cimetière
       *[other] son contrôleur regarde ses { $count } cartes du dessus et peut en mettre dans son cimetière
    }
FacedMillDamage =
    { $count ->
        [one] son contrôleur meule une carte : blessures pour vous égales à sa valeur de mana
       *[other] son contrôleur meule { $count } cartes : blessures pour vous égales à leur valeur de mana totale
    }
FacedMillLoseLife = son contrôleur meule une carte par { $counter } : perdre leur valeur de mana totale en points de vie
FacedExileFreeCast = exiler des cartes de votre bibliothèque jusqu’à une non-terrain, que son contrôleur peut lancer sans payer
FacedExileDamage =
    { $count ->
        [one] exiler la carte du dessus de votre bibliothèque : blessures pour vous égales à sa valeur de mana
       *[other] exiler les { $count } cartes du dessus de votre bibliothèque : leur valeur de mana totale en blessures pour vous
    }
FacedControllerCastsFree = son contrôleur peut lancer un sort de sa main sans payer son coût de mana
FacedControllerPutsFromHand = son contrôleur peut mettre une carte de sa main sur le champ de bataille ({ $kinds })
FacedControllerToken = son contrôleur crée un jeton { $token }
FacedControllerTokens = son contrôleur crée { $count } jetons { $token }
SideBrotherhood = Confrérie
SideEnclave = Enclave
SideMirran = Mirran
SidePhyrexian = Phyrexian
SideNonAuraEnchantment = Enchantement non-aura
NounCardsForFaceDownPile =
    { $count ->
        [one] carte pour la pile face cachée (le reste forme la pile face visible)
       *[other] cartes pour la pile face cachée (le reste forme la pile face visible)
    }
ChoosePileForHandOf = Choisissez une pile pour la main de { $player } ; l’autre va dans son cimetière
FaceDownPileRow =
    { $count ->
        [one] Pile face cachée : { $count } carte
       *[other] Pile face cachée : { $count } cartes
    }
FaceUpPileRow = Pile face visible : { $cards }
ChoosePileDestroyed = Choisissez la pile qui sera détruite
ChoosePileSacrificed = Choisissez la pile qui sera sacrifiée
ChoosePileExiled = Choisissez la pile qui sera exilée ; l’autre va sur le champ de bataille
ChooseOnePile = Choisissez une des deux piles
RestToYourGraveyard = { $selection } ; ce que vous ne choisissez pas va dans votre cimetière
