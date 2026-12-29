ManageSectionGames = Завершённые партии
ManageSectionCards = Карты
ManageSectionCardUse = Использование карт
ManageSectionStatistics = Статистика
ManageSectionBalance = Баланс
ManageSectionHours = Время игры
ManageSectionAi = Соперники-ИИ
ManageSectionNotices = Объявления
ManageSectionCentral = Baylee Central
ManageSectionLadder = Рейтинг
ManageSectionMatches = Ранговые партии
ManageSectionAiPlayers = Игроки-ИИ
ManageSectionReports = Обращения
ManageSectionChallenges = Задания и Башня
ManageSectionChat = Чат
ManageSectionAudit = Журнал
ManageToday = Сегодня
ManageYesterday = Вчера
ManageDaysAgo =
    { $count ->
        [one] { $count } день назад
        [few] { $count } дня назад
        [many] { $count } дней назад
       *[other] { $count } дня назад
    }
ManageMonday = пн
ManageTuesday = вт
ManageWednesday = ср
ManageThursday = чт
ManageFriday = пт
ManageSaturday = сб
ManageSunday = вс
ManageNotNow = Сейчас это невозможно.
ManageMissing = Этот сервер такого не предлагает.
ManageUnfit = Ответ не удалось прочитать.
ManagePasswordFirst = Сначала войдите ещё раз с паролем.
ManageForOneHour = 1 час
ManageForSixHours = 6 часов
ManageForOneDay = 1 день
ManageForSevenDays = 7 дней
ManageForThirtyDays = 30 дней
ManageForNinetyDays = 90 дней
ManageUntilLifted = до снятия
ManageUntil = до { $moment }
ManageWeightNote = Сообщение
ManageWeightWarning = Предупреждение
ManageWeightMaintenance = Работы
ManageWeight = Важность
ManageHowLong = На какой срок
ManageStands = Видно
ManageBegins = Начало
ManageInMinutes = через { $minutes } мин
ManageBanReason = Причина, её прочтёт игрок
ManageBlockReason = Причина, её прочтут игроки
ManageSayLine = Одна строка для всех за столом
ManageAnnounceText = Что прочтут все
ManageNoteText = Заметка, игроки её не увидят
ManageSay = Сказать
ManageSayTitle = Сказать что-нибудь столу «{ $table }»?
ManageSayBody = Все за столом видят эту строку две минуты.
ManageSaidDone = Стол «{ $table }» получил вашу строку.
ManageRemove = Убрать
ManageRemoveTitle = Убрать { $player } из-за стола?
ManageRemoveBody = Место за столом «{ $table }» освободится. Сесть можно будет снова.
ManageRemoved = { $player } больше не за столом.
ManageBan = Закрыть доступ
ManageBanTitle = Закрыть доступ для { $player }?
ManageBanBody = Сеанс завершится сразу, и войти сюда нельзя, пока действует запрет. Текущая партия продолжится без этого игрока.
ManageBanned = Доступ для { $player } закрыт.
ManageLiftBan = Снять запрет
ManageLiftBanTitle = Снять запрет с { $player }?
ManageLiftBanBody = Войти можно будет сразу.
ManageBanLifted = { $player } снова может войти.
ManageBlock = Запретить
ManageBlockTitle = Запретить «{ $card }»?
ManageBlockBody = Новые партии не примут колоду с этой картой. Текущие партии продолжатся.
ManageBlocked = Карта «{ $card }» запрещена.
ManageLiftBlock = Снять запрет
ManageLiftBlockTitle = Снять запрет с карты «{ $card }»?
ManageLiftBlockBody = Колодами с этой картой сразу снова можно играть.
ManageBlockLifted = Картой «{ $card }» снова можно играть.
ManageAnnounce = Объявить
ManageAnnounceNew = Новое объявление
ManageAnnounceTitle = Сообщить всем на этом шлюзе?
ManageAnnounceBody = Все в лобби и за столами увидят это один раз. Это простой текст.
ManageAnnounceMaintenance = Все увидят обратный отсчёт до начала. Шлюз это не останавливает.
ManageAnnounced = Объявление рассылается.
ManageEndNotice = Отозвать
ManageEndNoticeTitle = Отозвать это объявление?
ManageEndNoticeBody = Оно исчезнет у всех. Прочитавшим ничего не сообщается.
ManageNoticeEnded = Объявление убрано.
ManageSwitchOn = Включить
ManageSwitchOff = Выключить
ManageAiOnTitle = Включить { $player }?
ManageAiOnBody = Снова будет получать партии.
ManageAiOffTitle = Выключить { $player }?
ManageAiOffBody = Партий больше не будет. Текущие доигрываются до конца.
ManageAiIsOn = Игрок { $player } включён.
ManageAiIsOff = Игрок { $player } выключен.
ManageAiSettingsTitle = Сохранить настройки всех игроков-ИИ?
ManageAiSettingsSaved = Настройки сохранены.
ManageStopAi = Остановить всех игроков-ИИ
ManageStopAiTitle = Остановить всех игроков-ИИ?
ManageStopAiBody = Никто из них не получит партию, пока вы не измените настройки. Текущие доигрываются до конца.
ManageAiStopped = Игроки-ИИ больше не получают партий.
ManageSet = Изменить
ManageReportStateTitle = Перевести обращение в «{ $state }»?
ManageReportStateBody = Отправитель увидит новое состояние.
ManageReportStateSet = Теперь у обращения состояние «{ $state }».
ManageNoteAdd = Добавить заметку
ManageNoteTitle = Добавить заметку к обращению?
ManageNoteBody = Её читают только администраторы.
ManageNoteAdded = Заметка сохранена.
ManageApprove = Одобрить
ManageApproveTitle = Одобрить «{ $gateway }»?
ManageApproveBody = Все игроки увидят его в списке шлюзов и смогут там войти.
ManageApproved = Шлюз «{ $gateway }» одобрен.
ManageDisable = Отключить
ManageDisableTitle = Отключить «{ $gateway }»?
ManageDisableBody = Он исчезнет из списка, и войти туда с учётной записью Baylee будет нельзя.
ManageDisabled = Шлюз «{ $gateway }» отключён.
ManageReportNew = Новое
ManageReportTriaged = Прочитано
ManageReportInProgress = В работе
ManageReportResolved = Решено
ManageReportWontFix = Не планируется
ManageReportDuplicate = Повтор
ManageNotRecorded = Не записано
ManageAiFillIn = Игроки-ИИ дополняют поиск
ManageAiFillAfter = Поиск дополняется через
ManageAiDrain = Время доиграть перед перезапуском
ManageAiSeats = Партий всех игроков-ИИ сразу
ManageAiReserve = Мест движка только для людей
ManageAiCarousel = Партий между ИИ сразу
ManageAiCarouselDaily = Партий между ИИ в день
ManageAiSettingsPart = Настройки
ManageNothingChanged = Пока ничего не изменено.
ManageDiscard = Отменить изменения
ManageChangedAt = Последнее изменение: { $moment }
ManageCopied =
    { $count ->
        [one] Скопирована { $count } строка.
        [few] Скопированы { $count } строки.
        [many] Скопировано { $count } строк.
       *[other] Скопировано { $count } строки.
    }
ManagePeriod =
    { $count ->
        [one] { $count } день
        [few] { $count } дня
        [many] { $count } дней
       *[other] { $count } дня
    }
ManageHours =
    { $count ->
        [one] { $count } час
        [few] { $count } часа
        [many] { $count } часов
       *[other] { $count } часа
    }
ManageShare = Доля
ManageChange = Изменение
ManageNothingYet = Здесь пока ничего нет.
ManageWaitingGames =
    { $count ->
        [one] Ещё не учтена { $count } партия.
        [few] Ещё не учтены { $count } партии.
        [many] Ещё не учтено { $count } партий.
       *[other] Ещё не учтено { $count } партии.
    }
ManageDay = День
ManageWhen = Когда
ManageState = Состояние
ManageKind = Вид
ManageReason = Причина
ManageHolds = Действует
ManageBy = Кем
ManageText = Текст
ManageGames = Партии
ManageGame = Партия
ManageWinner = Победитель
ManageOneGateway = Шлюз
ManageBuild = Версия
ManageThisPeriod = Этот период
ManagePeriodBefore = Период до этого
ManageCountedSince = Учёт ведётся с { $day }.
ManageFindHere = Поиск по таблице…
ManageAnyDay = Любой день
ManageAnyFormat = Все форматы
ManageInSevenDays = { $count } за 7 дней
ManageADay = { $count } в день
ManageAgo = { $span } назад
ManageNineOfTen = 9 из 10: до { $value }
ManageNineteenOfTwenty = 19 из 20: до { $value }
ManageInGames = в { $count } партиях ({ $share })
ManageOfGames = Учтено партий: { $count }
ManageWonOf = Побед: { $share }
ManagePoints = { $points } очк.
ManageRunningGames = Идут партии
ManageOpenTables = Открытых столов: { $count }
ManageNewAccountsToday = Новые учётные записи сегодня
ManageGuestsNow = Гостей в сети: { $count }
ManageFailedRequests = Ошибки запросов
ManageErrorsIn = 5 мин: { $recent } · 24 ч: { $day }
ManageLastBackup = Последняя копия
ManageCardTable = Таблица карт
ManageCardTableFills = Пусто: колоды не проверяются, рейтинговые игры здесь не проводятся. Шлюз заполняет таблицу.
ManageCardTableByHand = Пусто: колоды не проверяются, рейтинговые игры здесь не проводятся. Обновления выключены: заполните через baylee-catalog.
ManageCardTableTrouble = Последняя загрузка не удалась. Следующая попытка через { $span }.
ManageEnginesBusy = Занятые места движка
ManageNoEngineHost = Ни одна машина с движками не подключена.
ManageEngineHosts =
    { $count ->
        [one] на { $count } машине
        [few] на { $count } машинах
        [many] на { $count } машинах
       *[other] на { $count } машины
    }
ManageGamesADay = Партии по дням
ManagePlayersADay = Игроки по дням
ManageWithoutRanked = Без ранговых партий
ManageTable = Стол
ManagePlayed = Идёт
ManageWaitsFor = Ожидается
ManageAway = Нет на месте
ManageSince = Длится
ManageSpectators = Зрители
ManageMoreTables =
    { $count ->
        [one] Не показан ещё { $count } стол.
        [few] Не показаны ещё { $count } стола.
        [many] Не показано ещё { $count } столов.
       *[other] Не показано ещё { $count } стола.
    }
ManageMorePlayers =
    { $count ->
        [one] Не показан ещё { $count } игрок.
        [few] Не показаны ещё { $count } игрока.
        [many] Не показано ещё { $count } игроков.
       *[other] Не показано ещё { $count } игрока.
    }
ManageTableGone = Этот стол уже закрыт.
ManageSeat = Место { $number }
ManageSeatNumber = Место
ManageChairs = Места
ManageAwayFor = нет на месте { $span }
ManageHouseFrom = встроенный ИИ играет с { $moment }
ManageThinksFor = думает { $span }
ManageFree = свободно
ManageLife = Жизни
ManageSayNot = Обратиться можно только к столу, за которым играют.
ManageEndedAt = Конец
ManageEndHow = Исход
ManageLength = Длина
ManageTurns = Ходы
ManageGivenUp = Сдача
ManageAbandoned = Покинута
ManageEndClosed = Закрыта администратором
ManageCutOff = Прервана
ManageOtherEnd = Другое
ManageFindFinished = Найти игрока по имени…
ManageRankedNoNames = Кто играет рейтинговую дуэль, знает Baylee Central и сообщает это только своим администраторам.
ManageNoChat = Здесь видно всё об играх и игроках, кроме того, что люди пишут друг другу в чате.
ManageNoDecksKept = Карты этой игры больше не хранятся.
ManageDeckElo = Elo колоды
ManageHereNow = Сейчас здесь
ManageIsBanned = Доступ закрыт
ManageLastHere = Последний визит
ManageAccountSince = Запись создана
ManageBans = Запреты
ManageNoBan = Запретов не было.
ManageLifted = снят { $moment }
ManageLiftedBy = снят { $moment }: { $who }
ManageYourself = Это вы.
ManageLatestGames = Последние партии
ManageShownNow = Видно
ManageOver = Прошло
ManageTakenBack = отозвано { $moment }
ManageTakenBackBy = отозвано { $moment }: { $who }
ManageNoNotice = Пока ничего не объявлялось.
ManageCard = Карта
ManageCardsFind = Поиск
ManageCardsBlocks = Запреты
ManageCardsSets = Выпуски
ManageFindCard = Найти карту по названию…
ManageFindCardHow = Введите хотя бы две буквы названия карты.
ManageFindMore = Показаны не все. Введите больше букв.
ManageFindBlock = Найти запрещённую карту…
ManageFindSet = Найти выпуск…
ManageIsBlocked = Запрещена
ManageNoBlock = Пока не запрещена ни одна карта.
ManageCoverage = Готовность
ManageCoverageImplemented = Полностью
ManageCoverageGenerated = Создана программой
ManageCoveragePartial = Частично
ManageCoverageUnimplemented = Нельзя играть
ManageCoverageAbsent = Нет
ManagePlayable = Играбельно
ManageNotPlayable = Не играбельно
ManageCardsPlayable = Играбельные карты
ManageCardsAll = Карты
ManageMissingPart = Чего не хватает
ManageCoverageUse = Сыгранные карты по готовности
ManageCoverageHow = Нажмите строку, чтобы увидеть только её карты.
ManageCardsPlayed = Сыграно
ManageCardsNever = Ни разу не сыграны
ManageListPlayed = Чаще сыграны
ManageListWon = Чаще побеждают
ManageListLost = Чаще проигрывают
ManageListCast = Чаще разыграны
ManageListFaults = Подозрительные
ManageListNever = Ни разу не сыграны
ManageShareFrom = Доля показывается от { $count } партий.
ManageCastSince = Розыгрыши и применения считаются с { $day }.
ManageWinShare = Победы
ManageDecided = Решено
ManageCast = Разыграна
ManageUsed = Применена
ManageCutOffGames = Прервано
ManageReported = Обращения
ManageMedianLength = Средняя длина
ManageMedianTurns = Среднее число ходов
ManageNineOfTenLength = 9 из 10 до
ManageNineOfTenTurns = Ходы, 9 из 10
ManageWithoutResult = Без результата
ManageEnds = Как закончились партии
ManageAgainst = Против кого играли
ManageOpponent = Соперник
ManageAiHouse = Встроенный ИИ
ManageAiModel = Языковая модель
ManageAiNet = Обученный ИИ
ManageAlone = Никто
ManageFormats = Форматы
ManageColours = Цвета колод
ManageColour = Цвета
ManageCommanders = Командиры
ManageListedFrom = Командир показывается от { $count } колод.
ManageKindsSince = Виды партий различаются с { $day }.
ManageLengths = Длина партий
ManageModes = Виды партий
ManageModesHow = Доли начатых партий с точки зрения людей.
ManageBegun = Начато
ManagePeopleWon = Люди победили
ManagePeopleLost = Люди проиграли
ManageNewcomers = Новые игроки
ManageCameBack = Вернулись
ManageAwayTwoWeeks = Нет 2 недели
ManageAwayMonth = Нет 30 дней
ManageWeek = Партии по дням и часам
ManageWeekHow = Когда начинались партии, по вашему времени.
ManageHour = Час
ManageWeekday = День
ManageWeekdays = Партии по дням недели
ManageBackSince = Возвращения считаются с { $day }.
ManageAwayUnknown = Записей без известного визита: { $count }
ManageLost = Обрывы связи
ManageBackInTime = Вернулись вовремя
ManageStoodIn = Сел встроенный ИИ
ManageGamesLost = Из-за этого проиграно
ManageClocks = Время вышло
ManageAnswersByHour = Время ответа по часам
ManageAnswersSince = Время ответа хранится с { $day }.
ManageMiddle = Медиана
ManageSlowTwentieth = 19 из 20 до
ManageAllGames = Все партии
ManagePeopleOnly = Только люди
ManageTooFew = Слишком мало партий для доли.
ManageBegan = Победы начавших
ManageBeganByFormat = Победы начавших по форматам
ManageBeganSince = Кто начал, записывается с { $day }.
ManageDeckSizes = Победы по размеру колоды
ManageCardsInDeck = Карт в колоде
ManageHalfOver = Половина кончается к ходу
ManageTurnsEnded = На каком ходу кончались партии
ManageTurnNumber = Ход { $turn }
ManageAis = ИИ
ManageAgainstPeople = Партии с людьми
ManageAmongAis = Партии между ИИ
ManageAnswers = Решения
ManageStoodInAnswers = Решено заменой
ManageStoodInShare = Замена
ManageWinsPeople = Победы над людьми
ManageWinsAis = Победы над ИИ
ManageAiNames = Языковая модель носит имя, которым называет себя сама.
ManageReceived = { $rate } на приём
ManageCarried = Соединения и партии
ManageSlowest = Самый долгий
ManageEngines = Работающие движки
ManageNoEngine = Ни один движок не работает.
ManageCurrentBuild = текущая
ManageOlderBuild = старая, завершается
ManageThisMachine = Этот сервер
ManageNewAccounts = Новые записи
ManagePending = Ждут одобрения
ManageRankedGames = Ранговые партии
ManageAmongAisCount = между игроками-ИИ: { $count }
ManageFilledShare = Дополнено игроками-ИИ
ManageActive = Вошедшие люди
ManageOnTheDay = В этот день
ManageOnTheWeek = За 7 дней до него
ManageRetention = Кто вернулся
ManageRetentionHow = Доля записей, созданных за неделю, которых видели в следующие недели.
ManageWeekNumber = Через { $week } нед.
ManageWeeksAfter = Прошло недель
ManageHostedBy = Где шли ранговые партии
ManageCountries = Страны
ManageCountry = Страна
ManageMonth = Месяц
ManageSignIns = Входы
ManageRegistrations = Регистрации
ManageFewerThanFive = меньше 5
ManageMatchesPlayed = Сыграно партий
ManageWait = Среднее ожидание
ManageWentUp = Повышения
ManageWentDown = Понижений: { $count }
ManageMeanElo = Средний Elo, люди
ManageAiMean = Игроки-ИИ: { $elo }
ManagePointsGained = Набрано очков, люди
ManagePointsHow = Игроки-ИИ: { $points }
ManageSpread = Elo всех
ManageSpreadHow = Медиана: люди { $people }, ИИ { $ais }
ManageElo = Elo
ManageMeans = Средний Elo игравших
ManageMoves = Очки, набранные людьми
ManageMovesHow = Выше нуля рейтинг растёт.
ManageLeagues = Лиги
ManageLeague = Лига
ManageLadderHow = Учитывается только текущий сезон.
ManageArranged = Как сложились
ManageTwoPeople = Два человека
ManageFilledIn = Дополнено игроком-ИИ
ManageCarousel = Два игрока-ИИ
ManageFindAccount = Найти имя…
ManageAccountPending = Не настроена
ManageAccountEnrolled = Настроена
ManageAccountUsed = Используется
ManageAccountMoved = Перенесена
ManageAccountRegistered = Зарегистрирована
ManageLastSignIn = Последний вход
ManageOrigin = Откуда
ManageAccountsHow = Права, сбросы и удаления выполняются на сайте.
ManageAddress = Адрес
ManageIsApproved = Одобрен
ManageIsPending = Ждёт
ManageIsDisabled = Отключён
ManageSeen = Замечен
ManageOwner = Владелец
ManageIsOn = Вкл.
ManageIsOff = Выкл.
ManageBestElo = Лучший Elo
ManageRunningNow = Идёт
ManageRunner = Программа
ManageRunnerCurrent = всё свежее
ManageRunnerBehind = играет по старым настройкам
ManageRunnerNever = ещё ни разу не входила
ManageProblemMind = играет не тот ИИ, что выбран
ManageProblemNotReady = её ИИ не готов
ManageProblemFacts = не знает, какие карты разрешены
ManageProblemDeck = нет допустимой колоды
ManageProblemStopping = останавливается
ManageProblemOther = не предлагает партий
ManageAiLabel = Имя в списках
ManageAiProfile = Профиль
ManageRatings = Рейтинги
ManageLosses = Поражения
ManageFindReport = Поиск по обращениям…
ManageReceivedAt = Получено
ManagePriority = Приоритет
ManagePriorityCritical = Критический
ManagePriorityHigh = Высокий
ManagePriorityNormal = Обычный
ManagePriorityLow = Низкий
ManageNotes = Заметки
ManageReportBug = Ошибка
ManageReportImprovement = Пожелание
ManageReportFeedback = Отзыв
ManageReportCrash = Сбой
ManageReportOther = Другое
ManageReportWords = Что написано
ManageChangedLast = Последнее изменение
ManageLabels = Метки
ManageIssue = Задача
ManageRecord = Запись партии
ManageNoteByYou = Ваша заметка
ManageNoteByOther = Заметка другого администратора
ManageNoteByProgram = Заметка программы
ManageExpeditions = Экспедиции
ManageConquered = Башня покорена
ManageFloorsCleared = Пройдено этажей за экспедицию
ManageFloors = Этажи
ManageFloor = Этаж
ManageFloorsCount =
    { $count ->
        [one] { $count } этаж
        [few] { $count } этажа
        [many] { $count } этажей
       *[other] { $count } этажа
    }
ManageFloorDuels = Дуэли по этажам
ManageTasks = Задания
ManageWonShare = Выиграно
ManageWonOnTurn = Ход победы
ManageMessagesSent = Отправлено сообщений
ManageMessagesRefused = Отклонено сообщений
ManageMessagesADay = Сообщения по дням
ManageMessagesHead = Сообщения
ManageWhyRefused = Почему отклонялись
ManageChatAccounts = Записи с чатом
ManageChatDevices = Устройств: { $count }
ManageChatRejected = Недействительно
ManageChatBusy = Слишком много сразу
ManageChatConflict = Нарушен порядок
ManageChatUnavailable = Сервер не готов
ManageChatHow = Сообщения зашифрованы. Известно только их число.
ManageWho = Кто
ManageDidWhat = Действие
ManageAbout = О ком или чём
ManageDidAdminGranted = назначен администратор
ManageDidAdminRemoved = снят администратор
ManageDidResetIssued = разрешён сброс входа
ManageDidTagChanged = изменён номер
ManageDidLocked = запись заблокирована
ManageDidErased = запись удалена
ManageDidAiCreated = создан игрок-ИИ
ManageDidAiChanged = изменён игрок-ИИ
ManageDidAiEnabled = включён игрок-ИИ
ManageDidAiDisabled = выключен игрок-ИИ
ManageDidAiRemoved = удалён игрок-ИИ
ManageDidAiSettings = изменены настройки ИИ
ManageDidAiRating = задан рейтинг ИИ
ManageDidApproved = шлюз одобрен
ManageDidDisabled = шлюз отключён
ManageDidRankedVerified = шлюз допущен к ранговым
ManageDidRankedRevoked = шлюз снят с ранговых
ManageDidTokenRevoked = отозван ключ шлюза
ManageDidRegistrationOpened = регистрация открыта
ManageDidRegistrationClosed = регистрация закрыта
ManageDidReportStatus = изменено состояние обращения
ManageDidReportNote = добавлена заметка к обращению
ManageAsTable = Таблицей
ManageAsChart = Графиком
ManageLoadMore = Загрузить ещё
ManageUpdated = Данные на { $time }
ManageThisGateway = Этот шлюз
MaintenanceIn = Работы через { $time }
MaintenanceNow = Идут работы
SaidToEverybody = От шлюза
SaidToTheTable = Вашему столу
