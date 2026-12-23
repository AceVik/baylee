CastJumpStart = Jump-start
CastRetrace = Pistage
ChooseFirstCostBranchAsk = Payer la première option de coût ? (« Non » paie la seconde à la place.)
CastEscape = Échappée
CastLibraryTopLife = Dessus de la bibliothèque : payer { $life } points de vie au lieu du coût de mana
CastPermission = Utiliser cette permission de lancer
CastPermissionUnlimited = Utiliser une permission de lancer sans restriction
LogClassLevel = { $object } a atteint le niveau de classe { $level }
PayLifeOrTapped = Payer { $amount } points de vie ? Sinon il arrive engagé
PayAdditionalCost = Payer le coût supplémentaire ?
PayLife = Payer { $amount } points de vie ?
PayLifeFor = Payer { $amount } points de vie pour { $permanent } ?
PayLifeForTheirs = Payer { $amount } points de vie pour { $permanent } de { $player } ?
PayTax = Payer { "{" }{ $mana }{ "}" } ?
PayMana = Payer { $cost } ?
PayManaAndLife = Payer { $cost } et { $life } points de vie ?
PayPact = Pacte : payez { $cost }. Produire du mana maintenant ? Si vous refusez ou terminez sans assez de mana, vous perdez la partie.
CastForMiracle = La lancer pour son coût de miracle ?
CastForMadness = La lancer pour son coût de folie ou la mettre dans votre cimetière ?
CastWithoutPaying = La lancer sans payer son coût de mana ?
CastPaying = La lancer maintenant en payant son coût de mana ? Vous produisez le mana d’abord.
CastDiscovered = Vous avez découvert cette carte. La lancer sans payer son coût de mana ? (Non la met dans votre main.)
Attack = Attaquer
Block = Bloquer
TargetingFor = Cibles pour { $source }
TargetingSecond = Deuxième clause de cible
TargetingTotal = Choisissez une cible à la fois. Seules celles qui tiennent encore dans le total sont proposées ; n’en choisissez aucune pour terminer.
TargetingExactly =
    Sélection : { $selected }/{ $min } • { $count } { $count ->
        [one] cible disponible
       *[other] cibles disponibles
    }
TargetingChoices =
    Choisissez { $min }–{ $max } • { $count } { $count ->
        [one] choix valide
       *[other] choix valides
    } • { $selected } sélectionnés
TargetingBatch = Confirmer pour les { $count }
TargetingBatchHint = { $count } capacités déclenchées identiques attendent. Confirmez une fois ou utilisez cette sélection pour les { $count }.
TargetingSelected = Sélection : { $targets }
TargetingAllSeats = Tous les joueurs
TargetingShowFrom = Afficher les cibles de
TargetingTargets = Cibles
TargetAttacking = attaquant
TargetBlocking = bloqueur
TargetTapped = engagé
TargetingPage = Choix { $first }–{ $last } sur { $total }. Vous pouvez aussi sélectionner sur la table.
CastKicked = Avec kick
CastOptionalCost = Avec coût supplémentaire
CastOptionalFlash = Avec flash
CastDisguise = Déguisement – 2/2, parade { "{" }2{ "}" }
CastMorph = Mue – 2/2 face cachée
TurnFaceUp = Retourner face visible
CastPrototype = Prototype
StackRun = Résoudre la pile
StackRunTo = Résoudre jusqu’à la sélection
StackStopHint = S’arrêter avant la capacité marquée. Cliquez à nouveau pour effacer.
StackSelectHint = Sélectionnez une entrée pour vous arrêter avant elle.
StackAbilityPolicy = Pour cette capacité de carte
StackAlwaysPass = Toujours passer
StackAsk = Toujours demander
StackAlwaysYes = Toujours oui
StackAlwaysNo = Toujours non
StackResetRules = Réinitialiser l’automatisation
StackNoPolicy = Cette entrée n’a pas de capacité de carte réutilisable.
StackPolicyHint = Les cibles et les paiements nécessitent toujours votre décision.
StackRuleName = { $card } · Capacité { $number }
StackTitle = Pile
StackSpell = Sort
StackAbilityBare = Capacité
StackAbility = Capacité · { $source }
StackMore = +{ $count } autres
CastModeWithdrawn = Le moteur ne propose plus cette façon de la lancer
ManaPool = Réserve de mana
PayEnergy =
    { $count ->
        [one] Payer { $count } marqueur énergie ?
       *[other] Payer { $count } marqueurs énergie ?
    }
NounProliferatePermanents =
    { $count ->
        [one] permanent auquel donner un marqueur supplémentaire de chaque type
       *[other] permanents auxquels donner un marqueur supplémentaire de chaque type
    }
LogACard = une carte
LogAFaceDownCard = une carte face cachée
LogAPlaneswalker = un planeswalker
LogABattle = une bataille
StackDividedDamage = { $amount } blessures
LogAnd = { $list } et { $last }
LogYouInList = vous
LogRepeated = { $line } (×{ $count })
LogTurnYou = Tour { $turn } · votre tour
LogTurn = Tour { $turn } · { $player }
LogMulliganYou = { $you_subject } avez fait un mulligan
LogMulligan = { $player } a fait un mulligan
LogKeptCardsYou =
    { $count ->
        [one] { $you_subject } avez gardé { $count } carte
       *[other] { $you_subject } avez gardé { $count } cartes
    }
LogKeptCards =
    { $count ->
        [one] { $player } a gardé { $count } carte
       *[other] { $player } a gardé { $count } cartes
    }
LogTimedPassedYou = Le temps de { $you_subject } est écoulé et vous avez passé
LogTimedPassed = Le temps de { $player } est écoulé et il a passé
LogTimedKeptYou = Le temps de { $you_subject } est écoulé et vous avez gardé votre main
LogTimedKept = Le temps de { $player } est écoulé et il a gardé sa main
LogTimedNoAttackersYou = Le temps de { $you_subject } est écoulé et vous n’avez pas attaqué
LogTimedNoAttackers = Le temps de { $player } est écoulé et il n’a pas attaqué
LogTimedNoBlockersYou = Le temps de { $you_subject } est écoulé et vous n’avez pas bloqué
LogTimedNoBlockers = Le temps de { $player } est écoulé et il n’a pas bloqué
LogTimedDeclinedYou = Le temps de { $you_subject } est écoulé et vous avez refusé
LogTimedDeclined = Le temps de { $player } est écoulé et il a refusé
LogTimedChosenYou = Le temps de { $you_subject } est écoulé et la maison a choisi pour { $you_object }
LogTimedChosen = Le temps de { $player } est écoulé et la maison a choisi pour lui
LogStandInYou = { $you_subject } êtes parti et la maison a pris votre place
LogStandIn = { $player } est parti et la maison a pris sa place
LogConnectionLostYou = { $you_subject } avez perdu la connexion – la table a attendu { $wait } avant que la maison prenne le relais
LogConnectionLost = { $player } a perdu la connexion – attente de { $wait } pour sa reconnexion
LogConnectionLostPausedYou = { $you_subject } avez perdu la connexion – la partie a été mise en pause jusqu’au retour de la connexion
LogConnectionLostPaused = { $player } a perdu la connexion – la partie est en pause jusqu’à sa reconnexion
LogReturnedYou = { $you_subject } êtes revenu
