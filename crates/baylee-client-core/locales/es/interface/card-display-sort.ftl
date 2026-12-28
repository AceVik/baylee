CardFillRoundLarge = imágenes grandes, ronda { $round } de { $rounds }
CardFillMissing =
    { $count ->
        [one] una imagen que el servidor no tiene
       *[other] { $count } imágenes que el servidor no tiene
    }
CardFillDownloaded = { $size } descargados
CardFillHours = { $hours } h { $minutes } min
CardFillMinutes = { $minutes } min
CardFillSeconds = { $seconds } s
CardFillElapsed = { $time } hasta ahora
CardFillLeft = quedan unos { $time }
CardFillCache = Caché: { $used } de { $budget }
CardFillIndicator = Imágenes de cartas: { $status } · { $detail }
CheckFormat = Formato
CheckNoFormat = Sin formato
CheckList = Lista de prohibidas
CheckNoList = La propia del formato
CheckFree = No se ha elegido formato, así que no se comprueba nada.
CheckLegal = Legal en { $name }
CheckIllegal =
    { $count ->
        [one] No es legal en { $name }: un problema
       *[other] No es legal en { $name }: { $count } problemas
    }
CheckUnknown = No se puede determinar si es legal en { $name }
CheckCountAtLeast =
    { $have } { $have ->
        [one] carta
       *[other] cartas
    }, al menos { $need }
CheckCountExactly =
    { $have } de { $need } { $need ->
        [one] carta
       *[other] cartas
    }
CheckCount =
    { $have } { $have ->
        [one] carta
       *[other] cartas
    }
CheckWaitsForPool = La comprobación espera al catálogo de cartas.
CheckNoStatuses = No se pudieron comprobar las prohibiciones, restricciones ni las cartas del formato: se necesita la tabla de cartas del gateway.
CheckGatewayNoTable = No se pudieron comprobar las prohibiciones, restricciones ni las cartas del formato: este gateway aún no tiene tabla de cartas. Llenarla es tarea de su operador. Aun así puedes jugar partidas clasificatorias: el gateway de la partida comprueba el mazo.
CheckNoShape = Aquí no se comprueban el tamaño del deck, las copias ni los comandantes de este formato.
CheckCardsUnknown =
    { $count ->
        [one] No se pudo comprobar una carta: la tabla no dice nada sobre ella en este formato.
       *[other] No se pudieron comprobar { $count } cartas: la tabla no dice nada sobre ellas en este formato.
    }
CheckUnscripted =
    { $count ->
        [one] Una carta no tiene script: está permitida, pero no hace nada en la partida.
       *[other] { $count } cartas no tienen script: están permitidas, pero no hacen nada en la partida.
    }
ProblemUnknownCard = { $card } no es una carta que conozca esta versión.
ProblemTooFew = { $have } cartas en el deck; necesita al menos { $need }.
ProblemWrongSize = { $have } cartas en el deck; necesita exactamente { $need }.
ProblemTooManyCopies = { $card }: { $have } copias; se permiten como máximo { $limit }.
ProblemSideboardTooBig = { $have } cartas en el sideboard; se permiten como máximo { $limit }.
ProblemNoSideboard = { $have } cartas en el sideboard; este formato no tiene sideboard.
ProblemNoLeader = El deck no tiene comandante.
ProblemLeaders = { $have } comandantes; un deck tiene uno o dos que puedan liderar juntos.
ProblemNotALeader = { $card } no puede ser comandante.
ProblemCannotLeadTogether = { $card } y { $other } no pueden liderar un mismo deck.
ProblemOutsideIdentity = { $card } está fuera de la identidad de color del comandante.
ProblemLeadersNotTaken = Este formato no tiene comandantes.
ProblemBanned = { $card } está prohibida en { $format }.
ProblemRestricted = { $card } está restringida en { $format }: una copia, no { $have }.
ProblemNotLegal = { $card } no es legal en { $format }.
ProblemListBanned = { $card } está prohibida por { $list }.
ProblemListRestricted = { $card } está restringida por { $list }: una copia, no { $have }.
ProblemListBannedAsCommander = { $card } no puede liderar un deck según { $list }.
BadgeBanned = Prohibida
BadgeRestricted = Restringida
BadgeNotLegal = No legal
BadgeTooMany = Demasiadas
BadgeOffColour = Fuera de color
BadgeNoLeader = No puede liderar
CheckOpen = Formato y lista
CheckTitle = Reglas aplicadas a este deck
CheckMore =
    { $count ->
        [one] y una más
       *[other] y { $count } más
    }
RefusedNote = La lista { $list } rechazó este deck.
RefusedTitle = Este deck no cumple { $list }
ListNone = Ninguna
ListNew = Nueva lista
ListCopy = Copiar
ListEdit = Editar
ListRead = Leer
ListDelete = Eliminar lista
ListSave = Guardar lista
ListNameLabel = Nombre
ListSearchLabel = Buscar carta
ListOfficial = Oficial
ListEmpty = No hay cartas en esta lista.
ListStatusBanned = Prohibida
ListStatusRestricted = Restringida: una copia
ListStatusBannedAsCommander = Prohibida como comandante
ListTitle = Lista de prohibidas
ListTitleOfficial = Lista oficial
ListCopyName = Copia de { $name }
ListNewName = Mi lista
ListNeedsGateway = Las listas de prohibidas están en un gateway; inicia sesión en uno.
FilterKeyList = En lista de prohibidas
FilterNoLists = Las listas de prohibidas vienen del gateway y aquí no hay ninguna. La lista permanecerá vacía mientras exista esa condición.
GatewayConnecting = Conectando al gateway…
GatewaySearchPlaceholder = Buscar gateways por nombre, dirección o versión…
GatewayGroupCompatible = En línea · Compatible
GatewayGroupIncompatible = En línea · Versión incompatible
GatewayGroupOffline = Desconectado
GatewayFilterAll = Todos
GatewayFilterCompatible = Compatible
GatewayFilterIncompatible = Incompatible
GatewayFilterOffline = Desconectado
GatewaySortLastUsed = Orden: Último uso
GatewaySortName = Orden: Nombre
GatewaySortAddress = Orden: Dirección
GatewaySortVersion = Orden: Versión
GatewayRefresh = Actualizar gateways
GatewayOfficialBadge = Oficial
GatewayLastUsedBadge = Último uso
GatewayCompatibleShort = Compatible
GatewayIncompatibleShort = Incompatible
GatewayEmptyGroup = No hay gateways en este grupo.
GatewayNoMatches = Ningún gateway coincide con tu búsqueda o filtro.
GatewayClearSearch = Mostrar todos los gateways
SortDirAscHint = Orden: Ascendente (Asc)
SortDirDescHint = Orden: Descendente (Desc)
SortDirUnsetHint = Orden: Predeterminado (sin definir)
