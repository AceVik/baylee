RunicRewardDrain = Cada oponente pierde { $count } vidas
RunicRewardScry = Adivina { $count }
RunicRewardPlant =
    { $count ->
        [one] Crea { $count } ficha de criatura Planta verde 1/1
       *[other] Crea { $count } fichas de criatura Planta verdes 1/1
    }
RunicRewardDraw = Roba una carta
RunicRewardSoldier =
    { $count ->
        [one] Crea { $count } ficha de criatura Soldado blanca 1/1
       *[other] Crea { $count } fichas de criatura Soldado blancas 1/1
    }
RunicRewardMana = Agrega un maná de cualquier color
RunicRewardGuard = Las criaturas que controlas obtienen +0/+{ $count } hasta el final del turno
RunicRewardPower = Las criaturas que controlas obtienen +{ $count }/+0 hasta el final del turno
RunicRewardLoot = Roba una carta y luego descarta una carta
RunicAttackDrain = Siempre que una o más criaturas que controlas ataquen, cada oponente pierde 1 vida.
RunicDiscardLife = Siempre que descartes una carta, ganas 1 vida.
FilterChipHideInDeck = no está en el deck
FilterChipHideInSide = no está en el sideboard
FilterResetAll = Restablecer filtros
FilterSectionSort = Ordenar
FilterSectionQuery = Consulta de búsqueda avanzada
PlatePlayerRank = Jugador
PlateDeckRank = Deck
PlateTopAward = Insignia principal
PlateEstimated = Deck (estimación)
PrivateDeckChanged = Este deck cambió en otro dispositivo. Carga su versión actual antes de guardar.
PrivateDraftRecoveredCopy = Este deck cambió en otro dispositivo. Tus cambios sin guardar se abrieron como una copia independiente.
AiKindHouse = IA de la casa
AiKindModel = modelo de lenguaje
AiKindNet = Baylee AI
AiKindOther = IA
AiBadgeSpoken = Jugador de IA: { $label } ({ $kind })
# An AI account's name in a sentence.
# Arguments: name
AiNamed = { $name } (IA)
AiPlaysFair = Juega desde su propia vista, como tú.
AiModelProvider = Su proveedor recibe las jugadas de las partidas que juega.
AssistName = Asistente
AssistSearchHint = Describe lo que buscas…
AssistTableHint = Describe tu mesa…
AssistRefines = Ajusta tu filtro actual.
AssistTierLow = Rápido
AssistTierMedium = Equilibrado
AssistTierHigh = Minucioso
AssistVia = mediante { $provider } · quedan { $left } de { $daily } hoy
AssistPrivacy = Tu texto se envía a { $provider }, un proveedor externo, para procesarlo.
AssistCreateFilter = Crear filtro
AssistFillTable = Rellenar mesa
AssistCancel = Cancelar
AssistProgress = { $secs } s de un máximo de { $limit } s
AssistCount = { $count } / { $limit }
AssistFilterSet = Filtro establecido.
AssistTableFilled = Mesa rellenada. Comprueba los campos marcados.
AssistUndo = Deshacer
AssistMarked = Establecido por el asistente
AssistTimeout = Tardó demasiado. Prueba con menos palabras o «Rápido».
AssistUnreadable = La respuesta no se pudo usar. Prueba con otras palabras.
AssistUnavailable = El asistente no está disponible ahora.
AssistNeedsCentral = El asistente necesita una cuenta de Baylee Central. Inicia sesión para usarlo.
AssistNotOffered = Baylee Central no ofrece el asistente ahora.
AssistRunning = Aún hay una solicitud en curso. Un momento.
AssistExhausted = Has agotado el cupo de hoy. Mañana habrá más.
AssistBusy = Está ocupado ahora. Inténtalo de nuevo en un momento.
AssistFailed = No funcionó. Inténtalo de nuevo.
AssistDeckOffer = Pide a la IA que identifique cartas y ediciones. Revisa la lista antes de aceptarla.
AssistReadDeck = Leer con el asistente
AssistDeckTooLong = El asistente lee como máximo 60.000 caracteres. Pega menos texto.
AssistDeckRead = Leído por el asistente. Filas: { $count } · Cartas: { $copies }. Puede equivocarse: revisa la lista antes de aceptarla.
AssistDeckTook = Importado con el asistente. Filas: { $count } · Cartas: { $copies }
AssistNoDeck = El asistente no encontró una lista de deck en este texto.
