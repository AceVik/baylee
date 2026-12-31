NounArmiesToAmass =
    { $count ->
        [one] Ejército que reclutar
       *[other] Ejércitos que reclutar
    }
EnterTappedForCounters = ¿Entra girado y recibe { $count } { $counter }?
RevealToEnterUntapped = ¿Revelar una de estas cartas de tu mano para que la tierra entre enderezada?
RevealNothing = No revelar nada
ChooseEntryOrder = ¿Los reemplazos de entrada de qué permanente aplicarás primero?
ChooseEntryReplacement = ¿Qué reemplazo de entrada aplicarás ahora?
ChooseDredge = ¿Dredar una carta en vez de robar? Elige una de tu cementerio o confirma sin selección para robar.
ChooseDrawReplacement = ¿Qué reemplazo aplicarás ahora a este robo?
ChooseLifeGainReplacement = ¿Qué reemplazo aplicarás a esta ganancia de vidas?
CastYourVote = Emite tu voto: elige una opción.
VotesSoFar = Votos hasta ahora: { $ballots }
BallotFor = { $voter } por { $choice }
ChoicesSoFar = Elecciones hasta ahora: { $choices }
ChoiceToSacrifice = { $player } debe sacrificar { $object }
ChoiceToDiscard = { $player } debe descartar { $object }
ChoiceToDestroy = { $player } debe destruir { $object }
ChoiceToReturn = { $player } debe devolver { $object }
SacrificeToEnter =
    { $count ->
        [one] ¿Sacrificar { $count } permanente válido para que entre esta carta?
       *[other] ¿Sacrificar { $count } permanentes válidos para que entre esta carta?
    }
ChooseSacrificeCount = ¿Cuántos permanentes sacrificarás? ({ $min }–{ $max })
ChooseEnergyPayment =
    Paga energía ({ $min }–{ $max }); hasta { $count } { $count ->
        [one] permanente girado
       *[other] permanentes girados
    } pueden recibir contadores
NounTappedForCounters =
    { $count ->
        [one] permanente girado que recibirá un contador
       *[other] permanentes girados que recibirán un contador
    }
NounForTimeCounter =
    { $count ->
        [one] permanente o carta que recibirá un contador de tiempo más
       *[other] permanentes o cartas que recibirán un contador de tiempo más
    }
ChooseCounterKind = Elige un tipo de contador
LogCountersStun =
    { $count ->
        [one] contador de aturdimiento
       *[other] contadores de aturdimiento
    }
LogCountersFinality =
    { $count ->
        [one] contador de finalidad
       *[other] contadores de finalidad
    }
ChooseCommander = Elegir / reemplazar
ChoosePartner = + Camarada
ChooseDeck = Elige un deck
ChooseDeckToBegin = Abre una mesa y elige tu deck en la sala. Tus amigos pueden unirse mediante la búsqueda de mesas.
ChooseGateway = Elige tu gateway
ChooseGatewayFirst = Selecciona un gateway para iniciar sesión o registrarte.
LibraryReadFailed = No se pudo leer la respuesta de la biblioteca. Inténtalo de nuevo.
ChoosePrintShort = Arte
LibraryEmpty = Aún no hay decks publicados. Puedes crear el tuyo.
LibraryLoading = Cargando tu biblioteca…
LibraryRetry = Reintentar
LibraryBack = Volver
LibraryMain = Deck principal
LibrarySide = Sideboard
LibraryCommanders = Comandantes
LibraryCounts =
    { $count ->
        [one] { $count } carta · { $sideboard } en sideboard
       *[other] { $count } cartas · { $sideboard } en sideboard
    }
ChooseNewPassword = Elige una nueva contraseña
HandingOver = transfiriendo la sala…
RemovingPlayer = liberando el asiento…
CombatShareTitle = Asignar daño de combate
CombatShareRecipient = Criatura que recibe daño
CombatShareConfirm = Asignar este daño
CombatShareProgress = Destinatario { $current } de { $total }
CombatSharePool = { $amount } de daño disponible
CombatShareRemaining = Quedan { $amount } de daño después de esto
CombatShareMinimum = Mínimo · { $amount }
CombatShareLethal = Letal · { $amount }
CombatShareAll = Todo · { $amount }
CombatShareTrampleTarget = Arrollar → { $target }
CombatShareTrampleExact = { $amount } de daño llega a este objetivo
CombatShareTramplePending = El exceso pasa después de asignar daño letal a todos los bloqueadores
CombatShareTrampleBlocked = Esta asignación impide que pase daño de arrollar
CastFirstQuestion = Lanzar { $spell }: { $question } – se paga después
ChooseMutatePosition = Elige cómo fusionar
ChooseSpellEnding = ¿Adónde va el hechizo?
SpellEndingHand = Vuelve a tu mano (recuperación)
SpellEndingRebound = Exílialo, lánzalo gratis en tu próximo mantenimiento (rebote)
SpellEndingAdventure = Exílialo, de aventura
SpellEndingOmen = Barájalo en la biblioteca de su propietario (augurio)
SpellEndingExile = Exílialo
ChooseDungeon = Elige una mazmorra
ChooseDungeonRoom = Elige la siguiente sala
PayOrPass = Debes maná. Elige una tierra para incluirla o quitarla; nada se gira hasta que pagues.
PayGo = Pagar
PayCostHint = Los símbolos rellenos están pagados, los anillos siguen abiertos. Elige una fuente de la mesa para incluirla o quitarla; nada se gira hasta que pagues.
PayCancelHint = Cancelar
PaySpareHint = { $spare } más de lo necesario: su maná queda en reserva
PayResetHint = Restaurar sugerencia
PaymentShort = No hay suficiente maná: no quedan fuentes para los símbolos abiertos.
ChooseTextReplacement = Elige la palabra anterior y su reemplazo
ChooseRequiredMana = Elige una habilidad de maná de tierra
ChooseManaPayment = ¿Cuánto maná pagarás? ({ $min }–{ $max }; previene hasta { $amount } de daño)
ChooseVariableMana = ¿Cuánto maná pagarás? ({ $min }–{ $max })
ChooseVariableEnergy = ¿Cuánta energía pagarás? ({ $min }–{ $max })
ChooseVariableLife = ¿Cuántas vidas pagarás? ({ $min }–{ $max })
ChooseDamageSource = Elige una fuente de daño
LogFromStack = desde la pila
LogIntoStack = a la pila
ChooseDamageEffect = Elige qué efecto modifica el daño a continuación
SacrificeForPlayer = { $player } sacrifica los permanentes elegidos. { $selection }
AttackAim = Objetivo: { $defender } · { $count } asignados
AttackRemaining = Atacar con todos los restantes → { $defender }
AttackWithdrawAll = Retirar todos los atacantes
AttackListHide = Ocultar lista ▾
AttackListShow = Mostrar lista ({ $count }) ▸
AttackSend = Atacar: { $card } → { $defender }
AttackWithdraw = Retirar: { $card } → { $defender }
AttackDraftHint = Elige un defensor y luego criaturas. Retira aquí un atacante para reasignarlo. Confirma cuando estés listo.
AttackPage = Página { $page } de { $total }
BlockDraftHint = Elige un atacante y luego las criaturas que lo bloquean. Vuelve a elegir un bloqueador para retirarlo. Confirma cuando estés listo.
BlockAim = Atacante: { $attacker } · { $count } bloqueando
BlockSend = Bloquear: { $blocker } → { $attacker }
BlockWithdraw = Retirar: { $blocker } → { $attacker }
NounCards =
    { $count ->
        [one] carta
       *[other] cartas
    }
NounTargets =
    { $count ->
        [one] objetivo
       *[other] objetivos
    }
NounCardsFromLibrary =
    { $count ->
        [one] carta de tu biblioteca
       *[other] cartas de tu biblioteca
    }
NounCardsFromLibraryOrGraveyard =
    { $count ->
        [one] carta de tu biblioteca o cementerio
       *[other] cartas de tu biblioteca o cementerio
    }
NounCardsFromLibraryTappedAndHand =
    { $count ->
        [one] carta de tu biblioteca (entra girada)
       *[other] cartas de tu biblioteca (la primera entra girada al campo de batalla, la segunda va a tu mano)
    }
NounCardsToTop =
    { $count ->
        [one] carta para poner encima de tu biblioteca
       *[other] cartas para poner encima de tu biblioteca
    }

ChoiceToGiveControl = { $player } cede el control de { $object }
