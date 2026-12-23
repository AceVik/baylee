HomeRanked = Ranked
HomeTower = Turm
HomeTasksNew = neu · { $left }
HomeTasksWeek = Woche · { $left }
HomeTasksDone = erledigt
HomeHours = { $count } Std.
HomeDays = { $count } T.
HomeTables =
    { $count ->
        [one] { $count } Tisch wartet
       *[other] { $count } Tische warten
    }
HomeClosed = Gerade geschlossen
HomePreAlpha = Pre-Alpha
HomeSignIn = Erst anmelden
HomeUnreachable = Gerade nicht erreichbar
HomeAsking = Einen Moment …
HomeContinueGame = Weiter: deine Partie
HomeContinueDraft = Weiter: dein Draft
HomeTableWaits = Dein Tisch wartet
HomeNews = Neu: { $version }
HomeGuest = Gast
HomeBack = Zurück zur Partie
HomeUpdate = Update nötig
HomeGatewayOlder = Gateway ist älter
HomeAdventDoor = Advent · Tür { $door }
HomeNotConnected = nicht verbunden
HomeConnect = Verbinden
StepTable = Tisch
StepDraft = Draft
StepHouse = Gegen das Haus
StepWaiting =
    { $count ->
        [one] { $count } wartet
       *[other] { $count } warten
    }
StepSit = Setzen
StepRound = Draft-Runde
StepWhenFull = startet, wenn voll
StepSeats = { $taken } von { $chairs }
StepFriend = befreundet
StepPassword = Passwort
StepMore =
    { $count ->
        [one] … und { $count } weiterer darunter
       *[other] … und { $count } weitere darunter
    }
StepNobody = Niemand wartet. Öffne selbst einen Tisch: Wähl eines der drei oben.
StepAll = Alle Tische
StepOffline = Braucht eine Verbindung
