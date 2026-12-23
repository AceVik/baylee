HomeRanked = Ranked
HomeTower = Torre
HomeTasksNew = nuevo · { $left }
HomeTasksWeek = semana · { $left }
HomeTasksDone = hecho
HomeHours = { $count } h
HomeDays = { $count } d
HomeTables =
    { $count ->
        [one] { $count } mesa espera
       *[other] { $count } mesas esperan
    }
HomeClosed = Cerrada por ahora
HomePreAlpha = Prealfa
HomeSignIn = Primero inicia sesión
HomeUnreachable = No disponible ahora
HomeAsking = Un momento…
HomeContinueGame = Sigue: tu partida
HomeContinueDraft = Sigue: tu draft
HomeTableWaits = Tu mesa te espera
HomeNews = Nuevo: { $version }
HomeGuest = Invitado
HomeBack = Volver a la partida
HomeUpdate = Actualización necesaria
HomeGatewayOlder = Gateway más antiguo
HomeAdventDoor = Adviento · puerta { $door }
HomeNotConnected = sin conexión
HomeConnect = Conectar
StepTable = Mesa
StepDraft = Draft
StepHouse = Contra la casa
StepWaiting = { $count } esperando
StepSit = Sentarse
StepRound = Ronda de draft
StepWhenFull = empieza al llenarse
StepSeats = { $taken } de { $chairs }
StepFriend = con amigos
StepPassword = contraseña
StepMore = … y { $count } más abajo
StepNobody = Nadie está esperando. Abre tú una mesa: elige una de las tres cosas de arriba.
StepAll = Todas las mesas
StepOffline = Necesita conexión
