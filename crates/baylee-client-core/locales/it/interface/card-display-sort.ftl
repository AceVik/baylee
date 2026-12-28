CardFillRoundLarge = immagini grandi, round { $round } di { $rounds }
CardFillMissing =
    { $count ->
        [one] un’immagine non presente sul server
       *[other] { $count } immagini non presenti sul server
    }
CardFillDownloaded = { $size } scaricati
CardFillHours = { $hours } h { $minutes } min
CardFillMinutes = { $minutes } min
CardFillSeconds = { $seconds } s
CardFillElapsed = { $time } trascorsi
CardFillLeft = circa { $time } rimanenti
CardFillCache = Cache: { $used } di { $budget }
CardFillIndicator = Immagini delle carte: { $status } · { $detail }
CheckFormat = Formato
CheckNoFormat = Nessun formato
CheckList = Lista delle carte bandite
CheckNoList = Quella del formato
CheckFree = Nessun formato scelto, quindi nessuna verifica.
CheckLegal = Legale per { $name }
CheckIllegal =
    { $count ->
        [one] Non legale per { $name }: un problema
       *[other] Non legale per { $name }: { $count } problemi
    }
CheckUnknown = Impossibile stabilire se è legale per { $name }
CheckCountAtLeast =
    { $have } { $have ->
        [one] carta
       *[other] carte
    }, almeno { $need }
CheckCountExactly =
    { $have } di { $need } { $need ->
        [one] carta
       *[other] carte
    }
CheckCount =
    { $have } { $have ->
        [one] carta
       *[other] carte
    }
CheckWaitsForPool = La verifica attende il catalogo carte.
CheckNoStatuses = Impossibile verificare divieti, limitazioni e carte del formato: serve il catalogo del gateway.
CheckGatewayNoTable = Impossibile verificare divieti, limitazioni e carte del formato: questo gateway non ha ancora un catalogo di carte. Riempirlo spetta al suo gestore. Puoi comunque giocare partite classificate: il gateway della partita verifica il mazzo.
CheckNoShape = Dimensioni del deck, copie e comandanti di questo formato non vengono verificati qui.
CheckCardsUnknown =
    { $count ->
        [one] Una carta non è stata verificata: il catalogo non dice nulla su di essa in questo formato.
       *[other] { $count } carte non sono state verificate: il catalogo non dice nulla su di esse in questo formato.
    }
CheckUnscripted =
    { $count ->
        [one] Una carta non ha uno script: è ammessa, ma non fa nulla in partita.
       *[other] { $count } carte non hanno uno script: sono ammesse, ma non fanno nulla in partita.
    }
ProblemUnknownCard = Questa versione non conosce la carta { $card }.
ProblemTooFew = { $have } carte nel deck; ne servono almeno { $need }.
ProblemWrongSize = { $have } carte nel deck; ne servono esattamente { $need }.
ProblemTooManyCopies = { $card }: { $have } copie, ne sono ammesse al massimo { $limit }.
ProblemSideboardTooBig = { $have } carte nel sideboard; ne sono ammesse al massimo { $limit }.
ProblemNoSideboard = { $have } carte nel sideboard; questo formato non ne prevede.
ProblemNoLeader = Il deck non ha un comandante.
ProblemLeaders = { $have } comandanti; un deck ne ha uno, oppure due che possono comandare insieme.
ProblemNotALeader = { $card } non può essere un comandante.
ProblemCannotLeadTogether = { $card } e { $other } non possono comandare lo stesso deck.
ProblemOutsideIdentity = { $card } è fuori dall’identità di colore del comandante.
ProblemLeadersNotTaken = Questo formato non ha comandanti.
ProblemBanned = { $card } è bandita in { $format }.
ProblemRestricted = { $card } è limitata in { $format }: una copia, non { $have }.
ProblemNotLegal = { $card } non è legale in { $format }.
ProblemListBanned = { $card } è bandita da { $list }.
ProblemListRestricted = { $card } è limitata da { $list }: una copia, non { $have }.
ProblemListBannedAsCommander = { $card } non può comandare un deck secondo { $list }.
BadgeBanned = Bandita
BadgeRestricted = Limitata
BadgeNotLegal = Non legale
BadgeTooMany = Troppe
BadgeOffColour = Fuori colore
BadgeNoLeader = Non può comandare
CheckOpen = Formato e lista
CheckTitle = Vincoli di questo deck
CheckMore =
    { $count ->
        [one] e un’altra
       *[other] e altre { $count }
    }
RefusedNote = La lista { $list } ha rifiutato questo deck.
RefusedTitle = Questo deck non rispetta { $list }
ListNone = Nessuna
ListNew = Nuova lista
ListCopy = Copia
ListEdit = Modifica
ListRead = Leggi
ListDelete = Elimina lista
ListSave = Salva lista
ListNameLabel = Nome
ListSearchLabel = Trova una carta
ListOfficial = Ufficiale
ListEmpty = Nessuna carta in questa lista.
ListStatusBanned = Bandita
ListStatusRestricted = Limitata: una copia
ListStatusBannedAsCommander = Bandita come comandante
ListTitle = Lista delle carte bandite
ListTitleOfficial = Lista ufficiale
ListCopyName = Copia di { $name }
ListNewName = La mia lista
ListNeedsGateway = Le liste sono su un gateway; accedi a uno.
FilterKeyList = Nella lista delle carte bandite
FilterNoLists = Le liste provengono dal gateway e qui non ce ne sono. La lista resta vuota finché è presente questa condizione.
GatewayConnecting = Connessione al gateway…
GatewaySearchPlaceholder = Cerca gateway per nome, indirizzo o versione…
GatewayGroupCompatible = Online · Compatibile
GatewayGroupIncompatible = Online · Versione incompatibile
GatewayGroupOffline = Offline
GatewayFilterAll = Tutti
GatewayFilterCompatible = Compatibili
GatewayFilterIncompatible = Incompatibili
GatewayFilterOffline = Offline
GatewaySortLastUsed = Ordina: Ultimo utilizzo
GatewaySortName = Ordina: Nome
GatewaySortAddress = Ordina: Indirizzo
GatewaySortVersion = Ordina: Versione
GatewayRefresh = Aggiorna gateway
GatewayOfficialBadge = Ufficiale
GatewayLastUsedBadge = Ultimo utilizzo
GatewayCompatibleShort = Compatibile
GatewayIncompatibleShort = Incompatibile
GatewayEmptyGroup = Nessun gateway in questo gruppo.
GatewayNoMatches = Nessun gateway corrisponde alla ricerca o al filtro.
GatewayClearSearch = Mostra tutti i gateway
SortDirAscHint = Ordine: crescente (Asc)
SortDirDescHint = Ordine: decrescente (Desc)
SortDirUnsetHint = Ordine: predefinito (Unset)
