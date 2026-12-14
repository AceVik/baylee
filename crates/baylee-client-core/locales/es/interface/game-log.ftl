LogReturned = { $player } volvió
LogLandPlayedYou = { $you_subject } jugaste { $land }{ $from }
LogLandPlayed = { $player } jugó { $land }{ $from }
LogCastYou = { $you_subject } lanzaste { $spell }{ $from }
LogCast = { $player } lanzó { $spell }{ $from }
LogAbilityYou = { $you_subject } pusiste una habilidad de { $source } en la pila
LogAbility = { $player } puso una habilidad de { $source } en la pila
LogActivatedYou = { $you_subject } activaste { $source }
LogActivated = { $player } activó { $source }
LogTriggeredYou = { $source } se disparó para { $you_object }
LogTriggered = { $source } se disparó para { $player }
LogLifeNowPoints =
    { $count ->
        [one] ahora con { $life } vidas (antes { $before })
       *[other] ahora con { $life } vidas (antes { $before })
    }
LogCountered = { $spell } fue contrarrestado
LogDidNotResolve = { $object } no se resolvió
LogAbilityDidNotResolve = Una habilidad de { $object } no se resolvió
LogDrewYou = { $you_subject } robaste { $cards }
LogDrew = { $player } robó { $cards }
LogDrewCardsYou =
    { $count ->
        [one] { $you_subject } robaste { $count } carta
       *[other] { $you_subject } robaste { $count } cartas
    }
LogDrewCards =
    { $count ->
        [one] { $player } robó { $count } carta
       *[other] { $player } robó { $count } cartas
    }
LogDiscardedYou = { $you_subject } descartaste { $card }
LogDiscarded = { $player } descartó { $card }
LogMovedShuffled = { $object } se barajó { $from } { $to }
LogOntoLibraryTopYou = encima de tu biblioteca
LogOntoLibraryTop = encima de la biblioteca de { $player }
LogOntoLibraryBottomYou = debajo de tu biblioteca
LogOntoLibraryBottom = debajo de la biblioteca de { $player }
LogIntoLibraryAtYou = a { $position } desde arriba de tu biblioteca
LogIntoLibraryAt = a { $position } desde arriba de la biblioteca de { $player }
LogFromOwnHand = desde su mano
LogFromOwnLibrary = desde su biblioteca
LogFromOwnGraveyard = desde su cementerio
LogYouSubject = tú
LogYouObject = ti
LogYouIndirect = ti
LogLostEmptyDrawYou = { $you_subject } intentaste robar de una biblioteca vacía
LogLostPoisonYou = { $you_subject } tenías diez o más contadores de veneno
LogLostCommanderDamageYou = { $you_subject } recibiste 21 o más puntos de daño de combate de un comandante
LogLostConcededYou = { $you_subject } concediste
LogLostEffectYou = Un efecto hizo perder a { $you_object }
LogMoved = { $object } se movió { $from } { $to }
LogFromLibraryYou = desde tu biblioteca
LogFromLibrary = desde la biblioteca de { $player }
LogFromHandYou = desde tu mano
LogFromHand = desde la mano de { $player }
LogFromGraveyardYou = desde tu cementerio
LogFromGraveyard = desde el cementerio de { $player }
LogFromBattlefield = desde el campo de batalla
LogFromExile = desde el exilio
LogFromCommand = desde la zona de mando
LogIntoLibraryYou = a tu biblioteca
LogIntoLibrary = a la biblioteca de { $player }
LogIntoHandYou = a tu mano
LogIntoHand = a la mano de { $player }
LogIntoGraveyardYou = a tu cementerio
LogIntoGraveyard = al cementerio de { $player }
LogIntoBattlefield = al campo de batalla
LogIntoExile = al exilio
LogIntoCommand = a la zona de mando
LogCreatedYou = { $you_subject } creaste { $token }
LogCreated = { $player } creó { $token }
LogCombatDamageYou = { $source } hizo { $amount } de daño de combate a { $you_indirect }
LogDamageYou = { $source } hizo { $amount } de daño a { $you_indirect }
LogCombatDamage = { $source } hizo { $amount } de daño de combate a { $recipient }
LogDamage = { $source } hizo { $amount } de daño a { $recipient }
LogDamageUnsourcedYou = { $you_subject } recibiste { $amount } de daño
LogDamageUnsourced = { $recipient } recibió { $amount } de daño
LogLifePointsYou =
    { $count ->
        [one] { $you_subject } pasaste a { $life } vidas (antes { $before })
       *[other] { $you_subject } pasaste a { $life } vidas (antes { $before })
    }
LogLifePoints =
    { $count ->
        [one] { $player } pasó a { $life } vidas (antes { $before })
       *[other] { $player } pasó a { $life } vidas (antes { $before })
    }
LogPlayerCountersYou = { $you_subject } pasaste a { $count } { $counter } (antes { $before })
LogPlayerCounters = { $player } pasó a { $count } { $counter } (antes { $before })
LogCountersGot = { $object } recibió { $count } { $counter }
LogCounters = { $object } pasó a { $count } { $counter } (antes { $before })
LogCountersPlus =
    { $count ->
        [one] contador +{ $power }/+{ $toughness }
       *[other] contadores +{ $power }/+{ $toughness }
    }
LogCountersMinus =
    { $count ->
        [one] contador -{ $power }/-{ $toughness }
       *[other] contadores -{ $power }/-{ $toughness }
    }
LogCountersLoyalty =
    { $count ->
        [one] contador de lealtad
       *[other] contadores de lealtad
    }
LogCountersBore =
    { $count ->
        [one] contador de perforación
       *[other] contadores de perforación
    }
LogCountersShield =
    { $count ->
        [one] contador de escudo
       *[other] contadores de escudo
    }
LogCountersDefense =
    { $count ->
        [one] contador de defensa
       *[other] contadores de defensa
    }
LogCountersLore =
    { $count ->
        [one] contador de saber
       *[other] contadores de saber
    }
LogCountersTime =
    { $count ->
        [one] contador de tiempo
       *[other] contadores de tiempo
    }
LogCountersAge =
    { $count ->
        [one] contador de edad
       *[other] contadores de edad
    }
LogCountersCharge =
    { $count ->
        [one] contador de carga
       *[other] contadores de carga
    }
LogCountersPoison =
    { $count ->
        [one] contador de veneno
       *[other] contadores de veneno
    }
LogCountersEnergy =
    { $count ->
        [one] contador de energía
       *[other] contadores de energía
    }
LogCountersRad =
    { $count ->
        [one] contador de radiación
       *[other] contadores de radiación
    }
LogCountersFlying =
    { $count ->
        [one] contador de volar
       *[other] contadores de volar
    }
LogCountersShadow =
    { $count ->
        [one] contador de sombra
       *[other] contadores de sombra
    }
LogCountersIndestructible =
    { $count ->
        [one] contador de indestructible
       *[other] contadores de indestructible
    }
LogCountersFirstStrike =
    { $count ->
        [one] contador de dañar primero
       *[other] contadores de dañar primero
    }
LogCountersDoubleStrike =
    { $count ->
        [one] contador de dañar dos veces
       *[other] contadores de dañar dos veces
    }
LogCountersHaste =
    { $count ->
        [one] contador de prisa
       *[other] contadores de prisa
    }
LogCountersHexproof =
    { $count ->
        [one] contador de antimaleficio
       *[other] contadores de antimaleficio
    }
LogCountersMenace =
    { $count ->
        [one] contador de amenaza
       *[other] contadores de amenaza
    }
LogCountersReach =
    { $count ->
        [one] contador de alcance
       *[other] contadores de alcance
    }
LogCountersTrample =
    { $count ->
        [one] contador de arrollar
       *[other] contadores de arrollar
    }
LogCountersVigilance =
    { $count ->
        [one] contador de vigilancia
       *[other] contadores de vigilancia
    }
LogCountersHone =
    { $count ->
        [one] contador de afilar
       *[other] contadores de afilar
    }
LogCountersLifelink =
    { $count ->
        [one] contador de vínculo vital
       *[other] contadores de vínculo vital
    }
LogCountersDeathtouch =
    { $count ->
        [one] contador de toque mortal
       *[other] contadores de toque mortal
    }
LogCountersLevel =
    { $count ->
        [one] contador de nivel
       *[other] contadores de nivel
    }
