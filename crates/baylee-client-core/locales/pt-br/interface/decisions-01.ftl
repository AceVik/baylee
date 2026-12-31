NounArmiesToAmass =
    { $count ->
        [one] Exército para arregimentar
       *[other] Exércitos para arregimentar
    }
EnterTappedForCounters = Entrar virado e receber { $count } { $counter }?
RevealToEnterUntapped = Revelar um destes cards da sua mão para que o terreno entre desvirado?
RevealNothing = Não revelar nada
ChooseEntryOrder = Os efeitos de substituição da entrada de qual permanente serão aplicados primeiro?
ChooseEntryReplacement = Qual efeito de substituição de entrada será aplicado agora?
ChooseDredge = Dragagem de um card em vez de comprar? Escolha um do cemitério ou confirme sem selecionar para comprar.
ChooseDrawReplacement = Qual efeito de substituição será aplicado a esta compra agora?
ChooseLifeGainReplacement = Qual efeito de substituição será aplicado a este ganho de vida?
CastYourVote = Vote: escolha uma opção.
VotesSoFar = Votos até agora: { $ballots }
BallotFor = { $voter } em { $choice }
ChoicesSoFar = Escolhas até agora: { $choices }
ChoiceToSacrifice = { $player } sacrifica { $object }
ChoiceToDiscard = { $player } descarta { $object }
ChoiceToDestroy = { $player } destrói { $object }
ChoiceToReturn = { $player } devolve { $object }
SacrificeToEnter =
    { $count ->
        [one] Sacrificar { $count } permanente elegível para este card entrar?
       *[other] Sacrificar { $count } permanentes elegíveis para este card entrar?
    }
ChooseSacrificeCount = Quantas permanentes você sacrificará? ({ $min }–{ $max })
ChooseEnergyPayment =
    Pague energia ({ $min }–{ $max }); até { $count } { $count ->
        [one] permanente virada
       *[other] permanentes viradas
    } podem receber marcadores
NounTappedForCounters =
    { $count ->
        [one] permanente virada para receber um marcador
       *[other] permanentes viradas para receber um marcador
    }
NounForTimeCounter =
    { $count ->
        [one] permanente ou card para receber mais um marcador de tempo
       *[other] permanentes ou cards para receber mais um marcador de tempo
    }
ChooseCounterKind = Escolha um tipo de marcador
LogCountersStun =
    { $count ->
        [one] marcador de atordoamento
       *[other] marcadores de atordoamento
    }
LogCountersFinality =
    { $count ->
        [one] marcador de finalidade
       *[other] marcadores de finalidade
    }
ChooseCommander = Escolher / substituir
ChoosePartner = + Parceiro
ChooseDeck = Escolha um deck
ChooseDeckToBegin = Abra uma mesa e escolha seu deck na sala. Amigos podem entrar pela busca de mesas.
ChooseGateway = Escolha seu gateway
ChooseGatewayFirst = Selecione um gateway para entrar ou se cadastrar.
LibraryReadFailed = Não foi possível ler a resposta da biblioteca. Tente novamente.
ChoosePrintShort = Arte
LibraryEmpty = Ainda não há decks publicados. Você pode criar o seu.
LibraryLoading = Carregando sua biblioteca…
LibraryRetry = Tentar novamente
LibraryBack = Voltar
LibraryMain = Deck principal
LibrarySide = Sideboard
LibraryCommanders = Comandantes
LibraryCounts =
    { $count ->
        [one] { $count } card · { $sideboard } no sideboard
       *[other] { $count } cards · { $sideboard } no sideboard
    }
ChooseNewPassword = Escolha uma nova senha
HandingOver = transferindo a sala…
RemovingPlayer = liberando o lugar…
CombatShareTitle = Atribuir dano de combate
CombatShareRecipient = Criatura que recebe dano
CombatShareConfirm = Atribuir este dano
CombatShareProgress = Destinatário { $current } de { $total }
CombatSharePool = { $amount } de dano disponível
CombatShareRemaining = { $amount } de dano restante após isto
CombatShareMinimum = Mínimo · { $amount }
CombatShareLethal = Letal · { $amount }
CombatShareAll = Todo · { $amount }
CombatShareTrampleTarget = Atropelar → { $target }
CombatShareTrampleExact = { $amount } de dano chega a este alvo
CombatShareTramplePending = O excesso passa depois que todos os bloqueadores recebem dano letal
CombatShareTrampleBlocked = Esta atribuição impede o dano de atropelar
CastFirstQuestion = Conjurar { $spell }: { $question } – pago depois
ChooseMutatePosition = Escolha como mesclar
ChooseSpellEnding = Para onde vai a mágica?
SpellEndingHand = De volta à sua mão (recapitular)
SpellEndingRebound = Exile-a, conjure sem pagar na próxima manutenção (ressalto)
SpellEndingAdventure = Exile-a, em uma aventura
SpellEndingOmen = Embaralhe-a no grimório do dono (presságio)
SpellEndingExile = Exile-a
ChooseDungeon = Escolha uma masmorra
ChooseDungeonRoom = Escolha a próxima sala
PayOrPass = Você deve mana. Escolha um terreno para incluí-lo ou removê-lo; nada é virado até você pagar.
PayGo = Pagar
PayCostHint = Símbolos preenchidos estão pagos, círculos ainda estão abertos. Escolha uma fonte na mesa para incluí-la ou removê-la; nada é virado até você pagar.
PayCancelHint = Cancelar
PaySpareHint = { $spare } a mais que o necessário: o mana excedente fica na reserva
PayResetHint = Restaurar sugestão
PaymentShort = Mana insuficiente: nenhuma fonte resta para os símbolos abertos.
ChooseTextReplacement = Escolha a palavra antiga e sua substituta
ChooseRequiredMana = Escolha uma habilidade de mana de terreno
ChooseManaPayment = Quanto mana você pagará? ({ $min }–{ $max }; previne até { $amount } de dano)
ChooseVariableMana = Quanto mana você pagará? ({ $min }–{ $max })
ChooseVariableEnergy = Quanta energia você pagará? ({ $min }–{ $max })
ChooseVariableLife = Quanta vida você pagará? ({ $min }–{ $max })
ChooseDamageSource = Escolha uma fonte de dano
LogFromStack = da pilha
LogIntoStack = para a pilha
ChooseDamageEffect = Escolha qual efeito modifica o dano agora
SacrificeForPlayer = { $player } sacrifica as permanentes escolhidas. { $selection }
AttackAim = Alvo: { $defender } · { $count } atribuídos
AttackRemaining = Atacar com todos os restantes → { $defender }
AttackWithdrawAll = Retirar todos os atacantes
AttackListHide = Ocultar lista ▾
AttackListShow = Mostrar lista ({ $count }) ▸
AttackSend = Atacar: { $card } → { $defender }
AttackWithdraw = Retirar: { $card } → { $defender }
AttackDraftHint = Escolha um defensor e depois criaturas. Retire um atacante aqui para atribuí-lo novamente. Confirme quando estiver pronto.
AttackPage = Página { $page } de { $total }
BlockDraftHint = Escolha um atacante e depois as criaturas que o bloqueiam. Escolha um bloqueador novamente para retirá-lo. Confirme quando estiver pronto.
BlockAim = Atacante: { $attacker } · { $count } bloqueando
BlockSend = Bloquear: { $blocker } → { $attacker }
BlockWithdraw = Retirar: { $blocker } → { $attacker }
NounCards =
    { $count ->
        [one] card
       *[other] cards
    }
NounTargets =
    { $count ->
        [one] alvo
       *[other] alvos
    }
NounCardsFromLibrary =
    { $count ->
        [one] card do seu grimório
       *[other] cards do seu grimório
    }
NounCardsFromLibraryOrGraveyard =
    { $count ->
        [one] card do seu grimório ou cemitério
       *[other] cards do seu grimório ou cemitério
    }
NounCardsFromLibraryTappedAndHand =
    { $count ->
        [one] card do seu grimório (entra virado)
       *[other] cards do seu grimório (1º no campo de batalha virado, 2º na sua mão)
    }
NounCardsToTop =
    { $count ->
        [one] card para colocar no topo do grimório
       *[other] cards para colocar no topo do grimório
    }

ChoiceToGiveControl = { $player } cede o controle de { $object }
