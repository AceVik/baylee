TriggerSortTitle = Ordonner vos déclenchements
TriggerSortCount =
    { $count ->
        [one] { $count } déclenchement
       *[other] { $count } déclenchements
    }
TriggerSortSame = Tous les ordres donnent le même résultat.
TriggerSortHeldLoss = Votre règle perdrait la partie ici : à vous de décider.
TriggerSortHeldWin = Votre règle manquerait une victoire ici : à vous de décider.
TriggerSortLoses = Cet ordre perd. La suggestion, non.
TriggerSortMisses = Cet ordre laisse passer la victoire. La suggestion gagne.
TriggerSortLook = Voir la table
TriggerSortBack = Revenir à l’ordre
TriggerSortSuggestedWay = Suggestion
TriggerSortLastWay = Comme la dernière fois
TriggerSortCameWay = Comme ils sont arrivés
TriggerSortBySourceWay = Par carte
TriggerSortOptionalWay = Facultatifs d’abord
TriggerSortTargetsWay = Avec cible d’abord
TriggerSortLifeWay = Mes gains de vie d’abord
TriggerSortRedo = Rétablir
TriggerSortGroup = Grouper par capacité
TriggerSortKeys =
    Touches
    Espace | prendre ou poser une ligne
    ↑ ↓ | parcourir les lignes ou déplacer celle qui est prise
    1–99 | aller à une place ou y poser la ligne
    Début Fin | aux extrémités
    Entrée | confirmer
    Maj+Entrée | confirmer un ordre qui perd
    Échap | revenir à la suggestion
    M | combien de temps il est retenu
    X | voir la table
TriggerReachOnce = Cette fois seulement
TriggerReachOnceTip = Rien n’est retenu.
TriggerReachSuggest = Retenir
TriggerReachSuggestTip = Suggéré la prochaine fois qu’ils attendent ensemble.
TriggerReachGame = Toute la partie
TriggerReachGameTip = Plus demandé dans cette partie, quel que soit le nombre de copies.
TriggerReachAlways = Toujours
TriggerReachAlwaysTip = Plus jamais demandé pour exactement ces capacités.
TriggerNoRuleNameless = Une règle ne pourrait pas reconnaître ce déclenchement de { $card }.
TriggerNoRuleApart = Une règle garde ensemble les déclenchements de { $card }, dans l’ordre suggéré.
TriggerNoRuleTooMany = Trop de capacités différentes pour une règle.
TriggerForecast =
    Où cela mène
    Seulement ce qui est certain, sans ce qui reste ouvert ou se déclenche ensuite.
TriggerForecastLife = { $who } : vie { $from } → { $to }
TriggerForecastPoison = { $who } : { $to } poison
TriggerForecastCards = { $who } : cartes piochées : { $count }
TriggerForecastFalls = { $who } : éliminé
TriggerForecastEach = Chaque adversaire
TriggerForecastOpen = Ouvert jusqu’à votre choix
TriggerForecastNever = La partie est finie avant
TriggerForecastWon = Vous gagnez
TriggerForecastLost = Vous perdez
TriggerForecastDrawn = Match nul
TriggerStats =
    Statistiques
    Comptées sur cet appareil, jamais envoyées.
TriggerStatsNone = Ils attendent ensemble pour la première fois.
TriggerStatsMet = Ceux-ci ensemble
TriggerStatsRules = Ordonnés par des règles
TriggerStatsBrought = Apporté cette partie
TriggerRuleAsk = Redemander
TriggerRuleAskTip = La règle prend fin. Son ordre reste suggéré.
TriggerSettingNote = Signaler quand une règle a ordonné
TriggerSettingNoteTip = Une courte note au-dessus de la table, avec le moyen d’être redemandé.
TriggerSettingReach = Après avoir confirmé un ordre
TriggerSettingRules = Règles sans demander : { $count }
TriggerSortTake = Prendre la suggestion
TriggerSortAnyway = Confirmer quand même
TriggerSortAnywayTip = Cet ordre est envoyé, et n’est pas retenu.
TriggerSortNotKept = Un ordre qui offre la partie n’est pas retenu.
TriggerForecastOpenCell = ouvert
TriggerForecastOpenCount = { $count } en attente
TriggerSortQuoted = Comme { $times } fois sur { $of }.
TriggerSortOffer = Déjà confirmé ainsi { $times } fois. « { $reach } » vous évite la question.
TriggerSkipSame = Ne jamais demander quand c’est égal
TriggerSkipSameTip = Seulement s’il n’y a rien à choisir et que personne ne peut perdre.
TriggerStatsGame = Partie
TriggerStatsAll = Total
TriggerStatsOrders = Comment vous les avez ordonnés
TriggerRuleList = Règles
TriggerSortHeldDoubt = Votre règle pourrait vous coûter la partie ici : à vous de décider.
TriggerSortMayLose = Cet ordre peut perdre. La suggestion est plus sûre.
TriggerSortMayMiss = Cet ordre peut laisser passer la victoire. La suggestion peut gagner.
TriggerOrderMayWin = Cet ordre peut gagner : votre adversaire tomberait en premier.
TriggerOrderMaySurvive = Cet ordre peut vous empêcher de perdre.
TriggerForecastMayWin = Vous pouvez gagner
TriggerForecastMayLose = Vous pouvez perdre
TriggerForecastMayDraw = Match nul possible
TriggerForecastMayFall = { $who } : risque l’élimination
TriggerForecastChoice = à choisir
TriggerForecastUnknown = Connu seulement à la résolution
TriggerZeroShown = puis cet ordre
TriggerZeroOffered = puis comme ils sont arrivés
TriggerMoreAbove = Plus haut : { $count }
TriggerForAnother = Vous décidez pour { $who }.
TriggerRuleOrdered = Ordonnés : { $order }
TriggerZeroLoses =
    puis comme ils sont arrivés :
    vous perdez
TriggerZeroMayLose =
    puis comme ils sont arrivés :
    vous pouvez perdre
TriggerForecastMayNever = La partie peut être finie avant
