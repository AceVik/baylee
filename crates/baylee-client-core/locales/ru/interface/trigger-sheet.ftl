TriggerSortTitle = Порядок триггеров
TriggerSortCount =
    { $count ->
        [one] { $count } триггер
        [few] { $count } триггера
       *[other] { $count } триггеров
    }
TriggerSortSame = Любой порядок даёт один итог.
TriggerSortHeldLoss = Ваше правило здесь проигрывает, решайте сами.
TriggerSortHeldWin = Ваше правило здесь упускает победу, решайте сами.
TriggerSortLoses = Этот порядок проигрывает, а предложенный нет.
TriggerSortMisses = Этот порядок упускает победу, а предложенный выигрывает.
TriggerSortLook = Посмотреть на стол
TriggerSortBack = Вернуться к порядку
TriggerSortSuggestedWay = Предложение
TriggerSortLastWay = Как в прошлый раз
TriggerSortCameWay = Как пришли
TriggerSortBySourceWay = По картам
TriggerSortOptionalWay = Сначала необязательные
TriggerSortTargetsWay = Сначала с целями
TriggerSortLifeWay = Сначала моя прибавка жизни
TriggerSortRedo = Повторить
TriggerSortGroup = Собрать по способностям
TriggerSortKeys =
    Клавиши
    Пробел | взять строку или положить
    ↑ ↓ | идти по строкам или двигать взятую
    1–99 | к месту или поставить туда строку
    Home End | к краям
    Enter | подтвердить
    Shift+Enter | подтвердить проигрышный порядок
    Esc | вернуть предложенный
    M | надолго ли запомнить
    X | посмотреть на стол
TriggerSortReach = После подтверждения
TriggerReachOnce = Только сейчас
TriggerReachOnceTip = Ничего не запоминается.
TriggerReachSuggest = Запомнить
TriggerReachSuggestTip = Будет предложено, когда они снова сойдутся.
TriggerReachGame = Всю партию
TriggerReachGameTip = Больше не спрашивать в этой партии, сколько бы копий ни было.
TriggerReachAlways = Всегда
TriggerReachAlwaysTip = Больше никогда не спрашивать именно об этих способностях.
TriggerNoRuleNameless = Правило не сможет узнать этот триггер карты { $card }.
TriggerNoRuleApart = Правило держит триггеры карты { $card } вместе, в предложенном порядке.
TriggerNoRuleTooMany = Слишком много разных способностей для одного правила.
TriggerForecast =
    К чему это ведёт
    Только то, что точно. Открытое и вызванное позже не учтено.
TriggerForecastLife = { $who }: жизнь { $from } → { $to }
TriggerForecastPoison = { $who }: яд { $to }
TriggerForecastCards = { $who }: взято карт: { $count }
TriggerForecastFalls = { $who }: выбывает
TriggerForecastEach = Каждый оппонент
TriggerForecastOpen = Открыто, пока вы не выберете
TriggerForecastNever = Партия закончится раньше
TriggerForecastWon = Победа
TriggerForecastLost = Поражение
TriggerForecastDrawn = Ничья
TriggerStats =
    Статистика
    Хранится на этом устройстве и не отправляется.
TriggerStatsNone = Вместе они впервые.
TriggerStatsMet = Эти вместе
TriggerStatsRules = По правилам
TriggerStatsBrought = Принесли за партию
TriggerStatsSplit = { $game } за партию · { $all } всего
TriggerRuleSorted =
    { $count ->
        [one] { $count } триггер упорядочен
        [few] { $count } триггера упорядочены
       *[other] { $count } триггеров упорядочено
    }
TriggerRuleAsk = Снова спрашивать
TriggerRuleAskTip = Правило снято. Его порядок остаётся предложением.
TriggerRuleHead = Без вопросов · { $reach }
TriggerSettingNote = Сообщать, когда сработало правило
TriggerSettingNoteTip = Короткая заметка над столом с возможностью снова спрашивать.
TriggerSettingReach = После подтверждения порядка
TriggerSettingRules = Правил без вопросов: { $count }
TriggerSortTake = Взять предложенный
TriggerSortAnyway = Всё равно подтвердить
TriggerSortAnywayTip = Этот порядок принимается, но не запоминается.
TriggerSortNotKept = Порядок, который отдаёт партию, не запоминается.
TriggerForecastOpenCell = открыто
TriggerForecastOpenCount = открыто: { $count }
TriggerSortQuoted = Как { $times } из { $of } раз.
TriggerSkipSame = Не спрашивать, когда итог один
TriggerSkipSameTip = Только если выбирать нечего и никто не может проиграть.
TriggerStatsGame = Партия
TriggerStatsAll = Всего
TriggerStatsOrders = Как вы их упорядочили
TriggerRuleList = Правила
