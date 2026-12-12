KindSorcery = Feitiço
KindArtifact = Artefato
KindKindred = Tribal
KindEnchantment = Encantamento
KindPlaneswalker = Planeswalker
KindBattle = Batalha
KindLand = Terreno
KindOther = Outro
GroupCreatures = Criaturas
GroupPlaneswalkers = Planeswalkers
GroupInstants = Mágicas instantâneas
GroupSorceries = Feitiços
GroupArtifacts = Artefatos
GroupEnchantments = Encantamentos
GroupBattles = Batalhas
GroupLands = Terrenos
GroupOther = Outros
SortName = A–Z
SortCost = Custo
SortType = Tipo
SortBy = Ordenar: { $order }
PaneCards = Cards ({ $count })
PaneDeck = Deck ({ $count } / { $sideboard })
LeaveWithoutSaving = Sair sem salvar
BackToDecks = ‹ Decks
EditingADeck = Editando um deck
ANewDeck = Um novo deck
SaveDeck = Salvar deck
HideFilters = Ocultar filtros
ShowFilters = Filtros
ClearFilters = Limpar
PoolTally = { $count } de { $total } cards{ $suffix }
PoolNarrow = { " " }– exibindo { $count }, continue digitando para filtrar
NothingMatches = nenhuma correspondência – tente menos filtros
NoPrintings = nenhuma edição
LookingForPrintings = buscando outras edições…
NoCatalogOnlyThis = Não foi possível carregar outras edições. Exibindo a edição de referência.
ReferencePrinting = Edição de referência
AllSets = Todos
FinishPlain = Normal
FinishFoil = Foil
FinishEtched = Etched
AddPrinting = Adicionar
CountInZone = { $count } em { $zone }
ZoneDeck = deck
ZoneSideboard = sideboard
NoArtForPrinting = sem arte para esta edição
NoRulesText = sem texto de regras – este gateway não tem catálogo de cards
NotAsPrinted = { $coverage } – este card não funcionará como impresso
AddToDeck = + deck
AddToSideboard = + sideboard
MoveToSideboard = → sideboard
MoveToDeck = → deck
RemoveCard = remover
IsCommander = comandante ✓
SetCommander = definir como comandante
HeldInDeck = { $count } no deck
HeldInSideboard = { $count } no sideboard
HeldInBoth = { $count } no deck, { $sideboard } no sideboard
CoverageGenerated = não testado
CoveragePartial = parcial
CoverageStub = incompleto
TabMain = Principal { $count }
TabSide = Sideboard { $count }
EmptyTheDeck = Esvaziar deck
DroppedCards = removido: { $card }
TooManyLines = No máximo { $count } cards diferentes por lista.
TooManyCards = No máximo { $count } cards em cada lista.
CardGoneFromPool = { $card } não está mais no catálogo.
CommanderNoLongerEligible = { $card } não pode mais ser comandante – este deck será salvo sem comandante.
ThinOnLands =
    { $count ->
        [one] { $count } terreno em { $total } cards é pouco para esta curva.
       *[other] { $count } terrenos em { $total } cards são poucos para esta curva.
    }
ShakyCards =
    { $count ->
        [one] { $count } card ainda não está totalmente implementado e não funcionará como impresso: { $names }.
       *[other] { $count } cards ainda não estão totalmente implementados e não funcionarão como impressos: { $names }.
    }
CardUnderneath = EMBAIXO
CardAttached = ANEXADO
WaitingForPlayer = Aguardando { $player }
WaitingForPlayers = Aguardando { $count } jogadores
WaitingForHeldSeat = Aguardando a casa – { $player } está ausente
DeclinePayment = Não pagar
DeclinePaymentCast = Não pagar – a mágica volta
DeclinePact = Não pagar – você perde o jogo
AiSaidHead = { $player } pensa
AiSaidThinking = Raciocínio: { $thought }
AiSaidChose = Escolheu: { $choice }
AiSaidCost =
    { $count ->
        [one] { $count } token, { $seconds } s
       *[other] { $count } tokens, { $seconds } s
    }
MaskChoose = Escolha uma criatura para conjurar com a face voltada para baixo (X = { $x }) ou recuse
MaskReceipt = Pagamento de mana efetivo: { $mana }; custos fixos de ativação: { $fixed_cost }
CommandChoose = Escolha o card que este jogador deve jogar se puder
ConfirmFaceDown = Conjurar com a face para baixo
DeclineCast = Recusar conjuração
TextReplacementSummary = Troca de palavra: { $from } → { $to }
TextOldWord = Palavra antiga
TextNewWord = Palavra nova
RequiredManaProgress =
    { $count ->
        [one] Obrigatório – { $count } ativação concluída
       *[other] Obrigatório – { $count } ativações concluídas
    }
DecidingFor = Você decide por { $player }
ForPlayer = Para { $player }: { $question }
ControlTakesYourTurn = { $player } controla seu turno
ControlDecidesForYou = { $player } decide por você
ControlDecidesForOther = { $controller } decide por { $player }
ControlUnderYours = Controlado
ControlUnderYoursShown = Exibido
