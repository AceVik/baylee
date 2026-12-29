ControlledBy = Controlado por { $player }
ControlHandOf = Mano de { $player } · bajo tu control
ControlChipHint = Pulsa para jugar desde el asiento de { $player }: su mano, maná y preguntas
ControlChipHintBack = Pulsa para volver a tu propia mano
ControlTurnOf = Turno de { $player } – controlado por { $controller }
RowFollowControl = Seguir al jugador por quien decides
HelpFollowControl = Mientras controlas a otro jugador (Mindslaver), la mesa muestra su mano, maná y preguntas cuando llega una de sus decisiones, y los tuyos cuando llega una propia. Un asiento elegido mediante su ficha permanece hasta la siguiente decisión. Desactivado, la mesa permanece donde la dejaste.
RowOneTapLands = Jugar tierras con un toque
HelpOneTapLands = En pantallas táctiles, un toque en una tierra de tu mano solo la selecciona y el segundo la juega. Con esto activado, la juega el primero.
ActCyclePerspective = Jugar desde el siguiente asiento que controlas
DamageTurnFaceUp = Poner boca arriba antes del daño
GrantedPaymentHint = Produce maná o pasa.
PrepareManaPayment = Puedes producir maná para prevenir hasta { $amount } de daño. Pasa para elegir la cantidad.
PrepareVariableMana = Puedes producir maná. Pasa para elegir cuánto pagar ({ $min }–{ $max }).
SourceHand = mano
SourceLibrary = biblioteca
SourceCurrent = actual
SourceHistorical = encarnación anterior
SourceVersion = encarnación { $version }
SourceReferences = { $count } en la pila
SourceFaceDown = Fuente boca abajo
CardFaceDown = Boca abajo
SourceUnknown = Fuente desconocida
DamageCombat = daño de combate
DamageNoncombat = daño que no es de combate
DamagePart = { $source } → { $recipient }: { $amount } ({ $kind })
DamageShield = Prevenir el próximo daño; escudo restante: { $remaining }
DamageReplaceAmount = Fijar en { $amount } el daño de cada fuente indicada a cada destinatario; esto no es prevención
DamageMultiplyAmount = Multiplicar cada cantidad de daño indicada por { $factor }; esto no es prevención
DamageAddAmount = Añadir { $extra } al daño de cada fuente indicada a cada destinatario; esto no es prevención
DamageReflect = La fuente de este efecto también hace el daño indicado a { $player }
DamageShieldCounter = Quitar un contador de escudo y prevenir el daño de este evento
DamageEventShield = Prevenir el daño de este evento; restante: { $remaining }; el exceso caduca
DamagePreventAll = Prevenir todo el daño indicado
DamagePreventCombat = Prevenir todo el daño de combate indicado
DamageProtection = La protección previene el daño indicado
DamageRedirect = Redirigir el daño a { $recipient }
DamageRedirectNext = Redirigir daño a { $recipient }; restante: { $remaining }
DamageCounter = Quitar un contador { $counter } e intentar prevenir 1 daño; contadores restantes: { $remaining }
DamageSourceShield = Usar el escudo contra { $source }; dejar { $amount } de daño sin prevenir
DamageShieldLife = ; { $player } gana vidas iguales al daño prevenido
PreventionShare = { $part } – prevenir { $count } de un máximo de { $max }
RedirectionShare = { $part } – redirigir { $count } de un máximo de { $max }
DamageRule = Efecto de regla
DamageUnpreventable = ; el daño no puede prevenirse
AllocateDamageCounters =
    Distribuye { $count } { $count ->
        [one] contador que quitar
       *[other] contadores que quitar
    } – quedan { $remaining }. Selecciona una fuente e introduce su parte.
DamageCounterShare =
    { $part } – quitar { $count } { $count ->
        [one] contador
       *[other] contadores
    } (máximo { $max })
AllocatePrevention = Distribuye { $count } de prevención – quedan { $remaining }. Selecciona una fuente e introduce su parte.
AllocateRedirection = Redirige { $count } de daño – quedan { $remaining }. Selecciona una fuente e introduce su parte.
OptionalPayment = Pago opcional
JustWaiting = Esperando
MulliganFree = ¿Conservar esta mano? (el próximo mulligan es gratis)
MulliganTaken = ¿Conservar esta mano? ({ $count } realizados)
MulliganKeepBottom =
    { $count ->
        [0] ¿Conservar esta mano? Mulligans: { $taken } · conservar: ninguna carta debajo
        [one] ¿Conservar esta mano? Mulligans: { $taken } · conservar: { $count } carta debajo
       *[other] ¿Conservar esta mano? Mulligans: { $taken } · conservar: { $count } cartas debajo
    }
MulliganNextFree = · próximo mulligan gratis
MulliganNextCosts = · próximo mulligan +1 carta
PutOnBottom =
    { $count ->
        [one] Pon { $count } carta debajo
       *[other] Pon { $count } cartas debajo
    }
DeclareAttackers = Declarar atacantes
DeclareBlockers = Declarar bloqueadores
DiscardCards =
    { $count ->
        [one] Descarta { $count } carta
       *[other] Descarta { $count } cartas
    }
LegendRule = Regla de leyendas: conserva uno
InspectLibrary = Examina las cartas de la biblioteca y confirma sin seleccionar ninguna.
BeholdInstructions = Elige un permanente que controles que coincida o muestra una carta de tu mano que coincida.
BeholdOptionalInstructions = Elige un permanente que controles que coincida o muestra una carta de tu mano que coincida. Confirma sin seleccionar para rechazar.
BeholdOrPayInstructions = Elige un permanente que controles que coincida o muestra una carta de tu mano que coincida. Confirma sin seleccionar para pagar { $mana } adicionales en su lugar.
InspectHand = Mira la mano y confirma cuando termines
RiverLeftRow = Izquierda: { $cards }
RiverRightRow = Derecha: { $cards }
TapToHelpPay = Gira permanentes para ayudar a pagar – cada uno paga uno
DelveToHelpPay = Exilia cartas de tu cementerio para ayudar a pagar – cada una paga uno
CrewWithPower = Tripular { $power }: gira cualquier cantidad de tus otras criaturas enderezadas con fuerza total de { $power } o más
SaddleWithPower = Ensillar { $power }: gira cualquier cantidad de tus otras criaturas enderezadas con fuerza total de { $power } o más
TapWithPower = Gira cualquier cantidad de tus criaturas enderezadas con fuerza total de { $power } o más
PowerTally = Fuerza total elegida: { $have } de { $need }
CollectEvidenceWithManaValue = Recopilar pruebas { $mv }: exilia cualquier cantidad de cartas de tu cementerio con valor de maná total de { $mv } o más
ExileForSymbols = Exilia cartas de tu cementerio que sumen { $need } o más símbolos de maná { $color } (elegidos: { $have } de { $need })
SymbolsTally = { $have } de { $need } símbolos de maná { $color }
SymbolsMissing =
    { $missing ->
        [one] Falta { $missing } símbolo
       *[other] Faltan { $missing } símbolos
    }
ManaValueTally = Valor de maná total elegido: { $have } de { $need }
TotalMissing =
    { $missing ->
        [one] Falta { $missing }
       *[other] Faltan { $missing }
    }
RetargetContext = Objetivo { $position } de { $total }: { $target }. { $question }
TargetForPlayer = { $question } (solo de { $player })
RetargetOriginal = Objetivo anterior { $position } de { $total }: { $target }
PreviousTarget = objetivo anterior
KeepCurrentTarget = Conservar objetivo actual
ChangeTarget = Cambiar objetivo
RetargetKeepOrChange = Objetivo { $position } de { $total }: consérvalo o elige uno nuevo
RetargetMustChange = Objetivo { $position } de { $total }: elige uno nuevo
KeepRemainingTargets = Conservar todos los restantes ({ $count })
KeepTargetsForAllCopies = Conservar para todas las copias
NameChooserHint = Escribe un nombre y haz clic en él o pulsa Enter.
NameChosenHint = «{ $name }» está elegido: pulsa Enter o haz clic para nombrarlo.
DamageShare = Daño al objetivo { $position } de { $total }, quedan { $remaining } por dividir ({ $min }–{ $max })
DividedShieldShare = Daño prevenido al objetivo { $position } de { $total }, quedan { $remaining } por dividir ({ $min }–{ $max })
ReplicateHowOften = Replicar { $cost }: ¿cuántas veces pagar? ({ $min }–{ $max })
MultikickerHowOften = Multiestímulo { $cost }: ¿cuántas veces pagar? ({ $min }–{ $max })
SquadHowOften = Escuadrón { $price }: ¿cuántas veces pagar? ({ $min }–{ $max })
BuybackAsk = Recuperación: ¿{ $price }? El hechizo vuelve a tu mano al resolverse.
KickerOptionAsk = ¿Pagar el coste de estímulo { $price }?
BargainAsk = Negociar: ¿sacrificar un artefacto, encantamiento o ficha?
OffspringAsk = Descendencia: ¿{ $price }? Crea una copia ficha 1/1 cuando entre.
CasualtyAsk = Víctima { $power }: ¿sacrificar una criatura con fuerza de { $power } o más para copiar este hechizo?
ConspireAsk = Conspirar: ¿girar dos criaturas enderezadas que coincidan para copiar este hechizo?
TributeAsk = Tributo { $count }: ¿ponerle { $count } { $counter } al entrar?
GiftAskCard = Regalar una carta: ¿prometer una carta a un oponente?
GiftAskFood = Regalar una Comida: ¿prometer una ficha de Comida a un oponente?
GiftAskTappedFish = Regalar un Pez girado: ¿prometer una ficha de Pez azul 1/1 girada a un oponente?
GiftAskTreasure = Regalar un Tesoro: ¿prometer una ficha de Tesoro a un oponente?
GiftAskOctopus = Regalar un Pulpo: ¿prometer una ficha de Pulpo azul 8/8 a un oponente?
GiftAskExtraTurn = Regalar un turno adicional: ¿prometer un turno adicional a un oponente?
AssignDamageAsThoughUnblocked = ¿Asignar daño de combate como si no estuviera bloqueada? Si el defensor abandonó el combate, esto no asigna daño.
EndureAsk =
    { $count ->
        [one] Aguantar 1: ¿ponerle un contador +1/+1 en vez de crear una ficha de Espíritu blanca 1/1?
       *[other] Aguantar { $count }: ¿ponerle { $count } contadores +1/+1 en vez de crear una ficha de Espíritu blanca { $count }/{ $count }?
    }
