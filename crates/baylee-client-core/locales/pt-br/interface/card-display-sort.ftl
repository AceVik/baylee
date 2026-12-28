CardFillRoundLarge = imagens grandes, rodada { $round } de { $rounds }
CardFillMissing =
    { $count ->
        [one] uma imagem que o servidor não possui
       *[other] { $count } imagens que o servidor não possui
    }
CardFillDownloaded = { $size } baixados
CardFillHours = { $hours } h { $minutes } min
CardFillMinutes = { $minutes } min
CardFillSeconds = { $seconds } s
CardFillElapsed = { $time } até agora
CardFillLeft = cerca de { $time } restantes
CardFillCache = Cache: { $used } de { $budget }
CardFillIndicator = Imagens dos cards: { $status } · { $detail }
CheckFormat = Formato
CheckNoFormat = Sem formato
CheckList = Lista de banimentos
CheckNoList = A do formato
CheckFree = Nenhum formato escolhido, portanto nada é verificado.
CheckLegal = Válido para { $name }
CheckIllegal =
    { $count ->
        [one] Inválido para { $name }: um problema
       *[other] Inválido para { $name }: { $count } problemas
    }
CheckUnknown = Não é possível determinar se é válido para { $name }
CheckCountAtLeast =
    { $have } { $have ->
        [one] card
       *[other] cards
    }, mínimo de { $need }
CheckCountExactly =
    { $have } de { $need } { $need ->
        [one] card
       *[other] cards
    }
CheckCount =
    { $have } { $have ->
        [one] card
       *[other] cards
    }
CheckWaitsForPool = A verificação aguarda o catálogo de cards.
CheckNoStatuses = Banimentos, restrições e cards do formato não puderam ser verificados: é necessária a tabela de cards do gateway.
CheckGatewayNoTable = Banimentos, restrições e cards do formato não puderam ser verificados: este gateway ainda não tem tabela de cards. Preenchê-la é tarefa do seu operador. Você ainda pode jogar partidas ranqueadas: o gateway da partida verifica o deck.
CheckNoShape = Tamanho do deck, cópias e comandantes deste formato não são verificados aqui.
CheckCardsUnknown =
    { $count ->
        [one] Um card não pôde ser verificado: a tabela não informa nada sobre ele neste formato.
       *[other] { $count } cards não puderam ser verificados: a tabela não informa nada sobre eles neste formato.
    }
CheckUnscripted =
    { $count ->
        [one] Um card não tem script: é permitido, mas não faz nada no jogo.
       *[other] { $count } cards não têm script: são permitidos, mas não fazem nada no jogo.
    }
ProblemUnknownCard = { $card } não é um card conhecido nesta versão.
ProblemTooFew = { $have } cards no deck; são necessários pelo menos { $need }.
ProblemWrongSize = { $have } cards no deck; são necessários exatamente { $need }.
ProblemTooManyCopies = { $card }: { $have } cópias, no máximo { $limit } permitidas.
ProblemSideboardTooBig = { $have } cards no sideboard; no máximo { $limit } permitidos.
ProblemNoSideboard = { $have } cards no sideboard; este formato não tem sideboard.
ProblemNoLeader = O deck não tem comandante.
ProblemLeaders = { $have } comandantes; um deck tem um ou dois que possam comandar juntos.
ProblemNotALeader = { $card } não pode ser comandante.
ProblemCannotLeadTogether = { $card } e { $other } não podem comandar um mesmo deck.
ProblemOutsideIdentity = { $card } está fora da identidade de cor do comandante.
ProblemLeadersNotTaken = Este formato não tem comandantes.
ProblemBanned = { $card } está banido em { $format }.
ProblemRestricted = { $card } está restrito em { $format }: uma cópia, não { $have }.
ProblemNotLegal = { $card } não é válido em { $format }.
ProblemListBanned = { $card } está banido pela lista { $list }.
ProblemListRestricted = { $card } está restrito pela lista { $list }: uma cópia, não { $have }.
ProblemListBannedAsCommander = { $card } não pode comandar um deck segundo { $list }.
BadgeBanned = Banido
BadgeRestricted = Restrito
BadgeNotLegal = Inválido
BadgeTooMany = Cópias demais
BadgeOffColour = Fora das cores
BadgeNoLeader = Não pode comandar
CheckOpen = Formato e lista
CheckTitle = Regras deste deck
CheckMore =
    { $count ->
        [one] e mais um
       *[other] e mais { $count }
    }
RefusedNote = A lista { $list } recusou este deck.
RefusedTitle = Este deck não segue { $list }
ListNone = Nenhuma
ListNew = Nova lista
ListCopy = Copiar
ListEdit = Editar
ListRead = Ler
ListDelete = Excluir lista
ListSave = Salvar lista
ListNameLabel = Nome
ListSearchLabel = Buscar card
ListOfficial = Oficial
ListEmpty = Nenhum card nesta lista.
ListStatusBanned = Banido
ListStatusRestricted = Restrito: uma cópia
ListStatusBannedAsCommander = Banido como comandante
ListTitle = Lista de banimentos
ListTitleOfficial = Lista oficial
ListCopyName = Cópia de { $name }
ListNewName = Minha lista
ListNeedsGateway = Listas de banimentos ficam em um gateway; entre em um.
FilterKeyList = Na lista de banimentos
FilterNoLists = Listas de banimentos vêm do gateway, e não há nenhuma aqui. A lista fica vazia enquanto essa condição estiver ativa.
GatewayConnecting = Conectando ao gateway…
GatewaySearchPlaceholder = Buscar gateways por nome, endereço ou versão…
GatewayGroupCompatible = Online · Compatível
GatewayGroupIncompatible = Online · Versão incompatível
GatewayGroupOffline = Offline
GatewayFilterAll = Todos
GatewayFilterCompatible = Compatível
GatewayFilterIncompatible = Incompatível
GatewayFilterOffline = Offline
GatewaySortLastUsed = Ordenar: Último uso
GatewaySortName = Ordenar: Nome
GatewaySortAddress = Ordenar: Endereço
GatewaySortVersion = Ordenar: Versão
GatewayRefresh = Atualizar gateways
GatewayOfficialBadge = Oficial
GatewayLastUsedBadge = Último uso
GatewayCompatibleShort = Compatível
GatewayIncompatibleShort = Incompatível
GatewayEmptyGroup = Nenhum gateway neste grupo.
GatewayNoMatches = Nenhum gateway corresponde à busca ou ao filtro.
GatewayClearSearch = Mostrar todos os gateways
SortDirAscHint = Ordem: Crescente (Asc)
SortDirDescHint = Ordem: Decrescente (Desc)
SortDirUnsetHint = Ordem: Padrão (não definida)
