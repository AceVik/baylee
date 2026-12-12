EchoesCradleTier = Вы можете заплатить { $mana } маны любого типа, чтобы создать одно зелёное Растение 1/1.
EchoesCradleTwoTier = Вы можете заплатить { $mana } маны любого типа, чтобы создать два зелёных Растения 1/1.
EchoesBannerTier = Фишки существ под вашим контролем получают +{ $power }/+{ $toughness }.
EchoesBannerTrample = Они также имеют пробивной удар.
EchoesHarvestEvent = Каждая умирающая фишка существа под вашим контролем сохраняет здесь один заряд. Другие смерти и изгнание не учитываются.
EchoesRootsEvent = Каждая выходящая под вашим контролем фишка существа сохраняет здесь один заряд. Существа не-фишки не учитываются.
EchoesStoredManaTier =
    { $count ->
        [one] Поверните и потратьте один заряд: добавьте { $mana } маны ({ $color }).
        [few] Поверните и потратьте { $count } заряда: добавьте { $mana } маны ({ $color }).
        [many] Поверните и потратьте { $count } зарядов: добавьте { $mana } маны ({ $color }).
       *[other] Поверните и потратьте { $count } заряда: добавьте { $mana } маны ({ $color }).
    }
EchoesStoredManaFreeTier =
    { $count ->
        [one] Потратьте один заряд: добавьте { $mana } маны ({ $color }). Без поворота.
        [few] Потратьте { $count } заряда: добавьте { $mana } маны ({ $color }). Без поворота.
        [many] Потратьте { $count } зарядов: добавьте { $mana } маны ({ $color }). Без поворота.
       *[other] Потратьте { $count } заряда: добавьте { $mana } маны ({ $color }). Без поворота.
    }
EchoesColorlessMana = бесцветная
EchoesGreenMana = зелёная
EchoesSatchel = Сумка учёного
EchoesCompass = Компас путеводителя
EchoesGrove = Живая роща
EchoesHealing = Зелье лечения
EchoesMana = Зелье маны
EchoesMythic = Мифическое зелье
EchoesUnknownCard = Карта недоступна в этом клиенте
EchoesCardEffect = Добавляет один экземпляр в вашу коллекцию. Измените колоду, чтобы включить его.
EchoesHealingEffect = Одно применение: получите 5 жизней активируемой способностью.
EchoesManaEffect = Одно применение: добавьте одну ману любого цвета мана-способностью.
EchoesMythicEffect = Материал для создания: объедините с одной редкой реликвией, чтобы получить её мифическую редкую форму. Нельзя использовать за столом.
EchoesLifeEffect = +{ $life } к начальным жизням, пока экипировано.
EchoesCardsEffect = +{ $cards } к стартовым картам · +{ $maximum } к максимальному размеру руки, пока экипировано.
EchoesMulliganEffect = +{ $number } бесплатных маллиганов, пока экипировано.
EchoesGroveEffect =
    { $count ->
        [one] Начните с удаляемым артефактом, создающим одно зелёное Растение 1/1 в начале каждого вашего поддержания.
        [few] Начните с удаляемым артефактом, создающим { $count } зелёных Растения 1/1 в начале каждого вашего поддержания.
        [many] Начните с удаляемым артефактом, создающим { $count } зелёных Растений 1/1 в начале каждого вашего поддержания.
       *[other] Начните с удаляемым артефактом, создающим { $count } зелёного Растения 1/1 в начале каждого вашего поддержания.
    }
EchoesDeckCount = Ваша колода · { $number } / 40–60 карт
EchoesDeckRules = Базовые земли бесплатны. Используйте принадлежащие вам карты, до четырёх экземпляров каждой. Изменения черновика остаются локальными до сохранения.
EchoesSaveDeck = Сохранить колоду
EchoesResetDeck = Отменить изменения
EchoesAdd = Добавить
EchoesRemove = Удалить
EchoesConfirmBuy = Купить { $goods } за { $price } золота? Назначение: { $destination }. Предложение исчезнет только после подтверждения покупки сервером.
EchoesConfirmSell = Продать { $goods } за { $price } золота? Этот экземпляр будет израсходован.
EchoesConfirmMove = Переместить { $goods } в { $destination }? Занимающий слот предмет переместится в прежний слот.
EchoesConfirmFuse = Израсходовать ингредиенты: { $ingredients }. Более сильная реликвия попадёт в { $destination }. Израсходованные ингредиенты нельзя вернуть.
EchoesConfirmDeck = Сохранить эту колоду из { $number } карт для следующей дуэли?
EchoesConfirmPin = { $action }: { $goods }?
EchoesFreezeConfirm = Заморозить полку? Непроданные предметы останутся до следующего посещения. Пустые слоты заполнятся.
EchoesThawConfirm = Разморозить полку? Все предметы будут выбраны заново при следующем обновлении или посещении.
EchoesRewardReady = Выберите добычу
EchoesConfirmReward = Взять эти карты ({ $count })? За уже имеющиеся карты вы получите указанное золото.
EchoesRewardCount = Выбрано { $selected } из { $required }
EchoesRewardLead = Часть сборки оппонента, добытая в бою. Выберите карты для этого похода; добавить их в колоду можно в магазине. За карты, уже имеющиеся в коллекции, вы получите указанное золото.
EchoesRewardDuplicate = Уже есть · +{ $gold } золота
EchoesRewardInspect = Прочитать карту
EchoesRewardSelected = Выбрано
EchoesRewardSelect = Выбрать
EchoesRewardEmpty = У этого оппонента не было подходящих небазовых карт. Вы всё равно получите золото за дуэль.
EchoesRewardClaim = Забрать добычу и продолжить
EchoesFreezeShelf = Заморозить полку
EchoesShelfFrozen = Полка заморожена
EchoesConfirmRefresh = Потратить { $price } золота, чтобы заменить все незакреплённые предложения? Закреплённые останутся.
EchoesConfirmMythic = Заменить полезное предложение { $number } мифическим зельем за 24 золота? Существующее закрепление предложения будет снято. Это не покупает зелье.
EchoesSellCardBtn = Продать +{ $gold } золота
EchoesSellCardTip = Продать неиспользуемую карту за { $gold } золота
EchoesSellSaveFirstTip = Сначала сохраните изменения колоды, чтобы продавать удалённые карты
EchoesCardSold = { $card } продана за +{ $gold } золота
EchoesRunSortNewestTip = Сортировать по новизне
EchoesRunSortNameTip = Сортировать по названию (А–Я)
EchoesRunSortValueTip = Сортировать по стоимости в золоте
EchoesRunSortFamilyTip = Сортировать по семейству предметов
EchoesRunSortRarityTip = Сортировать по редкости
EchoesRunGroupsTip = Группировать предметы
EchoesFreezeShelfTip = Заморозить полку – сохранить непроданные предметы до следующего посещения
EchoesThawShelfTip = Полка заморожена – нажмите, чтобы разморозить
EchoesDeckButtonTip = Изменить колоду (карт: { $count })
EchoesRetireTip = Прекратить – отказаться от этой экспедиции
EchoesNotEnoughGold = Недостаточно золота
EchoesSpareCardsToggle = Запасные карты ({ $count })
EchoesSpareCardsTitle = Продать запасные карты
EchoesSpareCardsLead = Принадлежащие вам небазовые карты вне активной колоды и сайдборда можно продать за золото.
EchoesSpareCardsNoneTip = Нет неиспользуемых небазовых карт вне колоды
EchoesConfirmSellCard = Продать { $card } за { $price } золота? Один неиспользуемый экземпляр будет удалён из коллекции похода.
EchoesRewardClaimProgress = Забрать добычу ({ $selected } / { $required })
EchoesRewardNeedMore =
    { $count ->
        [one] Выберите ещё 1 карту, чтобы продолжить
        [few] Выберите ещё { $count } карты, чтобы продолжить
        [many] Выберите ещё { $count } карт, чтобы продолжить
       *[other] Выберите ещё { $count } карты, чтобы продолжить
    }
EchoesRewardMaxSelected = Выбрано максимальное количество – сначала нажмите на выбранную карту, чтобы снять выбор
EchoesRewardEarnedGold = +{ $gold } золота
EchoesRewardGoldBreakdownTip = Показать состав награды
EchoesRewardSourceDuel = Завершение дуэли
EchoesRewardSourceRelics = Экипированные реликвии
EchoesRewardSourceDuplicates = Обмен дубликатов (при получении)
EchoesRewardDuplicateShort = Уже есть · +{ $gold } золота
EchoesRewardViewDeck = Посмотреть колоду ({ $count })
EchoesRewardCurveLabel = Кривая маны
AdventCalendar = Зимняя таверна · Адвент-календарь
AdventTavern = Зимняя таверна
AdventName = Адвент-календарь
AdventGallery = Моя коллекция
AdventDoors = Календарь
AdventUnavailable = Central не смог выполнить запрос.
AdventRetry = Повторить
AdventLoading = Загрузка из Central…
AdventImageLoading = Загрузка ваших личных иллюстраций…
AdventImageFailed = Не удалось загрузить иллюстрацию.
AdventApplyDeck = Применить к колоде
AdventEmpty = Полученные адвент-награды появятся здесь.
AdventDoor = Дверца { $door }
AdventLocked = Ещё не открыто
AdventAvailable = Доступна головоломка
AdventSolved = Решено
