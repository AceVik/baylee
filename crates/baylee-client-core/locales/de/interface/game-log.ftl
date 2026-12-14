LogReturned = { $player } ist zurückgekommen
LogLandPlayedYou = { $you_subject } hast { $land }{ $from } gespielt
LogLandPlayed = { $player } hat { $land }{ $from } gespielt
LogCastYou = { $you_subject } hast { $spell }{ $from } gewirkt
LogCast = { $player } hat { $spell }{ $from } gewirkt
LogAbilityYou = { $you_subject } hast eine Fähigkeit auf den Stapel gelegt: { $source }
LogAbility = { $player } hat eine Fähigkeit auf den Stapel gelegt: { $source }
LogActivatedYou = { $you_subject } hast { $source } aktiviert
LogActivated = { $player } hat { $source } aktiviert
LogTriggeredYou = { $source } hat für { $you_object } ausgelöst
LogTriggered = { $source } hat für { $player } ausgelöst
LogLifeNowPoints =
    { $count ->
        [one] jetzt { $life } Lebenspunkt (vorher { $before })
       *[other] jetzt { $life } Lebenspunkte (vorher { $before })
    }
LogCountered = { $spell } wurde neutralisiert
LogDidNotResolve = { $object } wurde nicht verrechnet
LogAbilityDidNotResolve = Eine Fähigkeit von { $object } wurde nicht verrechnet
LogDrewYou = { $you_subject } hast { $cards } gezogen
LogDrew = { $player } hat { $cards } gezogen
LogDrewCardsYou =
    { $count ->
        [one] { $you_subject } hast { $count } Karte gezogen
       *[other] { $you_subject } hast { $count } Karten gezogen
    }
LogDrewCards =
    { $count ->
        [one] { $player } hat { $count } Karte gezogen
       *[other] { $player } hat { $count } Karten gezogen
    }
LogDiscardedYou = { $you_subject } hast { $card } abgeworfen
LogDiscarded = { $player } hat { $card } abgeworfen
LogMovedShuffled = { $object } wurde { $from } { $to } gemischt
LogOntoLibraryTopYou = oben auf deine Bibliothek
LogOntoLibraryTop = oben auf die Bibliothek von { $player }
LogOntoLibraryBottomYou = unter deine Bibliothek
LogOntoLibraryBottom = unter die Bibliothek von { $player }
LogIntoLibraryAtYou = als { $position }. Karte von oben in deine Bibliothek
LogIntoLibraryAt = als { $position }. Karte von oben in die Bibliothek von { $player }
LogFromOwnHand = aus der eigenen Hand
LogFromOwnLibrary = aus der eigenen Bibliothek
LogFromOwnGraveyard = aus dem eigenen Friedhof
LogYouSubject = du
LogYouObject = dich
LogYouIndirect = dir
LogLostEmptyDrawYou = { $you_subject } wolltest aus einer leeren Bibliothek ziehen
LogLostPoisonYou = { $you_subject } hattest zehn oder mehr Giftmarken
LogLostCommanderDamageYou = { $you_subject } hast 21 oder mehr Kampfschaden von einem einzigen Commander erhalten
LogLostConcededYou = { $you_subject } hast aufgegeben
LogLostEffectYou = Ein Effekt ließ { $you_object } verlieren
LogMoved = { $object } ist { $from } { $to } gelangt
LogFromLibraryYou = aus deiner Bibliothek
LogFromLibrary = aus der Bibliothek von { $player }
LogFromHandYou = aus deiner Hand
LogFromHand = aus der Hand von { $player }
LogFromGraveyardYou = aus deinem Friedhof
LogFromGraveyard = aus dem Friedhof von { $player }
LogFromBattlefield = vom Spielfeld
LogFromExile = aus dem Exil
LogFromCommand = aus der Kommandozone
LogIntoLibraryYou = in deine Bibliothek
LogIntoLibrary = in die Bibliothek von { $player }
LogIntoHandYou = auf deine Hand
LogIntoHand = auf die Hand von { $player }
LogIntoGraveyardYou = auf deinen Friedhof
LogIntoGraveyard = auf den Friedhof von { $player }
LogIntoBattlefield = ins Spiel
LogIntoExile = ins Exil
LogIntoCommand = in die Kommandozone
LogCreatedYou = { $you_subject } hast { $token } erzeugt
LogCreated = { $player } hat { $token } erzeugt
LogCombatDamageYou = { $source } hat { $you_indirect } { $amount } Kampfschaden zugefügt
LogDamageYou = { $source } hat { $you_indirect } { $amount } Schaden zugefügt
LogCombatDamage = { $recipient } hat { $amount } Kampfschaden durch { $source } erlitten
LogDamage = { $recipient } hat { $amount } Schaden durch { $source } erlitten
LogDamageUnsourcedYou = { $you_subject } hast { $amount } Schaden erlitten
LogDamageUnsourced = { $recipient } hat { $amount } Schaden erlitten
LogLifePointsYou =
    { $count ->
        [one] { $you_subject } hattest danach { $life } Lebenspunkt (vorher { $before })
       *[other] { $you_subject } hattest danach { $life } Lebenspunkte (vorher { $before })
    }
LogLifePoints =
    { $count ->
        [one] { $player } hatte danach { $life } Lebenspunkt (vorher { $before })
       *[other] { $player } hatte danach { $life } Lebenspunkte (vorher { $before })
    }
LogPlayerCountersYou = { $you_subject } hattest danach { $count } { $counter } (vorher { $before })
LogPlayerCounters = { $player } hatte danach { $count } { $counter } (vorher { $before })
LogCountersGot = { $object } hat { $count } { $counter } bekommen
LogCounters = { $object } hatte danach { $count } { $counter } (vorher { $before })
LogCountersPlus =
    { $count ->
        [one] +{ $power }/+{ $toughness }-Marke
       *[other] +{ $power }/+{ $toughness }-Marken
    }
LogCountersMinus =
    { $count ->
        [one] -{ $power }/-{ $toughness }-Marke
       *[other] -{ $power }/-{ $toughness }-Marken
    }
LogCountersLoyalty =
    { $count ->
        [one] Loyalitätsmarke
       *[other] Loyalitätsmarken
    }
LogCountersBore =
    { $count ->
        [one] Bohrungsmarke
       *[other] Bohrungsmarken
    }
LogCountersShield =
    { $count ->
        [one] Schildmarke
       *[other] Schildmarken
    }
LogCountersDefense =
    { $count ->
        [one] Verteidigungsmarke
       *[other] Verteidigungsmarken
    }
LogCountersLore =
    { $count ->
        [one] Sagenmarke
       *[other] Sagenmarken
    }
LogCountersTime =
    { $count ->
        [one] Zeitmarke
       *[other] Zeitmarken
    }
LogCountersAge =
    { $count ->
        [one] Altersmarke
       *[other] Altersmarken
    }
LogCountersCharge =
    { $count ->
        [one] Ladungsmarke
       *[other] Ladungsmarken
    }
LogCountersPoison =
    { $count ->
        [one] Giftmarke
       *[other] Giftmarken
    }
LogCountersEnergy =
    { $count ->
        [one] Energiemarke
       *[other] Energiemarken
    }
LogCountersRad =
    { $count ->
        [one] Verstrahlungsmarke
       *[other] Verstrahlungsmarken
    }
LogCountersFlying =
    { $count ->
        [one] Fliegend-Marke
       *[other] Fliegend-Marken
    }
LogCountersShadow =
    { $count ->
        [one] Irrealität-Marke
       *[other] Irrealität-Marken
    }
LogCountersIndestructible =
    { $count ->
        [one] Unzerstörbar-Marke
       *[other] Unzerstörbar-Marken
    }
LogCountersFirstStrike =
    { $count ->
        [one] Erstschlag-Marke
       *[other] Erstschlag-Marken
    }
LogCountersDoubleStrike =
    { $count ->
        [one] Doppelschlag-Marke
       *[other] Doppelschlag-Marken
    }
LogCountersHaste =
    { $count ->
        [one] Eile-Marke
       *[other] Eile-Marken
    }
LogCountersHexproof =
    { $count ->
        [one] Fluchsicher-Marke
       *[other] Fluchsicher-Marken
    }
LogCountersMenace =
    { $count ->
        [one] Bedrohlich-Marke
       *[other] Bedrohlich-Marken
    }
LogCountersReach =
    { $count ->
        [one] Reichweite-Marke
       *[other] Reichweite-Marken
    }
LogCountersTrample =
    { $count ->
        [one] Trampelschaden-Marke
       *[other] Trampelschaden-Marken
    }
LogCountersVigilance =
    { $count ->
        [one] Wachsamkeit-Marke
       *[other] Wachsamkeit-Marken
    }
LogCountersHone =
    { $count ->
        [one] Feinschliffmarke
       *[other] Feinschliffmarken
    }
LogCountersLifelink =
    { $count ->
        [one] Lebensverknüpfung-Marke
       *[other] Lebensverknüpfung-Marken
    }
LogCountersDeathtouch =
    { $count ->
        [one] Todesberührung-Marke
       *[other] Todesberührung-Marken
    }
LogCountersLevel =
    { $count ->
        [one] Stufenmarke
       *[other] Stufenmarken
    }
