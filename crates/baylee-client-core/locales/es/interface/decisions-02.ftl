NounCardsToHand =
    { $count ->
        [one] carta para poner en tu mano
       *[other] cartas para poner en tu mano
    }
NounCardsToHandOf =
    { $count ->
        [one] carta para poner en la mano de { $player }
       *[other] cartas para poner en la mano de { $player }
    }
NounCardsToBottom =
    { $count ->
        [one] carta para poner debajo de tu biblioteca
       *[other] cartas para poner debajo de tu biblioteca
    }
NounCardsFromLibraryOf =
    { $count ->
        [one] carta de la biblioteca de { $player }
       *[other] cartas de la biblioteca de { $player }
    }
NounCardsFromLibraryOrGraveyardOf =
    { $count ->
        [one] carta de la biblioteca o cementerio de { $player }
       *[other] cartas de la biblioteca o cementerio de { $player }
    }
NounCardsToTopOf =
    { $count ->
        [one] carta para poner encima de la biblioteca de { $player }
       *[other] cartas para poner encima de la biblioteca de { $player }
    }
NounCardsToBottomOf =
    { $count ->
        [one] carta para poner debajo de la biblioteca de { $player }
       *[other] cartas para poner debajo de la biblioteca de { $player }
    }
NounCardsToPlay =
    { $count ->
        [one] carta que puedes jugar este turno
       *[other] cartas que puedes jugar este turno
    }
NounCardsToBattlefield =
    { $count ->
        [one] carta para poner en el campo de batalla
       *[other] cartas para poner en el campo de batalla
    }
NounCardsToGraveyard =
    { $count ->
        [one] carta para poner en el cementerio de su propietario
       *[other] cartas para poner en el cementerio de sus propietarios
    }
NounCardsForFirstPile =
    { $count ->
        [one] carta para el primer montón (el resto forma el segundo)
       *[other] cartas para el primer montón (el resto forma el segundo)
    }
NounCardsFromGraveyard =
    { $count ->
        [one] carta de tu cementerio, o ninguna para buscar en tu biblioteca
       *[other] cartas de tu cementerio, o ninguna para buscar en tu biblioteca
    }
NounCardsOutside =
    { $count ->
        [one] carta de fuera de la partida
       *[other] cartas de fuera de la partida
    }
NounPermanentsToSacrifice =
    { $count ->
        [one] permanente para sacrificar
       *[other] permanentes para sacrificar
    }
NounLandsToRemoveCounters =
    { $count ->
        [one] tierra de la que quitar contadores
       *[other] tierras de las que quitar contadores
    }
NounLandsToKeep =
    { $count ->
        [one] tierra para conservar
       *[other] tierras para conservar
    }
NounCreaturesToKeep =
    { $count ->
        [one] criatura para conservar
       *[other] criaturas para conservar
    }
NounPermanentsToKeep =
    { $count ->
        [one] permanente para conservar
       *[other] permanentes para conservar
    }
NounCardsToKeep =
    { $count ->
        [one] carta de la mano para conservar
       *[other] cartas de la mano para conservar
    }
NounCardsToDiscard =
    { $count ->
        [one] carta para descartar
       *[other] cartas para descartar
    }
NounPermanentsToTap =
    { $count ->
        [one] permanente enderezado para girar
       *[other] permanentes enderezados para girar
    }
NounPermanentsToReturn =
    { $count ->
        [one] permanente para devolver a la mano de su propietario
       *[other] permanentes para devolver a las manos de sus propietarios
    }
NounCardsToExile =
    { $count ->
        [one] carta para exiliar de tu cementerio
       *[other] cartas para exiliar de tu cementerio
    }
NounPermanentsToRemoveCounter =
    { $count ->
        [one] permanente del que quitar un contador
       *[other] permanentes de los que quitar contadores
    }
NounPermanentsToLeaveTapped =
    { $count ->
        [one] permanente para dejar girado
       *[other] permanentes para dejar girados
    }
NounNewHostsFor =
    { $count ->
        [one] objeto que encantará { $aura }
       *[other] objetos que encantará { $aura }
    }
NounTheAura = el Aura
NounPermanentsToCopy =
    { $count ->
        [one] permanente para copiar
       *[other] permanentes para copiar
    }
NounPermanentsToUntap =
    { $count ->
        [one] permanente para enderezar
       *[other] permanentes para enderezar
    }
NounDiscardsToReveal =
    { $count ->
        [one] descarte para mostrar con Nephalia Academy (los demás siguen ocultos)
       *[other] descartes para mostrar con Nephalia Academy (los demás siguen ocultos)
    }
NounCardsToReveal =
    { $count ->
        [one] carta para mostrar
       *[other] cartas para mostrar
    }
NounCardsToAmplify =
    { $count ->
        [one] carta para mostrar por amplificar
       *[other] cartas para mostrar por amplificar
    }
NounCreaturesToDevour =
    { $count ->
        [one] criatura para devorar
       *[other] criaturas para devorar
    }
NounCardsToManifest =
    { $count ->
        [one] carta para manifestar
       *[other] cartas para manifestar
    }
NounCreaturesForRingBearer =
    { $count ->
        [one] criatura como tu Portador del Anillo
       *[other] criaturas como tu Portador del Anillo
    }
NounCardsToSplice =
    { $count ->
        [one] carta para empalmar
       *[other] cartas para empalmar
    }
NounCreatureForCipher =
    { $count ->
        [one] criatura para codificar
       *[other] criaturas para codificar
    }
NounPermanentToChampion =
    { $count ->
        [one] permanente para amparar
       *[other] permanentes para amparar
    }
NounAttackersToBand =
    { $count ->
        [one] atacante para unirse a la banda
       *[other] atacantes para unirse a la banda
    }
NounCreaturesForPile =
    { $count ->
        [one] criatura para este montón
       *[other] criaturas para este montón
    }
NounCreaturesForPileOf =
    { $count ->
        [one] criatura para el montón { $pile } de { $total } (cada montón bloquea un atacante elegido al azar)
       *[other] criaturas para el montón { $pile } de { $total } (cada montón bloquea un atacante elegido al azar)
    }
NounCreaturesForLeft =
    { $count ->
        [one] criatura para el montón «izquierdo» (el resto va al derecho)
       *[other] criaturas para el montón «izquierdo» (el resto va al derecho)
    }
ChooseRiverLabel = Elige «izquierda» (primero) o «derecha»: solo ese montón y las criaturas con la habilidad de volar pueden bloquearlo
ChooseRiverLabelFor = { $attacker }: elige «izquierda» o «derecha»; solo ese montón y las criaturas con la habilidad de volar pueden bloquearlo
NounAttackersToBlock =
    { $count ->
        [one] atacante para bloquear
       *[other] atacantes para bloquear
    }
NounAttackersForBlocker =
    { $count ->
        [one] atacante que bloqueará { $blocker }
       *[other] atacantes que bloqueará { $blocker }
    }
NounAttackersToBandWith =
    { $count ->
        [one] atacante para formar banda con { $leader }
       *[other] atacantes para formar banda con { $leader }
    }
ChooseUpTo = Elige hasta { $count } { $noun }
ChooseNewTarget = Elige un nuevo objetivo
ChooseNewTargetOrKeep = Elige un nuevo objetivo o conserva este sin seleccionar otro
TargetBeforeZoneChange = antes de cambiar de zona
TargetReturnedHint = Para hacer objetivo a una carta devuelta, selecciónala de nuevo abajo.
ChooseExactlyOrNoTaps =
    { $count ->
        [one] Elige exactamente { $count } permanente para girar, o no elijas ninguno
       *[other] Elige exactamente { $count } permanentes para girar, o no elijas ninguno
    }
ChooseExactly = Elige { $count } { $noun }
ChooseBetween = Elige { $min }–{ $max } { $noun }
ChooseCreatureType = Elige un tipo de criatura
ChooseBasicLandType = Elige un tipo de tierra básica
ChooseLandType = Elige un tipo de tierra
ChooseCardType = Elige un tipo de carta
ChooseCardName = Elige un nombre de carta
ChooseColour = Elige un color
ChooseColours = Elige el color o los colores
ChooseCounters = ¿Cuántos { $counter }? ({ $min }–{ $max })
ChooseCountersNamed = ¿Cuántos { $counter } sobre { $target }? ({ $min }–{ $max })
ChooseReadAheadChapter = Leer por adelantado: elige el capítulo inicial ({ $min }–{ $max })
ChooseReadAheadChapterNamed = Leer por adelantado para { $target }: elige el capítulo inicial ({ $min }–{ $max })
ChooseNumberIn = Elige un número ({ $min }–{ $max })
ChooseNumberFrom = Elige un número ({ $min } o más)
CounterShare = { $counter } al objetivo { $position } de { $total }, quedan { $remaining } por distribuir ({ $min }–{ $max })
CounterShareNamed = { $counter } sobre { $target } ({ $position } de { $total }), quedan { $remaining } por distribuir ({ $min }–{ $max })
CombatDamageShare = Daño de combate a la criatura { $position } de { $total }, quedan { $remaining } por dividir ({ $min }–{ $max })
CombatDamageShareNamed = Daño de combate de { $source } a { $recipient } ({ $position } de { $total }), quedan { $remaining } por dividir ({ $min }–{ $max })
CombatDamageTrample = – { $lethal } es letal aquí. Cuando cada bloqueador tenga daño letal, el resto arrolla hasta lo que ataca.
StackBoughtBack = Recuperación pagada: vuelve a la mano al resolverse
StackKicked =
    { $count ->
        [one] Estimulado
       *[other] Estimulado { $count } veces
    }
ChoosePlayer = Elige un jugador
ChooseHowToCast = Elige cómo lanzar
ChooseMode = Elige un modo
ChooseModes = Marca los modos y lanza
ChooseCardAction = Elige qué hacer con esta carta
CastNormally = Lanzar
ChoosePileForHand = Elige un montón para tu mano; el otro va a tu cementerio
CastModeNumber = Modo { $number }
CastBackFace = Cara posterior
CastLandFace = Jugar como tierra
CastMiracle = Milagro
CastMadness = Demencia
CastFlashback = Retrospectiva
CastForetell = Predecir
CastPlot = Tramar
CastImpending = Inminencia
CastAwaken = Despertar
CastBeamMeUp = Teletranspórtame
CastMayhem = Caos
CastDash = Irrupción
CastBlitz = Bombardeo
CastWarp = Distorsión
CastSneak = Sigilo
CastEmerge = Emerger
CastFused = Fusionar
CastMutate = Mutar
CastBestow = Concesión

ChosenManaValueOfMost = (valor de maná total: { $chosen } de un máximo de { $most })
ChosenPowerOfMost = (fuerza total: { $chosen } de un máximo de { $most })
ChosenToughnessOfMost = (resistencia total: { $chosen } de un máximo de { $most })
