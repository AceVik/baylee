KindSorcery = Conjuro
KindArtifact = Artefacto
KindKindred = Parentesco
KindEnchantment = Encantamiento
KindPlaneswalker = Planeswalker
KindBattle = Batalla
KindLand = Tierra
KindOther = Otro
GroupCreatures = Criaturas
GroupPlaneswalkers = Planeswalkers
GroupInstants = Instantáneos
GroupSorceries = Conjuros
GroupArtifacts = Artefactos
GroupEnchantments = Encantamientos
GroupBattles = Batallas
GroupLands = Tierras
GroupOther = Otros
SortName = A–Z
SortCost = Coste
SortType = Tipo
SortBy = Orden: { $order }
PaneCards = Cartas ({ $count })
PaneDeck = Deck ({ $count } / { $sideboard })
LeaveWithoutSaving = Salir sin guardar
BackToDecks = ‹ Decks
EditingADeck = Editando un deck
ANewDeck = Un nuevo deck
SaveDeck = Guardar deck
HideFilters = Ocultar filtros
ShowFilters = Filtros
ClearFilters = Limpiar
PoolTally = { $count } de { $total } cartas{ $suffix }
PoolNarrow = { " " }– se muestran { $count }, sigue escribiendo para filtrar
NothingMatches = no hay resultados – prueba con menos filtros
NoPrintings = sin ediciones
LookingForPrintings = buscando otras ediciones…
NoCatalogOnlyThis = No se pudieron cargar otras ediciones. Se muestra la edición de referencia.
ReferencePrinting = Edición de referencia
AllSets = Todas
FinishPlain = Normal
FinishFoil = Foil
FinishEtched = Grabada
AddPrinting = Añadir
CountInZone = { $count } en { $zone }
ZoneDeck = deck
ZoneSideboard = sideboard
NoArtForPrinting = sin ilustración para esta edición
NoRulesText = sin texto de reglas – este gateway no tiene catálogo de cartas
NotAsPrinted = { $coverage } – esta carta no funcionará como está impresa
AddToDeck = + deck
AddToSideboard = + sideboard
MoveToSideboard = → sideboard
MoveToDeck = → deck
RemoveCard = quitar
IsCommander = comandante ✓
SetCommander = elegir como comandante
HeldInDeck = { $count } en el deck
HeldInSideboard = { $count } en el sideboard
HeldInBoth = { $count } en el deck, { $sideboard } en el sideboard
CoverageGenerated = sin probar
CoveragePartial = parcial
CoverageStub = provisional
TabMain = Principal { $count }
TabSide = Sideboard { $count }
EmptyTheDeck = Vaciar el deck
DroppedCards = descartada: { $card }
TooManyLines = Como máximo { $count } cartas diferentes por lista.
TooManyCards = Como máximo { $count } cartas en cada lista.
CardGoneFromPool = { $card } ya no está en el catálogo de cartas.
CommanderNoLongerEligible = { $card } ya no puede ser comandante – este deck se guardará sin comandante.
ThinOnLands =
    { $count ->
        [one] { $count } tierra en { $total } cartas es poco para esta curva.
       *[other] { $count } tierras en { $total } cartas son pocas para esta curva.
    }
ShakyCards =
    { $count ->
        [one] { $count } carta aún no está completamente implementada y no funcionará como está impresa: { $names }.
       *[other] { $count } cartas aún no están completamente implementadas y no funcionarán como están impresas: { $names }.
    }
CardUnderneath = DEBAJO
CardAttached = ANEXADA
WaitingForPlayer = Esperando a { $player }
WaitingForPlayers = Esperando a { $count } jugadores
WaitingForHeldSeat = Esperando a la casa – { $player } está ausente
DeclinePayment = No pagar
DeclinePaymentCast = No pagar – el hechizo vuelve
DeclinePact = No pagar – pierdes la partida
AiSaidHead = { $player } piensa
AiSaidThinking = Razonamiento: { $thought }
AiSaidChose = Eligió: { $choice }
AiSaidCost =
    { $count ->
        [one] { $count } token, { $seconds } s
       *[other] { $count } tokens, { $seconds } s
    }
MaskChoose = Elige una criatura para lanzar boca abajo (X = { $x }), o rechaza
MaskReceipt = Pago real de maná: { $mana }; costes fijos de activación: { $fixed_cost }
CommandChoose = Elige la carta que este jugador debe jugar si puede
ConfirmFaceDown = Lanzar boca abajo
DeclineCast = Rechazar lanzamiento
TextReplacementSummary = Cambio de palabra: { $from } → { $to }
TextOldWord = Palabra anterior
TextNewWord = Palabra nueva
RequiredManaProgress =
    { $count ->
        [one] Obligatorio – { $count } activación completada
       *[other] Obligatorio – { $count } activaciones completadas
    }
DecidingFor = Decides por { $player }
ForPlayer = Para { $player }: { $question }
ControlTakesYourTurn = { $player } controla tu turno
ControlDecidesForYou = { $player } decide por ti
ControlDecidesForOther = { $controller } decide por { $player }
ControlUnderYours = Controlado
ControlUnderYoursShown = Mostrada
