### One thing the chat says.

VaultTitle = Verschlüsselter lokaler Tresor
VaultExplain = Das Account-Passwort entsperrt die lokalen Chat-Schlüssel. Nach einem Passwort-Reset brauchst du das bisherige Tresorpasswort. Ein optionales neues Passwort verschlüsselt dieselben Schlüssel neu. Beim Erstellen oder Importieren musst du das gewählte Passwort im letzten Feld wiederholen. Importquellen bleiben erhalten. Ein neuer Tresor erstellt ein neues Chat-Gerät; bisherige Schlüssel und Verläufe bleiben unangetastet. Gäste und Browser-Tabs halten Schlüssel nur im Arbeitsspeicher.
VaultOpen = Chat entsperren
VaultPassword = Tresorpasswort
VaultPasswordAgain = Neues Tresorpasswort wiederholen
VaultPasswordMismatch = Die neuen Tresorpasswörter stimmen nicht überein.
VaultNewPassword = Neues Tresorpasswort (optional)
VaultUnlock = Entsperren / Tresorpasswort ändern
VaultImportFile = Bisherige Schlüsseldatei importieren
VaultImportKeychain = Aus System-Schlüsselbund importieren (kann nach Zugriff fragen)
VaultCreate = Neuen verschlüsselten Tresor erstellen
VaultConfirmCreate = Bestätigen: neues Chat-Gerät erstellen
VaultLater = Ohne Chat fortfahren · Esc
VaultWorking = Wird entsperrt… Du kannst währenddessen weiterspielen.
VaultWrongPassword = Entsperren fehlgeschlagen: bisheriges Passwort falsch oder Tresor beschädigt. Nichts wurde ersetzt.
VaultMissing = Kein verschlüsselter Tresor oder importierbarer Schlüssel gefunden. Wähle einen Import oder erstelle ausdrücklich ein neues Gerät.
VaultBusy = Ein anderer Tresorvorgang oder Baylee-Prozess verwendet den Tresor noch.
VaultExists = Vorhandene Tresor- oder Chat-Daten gefunden. Entsperre oder importiere sie; sie werden nicht überschrieben.
VaultFailed = Der Tresor konnte nicht sicher gelesen oder gespeichert werden. Vorhandene Daten bleiben erhalten.
MessageDropped = Eine Nachricht hat die Prüfung nicht bestanden und wurde verworfen
UnknownDevice = Eine Nachricht von { $player } kam von einem Gerät, das nicht geprüft werden konnte, und wurde verworfen
MisaddressedDropped = Eine Nachricht, die nicht in dieses Gespräch gehörte, wurde verworfen
DeviceAdded = { $player } hat ein Gerät hinzugefügt ({ $device } · { $date })
DeviceRemoved = { $player } hat ein Gerät entfernt
VerifyAgain = Die Geräte von { $player } haben sich geändert · Erneut verifizieren
VerifyToSend = Deine Nachricht wartet, bis du die Geräte von { $player } verifizierst · öffne das Schloss
VerifyToRead = { $player } hat von Geräten geschrieben, die du noch nicht verifiziert hast · öffne das Schloss, um es zu lesen
OwnDeviceAdded = Deinem Account wurde ein neues Gerät hinzugefügt: { $device } · { $date }. Warst du das nicht? Entferne es unter Einstellungen → Chat & Privatsphäre → Deine Geräte; der Admin des Gateways kann dein Passwort zurücksetzen.
RosterMismatch = Der Server hat jemanden genannt, der nicht an diesem Tisch sitzt; deine Nachricht ging nicht an diese Person
NoChatHere = { $player } hat auf diesem Server keinen Chat und sieht deine Tischnachrichten nicht
NoChatYet = { $player } hat den Chat noch nicht eingerichtet · deine Nachricht wartet, bis es so weit ist
SendFailed = Nicht gesendet
SendNotAllowed = Du kannst in diesem Gespräch nicht schreiben
SendTooLarge = Diese Nachricht ist zu lang
SendRecipientFull = Beim Empfänger warten zu viele Nachrichten; versuch es später noch einmal
SendStale = Die Uhr deines Rechners geht falsch, deshalb wurde die Nachricht abgelehnt
ChatOff = Dieser Server hat keinen Chat
SendRefused = Der Server hat die Nachricht abgelehnt
UnknownCommand = Unbekannter Befehl /{ $command } – /help listet alle auf
MissingName = /{ $command } braucht einen Namen
MissingText = /{ $command } braucht eine Nachricht
NoTable = Du sitzt an keinem Tisch
NoTeam = Dieser Tisch hat keine Teams
NoGroup = Es gibt keine Gruppe, an die du schreiben kannst
NoGroupNumber = Du hast keine Gruppe mit der Nummer { $number }
NoReply = Dir hat noch niemand geflüstert
NoSuchPlayer = Niemand namens „{ $name }“ unter deinen Freunden, letzten Flüsterpartnern oder an diesem Tisch
AmbiguousName = „{ $name }“ könnte sein: { $candidates }
GuestsCannot = Gäste haben keine Freundesliste und keine Gruppen
PrivateCard = Die Identität dieser Karte darfst du nicht teilen
OwnCardHint = Du nennst eine Karte, die nur du sehen kannst
NewTable = Neuer Tisch
MemberJoined = { $player } ist der Gruppe beigetreten (Servernachricht)
MemberLeft = { $player } hat die Gruppe verlassen (Servernachricht)
GroupRenamed = Die Gruppe heißt jetzt { $group } (Servernachricht)
OwnerNow = Die Gruppe gehört jetzt { $player } (Servernachricht)
Invited = { $player } eingeladen
InviteDeclined = { $player } hat abgelehnt
WhoLine =
    { $count ->
        [one] { $player } · { $count } Gerät
       *[other] { $player } · { $count } Geräte
    }
WhoNobody = Niemand sonst ist in diesem Gespräch
Cleared = Verlauf auf diesem Gerät gelöscht
Muted = Dieses Gespräch ist stummgeschaltet
Unmuted = Dieses Gespräch ist nicht mehr stummgeschaltet
Ignoring = Die Zeilen von { $player } werden auf diesem Gerät ausgeblendet
NotIgnoring = Die Zeilen von { $player } werden wieder angezeigt
NickSet = { $player } wird auf diesem Gerät jetzt als { $nick } angezeigt
NickCleared = { $player } wird wieder mit dem eigenen Namen angezeigt
HiddenLines = { $count } ausgeblendete Nachrichten
HiddenLine = 1 ausgeblendete Nachricht
EncryptedTo =
    Verschlüsselt für { $count } Spieler ({ $devices } { $devices ->
        [one] Gerät
       *[other] Geräte
    })
NoteOneDevice = 1 Gerät
NoteDevices = { $count } Geräte
NoteOnePerson = 1 Person
NotePeople = { $count } Personen
EncryptedWith =
    Ende-zu-Ende-verschlüsselt · { $player } ({ $count } { $count ->
        [one] Gerät
       *[other] Geräte
    })
NoticeBody =
    Nachrichten werden für die aufgelisteten Empfängergeräte Ende-zu-Ende-verschlüsselt. Vergleiche Sicherheitsnummern über einen vertrauenswürdigen Kanal: Das Gateway liefert die Schlüssel beim Erstkontakt und die Gruppen- und Tischmitgliedschaften, daher kann ein böswilliger Betreiber Empfänger falsch darstellen. Verifizierte Kontaktschlüssel allein belegen keine Gruppenmitgliedschaft. Der Server bewahrt verschlüsselte Nachrichten bis zur Zustellung höchstens { $count } { $count ->
        [one] Tag
       *[other] Tage
    } auf und sieht, wer wem schreibt, Gruppennamen und den Online-Status. Beim Melden wird diese Nachricht an die Moderation gesendet. Wer dein entsperrtes Gerät benutzen kann, kann dessen Chat-Verlauf lesen.
KeysInKeychain = Deine Schlüssel liegen im Schlüsselbund dieses Rechners.
KeysInPasswordVault = Deine Schlüssel sind lokal verschlüsselt. Dein Account-Passwort entsperrt den Tresor; ein Passwort-Reset kann ihn nicht wiederherstellen. Bewahre das bisherige Passwort auf, bis du auch das Tresorpasswort geändert hast.
KeysInCentralVault = Deine Chat-Schlüssel liegen verschlüsselt in deinem Baylee-Account. Eine Account-Sitzung nutzt die gemeinsame Chat-Identität; die Anmeldung stellt ihr verschlüsseltes Archiv und ausstehende Zustellungen wieder her.
CentralDeviceSignOut = Melde dich vom Account ab, um diese Installation zu trennen. Die gemeinsame Chat-Identität bleibt auf deinem nächsten Gerät verfügbar.
ArchivePending = Chat-Sicherung ausstehend · dieses Gerät online lassen
ArchiveFailed = Chat-Sicherung fehlgeschlagen · letzte Änderungen eventuell nur auf diesem Gerät
ArchiveSaved = Chat dieses Geräts gesichert
KeysInFile = Deine Schlüssel liegen in einer Datei, die nur dein Benutzerkonto lesen kann (der Schlüsselbund des Systems war nicht verfügbar).
KeysInMemory = Deine Schlüssel liegen nur im Arbeitsspeicher und gehen verloren, wenn Baylee geschlossen wird.
SafetyCompare = Vergleiche diese Nummern mit { $player }, persönlich oder in einem Anruf. Wenn sie übereinstimmen, markiere sie als verifiziert.
SafetyVerified = Verifiziert
SafetyNotVerified = Nicht verifiziert
ToastFriendRequest = { $player } möchte mit dir befreundet sein
ToastFriendAccepted = { $player } hat deine Freundschaftsanfrage angenommen
ToastJoinInvite = { $player } lädt dich zu { $table } ein
ToastWatchInvite = { $player } lädt dich ein, bei { $table } zuzuschauen
ToastGroupInvite = { $player } lädt dich in die Gruppe { $group } ein
ToastGroupInvited = Du bist in die Gruppe { $group } eingeladen
ToastReported = Gemeldet. Danke.
ToastWhisper = { $player } flüstert: { $message }
ToastWhisperQuiet = { $player } hat dir geflüstert
ToastMention = { $player } hat dich erwähnt
ToastOnline = { $player } ist online
ToastTooManyDevices = Dieser Account hat schon so viele Chat-Geräte, wie er haben darf; entferne eines unter Einstellungen → Chat & Privatsphäre
ToastRegisterFailed = Der Chat konnte auf diesem Gerät nicht starten
ToastDeviceRemoved = Dieses Gerät wurde aus deinem Chat entfernt; sein Verlauf wurde gelöscht
ToastRefused = Der Server hat das abgelehnt
ToastNoSuchPlayer = Es gibt keinen Spieler namens { $handle }
ToastSlowDown = Zu viele Anfragen auf einmal; versuch es später noch einmal
StatusOnline = Online
StatusAway = Abwesend
StatusDnd = Nicht stören
StatusAfk = AFK
StatusOffline = Offline
OfflineHint = Freunde sehen dich offline. Eine Nachricht, die du sendest, zeigt trotzdem, dass du da bist.
QuietHint = Keine Chat-Töne und keine Einblendungen auf diesem Gerät. Freunde sehen davon nichts.
ToastStatusTerms = Nimm die Nutzungsbedingungen von Baylee Central an, um deinen Status zu ändern
ToastStatusRefused = Dein Status konnte nicht geändert werden; versuch es gleich noch einmal
QuietOn = Nicht stören ist an: keine Chat-Töne und keine Einblendungen auf diesem Gerät
QuietOff = Nicht stören ist aus
PlaceOffline = Offline
PlaceLobby = In der Lobby
PlaceRoom = Wartet · { $table }
PlacePlaying = Spielt · { $table }
PlaceWatching = Schaut zu · { $table }
PlaceBuilding = Baut ein Deck
PlaceHouse = Spielt gegen die Haus-KI
PlaceInGame = Spielt
PlaceAtTable = Am Tisch
TabAll = Alle
TabGlobal = Lobby
TabTable = Tisch
TabTeam = Team
SectionRequests = Anfragen
SectionOnline = Online
SectionGroups = Gruppen
SectionOffline = Offline
SectionBlocked = Blockiert
HelpIntro = Befehle (für mehr gib /help und einen Befehl ein):
HelpTable = /t Text – an den Tisch (auch /s, /say, /table)
HelpTeam = /team Text – an dein Team (auch /p, /party)
HelpWhisper = /w Name Text – flüstern; ohne Text ab jetzt an diese Person schreiben (auch /whisper, /tell, /msg)
HelpReply = /r Text – der Person flüstern, die dir zuletzt geflüstert hat (auch /reply)
HelpGroup = /g Text – an die offene Gruppe, sonst an die letzte (auch /group); /1 … /9 an die N-te Gruppe
HelpEmote = /me Handlung – ein Emote (auch /emote, /e)
HelpFriend = /friend Name – Freundschaftsanfrage senden (auch /f, /add); /unfriend Name (auch /remove)
HelpBlock = /block Name, /unblock Name – auf dem Server blockieren
HelpIgnore = /ignore Name, /unignore Name – Zeilen dieser Person auf diesem Gerät ausblenden (auch /mute Name, /unmute Name)
HelpInvite = /invite Name – in deinen Warteraum oder zum Zuschauen an deinem Tisch (auch /inv)
HelpWatch = /watch Name – das Spiel eines Freundes ansehen (auch /spectate)
HelpStatus = /online, /away (/afk), /offline – wie Freunde dich sehen; /dnd – Nicht stören an oder aus
HelpFriends = /friends – die Freundesliste (auch /social)
HelpWho = /who – wer in diesem Gespräch ist
HelpNick = /nick Name [Spitzname] – einen Spitznamen auf diesem Gerät setzen oder entfernen
HelpLeave = /leave – die offene Gruppe verlassen
HelpClear = /clear – dieses Gespräch auf diesem Gerät leeren
HelpMute = /mute, /unmute – die Benachrichtigungen dieses Gesprächs
HelpHelp = /help [Befehl] – diese Liste (auch /?, /commands)
LeaveConfirm = { $group } verlassen? Gib /leave noch einmal ein, um zu bestätigen
ComposeHint = # Karte · @ Spieler
WriteTo = An { $target } schreiben…
ToTarget = An { $player }
WhisperFrom = Von { $player }:
WhisperTo = An { $player }:
TabLog = Log
TabPrivate = Privat
TabGroup = Gruppe
ChatTitle = Chat
ChatDoor = Chat · { $count } ungelesen
FriendsTitle = Freunde
FindOrAdd = Name#Tag – suchen oder hinzufügen
AddHandle = { $handle } hinzufügen
Accept = Annehmen
Decline = Ablehnen
Withdraw = Zurückziehen
RequestSent = gesendet
WhisperButton = Flüstern
InviteToTable = An meinen Tisch einladen
WatchButton = Zuschauen
JoinButton = Beitreten
NotNow = Nicht jetzt
BlockButton = Blockieren
UnblockButton = Blockierung aufheben
RemoveFriend = Freund entfernen
NicknameButton = Spitzname…
SafetyButton = Sicherheitsnummer…
NewGroupButton = Neue Gruppe…
RenameGroup = Umbenennen…
LeaveGroup = Gruppe verlassen
InviteToGroup = Freund einladen…
DeleteGroup = Gruppe löschen
GroupCount = { $count } · { $online } online
NoGroupYet = Noch keine Gruppe
GroupNameLabel = Gruppenname
NicknameLabel = Spitzname für { $player }
InviteLabel = Freund zum Einladen (Name#Tag)
Done = Fertig
Reset = Zurücksetzen
CancelButton = Abbrechen
OkButton = OK
ContactsEmpty = Noch keine Kontakte
ContactsEmptyHint = Gib oben Name#Tag ein, um jemanden anzufragen, oder klicke im Chat auf einen Namen.
ContactsEmptyHintInvite = Gib oben Name#Tag ein, klicke im Chat auf einen Namen oder lade jemanden unten per Link ein.
ContactsEmptyGuest = Kontakte, Gruppen und Einladungen gibt es mit einem Baylee-Konto.
ContactsNoMatch = Niemand passt zu „{ $filter }“
ConfirmUnfriendTitle = { $name } entfernen?
ConfirmUnfriendBody = { $name } verschwindet aus deinen Kontakten. Ihr könnt euch jederzeit wieder anfragen.
ConfirmBlockTitle = { $name } blockieren?
ConfirmBlockBody = { $name } kann dich nicht mehr anschreiben, einladen oder anfragen, und du siehst nichts mehr von { $name }. Aufheben kannst du das unter Chat & Privatsphäre.
ConfirmLeaveGroupTitle = „{ $name }“ verlassen?
ConfirmLeaveGroupBody = Du liest und schreibst in „{ $name }“ nicht mehr. Zurück kommst du nur mit einer neuen Einladung.
ConfirmDeleteGroupTitle = „{ $name }“ löschen?
ConfirmDeleteGroupBody = „{ $name }“ verschwindet für alle Mitglieder, samt Verlauf. Das lässt sich nicht rückgängig machen.
ConfirmRemove = Entfernen
ConfirmLeave = Verlassen
ConfirmDelete = Löschen
FilterTitle = { $tab } · was dieser Tab zeigt
KindGlobal = Lobby-Chat
KindLog = Spielprotokoll
KindTable = Tisch-Chat
KindTeam = Team-Chat
KindWhispers = Flüstern
KindGroups = Gruppen
KindNotices = Hinweise
KindPresence = Freunde online/offline
KindTimestamps = Uhrzeiten
FilterNote = Eine Zeile erscheint in jedem Tab, in dem ihre Art angehakt ist. Der Name des Tabs und wohin du schreibst, bleiben gleich.
EmptyGlobal = Sag allen in der Lobby hallo! Der Lobby-Chat ist öffentlich und nicht verschlüsselt.
EmptyGlobalGuest = Noch nichts hier. Der Lobby-Chat ist öffentlich und nicht verschlüsselt.
EmptyTable = Noch nichts gesagt. Was du hier schreibst, geht verschlüsselt an die Spieler an diesem Tisch.
EmptyRoom = Sag hallo – wer sich hier hinsetzt, liest es.
EmptyTeam = Noch kein Teamgespräch. Nur dein Team liest diesen Tab.
EmptyPrivate = Noch nichts geflüstert. Tippe /w Name#Tag oder klicke einen Namen im Chat an.
EmptyGroupNone = Du bist noch in keiner Gruppe.
EmptyGroup = In { $group } hat noch niemand geschrieben.
EmptyAll = Bisher ruhig.
EmptyFiltered = Dieser Tab zeigt nichts. Mit ⚙ wählst du, was er zeigt.
WriteWhisper = { $player } zuflüstern…
TypeWhisper = Tippe /w Name#Tag…
CopyButton = Kopieren
ReplyButton = Antworten
AddFriendButton = Freund hinzufügen
GuestTag = Gast
GuestNamed = { $name } (Gast)
GuestNoContact = Gäste kann man nicht hinzufügen oder anschreiben
GuestNoLobbyChat = Gäste können den Lobby-Chat lesen, aber nicht darin schreiben
IgnoreButton = Ignorieren
ReportMessage = Nachricht melden
RetryButton = Erneut senden
RemoveButton = Entfernen
GotIt = Verstanden
MarkVerified = Als verifiziert markieren
ClearVerified = Verifizierung aufheben
EncryptionTitle = Ende-zu-Ende-verschlüsselt
SafetyWith = Sicherheitsnummer mit { $player }
DevicesOf = Geräte von { $player }: { $devices }
NoKeysYet = Die Schlüssel dieser Person sind noch nicht bekannt: Schreib ihr einmal.
PrivacyTitle = Chat & Privatsphäre
WhoMayWhisper = Wer mir flüstern darf
WhispersFriends = Nur Freunde
WhispersTables = Freunde und Spieler an meinem Tisch
AcceptRequests = Freundschaftsanfragen annehmen
ShareTable = Freunden zeigen, an welchem Tisch ich sitze
KeepHistory = Chat-Verlauf auf diesem Gerät behalten
HistoryOff = Aus
HistoryDays =
    { $count ->
        [one] { $count } Tag
       *[other] { $count } Tage
    }
SoundsLabel = Töne
SoundMention = Erwähnungen
SoundFriendOnline = Ein Freund kommt online
ToastTextLabel = Nachrichtentext in Hinweisen zeigen
YourDevices = Deine Geräte
ThisDevice = Dieses Gerät
ForgetDevice = Dieses Gerät vergessen
ForgetConfirm = Entfernt die Chat-Schlüssel und den Verlauf dieses Geräts hier und auf dem Server. Zum Bestätigen noch einmal drücken.
BlockedPlayers = Blockierte Spieler
OnLabel = An
OffLabel = Aus
Members = Mitglieder
YouMark = (du)
InvitedMark = (eingeladen)
OwnerMark = Besitzer
InviteToWatch = Zum Zuschauen einladen
NotAtTable = Setz dich an einen Tisch, um Freunde einzuladen
ChatOffline = Chat verbindet sich neu…
RecentPlayers = Letzte Mitspieler
StatusLabel = Status: { $status }
GroupInviteFrom = { $group } · von { $player }
SectionPlaying = Im Spiel
SectionAtTable = An einem Tisch
SectionInLobby = In der Lobby
UnreadMarker = Neu
PrivacyButton = Chat & Privatsphäre…
NoticeUnread =
    { $count ->
        [one] { $count } ungelesene Chat-Nachricht
       *[other] { $count } ungelesene Chat-Nachrichten
    }
NoticeFriendRequest = Freundschaftsanfrage von { $player }
CardYou = Das bist du
CardFriend = Befreundet
CardFriendToday = Seit heute befreundet
CardFriendDays =
    { $count ->
        [one] Seit { $count } Tag befreundet
       *[other] Seit { $count } Tagen befreundet
    }
CardFriendMonths =
    { $count ->
        [one] Seit { $count } Monat befreundet
       *[other] Seit { $count } Monaten befreundet
    }
CardFriendYears =
    { $count ->
        [one] Seit { $count } Jahr befreundet
       *[other] Seit { $count } Jahren befreundet
    }
CardAskedYou = Möchte mit dir befreundet sein
CardAsked = Freundschaftsanfrage gesendet
CardBlocked = Blockiert
CardGuest = Gast · kann nicht hinzugefügt werden
CardPlayedToday = Heute zusammen gespielt
CardPlayedDays =
    { $count ->
        [one] Vor { $count } Tag zusammen gespielt
       *[other] Vor { $count } Tagen zusammen gespielt
    }
CardOwnGames =
    { $count ->
        [one] { $count } Spiel · { $wins } gewonnen
       *[other] { $count } Spiele · { $wins } gewonnen
    }
CardNoGames = Noch kein Spiel gespielt
PlayerProfile = Spielerprofil
InviteFriendButton = Freund einladen…
InvitesTitle = Freunde einladen
InvitesLead = Ein Link für eine Person: Wer ihn öffnet und sich anmeldet, wird dein Freund, auch wenn die Registrierung geschlossen ist.
InviteNewCaption = Neue Einladung
InviteValidFor = Gültig für
InviteDays =
    { $count ->
        [one] { $count } Tag
       *[other] { $count } Tage
    }
InviteLabelHint = Für wen? Siehst nur du
InviteNoteHint = Ein Gruß auf der Einladungsseite
InviteEmailHint = Zusätzlich per E-Mail an…
InviteCreate = Link erstellen
InviteCreating = Wird erstellt…
InviteSlots = { $open } von { $limit } offen
InviteSlotsFull = Alle { $count } Einladungen sind offen. Ziehe eine zurück, um eine neue zu erstellen.
InviteReadyCaption = Dein Link
InviteShownOnce = Kopiere ihn jetzt: Der Link wird nur dieses eine Mal angezeigt.
InviteCopyLink = Link kopieren
InviteCopied = Kopiert
InviteMailed = Per E-Mail an { $address } gesendet
InviteMailNotSent = Die E-Mail ging nicht raus. Teile den Link selbst.
InviteMailUnavailable = E-Mail-Einladungen gehen gerade nicht.
InviteValidUntil = Gültig bis { $date } · für eine Person
InviteScanHint = Mit dem Handy scannen
InviteAnother = Noch eine erstellen
InvitesListCaption = Deine Einladungen
InviteFilterOpen = Offen
InviteFilterTaken = Angenommen
InviteFilterAll = Alle
InvitesEmpty = Noch keine Einladungen. Erstelle einen Link und schick ihn jemandem, mit dem du spielen möchtest.
InvitesEmptyOpen = Keine offenen Einladungen.
InvitesEmptyTaken = Noch hat niemand eine Einladung angenommen.
InviteUntitled = Einladung vom { $date }
InviteDate = { $day }. { $month }, { $time }
InviteLeftDays =
    { $count ->
        [one] noch { $count } Tag
       *[other] noch { $count } Tage
    }
InviteLeftHours =
    { $count ->
        [one] noch { $count } Stunde
       *[other] noch { $count } Stunden
    }
InviteLeftMinutes =
    { $count ->
        [one] noch { $count } Minute
       *[other] noch { $count } Minuten
    }
InviteTakenBy = Angenommen von { $player } am { $date }
InviteTakenByNoDate = Angenommen von { $player }
InviteTaken = Angenommen
InviteExpired = Abgelaufen
InviteRevoked = Zurückgezogen
InviteRevoke = Zurückziehen
InviteRevokeQuestion = Einladung zurückziehen?
InviteRevokeHint = Der Link funktioniert sofort nicht mehr: Niemand kann ihn danach annehmen.
InvitesFailed = Deine Einladungen konnten nicht geladen werden.
InviteRefusedBusy = Gerade zu viele Anfragen. Warte einen Moment und versuch es noch mal.
InviteRefusedTerms = Nimm zuerst die Nutzungsbedingungen von Baylee Central an.
InviteRefused = Das hat nicht geklappt. Prüf deine Eingaben und versuch es noch mal.
InviteUnreachable = Baylee Central ist gerade nicht erreichbar.
