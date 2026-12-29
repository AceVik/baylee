TriggerSortTitle = Ordene seus gatilhos
TriggerSortCount =
    { $count ->
        [one] { $count } gatilho
       *[other] { $count } gatilhos
    }
TriggerSortSame = Qualquer ordem dá o mesmo resultado.
TriggerSortHeldLoss = Sua regra perderia o jogo aqui: você decide.
TriggerSortHeldWin = Sua regra perderia uma vitória aqui: você decide.
TriggerSortLoses = Esta ordem perde. A sugestão não.
TriggerSortMisses = Esta ordem desperdiça a vitória. A sugestão vence.
TriggerSortLook = Ver a mesa
TriggerSortBack = Voltar à ordem
TriggerSortSuggestedWay = Sugestão
TriggerSortLastWay = Como da última vez
TriggerSortCameWay = Como chegaram
TriggerSortBySourceWay = Por carta
TriggerSortOptionalWay = Opcionais primeiro
TriggerSortTargetsWay = Com alvo primeiro
TriggerSortLifeWay = Meu ganho de vida primeiro
TriggerSortRedo = Refazer
TriggerSortGroup = Agrupar por habilidade
TriggerSortKeys =
    Teclas
    Espaço | pegar ou soltar uma linha
    ↑ ↓ | percorrer as linhas ou mover a que foi pega
    1–99 | ir a um lugar ou pôr a linha ali
    Home End | às pontas
    Enter | confirmar
    Shift+Enter | confirmar uma ordem que perde
    Esc | voltar à sugestão
    M | por quanto tempo é lembrada
    X | ver a mesa
TriggerReachOnce = Só desta vez
TriggerReachOnceTip = Nada é guardado.
TriggerReachSuggest = Lembrar
TriggerReachSuggestTip = Sugerido na próxima vez que esperarem juntos.
TriggerReachGame = O jogo todo
TriggerReachGameTip = Não pergunta mais neste jogo, não importa quantas cópias esperem.
TriggerReachAlways = Sempre
TriggerReachAlwaysTip = Não pergunta mais sobre exatamente estas habilidades.
TriggerNoRuleNameless = Uma regra não reconheceria este gatilho de { $card }.
TriggerNoRuleApart = Uma regra mantém juntos os gatilhos de { $card }, na ordem sugerida.
TriggerNoRuleTooMany = Habilidades diferentes demais para uma regra.
TriggerForecast =
    Aonde leva
    Só o que é certo, sem o que fica em aberto ou dispara depois.
TriggerForecastLife = { $who }: vida { $from } → { $to }
TriggerForecastPoison = { $who }: { $to } de veneno
TriggerForecastCards = { $who }: cartas compradas: { $count }
TriggerForecastFalls = { $who }: fora do jogo
TriggerForecastEach = Cada oponente
TriggerForecastOpen = Em aberto até você escolher
TriggerForecastNever = O jogo acaba antes
TriggerForecastWon = Você vence
TriggerForecastLost = Você perde
TriggerForecastDrawn = Empate
TriggerStats =
    Estatísticas
    Contadas neste aparelho, nunca enviadas.
TriggerStatsNone = Esperam juntos pela primeira vez.
TriggerStatsMet = Estes juntos
TriggerStatsRules = Ordenados por regras
TriggerStatsBrought = Trazido neste jogo
TriggerRuleAsk = Perguntar de novo
TriggerRuleAskTip = A regra acaba. Sua ordem fica como sugestão.
TriggerSettingNote = Avisar quando uma regra ordenou
TriggerSettingNoteTip = Uma nota breve sobre a mesa, com a opção de perguntar de novo.
TriggerSettingReach = Depois de confirmar uma ordem
TriggerSettingRules = Regras sem perguntar: { $count }
TriggerSortTake = Usar a sugestão
TriggerSortAnyway = Confirmar mesmo assim
TriggerSortAnywayTip = Esta ordem vale e não é lembrada.
TriggerSortNotKept = Uma ordem que entrega o jogo não é lembrada.
TriggerForecastOpenCell = aberto
TriggerForecastOpenCount = { $count } em aberto
TriggerSortQuoted = Como { $times } de { $of } vezes.
TriggerSortOffer = Você já confirmou assim { $times } vezes. “{ $reach }” poupa a pergunta.
TriggerSkipSame = Nunca perguntar quando dá no mesmo
TriggerSkipSameTip = Só quando não há nada a escolher e ninguém pode perder.
TriggerStatsGame = Jogo
TriggerStatsAll = Total
TriggerStatsOrders = Como você os ordenou
TriggerRuleList = Regras
TriggerSortHeldDoubt = Sua regra poderia custar o jogo aqui: você decide.
TriggerSortMayLose = Esta ordem pode perder. A sugestão é mais segura.
TriggerSortMayMiss = Esta ordem pode desperdiçar a vitória. A sugestão pode vencer.
TriggerOrderMayWin = Esta ordem pode vencer: seu oponente cairia primeiro.
TriggerOrderMaySurvive = Esta ordem pode impedir sua derrota.
TriggerForecastMayWin = Você pode vencer
TriggerForecastMayLose = Você pode perder
TriggerForecastMayDraw = Empate possível
TriggerForecastMayFall = { $who }: pode sair do jogo
TriggerForecastChoice = a escolher
TriggerForecastUnknown = Só se sabe ao resolver
TriggerZeroShown = depois, esta ordem
TriggerZeroOffered = depois, como chegaram
TriggerMoreAbove = Mais acima: { $count }
TriggerForAnother = Você decide por { $who }.
TriggerRuleOrdered = Ordenados: { $order }
TriggerZeroLoses =
    depois, como chegaram:
    você perde
TriggerZeroMayLose =
    depois, como chegaram:
    você pode perder
TriggerForecastMayNever = O jogo pode acabar antes
