NounCardsToHand =
    { $count ->
        [one] Karte, die auf deine Hand kommt
       *[other] Karten, die auf deine Hand kommen
    }
NounCardsToHandOf =
    { $count ->
        [one] Karte, die auf die Hand von { $player } kommt
       *[other] Karten, die auf die Hand von { $player } kommen
    }
NounCardsToBottom =
    { $count ->
        [one] Karte, die unter deine Bibliothek kommt
       *[other] Karten, die unter deine Bibliothek kommen
    }
NounCardsFromLibraryOf =
    { $count ->
        [one] Karte aus der Bibliothek von { $player }
       *[other] Karten aus der Bibliothek von { $player }
    }
NounCardsFromLibraryOrGraveyardOf =
    { $count ->
        [one] Karte aus der Bibliothek oder dem Friedhof von { $player }
       *[other] Karten aus der Bibliothek oder dem Friedhof von { $player }
    }
NounCardsToTopOf =
    { $count ->
        [one] Karte, die oben auf die Bibliothek von { $player } kommt
       *[other] Karten, die oben auf die Bibliothek von { $player } kommen
    }
NounCardsToBottomOf =
    { $count ->
        [one] Karte, die unter die Bibliothek von { $player } kommt
       *[other] Karten, die unter die Bibliothek von { $player } kommen
    }
NounCardsToPlay =
    { $count ->
        [one] Karte, die du in diesem Zug spielen darfst
       *[other] Karten, die du in diesem Zug spielen darfst
    }
NounCardsToBattlefield =
    { $count ->
        [one] Karte, die ins Spiel kommt
       *[other] Karten, die ins Spiel kommen
    }
NounCardsToGraveyard =
    { $count ->
        [one] Karte, die auf den Friedhof ihres Besitzers kommt
       *[other] Karten, die auf den Friedhof ihres Besitzers kommen
    }
NounCardsForFirstPile =
    { $count ->
        [one] Karte für den ersten Haufen (der Rest ist der zweite)
       *[other] Karten für den ersten Haufen (der Rest ist der zweite)
    }
NounCardsFromGraveyard =
    { $count ->
        [one] Karte aus deinem Friedhof, oder keine, um deine Bibliothek zu durchsuchen
       *[other] Karten aus deinem Friedhof, oder keine, um deine Bibliothek zu durchsuchen
    }
NounCardsOutside =
    { $count ->
        [one] Karte von außerhalb der Partie
       *[other] Karten von außerhalb der Partie
    }
NounPermanentsToSacrifice =
    { $count ->
        [one] Permanent, das geopfert wird
       *[other] Permanents, die geopfert werden
    }
NounLandsToRemoveCounters =
    { $count ->
        [one] Land, von dem die Marken entfernt werden
       *[other] Länder, von denen die Marken entfernt werden
    }
NounLandsToKeep =
    { $count ->
        [one] Land, das du behältst
       *[other] Länder, die du behältst
    }
NounCreaturesToKeep =
    { $count ->
        [one] Kreatur, die du behältst
       *[other] Kreaturen, die du behältst
    }
NounPermanentsToKeep =
    { $count ->
        [one] Permanent, das du behältst
       *[other] Permanents, die du behältst
    }
NounCardsToKeep =
    { $count ->
        [one] Handkarte, die du behältst
       *[other] Handkarten, die du behältst
    }
NounCardsToDiscard =
    { $count ->
        [one] Karte, die abgeworfen wird
       *[other] Karten, die abgeworfen werden
    }
NounPermanentsToTap =
    { $count ->
        [one] ungetapptes Permanent, das getappt wird
       *[other] ungetappte Permanents, die getappt werden
    }
NounPermanentsToReturn =
    { $count ->
        [one] Permanent, das auf die Hand seines Besitzers zurückgebracht wird
       *[other] Permanents, die auf die Hand ihrer Besitzer zurückgebracht werden
    }
NounCardsToExile =
    { $count ->
        [one] Karte aus deinem Friedhof, die ins Exil geschickt wird
       *[other] Karten aus deinem Friedhof, die ins Exil geschickt werden
    }
NounPermanentsToRemoveCounter =
    { $count ->
        [one] Permanent, von dem eine Marke entfernt wird
       *[other] Permanents, von denen Marken entfernt werden
    }
NounPermanentsToLeaveTapped =
    { $count ->
        [one] Permanent, das getappt bleibt
       *[other] Permanents, die getappt bleiben
    }
NounNewHostsFor =
    { $count ->
        [one] Objekt, das { $aura } verzaubert
       *[other] Objekte, die { $aura } verzaubert
    }
NounTheAura = die Aura
NounPermanentsToCopy =
    { $count ->
        [one] Permanent, das kopiert wird
       *[other] Permanents, die kopiert werden
    }
NounPermanentsToUntap =
    { $count ->
        [one] Permanent, das enttappt wird
       *[other] Permanents, die enttappt werden
    }
NounDiscardsToReveal =
    { $count ->
        [one] abgeworfene Karte, die du mit Nephalia Academy offen vorzeigst (andere bleiben verdeckt)
       *[other] abgeworfene Karten, die du mit Nephalia Academy offen vorzeigst (andere bleiben verdeckt)
    }
NounCardsToReveal =
    { $count ->
        [one] Karte, die offen vorgezeigt wird
       *[other] Karten, die offen vorgezeigt werden
    }
NounCardsToAmplify =
    { $count ->
        [one] Karte zum Vorzeigen für Verstärken
       *[other] Karten zum Vorzeigen für Verstärken
    }
NounCreaturesToDevour =
    { $count ->
        [one] Kreatur zum Verschlingen
       *[other] Kreaturen zum Verschlingen
    }
NounCardsToManifest =
    { $count ->
        [one] Karte zum Manifestieren
       *[other] Karten zum Manifestieren
    }
NounCreaturesForRingBearer =
    { $count ->
        [one] Kreatur als Ringträger
       *[other] Kreaturen als Ringträger
    }
NounCardsToSplice =
    { $count ->
        [one] Karte zum Spleißen
       *[other] Karten zum Spleißen
    }
NounCreatureForCipher =
    { $count ->
        [one] Kreatur für die Chiffre
       *[other] Kreaturen für die Chiffre
    }
NounPermanentToChampion =
    { $count ->
        [one] Permanent zum Verfechten
       *[other] Permanents zum Verfechten
    }
NounAttackersToBand =
    { $count ->
        [one] Angreifer, der sich dem Bündnis anschließt
       *[other] Angreifer, die sich dem Bündnis anschließen
    }
NounCreaturesForPile =
    { $count ->
        [one] Kreatur für diesen Haufen
       *[other] Kreaturen für diesen Haufen
    }
NounCreaturesForPileOf =
    { $count ->
        [one] Kreatur für Haufen { $pile } von { $total } (jeder Haufen blockt einen zufälligen Angreifer)
       *[other] Kreaturen für Haufen { $pile } von { $total } (jeder Haufen blockt einen zufälligen Angreifer)
    }
NounCreaturesForLeft =
    { $count ->
        [one] Kreatur für den „linken“ Haufen (der Rest geht nach rechts)
       *[other] Kreaturen für den „linken“ Haufen (der Rest geht nach rechts)
    }
ChooseRiverLabel = Wähle „links“ (zuerst) oder „rechts“: nur dieser Haufen und Flieger dürfen ihn blocken
ChooseRiverLabelFor = { $attacker }: wähle „links“ oder „rechts“; nur dieser Haufen und Flieger dürfen ihn blocken
NounAttackersToBlock =
    { $count ->
        [one] Angreifer, der geblockt wird
       *[other] Angreifer, die geblockt werden
    }
NounAttackersForBlocker =
    { $count ->
        [one] Angreifer, den { $blocker } blockt
       *[other] Angreifer, die { $blocker } blockt
    }
NounAttackersToBandWith =
    { $count ->
        [one] Angreifer, der mit { $leader } ein Bündnis bildet
       *[other] Angreifer, die mit { $leader } ein Bündnis bilden
    }
ChooseUpTo = Wähle bis zu { $count } { $noun }
ChooseNewTarget = Wähle ein neues Ziel
ChooseNewTargetOrKeep = Neues Ziel wählen oder ohne Auswahl dieses Ziel behalten
TargetBeforeZoneChange = vor dem Zonenwechsel
TargetReturnedHint = Soll die zurückgekehrte Karte das Ziel sein, wähle sie unten erneut.
ChooseExactlyOrNoTaps =
    { $count ->
        [one] Wähle genau { $count } Permanent zum Tappen oder keines
       *[other] Wähle genau { $count } Permanents zum Tappen oder keine
    }
ChooseExactly = Wähle { $count } { $noun }
ChooseBetween = Wähle { $min }–{ $max } { $noun }
ChooseCreatureType = Wähle einen Kreaturentyp
ChooseBasicLandType = Wähle einen Standardlandtyp
ChooseLandType = Wähle einen Landtyp
ChooseCardType = Wähle einen Kartentyp
ChooseCardName = Wähle einen Kartennamen
ChooseColour = Wähle eine Farbe
ChooseColours = Wähle eine oder mehrere Farben
ChooseCounters = Wie viele { $counter }? ({ $min }–{ $max })
ChooseCountersNamed = Wie viele { $counter } auf { $target }? ({ $min }–{ $max })
ChooseReadAheadChapter = Vorauslesen: Startkapitel wählen ({ $min }–{ $max })
ChooseReadAheadChapterNamed = Vorauslesen für { $target }: Startkapitel wählen ({ $min }–{ $max })
ChooseNumberIn = Wähle eine Zahl ({ $min }–{ $max })
ChooseNumberFrom = Wähle eine Zahl ({ $min } oder mehr)
CounterShare = { $counter } auf Ziel { $position } von { $total }, noch { $remaining } zu verteilen ({ $min }–{ $max })
CounterShareNamed = { $counter } auf { $target } ({ $position } von { $total }), noch { $remaining } zu verteilen ({ $min }–{ $max })
CombatDamageShare = Kampfschaden an Kreatur { $position } von { $total }, noch { $remaining } zu verteilen ({ $min }–{ $max })
CombatDamageShareNamed = Kampfschaden von { $source } an { $recipient } ({ $position } von { $total }), noch { $remaining } zu verteilen ({ $min }–{ $max })
CombatDamageTrample = – { $lethal } ist hier tödlich. Sobald jeder Blocker tödlichen Schaden hat, geht der Rest als Trampelschaden an das Angriffsziel.
StackBoughtBack = Rückkauf bezahlt: kehrt beim Verrechnen auf die Hand zurück
StackKicked =
    { $count ->
        [one] Mit Bonus
       *[other] { $count }-mal mit Bonus
    }
ChoosePlayer = Wähle einen Spieler
ChooseHowToCast = Wähle, wie gewirkt wird
ChooseMode = Wähle einen Modus
ChooseModes = Modi ankreuzen, dann wirken
ChooseCardAction = Wähle eine Aktion für diese Karte
CastNormally = Wirken
ChoosePileForHand = Wähle einen Haufen für deine Hand; der andere kommt auf deinen Friedhof
CastModeNumber = Modus { $number }
CastBackFace = Rückseite
CastLandFace = Als Land spielen
CastMiracle = Mirakulum
CastMadness = Wahnsinn
CastFlashback = Rückblende
CastForetell = Vorhersage
CastPlot = Aushecken
CastImpending = Drohendes Unheil
CastAwaken = Erwachen
CastBeamMeUp = Beam mich hoch
CastMayhem = Chaos
CastDash = Sturmangriff
CastBlitz = Blitzangriff
CastWarp = Warp
CastSneak = Anschleichen
CastEmerge = Auftauchen
CastFused = Fusion
CastMutate = Mutation
CastBestow = Göttergabe

ChosenManaValueOfMost = (Gesamtmanabetrag: { $chosen } von höchstens { $most })
ChosenPowerOfMost = (Gesamtstärke: { $chosen } von höchstens { $most })
ChosenToughnessOfMost = (Gesamtwiderstandskraft: { $chosen } von höchstens { $most })
