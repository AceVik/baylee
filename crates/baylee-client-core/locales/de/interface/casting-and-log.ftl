CastJumpStart = Starthilfe
CastRetrace = Nachverfolgen
ChooseFirstCostBranchAsk = Die erste Kostenoption zahlen? („Nein“ zahlt stattdessen die zweite Option.)
CastEscape = Befreiung
# Cast the visible library top, paying its mana value in life instead of mana.
# Arguments: life
CastLibraryTopLife = Oberste Bibliothekskarte: Zahle { $life } Leben anstelle der Manakosten
CastPermission = Diese Erlaubnis zum Wirken nutzen
CastPermissionUnlimited = Eine unbeschränkte Erlaubnis zum Wirken nutzen
LogClassLevel = { $object } hat Klassenstufe { $level } erreicht
PayLifeOrTapped =
    { $amount ->
        [one] { $amount } Lebenspunkt zahlen? Sonst kommt es getappt ins Spiel
       *[other] { $amount } Lebenspunkte zahlen? Sonst kommt es getappt ins Spiel
    }
PayAdditionalCost = Die zusätzlichen Kosten zahlen?
PayLife =
    { $amount ->
        [one] { $amount } Lebenspunkt zahlen?
       *[other] { $amount } Lebenspunkte zahlen?
    }
PayLifeFor =
    { $amount ->
        [one] { $amount } Lebenspunkt für { $permanent } zahlen?
       *[other] { $amount } Lebenspunkte für { $permanent } zahlen?
    }
PayLifeForTheirs =
    { $amount ->
        [one] { $amount } Lebenspunkt für { $permanent } von { $player } zahlen?
       *[other] { $amount } Lebenspunkte für { $permanent } von { $player } zahlen?
    }
PayTax = {"{"}{ $mana }{"}"} zahlen?
PayMana = { $cost } zahlen?
PayManaAndLife =
    { $life ->
        [one] { $cost } und { $life } Lebenspunkt zahlen?
       *[other] { $cost } und { $life } Lebenspunkte zahlen?
    }
PayPact = Pakt: { $cost } zahlen. Jetzt Mana erzeugen? Wenn du ablehnst oder ohne genug Mana abschließt, verlierst du das Spiel.
CastForMiracle = Für die Mirakulum-Kosten wirken?
CastForMadness = Für die Wahnsinn-Kosten wirken oder auf deinen Friedhof legen?
CastWithoutPaying = Wirken, ohne seine Manakosten zu bezahlen?
CastPaying = Jetzt wirken und seine Manakosten bezahlen? Du erzeugst zuerst das Mana.
CastDiscovered = Du hast diese Karte entdeckt. Wirken, ohne ihre Manakosten zu bezahlen? („Nein“ nimmt sie auf deine Hand.)
Attack = Angreifen
Block = Blocken
TargetingFor = Ziele für { $source }
TargetingSecond = Zweites Ziel des Effekts
TargetingTotal = Wähle ein Ziel nach dem anderen. Angeboten wird nur, was noch in die Summe passt; ohne weiteres Ziel ist die Wahl fertig.
TargetingExactly =
    Ausgewählt: { $selected }/{ $min } • { $count } { $count ->
        [one] mögliches Ziel
       *[other] mögliche Ziele
    }
TargetingChoices =
    Wähle { $min }–{ $max } • { $count } { $count ->
        [one] gültiges Ziel
       *[other] gültige Ziele
    } • { $selected } ausgewählt
TargetingBatch = Für alle { $count } bestätigen
TargetingBatchHint = { $count } gleiche Auslöser warten. Einzeln bestätigen oder diese Auswahl für alle { $count } übernehmen.
TargetingSelected = Ausgewählt: { $targets }
TargetingAllSeats = Alle Spieler
TargetingShowFrom = Ziele zeigen von
TargetingTargets = Ziele
TargetAttacking = greift an
TargetBlocking = blockt
TargetTapped = getappt
TargetingPage = Ziele { $first }–{ $last } von { $total }. Auswahl auch direkt am Tisch möglich.
CastKicked = Mit Bonuskosten
CastOptionalCost = Mit Zusatzkosten
CastOptionalFlash = Mit Aufblitzen
CastDisguise = Verkleidung – 2/2, Abwehr {"{"}2{"}"}
CastMorph = Morph – 2/2 verdeckt
TurnFaceUp = Aufdecken
CastPrototype = Prototyp
StackRun = Stapel abarbeiten
StackRunTo = Bis zur Markierung abarbeiten
StackStopHint = Stopp vor der markierten Fähigkeit. Erneut klicken zum Aufheben.
StackSelectHint = Eintrag markieren, um davor anzuhalten.
StackAbilityPolicy = Für diese Kartenfähigkeit
StackAlwaysPass = Immer passen
StackAsk = Immer fragen
StackAlwaysYes = Immer Ja
StackAlwaysNo = Immer Nein
StackResetRules = Fähigkeitsautomatik zurücksetzen
StackNoPolicy = Dieser Eintrag hat keine wiederverwendbare Kartenfähigkeit.
StackPolicyHint = Ziele und Zahlungen entscheidest du weiterhin selbst.
StackRuleName = { $card } · Fähigkeit { $number }
StackTitle = Stapel
StackSpell = Zauberspruch
StackAbilityBare = Fähigkeit
StackAbility = Fähigkeit · { $source }
StackMore = +{ $count } weitere
CastModeWithdrawn = Die Engine bietet diese Art, sie zu wirken, nicht mehr an
ManaPool = Manavorrat
PayEnergy =
    { $count ->
        [one] { $count } Energiemarke zahlen?
       *[other] { $count } Energiemarken zahlen?
    }
NounProliferatePermanents =
    { $count ->
        [one] Permanent, das eine weitere Marke jeder Sorte erhält
       *[other] Permanents, die eine weitere Marke jeder Sorte erhalten
    }
LogACard = eine Karte
LogAFaceDownCard = eine verdeckte Karte
LogAPlaneswalker = einen Planeswalker
LogABattle = eine Schlacht
StackDividedDamage = { $amount } Schaden
LogAnd = { $list } und { $last }
LogYouInList = du
LogRepeated = { $line } (×{ $count })
LogTurnYou = Zug { $turn } · dein Zug
LogTurn = Zug { $turn } · { $player }
LogMulliganYou = { $you_subject } hast einen Mulligan genommen
LogMulligan = { $player } hat einen Mulligan genommen
LogKeptCardsYou =
    { $count ->
        [one] { $you_subject } hast { $count } Karte behalten
       *[other] { $you_subject } hast { $count } Karten behalten
    }
LogKeptCards =
    { $count ->
        [one] { $player } hat { $count } Karte behalten
       *[other] { $player } hat { $count } Karten behalten
    }
LogTimedPassedYou = { $you_subject } hattest keine Zeit mehr und hast gepasst
LogTimedPassed = { $player } hatte keine Zeit mehr und hat gepasst
LogTimedKeptYou = { $you_subject } hattest keine Zeit mehr und hast deine Hand behalten
LogTimedKept = { $player } hatte keine Zeit mehr und hat die Hand behalten
LogTimedNoAttackersYou = { $you_subject } hattest keine Zeit mehr und hast nicht angegriffen
LogTimedNoAttackers = { $player } hatte keine Zeit mehr und hat nicht angegriffen
LogTimedNoBlockersYou = { $you_subject } hattest keine Zeit mehr und hast nicht geblockt
LogTimedNoBlockers = { $player } hatte keine Zeit mehr und hat nicht geblockt
LogTimedDeclinedYou = { $you_subject } hattest keine Zeit mehr und hast abgelehnt
LogTimedDeclined = { $player } hatte keine Zeit mehr und hat abgelehnt
LogTimedChosenYou = { $you_subject } hattest keine Zeit mehr, und das Haus hat für { $you_object } gewählt
LogTimedChosen = { $player } hatte keine Zeit mehr, und das Haus hat gewählt
LogStandInYou = { $you_subject } bist weggegangen, und das Haus hat deinen Platz übernommen
LogStandIn = { $player } ist weggegangen, und das Haus hat den Platz übernommen
LogConnectionLostYou = { $you_subject } hast die Verbindung verloren – der Tisch wartete { $wait }, bevor das Haus übernommen hätte
LogConnectionLost = { $player } hat die Verbindung verloren – der Tisch wartet { $wait } auf die Rückkehr
LogConnectionLostPausedYou = { $you_subject } hast die Verbindung verloren – das Spiel war pausiert, bis die Verbindung zurück war
LogConnectionLostPaused = { $player } hat die Verbindung verloren – das Spiel ist pausiert, bis die Verbindung zurück ist
LogReturnedYou = { $you_subject } bist zurückgekommen
