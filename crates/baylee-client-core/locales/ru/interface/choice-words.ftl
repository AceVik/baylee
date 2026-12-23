OptionTogether = { $first }, { $second }
OptionLoses = теряет: { $ability }
AbilityBanding = объединение
AbilityFlying = полёт
AbilityFirstStrike = первый удар
AbilityDoubleStrike = двойной удар
AbilityTrample = пробивной удар
AbilityHaste = ускорение
AbilityVigilance = бдительность
AbilityLifelink = цепь жизни
AbilityDeathtouch = смертельное касание
AbilityMenace = угроза
AbilityReach = захват
AbilityHexproof = порчеустойчивость
AbilityIndestructible = неразрушимость
AbilityShadow = тень
AbilitySwampwalk = знание болот
AbilityDefender = защитник
AbilityRampage = ярость { $amount }
AbilityProtectionWhite = защита от белого
AbilityProtectionBlue = защита от синего
AbilityProtectionBlack = защита от чёрного
AbilityProtectionRed = защита от красного
AbilityProtectionGreen = защита от зелёного
AbilityProtectionArtifacts = защита от артефактов
AbilityProtectionColorless = защита от бесцветного
AbilityProtectionChosen = защита от выбранного вами цвета
OptionBaseSize = базовые сила и выносливость { $power }/{ $toughness }
OptionBasePower = базовая сила { $power }
OptionBaseToughness = базовая выносливость { $toughness }
OptionTap = повернуть
OptionUntap = развернуть
OptionPutCounters = положить { $count } { $counter } на цель
OptionPutCountersHere = положить { $count } { $counter } на этот перманент
OptionRemoveCounters = удалить { $count } { $counter } с этого перманента
OptionDestroyEnchantments = уничтожить все чары
OptionDestroyNonwhiteEnchantments = уничтожить все небелые чары
OptionDestroyLands = уничтожить все земли
OptionDestroyCreatures = уничтожить все существа
OptionDestroyGreenCreatures = уничтожить все зелёные существа
OptionDestroyWhiteCreatures = уничтожить все белые существа
OptionDestroyOddCreatures = уничтожить все существа с нечётной мана-стоимостью
OptionDestroyEvenCreatures = уничтожить все существа с чётной мана-стоимостью
OptionDestroyOtherOddCreatures = уничтожить все другие существа с нечётной мана-стоимостью
OptionDestroyOtherEvenCreatures = уничтожить все другие существа с чётной мана-стоимостью
OptionExileOddCreatures = изгнать все существа с нечётной мана-стоимостью
OptionExileEvenCreatures = изгнать все существа с чётной мана-стоимостью
ReselectCreature = Какое существо должно атаковать что-то другое? Выберите одно или ни одного, чтобы оставить остальные как есть.
ReselectAttacked = Что оно должно атаковать вместо этого? Выберите одно из этого или ничего, чтобы оно атаковало игрока.
OptionDamageAttackers =
    { $count ->
        [one] { $count } повреждение каждому атакующему существу
        [few] { $count } повреждения каждому атакующему существу
        [many] { $count } повреждений каждому атакующему существу
       *[other] { $count } повреждения каждому атакующему существу
    }
OptionDamageBlockers =
    { $count ->
        [one] { $count } повреждение каждому блокирующему существу
        [few] { $count } повреждения каждому блокирующему существу
        [many] { $count } повреждений каждому блокирующему существу
       *[other] { $count } повреждения каждому блокирующему существу
    }
OptionColorWord = изменить слово, обозначающее цвет
OptionLandTypeWord = изменить тип базовой земли
OptionToBattlefield = вернуть на поле битвы
OptionToHand = вернуть в руку владельца
OptionToLibraryTop = положить на верх библиотеки владельца
OptionToLibraryBottom = положить в низ библиотеки владельца
OptionCreateToken = создать фишку «{ $token }»
OptionScry = прорицание { $amount }
OptionEnergy =
    { $count ->
        [one] получить { $count } жетон энергии
        [few] получить { $count } жетона энергии
        [many] получить { $count } жетонов энергии
       *[other] получить { $count } жетона энергии
    }
OptionPlayExiled = иметь право разыграть изгнанную карту в этом ходу
OptionRevealLand = показывать карты, пока не будет показана карта земли
OptionRevealNonland = показывать карты, пока не будет показана карта, не являющаяся землёй
OptionSacrificeLand = Пожертвовать землю
OptionSacrificeFood = Пожертвовать Еду
OptionSacrificeNonland = Пожертвовать перманент, не являющийся землёй
OptionSacrificeOtherNonland = Пожертвовать другой перманент, не являющийся землёй
OptionDiscardCreature = Сбросить карту существа
OptionDiscardNonland = Сбросить карту, не являющуюся землёй
OptionSacrificePermanent = пожертвовать перманент
OptionDiscard =
    { $count ->
        [one] сбросить { $count } карту
        [few] сбросить { $count } карты
        [many] сбросить { $count } карт
       *[other] сбросить { $count } карты
    }
OptionDiscardRandom =
    { $count ->
        [one] сбросить { $count } случайную карту
        [few] сбросить { $count } случайные карты
        [many] сбросить { $count } случайных карт
       *[other] сбросить { $count } случайной карты
    }
OptionPayLife =
    { $count ->
        [one] заплатить { $count } жизнь
        [few] заплатить { $count } жизни
        [many] заплатить { $count } жизней
       *[other] заплатить { $count } жизни
    }
OptionLoseLife =
    { $count ->
        [one] потерять { $count } жизнь
        [few] потерять { $count } жизни
        [many] потерять { $count } жизней
       *[other] потерять { $count } жизни
    }
OptionTakeDamage =
    { $count ->
        [one] получить { $count } повреждение
        [few] получить { $count } повреждения
        [many] получить { $count } повреждений
       *[other] получить { $count } повреждения
    }
OptionControllerDraws =
    { $count ->
        [one] ничего не платить: контролирующий игрок берёт { $count } карту
        [few] ничего не платить: контролирующий игрок берёт { $count } карты
        [many] ничего не платить: контролирующий игрок берёт { $count } карт
       *[other] ничего не платить: контролирующий игрок берёт { $count } карты
    }
OptionErupt = пожертвовать: каждому игроку и каждому существу без полёта 1 повреждение за каждый { $counter }
OptionSacrificeSelf = пожертвовать
OptionHandToTop =
    { $count ->
        [one] положить { $count } карту из руки на верх библиотеки
        [few] положить { $count } карты из руки на верх библиотеки
        [many] положить { $count } карт из руки на верх библиотеки
       *[other] положить { $count } карты из руки на верх библиотеки
    }
OptionHandToBottom =
    { $count ->
        [one] положить { $count } карту из руки в низ библиотеки
        [few] положить { $count } карты из руки в низ библиотеки
        [many] положить { $count } карт из руки в низ библиотеки
       *[other] положить { $count } карты из руки в низ библиотеки
    }
OptionWithCounters = { $count } { $counter }
OptionNothing = ничего не делать
OptionExileHand = изгнать вашу руку
OptionDiscardHand = сбросить вашу руку
OptionShuffleHandGraveyard = втасовать вашу руку и кладбище в библиотеку
OptionDraw =
    { $count ->
        [one] взять { $count } карту
        [few] взять { $count } карты
        [many] взять { $count } карт
       *[other] взять { $count } карты
    }
OptionDrawPerEnergy = взять карту за каждую заплаченную энергию
OptionDrawCommander = взять столько карт, какова наибольшая мана-стоимость вашего командира
SideKhans = Ханы
SideDragons = Драконы
SideAbzan = Абзан
SideJeskai = Джескай
SideMardu = Марду
SideSultai = Султай
SideTemur = Темур
SideWar = Война
SidePeace = Мир
SideMoney = Деньги
SideFriends = Друзья
SideSecrets = Тайны
SideFame = Слава
SideFortune = Богатство
SideSilence = Молчание
SideSnitch = Донос
SideBelieve = Верить
SideDoubt = Сомневаться
SideNcr = НКР
SideLegion = Легион
