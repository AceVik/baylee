BuybackPriceLife = { $amount } Lebenspunkte zahlen
BuybackPriceSacrifice =
    { $count ->
        [one] ein Permanent opfern
       *[other] { $count } Permanents opfern
    }
BuybackPriceDiscard =
    { $count ->
        [one] eine Karte abwerfen
       *[other] { $count } Karten abwerfen
    }
BuybackPriceDiscardRandom =
    { $count ->
        [one] eine zufällige Karte abwerfen
       *[other] { $count } zufällige Karten abwerfen
    }
SuspendCard = Aussetzen
PileRow = Haufen { $pile }: { $cards }
EmptyPile = keine Karten
DifferentManaValues = Wähle Ziele mit unterschiedlichen Manabeträgen
RiotAsk = Aufruhr: mit einer +1/+1-Marke ins Spiel kommen? (Nein verleiht stattdessen Eile)
RiotAskNamed = Aufruhr ({ $permanent }): mit einer +1/+1-Marke ins Spiel kommen? (Nein verleiht stattdessen Eile)
UnleashAsk = Entfesseln: mit einer +1/+1-Marke ins Spiel kommen? (Kann mit einer +1/+1-Marke nicht blocken)
UnleashAskNamed = Entfesseln ({ $permanent }): mit einer +1/+1-Marke ins Spiel kommen? (Kann mit einer +1/+1-Marke nicht blocken)
HudSuspected = Verdächtigt
HudMonstrous = Monströs
HudRenowned = Berühmt
HudSaddled = Aufgesattelt
HudSolved = Gelöst
HudHarnessed = Gebändigt
HudGoaded = Angestachelt
HudGoadedRule = Angestachelt: greift in jedem Kampf an, falls möglich, und dabei einen anderen Spieler als den, der sie angestachelt hat, falls möglich
HudReturning = Kehrt von selbst zurück
AlreadyMonstrous = Bereits monströs: Das bewirkt nichts mehr
AlreadyHarnessed = Bereits gebändigt: Das bewirkt nichts mehr
HudDoesNotUntap = Enttappt nicht
OpeningHandBattlefieldAsk = Starthand: das Spiel mit dieser Karte auf dem Schlachtfeld beginnen?
OpeningHandRevealAsk = Starthand: diese Karte aus deiner Starthand offen vorzeigen?
HintClickHand = Wähle eine Karte auf deiner Hand
HintClickBoard = Wähle direkt auf dem Tisch
HintTypeToFilter = Tippe, um die Liste einzugrenzen
NoAbilities = Keine Fähigkeiten
LevelShort = St. { $level }
LevelLong = Stufe { $level }
ClassLevel = Klassenstufe { $level }
AdditionalVoteAsk = Ein weiteres Mal abstimmen?
SearchLibraryAsk = Deine Bibliothek durchsuchen und danach mischen? Wähle Nein, um nur deinen Friedhof zu durchsuchen.
FilterPlaceholder = zum Suchen tippen…
PutInOrder = Bringe diese in eine Reihenfolge
OrderGraveyard = Friedhof ordnen: erste Karte oben
OrderOnTop = Lege diese oben zurück: die erste ist die neue oberste Karte
OrderOnBottom = Lege diese unter die Bibliothek: die letzte ist die unterste Karte
OrderOnTopOf = Lege diese oben auf die Bibliothek von { $player } zurück: die erste ist die neue oberste Karte
OrderOnBottomOf = Lege diese unter die Bibliothek von { $player }: die letzte ist die unterste Karte
TriggerOrderPrompt = Bringe deine ausgelösten Fähigkeiten in eine Reihenfolge: die erste wird zuerst verrechnet
ScryPrompt = Hellsicht: Karten oben lassen oder unter die Bibliothek legen
LookAtTopOf = Bibliothek von { $player }: Karten oben lassen oder darunter legen
SurveilPrompt = Karten oben lassen oder auf deinen Friedhof legen
DiscardToLibraryPrompt = Abwerfen: auf deinen Friedhof oder stattdessen oben auf deine Bibliothek
TheGameIsOver = Das Spiel ist vorbei
UseManaAnyType = North Star nutzen, um die Manakosten dieses Zauberspruchs mit Mana beliebigen Typs zu bezahlen? Zusätzliche Kosten gelten unverändert.
RemoveCountersInsteadOfUntapping = Statt zu enttappen { $count } { $counters } entfernen? „Nein“ wählt einen anderen Ersatzeffekt.
MiracleStackAbility = Mirakulum. Du kannst die vorgezeigte Karte für ihre Mirakulum-Kosten wirken.
SuspendCountdownStackAbility = Aussetzen. Entferne eine Zeitmarke von der Karte.
SuspendCastStackAbility = Aussetzen. Du kannst die Karte aus dem Exil wirken, ohne ihre Manakosten zu bezahlen.
ReboundStackAbility = Abprall. Du kannst die Karte aus dem Exil wirken, ohne ihre Manakosten zu bezahlen.
RevealForMiracle = Die gezogene Karte für Mirakulum vorzeigen? Ob du sie wirkst, entscheidest du später.
RevealNamedForMiracle = { $card } für Mirakulum vorzeigen? Ob du die Karte wirkst, entscheidest du später.
DrawOfferedBy = { $player } bietet ein Unentschieden an. Annehmen?
CommanderToCommandZone = Deinen Commander in die Kommandozone legen?
ReturningCommanderToCommandZone = Deinen Commander in die Kommandozone legen? Im Exil kehrt er von selbst aufs Spielfeld zurück.
CommanderInsteadOfHand = Dein Commander käme auf die Hand. Stattdessen in die Kommandozone?
CommanderInsteadOfLibrary = Dein Commander käme in die Bibliothek. Stattdessen in die Kommandozone?
UseRegenerationShield = Einen Regenerationsschild verbrauchen? „Nein“ nutzt die eigene Regeneration des Permanents und bewahrt den Schild.
UseShieldCounter = Eine Schildmarke statt Regeneration einsetzen?
UseDamageClearingReplacement = Zerstörung ersetzen und stattdessen allen markierten Schaden entfernen? „Nein“ nutzt einen anderen anwendbaren Ersatzeffekt.
ReplaceDestructionBy = Zerstörung durch das ersetzen, was { $card } stattdessen tut? „Nein“ nutzt einen anderen anwendbaren Ersatzeffekt.
UnspentManaBy = Nicht ausgegebenes Mana so umwandeln, wie { $card } es sagt, statt es zu verlieren? „Nein“ nutzt den anderen Effekt.
AttackInstead = Was greift sie an? Wähle eins davon oder keins, dann greift sie den Spieler an.
ApplyAdditionalCountersNext =
    Als Nächstes { $count } { $count ->
        [one] zusätzliche Marke
       *[other] zusätzliche Marken
    } jeder Art hinzufügen? „Nein“ wendet zuerst einen anderen Ersatzeffekt an.
ApplyAdditionalCountersOfKindNext = Als Nächstes { $count } zusätzliche { $kind } hinzufügen? „Nein“ wendet zuerst einen anderen Ersatzeffekt an.
# Arguments: count
ContinueRemovingCounters =
    Noch { $count ->
        [one] eine Marke
       *[other] { $count } Marken
    } entfernen? „Nein“ beendet das Entfernen.
UseTheOptionalAbility = Diese Fähigkeit ist optional. Einsetzen?
TokenOffer = { $accepted } statt { $declined } erzeugen?
TokenOfferCopy = Wähle ein Permanent, um { $accepted } statt { $declined } zu erzeugen, oder wähle keines.
TokenOfferAgain = { $question } (Lehnst du ab, wirst du nach den anderen Ersatzeffekten noch einmal gefragt.)
TokenOfferKind = { $count }× { $token }
TokenOfferCard =
    { $count ->
        [one] { $count } Kopie von { $card }
       *[other] { $count } Kopien von { $card }
    }
TokenOfferChosen =
    { $count ->
        [one] { $count } Kopie davon
       *[other] { $count } Kopien davon
    }
TokenOfferOthers =
    { $count ->
        [one] { $count } anderen Spielstein
       *[other] { $count } andere Spielsteine
    }
TopOfLibraryOrBottom = Deine Karte kommt in deine Bibliothek. Oben drauf? („Nein“ legt sie nach unten.)
SecondFromTopOrBottom = Deine Karte kommt in deine Bibliothek. An die zweite Stelle von oben? („Nein“ legt sie nach unten.)
ClashPutOnBottom = Aufgedeckte Karte unter deine Bibliothek legen? („Nein“ lässt sie oben.)
TakeOneOfType = Nimm bis zu eine Karte vom Typ { $card_type } auf deine Hand
SkipTurnToUntap = Diesen Zug überspringen, um dieses Permanent zu enttappen?
GuessNamedCardInHand = Rate: Hat { $player } eine Karte mit dem gewählten Namen auf der Hand?
RevealHandForGuessInHand = { $player } hat geraten, dass du die genannte Karte auf der Hand hast. Deine Hand vorzeigen? (Falls falsch geraten, ziehst du eine Karte.)
RevealHandForGuessNotInHand = { $player } hat geraten, dass du die genannte Karte nicht auf der Hand hast. Deine Hand vorzeigen? (Falls falsch geraten, ziehst du eine Karte.)
YesOrNo = Ja oder nein?
OfferADraw = Unentschieden anbieten
Concede = Aufgeben
Watch = Zuschauen
StopWatching = Zuschauen beenden
SpectatorCount = { $count } Zuschauer
TableWatchOn = Zuschauer erlaubt
TableWatchOff = Zuschauen nicht möglich
StoppedWatching = Du schaust nicht mehr zu
YouAreWatching = Du schaust zu
ConcedeConfirm = Aufgeben? Nochmal drücken
ConcedeYourself = Selbst aufgeben
ConcedeYourselfConfirm = Selbst aufgeben? Nochmal drücken
LeaveTable = Tisch verlassen
LeftTheTable = Du hast den Tisch verlassen
LeaveTableConfirm = Verlassen? Nochmal drücken
LeaveTableCost = Das Haus spielt für dich weiter.
LeaveTableCostOffline = Die Partie endet.
LeaveTableCostTower = Die Partie pausiert. Du kannst zurückkehren.
LeftTowerTable = Turm-Partie pausiert — du kannst jederzeit zum Tisch zurückkehren.
RevealedBy = { $player } zeigt offen vor
RevealedWaiting = Noch { $count } weitere
RevealedHint = Zeige auf eine Karte, um sie zu vergrößern
RevealNext = Nächste
RevealDone = Fertig
HoldingPriority = Du wirst nicht gefragt
HoldRelease = Wieder fragen
ArmedPlay = Diese Karte spielen
ArmedActivate = Fähigkeit aktivieren
ArmedSuspend = { $cost } zahlen und aussetzen
TraySuspended = Ausgesetzt { $count }
ArmedSuspendNow = Diese Karte aussetzen
ArmedForetell = { $cost } zahlen und Vorhersage nutzen
ArmedForetellNow = Vorhersage für diese Karte nutzen
ArmedCancel = Doch nicht
AimNext = Nächstes Ziel
DeclareNone = Keine
KeepHand = Behalten
TakeMulligan = Mulligan

LuckOfferAsk = Starthand: das Spiel mit { $card } und einer Glücksmarke darauf im Spiel beginnen? Dann schickst du eine Karte aus deiner Hand ins Exil.
LuckOfferYes = Ins Spiel, eine Karte ins Exil
LuckOfferNo = Auf der Hand behalten

ExertAttacker = Diesen Angreifer erschöpfen? Er enttappt in deinem nächsten Enttappsegment nicht.

ExertNamedAttacker = { $card } erschöpfen? Die Kreatur enttappt in deinem nächsten Enttappsegment nicht.

SearchAndShuffleAsk = Möchtest du deine Bibliothek durchsuchen und anschließend mischen?

OrderBothEnds = Lege jede Karte oben oder unten in deine Bibliothek. Sortiere beide Stapel von oben nach unten.
