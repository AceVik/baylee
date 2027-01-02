KindSorcery = Волшебство
KindArtifact = Артефакт
KindKindred = Родство
KindEnchantment = Чары
KindPlaneswalker = Planeswalker
KindBattle = Битва
KindLand = Земля
KindOther = Другое
GroupCreatures = Существа
GroupPlaneswalkers = Planeswalker
GroupInstants = Мгновенные заклинания
GroupSorceries = Волшебство
GroupArtifacts = Артефакты
GroupEnchantments = Чары
GroupBattles = Битвы
GroupLands = Земли
GroupOther = Другое
SortName = А–Я
SortCost = Стоимость
SortType = Тип
SortBy = Сортировка: { $order }
PaneCards = Карты ({ $count })
PaneDeck = Колода ({ $count } / { $sideboard })
LeaveWithoutSaving = Выйти без сохранения
BackToDecks = ‹ Колоды
EditingADeck = Редактирование колоды
ANewDeck = Новая колода
SaveDeck = Сохранить колоду
HideFilters = Скрыть фильтры
ShowFilters = Фильтры
ClearFilters = Очистить
PoolTally = Карт: { $count } из { $total }{ $suffix }
PoolNarrow = { " " }– показано { $count }, продолжайте вводить для уточнения
NothingMatches = ничего не найдено – попробуйте убрать фильтры
NoPrintings = нет изданий
LookingForPrintings = поиск других изданий…
NoCatalogOnlyThis = Не удалось загрузить другие издания. Показано исходное издание.
ReferencePrinting = Исходное издание
AllSets = Все
FinishPlain = Обычная
FinishFoil = Фольгированная
FinishEtched = Травлёная
AddPrinting = Добавить
CountInZone = В зоне «{ $zone }»: { $count }
ZoneDeck = колода
ZoneSideboard = сайдборд
NoArtForPrinting = для этого издания нет иллюстрации
NoRulesText = нет текста правил – у этого шлюза нет каталога карт
AddToDeck = + колода
AddToSideboard = + сайдборд
MoveToSideboard = → сайдборд
MoveToDeck = → колода
RemoveCard = удалить
IsCommander = командир ✓
SetCommander = назначить командиром
HeldInDeck = В колоде: { $count }
HeldInSideboard = В сайдборде: { $count }
HeldInBoth = В колоде: { $count }, в сайдборде: { $sideboard }
CoverageGenerated = не проверена
CoveragePartial = частично
CoverageStub = ещё не сделана
TabMain = Основная: { $count }
TabSide = Сайдборд: { $count }
EmptyTheDeck = Очистить колоду
DroppedCards = убрано: { $card }
TooManyLines = Не более { $count } разных карт в каждом списке.
TooManyCards = Не более { $count } карт в каждом списке.
CardGoneFromPool = { $card } больше нет в наборе карт.
CommanderNoLongerEligible = { $card } больше не может быть командиром – колода будет сохранена без него.
ThinOnLands =
    { $count ->
        [one] { $count } земля на { $total } карт – мало для этой кривой.
        [few] { $count } земли на { $total } карт – мало для этой кривой.
        [many] { $count } земель на { $total } карт – мало для этой кривой.
       *[other] { $count } земли на { $total } карт – мало для этой кривой.
    }
ShakyCards =
    { $count ->
        [one] { $count } карта пока не играбельна: { $names }. Колода сохраняется, но ни одна игра её не примет, пока карта не заменена.
        [few] { $count } карты пока не играбельны: { $names }. Колода сохраняется, но ни одна игра её не примет, пока они не заменены.
        [many] { $count } карт пока не играбельны: { $names }. Колода сохраняется, но ни одна игра её не примет, пока они не заменены.
       *[other] { $count } карты пока не играбельны: { $names }. Колода сохраняется, но ни одна игра её не примет, пока они не заменены.
    }
CardUnderneath = ПОД НИМ
CardAttached = ПРИКРЕПЛЕНО
WaitingForPlayer = Ожидание игрока { $player }
WaitingForPlayers = Ожидание игроков: { $count }
WaitingForHeldSeat = Ожидание компьютера – { $player } отсутствует
DeclinePayment = Не платить
DeclinePaymentCast = Не платить – заклинание вернётся
DeclinePact = Не платить – вы проиграете
AiSaidHead = { $player } думает
AiSaidThinking = Рассуждение: { $thought }
AiSaidChose = Выбор: { $choice }
AiSaidCost =
    { $count ->
        [one] { $count } токен, { $seconds } с
        [few] { $count } токена, { $seconds } с
        [many] { $count } токенов, { $seconds } с
       *[other] { $count } токена, { $seconds } с
    }
MaskChoose = Выберите существо для разыгрывания лицом вниз (X = { $x }) или откажитесь
MaskReceipt = Фактическая оплата маной: { $mana }; фиксированные затраты на активацию: { $fixed_cost }
CommandChoose = Выберите карту, которую этот игрок должен сыграть, если может
ConfirmFaceDown = Разыграть лицом вниз
DeclineCast = Отказаться от разыгрывания
TextReplacementSummary = Замена слова: { $from } → { $to }
TextOldWord = Старое слово
TextNewWord = Новое слово
RequiredManaProgress =
    { $count ->
        [one] Обязательно – выполнена { $count } активация
        [few] Обязательно – выполнены { $count } активации
        [many] Обязательно – выполнено { $count } активаций
       *[other] Обязательно – выполнено { $count } активации
    }
DecidingFor = Вы принимаете решения за игрока { $player }
ForPlayer = Для игрока { $player }: { $question }
ControlTakesYourTurn = { $player } контролирует ваш ход
ControlDecidesForYou = { $player } принимает решения за вас
ControlDecidesForOther = { $controller } принимает решения за игрока { $player }
ControlUnderYours = Контролируется
ControlUnderYoursShown = Показано
