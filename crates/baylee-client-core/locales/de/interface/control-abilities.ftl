ControlledBy = Gesteuert von { $player }
ControlHandOf = Hand von { $player } · unter deiner Kontrolle
ControlChipHint = Drücken, um vom Platz von { $player } aus zu spielen: Hand, Mana und Fragen dieses Spielers
ControlChipHintBack = Drücken, um zur eigenen Hand zurückzukehren
ControlTurnOf = Zug von { $player } — gesteuert von { $controller }
RowFollowControl = Dem gesteuerten Spieler folgen
HelpFollowControl = Steuerst du einen anderen Spieler (Mindslaver), zeigt der Tisch dessen Hand, Mana und Fragen, sobald eine seiner Entscheidungen ansteht, und wieder deine, sobald eine eigene kommt. Ein Platz, den du an seinem Chip wählst, bleibt bis zur nächsten Entscheidung. Aus bleibt der Tisch, wo du ihn hinstellst.
RowOneTapLands = Länder mit einem Tippen spielen
HelpOneTapLands = Auf Touchscreens wählt ein Tippen ein Land auf der Hand nur aus, ein zweites spielt es. Eingeschaltet spielt es schon das erste.
ActCyclePerspective = Vom nächsten gesteuerten Platz aus spielen
DamageTurnFaceUp = Vor dem Schaden aufdecken
GrantedPaymentHint = Mana erzeugen oder passen.
PrepareManaPayment = Du kannst Mana erzeugen, um bis zu { $amount } Schaden zu verhindern. Passe, um den Betrag zu wählen.
PrepareVariableMana = Du kannst Mana erzeugen. Passe, um den Betrag zu wählen ({ $min }–{ $max }).
SourceHand = Hand
SourceLibrary = Bibliothek
SourceCurrent = aktuell
SourceHistorical = früheres Objekt
SourceVersion = Objektversion { $version }
SourceReferences = { $count } auf dem Stapel
SourceFaceDown = Verdeckte Quelle
CardFaceDown = Verdeckt
SourceUnknown = Unbekannte Quelle
DamageCombat = Kampfschaden
DamageNoncombat = Nichtkampfschaden
DamagePart = { $source } → { $recipient }: { $amount } ({ $kind })
DamageShield = Verhindere die nächsten Schadenspunkte; Schild übrig: { $remaining }
DamageReplaceAmount = Setze den Schaden jeder angegebenen Quelle an jedem Empfänger auf { $amount }; dies ist keine Schadensverhinderung
DamageMultiplyAmount = Vervielfache jeden angegebenen Schaden mit { $factor }; dies ist keine Schadensverhinderung
DamageAddAmount = Erhöhe den Schaden jeder angegebenen Quelle an jedem Empfänger um { $extra }; dies ist keine Schadensverhinderung
DamageReflect = Die Quelle dieses Effekts fügt { $player } zusätzlich den angegebenen Schaden zu
DamageShieldCounter = Entferne eine Schildmarke und verhindere den Schaden dieses Ereignisses
DamageEventShield = Verhindere Schaden dieses Ereignisses; übrig: { $remaining }; Rest verfällt
DamagePreventAll = Verhindere den gesamten angegebenen Schaden
DamagePreventCombat = Verhindere den gesamten angegebenen Kampfschaden
DamageProtection = Schutz verhindert den angegebenen Schaden
DamageRedirect = Leite den Schaden auf { $recipient } um
DamageRedirectNext = Leite den Schaden auf { $recipient } um; übrig: { $remaining }
DamageCounter = Entferne eine { $counter }-Marke und versuche, 1 Schaden zu verhindern; Marken übrig: { $remaining }
DamageSourceShield = Nutze den Schild gegen { $source }; { $amount } Schaden bleibt unverhindert
DamageShieldLife = ; { $player } erhält Lebenspunkte in Höhe des verhinderten Schadens
PreventionShare = { $part } – verhindere { $count } von höchstens { $max }
RedirectionShare = { $part } – leite { $count } von höchstens { $max } um
DamageRule = Regeleffekt
DamageUnpreventable = ; Schaden kann nicht verhindert werden
AllocateDamageCounters =
    Verteile { $count } { $count ->
        [one] Markenentfernung
       *[other] Markenentfernungen
    } – { $remaining } übrig. Wähle eine Quelle und gib ihren Anteil ein.
DamageCounterShare =
    { $part } – { $count } { $count ->
        [one] Markenentfernung
       *[other] Markenentfernungen
    } anwenden (höchstens { $max })
AllocatePrevention = Verteile { $count } Schadensverhinderung – { $remaining } übrig. Wähle eine Quelle und gib ihren Anteil ein.
AllocateRedirection = { $count } Schaden umleiten – { $remaining } übrig. Wähle eine Quelle und gib ihren Anteil ein.
OptionalPayment = Freiwillige Zahlung
JustWaiting = Warte
MulliganFree = Diese Hand behalten? (der nächste Mulligan ist frei)
MulliganTaken = Diese Hand behalten? ({ $count } genommen)
MulliganKeepBottom =
    { $count ->
        [0] Diese Hand behalten? Mulligans: { $taken } · Behalten: keine Karte nach unten
        [one] Diese Hand behalten? Mulligans: { $taken } · Behalten: { $count } Karte nach unten
       *[other] Diese Hand behalten? Mulligans: { $taken } · Behalten: { $count } Karten nach unten
    }
MulliganNextFree = · nächster Mulligan frei
MulliganNextCosts = · nächster Mulligan +1 Karte
PutOnBottom =
    { $count ->
        [one] Lege { $count } Karte nach unten
       *[other] Lege { $count } Karten nach unten
    }
DeclareAttackers = Angreifer deklarieren
DeclareBlockers = Blocker deklarieren
DiscardCards =
    { $count ->
        [one] Wirf { $count } Karte ab
       *[other] Wirf { $count } Karten ab
    }
LegendRule = Legendenregel: behalte eine
InspectLibrary = Sieh dir die Bibliothekskarten an und bestätige ohne Auswahl.
BeholdInstructions = Wähle ein passendes Permanent unter deiner Kontrolle oder zeige eine passende Handkarte offen vor.
BeholdOptionalInstructions = Wähle ein passendes Permanent unter deiner Kontrolle oder zeige eine passende Handkarte offen vor. Bestätige ohne Auswahl, um abzulehnen.
BeholdOrPayInstructions = Wähle ein passendes Permanent unter deiner Kontrolle oder zeige eine passende Handkarte offen vor. Bestätige ohne Auswahl, um stattdessen zusätzlich { $mana } zu bezahlen.
InspectHand = Sieh dir die Hand an und bestätige, wenn du fertig bist
RiverLeftRow = Links: { $cards }
RiverRightRow = Rechts: { $cards }
TapToHelpPay = Tappe Permanents, um mitzubezahlen – jedes bezahlt ein Mana
DelveToHelpPay = Schicke Karten aus deinem Friedhof ins Exil, um mitzubezahlen – jede bezahlt ein Mana
CrewWithPower = Bemannen { $power }: Tappe beliebig viele deiner anderen ungetappten Kreaturen mit einer Gesamtstärke von { $power } oder mehr
SaddleWithPower = Aufsatteln { $power }: Tappe beliebig viele deiner anderen ungetappten Kreaturen mit einer Gesamtstärke von { $power } oder mehr
TapWithPower = Tappe beliebig viele deiner ungetappten Kreaturen mit einer Gesamtstärke von { $power } oder mehr
PowerTally = Gewählte Gesamtstärke: { $have } von { $need }
CollectEvidenceWithManaValue = Beweise sichern { $mv }: Schicke beliebig viele Karten mit einem Gesamtmanabetrag von { $mv } oder mehr aus deinem Friedhof ins Exil
ExileForSymbols = Schicke Karten mit zusammen { $need } oder mehr { $color }en Manasymbolen aus deinem Friedhof ins Exil (gewählt: { $have } von { $need })
SymbolsTally = { $have } von { $need } { $color }en Manasymbolen
SymbolsMissing =
    { $missing ->
        [one] Noch { $missing } Symbol
       *[other] Noch { $missing } Symbole
    }
ManaValueTally = Gewählter Gesamtmanabetrag: { $have } von { $need }
TotalMissing = Noch { $missing } nötig
RetargetContext = Ziel { $position } von { $total }: { $target }. { $question }
TargetForPlayer = { $question } (nur von { $player })
RetargetOriginal = Bisheriges Ziel { $position } von { $total }: { $target }
PreviousTarget = bisheriges Ziel
KeepCurrentTarget = Bisheriges Ziel behalten
ChangeTarget = Ziel ändern
RetargetKeepOrChange = Ziel { $position } von { $total }: behalten oder ein neues wählen
RetargetMustChange = Ziel { $position } von { $total }: wähle ein neues
KeepRemainingTargets = Alle übrigen behalten ({ $count })
KeepTargetsForAllCopies = Für alle Kopien behalten
NameChooserHint = Tippe einen Namen, dann wähle ihn aus oder drücke Enter.
NameChosenHint = „{ $name }“ ist gewählt: Enter oder ein Druck darauf nennt ihn.
DamageShare = Schaden an Ziel { $position } von { $total }, noch { $remaining } zu verteilen ({ $min }–{ $max })
DividedShieldShare = Verhinderter Schaden für Ziel { $position } von { $total }, noch { $remaining } zu verteilen ({ $min }–{ $max })
ReplicateHowOften = Reproduktion { $cost }: wie oft zahlen? ({ $min }–{ $max })
MultikickerHowOften = Mehrfachbonus { $cost }: wie oft zahlen? ({ $min }–{ $max })
SquadHowOften = Trupp { $price }: wie oft zahlen? ({ $min }–{ $max })
BuybackAsk = Rückkauf: { $price }? Der Zauberspruch kehrt beim Verrechnen auf deine Hand zurück.
KickerOptionAsk = Bonuskosten { $price } zahlen?
BargainAsk = Feilschen: ein Artefakt, eine Verzauberung oder einen Spielstein opfern?
OffspringAsk = Nachwuchs: { $price }? Erzeuge beim Ins-Spiel-Kommen eine 1/1-Spielsteinkopie.
CasualtyAsk = Blutzoll { $power }: eine Kreatur mit Stärke { $power } oder mehr opfern, um diesen Zauberspruch zu kopieren?
ConspireAsk = Verschwörung: zwei passende ungetappte Kreaturen tappen, um diesen Zauberspruch zu kopieren?
TributeAsk = Tribut { $count }: beim Ins-Spiel-Kommen { $count } { $counter } darauf legen?
GiftAskCard = Schenke eine Karte: einem Gegner eine Karte versprechen?
GiftAskFood = Schenke eine Speise: einem Gegner einen Speise-Spielstein versprechen?
GiftAskTappedFish = Schenke einen getappten Fisch: einem Gegner einen getappten blauen 1/1-Fisch-Spielstein versprechen?
GiftAskTreasure = Schenke einen Schatz: einem Gegner einen Schatz-Spielstein versprechen?
GiftAskOctopus = Schenke eine Krake: einem Gegner einen blauen 8/8-Krake-Spielstein versprechen?
GiftAskExtraTurn = Schenke einen zusätzlichen Zug: einem Gegner einen zusätzlichen Zug versprechen?
AssignDamageAsThoughUnblocked = Kampfschaden wie ungeblockt zuweisen? Ist das Angriffsziel aus dem Kampf, wird kein Schaden zugewiesen.
EndureAsk =
    { $count ->
        [one] Standhalten 1: eine +1/+1-Marke darauf legen, statt einen weißen 1/1-Geist-Spielstein zu erzeugen?
       *[other] Standhalten { $count }: { $count } +1/+1-Marken darauf legen, statt einen weißen { $count }/{ $count }-Geist-Spielstein zu erzeugen?
    }
