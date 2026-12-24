VaultTitle = Cassaforte locale cifrata
VaultExplain = La password dell’account sblocca le chiavi chat locali. Dopo un ripristino della password, usa la precedente password della cassaforte. Una nuova password protegge le stesse chiavi. Ripetila nell’ultimo campo. Creare una cassaforte aggiunge un nuovo dispositivo chat. Ospiti e schede browser conservano le chiavi solo in memoria.
VaultOpen = Sblocca chat
VaultPassword = Password cassaforte
VaultPasswordAgain = Ripeti nuova password cassaforte
VaultPasswordMismatch = Le due nuove password della cassaforte non coincidono.
VaultNewPassword = Nuova password cassaforte (facoltativa)
VaultUnlock = Sblocca / cambia password cassaforte
VaultCreate = Crea nuova cassaforte cifrata
VaultConfirmCreate = Conferma: crea un nuovo dispositivo chat
VaultLater = Continua senza chat · Esc
VaultWorking = Sblocco… Puoi continuare a giocare mentre termina.
VaultWrongPassword = Impossibile sbloccare: password originale errata o cassaforte danneggiata. Nulla è stato sostituito.
VaultMissing = Nessuna cassaforte cifrata trovata. Puoi crearne una nuova.
VaultBusy = Un’altra operazione sulla cassaforte o un altro processo Baylee la sta ancora usando.
VaultExists = Esiste già una cassaforte o dati chat. Lo sblocco conserva le chiavi esistenti.
VaultFailed = Impossibile leggere o salvare la cassaforte in sicurezza. I dati esistenti sono stati conservati.
MessageDropped = Un messaggio non ha superato la verifica ed è stato scartato
UnknownDevice = Un messaggio di { $player } proveniva da un dispositivo non verificabile ed è stato scartato
MisaddressedDropped = Un messaggio che non apparteneva a questa conversazione è stato scartato
DeviceAdded = { $player } ha aggiunto un dispositivo ({ $device } · { $date })
DeviceRemoved = { $player } ha rimosso un dispositivo
VerifyAgain = I dispositivi di { $player } sono cambiati · Verifica di nuovo
VerifyToSend = Il tuo messaggio attende che tu verifichi i dispositivi di { $player } · apri il lucchetto
VerifyToRead = { $player } ha scritto da dispositivi che non hai ancora verificato · apri il lucchetto per leggere
OwnDeviceAdded = Un nuovo dispositivo è stato aggiunto al tuo account: { $device } · { $date }. Non sei tu? Rimuovilo in Impostazioni → Chat e privacy → I tuoi dispositivi; l’amministratore del gateway può reimpostare la password.
RosterMismatch = Il server ha elencato qualcuno che non è a questo tavolo; il messaggio non gli è stato inviato
NoChatHere = { $player } non ha la chat su questo server e non vedrà i tuoi messaggi al tavolo
NoChatYet = { $player } non ha ancora configurato la chat · il messaggio attende che lo faccia
SendFailed = Non inviato
SendNotAllowed = Non puoi scrivere in questa conversazione
SendTooLarge = Messaggio troppo lungo
SendRecipientFull = Ha troppi messaggi in attesa; riprova più tardi
SendStale = L’orologio del computer è errato, quindi il messaggio è stato rifiutato
ChatOff = Questo server non ha la chat
SendRefused = Il server ha rifiutato il messaggio
UnknownCommand = Comando sconosciuto /{ $command } – /help li elenca
MissingName = /{ $command } richiede un nome
MissingText = /{ $command } richiede un messaggio
NoTable = Non sei seduto a un tavolo
NoTeam = Questo tavolo non ha squadre
NoGroup = Non c’è un gruppo a cui scrivere
NoGroupNumber = Non hai un gruppo numero { $number }
NoReply = Nessuno ti ha ancora scritto in privato
NoSuchPlayer = Nessuno chiamato «{ $name }» tra amici, messaggi privati recenti o a questo tavolo
AmbiguousName = «{ $name }» potrebbe essere: { $candidates }
GuestsCannot = Gli ospiti non hanno lista amici o gruppi
PrivateCard = L’identità di quella carta non spetta a te condividerla
OwnCardHint = Stai nominando una carta che solo tu puoi vedere
MemberJoined = { $player } si è unito al gruppo (avviso del server)
MemberLeft = { $player } ha lasciato il gruppo (avviso del server)
GroupRenamed = Il gruppo ora si chiama { $group } (avviso del server)
OwnerNow = { $player } ora è proprietario del gruppo (avviso del server)
Invited = Invitato { $player }
InviteDeclined = { $player } ha rifiutato
WhoLine =
    { $count ->
        [one] { $player } · { $count } dispositivo
       *[other] { $player } · { $count } dispositivi
    }
WhoNobody = Nessun altro è in questa conversazione
Cleared = Cronologia cancellata su questo dispositivo
Muted = Notifiche della conversazione disattivate
Unmuted = Notifiche della conversazione riattivate
Ignoring = Messaggi di { $player } nascosti su questo dispositivo
NotIgnoring = Messaggi di { $player } mostrati di nuovo
NickSet = { $player } ora appare come { $nick } su questo dispositivo
NickCleared = { $player } appare di nuovo con il proprio nome
HiddenLines = { $count } messaggi nascosti
HiddenLine = 1 messaggio nascosto
EncryptedTo =
    Cifrato per { $count } { $count ->
        [one] giocatore
       *[other] giocatori
    } ({ $devices } { $devices ->
        [one] dispositivo
       *[other] dispositivi
    })
NoteOneDevice = 1 dispositivo
NoteDevices = { $count } dispositivi
NoteOnePerson = 1 persona
NotePeople = { $count } persone
EncryptedWith =
    Cifrato end-to-end · { $player } ({ $count } { $count ->
        [one] dispositivo
       *[other] dispositivi
    })
NoticeBody =
    I messaggi sono cifrati end-to-end per i dispositivi destinatari elencati. Confronta i numeri di sicurezza tramite un canale fidato: il gateway fornisce le chiavi del primo contatto e l’appartenenza a gruppi e tavoli, quindi un gestore malevolo può falsificare i destinatari. Le sole chiavi verificate non verificano l’appartenenza al gruppo. Il server conserva i messaggi cifrati fino a { $count } { $count ->
        [one] giorno
       *[other] giorni
    } fino alla consegna e vede chi scrive a chi, nomi dei gruppi e stato online. Una segnalazione invia il messaggio ai moderatori. Chiunque possa usare il tuo dispositivo sbloccato può leggerne la cronologia chat.
KeysInPasswordVault = Le tue chiavi sono cifrate localmente. La password dell’account sblocca la cassaforte; reimpostarla non può recuperarla. Conserva la password originale finché non hai cambiato anche quella della cassaforte.
KeysInCentralVault = Le chiavi chat sono cifrate nel tuo account Baylee. Una sessione dell’account usa l’identità chat condivisa; l’accesso ripristina l’archivio cifrato e le consegne in attesa.
CentralDeviceSignOut = Esci dall’account per disconnettere questa installazione. L’identità chat condivisa resta disponibile sul prossimo dispositivo.
ArchivePending = Backup chat in attesa · mantieni online questo dispositivo
ArchiveFailed = Backup chat non riuscito · le ultime modifiche potrebbero esistere solo su questo dispositivo
ArchiveSaved = Il backup della chat di questo dispositivo è stato eseguito
KeysInMemory = Le chiavi sono conservate solo in memoria e si perdono alla chiusura di Baylee.
SafetyCompare = Confronta questi numeri con { $player }, di persona o a voce. Se coincidono, segna come verificato.
SafetyVerified = Verificato
SafetyNotVerified = Non verificato
ToastFriendRequest = { $player } vuole diventare tuo amico
ToastFriendAccepted = { $player } ha accettato la tua richiesta di amicizia
ToastJoinInvite = { $player } ti invita a { $table }
ToastWatchInvite = { $player } ti invita a guardare { $table }

# An invite to a booster draft that waits for players.
# Arguments: player, table
ToastDraftInvite = { $player } ti invita a un booster draft: { $table }
ToastGroupInvite = { $player } ti invita al gruppo { $group }
ToastGroupInvited = Sei invitato al gruppo { $group }
ToastReported = Segnalato. Grazie.
ToastWhisper = { $player } ti scrive: { $message }
ToastWhisperQuiet = { $player } ti ha scritto in privato
ToastMention = { $player } ti ha menzionato
ToastGroupLine = { $player } ha scritto in { $group }
ToastOnline = { $player } è online
ToastTooManyDevices = Questo account ha già il massimo di dispositivi chat; rimuovine uno in Impostazioni → Chat e privacy
ToastRegisterFailed = Impossibile avviare la chat su questo dispositivo
ToastDeviceRemoved = Questo dispositivo è stato rimosso dalla tua chat; la sua cronologia è stata eliminata
ToastRefused = Il server ha rifiutato
ToastNoSuchPlayer = Non esiste un giocatore { $handle }
