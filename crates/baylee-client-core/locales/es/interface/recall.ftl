RunDont = No hacerlo
RunDontAll = Ninguna de las { $count }
RunDontRest =
    { $count ->
        [one] No para la última
       *[other] No para las otras { $count }
    }
RunAllAt = Las { $count } a { $target }
RunSend = Enviar { $chosen } de { $count }
RunSendAll = Enviar las { $count }
RunCounter = { $chosen } de { $count } elegidas
RunHint = Esperan { $count } habilidades iguales. Elige un objetivo para cada una o uno para todas.
RunClickSends = El objetivo que elijas se envía al momento.
RunOwnSide = Es tu propio lado. Confirma si es lo que quieres.
RunLoses =
    { $amount ->
        [one] Pierde { $amount } vida
       *[other] Pierde { $amount } vidas
    }
RunNoAll = No a las { $count }
RecallChip = Recordar
RecallChipHint = Desde ahora el cliente da esta respuesta por ti. Pulsa otra vez para más tiempo. Pregunta en cuanto algo cambia.
RecallTurn = Este turno
RecallGame = Esta partida
RecallDeck = Este mazo
RecallAlways = Siempre
RecallYes = Sí
RecallNo = No
RecallNoTarget = Sin objetivo
RecallPass = Pasar
RecallMyself = Tú
RecallOpponent = Tu oponente
RecallMine = Tu { $name }
RecallTheirs = { $name } de un oponente
RecallSameTarget = Mismo objetivo
RecallOneDeck = Un mazo
RecallTargetGone = Objetivo ausente
RecallAnswering = Respuesta recordada: { $answer }
RecallAnswered = { $name }: { $answer }
RecallLearned = Recordado · { $span } · { $answer }
RecallAsBefore = Como antes: { $answer }
RecallStop = Detener
RecallStopHint = Respondes tú a todo hasta el final de este turno.
RecallResume = Volver a usarlas
RecallPaused = Las respuestas recordadas están detenidas este turno.
RecallGone = El objetivo recordado no está.
RecallSeveral = Más de un objetivo encaja con lo recordado.
RecallSpent = Una habilidad anterior ya lo destruye.
RecallOwnSide = Esta vez el objetivo está de tu lado.
RecallOtherController = Ahora otra persona controla el objetivo.
RecallKills = Esta vez es letal.
RecallKillsNoMore = Esta vez no es letal.
RecallCostsYou = Te costaría la partida.
RecallUncounted = El cliente no puede calcular ahora qué haría.
RecallResponse = Un oponente tiene algo en la pila.
RecallResponded = Un oponente ha respondido.
RecallOtherChooser = Decides por otra persona.
RecallTitle = Respuestas recordadas
RecallEmpty = Nada todavía. Pulsa «Recordar» junto a una respuesta y aparecerá aquí.
RecallHow = El cliente da estas respuestas por ti y pregunta cuando algo ha cambiado.
RecallForgetAll = Olvidar todo
RecallForgetSure = ¿Olvidarlo todo?
OftenSearchedWith = Buscadas a menudo con { $card }
ForgetDeckSearches = Olvidar todas las búsquedas de este mazo
