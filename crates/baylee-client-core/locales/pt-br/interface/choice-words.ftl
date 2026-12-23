OptionTogether = { $first }, { $second }
OptionLoses = perde: { $ability }
AbilityBanding = formar bandos
AbilityFlying = voar
AbilityFirstStrike = iniciativa
AbilityDoubleStrike = golpe duplo
AbilityTrample = atropelar
AbilityHaste = ímpeto
AbilityVigilance = vigilância
AbilityLifelink = vínculo com a vida
AbilityDeathtouch = toque mortífero
AbilityMenace = ameaçar
AbilityReach = alcance
AbilityHexproof = resistência a magia
AbilityIndestructible = indestrutível
AbilityShadow = sombra
AbilitySwampwalk = travessia de pântano
AbilityDefender = defensor
AbilityRampage = fúria { $amount }
AbilityProtectionWhite = proteção contra o branco
AbilityProtectionBlue = proteção contra o azul
AbilityProtectionBlack = proteção contra o preto
AbilityProtectionRed = proteção contra o vermelho
AbilityProtectionGreen = proteção contra o verde
AbilityProtectionArtifacts = proteção contra artefatos
AbilityProtectionColorless = proteção contra incolor
AbilityProtectionChosen = proteção contra a cor de sua escolha
OptionBaseSize = poder e resistência básicos { $power }/{ $toughness }
OptionBasePower = poder básico { $power }
OptionBaseToughness = resistência básica { $toughness }
OptionTap = virar
OptionUntap = desvirar
OptionPutCounters = colocar { $count } { $counter } no alvo
OptionPutCountersHere = colocar { $count } { $counter } nesta permanente
OptionRemoveCounters = remover { $count } { $counter } desta permanente
OptionDestroyEnchantments = destruir todos os encantamentos
OptionDestroyNonwhiteEnchantments = destruir todos os encantamentos que não sejam brancos
OptionDestroyLands = destruir todos os terrenos
OptionDestroyCreatures = destruir todas as criaturas
OptionDestroyGreenCreatures = destruir todas as criaturas verdes
OptionDestroyWhiteCreatures = destruir todas as criaturas brancas
OptionDestroyOddCreatures = destruir todas as criaturas com valor de mana ímpar
OptionDestroyEvenCreatures = destruir todas as criaturas com valor de mana par
OptionDestroyOtherOddCreatures = destruir todas as outras criaturas com valor de mana ímpar
OptionDestroyOtherEvenCreatures = destruir todas as outras criaturas com valor de mana par
OptionExileOddCreatures = exilar todas as criaturas com valor de mana ímpar
OptionExileEvenCreatures = exilar todas as criaturas com valor de mana par
ReselectCreature = Qual criatura deve atacar outra coisa? Escolha uma, ou nenhuma para deixar as demais como estão.
ReselectAttacked = O que ela deve atacar em vez disso? Escolha um destes, ou nenhum para que ela ataque o jogador.
OptionDamageAttackers = { $count } de dano a cada criatura atacante
OptionDamageBlockers = { $count } de dano a cada criatura bloqueadora
OptionColorWord = mudar uma palavra de cor
OptionLandTypeWord = mudar um tipo de terreno básico
OptionToBattlefield = devolver ao campo de batalha
OptionToHand = devolver para a mão do dono
OptionToLibraryTop = colocar no topo do grimório do dono
OptionToLibraryBottom = colocar no fundo do grimório do dono
OptionCreateToken = criar uma ficha de { $token }
OptionScry = vidência { $amount }
OptionEnergy =
    { $count ->
        [one] receber { $count } marcador de energia
       *[other] receber { $count } marcadores de energia
    }
OptionPlayExiled = poder jogar o card exilado neste turno
OptionRevealLand = revelar cards até revelar um card de terreno
OptionRevealNonland = revelar cards até revelar um card que não seja de terreno
OptionSacrificeLand = Sacrificar um terreno
OptionSacrificeFood = Sacrificar uma Comida
OptionSacrificeNonland = Sacrificar uma permanente que não seja terreno
OptionSacrificeOtherNonland = Sacrificar outra permanente que não seja terreno
OptionDiscardCreature = Descartar um card de criatura
OptionDiscardNonland = Descartar um card que não seja de terreno
OptionSacrificePermanent = sacrificar uma permanente
OptionDiscard =
    { $count ->
        [one] descartar um card
       *[other] descartar { $count } cards
    }
OptionDiscardRandom =
    { $count ->
        [one] descartar um card aleatoriamente
       *[other] descartar { $count } cards aleatoriamente
    }
OptionPayLife =
    { $count ->
        [one] pagar { $count } ponto de vida
       *[other] pagar { $count } pontos de vida
    }
OptionLoseLife =
    { $count ->
        [one] perder { $count } ponto de vida
       *[other] perder { $count } pontos de vida
    }
OptionTakeDamage = sofrer { $count } de dano
OptionControllerDraws =
    { $count ->
        [one] não pagar nada: o controlador dela compra um card
       *[other] não pagar nada: o controlador dela compra { $count } cards
    }
OptionErupt = sacrificá-la: 1 de dano por { $counter } a cada jogador e a cada criatura sem voar
OptionSacrificeSelf = sacrificar
OptionHandToTop =
    { $count ->
        [one] colocar um card da sua mão no topo do seu grimório
       *[other] colocar { $count } cards da sua mão no topo do seu grimório
    }
OptionHandToBottom =
    { $count ->
        [one] colocar um card da sua mão no fundo do seu grimório
       *[other] colocar { $count } cards da sua mão no fundo do seu grimório
    }
OptionWithCounters = { $count } { $counter }
OptionNothing = não fazer nada
OptionExileHand = exilar sua mão
OptionDiscardHand = descartar sua mão
OptionShuffleHandGraveyard = embaralhar sua mão e seu cemitério no seu grimório
OptionDraw =
    { $count ->
        [one] comprar um card
       *[other] comprar { $count } cards
    }
OptionDrawPerEnergy = comprar um card para cada energia paga
OptionDrawCommander = comprar cards iguais ao maior valor de mana do seu comandante
SideKhans = Khans
SideDragons = Dragões
SideAbzan = Abzan
SideJeskai = Jeskai
SideMardu = Mardu
SideSultai = Sultai
SideTemur = Temur
SideWar = Guerra
SidePeace = Paz
SideMoney = Dinheiro
SideFriends = Amigos
SideSecrets = Segredos
SideFame = Fama
SideFortune = Fortuna
SideSilence = Silêncio
SideSnitch = Delação
SideBelieve = Acreditar
SideDoubt = Duvidar
SideNcr = RNC
SideLegion = Legião
