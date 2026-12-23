### One thing the chat says.

VaultTitle = Verschlüsselter lokaler Tresor
VaultExplain = Das Account-Passwort entsperrt die lokalen Chat-Schlüssel. Nach einem Passwort-Reset brauchst du das bisherige Tresorpasswort. Ein neues Passwort verschlüsselt dieselben Schlüssel neu. Wiederhole es im letzten Feld. Ein neuer Tresor erstellt ein neues Chat-Gerät. Gäste und Browser-Tabs halten Schlüssel nur im Arbeitsspeicher.
VaultOpen = Chat entsperren
VaultPassword = Tresorpasswort
VaultPasswordAgain = Neues Tresorpasswort wiederholen
VaultPasswordMismatch = Die neuen Tresorpasswörter stimmen nicht überein.
VaultNewPassword = Neues Tresorpasswort (optional)
VaultUnlock = Entsperren / Tresorpasswort ändern
VaultCreate = Neuen verschlüsselten Tresor erstellen
VaultConfirmCreate = Bestätigen: neues Chat-Gerät erstellen
VaultLater = Ohne Chat fortfahren · Esc
VaultWorking = Wird entsperrt… Du kannst währenddessen weiterspielen.
VaultWrongPassword = Entsperren fehlgeschlagen: bisheriges Passwort falsch oder Tresor beschädigt. Nichts wurde ersetzt.
VaultMissing = Kein verschlüsselter Tresor gefunden. Du kannst einen neuen Tresor erstellen.
VaultBusy = Ein anderer Tresorvorgang oder Baylee-Prozess verwendet den Tresor noch.
VaultExists = Tresor oder Chat-Daten bereits vorhanden. Beim Entsperren bleiben die bisherigen Schlüssel erhalten.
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
KeysInPasswordVault = Deine Schlüssel sind lokal verschlüsselt. Dein Account-Passwort entsperrt den Tresor; ein Passwort-Reset kann ihn nicht wiederherstellen. Bewahre das bisherige Passwort auf, bis du auch das Tresorpasswort geändert hast.
KeysInCentralVault = Deine Chat-Schlüssel liegen verschlüsselt in deinem Baylee-Account. Eine Account-Sitzung nutzt die gemeinsame Chat-Identität; die Anmeldung stellt ihr verschlüsseltes Archiv und ausstehende Zustellungen wieder her.
CentralDeviceSignOut = Melde dich vom Account ab, um diese Installation zu trennen. Die gemeinsame Chat-Identität bleibt auf deinem nächsten Gerät verfügbar.
ArchivePending = Chat-Sicherung ausstehend · dieses Gerät online lassen
ArchiveFailed = Chat-Sicherung fehlgeschlagen · letzte Änderungen eventuell nur auf diesem Gerät
ArchiveSaved = Chat dieses Geräts gesichert
KeysInMemory = Deine Schlüssel liegen nur im Arbeitsspeicher und gehen verloren, wenn Baylee geschlossen wird.
SafetyCompare = Vergleiche diese Nummern mit { $player }, persönlich oder in einem Anruf. Wenn sie übereinstimmen, markiere sie als verifiziert.
SafetyVerified = Verifiziert
SafetyNotVerified = Nicht verifiziert
ToastFriendRequest = { $player } möchte mit dir befreundet sein
ToastFriendAccepted = { $player } hat deine Freundschaftsanfrage angenommen
ToastJoinInvite = { $player } lädt dich zu { $table } ein
ToastWatchInvite = { $player } lädt dich ein, bei { $table } zuzuschauen

# An invite to a booster draft that waits for players.
# Arguments: player, table
ToastDraftInvite = { $player } lädt dich zu einem Booster-Draft ein: { $table }
ToastGroupInvite = { $player } lädt dich in die Gruppe { $group } ein
ToastGroupInvited = Du bist in die Gruppe { $group } eingeladen
ToastReported = Gemeldet. Danke.
ToastWhisper = { $player } flüstert: { $message }
ToastWhisperQuiet = { $player } hat dir geflüstert
ToastMention = { $player } hat dich erwähnt
ToastGroupLine = { $player } hat in { $group } geschrieben
ToastOnline = { $player } ist online
ToastTooManyDevices = Dieser Account hat schon so viele Chat-Geräte, wie er haben darf; entferne eines unter Einstellungen → Chat & Privatsphäre
ToastRegisterFailed = Der Chat konnte auf diesem Gerät nicht starten
ToastDeviceRemoved = Dieses Gerät wurde aus deinem Chat entfernt; sein Verlauf wurde gelöscht
ToastRefused = Der Server hat das abgelehnt
ToastNoSuchPlayer = Es gibt keinen Spieler namens { $handle }
