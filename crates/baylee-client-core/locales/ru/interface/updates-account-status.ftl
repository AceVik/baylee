UpdateCopied = Скопировано
UpdateNoSpace = Недостаточно свободного места для установки обновления (нужно { $need }, свободно { $free }).
UpdateHintNetwork = Проверьте соединение; Baylee продолжит с места остановки.
UpdateHintServer = Сервер загрузки вернул ошибку; обычно помогает повторная попытка чуть позже.
UpdateStatAverage = средняя { $rate }
UpdateStatPeak = пиковая { $rate }
UpdateStatStreams =
    { $count ->
        [one] { $count } соединение
        [few] { $count } соединения
        [many] { $count } соединений
       *[other] { $count } соединения
    }
UpdateStatResumed = продолжено с { $size }
UpdateRetrying = Проблема соединения ({ $why }) – повтор через { $secs } с, попытка { $attempt } из { $of }
UpdateConnecting = Подключение…
UpdateRetryNow = Переподключение (попытка { $attempt } из { $of })…
UpdateTransferSpeed = Скорость передачи
UpdateTookSeconds = { $secs } с
UpdateTookMinutes = { $mins } мин { $secs } с
UpdateAgoNow = только что
UpdateAgoMinutes = { $count } мин назад
UpdateAgoHours = { $count } ч назад
UpdateAgoDays =
    { $count ->
        [one] { $count } день назад
        [few] { $count } дня назад
        [many] { $count } дней назад
       *[other] { $count } дня назад
    }
UpdateLastChecked = Последняя проверка: { $when }
UpdateDetailVersion = Версия: { $from } → { $to }
UpdateDetailTarget = Назначение: { $target }
UpdateDetailSize = Размер: { $size }
UpdateDetailPublished = Опубликовано: { $date }
UpdateDetailVerified = Подпись проверена (Ed25519 + SHA-256)
UpdateDetailTook = Передача: { $elapsed } · средняя { $avg } · пиковая { $peak }
UpdateDetailRetries =
    { $count ->
        [one] { $count } повторная попытка
        [few] { $count } повторные попытки
        [many] { $count } повторных попыток
       *[other] { $count } повторной попытки
    }
SignOut = Выйти
DeleteAccount = Удалить аккаунт
DeleteAccountQuestion = Удалить аккаунт { $account }?
DeleteAccountHint = Аккаунт, его колоды и настройки будут навсегда удалены с этого шлюза, а все устройства, вошедшие в него, выйдут из аккаунта. Введите пароль для подтверждения.
DeleteGuestHint = Гость, его колоды и настройки будут навсегда удалены с этого шлюза.
DeleteAccountConfirm = Удалить навсегда
DeleteAccountNeedsPassword = введите пароль
YourDecks = Ваши колоды
NewDeck = Новая колода
NewDeckShort = Колода
AddStarterDeck = Добавить стартовую колоду
NoDecksYet = колод пока нет – добавьте стартовую
Edit = Изменить
Delete = Удалить
Tables = Столы
Search = ПОИСК
SearchTables = Стол или хозяин…
SearchCards = Название, тип, текст…
DoSearch = Поиск
Refresh = Обновить
OpenATableFor = Открыть стол для
NoTablesOpen = Сейчас за столами тихо. Откройте свой и пригласите кого-нибудь сыграть.
OfflineReadyToPlay = Сыграйте против встроенного ИИ или создайте стол, чтобы выбрать места и команды.
GatewayUnreachable = Шлюз не отвечает. Повторяем попытку…
GatewayBack = Шлюз снова работает.
NoNewGames = Новые игры сейчас начать нельзя – возможно, сервер обновляется. Уже начатые игры продолжаются.
NoTableMatches = Нет столов по запросу «{ $query }»
NoTableMatchesFilters = Нет столов, соответствующих фильтрам
Ready = Готово
NotReady = Не готово
Start = Начать
Leave = Выйти
UseMyDeck = использовать мою колоду
MakeHost = назначить хозяином
SitHere = сесть здесь
AiNovice = Новичок
AiCasual = Любитель
AiSteady = Уверенный
AiSharp = Искусный
AiExpert = Эксперт
AiSeer = Провидец (нечестный)
PageBack = ‹ Назад
PageMore = Ещё ›
PageOf = { $first }–{ $last } из { $total }
WaitingFor = ожидание игрока { $player }
WaitingForYou = ждём вас
AllReady = все готовы
Locked = заблокировано
StateWaiting = ожидание
StatePlaying = играет
StateOver = окончено
TableOpenWaiting = ваш стол { $table } открыт – ожидание оппонента
TableOpenHouseWaiting = ваш стол открыт – настройте места и начните игру
TakingYourSeat = занимаем ваше место…
BackToLobby = Вернуться в лобби
SignedIn = вход выполнен
SignedOut = выход выполнен
NeedUsernameAndPassword = введите имя пользователя и пароль
UsernameInvisible = имя пользователя содержит невидимый символ
UsernameCharacters = имя пользователя может содержать только буквы A–Z, цифры и _ - .
UsernameLength = имя пользователя содержит от 3 до 24 символов
UsernameEdge = имя пользователя начинается и заканчивается буквой или цифрой
UsernameDoubled = имя пользователя не содержит два символа из _ - . подряд
YourUsernameIs = вход выполнен – ваше имя пользователя: { $username }; адрес действует до конца 2026 года
ContinueAsGuest = Продолжить как { $handle }
GuestName = ИМЯ ГОСТЯ
GuestDefaultName = Гость
GuestNotice = Вы играете как гость. Этот аккаунт и его колоды удаляются примерно через 30 дней после вашего последнего визита.
GuestEnded = этот гостевой аккаунт завершён – играйте как новый гость или войдите
NoGuests = этот шлюз не принимает гостей
GuestSignOutQuestion = Выйти из аккаунта { $name }?
GuestSignOutHint = Гость не может войти снова. Выход сейчас удалит этого гостя и его колоды.
GuestSwitchGatewayQuestion = Сменить шлюз?
GuestSwitchGatewayHint = Этот гость существует только на данном шлюзе и не может войти снова. Смена сейчас удалит его и его колоды.
NeedDisplayName = введите отображаемое имя
BannedUntil = Этот аккаунт заблокирован до { $until }. Причина: { $reason }
BannedForGood = Этот аккаунт заблокирован. Причина: { $reason }

HomeUpdateComing = Обновление скоро придёт
HomeUpdateReady = Перезапустите для обновления
NewerGatewayAwaited = На этом шлюзе более новая версия. Ваша готовится и придёт сама.
NewerGatewayArriving = На этом шлюзе более новая версия. Ваша загружается.
NewerGatewayReady = На этом шлюзе более новая версия. Ваша готова: перезапустите Baylee.
UpdateExpecting = Версия { $version } готовится и придёт сама
PageReload = Обновить страницу
UpdateReadyAfterGame = Обновление { $version } готово – установится при выходе после вашей игры
UpdateWaitsForGame = Ваше обновление готово. Оно ждёт конца текущей игры и установится, когда вы выйдете после неё.
UpdatePreparing = Версия { $version } готовится
NewerGatewayPreparing = На этом шлюзе более новая версия. Ваша готовится.
