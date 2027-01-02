BuybackPriceLife = payer { $amount } points de vie
BuybackPriceSacrifice =
    { $count ->
        [one] sacrifiez un permanent
       *[other] sacrifiez { $count } permanents
    }
BuybackPriceDiscard =
    { $count ->
        [one] défaussez-vous d’une carte
       *[other] défaussez-vous de { $count } cartes
    }
BuybackPriceDiscardRandom =
    { $count ->
        [one] défaussez-vous d’une carte au hasard
       *[other] défaussez-vous de { $count } cartes au hasard
    }
SuspendCard = Suspension
PileRow = Pile { $pile } : { $cards }
EmptyPile = aucune carte
DifferentManaValues = Choisissez des cibles de valeurs de mana différentes
RiotAsk = Émeute : arriver avec un marqueur +1/+1 ? (Non donne la célérité à la place)
RiotAskNamed = Émeute ({ $permanent }) : arriver avec un marqueur +1/+1 ? (Non donne la célérité à la place)
UnleashAsk = Acharnement : arriver avec un marqueur +1/+1 ? (Ne peut pas bloquer avec un marqueur +1/+1)
UnleashAskNamed = Acharnement ({ $permanent }) : arriver avec un marqueur +1/+1 ? (Ne peut pas bloquer avec un marqueur +1/+1)
HudSuspected = Suspectée
HudMonstrous = Monstrueuse
HudRenowned = Renommée
HudSaddled = Sellée
HudSolved = Résolue
HudHarnessed = Maîtrisée
HudGoaded = Incitée
HudGoadedRule = Incitée : attaque à chaque combat si possible, et attaque un autre joueur que celui qui l’a incitée si possible
HudReturning = Revient d’elle-même
AlreadyMonstrous = Déjà monstrueuse : cela ne fait rien
AlreadyHarnessed = Déjà maîtrisée : cela ne fait rien
HudDoesNotUntap = Ne se dégage pas
OpeningHandBattlefieldAsk = Main de départ : commencer la partie avec cette carte sur le champ de bataille ?
OpeningHandRevealAsk = Main de départ : révéler cette carte de votre main de départ ?
HintClickHand = Choisissez une carte de votre main
HintClickBoard = Choisissez directement sur la table
HintTypeToFilter = Saisissez du texte pour filtrer la liste
NoAbilities = Aucune capacité
LevelShort = NIV { $level }
LevelLong = Niveau { $level }
ClassLevel = Niveau de classe { $level }
AdditionalVoteAsk = Voter une fois de plus ?
SearchLibraryAsk = Chercher dans votre bibliothèque puis la mélanger ? Choisissez Non pour ne chercher que dans votre cimetière.
FilterPlaceholder = saisir pour chercher…
PutInOrder = Mettez ces cartes dans l’ordre
OrderGraveyard = Ordonnez les cartes du cimetière : la première sera au-dessus
OrderOnTop = Remettez-les au-dessus : la première sera au-dessus de la pile
OrderOnBottom = Mettez-les en dessous : la dernière sera au-dessous de la pile
OrderOnTopOf = Remettez-les au-dessus de la bibliothèque de { $player } : la première sera au-dessus
OrderOnBottomOf = Mettez-les en dessous de la bibliothèque de { $player } : la dernière sera au-dessous
TriggerOrderPrompt = Ordonnez vos capacités déclenchées : la première se résout en premier
ScryPrompt = Regard : gardez les cartes au-dessus ou mettez-les en dessous
LookAtTopOf = Bibliothèque de { $player } : gardez les cartes au-dessus ou mettez-les en dessous
SurveilPrompt = Gardez les cartes au-dessus ou mettez-les dans votre cimetière
DiscardToLibraryPrompt = Défausse : dans votre cimetière, ou au-dessus de votre bibliothèque à la place
TheGameIsOver = La partie est terminée
UseManaAnyType = Utiliser North Star pour payer le coût de mana de ce sort avec du mana de n’importe quel type ? Les coûts supplémentaires s’appliquent normalement.
RemoveCountersInsteadOfUntapping = Retirer { $count } { $counters } au lieu de dégager ? Non choisit un autre remplacement.
MiracleStackAbility = Miracle. Vous pouvez lancer la carte révélée pour son coût de miracle.
SuspendCountdownStackAbility = Suspension. Retirez un marqueur temps de la carte.
SuspendCastStackAbility = Suspension. Vous pouvez lancer la carte depuis l’exil sans payer son coût de mana.
ReboundStackAbility = Rebond. Vous pouvez lancer la carte depuis l’exil sans payer son coût de mana.
RevealForMiracle = Révéler la carte piochée pour le miracle ? Vous choisirez ensuite si vous la lancez.
RevealNamedForMiracle = Révéler { $card } pour le miracle ? Vous choisirez ensuite si vous la lancez.
DrawOfferedBy = { $player } propose une partie nulle. Accepter ?
CommanderToCommandZone = Mettre votre commander dans la zone de commandement ?
ReturningCommanderToCommandZone = Mettre votre commander dans la zone de commandement ? En exil, il revient de lui-même sur le champ de bataille.
CommanderInsteadOfHand = Votre commander devrait aller dans votre main. Le mettre dans la zone de commandement à la place ?
CommanderInsteadOfLibrary = Votre commander devrait aller dans votre bibliothèque. Le mettre dans la zone de commandement à la place ?
UseRegenerationShield = Utiliser un bouclier de régénération ? Non utilise la régénération du permanent et conserve le bouclier.
UseShieldCounter = Utiliser un marqueur « bouclier » au lieu de régénérer ?
UseDamageClearingReplacement = Remplacer la destruction en retirant toutes les blessures marquées ? Non utilise un autre remplacement applicable.
ReplaceDestructionBy = Remplacer la destruction par ce que fait { $card } ? Non utilise un autre remplacement applicable.
UnspentManaBy = Transformer le mana non dépensé comme le dit { $card } au lieu de le perdre ? Non utilise l’autre effet.
AttackInstead = Qu’attaque-t-elle ? Choisissez l’un d’eux, ou aucun pour attaquer le joueur.
ApplyAdditionalCountersNext =
    Appliquer ensuite { $count } { $count ->
        [one] marqueur supplémentaire
       *[other] marqueurs supplémentaires
    } de chaque type ? Non applique d’abord un autre remplacement.
ApplyAdditionalCountersOfKindNext = Appliquer ensuite { $count } { $kind } supplémentaires ? Non applique d’abord un autre remplacement.
ContinueRemovingCounters =
    Retirer jusqu’à { $count ->
        [one] un marqueur supplémentaire
       *[other] { $count } marqueurs supplémentaires
    } ? Non arrête le retrait.
UseTheOptionalAbility = Cette capacité est facultative. L’utiliser ?
TokenOffer = Créer { $accepted } au lieu de { $declined } ?
TokenOfferCopy = Choisissez un permanent pour créer { $accepted } au lieu de { $declined }, ou n’en choisissez aucun.
TokenOfferAgain = { $question } (Si vous refusez, la question revient après les autres remplacements.)
TokenOfferKind =
    { $count ->
        [one] { $count } jeton { $token }
       *[other] { $count } jetons { $token }
    }
TokenOfferCard =
    { $count ->
        [one] { $count } copie de { $card }
       *[other] { $count } copies de { $card }
    }
TokenOfferChosen =
    { $count ->
        [one] { $count } copie de ce permanent
       *[other] { $count } copies de ce permanent
    }
TokenOfferOthers =
    { $count ->
        [one] { $count } autre jeton
       *[other] { $count } autres jetons
    }
TopOfLibraryOrBottom = Votre carte va dans votre bibliothèque. Au-dessus ? (Non la met en dessous.)
SecondFromTopOrBottom = Votre carte va dans votre bibliothèque. En deuxième position à partir du dessus ? (Non la met en dessous.)
ClashPutOnBottom = Mettre la carte révélée au-dessous de votre bibliothèque ? (Non la laisse au-dessus.)
TakeOneOfType = Mettez jusqu’à une carte { $card_type } dans votre main
SkipTurnToUntap = Passer ce tour pour dégager ce permanent ?
GuessNamedCardInHand = Devinez : { $player } a-t-il une carte du nom choisi en main ?
RevealHandForGuessInHand = { $player } a deviné que vous avez la carte nommée en main. Révéler votre main ? (Si c’est faux, vous piochez une carte.)
RevealHandForGuessNotInHand = { $player } a deviné que vous n’avez pas la carte nommée en main. Révéler votre main ? (Si c’est faux, vous piochez une carte.)
YesOrNo = Oui ou non ?
OfferADraw = Proposer une partie nulle
Concede = Concéder
Watch = Observer
StopWatching = Arrêter d’observer
SpectatorCount = { $count } spectateurs
TableWatchOn = Spectateurs autorisés
TableWatchOff = Spectateurs interdits
StoppedWatching = Vous avez arrêté d’observer
YouAreWatching = Vous observez la partie
ConcedeConfirm = Concéder ? Appuyez à nouveau
ConcedeYourself = Concéder votre place
ConcedeYourselfConfirm = Concéder votre place ? Appuyez à nouveau
LeaveTable = Quitter la table
LeftTheTable = Vous avez quitté la table
LeaveTableConfirm = Quitter ? Appuyez à nouveau
LeaveTableCost = La maison joue à votre place.
LeaveTableCostOffline = Cette partie se termine.
LeaveTableCostTower = Le duel est en pause. Vous pouvez revenir à tout moment.
LeftTowerTable = Duel Tower en pause – vous pouvez revenir à la table à tout moment.
RevealedBy = { $player } révèle
RevealedWaiting = { $count } de plus à venir
RevealedHint = Pointez une carte pour l’agrandir
RevealNext = Suivant
RevealDone = Terminé
HoldingPriority = Ne pas demander
HoldRelease = Me redemander
ArmedPlay = Jouer cette carte
ArmedActivate = Activer la capacité
ArmedSuspend = Payer { $cost } et suspendre
TraySuspended = Suspendue { $count }
ArmedSuspendNow = Suspendre cette carte
ArmedForetell = Payer { $cost } et prédire
ArmedForetellNow = Prédire cette carte
ArmedCancel = Pas encore
AimNext = Viser ensuite
DeclareNone = Aucun
KeepHand = Garder
TakeMulligan = Mulligan

LuckOfferAsk = Main de départ : commencer la partie avec { $card } sur le champ de bataille avec un marqueur chance ? Si vous le faites, vous exilez une carte de votre main.
LuckOfferYes = Sur le champ de bataille, exiler une carte
LuckOfferNo = La garder en main

ExertAttacker = Surmener cette créature attaquante ? Elle ne se dégagera pas pendant votre prochaine étape de dégagement.

ExertNamedAttacker = Surmener { $card } ? Cette créature ne se dégagera pas pendant votre prochaine étape de dégagement.

SearchAndShuffleAsk = Chercher dans votre bibliothèque puis la mélanger ?

OrderBothEnds = Placez chaque carte au-dessus ou au-dessous de votre bibliothèque. Ordonnez chaque pile de haut en bas.
