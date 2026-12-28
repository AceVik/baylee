CardFillRoundLarge = большие изображения, раунд { $round } из { $rounds }
CardFillMissing =
    { $count ->
        [one] на сервере нет одного изображения
        [few] на сервере нет { $count } изображений
        [many] на сервере нет { $count } изображений
       *[other] на сервере нет { $count } изображения
    }
CardFillDownloaded = Загружено { $size }
CardFillHours = { $hours } ч { $minutes } мин
CardFillMinutes = { $minutes } мин
CardFillSeconds = { $seconds } с
CardFillElapsed = Прошло { $time }
CardFillLeft = Осталось примерно { $time }
CardFillCache = Кэш: { $used } из { $budget }
CardFillIndicator = Изображения карт: { $status } · { $detail }
CheckFormat = Формат
CheckNoFormat = Без формата
CheckList = Список запретов
CheckNoList = Список формата
CheckFree = Формат не выбран, проверка не проводится.
CheckLegal = Допустимо для { $name }
CheckIllegal =
    { $count ->
        [one] Недопустимо для { $name }: одна проблема
        [few] Недопустимо для { $name }: { $count } проблемы
        [many] Недопустимо для { $name }: { $count } проблем
       *[other] Недопустимо для { $name }: { $count } проблемы
    }
CheckUnknown = Не удалось проверить допустимость для { $name }
CheckCountAtLeast =
    { $have } { $have ->
        [one] карта
        [few] карты
        [many] карт
       *[other] карты
    }, нужно не менее { $need }
CheckCountExactly =
    { $have } из { $need } { $need ->
        [one] карты
        [few] карт
        [many] карт
       *[other] карты
    }
CheckCount =
    { $have } { $have ->
        [one] карта
        [few] карты
        [many] карт
       *[other] карты
    }
CheckWaitsForPool = Проверка ожидает набор карт.
CheckNoStatuses = Не удалось проверить запреты, ограничения и доступность карт в формате: для этого нужна таблица карт шлюза.
CheckGatewayNoTable = Не удалось проверить запреты, ограничения и доступность карт в формате: у этого шлюза пока нет таблицы карт. Заполнить её должен его оператор. В рейтинговые игры всё равно можно: колоду проверит шлюз матча.
CheckNoShape = Размер колоды, количество экземпляров и командиры этого формата здесь не проверяются.
CheckCardsUnknown =
    { $count ->
        [one] Одну карту не удалось проверить: в таблице нет данных о ней в этом формате.
        [few] Не удалось проверить { $count } карты: в таблице нет данных о них в этом формате.
        [many] Не удалось проверить { $count } карт: в таблице нет данных о них в этом формате.
       *[other] Не удалось проверить { $count } карты: в таблице нет данных о них в этом формате.
    }
CheckUnscripted =
    { $count ->
        [one] У одной карты нет скрипта: она разрешена, но ничего не делает в игре.
        [few] У { $count } карт нет скрипта: они разрешены, но ничего не делают в игре.
        [many] У { $count } карт нет скрипта: они разрешены, но ничего не делают в игре.
       *[other] У { $count } карты нет скрипта: они разрешены, но ничего не делают в игре.
    }
ProblemUnknownCard = { $card } – карта, неизвестная этой сборке.
ProblemTooFew = В колоде { $have } карт; нужно не менее { $need }.
ProblemWrongSize = В колоде { $have } карт; нужно ровно { $need }.
ProblemTooManyCopies = { $card }: экземпляров { $have }, разрешено не более { $limit }.
ProblemSideboardTooBig = В сайдборде { $have } карт; разрешено не более { $limit }.
ProblemNoSideboard = В сайдборде { $have } карт; в этом формате он запрещён.
ProblemNoLeader = В колоде нет командира.
ProblemLeaders = Командиров: { $have }; в колоде может быть один или два, которые могут возглавлять её вместе.
ProblemNotALeader = { $card } не может быть командиром.
ProblemCannotLeadTogether = { $card } и { $other } не могут возглавлять одну колоду.
ProblemOutsideIdentity = { $card } не входит в цветовую идентичность командира.
ProblemLeadersNotTaken = В этом формате нет командиров.
ProblemBanned = { $card } запрещена в формате { $format }.
ProblemRestricted = { $card } ограничена в формате { $format }: разрешён один экземпляр, а не { $have }.
ProblemNotLegal = { $card } недопустима в формате { $format }.
ProblemListBanned = { $card } запрещена списком { $list }.
ProblemListRestricted = { $card } ограничена списком { $list }: разрешён один экземпляр, а не { $have }.
ProblemListBannedAsCommander = { $card } не может возглавлять колоду согласно списку { $list }.
BadgeBanned = Запрещена
BadgeRestricted = Ограничена
BadgeNotLegal = Недопустима
BadgeTooMany = Слишком много
BadgeOffColour = Вне цветов
BadgeNoLeader = Не может возглавлять
CheckOpen = Формат и список
CheckTitle = Ограничения этой колоды
CheckMore =
    { $count ->
        [one] и ещё одна
        [few] и ещё { $count }
        [many] и ещё { $count }
       *[other] и ещё { $count }
    }
RefusedNote = Список { $list } не допускает эту колоду.
RefusedTitle = Колода не соответствует списку { $list }
ListNone = Нет
ListNew = Новый список
ListCopy = Копировать
ListEdit = Изменить
ListRead = Просмотр
ListDelete = Удалить список
ListSave = Сохранить список
ListNameLabel = Название
ListSearchLabel = Найти карту
ListOfficial = Официальный
ListEmpty = В списке нет карт.
ListStatusBanned = Запрещена
ListStatusRestricted = Ограничена: один экземпляр
ListStatusBannedAsCommander = Запрещена как командир
ListTitle = Список запретов
ListTitleOfficial = Официальный список
ListCopyName = Копия { $name }
ListNewName = Мой список
ListNeedsGateway = Списки запретов хранятся на шлюзе; войдите на него.
FilterKeyList = В списке запретов
FilterNoLists = Списки запретов поступают со шлюза, но здесь их нет. Пока задано такое условие, список пуст.
GatewayConnecting = Подключение к шлюзу…
GatewaySearchPlaceholder = Поиск шлюзов по имени, адресу или версии…
GatewayGroupCompatible = В сети · Совместим
GatewayGroupIncompatible = В сети · Несовместимая версия
GatewayGroupOffline = Не в сети
GatewayFilterAll = Все
GatewayFilterCompatible = Совместимые
GatewayFilterIncompatible = Несовместимые
GatewayFilterOffline = Не в сети
GatewaySortLastUsed = Сортировка: недавние
GatewaySortName = Сортировка: имя
GatewaySortAddress = Сортировка: адрес
GatewaySortVersion = Сортировка: версия
GatewayRefresh = Обновить шлюзы
GatewayOfficialBadge = Официальный
GatewayLastUsedBadge = Недавние
GatewayCompatibleShort = Совместимый
GatewayIncompatibleShort = Несовместимый
GatewayEmptyGroup = В этой группе нет шлюзов.
GatewayNoMatches = Нет шлюзов, соответствующих поиску или фильтру.
GatewayClearSearch = Показать все шлюзы
SortDirAscHint = Порядок: по возрастанию (Asc)
SortDirDescHint = Порядок: по убыванию (Desc)
SortDirUnsetHint = Порядок: по умолчанию (Unset)
