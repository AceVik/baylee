ReportButton = Segnala un problema
ReportKindBug = Bug
ReportKindImprovement = Suggerimento
ReportKindFeedback = Feedback
ReportKindCrash = Crash
ReportKindOther = Altro
ReportTextHint = Cosa è successo e cosa ti aspettavi?
ReportChars = { $count } / { $max } caratteri
ReportTextTooLong = Il testo supera { $count } caratteri.
ReportIncludeHeading = Invia anche (memorizzato su questo dispositivo):
ReportAlways = Sempre inviati: il testo, la versione del client e l’ID della partita. Il gateway aggiunge la propria registrazione della partita, senza nomi.
ReportAlwaysLocal = Sempre inviati: il testo e la versione del client.
ReportCatSystem = Sistema e hardware
ReportCatSystemHint = Piattaforma, numero di CPU, GPU, finestra e margini, lingua, tempo per fotogramma, FPS e uso della cache delle carte.
ReportCatGame = Il tavolo come lo vedi
ReportCatGameHint = La tua vista del campo, la domanda aperta e la tua selezione. Nulla che ti sia nascosto.
ReportCatLog = Il tuo registro di gioco
ReportCatLogHint = I nomi degli altri giocatori sono sostituiti da Giocatore A, Giocatore B, …
ReportCatSettings = Impostazioni
ReportCatSettingsHint = Lingua, impostazioni dello schermo, tasti e risposte permanenti. Nessun nome, indirizzo o token.
ReportCatScreenshot = Immagine della finestra Baylee
ReportCatScreenshotHint = Solo la finestra di Baylee, com’era all’apertura di questo modulo: mai il desktop, altri programmi o finestre. Può mostrare i nomi degli altri giocatori.
ReportCatNothing = (nulla da inviare qui)
ReportCatNoShotOnWeb = (la versione browser non acquisisce immagini)
ReportCatScreenshotHintWeb = Il client browser non può acquisire la sua finestra, quindi i report inviati da qui non includono mai uno screenshot. Questa impostazione si applica ai report del client desktop.
ReportShotSize = { $width } × { $height }, { $kilobytes } KB
ReportCrashesBox = Invia automaticamente report di crash
ReportPreviewShow = Cosa viene inviato
ReportPreviewHide = Nascondi anteprima
ReportSend = Invia
ReportClose = Chiudi
ReportSending = Invio…
ReportPreparing = Preparazione allegati…
ReportSent = Grazie. Report { $id } ricevuto.
ReportsUnavailable = Questo gateway non accetta report al momento.
ReportSignInAgain = La sessione è terminata. Accedi di nuovo e invia il report.
ReportTooLarge = Il report è troppo grande. Escludi l’immagine della finestra o il registro e riprova.
ReportTooMany = Troppi report in poco tempo. Aspetta un po’, poi riprova.
ReportUnreachable = Gateway non raggiungibile. Il report è ancora qui.
ReportNotPassedOn = Il gateway non ha potuto inoltrare il report. È ancora qui; riprova più tardi.
ReportFailed = Impossibile inviare il report. Riprova più tardi.
ReportNeedsSession = Accedi a un gateway per inviare un report. Il client non conosce altri indirizzi a cui inviarlo.
ReportGoesDirect = Non hai effettuato l’accesso, quindi il report va direttamente a Baylee su { $url }, senza account.
ReportsDirectUnavailable = Al momento non si accettano report inviati direttamente da un client. Accedi a un gateway per inviarlo.
ReportDirectUnreachable = Indirizzo dei report non raggiungibile. Il report è ancora qui.
ReportRecordBox = Allega l’intera registrazione della partita
ReportRecordHint = Ogni mossa della partita ospitata da questo dispositivo, a partire dal rimescolamento ({ $kilobytes } KB). Mostra le carte di ogni posto, incluse mani nascoste, grimori e carte a faccia in giù. Non contiene nomi. Ti verrà chiesto di nuovo per ogni report.
ReportRecordNever = Non proporre mai di allegare la registrazione di una partita
ReportConfirmTitle = Inviare questo report?
ReportConfirmTo = A: { $url }
ReportConfirmText =
    Il tuo testo ({ $count } { $count ->
        [one] carattere
       *[other] caratteri
    }) e la versione di questa build
ReportConfirmPart = e: { $label }
ReportConfirmRecord = e l’intera registrazione della partita ospitata da questo dispositivo ({ $kilobytes } KB): le carte di ogni posto, anche quelle nascoste
ReportConfirmDevice = e un ID casuale creato dal dispositivo per i report, per collegare quelli dello stesso dispositivo; mai nome, account o indirizzo
ReportConfirmSend = Invia ora
ReportConfirmBack = Indietro
ReportRecordLeftOut = La registrazione della partita era troppo grande per essere allegata ed è stata esclusa.
ReportLeaked = Non inviato: il report contiene { $secret }. Rimuovilo e riprova.
ReportTrimmed = Per rispettare il limite di dimensione, l’immagine della finestra o le righe più vecchie del registro sono state escluse.
ReportAttachments = Allegati
ReportAttachmentsCount = { $count } di { $total }
ReportSmallLine = { $count } / { $max } caratteri · # una carta · @ un giocatore
ReportNowhere = Nessuna destinazione
ReportWhatIsSent = Cosa viene inviato
ReportRefHand = Mano
ReportRefBattlefield = Campo di battaglia
ReportRefStack = Pila
ReportRefGraveyard = Cimitero
ReportRefExile = Esilio
ReportRefCommand = Comando
ReportRefShown = Mostrate
ReportRefLibraryTop = Cima del grimorio
ReportRefLogged = Viste in questa partita
ReportRefYours = tue
ReportConfirmCardRefs =
    { $count ->
        [one] { $count } riferimento a una carta
       *[other] { $count } riferimenti a carte
    }
ReportConfirmPlayerNames =
    { $count ->
        [one] { $count } nome di giocatore
       *[other] { $count } nomi di giocatori
    }
ReportGoesGateway = Va a { $gateway } con la tua sessione
ReportAccountBug = Baylee associa questa segnalazione di errore al tuo account. Dal 1° gennaio 2027 alle 00:00 (ora di Berlino), ogni nuova segnalazione conta una volta sola.
ReportAiAsk = Verifica con IA
ReportAiConsent = Su richiesta, Central invia descrizione ed estratto del registro a { $provider }. Ometti dati personali. Il parere viene allegato salvo rimozione.
ReportAiDraftConsent = Central invia solo la descrizione a { $provider }. Ometti dati personali. Il parere viene allegato salvo rimozione.
ReportAiPending = Verifica in corso… Puoi inviare senza esito.
ReportAiFailed = IA non disponibile. Puoi inviare comunque.
ReportAiWarning = Possibile equivoco sulle regole · Parere IA non verificato allegato. Puoi inviare comunque.
ReportAiAttached = Parere IA allegato · Non verificato
ReportAiRemove = Rimuovi parere
ReportOpen = Segnala un problema
ReportTopic = Categoria
ReportDescription = Descrizione
ReportReview = Verifica
ReportRetry = Riprova
ReportDelivered = Report inviato
ReportCopyId = Copia ID del report
ReportCopyFailed = Impossibile copiare negli appunti.
ReportDeliveryFailed = Report non inviato
ReportSavedDraft = La bozza resta disponibile per questa sessione.
