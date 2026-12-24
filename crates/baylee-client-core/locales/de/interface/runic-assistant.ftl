# Arguments: count
RunicRewardDrain =
    { $count ->
        [one] Jeder Gegner verliert { $count } Lebenspunkt
       *[other] Jeder Gegner verliert { $count } Lebenspunkte
    }
# Arguments: count
RunicRewardScry = Hellsicht { $count }
# Arguments: count
RunicRewardPlant =
    { $count ->
        [one] Erzeuge { $count } grünen 1/1 Pflanzen-Kreaturenspielstein
       *[other] Erzeuge { $count } grüne 1/1 Pflanzen-Kreaturenspielsteine
    }
RunicRewardDraw = Ziehe eine Karte
# Arguments: count
RunicRewardSoldier =
    { $count ->
        [one] Erzeuge { $count } weißen 1/1 Soldaten-Kreaturenspielstein
       *[other] Erzeuge { $count } weiße 1/1 Soldaten-Kreaturenspielsteine
    }
RunicRewardMana = Erzeuge ein Mana einer beliebigen Farbe
# Arguments: count
RunicRewardGuard = Kreaturen unter deiner Kontrolle erhalten +0/+{ $count } bis zum Ende des Zuges
# Arguments: count
RunicRewardPower = Kreaturen unter deiner Kontrolle erhalten +{ $count }/+0 bis zum Ende des Zuges
RunicRewardLoot = Ziehe eine Karte und wirf dann eine Karte ab
RunicAttackDrain = Immer wenn eine oder mehrere Kreaturen unter deiner Kontrolle angreifen, verliert jeder Gegner 1 Lebenspunkt.
RunicDiscardLife = Immer wenn du eine Karte abwirfst, erhältst du 1 Lebenspunkt dazu.
FilterChipHideInDeck = nicht im Deck
FilterChipHideInSide = nicht im Sideboard
FilterResetAll = Filter zurücksetzen
FilterSectionSort = Sortierung
FilterSectionQuery = Erweiterte Suchabfrage
PlatePlayerRank = Spieler
PlateDeckRank = Deck
PlateTopAward = Höchstes Abzeichen
PlateEstimated = Deck (Schätzung)
PrivateDeckChanged = Das Deck wurde inzwischen geändert. Lade die aktuelle Version vor dem Speichern.
PrivateDraftRecoveredCopy = Das Deck wurde auf einem anderen Gerät geändert. Deine ungespeicherten Änderungen wurden als eigene Kopie geöffnet.
AiKindHouse = Haus-KI
AiKindModel = Sprachmodell
AiKindNet = Baylee AI
AiKindOther = KI
AiBadgeSpoken = KI-Spieler: { $label } ({ $kind })
# An AI account's name in a sentence.
# Arguments: name
AiNamed = { $name } (KI)
AiPlaysFair = Er spielt aus seiner eigenen Sicht, wie du.
AiModelProvider = Sein Anbieter erhält die Züge der Partien, die er spielt.
AssistName = Assistent
AssistSearchHint = Beschreibe, was du suchst …
AssistTableHint = Beschreibe deinen Tisch …
AssistRefines = Verfeinert deinen aktuellen Filter.
AssistTierLow = Schnell
AssistTierMedium = Ausgewogen
AssistTierHigh = Gründlich
AssistVia = über { $provider } · { $left } von { $daily } heute
AssistPrivacy = Dein Text geht zur Verarbeitung an { $provider }, einen externen Anbieter.
AssistCreateFilter = Filter erstellen
AssistFillTable = Tisch ausfüllen
AssistCancel = Abbrechen
AssistProgress = { $secs } s von höchstens { $limit } s
AssistCount = { $count } / { $limit }
AssistFilterSet = Filter gesetzt.
AssistTableFilled = Tisch ausgefüllt. Prüfe die markierten Felder.
AssistUndo = Rückgängig
AssistMarked = Vom Assistenten gesetzt
AssistTimeout = Das hat zu lange gedauert. Versuch es kürzer oder mit „Schnell“.
AssistUnreadable = Die Antwort war nicht brauchbar. Formuliere es anders.
AssistUnavailable = Der Assistent ist gerade nicht verfügbar.
AssistNeedsCentral = Der Assistent braucht ein Konto bei Baylee Central. Melde dich an, um ihn zu nutzen.
AssistNotOffered = Baylee Central bietet den Assistenten gerade nicht an.
AssistRunning = Eine Anfrage läuft noch. Einen Moment.
AssistExhausted = Für heute aufgebraucht. Morgen geht es weiter.
AssistBusy = Gerade ist viel los. Versuch es gleich noch einmal.
AssistFailed = Das hat nicht geklappt. Versuch es noch einmal.
AssistDeckOffer = Die KI kann Karten und Drucke erkennen. Prüfe die Liste vor der Übernahme.
AssistReadDeck = Mit dem Assistenten lesen
AssistDeckTooLong = Der Assistent liest höchstens 60.000 Zeichen. Füge weniger ein.
AssistDeckRead = Vom Assistenten gelesen. Zeilen: { $count } · Karten: { $copies }. Er kann sich verlesen: Prüfe die Liste, bevor du sie übernimmst.
AssistDeckTook = Mit dem Assistenten importiert. Zeilen: { $count } · Karten: { $copies }
AssistNoDeck = Der Assistent hat in diesem Text keine Deckliste gefunden.
