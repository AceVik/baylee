KindSorcery = Hexerei
KindArtifact = Artefakt
KindKindred = Stammeskarte
KindEnchantment = Verzauberung
KindPlaneswalker = Planeswalker
KindBattle = Schlacht
KindLand = Land
KindOther = Sonstiges
GroupCreatures = Kreaturen
GroupPlaneswalkers = Planeswalker
GroupInstants = Spontanzauber
GroupSorceries = Hexereien
GroupArtifacts = Artefakte
GroupEnchantments = Verzauberungen
GroupBattles = Schlachten
GroupLands = Länder
GroupOther = Sonstiges
SortName = A–Z
SortCost = Kosten
SortType = Typ
SortBy = Sortierung: { $order }
PaneCards = Karten ({ $count })
PaneDeck = Deck ({ $count } / { $sideboard })
LeaveWithoutSaving = Ohne Speichern verlassen
BackToDecks = ‹ Decks
EditingADeck = Deck bearbeiten
ANewDeck = Neues Deck
SaveDeck = Deck speichern
HideFilters = Filter ausblenden
ShowFilters = Filter
ClearFilters = Zurücksetzen
PoolTally = { $count } von { $total } Karten{ $suffix }
PoolNarrow = {" "}– { $count } angezeigt, tippe weiter zum Eingrenzen
NothingMatches = nichts gefunden – versuche es mit weniger Filtern
NoPrintings = keine Drucke
LookingForPrintings = suche weitere Drucke…
NoCatalogOnlyThis = Weitere Drucke konnten nicht geladen werden. Referenzdruck wird angezeigt.
ReferencePrinting = Referenzdruck
AllSets = Alle
FinishPlain = Normal
FinishFoil = Foil
FinishEtched = Geätzt
AddPrinting = Hinzufügen
CountInZone = { $count } { $zone }
ZoneDeck = im Deck
ZoneSideboard = im Sideboard
NoArtForPrinting = kein Bild für diesen Druck
NoRulesText = kein Regeltext – dieses Gateway hat keinen Kartenkatalog
NotAsPrinted = { $coverage } – diese Karte funktioniert nicht wie gedruckt
AddToDeck = + Deck
AddToSideboard = + Sideboard
MoveToSideboard = → Sideboard
MoveToDeck = → Deck
RemoveCard = entfernen
IsCommander = Commander ✓
SetCommander = als Commander
HeldInDeck = { $count } im Deck
HeldInSideboard = { $count } im Sideboard
HeldInBoth = { $count } im Deck, { $sideboard } im Sideboard
CoverageGenerated = ungetestet
CoveragePartial = teilweise
CoverageStub = Platzhalter
TabMain = Deck { $count }
TabSide = Sideboard { $count }
EmptyTheDeck = Deck leeren
DroppedCards = entfallen: { $card }
TooManyLines = Höchstens { $count } verschiedene Karten je Liste.
TooManyCards = Höchstens { $count } Karten je Liste.
CardGoneFromPool = { $card } ist nicht mehr im Kartenpool.
CommanderNoLongerEligible = { $card } kann kein Commander mehr sein – dieses Deck wird ohne einen gespeichert.
ThinOnLands =
    { $count ->
        [one] { $count } Land bei { $total } Karten ist knapp für diese Kurve.
       *[other] { $count } Länder bei { $total } Karten sind knapp für diese Kurve.
    }
ShakyCards =
    { $count ->
        [one] { $count } Karte ist noch nicht vollständig umgesetzt und funktioniert nicht wie gedruckt: { $names }.
       *[other] { $count } Karten sind noch nicht vollständig umgesetzt und funktionieren nicht wie gedruckt: { $names }.
    }
CardUnderneath = DARUNTER
CardAttached = ANGELEGT
WaitingForPlayer = Warte auf { $player }
WaitingForPlayers = Warte auf { $count } Spieler
WaitingForHeldSeat = Warte auf das Haus – { $player } ist abwesend
DeclinePayment = Nicht zahlen
DeclinePaymentCast = Nicht zahlen – der Zauberspruch geht zurück
DeclinePact = Nicht zahlen – du verlierst das Spiel
AiSaidHead = { $player } denkt
AiSaidThinking = Überlegung: { $thought }
AiSaidChose = Wahl: { $choice }
AiSaidCost =
    { $count ->
        [one] { $count } Token, { $seconds } s
       *[other] { $count } Tokens, { $seconds } s
    }
MaskChoose = Wähle eine Kreatur zum verdeckten Wirken (X = { $x }) oder lehne ab
MaskReceipt = Tatsächliche Manazahlung: { $mana }; feste Aktivierungskosten: { $fixed_cost }
CommandChoose = Wähle die Karte, die dieser Spieler nach Möglichkeit spielen muss
ConfirmFaceDown = Verdeckt wirken
DeclineCast = Nicht wirken
TextReplacementSummary = Wortänderung: { $from } → { $to }
TextOldWord = Bisheriges Wort
TextNewWord = Neues Wort
RequiredManaProgress =
    { $count ->
        [one] Verpflichtend – { $count } Aktivierung ausgeführt
       *[other] Verpflichtend – { $count } Aktivierungen ausgeführt
    }
DecidingFor = Du entscheidest für { $player }
ForPlayer = Für { $player }: { $question }
ControlTakesYourTurn = { $player } steuert deinen Zug
ControlDecidesForYou = { $player } entscheidet für dich
ControlDecidesForOther = { $controller } entscheidet für { $player }
ControlUnderYours = Gesteuert
ControlUnderYoursShown = Angezeigt
