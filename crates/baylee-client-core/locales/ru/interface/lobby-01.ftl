PlayerCount = Игроков: { $count }
LobbyGuide = Выберите колоду, затем присоединитесь к столу или откройте его.
LobbyCounts =
    { $count } { $count ->
        [one] колода
        [few] колоды
        [many] колод
       *[other] колоды
    } · { $tables } { $tables ->
        [one] подходящий стол
        [few] подходящих стола
        [many] подходящих столов
       *[other] подходящего стола
    }
PlayOffline = Играть без сети
PlayingOffline = Без сети: ваши колоды и стол с ИИ
PlayTheHouse = Играть против компьютера
SeatHouse = Встроенный ИИ
RoomPassword = ПАРОЛЬ КОМНАТЫ
PlayClearFilters = Очистить фильтры
Join = Присоединиться
SeatToAi = → ИИ
SeatToOpen = → открыто
SeatToLlm = → языковая модель
RoomLlmPlays = Языковая модель: { $model }, усилие { $effort }
RoomLlmEffortOwn = значение модели
RoomLlmNoEfforts = Эта модель не принимает уровни усилий, известные этой сборке.
RoomLlmRemove = Удалить модель
RoomLlmStarting = Её мост займёт место, когда комната покажет его открытым.
HostedEntry = Агент Gateway
HostedTitle = Агент Gateway для места { $seat }
HostedIntro = Выберите агента. Gateway передаёт игровые данные этого места выбранному провайдеру.
HostedAsking = Запрос к шлюзу…
HostedNone = Этот шлюз сейчас не предлагает размещённые модели.
HostedBackAt = вернётся в { $time }
HostedNotNow = сейчас недоступна
HostedStarting = Запуск…
HostedReady = Готово
HostedFailed = Ошибка размещённой модели: { $reason }
HostedNoReason = причина не указана
HostedDataGoesTo = Данные игры отправляются { $vendor }
HostedTakeBack = Вернуть место
GameLlmTitle = Места языковых моделей (отладка: со следующего решения)
GameLlmHouse = Встроенный ИИ
SeatOpen = место { $seat } · открыто
SeatAi = место { $seat } · ИИ ({ $difficulty })
SeatTaken = место { $seat } · { $player }
SeatYours = место { $seat } · { $player } (вы)
Seated = Занято { $count }/{ $total }
SeatCount = Мест: { $count }
PlayAgain = Играть снова
PlayAsGuest = Играть как гость
JoiningAsGuest = вход как гость…
PlayingAsGuest = игра как гость
PlayingAgain = повторная игра…
OpponentSatDown = оппонент занял место
GameEnded = игра закончилась
RoomDraft = Несохранённые настройки · примените изменения перед запуском.
RoomTitle = Ваш стол
RoomName = Название комнаты
RoomRules = Правила и начальная позиция
RoomHostHelp = Вы настраиваете стол. Игроки выбирают свои колоды и подтверждают готовность.
RoomOfflineHelp = Выберите колоды и силу ИИ. При желании измените начальные правила, затем начните игру.
RoomGuestHelp = Хозяин настраивает стол. Выберите колоду ниже и отметьте готовность.
RoomPlayers = Игроки и места
RoomLife = Начальные жизни
RoomBoard = Найти начальные перманенты
RoomStartingCards = Начальные карты · { $count }
RoomApply = Применить настройки
RoomLockHelp = Оставьте поле пустым, чтобы сохранить текущий пароль. Изменения вступят в силу после применения настроек.
RoomUnlock = Удалить пароль
RoomTemplate = Начальный шаблон
RoomCardAppearance = Издание и покрытие
RoomCardCounters = Начальные жетоны
RoomCounterKind = Тип жетона
RoomCounterHint = +1/+1, -1/-1, loyalty, lore, time, charge, poison, energy, rad, lifelink, level, flying, shadow, indestructible, hone; любая пара +X/+Y или -X/-Y; custom:ID
RoomAddCounter = Добавить жетон
RoomRemoveCard = Удалить карту
RoomNoCardMatches = Подходящих перманентов нет.
RoomFast = Старт с пятью землями
RoomPlanechase = Planechase · недоступно: планарные карты и планарный кубик ещё не реализованы.
RoomSuccession = Если хозяин выйдет, управление перейдёт игроку, который дольше всех находится за столом.
RoomPickDeck = Выберите колоду
RoomDefault = По умолчанию
RoomNoDeck = Колода не выбрана
PlayableOnly = Только играбельные
GameLogTitle = Журнал игры
GameLogEmpty = Пока ничего не произошло
GameLogNewBelow = Новые строки ниже
GameLogLatest = К последним записям
GameLogTurnLines =
    { $count ->
        [one] { $count } строка
        [few] { $count } строки
        [many] { $count } строк
       *[other] { $count } строки
    }
SeatNumbered = Место { $seat }
SeatSideNone = без команды
SeatSide = команда { $team }
GameClosedVerdict = Игра завершена
GameClosedReason = Администратор завершил её: { $reason }
PlayFormatAlchemy = Alchemy
PlayFormatBrawl = Brawl
PlayFormatCommander = Commander
PlayFormatCompetitiveBrawl = Competitive Brawl
PlayFormatDuel = Duel Commander
PlayFormatFuture = Future Standard
PlayFormatGladiator = Gladiator
PlayFormatHistoric = Historic
PlayFormatLegacy = Legacy
PlayFormatModern = Modern
PlayFormatOathbreaker = Oathbreaker
PlayFormatOldschool = Old School
PlayFormatPauper = Pauper
PlayFormatPauperCommander = Pauper Commander
PlayFormatPenny = Penny Dreadful
HostedBusy = Все места заняты
HostedLimit = Лимит исчерпан
HostedChecking = Проверка соединения
HostedOff = Отключено шлюзом
HostedAuth = Шлюзу нужно войти в систему
HostedCheckFailed = Ошибка проверки соединения
