OptionTogether = { $first }, { $second }
OptionLoses = Pierde { $ability }
AbilityBanding = formar bandas
AbilityFlying = volar
AbilityFirstStrike = dañar primero
AbilityDoubleStrike = dañar dos veces
AbilityTrample = arrollar
AbilityHaste = prisa
AbilityVigilance = vigilancia
AbilityLifelink = vínculo vital
AbilityDeathtouch = toque mortal
AbilityMenace = amenaza
AbilityReach = alcance
AbilityHexproof = antimaleficio
AbilityIndestructible = indestructible
AbilityShadow = sombra
AbilitySwampwalk = cruza pantanos
AbilityDefender = defensor
AbilityRampage = ímpetu { $amount }
AbilityProtectionWhite = protección contra blanco
AbilityProtectionBlue = protección contra azul
AbilityProtectionBlack = protección contra negro
AbilityProtectionRed = protección contra rojo
AbilityProtectionGreen = protección contra verde
AbilityProtectionArtifacts = protección contra artefactos
AbilityProtectionColorless = protección contra incoloro
AbilityProtectionChosen = protección contra el color de tu elección
OptionBaseSize = Fuerza y resistencia base { $power }/{ $toughness }
OptionBasePower = Fuerza base { $power }
OptionBaseToughness = Resistencia base { $toughness }
OptionTap = Girar
OptionUntap = Enderezar
OptionPutCounters = Poner { $count } { $counter }
OptionRemoveCounters = Quitar { $count } { $counter }
OptionDestroyEnchantments = Destruir todos los encantamientos
OptionDestroyNonwhiteEnchantments = Destruir todos los encantamientos que no sean blancos
OptionDestroyLands = Destruir todas las tierras
OptionDestroyCreatures = Destruir todas las criaturas
OptionDestroyGreenCreatures = Destruir todas las criaturas verdes
OptionDestroyWhiteCreatures = Destruir todas las criaturas blancas
OptionDamageAttackers = { $amount } de daño a cada criatura atacante
OptionDamageBlockers = { $amount } de daño a cada criatura bloqueadora
OptionColorWord = Cambiar una palabra de color
OptionLandTypeWord = Cambiar un tipo de tierra básica
OptionToBattlefield = Regresarla al campo de batalla
OptionToHand = Regresarla a la mano de su propietario
OptionToLibraryTop = Ponerla en la parte superior de la biblioteca de su propietario
OptionToLibraryBottom = Ponerla en el fondo de la biblioteca de su propietario
OptionCreateToken = Crear una ficha de { $token }
OptionEnergy = Obtener { $amount } de energía
OptionPlayExiled = Puedes jugar la carta exiliada este turno
OptionRevealLand = Mostrar cartas hasta una carta de tierra
OptionRevealNonland = Mostrar cartas hasta una carta que no sea tierra
OptionSacrificeLand = Sacrificar una tierra
OptionSacrificeFood = Sacrificar una Comida
OptionSacrificeNonland = Sacrificar un permanente que no sea tierra
OptionSacrificeOtherNonland = Sacrificar otro permanente que no sea tierra
OptionDiscardCreature = Descartar una carta de criatura
OptionDiscardNonland = Descartar una carta que no sea tierra
OptionLoseLife = Perder { $amount } vidas
OptionTakeDamage = Recibir { $amount } de daño
OptionPayNothing = No pagar nada
OptionErupt = Sacrificarla: daño igual a sus { $counter } a cada criatura sin la habilidad de volar y a cada jugador
OptionSacrificeSelf = Sacrificar
# Arguments: count
OptionHandToTop =
    { $count ->
        [one] Poner una carta de tu mano en la parte superior de tu biblioteca
       *[other] Poner { $count } cartas de tu mano en la parte superior de tu biblioteca
    }
# Arguments: count
OptionHandToBottom =
    { $count ->
        [one] Poner una carta de tu mano en el fondo de tu biblioteca
       *[other] Poner { $count } cartas de tu mano en el fondo de tu biblioteca
    }
# Counters something enters with: "1 menace counter".
# Arguments: count, counter
OptionWithCounters = { $count } { $counter }
