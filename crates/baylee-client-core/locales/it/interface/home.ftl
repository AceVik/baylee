HomeRanked = Ranked
HomeTower = Torre
HomeTasksNew = nuova · { $left }
HomeTasksWeek = settimana · { $left }
HomeTasksDone = fatto
HomeHours = { $count } h
HomeDays = { $count } g
HomeTables =
    { $count ->
        [one] { $count } tavolo in attesa
       *[other] { $count } tavoli in attesa
    }
HomeClosed = Chiusa al momento
HomePreAlpha = Pre-alfa
HomeSignIn = Prima accedi
HomeUnreachable = Non raggiungibile ora
HomeAsking = Un momento…
HomeContinueGame = Continua: la tua partita
HomeContinueDraft = Continua: il tuo draft
HomeTableWaits = Il tuo tavolo ti aspetta
HomeNews = Novità: { $version }
HomeGuest = Ospite
HomeBack = Torna alla partita
HomeUpdate = Aggiornamento richiesto
HomeGatewayOlder = Gateway più vecchio
HomeAdventDoor = Avvento · porta { $door }
HomeNotConnected = non connesso
HomeConnect = Connetti
StepTable = Tavolo
StepDraft = Draft
StepHouse = Contro la casa
StepWaiting = { $count } in attesa
StepSit = Siediti
StepRound = Tavolo di draft
StepWhenFull = inizia al completo
StepSeats = { $taken } di { $chairs }
StepFriend = con amici
StepPassword = password
StepMore =
    { $count ->
        [one] … e un altro più in basso
       *[other] … e altri { $count } più in basso
    }
StepNobody = Nessuno in attesa. Apri tu un tavolo: scegli uno dei tre oggetti qui sopra.
StepAll = Tutti i tavoli
StepOffline = Serve una connessione
