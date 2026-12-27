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
    Espacio toma una fila, las flechas o su nuevo número la colocan, Inicio y Fin van a los extremos. Intro confirma, Esc vuelve.
TriggerSortReach = Al confirmar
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
TriggerStatsSplit = { $game } esta partida · { $all } en total
TriggerRuleSorted =
    { $count ->
        [one] { $count } disparo ordenado según tu regla
       *[other] { $count } disparos ordenados según tu regla
    }
TriggerRuleAsk = Volver a preguntar
TriggerRuleAskTip = La regla termina. Su orden queda como sugerencia.
TriggerRuleHead = Ordenado sin preguntar · { $reach }
TriggerSettingNote = Avisar cuando una regla ha ordenado
TriggerSettingNoteTip = Una nota breve sobre la mesa, con la opción de volver a preguntar.
TriggerSettingReach = Al confirmar un orden
TriggerSettingRules = Reglas sin preguntar: { $count }
