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
    Espace prend une ligne, les flèches ou son nouveau numéro la placent, Début et Fin vont aux extrémités. Entrée confirme, Échap revient.
TriggerSortReach = Après confirmation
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
TriggerStatsSplit = { $game } cette partie · { $all } en tout
TriggerRuleSorted =
    { $count ->
        [one] { $count } déclenchement ordonné selon votre règle
       *[other] { $count } déclenchements ordonnés selon votre règle
    }
TriggerRuleAsk = Redemander
TriggerRuleAskTip = La règle prend fin. Son ordre reste suggéré.
TriggerRuleHead = Ordonné sans demander · { $reach }
TriggerSettingNote = Signaler quand une règle a ordonné
TriggerSettingNoteTip = Une courte note au-dessus de la table, avec le moyen d’être redemandé.
TriggerSettingReach = Après avoir confirmé un ordre
TriggerSettingRules = Règles sans demander : { $count }
