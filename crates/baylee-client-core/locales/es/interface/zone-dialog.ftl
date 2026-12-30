GuardAnswerFirst = Responde primero a la pregunta: te está esperando.
GuardPutAside = La pregunta está apartada. Ábrela de nuevo para responder.
GuardNotOffered = El juego no ofrece eso ahora mismo.
GuardBack = Volver a la elección
GuardBy = por { $card }
GuardAsideTip = Apartar para mirar la mesa. Tu elección se conserva.
GuardNoneSure = ¿Seguro que ninguna?
BrowseKnown = Conocidas
BrowseGrow = Ampliar
BrowseShrink = Tamaño anterior
BrowseTakenNone = Nada elegido todavía
BrowsePutBack = Devolver
BrowseTakeAll = Tomar las { $count }
BrowseStillMissing = Faltan { $count }
BrowsePeek = Solo para mirar

BrowseOffered = Se pueden elegir

BrowseOthers = No se pueden elegir

BrowseNothingHere = Aquí no hay nada que elegir.

ArrangeTop = Arriba

ArrangeBottom = Abajo

BrowseOneMore = Una más

BrowseOneFewer = Una menos

FlagNew = nueva

FlagCastable = se puede jugar ahora

FlagTaken = elegida

ChipNonbasic = No básicas

ChipAtMost = Valor de maná { $value } o menos

ChipsMore = Más filtros

RowCame = Turno { $turn } · { $from }

RowExiledWith = exiliada con { $card }

RowPlayable = se puede jugar desde aquí

FiguresCosts = Valores de maná { $values }

FiguresCreatures =
    { $count ->
        [one] Una criatura con fuerza { $power }: { $size } { $card }
       *[other] { $count } criaturas con { $power } de fuerza en total, la mayor { $size } { $card }
    }

FiguresPrinted = Valores impresos

GaugeCards = { $name }: { $have } de { $need } cartas

GaugeTypes = { $name }: { $have } de { $need } tipos de carta

GaugePermanents = { $name }: { $have } de { $need } cartas de permanente

GaugeSpells = { $name }: { $have } de { $need } instantáneos y conjuros

GaugeFuel = { $name }, { $card }: hasta { $have } cartas pueden pagar

GaugeOthers = { $name }, { $card }: necesita otras { $need }, hay { $have }

OddsLibrary = Tu biblioteca

OddsLands =
    { $count ->
        [one] Queda 1 tierra entre { $cards } cartas
       *[other] Quedan { $count } tierras entre { $cards } cartas
    }

OddsUnseen =
    { $count ->
        [one] Queda 1 tierra entre tus { $cards } cartas no vistas
       *[other] Quedan { $count } tierras entre tus { $cards } cartas no vistas
    }

OddsCard = { $card }: quedan { $count }

OddsLand = Probabilidad de una tierra

OddsOneCard = Probabilidad de { $card }

OddsNext = Siguiente carta

OddsNextThree = Siguientes tres cartas

OddsByTurn = Hasta el turno { $turn }

OddsPlain = Una carta por paso de robar; no se cuentan robos adicionales.

OddsKnown = Conoces la siguiente carta: { $card }.

OddsNone = No queda ninguna en tu biblioteca.

OddsForeign = Aquí hay cartas que no son de tu lista. Las probabilidades serían una suposición.
