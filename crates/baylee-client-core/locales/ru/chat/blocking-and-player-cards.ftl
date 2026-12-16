ConfirmBlockBody = { $name } больше не сможет писать вам, приглашать вас или предлагать дружбу, а вы больше ничего не увидите от этого игрока. Снять блокировку можно в разделе «Чат и конфиденциальность».
ConfirmLeaveGroupTitle = Покинуть «{ $name }»?
ConfirmLeaveGroupBody = Вы больше не будете читать или писать в «{ $name }». Вернуться можно только по новому приглашению.
ConfirmDeleteGroupTitle = Удалить «{ $name }»?
ConfirmDeleteGroupBody = «{ $name }» исчезнет для всех участников вместе с историей. Это нельзя отменить.
ConfirmRemove = Удалить
ConfirmLeave = Покинуть
ConfirmDelete = Удалить
FilterTitle = { $tab } · что показывает эта вкладка
KindGlobal = Чат лобби
KindLog = Журнал игры
KindTable = Чат стола
KindTeam = Чат команды
KindWhispers = Личные сообщения
KindGroups = Группы
KindNotices = Уведомления
KindPresence = Друзья в сети/не в сети
KindTimestamps = Время сообщений
FilterNote = Строка показывается на каждой вкладке, где отмечен её тип. Имя вкладки и место ввода остаются прежними.
EmptyGlobal = Поздоровайтесь со всеми в лобби! Чат лобби публичный и не зашифрован.
EmptyGlobalGuest = Пока здесь ничего нет. Чат лобби публичный и не зашифрован.
EmptyTable = Сообщений пока нет. Написанное здесь зашифровано и отправляется игрокам за этим столом.
EmptyRoom = Поздоровайтесь – игроки, которые сядут здесь, это прочтут.
EmptyTeam = В команде пока тихо. Эту вкладку читает только ваша команда.
EmptyPrivate = Личных сообщений пока нет. Введите /w Имя#тег или нажмите на имя в чате.
EmptyGroupNone = Вы пока не состоите в группах.
EmptyGroup = В группе { $group } пока никто не писал.
EmptyAll = Пока тихо.
EmptyFiltered = Эта вкладка ничего не показывает. ⚙ позволяет выбрать содержимое.
WriteWhisper = Написать лично игроку { $player }…
TypeWhisper = Введите /w Имя#тег…
CopyButton = Копировать
ReplyButton = Ответить
AddFriendButton = Добавить в друзья
GuestTag = Гость
GuestNamed = { $name } (гость)
GuestNoLobbyChat = Гости могут читать чат лобби, но не писать в нём
GuestNoContact = Гостей нельзя добавить в друзья или отправить им сообщение
IgnoreButton = Игнорировать
ReportMessage = Пожаловаться на сообщение
RetryButton = Повторить
RemoveButton = Удалить
GotIt = Понятно
MarkVerified = Отметить как проверенный
ClearVerified = Снять отметку проверки
EncryptionTitle = Сквозное шифрование
SafetyWith = Код безопасности с игроком { $player }
DevicesOf = Устройства игрока { $player }: { $devices }
NoKeysYet = Его ключи пока неизвестны: сначала напишите ему.
PrivacyTitle = Чат и конфиденциальность
WhoMayWhisper = Кто может писать мне лично
WhispersFriends = Только друзья
WhispersTables = Друзья, мой стол и мой мир приключений
AcceptRequests = Принимать запросы в друзья
ShareTable = Показывать друзьям, за каким я столом
KeepHistory = Хранить историю чата на этом устройстве
HistoryOff = Выкл.
HistoryDays =
    { $count ->
        [one] { $count } день
        [few] { $count } дня
        [many] { $count } дней
       *[other] { $count } дня
    }
SoundsLabel = Звуки
SoundMention = Упоминания
SoundFriendOnline = Друг появляется в сети
ToastTextLabel = Показывать текст сообщений в уведомлениях
YourDevices = Ваши устройства
ThisDevice = Это устройство
ForgetDevice = Забыть это устройство
ForgetConfirm = Удаляет ключи чата и историю этого устройства здесь и на сервере. Нажмите ещё раз для подтверждения.
BlockedPlayers = Заблокированные игроки
OnLabel = Вкл.
OffLabel = Выкл.
Members = Участники
YouMark = (вы)
InvitedMark = (приглашён)
OwnerMark = владелец
InviteToWatch = Пригласить смотреть
NotAtTable = Сядьте за стол, чтобы приглашать друзей
ChatOffline = Чат переподключается…
RecentPlayers = Недавние игроки
StatusLabel = Статус: { $status }
GroupInviteFrom = { $group } · от { $player }
SectionPlaying = Играет
SectionAtTable = За столом
SectionInLobby = В лобби
UnreadMarker = Новое
PrivacyButton = Чат и конфиденциальность…
NoticeUnread =
    { $count ->
        [one] { $count } непрочитанное сообщение чата
        [few] { $count } непрочитанных сообщения чата
        [many] { $count } непрочитанных сообщений чата
       *[other] { $count } непрочитанного сообщения чата
    }
NoticeFriendRequest = Запрос в друзья от игрока { $player }
CardYou = Это вы
CardFriend = Друзья
CardFriendToday = Дружите с сегодняшнего дня
CardFriendDays =
    { $count ->
        [one] Дружите { $count } день
        [few] Дружите { $count } дня
        [many] Дружите { $count } дней
       *[other] Дружите { $count } дня
    }
CardFriendMonths =
    { $count ->
        [one] Дружите { $count } месяц
        [few] Дружите { $count } месяца
        [many] Дружите { $count } месяцев
       *[other] Дружите { $count } месяца
    }
CardFriendYears =
    { $count ->
        [one] Дружите { $count } год
        [few] Дружите { $count } года
        [many] Дружите { $count } лет
       *[other] Дружите { $count } года
    }
CardAskedYou = Хочет добавить вас в друзья
CardAsked = Запрос в друзья отправлен
CardBlocked = Заблокирован
CardGuest = Гость · нельзя добавить
CardPlayedToday = Играли вместе сегодня
CardPlayedDays =
    { $count ->
        [one] Играли вместе { $count } день назад
        [few] Играли вместе { $count } дня назад
        [many] Играли вместе { $count } дней назад
       *[other] Играли вместе { $count } дня назад
    }
CardOwnGames =
    { $count ->
        [one] { $count } игра · побед: { $wins }
        [few] { $count } игры · побед: { $wins }
        [many] { $count } игр · побед: { $wins }
       *[other] { $count } игры · побед: { $wins }
    }
CardNoGames = Игр пока не было
