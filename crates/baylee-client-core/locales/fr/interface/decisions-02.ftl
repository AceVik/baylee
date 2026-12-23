NounCardsToHand =
    { $count ->
        [one] carte à mettre dans votre main
       *[other] cartes à mettre dans votre main
    }
NounCardsToHandOf =
    { $count ->
        [one] carte à mettre dans la main de { $player }
       *[other] cartes à mettre dans la main de { $player }
    }
NounCardsToBottom =
    { $count ->
        [one] carte à mettre au-dessous de votre bibliothèque
       *[other] cartes à mettre au-dessous de votre bibliothèque
    }
NounCardsFromLibraryOf =
    { $count ->
        [one] carte de la bibliothèque de { $player }
       *[other] cartes de la bibliothèque de { $player }
    }
NounCardsFromLibraryOrGraveyardOf =
    { $count ->
        [one] carte de la bibliothèque ou du cimetière de { $player }
       *[other] cartes de la bibliothèque ou du cimetière de { $player }
    }
NounCardsToTopOf =
    { $count ->
        [one] carte à mettre au-dessus de la bibliothèque de { $player }
       *[other] cartes à mettre au-dessus de la bibliothèque de { $player }
    }
NounCardsToBottomOf =
    { $count ->
        [one] carte à mettre au-dessous de la bibliothèque de { $player }
       *[other] cartes à mettre au-dessous de la bibliothèque de { $player }
    }
NounCardsToPlay =
    { $count ->
        [one] carte que vous pouvez jouer ce tour-ci
       *[other] cartes que vous pouvez jouer ce tour-ci
    }
NounCardsToBattlefield =
    { $count ->
        [one] carte à mettre sur le champ de bataille
       *[other] cartes à mettre sur le champ de bataille
    }
NounCardsToGraveyard =
    { $count ->
        [one] carte à mettre dans le cimetière de son propriétaire
       *[other] cartes à mettre dans le cimetière de leur propriétaire
    }
NounCardsForFirstPile =
    { $count ->
        [one] carte pour la première pile (le reste forme la seconde)
       *[other] cartes pour la première pile (le reste forme la seconde)
    }
NounCardsFromGraveyard =
    { $count ->
        [one] carte de votre cimetière, ou aucune pour chercher dans votre bibliothèque
       *[other] cartes de votre cimetière, ou aucune pour chercher dans votre bibliothèque
    }
NounCardsOutside =
    { $count ->
        [one] carte en dehors de la partie
       *[other] cartes en dehors de la partie
    }
NounPermanentsToSacrifice =
    { $count ->
        [one] permanent à sacrifier
       *[other] permanents à sacrifier
    }
NounLandsToRemoveCounters =
    { $count ->
        [one] terrain dont retirer des marqueurs
       *[other] terrains dont retirer des marqueurs
    }
NounLandsToKeep =
    { $count ->
        [one] terrain à garder
       *[other] terrains à garder
    }
NounCreaturesToKeep =
    { $count ->
        [one] créature à garder
       *[other] créatures à garder
    }
NounPermanentsToKeep =
    { $count ->
        [one] permanent à garder
       *[other] permanents à garder
    }
NounCardsToKeep =
    { $count ->
        [one] carte en main à garder
       *[other] cartes en main à garder
    }
NounCardsToDiscard =
    { $count ->
        [one] carte à défausser
       *[other] cartes à défausser
    }
NounPermanentsToTap =
    { $count ->
        [one] permanent dégagé à engager
       *[other] permanents dégagés à engager
    }
NounPermanentsToReturn =
    { $count ->
        [one] permanent à renvoyer dans la main de son propriétaire
       *[other] permanents à renvoyer dans la main de leur propriétaire
    }
NounCardsToExile =
    { $count ->
        [one] carte à exiler de votre cimetière
       *[other] cartes à exiler de votre cimetière
    }
NounPermanentsToRemoveCounter =
    { $count ->
        [one] permanent dont retirer un marqueur
       *[other] permanents dont retirer des marqueurs
    }
NounPermanentsToLeaveTapped =
    { $count ->
        [one] permanent à laisser engagé
       *[other] permanents à laisser engagés
    }
NounNewHostsFor =
    { $count ->
        [one] objet que { $aura } doit enchanter
       *[other] objets que { $aura } doit enchanter
    }
NounTheAura = l’aura
NounPermanentsToCopy =
    { $count ->
        [one] permanent à copier
       *[other] permanents à copier
    }
NounPermanentsToUntap =
    { $count ->
        [one] permanent à dégager
       *[other] permanents à dégager
    }
NounDiscardsToReveal =
    { $count ->
        [one] carte défaussée à révéler avec Nephalia Academy (les autres restent cachées)
       *[other] cartes défaussées à révéler avec Nephalia Academy (les autres restent cachées)
    }
NounCardsToReveal =
    { $count ->
        [one] carte à révéler
       *[other] cartes à révéler
    }
NounCardsToAmplify =
    { $count ->
        [one] carte à révéler pour l’amplification
       *[other] cartes à révéler pour l’amplification
    }
NounCreaturesToDevour =
    { $count ->
        [one] créature à dévorer
       *[other] créatures à dévorer
    }
NounCardsToManifest =
    { $count ->
        [one] carte à manifester
       *[other] cartes à manifester
    }
NounCreaturesForRingBearer =
    { $count ->
        [one] créature comme porteur de votre Anneau
       *[other] créatures comme porteur de votre Anneau
    }
NounCardsToSplice =
    { $count ->
        [one] carte à imprégner
       *[other] cartes à imprégner
    }
NounCreatureForCipher =
    { $count ->
        [one] créature sur laquelle encoder
       *[other] créatures sur lesquelles encoder
    }
NounPermanentToChampion =
    { $count ->
        [one] permanent à appuyer
       *[other] permanents à appuyer
    }
NounAttackersToBand =
    { $count ->
        [one] attaquant à joindre au regroupement
       *[other] attaquants à joindre au regroupement
    }
NounCreaturesForPile =
    { $count ->
        [one] créature pour cette pile
       *[other] créatures pour cette pile
    }
NounCreaturesForPileOf =
    { $count ->
        [one] créature pour la pile { $pile } sur { $total } (chaque pile bloque un attaquant choisi au hasard)
       *[other] créatures pour la pile { $pile } sur { $total } (chaque pile bloque un attaquant choisi au hasard)
    }
NounCreaturesForLeft =
    { $count ->
        [one] créature pour la pile « gauche » (les autres vont à droite)
       *[other] créatures pour la pile « gauche » (les autres vont à droite)
    }
ChooseRiverLabel = Choisissez « gauche » (première) ou « droite » : seule cette pile et les créatures avec le vol peuvent la bloquer
ChooseRiverLabelFor = { $attacker } : choisissez « gauche » ou « droite » ; seule cette pile et les créatures avec le vol peuvent le bloquer
NounAttackersToBlock =
    { $count ->
        [one] attaquant à bloquer
       *[other] attaquants à bloquer
    }
NounAttackersForBlocker =
    { $count ->
        [one] attaquant à bloquer avec { $blocker }
       *[other] attaquants à bloquer avec { $blocker }
    }
NounAttackersToBandWith =
    { $count ->
        [one] attaquant à regrouper avec { $leader }
       *[other] attaquants à regrouper avec { $leader }
    }
ChooseUpTo = Choisissez jusqu’à { $count } { $noun }
ChooseNewTarget = Choisissez une nouvelle cible
ChooseNewTargetOrKeep = Choisissez une nouvelle cible ou gardez celle-ci sans en sélectionner
TargetBeforeZoneChange = avant son changement de zone
TargetReturnedHint = Pour cibler une carte revenue, sélectionnez-la à nouveau ci-dessous.
ChooseExactlyOrNoTaps =
    { $count ->
        [one] Choisissez exactement { $count } permanent à engager, ou aucun
       *[other] Choisissez exactement { $count } permanents à engager, ou aucun
    }
ChooseExactly = Choisissez { $count } { $noun }
ChooseBetween = Choisissez { $min }–{ $max } { $noun }
ChooseCreatureType = Choisissez un type de créature
ChooseBasicLandType = Choisissez un type de terrain de base
ChooseLandType = Choisissez un type de terrain
ChooseCardType = Choisissez un type de carte
ChooseCardName = Choisissez un nom de carte
ChooseColour = Choisissez une couleur
ChooseColours = Choisissez la ou les couleurs
ChooseCounters = Combien de { $counter } ? ({ $min }–{ $max })
ChooseCountersNamed = Combien de { $counter } sur { $target } ? ({ $min }–{ $max })
ChooseReadAheadChapter = Lecture anticipée : choisissez le chapitre de départ ({ $min }–{ $max })
ChooseReadAheadChapterNamed = Lecture anticipée pour { $target } : choisissez le chapitre de départ ({ $min }–{ $max })
ChooseNumberIn = Choisissez un nombre ({ $min }–{ $max })
ChooseNumberFrom = Choisissez un nombre ({ $min } ou plus)
CounterShare = { $counter } pour la cible { $position } sur { $total }, { $remaining } restent à répartir ({ $min }–{ $max })
CounterShareNamed = { $counter } sur { $target } ({ $position } sur { $total }), { $remaining } restent à répartir ({ $min }–{ $max })
CombatDamageShare = Blessures de combat à la créature { $position } sur { $total }, { $remaining } restent à répartir ({ $min }–{ $max })
CombatDamageShareNamed = Blessures de combat de { $source } à { $recipient } ({ $position } sur { $total }), { $remaining } restent à répartir ({ $min }–{ $max })
CombatDamageTrample = – { $lethal } sont mortelles ici. Une fois les blessures mortelles assignées à chaque bloqueur, le reste passe par piétinement à ce qui est attaqué.
StackBoughtBack = Rappel payé : revient en main à la résolution
StackKicked =
    { $count ->
        [one] Kické
       *[other] Kické { $count } fois
    }
ChoosePlayer = Choisissez un joueur
ChooseHowToCast = Choisissez comment lancer
ChooseMode = Choisissez un mode
ChooseModes = Cochez les modes, puis lancez
ChooseCardAction = Choisissez quoi faire de cette carte
CastNormally = Lancer
ChoosePileForHand = Choisissez une pile pour votre main ; l’autre va dans votre cimetière
CastModeNumber = Mode { $number }
CastBackFace = Face arrière
CastLandFace = Jouer comme terrain
CastMiracle = Miracle
CastMadness = Folie
CastFlashback = Flashback
CastForetell = Prédiction
CastPlot = Complot
CastImpending = Imminence
CastAwaken = Éveil
CastBeamMeUp = Téléportation
CastMayhem = Grabuge
CastDash = Précipitation
CastBlitz = Blitz
CastWarp = Distorsion
CastSneak = Furtivité
CastEmerge = Émergence
CastFused = Fusion
CastMutate = Mutation
CastBestow = Grâce

ChosenManaValueOfMost = (valeur de mana totale : { $chosen } sur { $most } au plus)
ChosenPowerOfMost = (force totale : { $chosen } sur { $most } au plus)
ChosenToughnessOfMost = (endurance totale : { $chosen } sur { $most } au plus)
