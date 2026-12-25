DraftTitle = Booster Draft
DraftSets = Set completi
DraftBaylee = Buste Baylee
DraftCube = Cubo
DraftOpen = Tavoli aperti
DraftAllSets = Tutti i set
DraftComplete = Completo
DraftMissing =
    { $count ->
        [one] { $count } mancante
       *[other] { $count } mancanti
    }
DraftPackPlay = busta di gioco
DraftPackDraft = busta da draft
DraftPackOther = busta
DraftPackBaylee = busta Baylee
DraftCards =
    { $count ->
        [one] { $count } carta
       *[other] { $count } carte
    }
DraftPacksEach =
    { $count ->
        [one] Ognuno apre { $count } busta
       *[other] Ognuno apre { $count } buste
    }
DraftPacksOf = { $packs } buste da { $count } carte
DraftHolds = { $size } carte: { $parts }.
DraftSlotCommon =
    { $count ->
        [one] { $range } comune
       *[other] { $range } comuni
    }
DraftSlotUncommon =
    { $count ->
        [one] { $range } non comune
       *[other] { $range } non comuni
    }
DraftSlotRare =
    { $count ->
        [one] { $range } rara
       *[other] { $range } rare
    }
DraftSlotRareOrMythic =
    { $count ->
        [one] { $range } rara o rara mitica
       *[other] { $range } rare o rare mitiche
    }
DraftSlotAny = { $range } di qualsiasi rarità
DraftSlotSpecial = { $range } speciale
DraftSlotLand =
    { $count ->
        [one] { $range } terra
       *[other] { $range } terre
    }
DraftSlotOther = { $range } in più
DraftReplaced = Non giocabile come stampata, al suo posto c’è un’altra carta: { $names }
DraftNotBuilt = { $missing } carte su { $all } non sono ancora pronte e non compaiono mai.
DraftSearch = Cerca set o codice
DraftYear = Anno: { $year }
DraftYearAll = tutti
DraftDecade = anni { $year }
DraftNoMatch = Nessun set corrisponde a “{ $query }”.
DraftClearSearch = Cancella ricerca
DraftNoneComplete = Ancora nessun set completo in questa versione.
DraftSetsFailed = Impossibile caricare i set.
DraftNoPod = Nessun tavolo aperto. Creane uno.
# The gateway is older than the draft.
DraftNone = Questo server non offre ancora draft.
DraftChooseSet = Scegli un set.
DraftCubeHelp = Incolla una lista o scegli uno dei tuoi mazzi.
DraftCubeCount = { $cards } carte · ne servono { $need }
DraftCubeSmall =
    { $count ->
        [one] Manca { $count } carta
       *[other] Mancano { $count } carte
    }
DraftCreate = Crea tavolo
DraftJoin = Unisciti
DraftSeats = Posti
DraftRefresh = Aggiorna
DraftBack = Indietro
DraftError = Draft non disponibile
DraftConfirm = Conferma
DraftStart = Avvia draft
DraftWaiting = In attesa che l’host avvii.
DraftHost = host
DraftChairOpen = libero
DraftHouseFills = I posti liberi li occupa la casa.
DraftPodClosed = Il tavolo è stato chiuso.
# After eight wrong passwords. Said under the password box of a locked pod.
DraftAskInvite = Troppe password errate. Aspetta cinque minuti o fatti invitare: un invito apre subito il tavolo.
# A draft that had begun and is no longer there.
DraftGone = Questo draft non esiste più. Il server è stato riavviato o il tempo è scaduto.
DraftLeavePod = Lasciare questo tavolo?
DraftLeaveAsk = Lasciare il draft? La casa completa le tue scelte e perdi le tue partite a tavolino.
DraftLeaveDone = Il draft è finito. Dopo l’uscita i risultati e questo mazzo non si potranno più aprire.
DraftStay = Resta
DraftLeave = Lascia
DraftPackOf = Busta { $pack } di { $packs }
DraftPickOf = Scelta { $pick } di { $picks }
DraftPackShort = B{ $pack } · { $pick }/{ $picks }
DraftPassLeft = passa a sinistra a { $name }
DraftPassRight = passa a destra a { $name }
DraftChoose = Scegli una carta
DraftPickCard = Prendi { $name }
DraftPick = Prendi
DraftSending = Invio…
DraftPickedForYou = Scelta per te: { $name }
DraftNextPack = In attesa della prossima busta
DraftStillPicking =
    { $count ->
        [one] { $count } sta ancora scegliendo
       *[other] { $count } stanno ancora scegliendo
    }
DraftLastPick = Ultima scelta
DraftPool = Le tue carte
DraftMoved = Quella busta era già passata. Scegli di nuovo.
DraftCreatures =
    { $count ->
        [one] { $count } creatura
       *[other] { $count } creature
    }
DraftOthers =
    { $count ->
        [one] { $count } altra
       *[other] { $count } altre
    }
DraftLands =
    { $count ->
        [one] { $count } terra
       *[other] { $count } terre
    }
DraftPoolEmpty = Le tue scelte appaiono qui.
DraftByColour = Colore
DraftByCurve = Curva
DraftByOrder = Ordine
DraftColourless = Incolore
DraftManaValue = Valore di mana { $value }
DraftSideboard = Sideboard · { $count }
DraftBuildTitle = Costruisci il tuo mazzo
DraftAuto = Suggerisci
DraftSuggestLands = Suggerisci terre
DraftReady = Pronto
DraftDeckCount = { $spells } + { $lands } terre = { $total } / { $least }
DraftAddMore =
    { $count ->
        [one] Aggiungi ancora { $count } carta
       *[other] Aggiungi ancora { $count } carte
    }
DraftReadyAsk = Registrare questo mazzo? Dopo non si può più cambiare.
DraftKeepBuilding = Continua a costruire
DraftAutoAsk = Sostituire il tuo mazzo con quello suggerito?
DraftReplace = Sostituisci
DraftLocked =
    { $count ->
        [one] Mazzo registrato. In attesa di { $count } giocatore.
       *[other] Mazzo registrato. In attesa di { $count } giocatori.
    }
DraftNotHandedIn = Il tuo mazzo non è stato consegnato: { $reason }
DraftTimeRanOut = Tempo scaduto: è stato registrato il mazzo suggerito.
DraftRoundOf = Turno { $round } di { $rounds }
DraftYourMatch = La tua partita: { $name }
DraftPlay = Gioca
DraftMatchRunning = La tua partita è in corso
DraftRejoin = Torna alla partita
DraftWaitMatches = In attesa delle altre partite ({ $count } in corso)
DraftDone = Draft concluso
DraftSaveDeck = Salva nei miei mazzi
DraftRank = Posto
DraftPlayer = Giocatore
DraftRecord = Bilancio
DraftRoundShort = T{ $round }
DraftWon = V { $name }
DraftLost = S { $name }
# Lost because nobody was at the match for ten minutes.
# Arguments: name
DraftLostAway = S { $name } (assente)
DraftDrawn = P { $name }
DraftLegend = V vinta · S persa · P pari · – non giocata
DraftPlaying = gioca contro { $name }
DraftVersus = contro { $name }
DraftLineLost = Connessione persa. Nuovo tentativo…
DraftHousePicks = Quando il tempo scade, la casa sceglie per te.
DraftNoConnection = Nessuna connessione
DraftNowPick = Il tuo draft è in corso · Busta { $pack }, scelta { $pick }
DraftNowBuild = Il tuo draft è in corso · Costruisci il tuo mazzo
DraftNowRound = Il tuo draft è in corso · Turno { $round }
DraftNowPod = Il tuo tavolo di draft attende l’avvio
DraftAway = In tua assenza la casa ha scelto: { $names }
DraftNewer = Questo draft richiede una versione più recente di Baylee.
