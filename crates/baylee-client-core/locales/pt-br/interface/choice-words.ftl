OptionTogether = { $first }, { $second }
OptionLoses = Perde { $ability }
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
AbilityHexproof = resistência à magia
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
OptionBaseSize = Poder e resistência básicos { $power }/{ $toughness }
OptionBasePower = Poder básico { $power }
OptionBaseToughness = Resistência básica { $toughness }
OptionTap = Virar
OptionUntap = Desvirar
OptionPutCounters = Colocar { $count } { $counter }
OptionRemoveCounters = Remover { $count } { $counter }
OptionDestroyEnchantments = Destruir todos os encantamentos
OptionDestroyNonwhiteEnchantments = Destruir todos os encantamentos que não sejam brancos
OptionDestroyLands = Destruir todos os terrenos
OptionDestroyCreatures = Destruir todas as criaturas
OptionDestroyGreenCreatures = Destruir todas as criaturas verdes
OptionDestroyWhiteCreatures = Destruir todas as criaturas brancas
OptionDamageAttackers = { $amount } de dano a cada criatura atacante
OptionDamageBlockers = { $amount } de dano a cada criatura bloqueadora
OptionColorWord = Mudar uma palavra de cor
OptionLandTypeWord = Mudar um tipo de terreno básico
OptionToBattlefield = Devolver ao campo de batalha
OptionToHand = Devolver para a mão do dono
OptionToLibraryTop = Colocar no topo do grimório do dono
OptionToLibraryBottom = Colocar no fundo do grimório do dono
OptionCreateToken = Criar uma ficha de { $token }
OptionEnergy = Receber { $amount } de energia
OptionPlayExiled = Você pode jogar o card exilado neste turno
OptionRevealLand = Revelar cards até um card de terreno
OptionRevealNonland = Revelar cards até um card que não seja de terreno
OptionSacrificeLand = Sacrificar um terreno
OptionSacrificeFood = Sacrificar uma Comida
OptionSacrificeNonland = Sacrificar uma permanente que não seja terreno
OptionSacrificeOtherNonland = Sacrificar outra permanente que não seja terreno
OptionDiscardCreature = Descartar um card de criatura
OptionDiscardNonland = Descartar um card que não seja de terreno
OptionLoseLife = Perder { $amount } de vida
OptionTakeDamage = Sofrer { $amount } de dano
OptionPayNothing = Não pagar nada
OptionErupt = Sacrificá-la: dano igual aos seus { $counter } a cada criatura sem voar e a cada jogador
OptionSacrificeSelf = Sacrificar
# Arguments: count
OptionHandToTop =
    { $count ->
        [one] Colocar um card da sua mão no topo do seu grimório
       *[other] Colocar { $count } cards da sua mão no topo do seu grimório
    }
# Arguments: count
OptionHandToBottom =
    { $count ->
        [one] Colocar um card da sua mão no fundo do seu grimório
       *[other] Colocar { $count } cards da sua mão no fundo do seu grimório
    }
# Counters something enters with: "1 menace counter".
# Arguments: count, counter
OptionWithCounters = { $count } { $counter }
