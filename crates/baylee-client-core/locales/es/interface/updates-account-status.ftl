UpdateCopied = Copiado
UpdateNoSpace = No hay suficiente espacio libre para instalar esta actualización (se necesitan { $need }, libres { $free }).
UpdateHintNetwork = Comprueba tu conexión; Baylee reanudará donde se detuvo.
UpdateHintServer = El servidor de descarga devolvió un error; volver a intentarlo en breve suele ayudar.
UpdateStatAverage = media { $rate }
UpdateStatPeak = máximo { $rate }
UpdateStatStreams =
    { $count ->
        [one] { $count } conexión
       *[other] { $count } conexiones
    }
UpdateStatResumed = reanudada en { $size }
UpdateRetrying = Problema de conexión ({ $why }) – reintentando en { $secs } s, intento { $attempt } de { $of }
UpdateConnecting = Conectando…
UpdateRetryNow = Reconectando (intento { $attempt } de { $of })…
UpdateTransferSpeed = Velocidad de transferencia
UpdateTookSeconds = { $secs } s
UpdateTookMinutes = { $mins } min { $secs } s
UpdateAgoNow = ahora mismo
UpdateAgoMinutes = hace { $count } min
UpdateAgoHours = hace { $count } h
UpdateAgoDays =
    { $count ->
        [one] hace { $count } día
       *[other] hace { $count } días
    }
UpdateLastChecked = Última comprobación { $when }
UpdateDetailVersion = Versión: { $from } → { $to }
UpdateDetailTarget = Destino: { $target }
UpdateDetailSize = Tamaño: { $size }
UpdateDetailPublished = Publicada: { $date }
UpdateDetailVerified = Firma verificada (Ed25519 + SHA-256)
UpdateDetailTook = Transferencia: { $elapsed } · media { $avg } · máximo { $peak }
UpdateDetailRetries =
    { $count ->
        [one] { $count } reintento
       *[other] { $count } reintentos
    }
SignOut = Cerrar sesión
DeleteAccount = Eliminar cuenta
DeleteAccountQuestion = ¿Eliminar la cuenta { $account }?
DeleteAccountHint = La cuenta, sus decks y sus ajustes se eliminan definitivamente de este gateway y se cierra la sesión en todos los dispositivos conectados. Escribe tu contraseña para confirmar.
DeleteGuestHint = El invitado, sus decks y sus ajustes se eliminan definitivamente de este gateway.
DeleteAccountConfirm = Eliminar definitivamente
DeleteAccountNeedsPassword = introduce tu contraseña
YourDecks = Tus decks
NewDeck = Nuevo deck
NewDeckShort = Deck
AddStarterDeck = Añadir el deck inicial
NoDecksYet = aún no hay decks – añade el deck inicial
Edit = Editar
Delete = Eliminar
Tables = Mesas
Search = BUSCAR
SearchTables = Mesa o anfitrión…
SearchCards = Nombre, tipo, texto…
DoSearch = Buscar
Refresh = Actualizar
OpenATableFor = Abrir una mesa para
NoTablesOpen = Las mesas están tranquilas por ahora. Abre la tuya e invita a alguien a jugar.
OfflineReadyToPlay = Juega ahora contra la IA de la casa o crea una mesa para elegir sus asientos y equipos.
GatewayUnreachable = El gateway no responde. Reintentando…
GatewayBack = El gateway ha vuelto.
NoNewGames = No se pueden iniciar partidas nuevas ahora – puede que el servidor se esté actualizando. Las partidas en curso continúan.
NoTableMatches = Ninguna mesa coincide con «{ $query }»
NoTableMatchesFilters = Ninguna mesa coincide con estos filtros
Ready = Listo
NotReady = No listo
Start = Empezar
Leave = Salir
UseMyDeck = usar mi deck
MakeHost = hacer anfitrión
SitHere = sentarse aquí
AiNovice = Principiante
AiCasual = Casual
AiSteady = Constante
AiSharp = Agudo
AiExpert = Experto
AiSeer = Vidente (injusto)
PageBack = ‹ Volver
PageMore = Más ›
PageOf = { $first }–{ $last } de { $total }
WaitingFor = esperando a { $player }
WaitingForYou = esperándote
AllReady = todos listos
Locked = bloqueado
StateWaiting = esperando
StatePlaying = jugando
StateOver = terminada
TableOpenWaiting = tu mesa { $table } está abierta – esperando a un oponente
TableOpenHouseWaiting = tu mesa está abierta – organiza los asientos y empieza
TakingYourSeat = ocupando tu asiento…
BackToLobby = Volver a la lobby
SignedIn = sesión iniciada
SignedOut = sesión cerrada
NeedUsernameAndPassword = introduce un nombre de usuario y una contraseña
UsernameInvisible = ese nombre de usuario contiene un carácter invisible
UsernameCharacters = un nombre de usuario solo admite letras A–Z, dígitos y _ - .
UsernameLength = un nombre de usuario tiene de 3 a 24 caracteres
UsernameEdge = un nombre de usuario empieza y termina con una letra o un dígito
UsernameDoubled = un nombre de usuario no tiene dos caracteres de _ - . seguidos
YourUsernameIs = sesión iniciada – tu nombre de usuario es { $username }; la dirección funciona hasta finales de 2026
ContinueAsGuest = Continuar como { $handle }
GuestName = NOMBRE DE INVITADO
GuestDefaultName = Invitado
GuestNotice = Juegas como invitado. Esta cuenta y sus decks se eliminan unos 30 días después de tu última visita.
GuestEnded = ese invitado ha terminado – juega como uno nuevo o inicia sesión
NoGuests = este gateway no admite invitados
GuestSignOutQuestion = ¿Cerrar la sesión de { $name }?
GuestSignOutHint = Un invitado no puede volver a iniciar sesión. Cerrar sesión elimina ahora este invitado y sus decks.
GuestSwitchGatewayQuestion = ¿Cambiar de gateway?
GuestSwitchGatewayHint = Este invitado solo existe en este gateway y no puede volver a iniciar sesión. Al cambiar se eliminan ahora el invitado y sus decks.
NeedDisplayName = introduce un nombre visible
BannedUntil = Esta cuenta está bloqueada hasta { $until }. Motivo: { $reason }
BannedForGood = Esta cuenta está bloqueada. Motivo: { $reason }

HomeUpdateComing = Actualización en camino
HomeUpdateReady = Reinicia para actualizar
NewerGatewayAwaited = Este gateway usa una versión más nueva. La tuya se está preparando y llegará sola.
NewerGatewayArriving = Este gateway usa una versión más nueva. La tuya se está descargando.
NewerGatewayReady = Este gateway usa una versión más nueva. La tuya está lista: reinicia Baylee.
UpdateExpecting = La versión { $version } se está preparando y llegará sola
PageReload = Recargar
UpdateReadyAfterGame = Actualización { $version } lista – se instala al salir después de tu partida
UpdateWaitsForGame = Tu actualización está lista. Espera a tu partida en curso y se instala cuando salgas después de ella.
UpdatePreparing = La versión { $version } se está preparando
NewerGatewayPreparing = Este gateway usa una versión más nueva. La tuya se está preparando.
