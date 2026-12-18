PlayerCount = { $count } giocatori
LobbyGuide = Scegli il tuo deck, poi unisciti a un tavolo o aprine uno.
LobbyCounts =
    { $count } { $count ->
        [one] deck
       *[other] deck
    } · { $tables } { $tables ->
        [one] tavolo corrispondente
       *[other] tavoli corrispondenti
    }
PlayOffline = Gioca offline
PlayingOffline = Offline: i tuoi deck e un tavolo di IA della casa
PlayTheHouse = Gioca contro la casa
SeatHouse = IA della casa
RoomPassword = PASSWORD STANZA
PlayClearFilters = Cancella filtri
Join = Unisciti
SeatToAi = → IA
SeatToOpen = → aperto
SeatToLlm = → modello linguistico
RoomLlmPlays = Modello linguistico: { $model }, livello { $effort }
RoomLlmEffortOwn = quello del modello
RoomLlmNoEfforts = Questa build non conosce livelli per questo modello.
RoomLlmRemove = Rimuovi il modello
RoomLlmStarting = Il suo bridge prende il posto quando la stanza lo indica come aperto.
HostedEntry = Agente del gateway
HostedTitle = Agente del gateway per il posto { $seat }
HostedIntro = Scegli un agente. Il gateway invia i dati di gioco di questo posto al fornitore scelto.
HostedAsking = Richiesta al gateway…
HostedNone = Questo gateway non offre modelli ospitati al momento.
HostedBackAt = torna da { $time }
HostedNotNow = non disponibile ora
HostedStarting = Avvio…
HostedReady = Pronto
HostedFailed = Modello ospitato non riuscito: { $reason }
HostedNoReason = nessun motivo fornito
HostedDataGoesTo = I dati della partita vanno a { $vendor }
HostedTakeBack = Riprendi
GameLlmTitle = Posti dei modelli linguistici (debug: dalla prossima decisione)
GameLlmHouse = IA della casa
SeatOpen = posto { $seat } · aperto
SeatAi = posto { $seat } · IA ({ $difficulty })
SeatTaken = posto { $seat } · { $player }
SeatYours = posto { $seat } · { $player } (tu)
Seated = { $count }/{ $total } seduti
SeatCount = { $count } posti
PlayAgain = Gioca di nuovo
PlayAsGuest = Gioca come ospite
JoiningAsGuest = ingresso come ospite…
PlayingAsGuest = giochi come ospite
PlayingAgain = nuova partita…
OpponentSatDown = un avversario si è seduto
GameEnded = la partita è finita
RoomDraft = Impostazioni non salvate · applica le modifiche prima di iniziare.
RoomTitle = Il tuo tavolo
RoomName = Nome stanza
RoomRules = Regole e posizione iniziale
RoomHostHelp = Prepari il tavolo. I giocatori scelgono i propri deck e confermano di essere pronti.
RoomOfflineHelp = Scegli deck e forza dell’IA. Se vuoi, modifica le regole iniziali, poi avvia la partita.
RoomGuestHelp = L’ospite prepara il tavolo. Scegli il deck qui sotto, poi indica che sei pronto.
RoomPlayers = Giocatori e posti
RoomLife = Punti vita iniziali
RoomBoard = Trova permanenti iniziali
RoomStartingCards = Carte iniziali · { $count }
RoomApply = Applica impostazioni
RoomLockHelp = Lascia vuoto per mantenere la password attuale. Le modifiche hanno effetto con Applica impostazioni.
RoomUnlock = Rimuovi password
RoomTemplate = Modello iniziale
RoomCardAppearance = Edizione e finitura
RoomCardCounters = Segnalini iniziali
RoomCounterKind = Tipo di segnalino
RoomCounterHint = +1/+1, -1/-1, loyalty, lore, time, charge, poison, energy, rad, lifelink, level, flying, shadow, indestructible, hone; qualsiasi coppia +X/+Y o -X/-Y; custom:ID
RoomAddCounter = Aggiungi segnalino
RoomRemoveCard = Rimuovi carta
RoomNoCardMatches = Nessun permanente corrispondente.
RoomFast = Inizio con cinque terre
RoomPlanechase = Planechase · non disponibile: carte planari e dado planare non sono ancora implementati.
RoomSuccession = Se l’ospite lascia, subentra il giocatore presente da più tempo.
RoomPickDeck = Scegli un deck
RoomDefault = Usa predefinito
RoomNoDeck = Nessun deck selezionato
PlayableOnly = Solo giocabili
GameLogTitle = Registro di gioco
GameLogEmpty = Non è ancora successo nulla
GameLogNewBelow = Nuove righe sotto
GameLogLatest = Torna alle ultime
GameLogTurnLines =
    { $count ->
        [one] { $count } riga
       *[other] { $count } righe
    }
SeatNumbered = Posto { $seat }
SeatSideNone = nessuna squadra
SeatSide = squadra { $team }
GameClosedVerdict = La partita è stata terminata
GameClosedReason = Un amministratore l’ha terminata: { $reason }
PlayFormatAlchemy = Alchemy
PlayFormatBrawl = Brawl
PlayFormatCommander = Commander
PlayFormatCompetitiveBrawl = Competitive Brawl
PlayFormatDuel = Duel Commander
PlayFormatFuture = Future Standard
PlayFormatGladiator = Gladiator
PlayFormatHistoric = Historic
PlayFormatLegacy = Legacy
PlayFormatModern = Modern
PlayFormatOathbreaker = Oathbreaker
PlayFormatOldschool = Old School
PlayFormatPauper = Pauper
PlayFormatPauperCommander = Pauper Commander
PlayFormatPenny = Penny Dreadful
HostedBusy = Tutti i posti occupati
HostedLimit = Quota esaurita
HostedChecking = Verifica della connessione
HostedOff = Disattivato dal gateway
HostedAuth = Il gateway deve accedere
HostedCheckFailed = Verifica della connessione non riuscita
