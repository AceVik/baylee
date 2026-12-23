OptionTogether = { $first }, { $second }
OptionLoses = pierde: { $ability }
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
OptionBaseSize = fuerza y resistencia base { $power }/{ $toughness }
OptionBasePower = fuerza base { $power }
OptionBaseToughness = resistencia base { $toughness }
OptionTap = girar
OptionUntap = enderezar
OptionPutCounters = poner { $count } { $counter } sobre el objetivo
OptionPutCountersHere = poner { $count } { $counter } sobre este permanente
OptionRemoveCounters = quitar { $count } { $counter } de este permanente
OptionDestroyEnchantments = destruir todos los encantamientos
OptionDestroyNonwhiteEnchantments = destruir todos los encantamientos que no sean blancos
OptionDestroyLands = destruir todas las tierras
OptionDestroyCreatures = destruir todas las criaturas
OptionDestroyGreenCreatures = destruir todas las criaturas verdes
OptionDestroyWhiteCreatures = destruir todas las criaturas blancas
OptionDestroyOddCreatures = destruir todas las criaturas con valor de maná impar
OptionDestroyEvenCreatures = destruir todas las criaturas con valor de maná par
OptionDestroyOtherOddCreatures = destruir todas las demás criaturas con valor de maná impar
OptionDestroyOtherEvenCreatures = destruir todas las demás criaturas con valor de maná par
OptionExileOddCreatures = exiliar todas las criaturas con valor de maná impar
OptionExileEvenCreatures = exiliar todas las criaturas con valor de maná par
ReselectCreature = ¿Qué criatura debe atacar otra cosa? Elige una, o ninguna para dejar las demás como están.
ReselectAttacked = ¿Qué debe atacar en su lugar? Elige uno de estos, o ninguno para que ataque al jugador.
OptionDamageAttackers = { $count } de daño a cada criatura atacante
OptionDamageBlockers = { $count } de daño a cada criatura bloqueadora
OptionColorWord = cambiar una palabra de color
OptionLandTypeWord = cambiar un tipo de tierra básica
OptionToBattlefield = regresarla al campo de batalla
OptionToHand = regresarla a la mano de su propietario
OptionToLibraryTop = ponerla en la parte superior de la biblioteca de su propietario
OptionToLibraryBottom = ponerla en el fondo de la biblioteca de su propietario
OptionCreateToken = crear una ficha de { $token }
OptionScry = adivinar { $amount }
OptionEnergy =
    { $count ->
        [one] obtener { $count } contador de energía
       *[other] obtener { $count } contadores de energía
    }
OptionPlayExiled = poder jugar la carta exiliada este turno
OptionRevealLand = mostrar cartas hasta mostrar una carta de tierra
OptionRevealNonland = mostrar cartas hasta mostrar una carta que no sea tierra
OptionSacrificeLand = Sacrificar una tierra
OptionSacrificeFood = Sacrificar una Comida
OptionSacrificeNonland = Sacrificar un permanente que no sea tierra
OptionSacrificeOtherNonland = Sacrificar otro permanente que no sea tierra
OptionDiscardCreature = Descartar una carta de criatura
OptionDiscardNonland = Descartar una carta que no sea tierra
OptionSacrificePermanent = sacrificar un permanente
OptionDiscard =
    { $count ->
        [one] descartar una carta
       *[other] descartar { $count } cartas
    }
OptionDiscardRandom =
    { $count ->
        [one] descartar una carta al azar
       *[other] descartar { $count } cartas al azar
    }
OptionPayLife =
    { $count ->
        [one] pagar { $count } vida
       *[other] pagar { $count } vidas
    }
OptionLoseLife =
    { $count ->
        [one] perder { $count } vida
       *[other] perder { $count } vidas
    }
OptionTakeDamage = recibir { $count } de daño
OptionControllerDraws =
    { $count ->
        [one] no pagar nada: su controlador roba una carta
       *[other] no pagar nada: su controlador roba { $count } cartas
    }
OptionErupt = sacrificarla: 1 de daño por { $counter } a cada jugador y a cada criatura sin volar
OptionSacrificeSelf = sacrificar
OptionHandToTop =
    { $count ->
        [one] poner una carta de tu mano en la parte superior de tu biblioteca
       *[other] poner { $count } cartas de tu mano en la parte superior de tu biblioteca
    }
OptionHandToBottom =
    { $count ->
        [one] poner una carta de tu mano en el fondo de tu biblioteca
       *[other] poner { $count } cartas de tu mano en el fondo de tu biblioteca
    }
OptionWithCounters = { $count } { $counter }
OptionNothing = no hacer nada
OptionExileHand = exiliar tu mano
OptionDiscardHand = descartar tu mano
OptionShuffleHandGraveyard = barajar tu mano y tu cementerio en tu biblioteca
OptionDraw =
    { $count ->
        [one] robar una carta
       *[other] robar { $count } cartas
    }
OptionDrawPerEnergy = robar una carta por cada energía pagada
OptionDrawCommander = robar tantas cartas como el mayor valor de maná de tu comandante
SideKhans = Kans
SideDragons = Dragones
SideAbzan = Abzan
SideJeskai = Jeskai
SideMardu = Mardu
SideSultai = Sultai
SideTemur = Temur
SideWar = Guerra
SidePeace = Paz
SideMoney = Dinero
SideFriends = Amistad
SideSecrets = Secretos
SideFame = Fama
SideFortune = Fortuna
SideSilence = Silencio
SideSnitch = Delación
SideBelieve = Creer
SideDoubt = Dudar
SideNcr = RNC
SideLegion = Legión
