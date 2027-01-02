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
OptionPayUpkeep = заплатить за накопленную поддержку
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
OptionPayUpkeepEach = заплатить за накопленную поддержку: { $price } за каждый { $counter }
OptionRemoveCountersTarget = удалить { $count } { $counter } с цели
OptionTurnFaceUp = перевернуть лицом вверх
OptionPutCountersOnIt = положить { $count } { $counter } на него
SideColoredCreature = { $creature } ({ $color })
OptionDestroyArtifacts = уничтожить все артефакты
OptionSacrificeNontokenCreature = пожертвовать существо, не являющееся фишкой
FacedControllerDraws =
    { $count ->
        [one] контролирующий игрок берёт { $count } карту
        [few] контролирующий игрок берёт { $count } карты
        [many] контролирующий игрок берёт { $count } карт
       *[other] контролирующий игрок берёт { $count } карты
    }
FacedControllerSurveils =
    { $count ->
        [one] контролирующий игрок смотрит { $count } верхнюю карту библиотеки и может положить её на кладбище
        [few] контролирующий игрок смотрит { $count } верхние карты библиотеки и может положить любые на кладбище
        [many] контролирующий игрок смотрит { $count } верхних карт библиотеки и может положить любые на кладбище
       *[other] контролирующий игрок смотрит { $count } верхней карты библиотеки и может положить любые на кладбище
    }
FacedMillDamage =
    { $count ->
        [one] контролирующий игрок кладёт { $count } карту библиотеки на кладбище: повреждения вам, равные её мана-стоимости
        [few] контролирующий игрок кладёт { $count } карты библиотеки на кладбище: повреждения вам, равные их мана-стоимости
        [many] контролирующий игрок кладёт { $count } карт библиотеки на кладбище: повреждения вам, равные их мана-стоимости
       *[other] контролирующий игрок кладёт { $count } карты библиотеки на кладбище: повреждения вам, равные их мана-стоимости
    }
FacedMillLoseLife = контролирующий игрок кладёт карту библиотеки на кладбище за каждый { $counter }: потерять столько жизней
FacedExileFreeCast = изгонять карты библиотеки до первой не являющейся землёй: контролирующий игрок может разыграть её бесплатно
FacedExileDamage =
    { $count ->
        [one] изгнать { $count } верхнюю карту вашей библиотеки: повреждения вам, равные её мана-стоимости
        [few] изгнать { $count } верхние карты вашей библиотеки: повреждения вам, равные их мана-стоимости
        [many] изгнать { $count } верхних карт вашей библиотеки: повреждения вам, равные их мана-стоимости
       *[other] изгнать { $count } верхние карты вашей библиотеки: повреждения вам, равные их мана-стоимости
    }
FacedControllerCastsFree = контролирующий игрок может разыграть заклинание из руки без оплаты мана-стоимости
FacedControllerPutsFromHand = контролирующий игрок может положить карту из руки на поле битвы ({ $kinds })
FacedControllerToken = контролирующий игрок создаёт фишку «{ $token }»
FacedControllerTokens = контролирующий игрок создаёт фишки «{ $token }»: { $count }
SideBrotherhood = Братство
SideEnclave = Анклав
SideMirran = Мирранцы
SidePhyrexian = Фирексийцы
SideNonAuraEnchantment = Чары, не являющиеся аурой
NounCardsForFaceDownPile =
    { $count ->
        [one] карта для стопки рубашкой вверх (остальные лягут лицом вверх)
        [few] карты для стопки рубашкой вверх (остальные лягут лицом вверх)
        [many] карт для стопки рубашкой вверх (остальные лягут лицом вверх)
       *[other] карты для стопки рубашкой вверх (остальные лягут лицом вверх)
    }
ChoosePileForHandOf = Выберите стопку для руки игрока { $player }; другая отправится на его кладбище
FaceDownPileRow =
    { $count ->
        [one] Стопка рубашкой вверх: { $count } карта
        [few] Стопка рубашкой вверх: { $count } карты
        [many] Стопка рубашкой вверх: { $count } карт
       *[other] Стопка рубашкой вверх: { $count } карты
    }
FaceUpPileRow = Стопка лицом вверх: { $cards }
ChoosePileDestroyed = Выберите стопку, которая будет уничтожена
ChoosePileSacrificed = Выберите стопку, которая будет принесена в жертву
ChoosePileExiled = Выберите стопку, которая будет изгнана; другая выйдет на поле битвы
ChooseOnePile = Выберите одну из двух стопок
RestToYourGraveyard = { $selection }; то, что не выбрано, отправится на кладбище
