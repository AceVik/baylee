PlayerCount = { $count } jugadores
LobbyGuide = Elige tu deck y luego únete a una mesa o abre una.
LobbyCounts =
    { $count } { $count ->
        [one] deck
       *[other] decks
    } · { $tables } { $tables ->
        [one] mesa coincidente
       *[other] mesas coincidentes
    }
PlayOffline = Jugar sin conexión
PlayingOffline = Sin conexión: tus decks y una mesa de IA de la casa
PlayTheHouse = Jugar contra la casa
SeatHouse = IA de la casa
RoomPassword = CONTRASEÑA DE LA SALA
PlayClearFilters = Limpiar filtros
Join = Unirse
SeatToAi = → IA
SeatToOpen = → abierto
SeatToLlm = → modelo de lenguaje
RoomLlmPlays = Modelo de lenguaje: { $model }, esfuerzo { $effort }
RoomLlmEffortOwn = el propio del modelo
RoomLlmNoEfforts = Este modelo no admite un esfuerzo que esta versión pueda nombrar.
RoomLlmRemove = Quitar el modelo
RoomLlmStarting = Su puente ocupa el asiento cuando la sala lo muestra abierto.
HostedEntry = Agente del gateway
HostedTitle = Agente del gateway para el asiento { $seat }
HostedIntro = Elige un agente. El gateway envía los datos de partida de este asiento al proveedor elegido.
HostedAsking = Consultando al gateway…
HostedNone = Este gateway no ofrece ahora ningún modelo alojado.
HostedBackAt = vuelve desde { $time }
HostedNotNow = no disponible ahora
HostedStarting = Iniciando…
HostedReady = Listo
HostedFailed = Falló el modelo alojado: { $reason }
HostedNoReason = sin motivo indicado
HostedDataGoesTo = Los datos de la partida se envían a { $vendor }
HostedTakeBack = Retirar
GameLlmTitle = Asientos de modelos de lenguaje (depuración: desde la próxima decisión)
GameLlmHouse = IA de la casa
SeatOpen = asiento { $seat } · abierto
SeatAi = asiento { $seat } · IA ({ $difficulty })
SeatTaken = asiento { $seat } · { $player }
SeatYours = asiento { $seat } · { $player } (tú)
Seated = { $count }/{ $total } sentados
SeatCount = { $count } asientos
PlayAgain = Volver a jugar
PlayAsGuest = Jugar como invitado
JoiningAsGuest = uniéndose como invitado…
PlayingAsGuest = jugando como invitado
PlayingAgain = volviendo a jugar…
OpponentSatDown = un oponente se sentó
GameEnded = la partida terminó
RoomDraft = Ajustes sin guardar · aplica los cambios antes de empezar.
RoomTitle = Tu mesa
RoomName = Nombre de la sala
RoomRules = Reglas y posición inicial
RoomHostHelp = Tú organizas la mesa. Los jugadores eligen sus propios decks y confirman que están listos.
RoomOfflineHelp = Elige decks y fuerza de la IA. Ajusta las reglas iniciales si quieres y empieza la partida.
RoomGuestHelp = El anfitrión organiza la mesa. Elige abajo tu deck y luego indica que estás listo.
RoomPlayers = Jugadores y asientos
RoomLife = Vidas iniciales
RoomBoard = Buscar permanentes iniciales
RoomStartingCards = Cartas iniciales · { $count }
RoomApply = Aplicar ajustes
RoomLockHelp = Deja el campo vacío para conservar la contraseña actual. Los cambios se aplican al pulsar Aplicar ajustes.
RoomUnlock = Quitar contraseña
RoomTemplate = Plantilla inicial
RoomCardAppearance = Edición y acabado
RoomCardCounters = Contadores iniciales
RoomCounterKind = Tipo de contador
RoomCounterHint = +1/+1, -1/-1, loyalty, lore, time, charge, poison, energy, rad, lifelink, level, flying, shadow, indestructible, hone; cualquier par +X/+Y o -X/-Y; custom:ID
RoomAddCounter = Añadir contador
RoomRemoveCard = Quitar carta
RoomNoCardMatches = Ningún permanente coincide.
RoomFast = Inicio con cinco tierras
RoomPlanechase = Planechase · no disponible: las cartas planares y el dado planar aún no están implementados.
RoomSuccession = Si el anfitrión se va, toma el relevo el jugador más antiguo.
RoomPickDeck = Elegir deck
RoomDefault = Usar predeterminado
RoomNoDeck = Ningún deck seleccionado
PlayableOnly = Solo jugables
GameLogTitle = Registro de partida
GameLogEmpty = Aún no ha pasado nada
GameLogNewBelow = Nuevas líneas abajo
GameLogLatest = Volver a lo último
GameLogTurnLines =
    { $count ->
        [one] { $count } línea
       *[other] { $count } líneas
    }
SeatNumbered = Asiento { $seat }
SeatSideNone = sin equipo
SeatSide = equipo { $team }
GameClosedVerdict = La partida terminó
GameClosedReason = Un administrador la terminó: { $reason }
PlayFormatAlchemy = Alchemy
PlayFormatBrawl = Brawl
PlayFormatCommander = Commander
PlayFormatCompetitiveBrawl = Competitive Brawl
PlayFormatDuel = Duel Commander
PlayFormatFuture = Future Standard
PlayFormatGladiator = Gladiator
PlayFormatHistoric = Historic
PlayFormatLegacy = Legacy
PlayFormatModern = Modern
PlayFormatOathbreaker = Oathbreaker
PlayFormatOldschool = Old School
PlayFormatPauper = Pauper
PlayFormatPauperCommander = Pauper Commander
PlayFormatPenny = Penny Dreadful
HostedBusy = Todas las plazas ocupadas
HostedLimit = Cuota agotada
HostedChecking = Comprobando la conexión
HostedOff = Desactivado por la puerta de enlace
HostedAuth = La puerta de enlace debe iniciar sesión
HostedCheckFailed = Error al comprobar la conexión
