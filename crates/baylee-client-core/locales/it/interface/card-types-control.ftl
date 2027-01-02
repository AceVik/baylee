KindSorcery = Stregoneria
KindArtifact = Artefatto
KindKindred = Tribale
KindEnchantment = Incantesimo
KindPlaneswalker = Planeswalker
KindBattle = Battaglia
KindLand = Terra
KindOther = Altro
GroupCreatures = Creature
GroupPlaneswalkers = Planeswalker
GroupInstants = Istantanei
GroupSorceries = Stregonerie
GroupArtifacts = Artefatti
GroupEnchantments = Incantesimi
GroupBattles = Battaglie
GroupLands = Terre
GroupOther = Altro
SortName = A–Z
SortCost = Costo
SortType = Tipo
SortBy = Ordina: { $order }
PaneCards = Carte ({ $count })
PaneDeck = Deck ({ $count } / { $sideboard })
LeaveWithoutSaving = Esci senza salvare
BackToDecks = ‹ Deck
EditingADeck = Modifica di un deck
ANewDeck = Un nuovo deck
SaveDeck = Salva deck
HideFilters = Nascondi filtri
ShowFilters = Filtri
ClearFilters = Cancella
PoolTally = { $count } carte su { $total }{ $suffix }
PoolNarrow = { " " }– mostrate { $count }, continua a scrivere per restringere la ricerca
NothingMatches = nessuna corrispondenza – prova meno filtri
NoPrintings = nessuna edizione
LookingForPrintings = ricerca di altre edizioni…
NoCatalogOnlyThis = Impossibile caricare altre edizioni. È mostrata l’edizione di riferimento.
ReferencePrinting = Edizione di riferimento
AllSets = Tutte
FinishPlain = Normale
FinishFoil = Foil
FinishEtched = Incisa
AddPrinting = Aggiungi
CountInZone = { $count } in { $zone }
ZoneDeck = deck
ZoneSideboard = sideboard
NoArtForPrinting = nessuna illustrazione per questa edizione
NoRulesText = nessun testo delle regole – il gateway non ha un catalogo carte
AddToDeck = + deck
AddToSideboard = + sideboard
MoveToSideboard = → sideboard
MoveToDeck = → deck
RemoveCard = rimuovi
IsCommander = comandante ✓
SetCommander = imposta come comandante
HeldInDeck = { $count } nel deck
HeldInSideboard = { $count } nel sideboard
HeldInBoth = { $count } nel deck, { $sideboard } nel sideboard
CoverageGenerated = non testata
CoveragePartial = parziale
CoverageStub = non ancora scritta
TabMain = Principale { $count }
TabSide = Sideboard { $count }
EmptyTheDeck = Svuota il deck
DroppedCards = rimossa: { $card }
TooManyLines = Al massimo { $count } carte diverse per lista.
TooManyCards = Al massimo { $count } carte per lista.
CardGoneFromPool = { $card } non è più nel catalogo.
CommanderNoLongerEligible = { $card } non può più essere comandante – il deck sarà salvato senza.
ThinOnLands =
    { $count ->
        [one] { $count } terra su { $total } carte è poco per questa curva.
       *[other] { $count } terre su { $total } carte sono poche per questa curva.
    }
ShakyCards =
    { $count ->
        [one] { $count } carta non è ancora giocabile: { $names }. Il deck resta salvato, ma nessuna partita lo accetta finché non la sostituisci.
       *[other] { $count } carte non sono ancora giocabili: { $names }. Il deck resta salvato, ma nessuna partita lo accetta finché non le sostituisci.
    }
CardUnderneath = SOTTO
CardAttached = ASSEGNATA
WaitingForPlayer = In attesa di { $player }
WaitingForPlayers = In attesa di { $count } giocatori
WaitingForHeldSeat = In attesa della casa – { $player } è assente
DeclinePayment = Non pagare
DeclinePaymentCast = Non pagare – la magia torna indietro
DeclinePact = Non pagare – perdi la partita
AiSaidHead = { $player } riflette
AiSaidThinking = Ragionamento: { $thought }
AiSaidChose = Scelta: { $choice }
AiSaidCost =
    { $count ->
        [one] { $count } token, { $seconds } s
       *[other] { $count } token, { $seconds } s
    }
MaskChoose = Scegli una creatura da lanciare a faccia in giù (X = { $x }), oppure rifiuta
MaskReceipt = Mana effettivamente pagato: { $mana }; costi di attivazione fissi: { $fixed_cost }
CommandChoose = Scegli la carta che questo giocatore deve giocare se può
ConfirmFaceDown = Lancia a faccia in giù
DeclineCast = Rifiuta di lanciare
TextReplacementSummary = Cambio di parola: { $from } → { $to }
TextOldWord = Vecchia parola
TextNewWord = Nuova parola
RequiredManaProgress =
    { $count ->
        [one] Obbligatorio – { $count } attivazione completata
       *[other] Obbligatorio – { $count } attivazioni completate
    }
DecidingFor = Decidi per { $player }
ForPlayer = Per { $player }: { $question }
ControlTakesYourTurn = { $player } controlla il tuo turno
ControlDecidesForYou = { $player } decide per te
ControlDecidesForOther = { $controller } decide per { $player }
ControlUnderYours = Controllato
ControlUnderYoursShown = Mostrato
