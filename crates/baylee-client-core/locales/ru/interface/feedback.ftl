ReportButton = Сообщить о проблеме
ReportKindBug = Ошибка
ReportKindImprovement = Предложение
ReportKindFeedback = Отзыв
ReportKindCrash = Сбой
ReportKindOther = Другое
ReportTextHint = Что произошло и чего вы ожидали?
ReportChars = Символов: { $count } / { $max }
ReportTextTooLong = Текст длиннее { $count } символов.
ReportIncludeHeading = Также отправить (запоминается на этом устройстве):
ReportAlways = Всегда отправляются: ваш текст, версия клиента и идентификатор игры. Шлюз добавляет собственную запись игры, в которой нет имён.
ReportAlwaysLocal = Всегда отправляются: ваш текст и версия клиента.
ReportCatSystem = Система и оборудование
ReportCatSystemHint = Платформа, число процессоров, видеокарта, окно и отступы, язык, время кадра, FPS и размер кеша карт.
ReportCatGame = Стол, каким вы его видите
ReportCatGameHint = Ваше представление поля, открытый вопрос и ваш выбор. Скрытая от вас информация не передаётся.
ReportCatLog = Ваш журнал игры
ReportCatLogHint = Имена других игроков заменяются на Игрок A, Игрок B и т. д.
ReportCatSettings = Настройки
ReportCatSettingsHint = Язык, настройки экрана, сочетания клавиш и сохранённые ответы. Без имён, адресов и токенов.
ReportCatScreenshot = Снимок окна Baylee
ReportCatScreenshotHint = Только окно Baylee в момент открытия этой формы: рабочий стол, другие программы и окна не попадают в снимок. На нём могут быть видны имена других игроков.
ReportCatNothing = (нечего отправлять)
ReportCatNoShotOnWeb = (браузерная версия не делает снимков)
ReportCatScreenshotHintWeb = Браузерный клиент не может снять своё окно, поэтому отправленные здесь отчёты никогда не включают снимок. Эта настройка действует при отправке отчёта из настольного клиента.
ReportShotSize = { $width } × { $height }, { $kilobytes } КБ
ReportCrashesBox = Отправлять отчёты о сбоях автоматически
ReportPreviewShow = Что отправляется
ReportPreviewHide = Скрыть предпросмотр
ReportSend = Отправить
ReportClose = Закрыть
ReportSending = Отправка…
ReportPreparing = Подготовка вложений…
ReportSent = Спасибо. Отчёт { $id } получен.
ReportsUnavailable = Этот шлюз сейчас не принимает отчёты.
ReportSignInAgain = Ваш сеанс завершился. Войдите снова и отправьте отчёт.
ReportTooLarge = Отчёт слишком большой. Уберите снимок окна или журнал и попробуйте снова.
ReportTooMany = Слишком много отчётов за короткое время. Подождите немного и отправьте снова.
ReportUnreachable = Не удалось связаться со шлюзом. Ваш отчёт по-прежнему здесь.
ReportNotPassedOn = Шлюз не смог передать отчёт. Ваш отчёт по-прежнему здесь; попробуйте позже.
ReportFailed = Не удалось отправить отчёт. Попробуйте позже.
ReportNeedsSession = Войдите на шлюз, чтобы отправить отчёт. Клиенту неизвестен другой адрес для отправки.
ReportGoesDirect = Вы не вошли в аккаунт, поэтому отчёт отправится напрямую в Baylee по адресу { $url }, без аккаунта.
ReportsDirectUnavailable = Прямые отчёты от клиента сейчас не принимаются. Войдите на шлюз, чтобы отправить его.
ReportDirectUnreachable = Не удалось связаться с адресом отчётов. Ваш отчёт по-прежнему здесь.
ReportRecordBox = Приложить полную запись этой игры
ReportRecordHint = Все ходы игры, размещённой на этом устройстве, начиная с перемешивания ({ $kilobytes } КБ). Видны карты всех игроков, включая скрытые руки, библиотеки и карты лицом вниз. Имена не указаны. Для каждого отчёта потребуется новое подтверждение.
ReportRecordNever = Никогда не предлагать приложить запись игры
ReportConfirmTitle = Отправить этот отчёт?
ReportConfirmTo = Кому: { $url }
ReportConfirmText =
    Ваш текст ({ $count } { $count ->
        [one] символ
        [few] символа
        [many] символов
       *[other] символа
    }) и версия сборки
ReportConfirmPart = и: { $label }
ReportConfirmRecord = и полная запись игры, размещённой на этом устройстве ({ $kilobytes } КБ): карты всех игроков, в том числе скрытые
ReportConfirmDevice = и случайный идентификатор для отчётов, созданный этим устройством, чтобы связывать отчёты с одного устройства; ваше имя, аккаунт и адрес не передаются
ReportConfirmSend = Отправить
ReportConfirmBack = Назад
ReportRecordLeftOut = Запись игры была слишком большой для вложения и не включена.
ReportLeaked = Не отправлено: отчёт содержит { $secret }. Удалите эти данные и повторите попытку.
ReportTrimmed = Чтобы уложиться в ограничение размера, снимок окна или старые строки журнала были исключены.
ReportAttachments = Вложения
ReportAttachmentsCount = { $count } из { $total }
ReportSmallLine = Символов: { $count } / { $max } · # карта · @ игрок
ReportNowhere = Некуда отправить
ReportWhatIsSent = Что отправляется
ReportRefHand = Рука
ReportRefBattlefield = Поле битвы
ReportRefStack = Стек
ReportRefGraveyard = Кладбище
ReportRefExile = Изгнание
ReportRefCommand = Командная зона
ReportRefShown = Показано
ReportRefLibraryTop = Верх библиотеки
ReportRefLogged = Видели в этой игре
ReportRefYours = ваши
ReportConfirmCardRefs =
    { $count ->
        [one] { $count } ссылка на карту
        [few] { $count } ссылки на карты
        [many] { $count } ссылок на карты
       *[other] { $count } ссылки на карты
    }
ReportConfirmPlayerNames =
    { $count ->
        [one] { $count } имя игрока
        [few] { $count } имени игрока
        [many] { $count } имён игроков
       *[other] { $count } имени игрока
    }
ReportGoesGateway = Отправляется на { $gateway } с вашим сеансом
ReportAccountBug = Baylee привязывает это сообщение об ошибке к вашей учётной записи. С 1 января 2027 года, 00:00 по берлинскому времени, каждое новое сообщение учитывается один раз.
ReportAiAsk = Проверить с ИИ
ReportAiConsent = По запросу Central передаст описание и часть журнала сервису { $provider }. Не указывайте личные данные. Оценка будет приложена, если её не удалить.
ReportAiDraftConsent = Central отправит только описание в { $provider }. Не указывайте личные данные. Комментарий ИИ будет приложен, если вы его не удалите.
ReportAiPending = Проверка… Можно отправить без результата.
ReportAiFailed = ИИ недоступен. Всё равно можно отправить.
ReportAiWarning = Возможно, правило понято неверно · Приложена непроверенная оценка ИИ. Можно отправить.
ReportAiAttached = Оценка ИИ приложена · Не проверено
ReportAiRemove = Убрать оценку
ReportOpen = Сообщить о проблеме
ReportTopic = Категория
ReportDescription = Описание
ReportReview = Проверить
ReportRetry = Повторить
ReportDelivered = Отчёт отправлен
ReportCopyId = Скопировать ID отчёта
ReportCopyFailed = Не удалось скопировать в буфер обмена.
ReportDeliveryFailed = Отчёт не отправлен
ReportSavedDraft = Черновик сохранится до конца сеанса.
