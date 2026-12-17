ImportDeck = Импорт
ExportDeck = Экспорт
ImportTitle = Импортировать колоду
ExportTitle = Экспортировать эту колоду
PasteFromClipboard = Вставить
ImportClear = Очистить
ImportTake = Импортировать колоду
TransferClose = Закрыть
ImportBoxEmpty = Пока ничего не вставлено
ImportedDeckName = Импортированная колода
ImportHowTo = Скопируйте список колоды, экспорт Baylee, JSON или YAML либо экспорт Moxfield (More → Export → Copy for Moxfield). Вставьте его сюда кнопкой «Вставить» или Ctrl/Cmd+V. Формат определяется автоматически.
ImportReadAs = Формат: { $format }. Строк: { $count } · Карт: { $copies }
ImportReplaces = Импорт заменит колоду в редакторе новой несохранённой колодой. Сохранённая колода не изменится.
ImportMoxfieldLink = Это ссылка на колоду на { $site }, которую Baylee не может прочитать напрямую. Откройте колоду на { $site } → More → Export → Copy for Moxfield, затем вставьте её сюда.
ImportNotFetched = Эта версия пока не может загрузить колоды по ссылкам с { $site }. Экспортируйте колоду там как текст и вставьте сюда.
ImportUnknownLink = Baylee не может прочитать колоды с { $host }. Экспортируйте колоду там как текстовый список и вставьте сюда.
ImportTook = Импортировано из { $format }. Строк: { $count } · Карт: { $copies }
ImportWaitingForPool = Ожидание набора карт для проверки названий…
ImportUnknownCards = Нет в наборе карт этого шлюза: { $count }. Удалите их перед сохранением:
ImportSkipped = Строк не из списка колоды: { $count }
ImportSkippedLine = { "  " }строка { $line }: { $text }
ImportMaybeNotKept = Строки maybeboard не сохранены, поскольку Baylee не хранит maybeboard: { $count }
ImportNotALeader = { $card } не может возглавлять колоду, поэтому не отмечена как командир.
ImportNamedForYou = В файле не указано название колоды, поэтому она названа «{ $deck }».
ImportDefaultPrinting = Строки без издания используют издание по умолчанию: { $count }
ImportDefaultLanguage = Строки без указания языка считаются английскими: { $count }
ImportNoCommander = В файле не указан командир. Для колоды Commander назначьте его в меню карты в списке колоды.
ImportTooLarge = Текст слишком велик для колоды: не более 256 КиБ.
ImportTooManyRows = Файл колоды может содержать не более 1000 строк; в этом файле их { $count }.
ImportNothing = Формат списка колоды не распознан.
ImportUnreadable = Строки колоды не найдены. Строка { $line }: { $text }
ImportSyntax = Не удалось прочитать файл: { $error }
ImportVersion = Это документ колоды версии { $version }; данная сборка читает версию 1. Обновите Baylee для импорта.
ImportDeckName = Название колоды слишком длинное или содержит перенос строки.
ImportCardRefused = Не удалось импортировать карту { $position }: { $reason }
ImportCardName = нет названия.
ImportCardCount = количество должно быть от 1 до 1000000.
ImportCardNote = заметка длиннее 500 символов.
ImportCardUnstorable = название или издание нельзя сохранить в таком виде.
ExportComplete = Этот формат сохраняет все данные о колоде.
ExportLeavesOut = { $format } не может сохранить всё; пропущено:
LossName = название колоды
LossLang = языки, строк: { $count }
LossScryfallId = точные идентификаторы изданий, строк: { $count }
LossNote = заметки, строк: { $count }
LossFinish = голографические, блестящие и галактические покрытия записаны как нефольгированные, строк: { $count }
LossCollectorNumber = коллекционные номера без выпуска, строк: { $count }
LossMaybeboard = maybeboard, строк: { $count }
ExportCopied = Скопировано в буфер обмена.
ExportCopyFailed = Не удалось записать в буфер обмена. Сохраните как файл.
ExportSavedTo = Сохранено как { $path }
ExportDownloaded = Загрузка { $file }
ExportSaveFailed = Не удалось сохранить файл: { $error }
ImportKeys = Ctrl/Cmd+V вставляет · Enter импортирует · Esc закрывает
ImportSearchKeys = Enter выбирает первую карту · Esc возвращает к списку
ImportAdded = Добавлено в «{ $deck }». Строк: { $count } · Карт: { $copies }
ImportLeftOut = Пропущено, нет в наборе карт этого шлюза: { $count }
ImportDone = Колода импортирована
ImportAnother = Импортировать ещё
ImportRawText = Вставленный текст
ImportRawTextTip = Показать текст в точности как вставлен
ImportDeckNameLabel = НАЗВАНИЕ КОЛОДЫ
ImportShowAll = Все { $count }
ImportShowUnknown = Неизвестные { $count }
ImportShowStubs = Заглушки { $count }
ImportShowStubsTip = Карты, которые Baylee пока не может разыграть как написано
ImportSearchHint = Добавить карту: название, тип, текст…
ImportReplaceHint = Найдите нужную карту…
ImportReplacing = Замена «{ $name }»: выберите нужную карту.
ImportAdding = Выберите карту для добавления в список.
ImportBackToList = Вернуться к списку
ImportZoneCommander = КОМАНДИР · { $count }
ImportZoneMain = ОСНОВНАЯ КОЛОДА · { $count }
ImportZoneSide = САЙДБОРД · { $count }
ImportZoneMaybe = MAYBEBOARD · { $count } · не импортируется
ImportUnknownCard = Нет в наборе карт
ImportDidYouMean = Вы имели в виду { $name }?
ImportTakeGuess = Использовать эту карту
ImportReplace = Заменить другой картой
ImportRowRemove = Удалить из импорта
ImportRowToSide = Переместить в сайдборд
ImportRowToMain = Переместить в основную колоду
ImportRowLead = Назначить командиром
ImportRowUnlead = Убрать роль командира
ImportAddMain = Добавить в основную колоду
ImportAddSide = Добавить в сайдборд
ImportInList = В списке: { $count }
ImportNoResults = Подходящих карт нет.
ImportNoNear = Похожих названий не найдено. Введите текст для поиска.
ImportNoneUnknown = Все названия есть в наборе карт.
ImportNoneStubs = Все карты здесь играбельны.
ImportListEmpty = Список пуст. Добавьте карту через поиск или вставьте колоду.
ImportTakeCount =
    { $count ->
        [one] Импортировать { $count } карту
        [few] Импортировать { $count } карты
        [many] Импортировать { $count } карт
       *[other] Импортировать { $count } карты
    }
ImportReset = Сбросить
ImportResetTip = Отменить все изменения в списке
ImportAsNew = Как новую колоду
ImportIntoDeck = Добавить в эту колоду
ImportIntoDeckTip = Карты будут добавлены в колоду в редакторе. Её название, формат и командир сохранятся.
ImportFormats = Текстовый список · Baylee · JSON · YAML · Moxfield
ImportDropHint = Или перетащите файл колоды в окно.
ImportNotText = Это не текстовый файл. Baylee читает колоды из текстового списка или экспорта JSON либо YAML.
ImportAskTitle = Импортировать эту колоду?
ImportAskUnknown =
    { $count ->
        [one] { $count } названия нет в наборе карт; оно исключено из колоды.
        [few] { $count } названий нет в наборе карт; они исключены из колоды.
        [many] { $count } названий нет в наборе карт; они исключены из колоды.
       *[other] { $count } названия нет в наборе карт; они исключены из колоды.
    }
ImportAskUnsaved = В колоде в редакторе есть несохранённые изменения. Они будут потеряны при замене новой колодой.
ImportResetNothing = Пока ничего не изменено.
ImportNothingToTake = Ни одну карту из этого списка нельзя импортировать.
ImportAddingTo = Добавление в «{ $deck }»
ImportPasteOver = Прочитать буфер обмена заново; это заменит список.
ImportClearTip = Очистить окно и начать заново.
ExportKeys = ← → формат · Ctrl/Cmd+C копирует · Ctrl/Cmd+S сохраняет · Esc закрывает
ImportNoneStubsShaky =
    { $count ->
        [one] Заглушек нет. { $count } карта ещё не полностью реализована: { $names }.
        [few] Заглушек нет. { $count } карты ещё не полностью реализованы: { $names }.
        [many] Заглушек нет. { $count } карт ещё не полностью реализованы: { $names }.
       *[other] Заглушек нет. { $count } карты ещё не полностью реализовано: { $names }.
    }
ImportPublicFile = Запросить этот публичный файл напрямую с { $site }. Будет загружен только файл. Отправка его текста ИИ выбирается отдельно.
ImportFetch = Загрузить файл
ImportUndoAssistant = Отменить чтение ИИ
ImportFetching = Загрузка публичного файла…
ImportFetchFailed = Файл недоступен. Используйте публичный файл колоды UTF-8 размером до 256 КиБ или вставьте текст.
ImportFileHint = Вставьте список, описание или ссылку на публичный файл GitHub (например, .txt).
ImportPrintSummary = Указано издание · { $prints }    Фольгированные · { $foils }    Травлёные · { $etched }
ImportSharedFlavorName = Альтернативное название нескольких карт
ImportLeftOutShared = Пропущено, альтернативное название нескольких карт: { $count }
ImportFlavorRead = Прочитано как альтернативное название: { $flavor } → { $name }
