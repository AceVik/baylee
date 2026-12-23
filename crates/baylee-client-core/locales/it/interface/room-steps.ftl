RoomStepsHint = Di’ cosa deve cambiare al tavolo. Vedi ogni modifica prima e decidi tu. L’IA riceve le tue parole e i posti in numeri, e nomi solo se li scrivi tu.
RoomStepsPrompt = es. Alterna le due squadre ai posti
RoomStepsMore = Cosa deve essere diverso?
RoomStepsTitle = Proposta
RoomStepsGroupLeaves = Rimuovi dal tavolo
RoomStepsGroupSeats = Posti e squadre
RoomStepsGroupPlayers = IA e mazzi
RoomStepsGroupRules = Regole e inizio
RoomStepsGroupRoom = Stanza
RoomStepsGroupHost = Nuovo host
RoomStepsNow = Ora
RoomStepsThen = Dopo
# Arguments: what, from, to
RoomStepsChange = { $what }: { $from } → { $to }
# Arguments: seat
RoomStepsSeat = Posto { $seat }
# Arguments: seat
RoomStepsAiAt = IA al posto { $seat }
RoomStepsSeating = Nuova disposizione
RoomStepsSpread = Alternare le squadre ai posti
# Arguments: player
RoomStepsFix = { $player } tiene questo posto
# Arguments: player
RoomStepsUnfix = { $player } può di nuovo cambiare posto
# Arguments: player, what
RoomStepsStart = { $player } inizia con { $what }
# Arguments: player, what
RoomStepsStartMore = { $player } inizia anche con { $what }
RoomStepsCardUnknown = una carta sconosciuta
# Arguments: player
RoomStepsStartPlain = { $player } inizia secondo le regole, senza extra
# Arguments: player, other
RoomStepsStartLike = { $player } inizia come { $other }
# Arguments: player, decks
RoomStepsDeck = Mazzo per { $player }: { $decks }
# Arguments: count, player, decks
RoomStepsDecks =
    { $count ->
        [one] Mazzo per { $player }: { $decks }
        [many] { $count } mazzi per { $player }, se ne estrae uno: { $decks }
       *[other] { $count } mazzi per { $player }, se ne estrae uno: { $decks }
    }
# Arguments: player
RoomStepsDeckOwn = { $player } gioca il suo mazzo predefinito
# Arguments: player
RoomStepsRemove = Rimuovi { $player } dal tavolo
# Arguments: player
RoomStepsRemoveNote = { $player } saprà che lo hai deciso tu e potrà sedersi di nuovo.
# Arguments: player
RoomStepsHost = { $player } diventa l’host
# Arguments: player
RoomStepsHostNote = Dopo, solo { $player } potrà gestire questa stanza e restituirla.
RoomStepsReady = Sei pronto
RoomStepsNotReady = Non sei pronto
RoomStepsBegin = Avvia la partita
RoomStepsModel = Modello di IA
RoomStepsAlready = È già così
RoomStepsForGood = Definitivo
RoomStepsNews = Ricontrollato
RoomStepsNoRemove = Per rimuovere qualcuno, dillo chiaramente e indica la persona.
RoomStepsNoPlayerDeck = Ogni giocatore sceglie il proprio mazzo.
RoomStepsNoPlayerName = Ogni giocatore sceglie il proprio nome.
RoomStepsNoPlayerReady = Ogni giocatore dice da sé quando è pronto.
# Arguments: control
RoomStepsNoPassword = La password la imposti solo tu, in «{ $control }».
RoomStepsNoClock = L’orologio non si può cambiare in una stanza aperta.
RoomStepsNoSpectators = Gli spettatori non si possono cambiare in una stanza aperta.
RoomStepsNoCardDetails = Segnalini e immagini delle carte iniziali li imposti a mano.
RoomStepsNoOwnModel = La tua IA la colleghi e scolleghi a mano.
RoomStepsNoLeave = La stanza la lasci tu.
RoomStepsNoUnclear = Una parte non era chiara. Dilla in un altro modo.
RoomStepsNoStart = La partita inizia solo se lo dici chiaramente.
RoomStepsNoOther = La stanza non ha un’impostazione per questo.
RoomStepsNoSeat = Questo posto non esiste.
RoomStepsNoGone = Nel frattempo il posto è di qualcun altro.
RoomStepsNoTaken = Questo posto è di un giocatore.
RoomStepsNoNobody = A questo posto non c’è nessuno.
RoomStepsNoModelMove = Un modello di IA resta al suo posto.
RoomStepsNoMoves = In questa stanza non si può spostare nessuno.
RoomStepsNoTeams = Non ci sono ancora due squadre.
RoomStepsNoPersonStays = Un giocatore perderebbe il posto.
RoomStepsNoGiantSeats = Two-Headed Giant ha quattro posti.
RoomStepsNoGiantLife = Two-Headed Giant inizia con 30 o 60 punti vita, uguali per tutti.
RoomStepsNoCard = Il client non conosce una di queste carte.
RoomStepsNoManyCards = Troppe carte iniziali per un posto.
RoomStepsNoDeck = Nessun mazzo adatto trovato.
# Arguments: deck
RoomStepsNoDeckFits = «{ $deck }» non è adatto a questa stanza.
RoomStepsNoOneDeck = Tu giochi un solo mazzo.
RoomStepsNoManyDecks = Troppi mazzi per un’IA.
RoomStepsNoOldServer = Questo server non può ancora farlo.
RoomStepsNoWhichModel = Di’ quale modello di IA intendi.
RoomStepsNoModel = Qui non è disponibile nessun modello di IA.
RoomStepsNoName = Questo nome non è consentito.
RoomStepsNoTeam = Questa squadra non esiste.
RoomStepsNoPerson = Solo un giocatore può essere l’host.
RoomStepsNoLocal = Funziona solo in una stanza su un server.
RoomStepsNoReady = Non sono ancora tutti pronti.
RoomStepsNoHostReady = Con un mazzo sei sempre pronto. La partita aspetta che tu la avvii.
RoomStepsNoFreeSeats = C’è ancora un posto libero.
RoomStepsNoOneSide = Sarebbero tutti nella stessa squadra.
RoomStepsNoWay = La stanza non lo consente.
# Arguments: count
RoomStepsAccept =
    { $count ->
        [one] Accetta { $count } modifica
        [many] Accetta { $count } modifiche
       *[other] Accetta { $count } modifiche
    }
RoomStepsRefuse = Rifiuta
RoomStepsRefused = Rifiutato, non è cambiato nulla. Di’ cosa deve essere diverso.
RoomStepsChanged = La stanza è cambiata. Le righe segnate sono state ricontrollate.
# Arguments: piece
RoomStepsUnsure = Non ho preso «{ $piece }» per il nome di un giocatore, perché qui è ambiguo. Indica invece il posto.
RoomStepsNothing = L’assistente non ha trovato nulla da cambiare.
RoomStepsDraft = Prima salva o annulla le tue modifiche.
RoomStepsAsking = L’assistente sta ancora pensando.
RoomStepsNoLine = Nessuna modifica possibile è selezionata.
RoomStepsNoEffect = Insieme, queste modifiche lasciano la stanza com’è.
# Arguments: done, count
RoomStepsRunning = Passo { $done } di { $count }
RoomStepsStopping = Si ferma dopo questa modifica
RoomStepsStop = Ferma
# Arguments: count
RoomStepsDone =
    { $count ->
        [one] { $count } modifica fatta
        [many] { $count } modifiche fatte
       *[other] { $count } modifiche fatte
    }
RoomStepsUndone = Annullato. La stanza è come prima.
RoomStepsUndonePart = Annullato, tranne questo:
RoomStepsStayPlayer = Un giocatore che se n’è andato non torna da solo.
RoomStepsStayModel = Un modello di IA che se n’è andato non torna da solo.
RoomStepsStayDecks = Questo dispositivo non conosce i mazzi precedenti dell’IA.
RoomStepsStayOwnDeck = Il tuo mazzo resta com’è ora.
RoomStepsStayList = Questo dispositivo non conosce la lista delle carte bandite precedente.
RoomStepsStayReady = I giocatori devono dire di nuovo che sono pronti.
# Arguments: done, count
RoomStepsStopped = Fermato. Passi fatti: { $done } di { $count }.
# Arguments: change
RoomStepsStoppedAt = Non fatto: { $change }
# Arguments: change
RoomStepsOpen = Non confermato: { $change }
RoomStepsStopRefused = La stanza non l’ha accettato.
RoomStepsStopLost = Il server non era raggiungibile. La modifica potrebbe essere stata fatta.
RoomStepsStopUnseen = La stanza non mostra ancora questa modifica. Potrebbe essere stata fatta.
RoomStepsStopChanged = Nel frattempo qualcun altro ha cambiato la stanza.
RoomStepsStopHost = Hai fermato tu.
# Arguments: control
RoomStepsPassword = Le password non vanno mai all’IA. La tua la imposti in «{ $control }».
RoomStepsTurns = Alterna le squadre
RoomStepsTurnsWords = Alterna le squadre ai posti
RoomStepsTeams = Due squadre
RoomStepsTeamsWords = Forma due squadre, alternate ai posti
RoomStepsFill = Completa con IA
RoomStepsFillWords = Dai i posti liberi a IA con mazzi adatti
RoomStepsQuick = Partita più breve
RoomStepsQuickWords = Iniziate con 30 punti vita e un mulligan gratuito
