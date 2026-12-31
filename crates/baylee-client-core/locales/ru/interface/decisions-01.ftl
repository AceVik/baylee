NounArmiesToAmass =
    { $count ->
        [one] Армия для накопления
        [few] Армии для накопления
        [many] Армий для накопления
       *[other] Армии для накопления
    }
EnterTappedForCounters = Войти повёрнутым и получить { $count } { $counter }?
RevealToEnterUntapped = Показать одну из этих карт из руки, чтобы земля вошла неповёрнутой?
RevealNothing = Ничего не показывать
ChooseEntryOrder = Замещающие эффекты выхода какого перманента применить первыми?
ChooseEntryReplacement = Какой замещающий эффект выхода применить следующим?
ChooseDredge = Применить землечерпание вместо взятия карты? Выберите карту на кладбище или подтвердите без выбора, чтобы взять карту.
ChooseDrawReplacement = Какой замещающий эффект применить к этому взятию карты следующим?
ChooseLifeGainReplacement = Какой замещающий эффект применить к этому получению жизней?
CastYourVote = Проголосуйте: выберите один вариант.
VotesSoFar = Голоса: { $ballots }
BallotFor = { $voter } за { $choice }
ChoicesSoFar = Выборы: { $choices }
ChoiceToSacrifice = { $player } жертвует { $object }
ChoiceToDiscard = { $player } сбрасывает { $object }
ChoiceToDestroy = { $player } уничтожает { $object }
ChoiceToReturn = { $player } возвращает { $object }
SacrificeToEnter =
    { $count ->
        [one] Пожертвовать { $count } подходящим перманентом, чтобы эта карта вышла?
        [few] Пожертвовать { $count } подходящими перманентами, чтобы эта карта вышла?
        [many] Пожертвовать { $count } подходящими перманентами, чтобы эта карта вышла?
       *[other] Пожертвовать { $count } подходящими перманентами, чтобы эта карта вышла?
    }
ChooseSacrificeCount = Сколькими перманентами вы пожертвуете? ({ $min }–{ $max })
ChooseEnergyPayment =
    Заплатите энергию ({ $min }–{ $max }); жетоны могут получить до { $count } { $count ->
        [one] повёрнутого перманента
        [few] повёрнутых перманентов
        [many] повёрнутых перманентов
       *[other] повёрнутого перманента
    }
NounTappedForCounters =
    { $count ->
        [one] повёрнутый перманент для получения жетона
        [few] повёрнутых перманента для получения жетона
        [many] повёрнутых перманентов для получения жетона
       *[other] повёрнутого перманента для получения жетона
    }
NounForTimeCounter =
    { $count ->
        [one] перманент или карта, получающие ещё один жетон времени
        [few] перманента или карты, получающие ещё по одному жетону времени
        [many] перманентов или карт, получающих ещё по одному жетону времени
       *[other] перманента или карты, получающих ещё по одному жетону времени
    }
ChooseCounterKind = Выберите вид жетона
LogCountersStun =
    { $count ->
        [one] жетон оглушения
        [few] жетона оглушения
        [many] жетонов оглушения
       *[other] жетона оглушения
    }
LogCountersFinality =
    { $count ->
        [one] жетон окончательности
        [few] жетона окончательности
        [many] жетонов окончательности
       *[other] жетона окончательности
    }
ChooseCommander = Выбрать / заменить
ChoosePartner = + Партнёр
ChooseDeck = Выберите колоду
ChooseDeckToBegin = Откройте стол и выберите колоду в комнате. Друзья смогут присоединиться через поиск столов.
ChooseGateway = Выберите шлюз
ChooseGatewayFirst = Выберите шлюз для входа или регистрации.
LibraryReadFailed = Не удалось прочитать ответ библиотеки. Попробуйте снова.
ChoosePrintShort = Иллюстрация
LibraryEmpty = Опубликованных колод пока нет. Вы можете собрать свою.
LibraryLoading = Загрузка вашей библиотеки…
LibraryRetry = Повторить
LibraryBack = Назад
LibraryMain = Основная колода
LibrarySide = Сайдборд
LibraryCommanders = Командиры
LibraryCounts =
    { $count ->
        [one] { $count } карта · сайдборд: { $sideboard }
        [few] { $count } карты · сайдборд: { $sideboard }
        [many] { $count } карт · сайдборд: { $sideboard }
       *[other] { $count } карты · сайдборд: { $sideboard }
    }
ChooseNewPassword = Выберите новый пароль
HandingOver = передача комнаты…
RemovingPlayer = освобождаем место…
CombatShareTitle = Назначьте боевые повреждения
CombatShareRecipient = Существо, получающее повреждения
CombatShareConfirm = Назначить эти повреждения
CombatShareProgress = Получатель { $current } из { $total }
CombatSharePool = Доступно повреждений: { $amount }
CombatShareRemaining = Останется повреждений: { $amount }
CombatShareMinimum = Минимум · { $amount }
CombatShareLethal = Смертельные · { $amount }
CombatShareAll = Все · { $amount }
CombatShareTrampleTarget = Пробивной удар → { $target }
CombatShareTrampleExact = Этой цели наносится { $amount } повреждений
CombatShareTramplePending = Избыток проходит после назначения смертельных повреждений всем блокирующим
CombatShareTrampleBlocked = Это распределение не даёт пробивному удару пройти дальше
CastFirstQuestion = Разыграть { $spell }: { $question } – оплата позже
ChooseMutatePosition = Выберите способ объединения
ChooseSpellEnding = Куда отправится заклинание?
SpellEndingHand = Вернётся в вашу руку (выкуп)
SpellEndingRebound = В изгнание, бесплатно разыграть в следующее поддержание (отскок)
SpellEndingAdventure = В изгнание, в приключение
SpellEndingOmen = Замешать в библиотеку владельца (знамение)
SpellEndingExile = В изгнание
ChooseDungeon = Выберите подземелье
ChooseDungeonRoom = Выберите следующую комнату
PayOrPass = Нужно заплатить ману. Нажмите на землю, чтобы добавить или убрать её; ничто не повернётся до оплаты.
PayGo = Оплатить
PayCostHint = Заполненные символы оплачены, кольца ещё открыты. Нажмите на источник на столе, чтобы добавить или убрать его; ничто не повернётся до оплаты.
PayCancelHint = Отмена
PaySpareHint = На { $spare } больше, чем нужно: их мана останется в запасе
PayResetHint = Восстановить предложенный вариант
PaymentShort = Недостаточно маны: для открытых символов не осталось источников.
ChooseTextReplacement = Выберите старое слово и его замену
ChooseRequiredMana = Выберите мана-способность земли
ChooseManaPayment = Сколько маны вы заплатите? ({ $min }–{ $max }; предотвратить до { $amount } повреждений)
ChooseVariableMana = Сколько маны вы заплатите? ({ $min }–{ $max })
ChooseVariableEnergy = Сколько энергии вы заплатите? ({ $min }–{ $max })
ChooseVariableLife = Сколько жизней вы заплатите? ({ $min }–{ $max })
ChooseDamageSource = Выберите источник повреждений
LogFromStack = из стека
LogIntoStack = в стек
ChooseDamageEffect = Выберите эффект, который изменит повреждения следующим
SacrificeForPlayer = { $player } жертвует выбранными перманентами. { $selection }
AttackAim = Цель: { $defender } · назначено: { $count }
AttackRemaining = Атаковать всеми оставшимися → { $defender }
AttackWithdrawAll = Отозвать всех атакующих
AttackListHide = Скрыть список ▾
AttackListShow = Показать список ({ $count }) ▸
AttackSend = Атаковать: { $card } → { $defender }
AttackWithdraw = Отозвать: { $card } → { $defender }
AttackDraftHint = Выберите защищающегося, затем существ. Отзовите атакующего здесь, чтобы назначить его заново. Подтвердите, когда будете готовы.
AttackPage = Страница { $page } из { $total }
BlockDraftHint = Выберите атакующего, затем блокирующих его существ. Выберите блокирующего снова, чтобы отозвать его. Подтвердите, когда будете готовы.
BlockAim = Атакующий: { $attacker } · блокируют: { $count }
BlockSend = Блокировать: { $blocker } → { $attacker }
BlockWithdraw = Отозвать: { $blocker } → { $attacker }
NounCards =
    { $count ->
        [one] карта
        [few] карты
        [many] карт
       *[other] карты
    }
NounTargets =
    { $count ->
        [one] цель
        [few] цели
        [many] целей
       *[other] цели
    }
NounCardsFromLibrary =
    { $count ->
        [one] карта из вашей библиотеки
        [few] карты из вашей библиотеки
        [many] карт из вашей библиотеки
       *[other] карты из вашей библиотеки
    }
NounCardsFromLibraryOrGraveyard =
    { $count ->
        [one] карта из вашей библиотеки или кладбища
        [few] карты из вашей библиотеки или кладбища
        [many] карт из вашей библиотеки или кладбища
       *[other] карты из вашей библиотеки или кладбища
    }
NounCardsFromLibraryTappedAndHand =
    { $count ->
        [one] карта из вашей библиотеки (выходит повёрнутой)
        [few] карты из вашей библиотеки (первая выходит на поле битвы повёрнутой, вторая идёт в руку)
        [many] карт из вашей библиотеки (первая выходит на поле битвы повёрнутой, вторая идёт в руку)
       *[other] карты из вашей библиотеки (первая выходит на поле битвы повёрнутой, вторая идёт в руку)
    }
NounCardsToTop =
    { $count ->
        [one] карта, чтобы положить наверх библиотеки
        [few] карты, чтобы положить наверх библиотеки
        [many] карт, чтобы положить наверх библиотеки
       *[other] карты, чтобы положить наверх библиотеки
    }

ChoiceToGiveControl = { $player } передаёт контроль над { $object }
