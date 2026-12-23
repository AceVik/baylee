NounCardsToHand =
    { $count ->
        [one] card para colocar na sua mão
       *[other] cards para colocar na sua mão
    }
NounCardsToHandOf =
    { $count ->
        [one] card para colocar na mão de { $player }
       *[other] cards para colocar na mão de { $player }
    }
NounCardsToBottom =
    { $count ->
        [one] card para colocar no fundo do seu grimório
       *[other] cards para colocar no fundo do seu grimório
    }
NounCardsFromLibraryOf =
    { $count ->
        [one] card do grimório de { $player }
       *[other] cards do grimório de { $player }
    }
NounCardsFromLibraryOrGraveyardOf =
    { $count ->
        [one] card do grimório ou cemitério de { $player }
       *[other] cards do grimório ou cemitério de { $player }
    }
NounCardsToTopOf =
    { $count ->
        [one] card para colocar no topo do grimório de { $player }
       *[other] cards para colocar no topo do grimório de { $player }
    }
NounCardsToBottomOf =
    { $count ->
        [one] card para colocar no fundo do grimório de { $player }
       *[other] cards para colocar no fundo do grimório de { $player }
    }
NounCardsToPlay =
    { $count ->
        [one] card que você pode jogar neste turno
       *[other] cards que você pode jogar neste turno
    }
NounCardsToBattlefield =
    { $count ->
        [one] card para colocar no campo de batalha
       *[other] cards para colocar no campo de batalha
    }
NounCardsToGraveyard =
    { $count ->
        [one] card para colocar no cemitério de seu dono
       *[other] cards para colocar no cemitério de seus donos
    }
NounCardsForFirstPile =
    { $count ->
        [one] card para o primeiro montão (o resto vai para o segundo)
       *[other] cards para o primeiro montão (o resto vai para o segundo)
    }
NounCardsFromGraveyard =
    { $count ->
        [one] card do seu cemitério, ou nenhum para procurar no grimório
       *[other] cards do seu cemitério, ou nenhum para procurar no grimório
    }
NounCardsOutside =
    { $count ->
        [one] card de fora do jogo
       *[other] cards de fora do jogo
    }
NounPermanentsToSacrifice =
    { $count ->
        [one] permanente para sacrificar
       *[other] permanentes para sacrificar
    }
NounLandsToRemoveCounters =
    { $count ->
        [one] terreno do qual remover marcadores
       *[other] terrenos dos quais remover marcadores
    }
NounLandsToKeep =
    { $count ->
        [one] terreno para manter
       *[other] terrenos para manter
    }
NounCreaturesToKeep =
    { $count ->
        [one] criatura para manter
       *[other] criaturas para manter
    }
NounPermanentsToKeep =
    { $count ->
        [one] permanente para manter
       *[other] permanentes para manter
    }
NounCardsToKeep =
    { $count ->
        [one] card da mão para manter
       *[other] cards da mão para manter
    }
NounCardsToDiscard =
    { $count ->
        [one] card para descartar
       *[other] cards para descartar
    }
NounPermanentsToTap =
    { $count ->
        [one] permanente desvirada para virar
       *[other] permanentes desviradas para virar
    }
NounPermanentsToReturn =
    { $count ->
        [one] permanente para devolver à mão de seu dono
       *[other] permanentes para devolver às mãos de seus donos
    }
NounCardsToExile =
    { $count ->
        [one] card para exilar do seu cemitério
       *[other] cards para exilar do seu cemitério
    }
NounPermanentsToRemoveCounter =
    { $count ->
        [one] permanente da qual remover um marcador
       *[other] permanentes das quais remover marcadores
    }
NounPermanentsToLeaveTapped =
    { $count ->
        [one] permanente para deixar virada
       *[other] permanentes para deixar viradas
    }
NounNewHostsFor =
    { $count ->
        [one] objeto para { $aura } encantar
       *[other] objetos para { $aura } encantar
    }
NounTheAura = a Aura
NounPermanentsToCopy =
    { $count ->
        [one] permanente para copiar
       *[other] permanentes para copiar
    }
NounPermanentsToUntap =
    { $count ->
        [one] permanente para desvirar
       *[other] permanentes para desvirar
    }
NounDiscardsToReveal =
    { $count ->
        [one] card descartado para revelar com Nephalia Academy (os demais permanecem ocultos)
       *[other] cards descartados para revelar com Nephalia Academy (os demais permanecem ocultos)
    }
NounCardsToReveal =
    { $count ->
        [one] card para revelar
       *[other] cards para revelar
    }
NounCardsToAmplify =
    { $count ->
        [one] card para revelar para amplificar
       *[other] cards para revelar para amplificar
    }
NounCreaturesToDevour =
    { $count ->
        [one] criatura para devorar
       *[other] criaturas para devorar
    }
NounCardsToManifest =
    { $count ->
        [one] card para manifestar
       *[other] cards para manifestar
    }
NounCreaturesForRingBearer =
    { $count ->
        [one] criatura como seu Portador do Anel
       *[other] criaturas como seu Portador do Anel
    }
NounCardsToSplice =
    { $count ->
        [one] card para emendar
       *[other] cards para emendar
    }
NounCreatureForCipher =
    { $count ->
        [one] criatura para codificar
       *[other] criaturas para codificar
    }
NounPermanentToChampion =
    { $count ->
        [one] permanente para campeonar
       *[other] permanentes para campeonar
    }
NounAttackersToBand =
    { $count ->
        [one] atacante para entrar no bando
       *[other] atacantes para entrar no bando
    }
NounCreaturesForPile =
    { $count ->
        [one] criatura para este montão
       *[other] criaturas para este montão
    }
NounCreaturesForPileOf =
    { $count ->
        [one] criatura para o montão { $pile } de { $total } (cada montão bloqueia um atacante escolhido aleatoriamente)
       *[other] criaturas para o montão { $pile } de { $total } (cada montão bloqueia um atacante escolhido aleatoriamente)
    }
NounCreaturesForLeft =
    { $count ->
        [one] criatura para o montão “esquerdo” (o resto vai para a direita)
       *[other] criaturas para o montão “esquerdo” (o resto vai para a direita)
    }
ChooseRiverLabel = Escolha “esquerdo” (primeiro) ou “direito”: somente esse montão e criaturas com voar podem bloqueá-lo
ChooseRiverLabelFor = { $attacker }: escolha “esquerdo” ou “direito”; somente esse montão e criaturas com voar podem bloqueá-lo
NounAttackersToBlock =
    { $count ->
        [one] atacante para bloquear
       *[other] atacantes para bloquear
    }
NounAttackersForBlocker =
    { $count ->
        [one] atacante para { $blocker } bloquear
       *[other] atacantes para { $blocker } bloquear
    }
NounAttackersToBandWith =
    { $count ->
        [one] atacante para formar bando com { $leader }
       *[other] atacantes para formar bando com { $leader }
    }
ChooseUpTo = Escolha até { $count } { $noun }
ChooseNewTarget = Escolha um novo alvo
ChooseNewTargetOrKeep = Escolha um novo alvo ou mantenha este sem selecionar outro
TargetBeforeZoneChange = antes de mudar de zona
TargetReturnedHint = Para escolher um card devolvido como alvo, selecione-o novamente abaixo.
ChooseExactlyOrNoTaps =
    { $count ->
        [one] Escolha exatamente { $count } permanente para virar, ou nenhuma
       *[other] Escolha exatamente { $count } permanentes para virar, ou nenhuma
    }
ChooseExactly = Escolha { $count } { $noun }
ChooseBetween = Escolha { $min }–{ $max } { $noun }
ChooseCreatureType = Escolha um tipo de criatura
ChooseBasicLandType = Escolha um tipo de terreno básico
ChooseLandType = Escolha um tipo de terreno
ChooseCardType = Escolha um tipo de card
ChooseCardName = Escolha um nome de card
ChooseColour = Escolha uma cor
ChooseColours = Escolha a cor ou cores
ChooseCounters = Quantos { $counter }? ({ $min }–{ $max })
ChooseCountersNamed = Quantos { $counter } em { $target }? ({ $min }–{ $max })
ChooseReadAheadChapter = Ler adiante: escolha o capítulo inicial ({ $min }–{ $max })
ChooseReadAheadChapterNamed = Ler adiante para { $target }: escolha o capítulo inicial ({ $min }–{ $max })
ChooseNumberIn = Escolha um número ({ $min }–{ $max })
ChooseNumberFrom = Escolha um número ({ $min } ou mais)
CounterShare = { $counter } para o alvo { $position } de { $total }, restam { $remaining } para distribuir ({ $min }–{ $max })
CounterShareNamed = { $counter } em { $target } ({ $position } de { $total }), restam { $remaining } para distribuir ({ $min }–{ $max })
CombatDamageShare = Dano de combate à criatura { $position } de { $total }, restam { $remaining } para dividir ({ $min }–{ $max })
CombatDamageShareNamed = Dano de combate de { $source } a { $recipient } ({ $position } de { $total }), restam { $remaining } para dividir ({ $min }–{ $max })
CombatDamageTrample = – { $lethal } é letal aqui. Quando todos os bloqueadores receberem dano letal, o resto atropela até o que está sendo atacado.
StackBoughtBack = Recapitular pago: volta à mão ao resolver
StackKicked =
    { $count ->
        [one] Reforçado
       *[other] Reforçado { $count } vezes
    }
ChoosePlayer = Escolha um jogador
ChooseHowToCast = Escolha como conjurar
ChooseMode = Escolha um modo
ChooseModes = Marque os modos e conjure
ChooseCardAction = Escolha o que fazer com este card
CastNormally = Conjurar
ChoosePileForHand = Escolha um montão para sua mão; o outro vai para seu cemitério
CastModeNumber = Modo { $number }
CastBackFace = Face posterior
CastLandFace = Jogar como terreno
CastMiracle = Milagre
CastMadness = Loucura
CastFlashback = Recapitular
CastForetell = Predizer
CastPlot = Tramado
CastImpending = Iminência
CastAwaken = Despertar
CastBeamMeUp = Teletransporte-me
CastMayhem = Tumulto
CastDash = Investida
CastBlitz = Ímpeto
CastWarp = Distorção
CastSneak = Furtividade
CastEmerge = Emergir
CastFused = Fundir
CastMutate = Mutação
CastBestow = Agraciar

ChosenManaValueOfMost = (valor de mana total: { $chosen } de no máximo { $most })
ChosenPowerOfMost = (poder total: { $chosen } de no máximo { $most })
ChosenToughnessOfMost = (resistência total: { $chosen } de no máximo { $most })
