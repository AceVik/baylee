CastJumpStart = Retrosalto
CastRetrace = Recuperar
ChooseFirstCostBranchAsk = ¿Pagar la primera opción de coste? («No» paga la segunda opción).
CastEscape = Escapar
CastLibraryTopLife = Carta superior de la biblioteca: pagar { $life } vidas en vez de su coste de maná
CastPermission = Usar este permiso de lanzamiento
CastPermissionUnlimited = Usar un permiso de lanzamiento sin restricciones
LogClassLevel = { $object } alcanzó el nivel de clase { $level }
PayLifeOrTapped = ¿Pagar { $amount } vidas? Si no, entra girado
PayAdditionalCost = ¿Pagar el coste adicional?
PayLife = ¿Pagar { $amount } vidas?
PayLifeFor = ¿Pagar { $amount } vidas por { $permanent }?
PayLifeForTheirs = ¿Pagar { $amount } vidas por { $permanent } de { $player }?
PayTax = ¿Pagar { "{" }{ $mana }{ "}" }?
PayMana = ¿Pagar { $cost }?
PayManaAndLife = ¿Pagar { $cost } y { $life } vidas?
PayPact = Pacto: paga { $cost }. ¿Producir maná ahora? Si rechazas o terminas sin suficiente maná, pierdes la partida.
CastForMiracle = ¿Lanzarla por su coste de milagro?
CastForMadness = ¿Lanzarla por su coste de demencia o ponerla en tu cementerio?
CastWithoutPaying = ¿Lanzarla sin pagar su coste de maná?
CastPaying = ¿Lanzarla ahora pagando su coste de maná? Primero produces el maná.
CastDiscovered = Descubriste esta carta. ¿Lanzarla sin pagar su coste de maná? (No la pone en tu mano).
Attack = Atacar
Block = Bloquear
TargetingFor = Objetivos de { $source }
TargetingSecond = Segunda cláusula de objetivo
TargetingTotal = Elige un objetivo cada vez. Solo se ofrecen los que aún caben en el total; no elijas ninguno para terminar.
TargetingExactly =
    Seleccionados: { $selected }/{ $min } • { $count } { $count ->
        [one] objetivo disponible
       *[other] objetivos disponibles
    }
TargetingChoices =
    Elige { $min }–{ $max } • { $count } { $count ->
        [one] opción legal
       *[other] opciones legales
    } • { $selected } elegidos
TargetingBatch = Confirmar para los { $count }
TargetingBatchHint = { $count } habilidades disparadas idénticas esperando. Confirma una vez o usa esta selección para las { $count }.
TargetingSelected = Seleccionados: { $targets }
TargetingAllSeats = Todos los jugadores
TargetingShowFrom = Mostrar los objetivos de
TargetingTargets = Objetivos
TargetAttacking = atacando
TargetBlocking = bloqueando
TargetTapped = girado
TargetingPage = Opciones { $first }–{ $last } de { $total }. También puedes seleccionar en la mesa.
CastKicked = Con estímulo
CastOptionalCost = Con coste adicional
CastOptionalFlash = Con destello
CastDisguise = Disfraz – 2/2, rebatir { "{" }2{ "}" }
CastMorph = Metamorfosis – 2/2 boca abajo
TurnFaceUp = Poner boca arriba
CastPrototype = Prototipo
StackRun = Resolver pila
StackRunTo = Resolver hasta la selección
StackStopHint = Detenerse antes de la habilidad marcada. Haz clic de nuevo para quitar la marca.
StackSelectHint = Selecciona una entrada para detenerte antes de ella.
StackAbilityPolicy = Para esta habilidad de carta
StackAlwaysPass = Pasar siempre
StackAsk = Preguntar siempre
StackAlwaysYes = Siempre sí
StackAlwaysNo = Siempre no
StackResetRules = Restablecer automatización de habilidad
StackNoPolicy = Esta entrada no tiene una habilidad de carta reutilizable.
StackPolicyHint = Los objetivos y pagos siguen requiriendo tu decisión.
StackRuleName = { $card } · Habilidad { $number }
StackTitle = Pila
StackSpell = Hechizo
StackAbilityBare = Habilidad
StackAbility = Habilidad · { $source }
StackMore = +{ $count } más
CastModeWithdrawn = El motor ya no ofrece esa forma de lanzarla
ManaPool = Reserva de maná
PayEnergy =
    { $count ->
        [one] ¿Pagar { $count } contador de energía?
       *[other] ¿Pagar { $count } contadores de energía?
    }
NounProliferatePermanents =
    { $count ->
        [one] permanente al que dar un contador más de cada tipo
       *[other] permanentes a los que dar un contador más de cada tipo
    }
LogACard = una carta
LogAFaceDownCard = una carta boca abajo
LogAPlaneswalker = un planeswalker
LogABattle = una batalla
StackDividedDamage = { $amount } de daño
LogAnd = { $list } y { $last }
LogYouInList = tú
LogRepeated = { $line } (×{ $count })
LogTurnYou = Turno { $turn } · tu turno
LogTurn = Turno { $turn } · { $player }
LogMulliganYou = { $you_subject } hiciste mulligan
LogMulligan = { $player } hizo mulligan
LogKeptCardsYou =
    { $count ->
        [one] { $you_subject } conservaste { $count } carta
       *[other] { $you_subject } conservaste { $count } cartas
    }
LogKeptCards =
    { $count ->
        [one] { $player } conservó { $count } carta
       *[other] { $player } conservó { $count } cartas
    }
LogTimedPassedYou = { $you_subject } agotaste tu tiempo y pasaste
LogTimedPassed = Se agotó el tiempo de { $player } y pasó
LogTimedKeptYou = { $you_subject } agotaste tu tiempo y conservaste tu mano
LogTimedKept = Se agotó el tiempo de { $player } y conservó su mano
LogTimedNoAttackersYou = { $you_subject } agotaste tu tiempo y no atacaste
LogTimedNoAttackers = Se agotó el tiempo de { $player } y no atacó
LogTimedNoBlockersYou = { $you_subject } agotaste tu tiempo y no bloqueaste
LogTimedNoBlockers = Se agotó el tiempo de { $player } y no bloqueó
LogTimedDeclinedYou = { $you_subject } agotaste tu tiempo y rechazaste
LogTimedDeclined = Se agotó el tiempo de { $player } y rechazó
LogTimedChosenYou = { $you_subject } agotaste tu tiempo y la casa eligió por { $you_object }
LogTimedChosen = Se agotó el tiempo de { $player } y la casa eligió por él
LogStandInYou = { $you_subject } te ausentaste y la casa ocupó tu asiento
LogStandIn = { $player } se ausentó y la casa ocupó su asiento
LogConnectionLostYou = { $you_subject } perdiste la conexión – la mesa esperó { $wait } antes de que la casa tomara el relevo
LogConnectionLost = { $player } perdió la conexión – esperando { $wait } a que se reconecte
LogConnectionLostPausedYou = { $you_subject } perdiste la conexión – la partida se pausó hasta que volvió la conexión
LogConnectionLostPaused = { $player } perdió la conexión – la partida está pausada hasta que se reconecte
LogReturnedYou = { $you_subject } volviste
