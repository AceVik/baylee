RoomStepsHint = Скажите, что изменить за столом. Вы заранее видите каждое изменение и решаете сами. ИИ получает ваши слова и места в числах, а имена — только если вы их написали.
RoomStepsPrompt = напр.: Рассади две команды через одного
RoomStepsMore = Что должно быть по-другому?
RoomStepsTitle = Предложение
RoomStepsGroupLeaves = Убрать из-за стола
RoomStepsGroupSeats = Места и команды
RoomStepsGroupPlayers = ИИ и колоды
RoomStepsGroupRules = Правила и начало
RoomStepsGroupRoom = Комната
RoomStepsGroupHost = Новый хост
RoomStepsNow = Сейчас
RoomStepsThen = После
# Arguments: what, from, to
RoomStepsChange = { $what }: { $from } → { $to }
# Arguments: seat
RoomStepsSeat = Место { $seat }
# Arguments: seat
RoomStepsAiAt = ИИ на месте { $seat }
RoomStepsSeating = Новая рассадка
RoomStepsSpread = Рассадить команды через одного
# Arguments: player
RoomStepsFix = { $player }: место закреплено
# Arguments: player
RoomStepsUnfix = { $player }: место снова можно менять
# Arguments: player, what
RoomStepsStart = { $player } в начале: { $what }
# Arguments: player, what
RoomStepsStartMore = { $player } в начале ещё получает: { $what }
RoomStepsCardUnknown = неизвестная карта
# Arguments: player
RoomStepsStartPlain = { $player } в начале: по правилам, без добавок
# Arguments: player, other
RoomStepsStartLike = { $player } в начале: как у { $other }
# Arguments: player, decks
RoomStepsDeck = Колода для { $player }: { $decks }
# Arguments: count, player, decks
RoomStepsDecks =
    { $count ->
        [one] Колода для { $player }: { $decks }
        [few] { $count } колоды для { $player }, выпадет одна: { $decks }
        [many] { $count } колод для { $player }, выпадет одна: { $decks }
       *[other] { $count } колоды для { $player }, выпадет одна: { $decks }
    }
# Arguments: player
RoomStepsDeckOwn = { $player }: колода по умолчанию
# Arguments: player
RoomStepsRemove = Убрать игрока { $player } из-за стола
# Arguments: player
RoomStepsRemoveNote = { $player } узнает, что это сделали вы, и сможет сесть снова.
# Arguments: player
RoomStepsHost = Новый хост: { $player }
# Arguments: player
RoomStepsHostNote = После этого управлять комнатой и вернуть её сможет только { $player }.
RoomStepsReady = Вы готовы
RoomStepsNotReady = Вы не готовы
RoomStepsBegin = Начать партию
RoomStepsModel = Модель ИИ
RoomStepsAlready = Уже так
RoomStepsForGood = Без отмены
RoomStepsNews = Проверено снова
RoomStepsNoRemove = Чтобы убрать игрока, скажите это прямо и назовите его.
RoomStepsNoPlayerDeck = Каждый игрок сам выбирает колоду.
RoomStepsNoPlayerName = Каждый игрок сам выбирает имя.
RoomStepsNoPlayerReady = Каждый игрок сам сообщает о готовности.
# Arguments: control
RoomStepsNoPassword = Пароль задаёте только вы: «{ $control }».
RoomStepsNoClock = В открытой комнате нельзя изменить часы.
RoomStepsNoSpectators = В открытой комнате нельзя изменить зрителей.
RoomStepsNoCardDetails = Жетоны и изображения начальных карт вы настраиваете вручную.
RoomStepsNoOwnModel = Свой ИИ вы подключаете и отключаете вручную.
RoomStepsNoLeave = Из комнаты вы выходите сами.
RoomStepsNoUnclear = Одна часть непонятна. Скажите иначе.
RoomStepsNoStart = Игра начнётся, только если вы ясно это скажете.
RoomStepsNoOther = В комнате нет такой настройки.
RoomStepsNoSeat = Такого места нет.
RoomStepsNoGone = Это место уже занял кто-то другой.
RoomStepsNoTaken = На этом месте игрок.
RoomStepsNoNobody = На этом месте никого нет.
RoomStepsNoModelMove = Модель ИИ остаётся на своём месте.
RoomStepsNoMoves = В этой комнате нельзя пересаживать.
RoomStepsNoTeams = Двух команд ещё нет.
RoomStepsNoPersonStays = Игрок лишился бы места.
RoomStepsNoGiantSeats = В «Двухголовом гиганте» четыре места.
RoomStepsNoGiantLife = «Двухголовый гигант» начинается с 30 или 60 жизней, одинаково для всех.
RoomStepsNoCard = Одну из этих карт клиент не знает.
RoomStepsNoManyCards = Слишком много начальных карт для одного места.
RoomStepsNoDeck = Подходящая колода не найдена.
# Arguments: deck
RoomStepsNoDeckFits = «{ $deck }» не подходит для этой комнаты.
RoomStepsNoOneDeck = Вы играете ровно одной колодой.
RoomStepsNoManyDecks = Слишком много колод для одного ИИ.
RoomStepsNoOldServer = Этот сервер пока так не умеет.
RoomStepsNoWhichModel = Скажите, какая модель ИИ нужна.
RoomStepsNoModel = Здесь нет доступных моделей ИИ.
RoomStepsNoName = Такое имя недопустимо.
RoomStepsNoTeam = Такой команды нет.
RoomStepsNoPerson = Хостом может быть только игрок.
RoomStepsNoLocal = Это работает только в комнате на сервере.
RoomStepsNoReady = Ещё не все готовы.
RoomStepsNoHostReady = С колодой вы всегда готовы. Партия ждёт вашего старта.
RoomStepsNoFreeSeats = Одно место ещё свободно.
RoomStepsNoOneSide = Все оказались бы в одной команде.
RoomStepsNoWay = Комната этого не допускает.
# Arguments: count
RoomStepsAccept =
    { $count ->
        [one] Принять { $count } изменение
        [few] Принять { $count } изменения
        [many] Принять { $count } изменений
       *[other] Принять { $count } изменения
    }
RoomStepsRefuse = Отклонить
RoomStepsRefused = Отклонено, ничего не изменилось. Скажите, что должно быть по-другому.
RoomStepsChanged = Комната изменилась. Отмеченные строки проверены снова.
# Arguments: piece
RoomStepsUnsure = «{ $piece }» здесь можно понять по-разному, поэтому я не считаю это именем игрока. Назовите место.
RoomStepsNothing = Помощник не нашёл, что изменить.
RoomStepsDraft = Сначала сохраните или отмените свои изменения.
RoomStepsAsking = Помощник ещё думает.
RoomStepsNoLine = Не выбрано ни одного возможного изменения.
RoomStepsNoEffect = Вместе эти изменения оставляют комнату такой, как есть.
# Arguments: done, count
RoomStepsRunning = Шаг { $done } из { $count }
RoomStepsStopping = Остановка после этого изменения
RoomStepsStop = Остановить
# Arguments: count
RoomStepsDone =
    { $count ->
        [one] Сделано { $count } изменение
        [few] Сделано { $count } изменения
        [many] Сделано { $count } изменений
       *[other] Сделано { $count } изменения
    }
RoomStepsUndone = Отменено. Комната как прежде.
RoomStepsUndonePart = Отменено, кроме этого:
RoomStepsStayPlayer = Ушедший игрок сам не возвращается.
RoomStepsStayModel = Ушедшая модель ИИ сама не возвращается.
RoomStepsStayDecks = Это устройство не знает прежних колод ИИ.
RoomStepsStayOwnDeck = Ваша колода останется такой, как сейчас.
RoomStepsStayList = Это устройство не знает прежнего списка запретов.
RoomStepsStayReady = Игроки должны снова сообщить о готовности.
# Arguments: done, count
RoomStepsStopped = Остановлено. Сделано шагов: { $done } из { $count }.
# Arguments: change
RoomStepsStoppedAt = Не сделано: { $change }
# Arguments: change
RoomStepsOpen = Не подтверждено: { $change }
RoomStepsStopRefused = Комната этого не приняла.
RoomStepsStopLost = Сервер был недоступен. Изменение могло быть сделано.
RoomStepsStopUnseen = Комната ещё не показывает это изменение. Оно могло быть сделано.
RoomStepsStopChanged = За это время комнату изменил кто-то другой.
RoomStepsStopHost = Вы остановили.
# Arguments: control
RoomStepsPassword = Пароли никогда не передаются ИИ. Свой вы задаёте здесь: «{ $control }».
RoomStepsTurns = Чередовать команды
RoomStepsTurnsWords = Рассади команды через одного
RoomStepsTeams = Две команды
RoomStepsTeamsWords = Сделай две команды и рассади их через одного
RoomStepsFill = Заполнить ИИ
RoomStepsFillWords = Посади на свободные места ИИ с подходящими колодами
RoomStepsQuick = Партия покороче
RoomStepsQuickWords = Начинаем с 30 жизней и одним бесплатным маллиганом
