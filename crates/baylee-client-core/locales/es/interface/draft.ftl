DraftTitle = Draft de sobres
DraftSets = Colecciones completas
DraftBaylee = Sobres Baylee
DraftCube = Cubo
DraftOpen = Mesas abiertas
DraftAllSets = Todas las colecciones
DraftComplete = Completa
DraftMissing =
    { $count ->
        [one] Falta { $count }
       *[other] Faltan { $count }
    }
DraftPackPlay = sobre de juego
DraftPackDraft = sobre de draft
DraftPackOther = sobre
DraftPackBaylee = sobre Baylee
DraftCards =
    { $count ->
        [one] { $count } carta
       *[other] { $count } cartas
    }
DraftPacksEach =
    { $count ->
        [one] Cada jugador abre { $count } sobre
       *[other] Cada jugador abre { $count } sobres
    }
DraftPacksOf = { $packs } sobres de { $count } cartas
DraftHolds = { $size } cartas: { $parts }.
DraftSlotCommon =
    { $count ->
        [one] { $range } común
       *[other] { $range } comunes
    }
DraftSlotUncommon =
    { $count ->
        [one] { $range } infrecuente
       *[other] { $range } infrecuentes
    }
DraftSlotRare =
    { $count ->
        [one] { $range } rara
       *[other] { $range } raras
    }
DraftSlotRareOrMythic =
    { $count ->
        [one] { $range } rara o mítica
       *[other] { $range } raras o míticas
    }
DraftSlotAny = { $range } de cualquier rareza
DraftSlotSpecial = { $range } especial
DraftSlotLand =
    { $count ->
        [one] { $range } tierra
       *[other] { $range } tierras
    }
DraftSlotOther = { $range } más
DraftReplaced = No se puede jugar como está impresa; otra carta ocupa su lugar: { $names }
DraftNotBuilt = { $missing } de { $all } cartas aún no están hechas y nunca aparecen.
DraftSearch = Buscar colección o código
DraftYear = Año: { $year }
DraftYearAll = todos
DraftDecade = década de { $year }
DraftNoMatch = Ninguna colección coincide con «{ $query }».
DraftClearSearch = Borrar búsqueda
DraftNoneComplete = Aún no hay ninguna colección completa en esta versión.
DraftSetsFailed = No se pudieron cargar las colecciones.
DraftNoPod = No hay mesas abiertas. Crea una.
# The gateway is older than the draft.
DraftNone = Este servidor aún no ofrece drafts.
DraftChooseSet = Elige una colección.
DraftCubeHelp = Pega una lista o elige uno de tus mazos.
DraftCubeCount = { $cards } cartas · hacen falta { $need }
DraftCubeSmall =
    { $count ->
        [one] Falta { $count } carta
       *[other] Faltan { $count } cartas
    }
DraftCreate = Crear mesa
DraftJoin = Unirse
DraftSeats = Asientos
DraftRefresh = Actualizar
DraftBack = Volver
DraftError = Draft no disponible
DraftConfirm = Confirmar
DraftStart = Empezar draft
DraftWaiting = Esperando a que el anfitrión empiece.
DraftHost = anfitrión
DraftChairOpen = libre
DraftHouseFills = La casa ocupa los asientos libres.
DraftPodClosed = La mesa se ha cerrado.
# After eight wrong passwords. Said under the password box of a locked pod.
DraftAskInvite = Demasiadas contraseñas incorrectas. Espera cinco minutos o pide que te inviten: una invitación abre la mesa al momento.
# A draft that had begun and is no longer there.
DraftGone = Este draft ya no existe. El servidor se reinició o se agotó el tiempo.
DraftLeavePod = ¿Salir de esta mesa?
DraftLeaveAsk = ¿Salir del draft? La casa termina tus elecciones y pierdes tus partidas.
DraftLeaveDone = El draft ha terminado. Si sales, ya no podrás abrir los resultados ni este mazo.
DraftStay = Quedarse
DraftLeave = Salir
DraftPackOf = Sobre { $pack } de { $packs }
DraftPickOf = Elección { $pick } de { $picks }
DraftPackShort = S{ $pack } · { $pick }/{ $picks }
DraftPassLeft = pasa a la izquierda, a { $name }
DraftPassRight = pasa a la derecha, a { $name }
DraftChoose = Elige una carta
DraftPickCard = Tomar { $name }
DraftPick = Tomar
DraftSending = Enviando…
DraftPickedForYou = Elegida por ti: { $name }
DraftNextPack = Esperando el siguiente sobre
DraftStillPicking =
    { $count ->
        [one] { $count } aún elige
       *[other] { $count } aún eligen
    }
DraftLastPick = Última elección
DraftPool = Tus cartas
DraftMoved = Ese sobre ya había pasado. Elige de nuevo.
DraftCreatures =
    { $count ->
        [one] { $count } criatura
       *[other] { $count } criaturas
    }
DraftOthers =
    { $count ->
        [one] { $count } más
       *[other] { $count } más
    }
DraftLands =
    { $count ->
        [one] { $count } tierra
       *[other] { $count } tierras
    }
DraftPoolEmpty = Aquí aparecen tus elecciones.
DraftByColour = Color
DraftByCurve = Curva
DraftByOrder = Orden
DraftColourless = Incoloro
DraftManaValue = Valor de maná { $value }
DraftSideboard = Banquillo · { $count }
DraftBuildTitle = Construye tu mazo
DraftAuto = Sugerir
DraftSuggestLands = Sugerir tierras
DraftReady = Listo
DraftDeckCount = { $spells } + { $lands } tierras = { $total } / { $least }
DraftAddMore =
    { $count ->
        [one] Añade { $count } carta más
       *[other] Añade { $count } cartas más
    }
DraftReadyAsk = ¿Registrar este mazo? Después no se podrá cambiar.
DraftKeepBuilding = Seguir construyendo
DraftAutoAsk = ¿Sustituir tu mazo por el sugerido?
DraftReplace = Sustituir
DraftLocked =
    { $count ->
        [one] Mazo registrado. Esperando a { $count } jugador.
       *[other] Mazo registrado. Esperando a { $count } jugadores.
    }
DraftNotHandedIn = Tu mazo no se entregó: { $reason }
DraftTimeRanOut = Se acabó el tiempo: se registró el mazo sugerido.
DraftRoundOf = Ronda { $round } de { $rounds }
DraftYourMatch = Tu partida: { $name }
DraftPlay = Jugar
DraftMatchRunning = Tu partida está en curso
DraftRejoin = Volver a la partida
DraftWaitMatches = Esperando las demás partidas ({ $count } en curso)
DraftDone = Draft terminado
DraftSaveDeck = Guardar en mis mazos
DraftRank = Puesto
DraftPlayer = Jugador
DraftRecord = Balance
DraftRoundShort = R{ $round }
DraftWon = G { $name }
DraftLost = P { $name }
# Lost because nobody was at the match for ten minutes.
# Arguments: name
DraftLostAway = P { $name } (ausente)
DraftDrawn = E { $name }
DraftLegend = G ganada · P perdida · E empate · – sin jugar
DraftPlaying = juega contra { $name }
DraftVersus = contra { $name }
DraftLineLost = Conexión perdida. Reintentando…
DraftHousePicks = Cuando se acabe el tiempo, la casa elige por ti.
DraftNoConnection = Sin conexión
DraftNowPick = Tu draft está en curso · Sobre { $pack }, elección { $pick }
DraftNowBuild = Tu draft está en curso · Construye tu mazo
DraftNowRound = Tu draft está en curso · Ronda { $round }
DraftNowPod = Tu mesa de draft espera para empezar
DraftAway = En tu ausencia la casa eligió: { $names }
DraftNewer = Este draft necesita una versión más reciente de Baylee.
