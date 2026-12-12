ReplaysPerkTimeline = Хронология ходов
ReplaysPerkPerspectives = Все точки зрения и руки
ReplaysPerkDeterministic = Проверка детерминированности движка
ReplaysPlayNow = Играть
ReplaysCount = Матчей: { $shown } / { $total }
ReplaysViewDetailed = Подробный вид
ReplaysPlayers = Игроков: { $count }
ReplaysExact = Точно
TriggerOrderWins = Этот порядок приносит победу: оппонент проигрывает первым.
TriggerOrderSurvives = Этот порядок спасает вас от поражения.
TriggerOrderRemembered = Как вы упорядочивали их раньше.
TriggerOrderCountedLater = То, что подсчитывается, появляется первым.
TriggerOrderShuffleFirst = Сначала перемешайте, затем посмотрите верх библиотеки.
TriggerOrderLookFirst = Сначала посмотрите верх, затем возьмите карту.
TriggerOrderInformFirst = Сначала посмотрите больше, затем решайте.
TriggerOrderSourceStays = Карта остаётся, пока не завершатся остальные её срабатывания.
TriggerOrderRemovalFirst = Сначала удалите, затем усилите.
TriggerOrderOpponentFirst = Оппонент получит удар раньше вас.
TriggerOrderGainFirst = Сначала получите жизни, затем потеряйте.
TriggerOrderNoOpinion = Здесь ни один порядок не выделяется.
RowTriggerOrder = Порядок срабатываний
HelpTriggerOrder = Когда несколько ваших способностей срабатывают одновременно, клиент предлагает порядок и запоминает пары, которые вы меняете местами.
TriggerOrderAccept = Продолжать без вопроса
TriggerOrderAcceptDetail = Автоматически использует запомненный порядок, когда все пары в нём известны.
TriggerOrderNothingKept = Пока ничего не запомнено
TriggerOrderKept = Запомнено пар: { $count }
TriggerOrderHow = Верхняя разрешается первой. Перетащите строку или поднимите её пробелом и переместите стрелками.
TriggerOrderChooseTarget = Цель выбирается после этого
TriggerOrderChooseMode = Режим выбирается после этого
TriggerOrderOptional = Необязательно
TriggerOrderMark = Запомнено
TriggerOrderAbout = Описание: { $about }
TriggerOrderMoveUp = Разрешить раньше
TriggerOrderMoveDown = Разрешить позже
TriggerOrderResolvesFirst = Разрешается первой
TriggerOrderResolvesLast = Разрешается последней
TriggerOrderSplit = Упорядочить по одной
TriggerOrderJoin = Оставить вместе
HistoryBackToVersion = Вернуться к версии { $version }
CalendarJanuary = Янв
CalendarFebruary = Фев
CalendarMarch = Мар
CalendarApril = Апр
CalendarMay = Май
CalendarJune = Июн
CalendarJuly = Июл
CalendarAugust = Авг
CalendarSeptember = Сен
CalendarOctober = Окт
CalendarNovember = Ноя
CalendarDecember = Дек
RunicName = { $sigil } { $vessel }
RunicChalice = Чаша
RunicScepter = Скипетр
RunicPrism = Призма
RunicSeed = Семя
RunicTome = Фолиант
RunicHorn = Рог
RunicFlask = Флакон
RunicBulwark = Оплот
RunicBanner = Знамя
RunicLens = Линза
RunicDawn = Рассвет
RunicDusk = Сумерки
RunicRoot = Корни
RunicHearth = Очаг
RunicBloom = Цветение
RunicAsh = Пепел
RunicEmber = Уголёк
RunicLore = Предание
RunicPulse = Жизненная сила
RunicForge = Кузня
RunicVeil = Завеса
RunicValor = Доблесть
RunicFang = Клык
RunicEcho = Эхо
RunicWraith = Призрак
RunicStar = Звездопад
RunicEventDawn = В начале вашего поддержания
RunicEventDusk = В начале вашего заключительного шага
RunicEventRoot = Каждый раз, когда выходит земля под вашим контролем
RunicEventHearth = Каждый раз, когда выходит существо не-фишка под вашим контролем
RunicEventBloom = Каждый раз, когда выходит фишка существа под вашим контролем
RunicEventAsh = Каждый раз, когда умирает существо под вашим контролем
RunicEventEmber = Каждый раз, когда вы разыгрываете заклинание не-существа
RunicEventLore = Каждый раз, когда вы берёте карту, кроме первой карты на каждом вашем шаге взятия
RunicEventPulse = Каждый раз, когда вы получаете жизни
RunicEventForge = Каждый раз, когда выходит артефакт под вашим контролем
RunicEventVeil = Каждый раз, когда вы разыгрываете заклинание чар
RunicEventValor = Каждый раз, когда одно или несколько существ под вашим контролем атакуют
RunicEventFang = Каждый раз, когда существо под вашим контролем наносит боевые повреждения оппоненту
RunicEventEcho = Каждый раз, когда вы сбрасываете карту
RunicEventWraith = Каждый раз, когда умирает существо под контролем оппонента
RunicEventStar = Каждый раз, когда вы разыгрываете или копируете мгновенное заклинание или волшебство
RunicCharge =
    { $count ->
        [one] { $event }, положите { $count } жетон заряда на этот предмет.
        [few] { $event }, положите { $count } жетона заряда на этот предмет.
        [many] { $event }, положите { $count } жетонов заряда на этот предмет.
       *[other] { $event }, положите { $count } жетона заряда на этот предмет.
    }
RunicActivate =
    { $charges ->
        [one] { $mana }Удалите { $charges } жетон заряда с этого предмета: { $reward }. Активируйте из командной зоны.
        [few] { $mana }Удалите { $charges } жетона заряда с этого предмета: { $reward }. Активируйте из командной зоны.
        [many] { $mana }Удалите { $charges } жетонов заряда с этого предмета: { $reward }. Активируйте из командной зоны.
       *[other] { $mana }Удалите { $charges } жетона заряда с этого предмета: { $reward }. Активируйте из командной зоны.
    }
RunicOnce = Активируйте только один раз за ход.
RunicLimit = Активируйте только { $count } раз за ход.
RunicLegend = В начале вашего поддержания: { $reward }.
RunicRewardLife = Вы получаете { $count } жизней
