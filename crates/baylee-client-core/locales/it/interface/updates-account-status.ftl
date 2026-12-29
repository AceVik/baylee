UpdateCopied = Copiato
UpdateNoSpace = Spazio libero insufficiente per installare l’aggiornamento (servono { $need }, liberi { $free }).
UpdateHintNetwork = Controlla la connessione; Baylee riprende da dove si è fermato.
UpdateHintServer = Il server di download ha restituito un errore; riprovare tra poco di solito aiuta.
UpdateStatAverage = media { $rate }
UpdateStatPeak = picco { $rate }
UpdateStatStreams =
    { $count ->
        [one] { $count } connessione
       *[other] { $count } connessioni
    }
UpdateStatResumed = ripreso a { $size }
UpdateRetrying = Problema di connessione ({ $why }) – nuovo tentativo tra { $secs } s, tentativo { $attempt } di { $of }
UpdateConnecting = Connessione…
UpdateRetryNow = Riconnessione (tentativo { $attempt } di { $of })…
UpdateTransferSpeed = Velocità di trasferimento
UpdateTookSeconds = { $secs } s
UpdateTookMinutes = { $mins } min { $secs } s
UpdateAgoNow = ora
UpdateAgoMinutes = { $count } min fa
UpdateAgoHours = { $count } h fa
UpdateAgoDays =
    { $count ->
        [one] { $count } giorno fa
       *[other] { $count } giorni fa
    }
UpdateLastChecked = Ultimo controllo { $when }
UpdateDetailVersion = Versione: { $from } → { $to }
UpdateDetailTarget = Destinazione: { $target }
UpdateDetailSize = Dimensione: { $size }
UpdateDetailPublished = Pubblicato: { $date }
UpdateDetailVerified = Firma verificata (Ed25519 + SHA-256)
UpdateDetailTook = Trasferimento: { $elapsed } · media { $avg } · picco { $peak }
UpdateDetailRetries =
    { $count ->
        [one] { $count } tentativo
       *[other] { $count } tentativi
    }
SignOut = Esci
DeleteAccount = Elimina account
DeleteAccountQuestion = Elimini l’account { $account }?
DeleteAccountHint = L’account, i suoi deck e impostazioni vengono eliminati definitivamente da questo gateway e ogni dispositivo connesso viene disconnesso. Inserisci la password per confermare.
DeleteGuestHint = L’ospite, i suoi deck e impostazioni vengono eliminati definitivamente da questo gateway.
DeleteAccountConfirm = Elimina definitivamente
DeleteAccountNeedsPassword = inserisci la password
YourDecks = I tuoi deck
NewDeck = Nuovo deck
NewDeckShort = Deck
AddStarterDeck = Aggiungi il deck iniziale
NoDecksYet = nessun deck – aggiungi quello iniziale
Edit = Modifica
Delete = Elimina
Tables = Tavoli
Search = CERCA
SearchTables = Tavolo o ospite…
SearchCards = Nome, tipo, testo…
DoSearch = Cerca
Refresh = Aggiorna
OpenATableFor = Apri un tavolo per
NoTablesOpen = I tavoli sono tranquilli per ora. Apri il tuo e invita qualcuno a giocare.
OfflineReadyToPlay = Gioca subito contro l’IA della casa o crea un tavolo per scegliere posti e squadre.
GatewayUnreachable = Il gateway non risponde. Nuovo tentativo…
GatewayBack = Il gateway è tornato.
NoNewGames = Nessuna nuova partita può iniziare ora – il server potrebbe aggiornarsi. Le partite in corso continuano.
NoTableMatches = Nessun tavolo corrisponde a «{ $query }»
NoTableMatchesFilters = Nessun tavolo corrisponde ai filtri
Ready = Pronto
NotReady = Non pronto
Start = Inizia
Leave = Lascia
UseMyDeck = usa il mio deck
MakeHost = rendi ospite
SitHere = siediti qui
AiNovice = Novizio
AiCasual = Occasionale
AiSteady = Costante
AiSharp = Acuto
AiExpert = Esperto
AiSeer = Veggente (sleale)
PageBack = ‹ Indietro
PageMore = Altro ›
PageOf = { $first }–{ $last } di { $total }
WaitingFor = in attesa di { $player }
WaitingForYou = in attesa di te
AllReady = tutti pronti
Locked = bloccato
StateWaiting = in attesa
StatePlaying = in partita
StateOver = terminato
TableOpenWaiting = il tuo tavolo { $table } è aperto – in attesa di un avversario
TableOpenHouseWaiting = il tuo tavolo è aperto – sistema i posti e inizia
TakingYourSeat = prendi posto…
BackToLobby = Torna alla lobby
SignedIn = connesso
SignedOut = disconnesso
NeedUsernameAndPassword = inserisci nome utente e password
UsernameInvisible = il nome utente contiene un carattere invisibile
UsernameCharacters = un nome utente contiene solo lettere A–Z, cifre e _ - .
UsernameLength = un nome utente ha da 3 a 24 caratteri
UsernameEdge = un nome utente inizia e finisce con una lettera o cifra
UsernameDoubled = un nome utente non contiene due caratteri _ - . consecutivi
YourUsernameIs = connesso – il tuo nome utente è { $username }; l’indirizzo funziona fino alla fine del 2026
ContinueAsGuest = Continua come { $handle }
GuestName = NOME OSPITE
GuestDefaultName = Ospite
GuestNotice = Giochi come ospite. Questo account e i suoi deck vengono eliminati circa 30 giorni dopo l’ultima visita.
GuestEnded = questo ospite è terminato – gioca come nuovo ospite o accedi
NoGuests = questo gateway non accetta ospiti
GuestSignOutQuestion = Disconnettere { $name }?
GuestSignOutHint = Un ospite non può accedere di nuovo. Uscendo elimini ora questo ospite e i suoi deck.
GuestSwitchGatewayQuestion = Cambiare gateway?
GuestSwitchGatewayHint = Questo ospite esiste solo su questo gateway e non può accedere di nuovo. Cambiando elimini ora l’ospite e i suoi deck.
NeedDisplayName = inserisci un nome visualizzato
BannedUntil = Questo account è bandito fino a { $until }. Motivo: { $reason }
BannedForGood = Questo account è bandito. Motivo: { $reason }

HomeUpdateComing = Aggiornamento in arrivo
HomeUpdateReady = Riavvia per aggiornare
NewerGatewayAwaited = Questo gateway usa una versione più recente. La tua è in preparazione e arriverà da sola.
NewerGatewayArriving = Questo gateway usa una versione più recente. La tua è in download.
NewerGatewayReady = Questo gateway usa una versione più recente. La tua è pronta: riavvia Baylee.
UpdateExpecting = La versione { $version } è in preparazione e arriverà da sola
PageReload = Ricarica
UpdateReadyAfterGame = Aggiornamento { $version } pronto – si installa all’uscita dopo la tua partita
UpdateWaitsForGame = Il tuo aggiornamento è pronto. Aspetta la partita in corso e si installa quando esci dopo di essa.
UpdatePreparing = La versione { $version } è in preparazione
NewerGatewayPreparing = Questo gateway usa una versione più recente. La tua è in preparazione.
