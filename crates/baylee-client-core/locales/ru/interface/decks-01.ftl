DeckAppearance = Внешний вид колоды
DeckAppearanceOffline = Войдите в Central, чтобы выбрать протекторы и коврик.
DeckAppearancePrivate = Сохраните колоду в библиотеке Central, чтобы выбрать её внешний вид.
DeckAppearanceSleeve = Протекторы
DeckAppearanceMat = Коврик
DeckAppearanceDefault = Стандартный дизайн
DeckAppearanceNoItems = У вас ещё нет дизайна для этого слота.
DeckAppearanceApply = Применить к этой колоде
DeckAppearanceSaved = Сохранено для этой колоды
DeckAppearanceCurrent = Выбрано для этой колоды
DeckAppearanceUnavailable = Выбранный дизайн недоступен.
DeckAppearanceRetry = Повторить
DeckAppearanceChanged = Выбор изменён на другом устройстве. Загрузите колоду заново, чтобы продолжить.
DeckAppearanceFailed = Central не смог загрузить или сохранить этот выбор.
DeckAppearancePrevious = Предыдущая страница
DeckAppearanceNext = Следующая страница
DeckAppearanceNoDecks = Ваша личная библиотека колод пуста.
DeckAppearanceChooseDeck = Выберите колоду
SpiresCircles = Обведите два цвета для этого экземпляра
SpiresNeedsCircles = Для Cryptic Spires нужны два обведённых цвета. Выберите их при выборе издания.
SpiresOutsideIdentity = Обведённые цвета Cryptic Spires выходят за пределы цветовой идентичности командира.
DeckStatistics = Статистика
DeckMigrateOpen = Импорт сохранённых колод
DeckMigrateDevice = С этого устройства
DeckMigrateGateway = С выбранного шлюза
DeckMigrateHelp = Скопировано в Central. Оригиналы остаются доступны.
DeckMigrateProgress = Проверено: { $scanned } · Импортировано: { $imported }
DeckMigrateFailed = Импорт приостановлен. Проверьте источник и соединение, затем повторите попытку. Сохранённые колоды останутся в коллекции.
DeckMigrateDone = Импорт завершён
DeckHistory = История
DeckSaved = колода сохранена
DeckDeleted = колода удалена
DeckIsSaved = Сохранено
PrintingAt = { $position } из { $total }
DeckNameLabel = НАЗВАНИЕ КОЛОДЫ
DeckMakeup =
    { $lands } { $lands ->
        [one] земля
        [few] земли
        [many] земель
       *[other] земли
    } · { $creatures } { $creatures ->
        [one] существо
        [few] существа
        [many] существ
       *[other] существа
    } · { $spells } { $spells ->
        [one] другое заклинание
        [few] других заклинания
        [many] других заклинаний
       *[other] другого заклинания
    }
DeckEmptyHint = пусто – нажмите на карту слева, чтобы добавить её
DeckNeedsName = Колоде нужно название.
DeckNameTooLong = Слишком длинное название (не более 64 символов).
DeckIsEmpty = Колода пуста.
DeckTooSmall =
    { $count ->
        [one] { $count } карта – для собранной колоды нужно не менее { $min }.
        [few] { $count } карты – для собранной колоды нужно не менее { $min }.
        [many] { $count } карт – для собранной колоды нужно не менее { $min }.
       *[other] { $count } карты – для собранной колоды нужно не менее { $min }.
    }
SideboardTooBig = В сайдборде обычно не более { $count } карт.
DecksSortSaved = последнее сохранение
DecksSortName = название
DecksSortFormat = формат
DecksSortColours = цвета
DeckMeta = { $count } · СБ { $sideboard }
DecksNextGame = следующая игра
DecksUnplayable =
    { $count ->
        [one] { $count } карта пока не играбельна
        [few] { $count } карты пока не играбельны
        [many] { $count } карт пока не играбельны
       *[other] { $count } карты пока не играбельны
    }
DecksBlockedOne = { $card } здесь заблокирована
DecksBlockedMany = Здесь заблокировано карт: { $count }
BuildBlocked = здесь заблокирована
DecksSearchHint = Поиск колод…
DecksSortBy = Сортировка: { $order }
DecksNoMatch = Нет колод по запросу «{ $query }»
DecksDuplicate = Дублировать
DecksHistory = История…
DecksFavourite = В избранное
DecksUnfavourite = Убрать из избранного
DecksEmptyTitle = Ваша полка пуста – начните со встроенной колоды, создайте свою или импортируйте список.
DecksNewTileHint = или импортируйте список – Ctrl/Cmd+V либо перетащите файл
DecksNewTileTouch = или импортируйте список ›
BuildUntitled = Новая колода
BuildSave = Сохранить
BuildNothingToSave = Нечего сохранять
BuildUnsavedOne = Не сохранено · 1 изменение
BuildUnsavedMany = Не сохранено · изменений: { $count }
BuildSaving = Сохранение…
BuildSavedNow = Сохранено · только что
BuildSavedAgo = Сохранено · { $count } мин назад
BuildSaved = Сохранено
BuildNotSaved = Ещё не сохранено
BuildSaveFailed = Не удалось сохранить
BuildRename = Переименовать
BuildEmptyDeck = Очистить колоду…
BuildSettings = Настройки редактора
BuildDiscardQuestion = Отменить изменения?
BuildDiscardBody = В этой колоде есть несохранённые изменения. Черновик останется на устройстве, пока вы его не сохраните или не отмените.
BuildKeepEditing = Продолжить редактирование
BuildDiscard = Отменить изменения
BuildDraftRestored = Ваш несохранённый черновик восстановлен
BuildSyntax = синтаксис
BuildSyntaxTitle = Возможности поиска
BuildSyntaxType = строка типа содержит
BuildSyntaxText = текст правил содержит
BuildSyntaxColour = содержит как минимум эти цвета
BuildSyntaxIdentity = цветовая идентичность входит в
BuildSyntaxMana = мана-ценность
BuildSyntaxPower = сила (также tou, loy)
BuildSyntaxCost = мана-стоимость содержит эти символы
BuildSyntaxCommander = может возглавлять колоду
BuildSyntaxPartial = работает с известным пробелом
BuildSyntaxNot = не
BuildSyntaxExact = точное название
BuildSyntaxOr = любой из
BuildSyntaxRarity = редкость издания
BuildSyntaxSet = издана в этом выпуске
BuildSyntaxFormat = допустима в этом формате
BuildSyntaxBanned = запрещена в этом формате (также restricted:)
BuildFilters = Фильтры
