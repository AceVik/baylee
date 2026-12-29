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
    Spazio | prendere o posare una riga
    ↑ ↓ | scorrere le righe o spostare quella presa
    1–99 | andare a un posto o posarvi la riga
    Inizio Fine | agli estremi
    Invio | confermare
    Maiusc+Invio | confermare un ordine che perde
    Esc | tornare al suggerimento
    M | per quanto si ricorda
    X | guardare il tavolo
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
TriggerRuleAsk = Chiedi di nuovo
TriggerRuleAskTip = La regola finisce. Il suo ordine resta come suggerimento.
TriggerSettingNote = Avvisa quando una regola ha ordinato
TriggerSettingNoteTip = Una breve nota sopra il tavolo, con il modo per essere richiesti.
TriggerSettingReach = Dopo aver confermato un ordine
TriggerSettingRules = Regole senza chiedere: { $count }
TriggerSortTake = Usa il suggerimento
TriggerSortAnyway = Conferma comunque
TriggerSortAnywayTip = Questo ordine vale, ma non si ricorda.
TriggerSortNotKept = Un ordine che regala la partita non si ricorda.
TriggerForecastOpenCell = aperto
TriggerForecastOpenCount = { $count } da decidere
TriggerSortQuoted = Come { $times } volte su { $of }.
TriggerSortOffer = Confermato così già { $times } volte. «{ $reach }» ti risparmia la domanda.
TriggerSkipSame = Non chiedere quando è uguale
TriggerSkipSameTip = Solo se non resta nulla da scegliere e nessuno può perdere.
TriggerStatsGame = Partita
TriggerStatsAll = Totale
TriggerStatsOrders = Come le hai ordinate
TriggerRuleList = Regole
TriggerSortHeldDoubt = La tua regola potrebbe costarti qui la partita: decidi tu.
TriggerSortMayLose = Questo ordine può perdere. Il suggerimento è più sicuro.
TriggerSortMayMiss = Questo ordine può buttare via la vittoria. Il suggerimento può vincere.
TriggerOrderMayWin = Quest’ordine può vincere: l’avversario cadrebbe per primo.
TriggerOrderMaySurvive = Quest’ordine può impedirti di perdere.
TriggerForecastMayWin = Puoi vincere
TriggerForecastMayLose = Puoi perdere
TriggerForecastMayDraw = Possibile pareggio
TriggerForecastMayFall = { $who }: può essere eliminato
TriggerForecastChoice = da scegliere
TriggerForecastUnknown = Si saprà solo alla risoluzione
TriggerZeroShown = poi quest’ordine
TriggerZeroOffered = poi come sono arrivate
TriggerMoreAbove = Più in alto: { $count }
TriggerForAnother = Decidi per { $who }.
TriggerRuleOrdered = Ordinate: { $order }
TriggerZeroLoses =
    poi come sono arrivate:
    perdi
TriggerZeroMayLose =
    poi come sono arrivate:
    puoi perdere
TriggerForecastMayNever = La partita può finire prima
