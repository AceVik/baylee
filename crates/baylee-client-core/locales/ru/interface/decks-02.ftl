BuildRailType = Тип карты
BuildRailMana = Мана-ценность
BuildRailShow = Показать
BuildAlsoNarrowing = также фильтруют: { $chips }
BuildChoosePrinting = Выбрать издание…
BuildOpenCard = Открыть карту
BuildAddToMain = Добавить в основную
BuildAddToSide = Добавить в сайдборд
BuildMoveToSide = Переместить в сайдборд
BuildMoveToMain = Переместить в основную
BuildRemoveAll = Удалить все
BuildHintMove = переместить
BuildHintAdd = добавить
BuildHintOther = другой список
BuildHintSearch = поиск
BuildHintPreview = карта
BuildCommander = Командир
BuildNoCommander = нет
BuildChoose = Выбрать
BuildPartner = Партнёр
BuildTabMain = Основная
BuildTabSide = Сайдборд
BuildTabStats = Статистика
BuildByType = По типу
BuildByManaValue = По мана-ценности
BuildByColour = По цвету
BuildCollapseAll = Свернуть всё
BuildExpandAll = Развернуть всё
BuildManaValue = Мана-ценность { $mana_value }
BuildManaValueUp = Мана-ценность { $mana_value }+
BuildMulticolour = Многоцветные
BuildShakyOne = 1 карта реализована не полностью
BuildShakyMany = Карт реализовано не полностью: { $count }
BuildManaCurve = Кривая маны
BuildCurveNote = карты кроме земель по мана-ценности
BuildCurveLit = Выделено: { $card_type }
BuildColourPips = Символы маны
BuildLandShare = { $count } из { $total }
BuildDrawSeven = Взять семь
BuildDrawNote = при каждом нажатии колода перетасовывается заново · карты из неё не уходят
BuildStatsEmpty = Добавьте карты, чтобы увидеть статистику колоды
BuildLastAdded = Недавно добавленные
BuildPanePool = Набор карт
BuildPaneDeck = Колода
BuildNoCatalog = У этого шлюза нет поиска карт – показаны только встроенные карты
DeckTileIllegal = Недопустима
BuildSyntaxList = в этом списке запретов
DeckTierUnranked = Не проверена
DeckTierInitiate = Медный посвящённый
DeckTierApprentice = Железный ученик
DeckTierAdept = Бронзовый адепт
DeckTierVanguard = Серебряный авангард
DeckTierTactician = Изумрудный тактик
DeckTierChampion = Сапфировый чемпион
DeckTierMaster = Золотой мастер
DeckTierGrandmaster = Рубиновый гроссмейстер
DeckTierArchmage = Аметистовый архимаг
DeckTierMythic = Мифическая искра
DeckTierTranscendent = Вечный эфир
DeckTierTooltipNext = Ранг колоды { $level }/11: { $title }{ "\u000A" }Игр: { $games } · побед: { $wins } ({ $rate }% побед){ "\u000A" }Следующая рамка ({ $next }): игр { $next_games } и побед { $next_wins }
DeckTierTooltipMax = Ранг колоды { $level }/11: { $title } (высший уровень!){ "\u000A" }Игр: { $games } · побед: { $wins } ({ $rate }% побед)
BuildCardFavDeckChip = ★ Избранное колоды
BuildCardFavGlobalChip = ★ Общее избранное
BuildCardFavDeckItem = Избранное (эта колода)
BuildCardFavGlobalItem = Избранное (общее)
BuildFavGlobalShort = Общ.
BuildFavDeckTip = Только избранные для этой колоды
BuildFavGlobalChip = ★ Общее
BuildFavGlobalTip = Только общие избранные карты
BuildGroupByType = По типу
BuildViewList = Список
BuildViewGrid = Сетка
BuildViewCompact = Компактно
BuildSortCriterionTip = Выбрать критерий сортировки
BuildSortDirAscTip = Порядок: по возрастанию (нажмите для убывания)
BuildSortDirDescTip = Порядок: по убыванию (нажмите для сброса)
BuildSortDirUnsetTip = Порядок: по умолчанию (нажмите для возрастания)
BuildVariantsTitle = Варианты колоды по форматам
BuildVariantSave = + Сохранить состояние как вариант для { $format }
BuildVariantsNote = Храните отдельные списки этой колоды для нескольких форматов. Каждый вариант проверяется по своему формату и списку запретов.
BuildVariantLegal = Допустима
BuildVariantIssues =
    { $count } { $count ->
        [one] проблема
        [few] проблемы
        [many] проблем
       *[other] проблемы
    }
BuildVariantUnchecked = Не проверено
BuildVariantActivate = Активировать
BuildStatAvgMana = СРЕДНЯЯ МАНА-ЦЕННОСТЬ
BuildStatManaSub =
    Σ { $total } маны · { $spells } { $spells ->
        [one] заклинание
        [few] заклинания
        [many] заклинаний
       *[other] заклинания
    }
BuildStatLandShare = ДОЛЯ ЗЕМЕЛЬ
BuildStatInstantSpeed = МГНОВЕННАЯ СКОРОСТЬ
BuildStatLegendary =
    { $count } { $count ->
        [one] легендарная карта
        [few] легендарные карты
        [many] легендарных карт
       *[other] легендарной карты
    }
BuildStatRecord = РЕЗУЛЬТАТЫ И РАНГ
BuildStatNoGames = 0 игр
BuildStatRecordLine = Побед: { $wins } / игр: { $games } ({ $percent }%)
BuildStatTierLine = Уровень { $level }/11 · { $title }
BuildPipsVsSources = Символы стоимости и источники маны
BuildPipsDetail =
    { $pips } { $pips ->
        [one] символ
        [few] символа
        [many] символов
       *[other] символа
    } · { $sources } { $sources ->
        [one] источник
        [few] источника
        [many] источников
       *[other] источника
    }
BuildRarityDistribution = Распределение редкости
BuildOddsHead = Шансы стартовой руки (7 карт) и симулятор
BuildOddsText = ≥ 2 земель: { $two_plus }% · 2–4 земли: { $two_to_four }% · ход с МЦ ≤ 2: { $early }%
BuildHandSummary =
    Взятую руку составляют: { $lands } { $lands ->
        [one] земля
        [few] земли
        [many] земель
       *[other] земли
    } · { $spells } { $spells ->
        [one] другая карта
        [few] другие карты
        [many] других карт
       *[other] другой карты
    }
DecksAllFormats = Все форматы
DeckWithCommander =
    { $cards } + { $commanders } { $commanders ->
        [one] командир
        [few] командира
        [many] командиров
       *[other] командира
    }
BuildStatsBesideCommander = без командира
