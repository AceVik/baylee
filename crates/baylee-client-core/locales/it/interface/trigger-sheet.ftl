TriggerSortTitle = Ordina le tue innescate
TriggerSortCount =
    { $count ->
        [one] { $count } innescata
       *[other] { $count } innescate
    }
TriggerSortSame = Ogni ordine porta allo stesso risultato.
TriggerSortHeldLoss = La tua regola perderebbe qui la partita: decidi tu.
TriggerSortHeldWin = La tua regola mancherebbe qui una vittoria: decidi tu.
TriggerSortLoses = Questo ordine perde. Il suggerimento no.
TriggerSortMisses = Questo ordine butta via la vittoria. Il suggerimento vince.
TriggerSortLook = Guarda il tavolo
TriggerSortBack = Torna all’ordine
TriggerSortSuggestedWay = Suggerimento
TriggerSortLastWay = Come l’ultima volta
TriggerSortCameWay = Come sono arrivate
TriggerSortBySourceWay = Per carta
TriggerSortOptionalWay = Facoltative per prime
TriggerSortTargetsWay = Con bersaglio per prime
TriggerSortLifeWay = I miei punti vita per primi
TriggerSortRedo = Ripristina
TriggerSortGroup = Raggruppa per abilità
TriggerSortKeys =
    Tasti
    Spazio prende una riga, le frecce o il nuovo numero la posano, Inizio e Fine vanno agli estremi. Invio conferma, Esc torna indietro.
TriggerSortReach = Dopo la conferma
TriggerReachOnce = Solo questa volta
TriggerReachOnceTip = Non si ricorda nulla.
TriggerReachSuggest = Ricorda
TriggerReachSuggestTip = Suggerito la prossima volta che attendono insieme.
TriggerReachGame = Tutta la partita
TriggerReachGameTip = Non più chiesto in questa partita, per quante copie attendano.
TriggerReachAlways = Sempre
TriggerReachAlwaysTip = Non più chiesto per esattamente queste abilità.
TriggerNoRuleNameless = Una regola non potrebbe riconoscere questa innescata di { $card }.
TriggerNoRuleApart = Una regola tiene insieme le innescate di { $card }, nell’ordine suggerito.
TriggerNoRuleTooMany = Troppe abilità diverse per una regola.
TriggerForecast =
    A cosa porta
    Solo ciò che è certo, senza ciò che resta aperto o si innesca dopo.
TriggerForecastLife = { $who }: punti vita { $from } → { $to }
TriggerForecastPoison = { $who }: { $to } veleno
TriggerForecastCards = { $who }: carte pescate: { $count }
TriggerForecastFalls = { $who }: eliminato
TriggerForecastEach = Ogni avversario
TriggerForecastOpen = Aperto finché non scegli
TriggerForecastNever = La partita finisce prima
TriggerForecastWon = Vinci
TriggerForecastLost = Perdi
TriggerForecastDrawn = Pareggio
TriggerStats =
    Statistiche
    Contate su questo dispositivo, mai inviate.
TriggerStatsNone = Attendono insieme per la prima volta.
TriggerStatsMet = Queste insieme
TriggerStatsRules = Ordinate da regole
TriggerStatsBrought = Portato in questa partita
TriggerStatsSplit = { $game } in questa partita · { $all } in tutto
TriggerRuleSorted =
    { $count ->
        [one] { $count } innescata ordinata secondo la tua regola
       *[other] { $count } innescate ordinate secondo la tua regola
    }
TriggerRuleAsk = Chiedi di nuovo
TriggerRuleAskTip = La regola finisce. Il suo ordine resta come suggerimento.
TriggerRuleHead = Ordinate senza chiedere · { $reach }
TriggerSettingNote = Avvisa quando una regola ha ordinato
TriggerSettingNoteTip = Una breve nota sopra il tavolo, con il modo per essere richiesti.
TriggerSettingReach = Dopo aver confermato un ordine
TriggerSettingRules = Regole senza chiedere: { $count }
