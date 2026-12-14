LogReturned = { $player } вернулся
LogLandPlayedYou = { $you_subject } сыграли { $land }{ $from }
LogLandPlayed = { $player } сыграл { $land }{ $from }
LogCastYou = { $you_subject } разыграли { $spell }{ $from }
LogCast = { $player } разыграл { $spell }{ $from }
LogAbilityYou = { $you_subject } поместили способность { $source } в стек
LogAbility = { $player } поместил способность { $source } в стек
LogActivatedYou = { $you_subject } активировали { $source }
LogActivated = { $player } активировал { $source }
LogTriggeredYou = { $source } сработал для { $you_object }
LogTriggered = { $source } сработал для игрока { $player }
LogLifeNowPoints =
    { $count ->
        [one] теперь жизней: { $life } (было { $before })
        [few] теперь жизней: { $life } (было { $before })
        [many] теперь жизней: { $life } (было { $before })
       *[other] теперь жизней: { $life } (было { $before })
    }
LogCountered = { $spell } отменено
LogDidNotResolve = { $object } не разрешился
LogAbilityDidNotResolve = Способность { $object } не разрешилась
LogDrewYou = { $you_subject } взяли { $cards }
LogDrew = { $player } взял { $cards }
LogDrewCardsYou =
    { $count ->
        [one] { $you_subject } взяли { $count } карту
        [few] { $you_subject } взяли { $count } карты
        [many] { $you_subject } взяли { $count } карт
       *[other] { $you_subject } взяли { $count } карты
    }
LogDrewCards =
    { $count ->
        [one] { $player } взял { $count } карту
        [few] { $player } взял { $count } карты
        [many] { $player } взял { $count } карт
       *[other] { $player } взял { $count } карты
    }
LogDiscardedYou = { $you_subject } сбросили { $card }
LogDiscarded = { $player } сбросил { $card }
LogMovedShuffled = { $object } замешан { $from } { $to }
LogOntoLibraryTopYou = наверх вашей библиотеки
LogOntoLibraryTop = наверх библиотеки игрока { $player }
LogOntoLibraryBottomYou = вниз вашей библиотеки
LogOntoLibraryBottom = вниз библиотеки игрока { $player }
LogIntoLibraryAtYou = на позицию { $position } сверху вашей библиотеки
LogIntoLibraryAt = на позицию { $position } сверху библиотеки игрока { $player }
LogFromOwnHand = из своей руки
LogFromOwnLibrary = из своей библиотеки
LogFromOwnGraveyard = со своего кладбища
LogYouSubject = вы
LogYouObject = вас
LogYouIndirect = вам
LogLostEmptyDrawYou = { $you_subject } попытались взять карту из пустой библиотеки
LogLostPoisonYou = { $you_subject } имели десять или больше жетонов отравления
LogLostCommanderDamageYou = { $you_subject } получили 21 или больше боевых повреждений от одного командира
LogLostConcededYou = { $you_subject } сдались
LogLostEffectYou = Эффект привёл к поражению { $you_object }
LogMoved = { $object } перемещён { $from } { $to }
LogFromLibraryYou = из вашей библиотеки
LogFromLibrary = из библиотеки игрока { $player }
LogFromHandYou = из вашей руки
LogFromHand = из руки игрока { $player }
LogFromGraveyardYou = с вашего кладбища
LogFromGraveyard = с кладбища игрока { $player }
LogFromBattlefield = с поля битвы
LogFromExile = из изгнания
LogFromCommand = из командной зоны
LogIntoLibraryYou = в вашу библиотеку
LogIntoLibrary = в библиотеку игрока { $player }
LogIntoHandYou = в вашу руку
LogIntoHand = в руку игрока { $player }
LogIntoGraveyardYou = на ваше кладбище
LogIntoGraveyard = на кладбище игрока { $player }
LogIntoBattlefield = на поле битвы
LogIntoExile = в изгнание
LogIntoCommand = в командную зону
LogCreatedYou = { $you_subject } создали { $token }
LogCreated = { $player } создал { $token }
LogCombatDamageYou = { $source } нанёс { $amount } боевых повреждений: { $you_indirect }
LogDamageYou = { $source } нанёс { $amount } повреждений: { $you_indirect }
LogCombatDamage = { $source } нанёс { $amount } боевых повреждений: { $recipient }
LogDamage = { $source } нанёс { $amount } повреждений: { $recipient }
LogDamageUnsourcedYou = { $you_subject } получили { $amount } повреждений
LogDamageUnsourced = { $recipient } получил { $amount } повреждений
LogLifePointsYou =
    { $count ->
        [one] { $you_subject } теперь имеете { $life } жизней (было { $before })
        [few] { $you_subject } теперь имеете { $life } жизней (было { $before })
        [many] { $you_subject } теперь имеете { $life } жизней (было { $before })
       *[other] { $you_subject } теперь имеете { $life } жизней (было { $before })
    }
LogLifePoints =
    { $count ->
        [one] У игрока { $player } стало { $life } жизней (было { $before })
        [few] У игрока { $player } стало { $life } жизней (было { $before })
        [many] У игрока { $player } стало { $life } жизней (было { $before })
       *[other] У игрока { $player } стало { $life } жизней (было { $before })
    }
LogPlayerCountersYou = { $you_subject } теперь имеете { $count } { $counter } (было { $before })
LogPlayerCounters = У игрока { $player } стало { $count } { $counter } (было { $before })
LogCountersGot = { $object } получил { $count } { $counter }
LogCounters = У { $object } стало { $count } { $counter } (было { $before })
LogCountersPlus =
    { $count ->
        [one] жетон +{ $power }/+{ $toughness }
        [few] жетона +{ $power }/+{ $toughness }
        [many] жетонов +{ $power }/+{ $toughness }
       *[other] жетона +{ $power }/+{ $toughness }
    }
LogCountersMinus =
    { $count ->
        [one] жетон -{ $power }/-{ $toughness }
        [few] жетона -{ $power }/-{ $toughness }
        [many] жетонов -{ $power }/-{ $toughness }
       *[other] жетона -{ $power }/-{ $toughness }
    }
LogCountersLoyalty =
    { $count ->
        [one] жетон верности
        [few] жетона верности
        [many] жетонов верности
       *[other] жетона верности
    }
LogCountersBore =
    { $count ->
        [one] жетон бурения
        [few] жетона бурения
        [many] жетонов бурения
       *[other] жетона бурения
    }
LogCountersShield =
    { $count ->
        [one] жетон щита
        [few] жетона щита
        [many] жетонов щита
       *[other] жетона щита
    }
LogCountersDefense =
    { $count ->
        [one] жетон защиты
        [few] жетона защиты
        [many] жетонов защиты
       *[other] жетона защиты
    }
LogCountersLore =
    { $count ->
        [one] жетон предания
        [few] жетона предания
        [many] жетонов предания
       *[other] жетона предания
    }
LogCountersTime =
    { $count ->
        [one] жетон времени
        [few] жетона времени
        [many] жетонов времени
       *[other] жетона времени
    }
LogCountersAge =
    { $count ->
        [one] жетон возраста
        [few] жетона возраста
        [many] жетонов возраста
       *[other] жетона возраста
    }
LogCountersCharge =
    { $count ->
        [one] жетон заряда
        [few] жетона заряда
        [many] жетонов заряда
       *[other] жетона заряда
    }
LogCountersPoison =
    { $count ->
        [one] жетон отравления
        [few] жетона отравления
        [many] жетонов отравления
       *[other] жетона отравления
    }
LogCountersEnergy =
    { $count ->
        [one] жетон энергии
        [few] жетона энергии
        [many] жетонов энергии
       *[other] жетона энергии
    }
LogCountersRad =
    { $count ->
        [one] жетон радиации
        [few] жетона радиации
        [many] жетонов радиации
       *[other] жетона радиации
    }
LogCountersFlying =
    { $count ->
        [one] жетон полёта
        [few] жетона полёта
        [many] жетонов полёта
       *[other] жетона полёта
    }
LogCountersShadow =
    { $count ->
        [one] жетон тени
        [few] жетона тени
        [many] жетонов тени
       *[other] жетона тени
    }
LogCountersIndestructible =
    { $count ->
        [one] жетон неразрушимости
        [few] жетона неразрушимости
        [many] жетонов неразрушимости
       *[other] жетона неразрушимости
    }
LogCountersFirstStrike =
    { $count ->
        [one] жетон первого удара
        [few] жетона первого удара
        [many] жетонов первого удара
       *[other] жетона первого удара
    }
LogCountersDoubleStrike =
    { $count ->
        [one] жетон двойного удара
        [few] жетона двойного удара
        [many] жетонов двойного удара
       *[other] жетона двойного удара
    }
LogCountersHaste =
    { $count ->
        [one] жетон ускорения
        [few] жетона ускорения
        [many] жетонов ускорения
       *[other] жетона ускорения
    }
LogCountersHexproof =
    { $count ->
        [one] жетон порчеустойчивости
        [few] жетона порчеустойчивости
        [many] жетонов порчеустойчивости
       *[other] жетона порчеустойчивости
    }
LogCountersMenace =
    { $count ->
        [one] жетон угрозы
        [few] жетона угрозы
        [many] жетонов угрозы
       *[other] жетона угрозы
    }
LogCountersReach =
    { $count ->
        [one] жетон захвата
        [few] жетона захвата
        [many] жетонов захвата
       *[other] жетона захвата
    }
LogCountersTrample =
    { $count ->
        [one] жетон пробивного удара
        [few] жетона пробивного удара
        [many] жетонов пробивного удара
       *[other] жетона пробивного удара
    }
LogCountersVigilance =
    { $count ->
        [one] жетон бдительности
        [few] жетона бдительности
        [many] жетонов бдительности
       *[other] жетона бдительности
    }
LogCountersHone =
    { $count ->
        [one] жетон заточки
        [few] жетона заточки
        [many] жетонов заточки
       *[other] жетона заточки
    }
LogCountersLifelink =
    { $count ->
        [one] жетон цепи жизни
        [few] жетона цепи жизни
        [many] жетонов цепи жизни
       *[other] жетона цепи жизни
    }
LogCountersDeathtouch =
    { $count ->
        [one] жетон смертельного касания
        [few] жетона смертельного касания
        [many] жетонов смертельного касания
       *[other] жетона смертельного касания
    }
LogCountersLevel =
    { $count ->
        [one] жетон уровня
        [few] жетона уровня
        [many] жетонов уровня
       *[other] жетона уровня
    }
