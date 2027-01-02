BuybackPriceLife = pagar { $amount } vidas
BuybackPriceSacrifice =
    { $count ->
        [one] sacrificar un permanente
       *[other] sacrificar { $count } permanentes
    }
BuybackPriceDiscard =
    { $count ->
        [one] descartar una carta
       *[other] descartar { $count } cartas
    }
BuybackPriceDiscardRandom =
    { $count ->
        [one] descartar una carta al azar
       *[other] descartar { $count } cartas al azar
    }
SuspendCard = Suspender
PileRow = Montón { $pile }: { $cards }
EmptyPile = ninguna carta
DifferentManaValues = Elige objetivos con distintos valores de maná
RiotAsk = Disturbio: ¿entra con un contador +1/+1? (No le da prisa en su lugar)
RiotAskNamed = Disturbio ({ $permanent }): ¿entra con un contador +1/+1? (No le da prisa en su lugar)
UnleashAsk = Desatar: ¿entra con un contador +1/+1? (No puede bloquear con un contador +1/+1)
UnleashAskNamed = Desatar ({ $permanent }): ¿entra con un contador +1/+1? (No puede bloquear con un contador +1/+1)
HudSuspected = Sospechoso
HudMonstrous = Monstruosa
HudRenowned = Renombrada
HudSaddled = Ensillada
HudSolved = Resuelto
HudHarnessed = Dominado
HudGoaded = Incitada
HudGoadedRule = Incitada: ataca en cada combate si puede, y ataca a un jugador que no sea quien la incitó si puede
HudReturning = Vuelve por sí sola
AlreadyMonstrous = Ya es monstruosa: esto no hace nada
AlreadyHarnessed = Ya está dominado: esto no hace nada
HudDoesNotUntap = No se endereza
OpeningHandBattlefieldAsk = Mano inicial: ¿empezar la partida con esta carta en el campo de batalla?
OpeningHandRevealAsk = Mano inicial: ¿mostrar esta carta de tu mano inicial?
HintClickHand = Elige una carta de tu mano
HintClickBoard = Elige directamente en la mesa
HintTypeToFilter = Escribe para filtrar la lista
NoAbilities = Sin habilidades
LevelShort = NV { $level }
LevelLong = Nivel { $level }
ClassLevel = Nivel de clase { $level }
AdditionalVoteAsk = ¿Votar una vez más?
SearchLibraryAsk = ¿Buscar en tu biblioteca y barajarla después? Elige No para buscar solo en tu cementerio.
FilterPlaceholder = escribe para buscar…
PutInOrder = Pon esto en orden
OrderGraveyard = Ordena las cartas del cementerio: la primera arriba
OrderOnTop = Pon estas cartas encima: la primera será la carta superior
OrderOnBottom = Pon estas cartas debajo: la última será la carta inferior
OrderOnTopOf = Pon estas cartas encima de la biblioteca de { $player }: la primera será la carta superior
OrderOnBottomOf = Pon estas cartas debajo de la biblioteca de { $player }: la última será la carta inferior
TriggerOrderPrompt = Ordena tus habilidades disparadas: la primera se resuelve primero
ScryPrompt = Adivinar: deja cartas encima o ponlas debajo
LookAtTopOf = Biblioteca de { $player }: deja cartas encima o ponlas debajo
SurveilPrompt = Deja cartas encima o ponlas en tu cementerio
DiscardToLibraryPrompt = Descarta: al cementerio o encima de tu biblioteca
TheGameIsOver = La partida ha terminado
UseManaAnyType = ¿Usar North Star para pagar el coste de maná de este hechizo con maná de cualquier tipo? Los costes adicionales se aplican normalmente.
RemoveCountersInsteadOfUntapping = ¿Quitar { $count } { $counters } en vez de enderezar? No elige otro reemplazo.
MiracleStackAbility = Milagro. Puedes lanzar la carta mostrada por su coste de milagro.
SuspendCountdownStackAbility = Suspender. Quita un contador de tiempo de la carta.
SuspendCastStackAbility = Suspender. Puedes lanzar la carta desde el exilio sin pagar su coste de maná.
ReboundStackAbility = Rebote. Puedes lanzar la carta desde el exilio sin pagar su coste de maná.
RevealForMiracle = ¿Mostrar la carta robada para milagro? Decidirás después si la lanzas.
RevealNamedForMiracle = ¿Mostrar { $card } para milagro? Decidirás después si la lanzas.
DrawOfferedBy = { $player } ofrece un empate. ¿Aceptar?
CommanderToCommandZone = ¿Poner tu comandante en la zona de mando?
ReturningCommanderToCommandZone = ¿Poner tu comandante en la zona de mando? En el exilio, vuelve por sí solo al campo de batalla.
CommanderInsteadOfHand = Tu comandante iría a tu mano. ¿A la zona de mando en su lugar?
CommanderInsteadOfLibrary = Tu comandante iría a tu biblioteca. ¿A la zona de mando en su lugar?
UseRegenerationShield = ¿Usar un escudo de regeneración? No usa la regeneración propia del permanente y conserva el escudo.
UseShieldCounter = ¿Usar un contador de escudo en vez de regenerar?
UseDamageClearingReplacement = ¿Reemplazar la destrucción quitando todo el daño marcado? No usa otro reemplazo aplicable.
ReplaceDestructionBy = ¿Reemplazar la destrucción por lo que hace { $card }? No usa otro reemplazo aplicable.
UnspentManaBy = ¿Cambiar el maná sin gastar como dice { $card } en vez de perderlo? No usa el otro efecto.
AttackInstead = ¿Qué ataca? Elige uno de estos, o ninguno para atacar al jugador.
ApplyAdditionalCountersNext =
    ¿Aplicar ahora { $count } { $count ->
        [one] contador adicional
       *[other] contadores adicionales
    } de cada tipo? No aplica primero otro reemplazo.
ApplyAdditionalCountersOfKindNext = ¿Aplicar ahora { $count } { $kind } adicionales? No aplica primero otro reemplazo.
ContinueRemovingCounters =
    ¿Quitar hasta { $count ->
        [one] un contador más
       *[other] { $count } contadores más
    }? No detiene la eliminación.
UseTheOptionalAbility = Esta habilidad es opcional. ¿Usarla?
TokenOffer = ¿Crear { $accepted } en vez de { $declined }?
TokenOfferCopy = Elige un permanente para crear { $accepted } en vez de { $declined }, o no elijas ninguno.
TokenOfferAgain = { $question } (Si dices que no, se te preguntará otra vez tras los demás reemplazos).
TokenOfferKind =
    { $count ->
        [one] { $count } ficha de { $token }
       *[other] { $count } fichas de { $token }
    }
TokenOfferCard =
    { $count ->
        [one] { $count } copia de { $card }
       *[other] { $count } copias de { $card }
    }
TokenOfferChosen =
    { $count ->
        [one] { $count } copia de él
       *[other] { $count } copias de él
    }
TokenOfferOthers =
    { $count ->
        [one] { $count } ficha distinta
       *[other] { $count } fichas distintas
    }
TopOfLibraryOrBottom = Tu carta va a tu biblioteca. ¿Encima? (No la pone debajo).
SecondFromTopOrBottom = Tu carta va a tu biblioteca. ¿En segundo lugar desde arriba? (No la pone debajo).
ClashPutOnBottom = ¿Poner la carta mostrada debajo de tu biblioteca? (No la deja encima).
TakeOneOfType = Pon hasta una carta de { $card_type } en tu mano
SkipTurnToUntap = ¿Saltar este turno para enderezar este permanente?
GuessNamedCardInHand = Adivina: ¿tiene { $player } una carta con el nombre elegido en la mano?
RevealHandForGuessInHand = { $player } cree que tienes la carta nombrada en la mano. ¿Mostrar tu mano? (Si se equivoca, robas una carta).
RevealHandForGuessNotInHand = { $player } cree que no tienes la carta nombrada en la mano. ¿Mostrar tu mano? (Si se equivoca, robas una carta).
YesOrNo = ¿Sí o no?
OfferADraw = Ofrecer empate
Concede = Conceder
Watch = Observar
StopWatching = Dejar de observar
SpectatorCount = { $count } observando
TableWatchOn = Se permiten espectadores
TableWatchOff = No se permiten espectadores
StoppedWatching = Has dejado de observar
YouAreWatching = Estás observando
ConcedeConfirm = ¿Conceder? Pulsa otra vez
ConcedeYourself = Conceder por ti
ConcedeYourselfConfirm = ¿Conceder por ti? Pulsa otra vez
LeaveTable = Salir de la mesa
LeftTheTable = Has salido de la mesa
LeaveTableConfirm = ¿Salir? Pulsa otra vez
LeaveTableCost = La casa juega por ti.
LeaveTableCostOffline = Esta partida termina.
LeaveTableCostTower = El duelo se pausa. Puedes volver cuando quieras.
LeftTowerTable = Duelo de Tower pausado – puedes volver a la mesa cuando quieras.
RevealedBy = { $player } muestra
RevealedWaiting = faltan { $count }
RevealedHint = Señala una carta para ampliarla
RevealNext = Siguiente
RevealDone = Listo
HoldingPriority = No preguntarte
HoldRelease = Preguntarme de nuevo
ArmedPlay = Jugar esta carta
ArmedActivate = Activar habilidad
ArmedSuspend = Pagar { $cost } y suspender
TraySuspended = Suspendida { $count }
ArmedSuspendNow = Suspender esta carta
ArmedForetell = Pagar { $cost } y predecir
ArmedForetellNow = Predecir esta carta
ArmedCancel = Aún no
AimNext = Elegir objetivo después
DeclareNone = Ninguno
KeepHand = Conservar
TakeMulligan = Mulligan

LuckOfferAsk = Mano inicial: ¿empezar la partida con { $card } en el campo de batalla con un contador de suerte? Si lo haces, exilias una carta de tu mano.
LuckOfferYes = Al campo de batalla, exiliar una carta
LuckOfferNo = Quedármela en la mano

ExertAttacker = ¿Espolear a esta criatura atacante? No se enderezará durante tu próximo paso de enderezar.

ExertNamedAttacker = ¿Espolear a { $card }? No se enderezará durante tu próximo paso de enderezar.

SearchAndShuffleAsk = ¿Buscar en tu biblioteca y barajarla después?

OrderBothEnds = Pon cada carta en la parte superior o inferior de tu biblioteca. Ordena cada montón de arriba abajo.
