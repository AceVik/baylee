CastJumpStart = Arrancada
CastRetrace = Retraçar
ChooseFirstCostBranchAsk = Pagar a primeira opção de custo? (“Não” paga a segunda opção.)
CastEscape = Escapatória
CastLibraryTopLife = Topo do grimório: pagar { $life } de vida em vez do custo de mana
CastPermission = Usar esta permissão de conjuração
CastPermissionUnlimited = Usar uma permissão de conjuração sem restrições
LogClassLevel = { $object } chegou ao nível { $level } de classe
PayLifeOrTapped = Pagar { $amount } de vida? Caso contrário, entra virado
PayAdditionalCost = Pagar o custo adicional?
PayLife = Pagar { $amount } de vida?
PayLifeFor = Pagar { $amount } de vida por { $permanent }?
PayLifeForTheirs = Pagar { $amount } de vida por { $permanent } de { $player }?
PayTax = Pagar { "{" }{ $mana }{ "}" }?
PayMana = Pagar { $cost }?
PayManaAndLife = Pagar { $cost } e { $life } de vida?
PayPact = Pacto: pague { $cost }. Gerar mana agora? Se recusar ou terminar sem mana suficiente, você perde o jogo.
CastForMiracle = Conjurar pelo custo de milagre?
CastForMadness = Conjurar pelo custo de loucura ou colocar no cemitério?
CastWithoutPaying = Conjurar sem pagar o custo de mana?
CastPaying = Conjurar agora, pagando o custo de mana? Você gera o mana primeiro.
CastDiscovered = Você descobriu este card. Conjurá-lo sem pagar o custo de mana? (Não o coloca na sua mão.)
Attack = Atacar
Block = Bloquear
TargetingFor = Alvos de { $source }
TargetingSecond = Segunda cláusula de alvo
TargetingTotal = Escolha um alvo por vez. Só são oferecidos os que ainda cabem no total; não escolha nenhum para terminar.
TargetingExactly =
    Selecionados: { $selected }/{ $min } • { $count } { $count ->
        [one] alvo disponível
       *[other] alvos disponíveis
    }
TargetingChoices =
    Escolha { $min }–{ $max } • { $count } { $count ->
        [one] escolha válida
       *[other] escolhas válidas
    } • { $selected } selecionados
TargetingBatch = Confirmar para todos os { $count }
TargetingBatchHint = { $count } habilidades desencadeadas idênticas aguardando. Confirme uma vez ou use esta seleção para todas as { $count }.
TargetingSelected = Selecionados: { $targets }
TargetingAllSeats = Todos os jogadores
TargetingShowFrom = Mostrar os alvos de
TargetingTargets = Alvos
TargetAttacking = atacando
TargetBlocking = bloqueando
TargetTapped = virado
TargetingPage = Opções { $first }–{ $last } de { $total }. Você também pode selecionar na mesa.
CastKicked = Com reforçar
CastOptionalCost = Com custo adicional
CastOptionalFlash = Com lampejo
CastDisguise = Disfarçar – 2/2, salvaguarda { "{" }2{ "}" }
CastMorph = Metamorfose – 2/2 com a face para baixo
TurnFaceUp = Virar com a face para cima
CastPrototype = Protótipo
StackRun = Resolver pilha
StackRunTo = Resolver até a seleção
StackStopHint = Parar antes da habilidade marcada. Clique novamente para limpar.
StackSelectHint = Selecione uma entrada para parar antes dela.
StackAbilityPolicy = Para esta habilidade do card
StackAlwaysPass = Sempre passar
StackAsk = Sempre perguntar
StackAlwaysYes = Sempre sim
StackAlwaysNo = Sempre não
StackResetRules = Redefinir automação da habilidade
StackNoPolicy = Esta entrada não tem habilidade reutilizável de card.
StackPolicyHint = Alvos e pagamentos ainda exigem sua decisão.
StackRuleName = { $card } · Habilidade { $number }
StackTitle = Pilha
StackSpell = Mágica
StackAbilityBare = Habilidade
StackAbility = Habilidade · { $source }
StackMore = +{ $count } mais
CastModeWithdrawn = O mecanismo não oferece mais essa forma de conjurar
ManaPool = Reserva de mana
PayEnergy =
    { $count ->
        [one] Pagar { $count } marcador de energia?
       *[other] Pagar { $count } marcadores de energia?
    }
NounProliferatePermanents =
    { $count ->
        [one] permanente para receber mais um marcador de cada tipo
       *[other] permanentes para receber mais um marcador de cada tipo
    }
LogACard = um card
LogAFaceDownCard = um card com a face para baixo
LogAPlaneswalker = um planeswalker
LogABattle = uma batalha
StackDividedDamage = { $amount } de dano
LogAnd = { $list } e { $last }
LogYouInList = você
LogRepeated = { $line } (×{ $count })
LogTurnYou = Turno { $turn } · seu turno
LogTurn = Turno { $turn } · { $player }
LogMulliganYou = { $you_subject } fez mulligan
LogMulligan = { $player } fez mulligan
LogKeptCardsYou =
    { $count ->
        [one] { $you_subject } manteve { $count } card
       *[other] { $you_subject } manteve { $count } cards
    }
LogKeptCards =
    { $count ->
        [one] { $player } manteve { $count } card
       *[other] { $player } manteve { $count } cards
    }
LogTimedPassedYou = O tempo de { $you_subject } acabou e passou
LogTimedPassed = O tempo de { $player } acabou e passou
LogTimedKeptYou = O tempo de { $you_subject } acabou e manteve sua mão
LogTimedKept = O tempo de { $player } acabou e manteve sua mão
LogTimedNoAttackersYou = O tempo de { $you_subject } acabou e não atacou
LogTimedNoAttackers = O tempo de { $player } acabou e não atacou
LogTimedNoBlockersYou = O tempo de { $you_subject } acabou e não bloqueou
LogTimedNoBlockers = O tempo de { $player } acabou e não bloqueou
LogTimedDeclinedYou = O tempo de { $you_subject } acabou e recusou
LogTimedDeclined = O tempo de { $player } acabou e recusou
LogTimedChosenYou = O tempo de { $you_subject } acabou e a casa escolheu por { $you_object }
LogTimedChosen = O tempo de { $player } acabou e a casa escolheu por ele
LogStandInYou = { $you_subject } se ausentou e a casa assumiu seu lugar
LogStandIn = { $player } se ausentou e a casa assumiu seu lugar
LogConnectionLostYou = { $you_subject } perdeu a conexão – a mesa aguardou { $wait } antes de a casa assumir
LogConnectionLost = { $player } perdeu a conexão – aguardando { $wait } pela reconexão
LogConnectionLostPausedYou = { $you_subject } perdeu a conexão – o jogo foi pausado até a conexão voltar
LogConnectionLostPaused = { $player } perdeu a conexão – o jogo está pausado até a reconexão
LogReturnedYou = { $you_subject } voltou
