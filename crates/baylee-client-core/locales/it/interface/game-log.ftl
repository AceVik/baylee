LogReturned = { $player } è tornato
LogLandPlayedYou = { $you_subject } hai giocato { $land }{ $from }
LogLandPlayed = { $player } ha giocato { $land }{ $from }
LogCastYou = { $you_subject } hai lanciato { $spell }{ $from }
LogCast = { $player } ha lanciato { $spell }{ $from }
LogAbilityYou = { $you_subject } hai messo un’abilità di { $source } in pila
LogAbility = { $player } ha messo un’abilità di { $source } in pila
LogActivatedYou = { $you_subject } hai attivato { $source }
LogActivated = { $player } ha attivato { $source }
LogTriggeredYou = { $source } si è innescato per { $you_object }
LogTriggered = { $source } si è innescato per { $player }
LogLifeNowPoints =
    { $count ->
        [one] ora a { $life } punti vita (da { $before })
       *[other] ora a { $life } punti vita (da { $before })
    }
LogCountered = { $spell } è stata neutralizzata
LogDidNotResolve = { $object } non si è risolto
LogAbilityDidNotResolve = Un’abilità di { $object } non si è risolta
LogDrewYou = { $you_subject } hai pescato { $cards }
LogDrew = { $player } ha pescato { $cards }
LogDrewCardsYou =
    { $count ->
        [one] { $you_subject } hai pescato { $count } carta
       *[other] { $you_subject } hai pescato { $count } carte
    }
LogDrewCards =
    { $count ->
        [one] { $player } ha pescato { $count } carta
       *[other] { $player } ha pescato { $count } carte
    }
LogDiscardedYou = { $you_subject } hai scartato { $card }
LogDiscarded = { $player } ha scartato { $card }
LogMovedShuffled = { $object } è stato rimescolato { $from } { $to }
LogOntoLibraryTopYou = in cima al tuo grimorio
LogOntoLibraryTop = in cima al grimorio di { $player }
LogOntoLibraryBottomYou = in fondo al tuo grimorio
LogOntoLibraryBottom = in fondo al grimorio di { $player }
LogIntoLibraryAtYou = posizione { $position } dalla cima del tuo grimorio
LogIntoLibraryAt = posizione { $position } dalla cima del grimorio di { $player }
LogFromOwnHand = dalla sua mano
LogFromOwnLibrary = dal suo grimorio
LogFromOwnGraveyard = dal suo cimitero
LogYouSubject = tu
LogYouObject = te
LogYouIndirect = te
LogLostEmptyDrawYou = { $you_subject } hai tentato di pescare da un grimorio vuoto
LogLostPoisonYou = { $you_subject } avevi dieci o più segnalini veleno
LogLostCommanderDamageYou = { $you_subject } hai subito 21 o più danni da combattimento da un comandante
LogLostConcededYou = { $you_subject } hai concesso
LogLostEffectYou = Un effetto ha fatto perdere { $you_object }
LogMoved = { $object } si è spostato { $from } { $to }
LogFromLibraryYou = dal tuo grimorio
LogFromLibrary = dal grimorio di { $player }
LogFromHandYou = dalla tua mano
LogFromHand = dalla mano di { $player }
LogFromGraveyardYou = dal tuo cimitero
LogFromGraveyard = dal cimitero di { $player }
LogFromBattlefield = dal campo di battaglia
LogFromExile = dall’esilio
LogFromCommand = dalla zona di comando
LogIntoLibraryYou = nel tuo grimorio
LogIntoLibrary = nel grimorio di { $player }
LogIntoHandYou = nella tua mano
LogIntoHand = nella mano di { $player }
LogIntoGraveyardYou = nel tuo cimitero
LogIntoGraveyard = nel cimitero di { $player }
LogIntoBattlefield = sul campo di battaglia
LogIntoExile = in esilio
LogIntoCommand = nella zona di comando
LogCreatedYou = { $you_subject } hai creato { $token }
LogCreated = { $player } ha creato { $token }
LogCombatDamageYou = { $source } ha inflitto { $amount } danni da combattimento a { $you_indirect }
LogDamageYou = { $source } ha inflitto { $amount } danni a { $you_indirect }
LogCombatDamage = { $source } ha inflitto { $amount } danni da combattimento a { $recipient }
LogDamage = { $source } ha inflitto { $amount } danni a { $recipient }
LogDamageUnsourcedYou = { $you_subject } hai subito { $amount } danni
LogDamageUnsourced = { $recipient } ha subito { $amount } danni
LogLifePointsYou =
    { $count ->
        [one] { $you_subject } sei passato a { $life } punti vita (da { $before })
       *[other] { $you_subject } sei passato a { $life } punti vita (da { $before })
    }
LogLifePoints =
    { $count ->
        [one] { $player } è passato a { $life } punti vita (da { $before })
       *[other] { $player } è passato a { $life } punti vita (da { $before })
    }
LogPlayerCountersYou = { $you_subject } sei passato a { $count } { $counter } (da { $before })
LogPlayerCounters = { $player } è passato a { $count } { $counter } (da { $before })
LogCountersGot = { $object } ha ricevuto { $count } { $counter }
LogCounters = { $object } è passato a { $count } { $counter } (da { $before })
LogCountersPlus =
    { $count ->
        [one] segnalino +{ $power }/+{ $toughness }
       *[other] segnalini +{ $power }/+{ $toughness }
    }
LogCountersMinus =
    { $count ->
        [one] segnalino -{ $power }/-{ $toughness }
       *[other] segnalini -{ $power }/-{ $toughness }
    }
LogCountersLoyalty =
    { $count ->
        [one] segnalino fedeltà
       *[other] segnalini fedeltà
    }
LogCountersBore =
    { $count ->
        [one] segnalino trivella
       *[other] segnalini trivella
    }
LogCountersShield =
    { $count ->
        [one] segnalino scudo
       *[other] segnalini scudo
    }
LogCountersDefense =
    { $count ->
        [one] segnalino difesa
       *[other] segnalini difesa
    }
LogCountersLore =
    { $count ->
        [one] segnalino sapere
       *[other] segnalini sapere
    }
LogCountersTime =
    { $count ->
        [one] segnalino tempo
       *[other] segnalini tempo
    }
LogCountersAge =
    { $count ->
        [one] segnalino età
       *[other] segnalini età
    }
LogCountersCharge =
    { $count ->
        [one] segnalino carica
       *[other] segnalini carica
    }
LogCountersPoison =
    { $count ->
        [one] segnalino veleno
       *[other] segnalini veleno
    }
LogCountersEnergy =
    { $count ->
        [one] segnalino energia
       *[other] segnalini energia
    }
LogCountersRad =
    { $count ->
        [one] segnalino radiazione
       *[other] segnalini radiazione
    }
LogCountersFlying =
    { $count ->
        [one] segnalino volare
       *[other] segnalini volare
    }
LogCountersShadow =
    { $count ->
        [one] segnalino ombra
       *[other] segnalini ombra
    }
LogCountersIndestructible =
    { $count ->
        [one] segnalino indistruttibile
       *[other] segnalini indistruttibile
    }
LogCountersFirstStrike =
    { $count ->
        [one] segnalino attacco improvviso
       *[other] segnalini attacco improvviso
    }
LogCountersDoubleStrike =
    { $count ->
        [one] segnalino doppio attacco
       *[other] segnalini doppio attacco
    }
LogCountersHaste =
    { $count ->
        [one] segnalino rapidità
       *[other] segnalini rapidità
    }
LogCountersHexproof =
    { $count ->
        [one] segnalino anti-malocchio
       *[other] segnalini anti-malocchio
    }
LogCountersMenace =
    { $count ->
        [one] segnalino minacciare
       *[other] segnalini minacciare
    }
LogCountersReach =
    { $count ->
        [one] segnalino raggiungere
       *[other] segnalini raggiungere
    }
LogCountersTrample =
    { $count ->
        [one] segnalino travolgere
       *[other] segnalini travolgere
    }
LogCountersVigilance =
    { $count ->
        [one] segnalino cautela
       *[other] segnalini cautela
    }
LogCountersHone =
    { $count ->
        [one] segnalino affinamento
       *[other] segnalini affinamento
    }
LogCountersLifelink =
    { $count ->
        [one] segnalino legame vitale
       *[other] segnalini legame vitale
    }
LogCountersDeathtouch =
    { $count ->
        [one] segnalino tocco letale
       *[other] segnalini tocco letale
    }
LogCountersLevel =
    { $count ->
        [one] segnalino livello
       *[other] segnalini livello
    }
