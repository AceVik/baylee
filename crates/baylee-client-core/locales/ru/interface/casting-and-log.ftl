CastJumpStart = Перезапуск
CastRetrace = Повторение
ChooseFirstCostBranchAsk = Оплатить первый вариант стоимости? («Нет» оплачивает второй вариант.)
CastEscape = Побег
CastLibraryTopLife = Верх библиотеки: заплатить { $life } жизней вместо мана-стоимости
CastPermission = Использовать это разрешение на разыгрывание
CastPermissionUnlimited = Использовать неограниченное разрешение на разыгрывание
LogClassLevel = { $object } достиг уровня класса { $level }
PayLifeOrTapped = Заплатить { $amount } жизней? Иначе карта выйдет повёрнутой
PayAdditionalCost = Оплатить дополнительную стоимость?
PayLife = Заплатить { $amount } жизней?
PayLifeFor = Заплатить { $amount } жизней за { $permanent }?
PayLifeForTheirs = Заплатить { $amount } жизней за { $permanent } игрока { $player }?
PayTax = Заплатить { "{" }{ $mana }{ "}" }?
PayMana = Заплатить { $cost }?
PayManaAndLife = Заплатить { $cost } и { $life } жизней?
PayPact = Пакт: заплатите { $cost }. Получить ману сейчас? Если вы откажетесь или закончите без достаточного количества маны, вы проиграете.
CastForMiracle = Разыграть за стоимость чуда?
CastForMadness = Разыграть за стоимость безумия или положить на кладбище?
CastWithoutPaying = Разыграть без оплаты мана-стоимости?
CastPaying = Разыграть сейчас, оплатив мана-стоимость? Сначала вы получите ману.
CastDiscovered = Вы обнаружили эту карту. Разыграть её без оплаты мана-стоимости? («Нет» кладёт её вам в руку.)
Attack = Атаковать
Block = Блокировать
TargetingFor = Цели для { $source }
TargetingSecond = Второе условие цели
TargetingTotal = Выбирайте цели по одной. Предлагаются только те, что ещё укладываются в сумму; не выбирайте ничего, чтобы закончить.
TargetingExactly =
    Выбрано: { $selected }/{ $min } • { $count } { $count ->
        [one] доступная цель
        [few] доступные цели
        [many] доступных целей
       *[other] доступной цели
    }
TargetingChoices =
    Выберите { $min }–{ $max } • { $count } { $count ->
        [one] допустимый вариант
        [few] допустимых варианта
        [many] допустимых вариантов
       *[other] допустимого варианта
    } • выбрано: { $selected }
TargetingBatch = Подтвердить для всех { $count }
TargetingBatchHint = Ожидают одинаковые срабатывания: { $count }. Подтвердите один раз или примените выбор ко всем { $count }.
TargetingSelected = Выбрано: { $targets }
TargetingAllSeats = Все игроки
TargetingShowFrom = Показать цели
TargetingTargets = Цели
TargetAttacking = атакует
TargetBlocking = блокирует
TargetTapped = повёрнуто
TargetingPage = Варианты { $first }–{ $last } из { $total }. Вы также можете выбрать на столе.
CastKicked = С усилителем
CastOptionalCost = С дополнительной стоимостью
CastOptionalFlash = С проблеском
CastDisguise = Маскировка – 2/2, оберег { "{" }2{ "}" }
CastMorph = Морф – 2/2 лицом вниз
TurnFaceUp = Перевернуть лицом вверх
CastPrototype = Прототип
StackRun = Разрешить стек
StackRunTo = Разрешить до выбранного
StackStopHint = Остановиться перед отмеченной способностью. Нажмите снова, чтобы убрать отметку.
StackSelectHint = Выберите запись, чтобы остановиться перед ней.
StackAbilityPolicy = Для способности этой карты
StackAlwaysPass = Всегда пасовать
StackAsk = Всегда спрашивать
StackAlwaysYes = Всегда да
StackAlwaysNo = Всегда нет
StackResetRules = Сбросить автоматизацию способности
StackNoPolicy = У этой записи нет повторно используемой способности карты.
StackPolicyHint = Цели и оплата по-прежнему требуют вашего решения.
StackRuleName = { $card } · Способность { $number }
StackTitle = Стек
StackSpell = Заклинание
StackAbilityBare = Способность
StackAbility = Способность · { $source }
StackMore = +{ $count } ещё
CastModeWithdrawn = Движок больше не предлагает этот способ разыгрывания
ManaPool = Запас маны
PayEnergy =
    { $count ->
        [one] Заплатить { $count } жетон энергии?
        [few] Заплатить { $count } жетона энергии?
        [many] Заплатить { $count } жетонов энергии?
       *[other] Заплатить { $count } жетона энергии?
    }
NounProliferatePermanents =
    { $count ->
        [one] перманент, которому дать ещё по жетону каждого вида
        [few] перманента, которым дать ещё по жетону каждого вида
        [many] перманентов, которым дать ещё по жетону каждого вида
       *[other] перманента, которым дать ещё по жетону каждого вида
    }
LogACard = карта
LogAFaceDownCard = карта лицом вниз
LogAPlaneswalker = Planeswalker
LogABattle = битва
StackDividedDamage = Повреждения: { $amount }
LogAnd = { $list } и { $last }
LogYouInList = вы
LogRepeated = { $line } (×{ $count })
LogTurnYou = Ход { $turn } · ваш ход
LogTurn = Ход { $turn } · { $player }
LogMulliganYou = { $you_subject } взяли маллиган
LogMulligan = { $player } взял маллиган
LogKeptCardsYou =
    { $count ->
        [one] { $you_subject } оставили { $count } карту
        [few] { $you_subject } оставили { $count } карты
        [many] { $you_subject } оставили { $count } карт
       *[other] { $you_subject } оставили { $count } карты
    }
LogKeptCards =
    { $count ->
        [one] { $player } оставил { $count } карту
        [few] { $player } оставил { $count } карты
        [many] { $player } оставил { $count } карт
       *[other] { $player } оставил { $count } карты
    }
LogTimedPassedYou = Время вышло, и { $you_subject } спасовали
LogTimedPassed = Время игрока { $player } вышло, и он спасовал
LogTimedKeptYou = Время вышло, и { $you_subject } оставили руку
LogTimedKept = Время игрока { $player } вышло, и он оставил руку
LogTimedNoAttackersYou = Время вышло, и { $you_subject } не атаковали
LogTimedNoAttackers = Время игрока { $player } вышло, и он не атаковал
LogTimedNoBlockersYou = Время вышло, и { $you_subject } не блокировали
LogTimedNoBlockers = Время игрока { $player } вышло, и он не блокировал
LogTimedDeclinedYou = Время вышло, и { $you_subject } отказались
LogTimedDeclined = Время игрока { $player } вышло, и он отказался
LogTimedChosenYou = Время вышло, и компьютер сделал выбор за { $you_object }; { $you_subject } не успели ответить
LogTimedChosen = Время игрока { $player } вышло, и компьютер выбрал за него
LogStandInYou = { $you_subject } отошли, и компьютер занял ваше место
LogStandIn = { $player } отошёл, и компьютер занял его место
LogConnectionLostYou = { $you_subject } потеряли соединение – стол ждал { $wait } перед передачей места компьютеру
LogConnectionLost = { $player } потерял соединение – ожидание подключения: { $wait }
LogConnectionLostPausedYou = { $you_subject } потеряли соединение – игра была приостановлена до восстановления связи
LogConnectionLostPaused = { $player } потерял соединение – игра приостановлена до его возвращения
LogReturnedYou = { $you_subject } вернулись
