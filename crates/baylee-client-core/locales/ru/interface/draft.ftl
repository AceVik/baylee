DraftTitle = Бустер-драфт
DraftSets = Полные выпуски
DraftBaylee = Бустеры Baylee
DraftCube = Куб
DraftOpen = Открытые столы
DraftAllSets = Все выпуски
DraftComplete = Полный
DraftMissing = Не хватает: { $count }
DraftPackPlay = игровой бустер
DraftPackDraft = драфт-бустер
DraftPackOther = бустер
DraftPackBaylee = бустер Baylee
DraftCards =
    { $count ->
        [one] { $count } карта
        [few] { $count } карты
        [many] { $count } карт
       *[other] { $count } карты
    }
DraftPacksEach =
    { $count ->
        [one] по { $count } бустеру каждому
       *[other] по { $count } бустера каждому
    }
DraftPacksOf = Бустеров: { $packs } по { $count } карт
DraftHolds = Карт: { $size }. { $parts }.
DraftSlotCommon =
    { $count ->
       *[other] обычных: { $range }
    }
DraftSlotUncommon =
    { $count ->
       *[other] необычных: { $range }
    }
DraftSlotRare =
    { $count ->
       *[other] редких: { $range }
    }
DraftSlotRareOrMythic =
    { $count ->
       *[other] редких или раритетных: { $range }
    }
DraftSlotAny = любой редкости: { $range }
DraftSlotSpecial = особых: { $range }
DraftSlotLand =
    { $count ->
       *[other] земель: { $range }
    }
DraftSlotOther = прочих: { $range }
DraftReplaced = Сыграть как напечатано нельзя, вместо неё другая карта: { $names }
DraftNotBuilt = Карт, которые ещё не готовы и не встречаются: { $missing } из { $all }.
DraftSearch = Поиск: выпуск или код
DraftYear = Год: { $year }
DraftYearAll = все
DraftDecade = { $year }-е
DraftNoMatch = Нет выпусков по запросу «{ $query }».
DraftClearSearch = Очистить поиск
DraftNoneComplete = В этой версии ещё нет полных выпусков.
DraftSetsFailed = Не удалось загрузить выпуски.
DraftNoPod = Открытых столов нет. Создайте свой.
# The gateway is older than the draft.
DraftNone = На этом сервере пока нет драфтов.
DraftChooseSet = Выберите выпуск.
DraftCubeHelp = Вставьте список или выберите одну из своих колод.
DraftCubeCount = Карт: { $cards } · нужно { $need }
DraftCubeSmall = Не хватает карт: { $count }
DraftCreate = Создать стол
DraftJoin = Войти
DraftSeats = Места
DraftRefresh = Обновить
DraftBack = Назад
DraftError = Драфт недоступен
DraftConfirm = Подтвердить
DraftStart = Начать драфт
DraftWaiting = Ждём, пока создатель стола начнёт.
DraftHost = хозяин
DraftChairOpen = свободно
DraftHouseFills = Свободные места займёт дом.
DraftPodClosed = Стол закрыт.
# After eight wrong passwords. Said under the password box of a locked pod.
DraftAskInvite = Слишком много неверных паролей. Подождите пять минут или попросите приглашение: оно сразу открывает стол.
# A draft that had begun and is no longer there.
DraftGone = Этого драфта больше нет. Сервер перезапустили или время вышло.
DraftLeavePod = Покинуть этот стол?
DraftLeaveAsk = Покинуть драфт? Дом доберёт карты за вас, а матчи будут проиграны.
DraftLeaveDone = Драфт окончен. После выхода его результаты и эту колоду уже не открыть.
DraftStay = Остаться
DraftLeave = Выйти
DraftPackOf = Бустер { $pack } из { $packs }
DraftPickOf = Выбор { $pick } из { $picks }
DraftPackShort = Б{ $pack } · { $pick }/{ $picks }
DraftPassLeft = передаём налево: { $name }
DraftPassRight = передаём направо: { $name }
DraftChoose = Выберите карту
DraftPickCard = Взять: { $name }
DraftPick = Взять
DraftSending = Отправка…
DraftPickedForYou = Выбрано за вас: { $name }
DraftNextPack = Ждём следующий бустер
DraftStillPicking = Ещё выбирают: { $count }
DraftLastPick = Последний выбор
DraftPool = Ваши карты
DraftMoved = Этот бустер уже передан. Выберите ещё раз.
DraftCreatures = Существ: { $count }
DraftOthers = прочих: { $count }
DraftLands = земель: { $count }
DraftPoolEmpty = Здесь появятся выбранные карты.
DraftByColour = Цвет
DraftByCurve = Кривая
DraftByOrder = Порядок
DraftColourless = Бесцветные
DraftManaValue = Мана-стоимость { $value }
DraftSideboard = Сайдборд · { $count }
DraftBuildTitle = Соберите колоду
DraftAuto = Предложить
DraftSuggestLands = Предложить земли
DraftReady = Готово
DraftDeckCount = { $spells } + земли: { $lands } = { $total } / { $least }
DraftAddMore = Добавьте ещё карт: { $count }
DraftReadyAsk = Зарегистрировать эту колоду? Изменить её потом нельзя.
DraftKeepBuilding = Продолжить сборку
DraftAutoAsk = Заменить вашу колоду предложенной?
DraftReplace = Заменить
DraftLocked = Колода принята. Ждём игроков: { $count }.
DraftNotHandedIn = Ваша колода не принята: { $reason }
DraftTimeRanOut = Время вышло: зарегистрирована предложенная колода.
DraftRoundOf = Раунд { $round } из { $rounds }
DraftYourMatch = Ваш матч: { $name }
DraftPlay = Играть
DraftMatchRunning = Ваш матч идёт
DraftRejoin = Вернуться в игру
DraftWaitMatches = Ждём другие матчи (идёт: { $count })
DraftDone = Драфт завершён
DraftSaveDeck = Сохранить в мои колоды
DraftRank = Место
DraftPlayer = Игрок
DraftRecord = Счёт
DraftRoundShort = Р{ $round }
DraftWon = В { $name }
DraftLost = П { $name }
# Lost because nobody was at the match for ten minutes.
# Arguments: name
DraftLostAway = П { $name } (не было)
DraftDrawn = Н { $name }
DraftLegend = В победа · П поражение · Н ничья · – не сыграно
DraftPlaying = играет: { $name }
DraftVersus = против { $name }
DraftLineLost = Связь потеряна. Повторяем…
DraftHousePicks = Когда время выйдет, за вас выберет дом.
DraftNoConnection = Нет связи
DraftNowPick = Ваш драфт идёт · Бустер { $pack }, выбор { $pick }
DraftNowBuild = Ваш драфт идёт · Соберите колоду
DraftNowRound = Ваш драфт идёт · Раунд { $round }
DraftNowPod = Ваш стол для драфта ждёт начала
DraftAway = Пока вас не было, дом выбрал: { $names }
DraftNewer = Для этого драфта нужна более новая версия Baylee.
