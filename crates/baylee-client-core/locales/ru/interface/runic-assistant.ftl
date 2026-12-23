RunicRewardDrain = Каждый оппонент теряет { $count } жизней
RunicRewardScry = Прорицание { $count }
RunicRewardPlant =
    { $count ->
        [one] Создайте { $count } зелёную фишку существа Растение 1/1
        [few] Создайте { $count } зелёные фишки существа Растение 1/1
        [many] Создайте { $count } зелёных фишек существа Растение 1/1
       *[other] Создайте { $count } зелёной фишки существа Растение 1/1
    }
RunicRewardDraw = Возьмите карту
RunicRewardSoldier =
    { $count ->
        [one] Создайте { $count } белую фишку существа Солдат 1/1
        [few] Создайте { $count } белые фишки существа Солдат 1/1
        [many] Создайте { $count } белых фишек существа Солдат 1/1
       *[other] Создайте { $count } белой фишки существа Солдат 1/1
    }
RunicRewardMana = Добавьте одну ману любого цвета
RunicRewardGuard = Существа под вашим контролем получают +0/+{ $count } до конца хода
RunicRewardPower = Существа под вашим контролем получают +{ $count }/+0 до конца хода
RunicRewardLoot = Возьмите карту, затем сбросьте карту
RunicAttackDrain = Каждый раз, когда атакует одно или несколько существ под вашим контролем, каждый оппонент теряет 1 жизнь.
RunicDiscardLife = Каждый раз, когда вы сбрасываете карту, вы получаете 1 жизнь.
FilterChipHideInDeck = нет в колоде
FilterChipHideInSide = нет в сайдборде
FilterResetAll = Сбросить фильтры
FilterSectionSort = Сортировка
FilterSectionQuery = Расширенный поисковый запрос
PlatePlayerRank = Игрок
PlateDeckRank = Колода
PlateTopAward = Лучший значок
PlateEstimated = Колода (оценка)
PrivateDeckChanged = Эта колода изменена на другом устройстве. Загрузите текущую версию перед сохранением.
PrivateDraftRecoveredCopy = Эта колода изменена на другом устройстве. Ваши несохранённые изменения открыты как отдельная копия.
AiKindHouse = встроенный ИИ
AiKindModel = языковая модель
AiKindNet = Baylee AI
AiKindOther = ИИ
AiBadgeSpoken = Игрок ИИ: { $label } ({ $kind })
# An AI account's name in a sentence.
# Arguments: name
AiNamed = { $name } (ИИ)
AiPlaysFair = Он играет, видя только собственное представление, как и вы.
AiModelProvider = Поставщик получает ходы игр, в которых он участвует.
AssistName = Помощник
AssistSearchHint = Опишите, что ищете…
AssistTableHint = Опишите ваш стол…
AssistRefines = Уточняет текущий фильтр.
AssistTierLow = Быстро
AssistTierMedium = Баланс
AssistTierHigh = Тщательно
AssistVia = через { $provider } · сегодня осталось { $left } из { $daily }
AssistPrivacy = Ваш текст отправляется внешнему поставщику { $provider } для обработки.
AssistCreateFilter = Создать фильтр
AssistFillTable = Заполнить стол
AssistCancel = Отмена
AssistProgress = { $secs } с из возможных { $limit } с
AssistCount = { $count } / { $limit }
AssistFilterSet = Фильтр установлен.
AssistTableFilled = Стол заполнен. Проверьте отмеченные поля.
AssistUndo = Отменить
AssistMarked = Установлено помощником
AssistTimeout = Это заняло слишком много времени. Попробуйте меньше слов или режим «Быстро».
AssistUnreadable = Ответ оказался непригодным. Попробуйте другие слова.
AssistUnavailable = Помощник сейчас недоступен.
AssistNeedsCentral = Для помощника нужен аккаунт Baylee Central. Войдите, чтобы воспользоваться им.
AssistNotOffered = Baylee Central сейчас не предлагает помощника.
AssistRunning = Запрос ещё выполняется. Одну минуту.
AssistExhausted = Лимит на сегодня исчерпан. Завтра будет ещё.
AssistBusy = Сейчас занято. Попробуйте чуть позже.
AssistFailed = Не получилось. Попробуйте снова.
AssistDeckOffer = Попросите ИИ определить карты и издания. Проверьте список перед принятием.
AssistReadDeck = Прочитать с помощником
AssistDeckTooLong = Помощник читает не более 60 000 символов. Вставьте меньше текста.
AssistDeckRead = Прочитано помощником. Строк: { $count } · Карт: { $copies }. Возможны ошибки: проверьте список перед принятием.
AssistDeckTook = Импортировано с помощником. Строк: { $count } · Карт: { $copies }
AssistNoDeck = Помощник не нашёл список колоды в этом тексте.
