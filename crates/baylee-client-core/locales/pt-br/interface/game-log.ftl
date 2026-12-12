LogReturned = { $player } voltou
LogLandPlayedYou = { $you_subject } jogou { $land }{ $from }
LogLandPlayed = { $player } jogou { $land }{ $from }
LogCastYou = { $you_subject } conjurou { $spell }{ $from }
LogCast = { $player } conjurou { $spell }{ $from }
LogAbilityYou = { $you_subject } colocou uma habilidade de { $source } na pilha
LogAbility = { $player } colocou uma habilidade de { $source } na pilha
LogActivatedYou = { $you_subject } ativou { $source }
LogActivated = { $player } ativou { $source }
LogTriggeredYou = { $source } foi desencadeado para { $you_object }
LogTriggered = { $source } foi desencadeado para { $player }
LogLifeNowPoints =
    { $count ->
        [one] agora com { $life } de vida (antes { $before })
       *[other] agora com { $life } de vida (antes { $before })
    }
LogCountered = { $spell } foi anulada
LogDidNotResolve = { $object } não resolveu
LogAbilityDidNotResolve = Uma habilidade de { $object } não resolveu
LogDrewYou = { $you_subject } comprou { $cards }
LogDrew = { $player } comprou { $cards }
LogDrewCardsYou =
    { $count ->
        [one] { $you_subject } comprou { $count } card
       *[other] { $you_subject } comprou { $count } cards
    }
LogDrewCards =
    { $count ->
        [one] { $player } comprou { $count } card
       *[other] { $player } comprou { $count } cards
    }
LogDiscardedYou = { $you_subject } descartou { $card }
LogDiscarded = { $player } descartou { $card }
LogMovedShuffled = { $object } foi embaralhado { $from } { $to }
LogOntoLibraryTopYou = no topo do seu grimório
LogOntoLibraryTop = no topo do grimório de { $player }
LogOntoLibraryBottomYou = no fundo do seu grimório
LogOntoLibraryBottom = no fundo do grimório de { $player }
LogIntoLibraryAtYou = posição { $position } a partir do topo do seu grimório
LogIntoLibraryAt = posição { $position } a partir do topo do grimório de { $player }
LogFromOwnHand = da mão desse jogador
LogFromOwnLibrary = do grimório desse jogador
LogFromOwnGraveyard = do cemitério desse jogador
LogYouSubject = você
LogYouObject = você
LogYouIndirect = você
LogLostEmptyDrawYou = { $you_subject } tentou comprar de um grimório vazio
LogLostPoisonYou = { $you_subject } tinha dez ou mais marcadores de veneno
LogLostCommanderDamageYou = { $you_subject } sofreu 21 ou mais de dano de combate de um comandante
LogLostConcededYou = { $you_subject } concedeu
LogLostEffectYou = Um efeito fez { $you_object } perder
LogMoved = { $object } moveu-se { $from } { $to }
LogFromLibraryYou = do seu grimório
LogFromLibrary = do grimório de { $player }
LogFromHandYou = da sua mão
LogFromHand = da mão de { $player }
LogFromGraveyardYou = do seu cemitério
LogFromGraveyard = do cemitério de { $player }
LogFromBattlefield = do campo de batalha
LogFromExile = do exílio
LogFromCommand = da zona de comando
LogIntoLibraryYou = para seu grimório
LogIntoLibrary = para o grimório de { $player }
LogIntoHandYou = para sua mão
LogIntoHand = para a mão de { $player }
LogIntoGraveyardYou = para seu cemitério
LogIntoGraveyard = para o cemitério de { $player }
LogIntoBattlefield = para o campo de batalha
LogIntoExile = para o exílio
LogIntoCommand = para a zona de comando
LogCreatedYou = { $you_subject } criou { $token }
LogCreated = { $player } criou { $token }
LogCombatDamageYou = { $source } causou { $amount } de dano de combate a { $you_indirect }
LogDamageYou = { $source } causou { $amount } de dano a { $you_indirect }
LogCombatDamage = { $source } causou { $amount } de dano de combate a { $recipient }
LogDamage = { $source } causou { $amount } de dano a { $recipient }
LogDamageUnsourcedYou = { $you_subject } sofreu { $amount } de dano
LogDamageUnsourced = { $recipient } sofreu { $amount } de dano
LogLifePointsYou =
    { $count ->
        [one] { $you_subject } passou a { $life } de vida (antes { $before })
       *[other] { $you_subject } passou a { $life } de vida (antes { $before })
    }
LogLifePoints =
    { $count ->
        [one] { $player } passou a { $life } de vida (antes { $before })
       *[other] { $player } passou a { $life } de vida (antes { $before })
    }
LogPlayerCountersYou = { $you_subject } passou a { $count } { $counter } (antes { $before })
LogPlayerCounters = { $player } passou a { $count } { $counter } (antes { $before })
LogCountersGot = { $object } recebeu { $count } { $counter }
LogCounters = { $object } passou a { $count } { $counter } (antes { $before })
LogCountersPlus =
    { $count ->
        [one] marcador +{ $power }/+{ $toughness }
       *[other] marcadores +{ $power }/+{ $toughness }
    }
LogCountersMinus =
    { $count ->
        [one] marcador -{ $power }/-{ $toughness }
       *[other] marcadores -{ $power }/-{ $toughness }
    }
LogCountersLoyalty =
    { $count ->
        [one] marcador de lealdade
       *[other] marcadores de lealdade
    }
LogCountersBore =
    { $count ->
        [one] marcador de perfuração
       *[other] marcadores de perfuração
    }
LogCountersShield =
    { $count ->
        [one] marcador de escudo
       *[other] marcadores de escudo
    }
LogCountersDefense =
    { $count ->
        [one] marcador de defesa
       *[other] marcadores de defesa
    }
LogCountersLore =
    { $count ->
        [one] marcador de conhecimento
       *[other] marcadores de conhecimento
    }
LogCountersTime =
    { $count ->
        [one] marcador temporal
       *[other] marcadores temporais
    }
LogCountersAge =
    { $count ->
        [one] marcador de idade
       *[other] marcadores de idade
    }
LogCountersCharge =
    { $count ->
        [one] marcador de carga
       *[other] marcadores de carga
    }
LogCountersPoison =
    { $count ->
        [one] marcador de veneno
       *[other] marcadores de veneno
    }
LogCountersEnergy =
    { $count ->
        [one] marcador de energia
       *[other] marcadores de energia
    }
LogCountersRad =
    { $count ->
        [one] marcador de radiação
       *[other] marcadores de radiação
    }
LogCountersFlying =
    { $count ->
        [one] marcador de voar
       *[other] marcadores de voar
    }
LogCountersShadow =
    { $count ->
        [one] marcador de sombra
       *[other] marcadores de sombra
    }
LogCountersIndestructible =
    { $count ->
        [one] marcador de indestrutível
       *[other] marcadores de indestrutível
    }
LogCountersFirstStrike =
    { $count ->
        [one] marcador de iniciativa
       *[other] marcadores de iniciativa
    }
LogCountersDoubleStrike =
    { $count ->
        [one] marcador de golpe duplo
       *[other] marcadores de golpe duplo
    }
LogCountersHaste =
    { $count ->
        [one] marcador de ímpeto
       *[other] marcadores de ímpeto
    }
LogCountersHexproof =
    { $count ->
        [one] marcador de resistência à magia
       *[other] marcadores de resistência à magia
    }
LogCountersMenace =
    { $count ->
        [one] marcador de ameaçar
       *[other] marcadores de ameaçar
    }
LogCountersReach =
    { $count ->
        [one] marcador de alcance
       *[other] marcadores de alcance
    }
LogCountersTrample =
    { $count ->
        [one] marcador de atropelar
       *[other] marcadores de atropelar
    }
LogCountersVigilance =
    { $count ->
        [one] marcador de vigilância
       *[other] marcadores de vigilância
    }
LogCountersHone =
    { $count ->
        [one] marcador de afiação
       *[other] marcadores de afiação
    }
LogCountersLifelink =
    { $count ->
        [one] marcador de vínculo com a vida
       *[other] marcadores de vínculo com a vida
    }
LogCountersDeathtouch =
    { $count ->
        [one] marcador de toque mortífero
       *[other] marcadores de toque mortífero
    }
LogCountersLevel =
    { $count ->
        [one] marcador de nível
       *[other] marcadores de nível
    }
