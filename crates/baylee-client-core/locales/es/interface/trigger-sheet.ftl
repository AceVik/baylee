TriggerSortTitle = Ordena tus disparos
TriggerSortCount =
    { $count ->
        [one] { $count } disparo
       *[other] { $count } disparos
    }
TriggerSortSame = Cualquier orden da el mismo resultado.
TriggerSortHeldLoss = Tu regla perdería la partida aquí: decides tú.
TriggerSortHeldWin = Tu regla perdería una victoria aquí: decides tú.
TriggerSortLoses = Este orden pierde. La sugerencia no.
TriggerSortMisses = Este orden deja escapar la victoria. La sugerencia gana.
TriggerSortLook = Ver la mesa
TriggerSortBack = Volver al orden
TriggerSortSuggestedWay = Sugerencia
TriggerSortLastWay = Como la última vez
TriggerSortCameWay = Como llegaron
TriggerSortBySourceWay = Por carta
TriggerSortOptionalWay = Opcionales primero
TriggerSortTargetsWay = Con objetivo primero
TriggerSortLifeWay = Mi ganancia de vida primero
TriggerSortRedo = Rehacer
TriggerSortGroup = Agrupar por habilidad
TriggerSortKeys =
    Teclas
    Espacio | tomar o soltar una fila
    ↑ ↓ | recorrer las filas o mover la tomada
    1–99 | ir a un lugar o poner allí la fila
    Inicio Fin | a los extremos
    Intro | confirmar
    Mayús+Intro | confirmar un orden que pierde
    Esc | volver a la sugerencia
    M | cuánto tiempo se recuerda
    X | ver la mesa
TriggerReachOnce = Solo esta vez
TriggerReachOnceTip = No se guarda nada.
TriggerReachSuggest = Recordar
TriggerReachSuggestTip = Se sugiere la próxima vez que esperen juntos.
TriggerReachGame = Toda la partida
TriggerReachGameTip = No se pregunta más en esta partida, sin importar cuántas copias esperen.
TriggerReachAlways = Siempre
TriggerReachAlwaysTip = No se pregunta más por exactamente estas habilidades.
TriggerNoRuleNameless = Una regla no podría reconocer este disparo de { $card }.
TriggerNoRuleApart = Una regla mantiene juntos los disparos de { $card }, en el orden sugerido.
TriggerNoRuleTooMany = Demasiadas habilidades distintas para una regla.
TriggerForecast =
    A qué lleva
    Solo lo seguro, sin lo que queda abierto ni lo que se dispare después.
TriggerForecastLife = { $who }: vida { $from } → { $to }
TriggerForecastPoison = { $who }: { $to } veneno
TriggerForecastCards = { $who }: cartas robadas: { $count }
TriggerForecastFalls = { $who }: queda fuera
TriggerForecastEach = Cada oponente
TriggerForecastOpen = Abierto hasta que elijas
TriggerForecastNever = La partida acaba antes
TriggerForecastWon = Ganas
TriggerForecastLost = Pierdes
TriggerForecastDrawn = Empate
TriggerStats =
    Estadísticas
    Se cuentan en este dispositivo y no se envían.
TriggerStatsNone = Esperan juntos por primera vez.
TriggerStatsMet = Estos juntos
TriggerStatsRules = Ordenados por reglas
TriggerStatsBrought = Aportado en esta partida
TriggerRuleAsk = Volver a preguntar
TriggerRuleAskTip = La regla termina. Su orden queda como sugerencia.
TriggerSettingNote = Avisar cuando una regla ha ordenado
TriggerSettingNoteTip = Una nota breve sobre la mesa, con la opción de volver a preguntar.
TriggerSettingReach = Al confirmar un orden
TriggerSettingRules = Reglas sin preguntar: { $count }
TriggerSortTake = Usar la sugerencia
TriggerSortAnyway = Confirmar igualmente
TriggerSortAnywayTip = Se envía este orden y no se recuerda.
TriggerSortNotKept = Un orden que regala la partida no se recuerda.
TriggerForecastOpenCell = abierto
TriggerForecastOpenCount = { $count } sin decidir
TriggerSortQuoted = Como { $times } de { $of } veces.
TriggerSortOffer = Ya lo has confirmado así { $times } veces. «{ $reach }» te ahorra la pregunta.
TriggerSkipSame = No preguntar cuando da igual
TriggerSkipSameTip = Solo si no queda nada por elegir y nadie puede perder.
TriggerStatsGame = Partida
TriggerStatsAll = Total
TriggerStatsOrders = Cómo los ordenaste
TriggerRuleList = Reglas
TriggerSortHeldDoubt = Tu regla podría costarte la partida aquí: decides tú.
TriggerSortMayLose = Este orden puede perder. La sugerencia es más segura.
TriggerSortMayMiss = Este orden puede dejar escapar la victoria. La sugerencia puede ganar.
TriggerOrderMayWin = Este orden puede ganar: tu oponente caería primero.
TriggerOrderMaySurvive = Este orden puede evitar que pierdas.
TriggerForecastMayWin = Puedes ganar
TriggerForecastMayLose = Puedes perder
TriggerForecastMayDraw = Posible empate
TriggerForecastMayFall = { $who }: puede quedar fuera
TriggerForecastChoice = a elegir
TriggerForecastUnknown = Se sabrá al resolverse
TriggerZeroShown = luego, este orden
TriggerZeroOffered = luego, como llegaron
TriggerMoreAbove = Más arriba: { $count }
TriggerForAnother = Decides por { $who }.
TriggerRuleOrdered = Ordenados: { $order }
TriggerZeroLoses =
    luego, como llegaron:
    pierdes
TriggerZeroMayLose =
    luego, como llegaron:
    puedes perder
TriggerForecastMayNever = La partida puede acabar antes
