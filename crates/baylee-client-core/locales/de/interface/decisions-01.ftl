NounArmiesToAmass =
    { $count ->
        [one] Armee für den Aufmarsch
       *[other] Armeen für den Aufmarsch
    }
EnterTappedForCounters = Getappt ins Spiel kommen und { $count } { $counter } erhalten?
RevealToEnterUntapped = Eine dieser Karten aus deiner Hand vorzeigen, damit das Land ungetappt ins Spiel kommt?
RevealNothing = Nichts vorzeigen
ChooseEntryOrder = Für welches Permanent möchtest du die Ersatzeffekte zuerst anwenden?
ChooseEntryReplacement = Welchen Ersatzeffekt möchtest du als Nächstes anwenden?
ChooseDredge = Eine Karte ausgraben, statt zu ziehen? Wähle eine aus deinem Friedhof oder bestätige ohne Auswahl, um normal zu ziehen.
ChooseDrawReplacement = Welchen Ersatzeffekt möchtest du als Nächstes auf dieses Ziehen anwenden?
ChooseLifeGainReplacement = Welchen Ersatzeffekt möchtest du auf diesen Lebensgewinn anwenden?
CastYourVote = Gib deine Stimme ab: Wähle eine Option.
VotesSoFar = Bisherige Stimmen: { $ballots }
BallotFor = { $voter } für { $choice }
ChoicesSoFar = Bisherige Auswahlen: { $choices }
ChoiceToSacrifice = { $player }: { $object } opfern
ChoiceToDiscard = { $player }: { $object } abwerfen
ChoiceToDestroy = { $player }: { $object } zerstören
ChoiceToReturn = { $player }: { $object } auf die Hand zurückbringen
SacrificeToEnter =
    { $count ->
        [one] { $count } passendes Permanent opfern, damit diese Karte ins Spiel kommt?
       *[other] { $count } passende Permanents opfern, damit diese Karte ins Spiel kommt?
    }
ChooseSacrificeCount = Wie viele Permanents möchtest du opfern? ({ $min }–{ $max })
ChooseEnergyPayment =
    Energie bezahlen ({ $min }–{ $max }); bis zu { $count } { $count ->
        [one] getapptes Permanent kann
       *[other] getappte Permanents können
    } Marken erhalten
NounTappedForCounters =
    { $count ->
        [one] getapptes Permanent für eine Marke
       *[other] getappte Permanents für je eine Marke
    }
NounForTimeCounter =
    { $count ->
        [one] Permanent oder Karte für eine weitere Zeitmarke
       *[other] Permanents oder Karten für je eine weitere Zeitmarke
    }
ChooseCounterKind = Wähle eine Markensorte
LogCountersStun =
    { $count ->
        [one] Betäubungsmarke
       *[other] Betäubungsmarken
    }
LogCountersFinality =
    { $count ->
        [one] Endgültigkeitsmarke
       *[other] Endgültigkeitsmarken
    }
ChooseCommander = Auswählen / ersetzen
ChoosePartner = + Partner
ChooseDeck = Deck auswählen
ChooseDeckToBegin = Erstelle einen Tisch und wähle dein Deck im Raum. Freunde können über die Tischsuche beitreten.
ChooseGateway = Wähle dein Gateway
ChooseGatewayFirst = Wähle ein Gateway, um dich anzumelden oder zu registrieren.
LibraryReadFailed = Die Daten deiner Sammlung ließen sich nicht lesen. Bitte erneut versuchen.
ChoosePrintShort = Bild
LibraryEmpty = Noch keine Decks veröffentlicht. Du kannst ein eigenes erstellen.
LibraryLoading = Deine Sammlung wird geladen…
LibraryRetry = Erneut versuchen
LibraryBack = Zurück
LibraryMain = Hauptdeck
LibrarySide = Sideboard
LibraryCommanders = Commander
LibraryCounts =
    { $count ->
        [one] { $count } Karte · { $sideboard } Sideboard
       *[other] { $count } Karten · { $sideboard } Sideboard
    }
ChooseNewPassword = Neues Passwort wählen
HandingOver = übergebe den Raum…
RemovingPlayer = gebe den Platz frei…
CombatShareTitle = Kampfschaden verteilen
CombatShareRecipient = Kreatur, die Schaden erhält
CombatShareConfirm = Schaden zuweisen
CombatShareProgress = Ziel { $current } von { $total }
CombatSharePool = { $amount } Schaden verfügbar
CombatShareRemaining = Danach bleiben { $amount } Schaden übrig
CombatShareMinimum = Minimum · { $amount }
CombatShareLethal = Tödlich · { $amount }
CombatShareAll = Alles · { $amount }
CombatShareTrampleTarget = Trampelschaden → { $target }
CombatShareTrampleExact = { $amount } Schaden erreicht dieses Ziel
CombatShareTramplePending = Überschüssiger Schaden trifft das Ziel, sobald jedem Blocker tödlicher Schaden zugewiesen ist
CombatShareTrampleBlocked = Bei dieser Zuweisung geht kein Trampelschaden durch
CastFirstQuestion = { $spell } wirken: { $question } – bezahlt wird danach
ChooseMutatePosition = Position beim Mutieren wählen
ChooseSpellEnding = Wohin geht der Zauberspruch?
SpellEndingHand = Zurück auf deine Hand (Rückkauf)
SpellEndingRebound = Ins Exil, in deiner nächsten Versorgung kostenlos wirken
SpellEndingAdventure = Ins Exil, auf ein Abenteuer
SpellEndingOmen = In die Bibliothek des Besitzers mischen (Omen)
SpellEndingExile = Ins Exil
ChooseDungeon = Gewölbe wählen
ChooseDungeonRoom = Nächsten Raum wählen
PayOrPass = Du schuldest Mana. Wähle ein Land, um es zu tauschen; getappt wird erst beim Bezahlen.
PayGo = Bezahlen
PayCostHint = Gefüllte Symbole sind bezahlt, Ringe noch offen. Wähle eine Quelle auf dem Tisch, um sie zu tauschen; getappt wird erst beim Bezahlen.
PayCancelHint = Abbrechen
PaySpareHint = { $spare } mehr als nötig: ihr Mana bleibt im Pool
PayResetHint = Vorschlag wiederherstellen
PaymentShort = Nicht genug Mana: für die offenen Symbole ist keine Quelle mehr frei.
ChooseTextReplacement = Wähle das bisherige und das neue Wort
ChooseRequiredMana = Wähle eine Manafähigkeit eines Landes
ChooseManaPayment = Wie viel Mana zahlen? ({ $min }–{ $max }; bis zu { $amount } Schaden verhindern)
ChooseVariableMana = Wie viel Mana zahlen? ({ $min }–{ $max })
ChooseVariableEnergy = Wie viel Energie zahlen? ({ $min }–{ $max })
ChooseVariableLife = Wie viele Lebenspunkte zahlen? ({ $min }–{ $max })
ChooseDamageSource = Wähle eine Schadensquelle
LogFromStack = vom Stapel
LogIntoStack = auf den Stapel
ChooseDamageEffect = Wähle, welcher Effekt den Schaden als Nächstes verändert
SacrificeForPlayer = { $player } opfert die gewählten Permanents. { $selection }
AttackAim = Angriffsziel: { $defender } · { $count } zugewiesen
AttackRemaining = Mit allen übrigen angreifen → { $defender }
AttackWithdrawAll = Alle Angreifer zurückziehen
AttackListHide = Liste ausblenden ▾
AttackListShow = Liste zeigen ({ $count }) ▸
AttackSend = Angreifen: { $card } → { $defender }
AttackWithdraw = Zurückziehen: { $card } → { $defender }
AttackDraftHint = Angriffsziel wählen, dann Kreaturen. Zum Umverteilen hier zurückziehen. Zum Schluss bestätigen.
AttackPage = Seite { $page } von { $total }
BlockDraftHint = Wähle einen Angreifer und dann die Kreaturen, die ihn blocken. Wähle einen Blocker erneut, um ihn zurückzunehmen. Bestätige zum Schluss.
BlockAim = Angreifer: { $attacker } · { $count } Blocker
BlockSend = Blocken: { $blocker } → { $attacker }
BlockWithdraw = Zurücknehmen: { $blocker } → { $attacker }
NounCards =
    { $count ->
        [one] Karte
       *[other] Karten
    }
NounTargets =
    { $count ->
        [one] Ziel
       *[other] Ziele
    }
NounCardsFromLibrary =
    { $count ->
        [one] Karte aus deiner Bibliothek
       *[other] Karten aus deiner Bibliothek
    }
NounCardsFromLibraryOrGraveyard =
    { $count ->
        [one] Karte aus deiner Bibliothek oder deinem Friedhof
       *[other] Karten aus deiner Bibliothek oder deinem Friedhof
    }
NounCardsFromLibraryTappedAndHand =
    { $count ->
        [one] Karte aus deiner Bibliothek (kommt getappt ins Spiel)
       *[other] Karten aus deiner Bibliothek (1. getappt ins Spiel, 2. auf deine Hand)
    }
NounCardsToTop =
    { $count ->
        [one] Karte, die oben auf deine Bibliothek kommt
       *[other] Karten, die oben auf deine Bibliothek kommen
    }

ChoiceToGiveControl = { $player } gibt die Kontrolle über { $object } ab
