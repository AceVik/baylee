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
    Espaço pega uma linha, as setas ou o novo número a colocam, Home e End vão às pontas. Enter confirma, Esc volta.
TriggerSortReach = Depois de confirmar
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
TriggerStatsSplit = { $game } neste jogo · { $all } no total
TriggerRuleSorted =
    { $count ->
        [one] { $count } gatilho ordenado pela sua regra
       *[other] { $count } gatilhos ordenados pela sua regra
    }
TriggerRuleAsk = Perguntar de novo
TriggerRuleAskTip = A regra acaba. Sua ordem fica como sugestão.
TriggerRuleHead = Ordenado sem perguntar · { $reach }
TriggerSettingNote = Avisar quando uma regra ordenou
TriggerSettingNoteTip = Uma nota breve sobre a mesa, com a opção de perguntar de novo.
TriggerSettingReach = Depois de confirmar uma ordem
TriggerSettingRules = Regras sem perguntar: { $count }
