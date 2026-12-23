RoomStepsHint = Di qué debe cambiar en la mesa. Ves cada cambio antes y tú decides. La IA recibe tus palabras y los asientos en números, y nombres solo si tú los escribes.
RoomStepsPrompt = p. ej. Sienta a los dos equipos alternados
RoomStepsMore = ¿Qué debería ser distinto?
RoomStepsTitle = Propuesta
RoomStepsGroupLeaves = Quitar de la mesa
RoomStepsGroupSeats = Asientos y equipos
RoomStepsGroupPlayers = IA y mazos
RoomStepsGroupRules = Reglas e inicio
RoomStepsGroupRoom = Sala
RoomStepsGroupHost = Nuevo anfitrión
RoomStepsNow = Ahora
RoomStepsThen = Después
# Arguments: what, from, to
RoomStepsChange = { $what }: { $from } → { $to }
# Arguments: seat
RoomStepsSeat = Asiento { $seat }
# Arguments: seat
RoomStepsAiAt = IA en el asiento { $seat }
RoomStepsSeating = Nueva distribución
RoomStepsSpread = Sentar a los equipos alternados
# Arguments: player
RoomStepsFix = { $player } conserva este asiento
# Arguments: player
RoomStepsUnfix = { $player } puede volver a cambiar de asiento
# Arguments: player, what
RoomStepsStart = { $player } empieza con { $what }
# Arguments: player, what
RoomStepsStartMore = { $player } empieza además con { $what }
RoomStepsCardUnknown = una carta desconocida
# Arguments: player
RoomStepsStartPlain = { $player } empieza según las reglas, sin extras
# Arguments: player, other
RoomStepsStartLike = { $player } empieza como { $other }
# Arguments: player, decks
RoomStepsDeck = Mazo para { $player }: { $decks }
# Arguments: count, player, decks
RoomStepsDecks =
    { $count ->
        [one] Mazo para { $player }: { $decks }
        [many] { $count } mazos para { $player }, se sortea uno: { $decks }
       *[other] { $count } mazos para { $player }, se sortea uno: { $decks }
    }
# Arguments: player
RoomStepsDeckOwn = { $player } juega su mazo predeterminado
# Arguments: player
RoomStepsRemove = Quitar a { $player } de la mesa
# Arguments: player
RoomStepsRemoveNote = { $player } sabrá que lo has decidido tú y podrá volver a sentarse.
# Arguments: player
RoomStepsHost = { $player } pasa a ser el anfitrión
# Arguments: player
RoomStepsHostNote = Después, solo { $player } podrá organizar esta sala y devolverla.
RoomStepsReady = Estás listo
RoomStepsNotReady = No estás listo
RoomStepsBegin = Empezar la partida
RoomStepsModel = Modelo de IA
RoomStepsAlready = Ya está así
RoomStepsForGood = Definitivo
RoomStepsNews = Revisado de nuevo
RoomStepsNoRemove = Para quitar a alguien, dilo claramente y nombra a la persona.
RoomStepsNoPlayerDeck = Cada jugador elige su mazo.
RoomStepsNoPlayerName = Cada jugador elige su nombre.
RoomStepsNoPlayerReady = Cada jugador indica por sí mismo que está listo.
# Arguments: control
RoomStepsNoPassword = La contraseña solo la pones tú, en «{ $control }».
RoomStepsNoClock = El reloj no se puede cambiar en una sala abierta.
RoomStepsNoSpectators = Los espectadores no se pueden cambiar en una sala abierta.
RoomStepsNoCardDetails = Los contadores y las imágenes de las cartas iniciales los ajustas a mano.
RoomStepsNoOwnModel = Tu propia IA la conectas y desconectas a mano.
RoomStepsNoLeave = De la sala sales tú mismo.
RoomStepsNoUnclear = Una parte no quedó clara. Dilo de otra manera.
RoomStepsNoStart = La partida solo empieza si lo dices claramente.
RoomStepsNoOther = La sala no tiene un ajuste para esto.
RoomStepsNoSeat = Ese asiento no existe.
RoomStepsNoGone = Otra persona ocupa ya ese asiento.
RoomStepsNoTaken = Un jugador ocupa este asiento.
RoomStepsNoNobody = Nadie ocupa este asiento.
RoomStepsNoModelMove = Un modelo de IA se queda en su asiento.
RoomStepsNoMoves = En esta sala no se puede mover a nadie.
RoomStepsNoTeams = Todavía no hay dos equipos.
RoomStepsNoPersonStays = Un jugador perdería su asiento.
RoomStepsNoGiantSeats = Gigante de dos cabezas tiene cuatro asientos.
RoomStepsNoGiantLife = Gigante de dos cabezas empieza con 30 o 60 vidas, las mismas para todos.
RoomStepsNoCard = El cliente no conoce una de estas cartas.
RoomStepsNoManyCards = Demasiadas cartas iniciales para un asiento.
RoomStepsNoDeck = No se encontró ningún mazo adecuado.
# Arguments: deck
RoomStepsNoDeckFits = «{ $deck }» no encaja en esta sala.
RoomStepsNoOneDeck = Tú juegas exactamente un mazo.
RoomStepsNoManyDecks = Demasiados mazos para una IA.
RoomStepsNoOldServer = Este servidor aún no puede hacerlo.
RoomStepsNoWhichModel = Di qué modelo de IA quieres.
RoomStepsNoModel = Aquí no hay ningún modelo de IA disponible.
RoomStepsNoName = Este nombre no está permitido.
RoomStepsNoTeam = Ese equipo no existe.
RoomStepsNoPerson = Solo un jugador puede ser el anfitrión.
RoomStepsNoLocal = Esto solo funciona en una sala de un servidor.
RoomStepsNoReady = Aún no están todos listos.
RoomStepsNoHostReady = Con un mazo siempre estás listo. La partida espera a que la empieces.
RoomStepsNoFreeSeats = Todavía hay un asiento libre.
RoomStepsNoOneSide = Todos estarían en el mismo equipo.
RoomStepsNoWay = La sala no lo permite.
# Arguments: count
RoomStepsAccept =
    { $count ->
        [one] Aceptar { $count } cambio
        [many] Aceptar { $count } cambios
       *[other] Aceptar { $count } cambios
    }
RoomStepsRefuse = Rechazar
RoomStepsRefused = Rechazado, no ha cambiado nada. Di qué debería ser distinto.
RoomStepsChanged = La sala ha cambiado. Las líneas marcadas se han revisado de nuevo.
# Arguments: piece
RoomStepsUnsure = No he entendido «{ $piece }» como el nombre de un jugador, porque aquí es ambiguo. Di el asiento en su lugar.
RoomStepsNothing = El asistente no encontró nada que cambiar.
RoomStepsDraft = Guarda o descarta primero tus propios cambios.
RoomStepsAsking = El asistente sigue pensando.
RoomStepsNoLine = No hay ningún cambio posible seleccionado.
RoomStepsNoEffect = Juntos, estos cambios dejan la sala como está.
# Arguments: done, count
RoomStepsRunning = Paso { $done } de { $count }
RoomStepsStopping = Se detiene tras este cambio
RoomStepsStop = Detener
# Arguments: count
RoomStepsDone =
    { $count ->
        [one] { $count } cambio hecho
        [many] { $count } cambios hechos
       *[other] { $count } cambios hechos
    }
RoomStepsUndone = Deshecho. La sala está como antes.
RoomStepsUndonePart = Deshecho, salvo esto:
RoomStepsStayPlayer = Un jugador que se ha ido no vuelve solo.
RoomStepsStayModel = Un modelo de IA que se ha ido no vuelve solo.
RoomStepsStayDecks = Este dispositivo no conoce los mazos anteriores de la IA.
RoomStepsStayOwnDeck = Tu propio mazo se queda como está ahora.
RoomStepsStayList = Este dispositivo no conoce la lista de prohibidas anterior.
RoomStepsStayReady = Los jugadores tienen que indicar otra vez que están listos.
# Arguments: done, count
RoomStepsStopped = Detenido. Pasos hechos: { $done } de { $count }.
# Arguments: change
RoomStepsStoppedAt = Sin hacer: { $change }
# Arguments: change
RoomStepsOpen = Sin confirmar: { $change }
RoomStepsStopRefused = La sala no lo aceptó.
RoomStepsStopLost = No se pudo contactar con el servidor. Puede que el cambio se haya hecho.
RoomStepsStopUnseen = La sala aún no muestra este cambio. Puede que se haya hecho.
RoomStepsStopChanged = Otra persona cambió la sala mientras tanto.
RoomStepsStopHost = Lo has detenido.
# Arguments: control
RoomStepsPassword = Las contraseñas nunca van a la IA. La tuya la pones en «{ $control }».
RoomStepsTurns = Alternar equipos
RoomStepsTurnsWords = Sienta a los equipos alternados
RoomStepsTeams = Dos equipos
RoomStepsTeamsWords = Forma dos equipos, sentados alternados
RoomStepsFill = Completar con IA
RoomStepsFillWords = Da los asientos libres a IA con mazos adecuados
RoomStepsQuick = Partida más corta
RoomStepsQuickWords = Empezad con 30 vidas y un mulligan gratuito
