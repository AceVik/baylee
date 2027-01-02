BuybackPriceLife = заплатить { $amount } жизней
BuybackPriceSacrifice =
    { $count ->
        [one] пожертвовать перманентом
        [few] пожертвовать { $count } перманентами
        [many] пожертвовать { $count } перманентами
       *[other] пожертвовать { $count } перманентами
    }
BuybackPriceDiscard =
    { $count ->
        [one] сбросить карту
        [few] сбросить { $count } карты
        [many] сбросить { $count } карт
       *[other] сбросить { $count } карты
    }
BuybackPriceDiscardRandom =
    { $count ->
        [one] сбросить случайную карту
        [few] сбросить { $count } случайные карты
        [many] сбросить { $count } случайных карт
       *[other] сбросить { $count } случайной карты
    }
SuspendCard = Отсрочка
PileRow = Стопка { $pile }: { $cards }
EmptyPile = нет карт
DifferentManaValues = Выберите цели с разной мана-стоимостью
RiotAsk = Бунт: выйти с жетоном +1/+1? (Иначе получит ускорение)
RiotAskNamed = Бунт ({ $permanent }): выйти с жетоном +1/+1? (Иначе получит ускорение)
UnleashAsk = Высвобождение: выйти с жетоном +1/+1? (С ним нельзя блокировать)
UnleashAskNamed = Высвобождение ({ $permanent }): выйти с жетоном +1/+1? (С ним нельзя блокировать)
HudSuspected = Под подозрением
HudMonstrous = Чудовищное
HudRenowned = Прославленное
HudSaddled = Оседлано
HudSolved = Раскрыто
HudHarnessed = Обуздано
HudGoaded = Разъярено
HudGoadedRule = Разъярено: атакует в каждом бою, если может, и притом не того игрока, который его разъярил, если может
HudReturning = Вернётся сама
AlreadyMonstrous = Уже чудовищное: ничего не произойдёт
AlreadyHarnessed = Уже обуздано: ничего не произойдёт
HudDoesNotUntap = Не разворачивается
OpeningHandBattlefieldAsk = Стартовая рука: начать игру с этой картой на поле битвы?
OpeningHandRevealAsk = Стартовая рука: показать эту карту из стартовой руки?
HintClickHand = Нажмите на карту в руке
HintClickBoard = Нажмите на выбранный вариант
HintTypeToFilter = Введите текст для поиска
NoAbilities = Нет способностей
LevelShort = Ур. { $level }
LevelLong = Уровень { $level }
ClassLevel = Уровень класса { $level }
AdditionalVoteAsk = Проголосовать ещё раз?
SearchLibraryAsk = Найти в библиотеке и затем перетасовать её? Выберите «Нет», чтобы искать только на кладбище.
FilterPlaceholder = введите текст для поиска…
PutInOrder = Расположите по порядку
OrderGraveyard = Упорядочьте карты кладбища: первая карта будет сверху
OrderOnTop = Верните карты наверх: первая карта окажется сверху
OrderOnBottom = Положите карты вниз: последняя карта окажется в самом низу
OrderOnTopOf = Верните карты наверх библиотеки игрока { $player }: первая карта окажется сверху
OrderOnBottomOf = Положите карты вниз библиотеки игрока { $player }: последняя карта окажется в самом низу
TriggerOrderPrompt = Упорядочьте сработавшие способности: первая разрешится первой
ScryPrompt = Прорицание: оставьте карты сверху или положите их вниз
LookAtTopOf = Библиотека игрока { $player }: оставьте карты сверху или положите их вниз
SurveilPrompt = Оставьте карты сверху или положите на кладбище
DiscardToLibraryPrompt = Сбросьте карту на кладбище или положите её наверх библиотеки
TheGameIsOver = Игра окончена
UseManaAnyType = Использовать North Star, чтобы оплатить мана-стоимость этого заклинания маной любого типа? Дополнительные затраты оплачиваются как обычно.
RemoveCountersInsteadOfUntapping = Удалить { $count } { $counters } вместо разворота? «Нет» выбирает другой эффект замещения.
MiracleStackAbility = Чудо. Вы можете разыграть показанную карту за её стоимость чуда.
SuspendCountdownStackAbility = Отсрочка. Удалите с карты один жетон времени.
SuspendCastStackAbility = Отсрочка. Вы можете разыграть карту из изгнания без оплаты её мана-стоимости.
ReboundStackAbility = Отскок. Вы можете разыграть карту из изгнания без оплаты её мана-стоимости.
RevealForMiracle = Показать взятую карту для чуда? Разыграть её можно будет позже.
RevealNamedForMiracle = Показать { $card } для чуда? Разыграть её можно будет позже.
DrawOfferedBy = { $player } предлагает ничью. Принять?
CommanderToCommandZone = Переместить командира в командную зону?
ReturningCommanderToCommandZone = Переместить командира в командную зону? Из изгнания он сам вернётся на поле битвы.
CommanderInsteadOfHand = Ваш командир должен попасть в руку. Вместо этого переместить его в командную зону?
CommanderInsteadOfLibrary = Ваш командир должен попасть в библиотеку. Вместо этого переместить его в командную зону?
UseRegenerationShield = Использовать щит регенерации? «Нет» использует собственную регенерацию перманента и сохраняет щит.
UseShieldCounter = Использовать жетон щита вместо регенерации?
UseDamageClearingReplacement = Заменить уничтожение снятием всех отмеченных повреждений? «Нет» выбирает другой применимый эффект замещения.
ReplaceDestructionBy = Заменить уничтожение тем, что делает { $card }? «Нет» выбирает другой применимый эффект замещения.
UnspentManaBy = Превратить неизрасходованную ману так, как говорит { $card }, вместо её потери? «Нет» выбирает другой эффект.
AttackInstead = Что атакует существо? Выберите одно из этого или ничего, чтобы атаковать игрока.
ApplyAdditionalCountersNext =
    Применить дополнительно { $count } { $count ->
        [one] жетон
        [few] жетона
        [many] жетонов
       *[other] жетона
    } каждого вида? «Нет» сначала применяет другой эффект замещения.
ApplyAdditionalCountersOfKindNext = Применить дополнительно { $count } { $kind }? «Нет» сначала применяет другой эффект замещения.
ContinueRemovingCounters =
    Удалить ещё до { $count ->
        [one] одного жетона
        [few] { $count } жетонов
        [many] { $count } жетонов
       *[other] { $count } жетона
    }? «Нет» прекращает удаление.
UseTheOptionalAbility = Эта способность необязательна. Использовать её?
TokenOffer = Создать фишки: { $accepted } вместо { $declined }?
TokenOfferCopy = Выберите перманент, чтобы создать фишки: { $accepted } вместо { $declined }. Можно не выбирать ничего.
TokenOfferAgain = { $question } (Если откажетесь, вопрос повторится после других замен.)
TokenOfferKind = { $count }× «{ $token }»
TokenOfferCard = { $count }× копия «{ $card }»
TokenOfferChosen = { $count }× его копия
TokenOfferOthers = { $count }× «другая фишка»
TopOfLibraryOrBottom = Ваша карта отправляется в библиотеку. Положить её наверх? («Нет» кладёт её вниз.)
SecondFromTopOrBottom = Ваша карта отправляется в библиотеку. Положить её второй сверху? («Нет» кладёт её вниз.)
ClashPutOnBottom = Положить показанную карту вниз библиотеки? («Нет» оставляет её сверху.)
TakeOneOfType = Положите в руку не более одной карты типа { $card_type }
SkipTurnToUntap = Пропустить этот ход, чтобы развернуть этот перманент?
GuessNamedCardInHand = Угадайте: есть ли у игрока { $player } в руке карта с выбранным названием?
RevealHandForGuessInHand = { $player } предполагает, что у вас в руке есть названная карта. Показать руку? (Если предположение неверно, вы возьмёте карту.)
RevealHandForGuessNotInHand = { $player } предполагает, что у вас в руке нет названной карты. Показать руку? (Если предположение неверно, вы возьмёте карту.)
YesOrNo = Да или нет?
OfferADraw = Предложить ничью
Concede = Сдаться
Watch = Смотреть
StopWatching = Перестать смотреть
SpectatorCount = Зрителей: { $count }
TableWatchOn = Зрители разрешены
TableWatchOff = Зрители запрещены
StoppedWatching = Вы перестали смотреть
YouAreWatching = Вы смотрите игру
ConcedeConfirm = Сдаться? Нажмите ещё раз
ConcedeYourself = Сдаться самостоятельно
ConcedeYourselfConfirm = Сдаться самостоятельно? Нажмите ещё раз
LeaveTable = Покинуть стол
LeftTheTable = Вы покинули стол
LeaveTableConfirm = Выйти? Нажмите ещё раз
LeaveTableCost = Компьютер продолжит игру за вас.
LeaveTableCostOffline = Эта игра завершится.
LeaveTableCostTower = Дуэль приостановится. Вы сможете вернуться в любое время.
LeftTowerTable = Дуэль Башни приостановлена – вы можете вернуться к столу в любое время.
RevealedBy = { $player } показывает
RevealedWaiting = Ещё { $count }
RevealedHint = Наведите на карту, чтобы увеличить её
RevealNext = Далее
RevealDone = Готово
HoldingPriority = Больше не спрашивать
HoldRelease = Спросить ещё раз
ArmedPlay = Сыграть эту карту
ArmedActivate = Активировать способность
ArmedSuspend = Заплатить { $cost } и отложить
TraySuspended = Отложено: { $count }
ArmedSuspendNow = Отложить эту карту
ArmedForetell = Заплатить { $cost } и предсказать
ArmedForetellNow = Предсказать эту карту
ArmedCancel = Пока нет
AimNext = Следующая цель
DeclareNone = Нет
KeepHand = Оставить
TakeMulligan = Маллиган

LuckOfferAsk = Стартовая рука: начать игру с картой { $card } на поле битвы с жетоном удачи на ней? Если вы это сделаете, изгоните карту из своей руки.
LuckOfferYes = На поле битвы, изгнать карту
LuckOfferNo = Оставить в руке

ExertAttacker = Изнурить это атакующее существо? Оно не развернётся во время вашего следующего шага разворота.

ExertNamedAttacker = Изнурить { $card }? Это существо не развернётся во время вашего следующего шага разворота.

SearchAndShuffleAsk = Поискать в вашей библиотеке, а затем перетасовать её?

OrderBothEnds = Положите каждую карту на верх или под низ вашей библиотеки. Упорядочите каждую стопку сверху вниз.
