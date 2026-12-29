UpdateCopied = Kopiert
UpdateNoSpace = Nicht genug freier Speicherplatz für dieses Update ({ $need } benötigt, { $free } frei).
UpdateHintNetwork = Prüfe deine Verbindung; Baylee macht dort weiter, wo es aufgehört hat.
UpdateHintServer = Der Download-Server hat einen Fehler gemeldet; ein neuer Versuch hilft meist gleich.
UpdateStatAverage = Ø { $rate }
UpdateStatPeak = Spitze { $rate }
UpdateStatStreams =
    { $count ->
        [one] { $count } Verbindung
       *[other] { $count } Verbindungen
    }
UpdateStatResumed = fortgesetzt bei { $size }
UpdateRetrying = Verbindungsproblem ({ $why }) – neuer Versuch in { $secs } s, Versuch { $attempt } von { $of }
UpdateConnecting = Verbindung wird aufgebaut…
UpdateRetryNow = Neuer Verbindungsversuch ({ $attempt } von { $of })…
UpdateTransferSpeed = Übertragungsrate
UpdateTookSeconds = { $secs } s
UpdateTookMinutes = { $mins } min { $secs } s
UpdateAgoNow = gerade eben
UpdateAgoMinutes = vor { $count } min
UpdateAgoHours = vor { $count } h
UpdateAgoDays =
    { $count ->
        [one] vor { $count } Tag
       *[other] vor { $count } Tagen
    }
UpdateLastChecked = Zuletzt geprüft: { $when }
UpdateDetailVersion = Version: { $from } → { $to }
UpdateDetailTarget = Ziel: { $target }
UpdateDetailSize = Größe: { $size }
UpdateDetailPublished = Veröffentlicht: { $date }
UpdateDetailVerified = Signatur bestätigt (Ed25519 + SHA-256)
UpdateDetailTook = Übertragung: { $elapsed } · Ø { $avg } · Spitze { $peak }
UpdateDetailRetries =
    { $count ->
        [one] { $count } Wiederholung
       *[other] { $count } Wiederholungen
    }
SignOut = Abmelden
DeleteAccount = Account löschen
DeleteAccountQuestion = Den Account { $account } löschen?
DeleteAccountHint = Der Account, seine Decks und seine Einstellungen verschwinden endgültig von diesem Gateway, und jedes damit angemeldete Gerät wird abgemeldet. Gib zur Bestätigung dein Passwort ein.
DeleteGuestHint = Der Gast, seine Decks und seine Einstellungen verschwinden endgültig von diesem Gateway.
DeleteAccountConfirm = Endgültig löschen
DeleteAccountNeedsPassword = bitte dein Passwort
YourDecks = Deine Decks
NewDeck = Neues Deck
NewDeckShort = Deck
AddStarterDeck = Starterdeck hinzufügen
NoDecksYet = noch keine Decks – füge das Starterdeck hinzu
Edit = Bearbeiten
Delete = Löschen
Tables = Tische
Search = SUCHE
SearchTables = Tisch oder Gastgeber…
SearchCards = Name, Typ, Text…
DoSearch = Suchen
Refresh = Neu laden
OpenATableFor = Tisch eröffnen für
NoTablesOpen = Noch ist es ruhig an den Tischen. Eröffne deinen und lade jemanden zum Spielen ein.
OfflineReadyToPlay = Spiele gegen die Haus-KI oder erstelle einen Tisch für eigene Teams und Sitzplätze.
GatewayUnreachable = Das Gateway antwortet nicht. Neuer Versuch läuft…
GatewayBack = Das Gateway ist wieder da.
NoNewGames = Gerade können keine neuen Spiele beginnen – vielleicht wird der Server aktualisiert. Laufende Spiele gehen weiter.
NoTableMatches = Kein Tisch passt zu „{ $query }“
NoTableMatchesFilters = Kein Tisch passt zu diesen Filtern
Ready = Bereit
NotReady = Nicht bereit
Start = Starten
Leave = Verlassen
UseMyDeck = mein Deck
MakeHost = zum Gastgeber
SitHere = hier sitzen
AiNovice = Anfänger
AiCasual = Locker
AiSteady = Solide
AiSharp = Scharf
AiExpert = Experte
AiSeer = Seher (unfair)
PageBack = ‹ Zurück
PageMore = Mehr ›
PageOf = { $first }–{ $last } von { $total }
WaitingFor = wartet auf { $player }
WaitingForYou = wartet auf dich
AllReady = alle bereit
Locked = verschlossen
StateWaiting = wartet
StatePlaying = läuft
StateOver = beendet
TableOpenWaiting = dein Tisch { $table } ist offen – warte auf Gegner
TableOpenHouseWaiting = dein Tisch ist offen – richte die Plätze ein und starte
TakingYourSeat = nehme meinen Platz ein…
BackToLobby = Zurück zur Lobby
SignedIn = angemeldet
SignedOut = abgemeldet
NeedUsernameAndPassword = Bitte gib deinen Benutzernamen und dein Passwort ein.
UsernameInvisible = Dieser Benutzername enthält ein unsichtbares Zeichen.
UsernameCharacters = Ein Benutzername darf nur aus Buchstaben (A–Z), Ziffern sowie _, - und . bestehen.
UsernameLength = Ein Benutzername muss zwischen 3 und 24 Zeichen lang sein.
UsernameEdge = Ein Benutzername muss mit einem Buchstaben oder einer Ziffer beginnen und enden.
UsernameDoubled = In einem Benutzernamen dürfen _, - und . nicht direkt aufeinanderfolgen.
YourUsernameIs = angemeldet – dein Benutzername ist { $username }; die Adresse funktioniert noch bis Ende 2026
ContinueAsGuest = Weiter als { $handle }
GuestName = GASTNAME
GuestDefaultName = Guest
GuestNotice = Du spielst als Gast. Dieser Account und seine Decks werden etwa 30 Tage nach deinem letzten Besuch gelöscht.
GuestEnded = Dieser Gast-Account ist abgelaufen. Bitte melde dich an oder starte als neuer Gast.
NoGuests = Dieses Gateway lässt derzeit keine Gäste zu.
GuestSignOutQuestion = { $name } abmelden?
GuestSignOutHint = Ein Gast kann sich nicht wieder anmelden. Abmelden löscht diesen Gast und seine Decks sofort.
GuestSwitchGatewayQuestion = Gateway wechseln?
GuestSwitchGatewayHint = Diesen Gast gibt es nur auf diesem Gateway, und er kann sich nicht wieder anmelden. Der Wechsel löscht ihn und seine Decks sofort.
NeedDisplayName = Bitte gib einen Anzeigenamen ein.
BannedUntil = Dieser Account ist bis { $until } gesperrt. Grund: { $reason }
BannedForGood = Dieser Account ist gesperrt. Grund: { $reason }

HomeUpdateComing = Update kommt
HomeUpdateReady = Neustart zum Update
NewerGatewayAwaited = Dieses Gateway läuft mit einer neueren Version. Deine wird vorbereitet und kommt von selbst.
NewerGatewayArriving = Dieses Gateway läuft mit einer neueren Version. Deine wird gerade heruntergeladen.
NewerGatewayReady = Dieses Gateway läuft mit einer neueren Version. Deine ist bereit: Starte Baylee neu.
UpdateExpecting = Version { $version } wird vorbereitet und kommt von selbst
PageReload = Neu laden
UpdateReadyAfterGame = Update { $version } bereit – wird installiert, wenn du nach deiner Partie beendest
UpdateWaitsForGame = Dein Update ist bereit. Es wartet auf deine laufende Partie und wird installiert, wenn du danach beendest.
UpdatePreparing = Version { $version } wird vorbereitet
NewerGatewayPreparing = Dieses Gateway läuft mit einer neueren Version. Deine wird vorbereitet.
