OptionTogether = { $first }, { $second }
OptionLoses = Теряет: { $ability }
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
AbilityProtectionChosen = защита от выбранного тобой цвета
OptionBaseSize = Базовые сила и выносливость { $power }/{ $toughness }
OptionBasePower = Базовая сила { $power }
OptionBaseToughness = Базовая выносливость { $toughness }
OptionTap = Повернуть
OptionUntap = Развернуть
OptionPutCounters = Положить { $count } { $counter }
OptionRemoveCounters = Удалить { $count } { $counter }
OptionDestroyEnchantments = Уничтожить все чары
OptionDestroyNonwhiteEnchantments = Уничтожить все небелые чары
OptionDestroyLands = Уничтожить все земли
OptionDestroyCreatures = Уничтожить все существа
OptionDestroyGreenCreatures = Уничтожить все зелёные существа
OptionDestroyWhiteCreatures = Уничтожить все белые существа
OptionDamageAttackers = Повреждения каждому атакующему существу: { $amount }
OptionDamageBlockers = Повреждения каждому блокирующему существу: { $amount }
OptionColorWord = Изменить слово, обозначающее цвет
OptionLandTypeWord = Изменить тип базовой земли
OptionToBattlefield = Вернуть на поле битвы
OptionToHand = Вернуть в руку владельца
OptionToLibraryTop = Положить на верх библиотеки владельца
OptionToLibraryBottom = Положить в низ библиотеки владельца
OptionCreateToken = Создать фишку «{ $token }»
OptionEnergy = Получить энергию: { $amount }
OptionPlayExiled = Можно разыграть изгнанную карту в этом ходу
OptionRevealLand = Показывать карты до карты земли
OptionRevealNonland = Показывать карты до карты, не являющейся землёй
OptionSacrificeLand = Пожертвовать землю
OptionSacrificeFood = Пожертвовать Еду
OptionSacrificeNonland = Пожертвовать перманент, не являющийся землёй
OptionSacrificeOtherNonland = Пожертвовать другой перманент, не являющийся землёй
OptionDiscardCreature = Сбросить карту существа
OptionDiscardNonland = Сбросить карту, не являющуюся землёй
OptionLoseLife = Потерять жизни: { $amount }
OptionTakeDamage = Получить повреждения: { $amount }
OptionPayNothing = Ничего не платить
OptionErupt = Пожертвовать: каждому существу без полёта и каждому игроку повреждения по числу его жетонов ({ $counter })
OptionSacrificeSelf = Пожертвовать
# Arguments: count
OptionHandToTop =
    { $count ->
        [one] Положить { $count } карту из руки на верх библиотеки
        [few] Положить { $count } карты из руки на верх библиотеки
        [many] Положить { $count } карт из руки на верх библиотеки
       *[other] Положить { $count } карты из руки на верх библиотеки
    }
# Arguments: count
OptionHandToBottom =
    { $count ->
        [one] Положить { $count } карту из руки в низ библиотеки
        [few] Положить { $count } карты из руки в низ библиотеки
        [many] Положить { $count } карт из руки в низ библиотеки
       *[other] Положить { $count } карты из руки в низ библиотеки
    }
# Counters something enters with: "1 menace counter".
# Arguments: count, counter
OptionWithCounters = { $count } { $counter }
