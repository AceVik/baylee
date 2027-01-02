BuybackPriceLife = pagar { $amount } de vida
BuybackPriceSacrifice =
    { $count ->
        [one] sacrificar uma permanente
       *[other] sacrificar { $count } permanentes
    }
BuybackPriceDiscard =
    { $count ->
        [one] descartar um card
       *[other] descartar { $count } cards
    }
BuybackPriceDiscardRandom =
    { $count ->
        [one] descartar um card aleatório
       *[other] descartar { $count } cards aleatórios
    }
SuspendCard = Suspender
PileRow = Montão { $pile }: { $cards }
EmptyPile = nenhum card
DifferentManaValues = Escolha alvos com valores de mana diferentes
RiotAsk = Tumulto: entrar com um marcador +1/+1? (Não concede ímpeto)
RiotAskNamed = Tumulto ({ $permanent }): entrar com um marcador +1/+1? (Não concede ímpeto)
UnleashAsk = Liberar: entrar com um marcador +1/+1? (Não pode bloquear com um marcador +1/+1)
UnleashAskNamed = Liberar ({ $permanent }): entrar com um marcador +1/+1? (Não pode bloquear com um marcador +1/+1)
HudSuspected = Suspeita
HudMonstrous = Monstruosa
HudRenowned = Renomada
HudSaddled = Selada
HudSolved = Resolvido
HudHarnessed = Dominado
HudGoaded = Atiçada
HudGoadedRule = Atiçada: ataca a cada combate, se estiver apta, e ataca um jogador que não seja quem a atiçou, se estiver apta
HudReturning = Volta sozinha
AlreadyMonstrous = Já é monstruosa: isto não faz nada
AlreadyHarnessed = Já está dominado: isto não faz nada
HudDoesNotUntap = Não desvira
OpeningHandBattlefieldAsk = Mão inicial: começar o jogo com este card no campo de batalha?
OpeningHandRevealAsk = Mão inicial: revelar este card da sua mão inicial?
HintClickHand = Escolha um card da sua mão
HintClickBoard = Escolha diretamente na mesa
HintTypeToFilter = Digite para filtrar a lista
NoAbilities = Nenhuma habilidade
LevelShort = NV { $level }
LevelLong = Nível { $level }
ClassLevel = Nível de classe { $level }
AdditionalVoteAsk = Votar mais uma vez?
SearchLibraryAsk = Procurar no grimório e depois embaralhá-lo? Escolha Não para procurar apenas no cemitério.
FilterPlaceholder = digite para buscar…
PutInOrder = Coloque em ordem
OrderGraveyard = Ordene os cards do cemitério: o primeiro fica no topo
OrderOnTop = Devolva ao topo: o primeiro será o novo card do topo
OrderOnBottom = Coloque no fundo: o último será o card do fundo
OrderOnTopOf = Devolva ao topo do grimório de { $player }: o primeiro será o novo card do topo
OrderOnBottomOf = Coloque no fundo do grimório de { $player }: o último será o card do fundo
TriggerOrderPrompt = Ordene suas habilidades desencadeadas: a primeira resolve primeiro
ScryPrompt = Vidência: mantenha os cards no topo ou coloque-os no fundo
LookAtTopOf = Grimório de { $player }: mantenha os cards no topo ou coloque-os no fundo
SurveilPrompt = Mantenha os cards no topo ou coloque-os no cemitério
DiscardToLibraryPrompt = Descarte: coloque no cemitério ou no topo do grimório
TheGameIsOver = O jogo terminou
UseManaAnyType = Usar North Star para pagar o custo de mana desta mágica com mana de qualquer tipo? Custos adicionais ainda se aplicam normalmente.
RemoveCountersInsteadOfUntapping = Remover { $count } { $counters } em vez de desvirar? Não escolhe outro efeito de substituição.
MiracleStackAbility = Milagre. Você pode conjurar o card revelado pelo custo de milagre.
SuspendCountdownStackAbility = Suspender. Remova um marcador temporal do card.
SuspendCastStackAbility = Suspender. Você pode conjurar o card do exílio sem pagar seu custo de mana.
ReboundStackAbility = Rebote. Você pode conjurar o card do exílio sem pagar seu custo de mana.
RevealForMiracle = Revelar o card comprado para milagre? Você escolhe depois se vai conjurá-lo.
RevealNamedForMiracle = Revelar { $card } para milagre? Você escolhe depois se vai conjurá-lo.
DrawOfferedBy = { $player } oferece empate. Aceitar?
CommanderToCommandZone = Colocar seu comandante na zona de comando?
ReturningCommanderToCommandZone = Colocar seu comandante na zona de comando? No exílio, ele volta sozinho ao campo de batalha.
CommanderInsteadOfHand = Seu comandante iria para sua mão. Colocá-lo na zona de comando?
CommanderInsteadOfLibrary = Seu comandante iria para seu grimório. Colocá-lo na zona de comando?
UseRegenerationShield = Usar um escudo de regeneração? Não usa a regeneração da própria permanente e mantém o escudo.
UseShieldCounter = Usar um marcador de escudo em vez de regenerar?
UseDamageClearingReplacement = Substituir a destruição removendo todo o dano marcado? Não usa outro efeito de substituição aplicável.
ReplaceDestructionBy = Substituir a destruição pelo que { $card } faz? Não usa outro efeito de substituição aplicável.
UnspentManaBy = Transformar o mana não gasto como diz { $card } em vez de perdê-lo? Não usa o outro efeito.
AttackInstead = O que ela ataca? Escolha um destes, ou nenhum para atacar o jogador.
ApplyAdditionalCountersNext =
    Aplicar { $count } { $count ->
        [one] marcador adicional
       *[other] marcadores adicionais
    } de cada tipo agora? Não aplica outro efeito de substituição primeiro.
ApplyAdditionalCountersOfKindNext = Aplicar { $count } { $kind } adicionais agora? Não aplica outro efeito de substituição primeiro.
ContinueRemovingCounters =
    Remover até { $count ->
        [one] mais um marcador
       *[other] mais { $count } marcadores
    }? Não encerra a remoção.
UseTheOptionalAbility = Esta habilidade é opcional. Usá-la?
TokenOffer = Criar { $accepted } em vez de { $declined }?
TokenOfferCopy = Escolha uma permanente para criar { $accepted } em vez de { $declined }, ou não escolha nenhuma.
TokenOfferAgain = { $question } (Se você recusar, a pergunta volta depois das outras substituições.)
TokenOfferKind =
    { $count ->
        [one] { $count } ficha de { $token }
       *[other] { $count } fichas de { $token }
    }
TokenOfferCard =
    { $count ->
        [one] { $count } cópia de { $card }
       *[other] { $count } cópias de { $card }
    }
TokenOfferChosen =
    { $count ->
        [one] { $count } cópia dela
       *[other] { $count } cópias dela
    }
TokenOfferOthers =
    { $count ->
        [one] { $count } outra ficha
       *[other] { $count } outras fichas
    }
TopOfLibraryOrBottom = Seu card vai para o grimório. No topo? (Não coloca no fundo.)
SecondFromTopOrBottom = Seu card vai para o grimório. Na segunda posição a partir do topo? (Não coloca no fundo.)
ClashPutOnBottom = Colocar o card revelado no fundo do grimório? (Não o deixa no topo.)
TakeOneOfType = Coloque até um card do tipo { $card_type } na sua mão
SkipTurnToUntap = Pular este turno para desvirar esta permanente?
GuessNamedCardInHand = Adivinhe: { $player } tem na mão um card com o nome escolhido?
RevealHandForGuessInHand = { $player } adivinhou que você tem o card nomeado na mão. Revelar sua mão? (Se estiver errado, você compra um card.)
RevealHandForGuessNotInHand = { $player } adivinhou que você não tem o card nomeado na mão. Revelar sua mão? (Se estiver errado, você compra um card.)
YesOrNo = Sim ou não?
OfferADraw = Oferecer empate
Concede = Conceder
Watch = Assistir
StopWatching = Parar de assistir
SpectatorCount = { $count } assistindo
TableWatchOn = Espectadores permitidos
TableWatchOff = Espectadores não permitidos
StoppedWatching = Você parou de assistir
YouAreWatching = Você está assistindo
ConcedeConfirm = Conceder? Pressione novamente
ConcedeYourself = Conceder por você
ConcedeYourselfConfirm = Conceder por você? Pressione novamente
LeaveTable = Sair da mesa
LeftTheTable = Você saiu da mesa
LeaveTableConfirm = Sair? Pressione novamente
LeaveTableCost = A casa joga por você.
LeaveTableCostOffline = Este jogo termina.
LeaveTableCostTower = O duelo pausa. Você pode voltar a qualquer momento.
LeftTowerTable = Duelo da Torre pausado – você pode voltar à mesa a qualquer momento.
RevealedBy = { $player } revela
RevealedWaiting = mais { $count } por vir
RevealedHint = Aponte para um card para ampliá-lo
RevealNext = Próximo
RevealDone = Concluído
HoldingPriority = Não perguntar
HoldRelease = Perguntar novamente
ArmedPlay = Jogar este card
ArmedActivate = Ativar habilidade
ArmedSuspend = Pagar { $cost } e suspender
TraySuspended = Suspenso { $count }
ArmedSuspendNow = Suspender este card
ArmedForetell = Pagar { $cost } e predizer
ArmedForetellNow = Predizer este card
ArmedCancel = Ainda não
AimNext = Escolher alvo em seguida
DeclareNone = Nenhum
KeepHand = Manter
TakeMulligan = Mulligan

LuckOfferAsk = Mão inicial: começar o jogo com { $card } no campo de batalha com um marcador de sorte? Se fizer isso, você exila um card da sua mão.
LuckOfferYes = Ao campo de batalha, exilar um card
LuckOfferNo = Manter na mão

ExertAttacker = Exaurir esta criatura atacante? Ela não será desvirada durante sua próxima etapa de desvirar.

ExertNamedAttacker = Exaurir { $card }? Essa criatura não será desvirada durante sua próxima etapa de desvirar.

SearchAndShuffleAsk = Procurar no grimório e depois embaralhá-lo?

OrderBothEnds = Coloque cada card no topo ou no fundo de seu grimório. Ordene cada pilha de cima para baixo.
