### One thing the interface says.
DeckAppearance = Deck-Aussehen
DeckAppearanceOffline = Melde dich bei Central an, um Hülle und Spielmatte auszuwählen.
DeckAppearancePrivate = Speichere ein Deck in deiner Central-Bibliothek, um sein Aussehen zu wählen.
DeckAppearanceSleeve = Kartenhülle
DeckAppearanceMat = Spielmatte
# Arguments: rank
CosmeticRankReward = Rangbelohnung · { $rank }
DeckAppearanceDefault = Standarddesign
DeckAppearanceNoItems = Du hast für diesen Platz noch kein Design gesammelt.
DeckAppearanceApply = Für dieses Deck ausrüsten
DeckAppearanceSaved = Für dieses Deck gespeichert
DeckAppearanceCurrent = An diesem Deck ausgerüstet
DeckAppearanceUnavailable = Das ausgewählte Design ist nicht verfügbar.
DeckAppearanceRetry = Erneut versuchen
DeckAppearanceChanged = Die Auswahl wurde auf einem anderen Gerät geändert. Lade das Deck erneut, um fortzufahren.
DeckAppearanceFailed = Central konnte die Auswahl nicht laden oder speichern.
DeckAppearancePrevious = Vorherige Seite
DeckAppearanceNext = Nächste Seite
DeckAppearanceNoDecks = Deine private Deckbibliothek ist leer.
DeckAppearanceChooseDeck = Deck auswählen

NounArmiesToAmass =
    { $count ->
        [one] Armee für den Aufmarsch
       *[other] Armeen für den Aufmarsch
    }
EnterTappedForCounters = Getappt ins Spiel kommen und { $count } { $counter } erhalten?
ChooseEntryOrder = Die Ersatzeffekte welches Permanents möchtest du zuerst anwenden?
ChooseEntryReplacement = Welchen Ersatzeffekt möchtest du als Nächstes anwenden?
ChooseDredge = Eine Karte ausgraben, statt zu ziehen? Wähle eine aus deinem Friedhof oder bestätige ohne Auswahl, um normal zu ziehen.
ChooseDrawReplacement = Welchen Ersatzeffekt möchtest du als Nächstes auf dieses Ziehen anwenden?
ChooseLifeGainReplacement = Welchen Ersatzeffekt möchtest du auf diesen Lebensgewinn anwenden?
CastYourVote = Gib deine Stimme ab: Wähle eine Option.
VotesSoFar = Bisherige Stimmen: { $ballots }
BallotFor = { $voter } für { $choice }
ChoicesSoFar = Bisherige Auswahlen: { $choices }
ChoiceToSacrifice = { $player }: { $object } opfern
ChoiceToDiscard = { $player }: { $object } abwerfen
ChoiceToDestroy = { $player }: { $object } zerstören
ChoiceToReturn = { $player }: { $object } auf die Hand zurückbringen
SacrificeToEnter =
    { $count ->
        [one] { $count } passendes Permanent opfern, damit diese Karte ins Spiel kommt?
       *[other] { $count } passende Permanents opfern, damit diese Karte ins Spiel kommt?
    }
ChooseSacrificeCount = Wie viele Permanents möchtest du opfern? ({ $min }–{ $max })
ChooseEnergyPayment =
    Energie bezahlen ({ $min }–{ $max }); bis zu { $count } { $count ->
        [one] getapptes Permanent kann
       *[other] getappte Permanents können
    } Marken erhalten
NounTappedForCounters =
    { $count ->
        [one] getapptes Permanent für eine Marke
       *[other] getappte Permanents für je eine Marke
    }
ChooseCounterKind = Wähle eine Markensorte
LogCountersStun =
    { $count ->
        [one] Betäubungsmarke
       *[other] Betäubungsmarken
    }
LogCountersFinality =
    { $count ->
        [one] Endgültigkeitsmarke
       *[other] Endgültigkeitsmarken
    }
PreviewTurn = Umdrehen
PreviewRotate = Andere Hälfte
SpiresCircles = Zwei Farben für dieses Exemplar einkreisen
SpiresNeedsCircles = Cryptic Spires benötigt zwei eingekreiste Farben. Wähle sie in der Druckauswahl.
SpiresOutsideIdentity = Die eingekreisten Farben von Cryptic Spires liegen außerhalb der Farbidentität des Commanders.
ApplyPrinting = Auf diese Zeile anwenden
AddMainShort = + Hauptdeck
AddSideShort = + Sideboard
HistoryAccountHint = Historie gibt es nach der Anmeldung für Account-Decks.
HistorySaveHint = Speichere das Deck, um seine Historie zu beginnen.
ImportDeck = Importieren
ExportDeck = Exportieren
ImportTitle = Deck importieren
ExportTitle = Dieses Deck exportieren
PasteFromClipboard = Einfügen
ImportClear = Leeren
ImportTake = Deck übernehmen
TransferClose = Schließen
CopyToClipboard = Kopieren
SaveToFile = Als Datei speichern
ImportBoxEmpty = Noch nichts eingefügt
FormatBaylee = Baylee-Text
ImportedDeckName = Importiertes Deck
ImportHowTo = Kopiere eine Deck-Liste, einen Baylee-, JSON- oder YAML-Export oder einen Moxfield-Export (More → Export → Copy for Moxfield) und füge den Text hier mit Einfügen oder Strg/Cmd+V ein. Das Format wird automatisch erkannt.
ImportReadAs = Erkannt als { $format }. Zeilen: { $count } · Karten: { $copies }
ImportReplaces = Der Import ersetzt das Deck im Editor durch ein neues, ungespeichertes Deck. Das gespeicherte Deck bleibt, wie es ist.
ImportMoxfieldLink = Das ist ein Link zu einem Deck auf { $site }, das Baylee nicht direkt lesen kann. Öffne das Deck auf { $site } → More → Export → Copy for Moxfield und füge es dann hier ein.
ImportNotFetched = Decks von { $site } kann diese Version noch nicht abrufen. Exportiere das Deck dort als Text und füge ihn hier ein.
ImportUnknownLink = Baylee kann keine Decks von { $host } lesen. Exportiere das Deck dort als Textliste und füge die Liste hier ein.
ImportTook = Aus { $format } importiert. Zeilen: { $count } · Karten: { $copies }
ImportWaitingForPool = Warte auf den Kartenpool, um die Namen zu prüfen…
ImportUnknownCards = Nicht im Kartenpool dieses Gateways: { $count }. Vor dem Speichern entfernen:
ImportSkipped = Zeilen, die keine Deckzeilen sind: { $count }
ImportSkippedLine = {"  "}Zeile { $line }: { $text }
ImportMaybeNotKept = Maybeboard-Zeilen nicht übernommen, da Baylee kein Maybeboard speichert: { $count }
ImportNotALeader = { $card } kann kein Deck anführen und ist deshalb nicht als Commander markiert.
ImportNamedForYou = Die Datei nennt keinen Decknamen, daher heißt es „{ $deck }“.
ImportDefaultPrinting = Zeilen ohne Druck nutzen den Standarddruck: { $count }
ImportDefaultLanguage = Zeilen ohne Sprache sind englisch: { $count }
ImportNoCommander = Die Datei nennt keinen Commander. Für ein Commander-Deck lege einen im Kartenmenü der Deck-Liste fest.
AndMore = {"  "}und { $count } weitere
ImportTooLarge = Der Text ist zu groß für ein Deck: höchstens 256 KiB.
ImportTooManyRows = Eine Deckdatei hat höchstens 1000 Zeilen; diese hat { $count }.
ImportNothing = Kein bekanntes Listenformat erkannt.
ImportUnreadable = Keine Deckzeilen gefunden. Zeile { $line } lautet: { $text }
ImportSyntax = Die Datei ließ sich nicht lesen: { $error }
ImportVersion = Das ist ein Deckdokument der Version { $version }; dieser Build liest Version 1. Aktualisiere Baylee, um es zu importieren.
ImportDeckName = Der Deckname ist zu lang oder enthält einen Zeilenumbruch.
ImportCardRefused = Karte { $position } lässt sich nicht importieren: { $reason }
ImportCardName = sie hat keinen Namen.
ImportCardCount = ihre Anzahl muss zwischen 1 und 1000000 liegen.
ImportCardNote = ihre Notiz ist länger als 500 Zeichen.
ImportCardUnstorable = ihr Name oder Druck lässt sich so nicht speichern.
ExportComplete = Dieses Format behält alles am Deck.
ExportLeavesOut = { $format } kann nicht alles ausdrücken; weggelassen:
LossName = der Deckname
LossLang = Sprachen, Zeilen: { $count }
LossScryfallId = genaue Druck-IDs, Zeilen: { $count }
LossNote = Notizen, Zeilen: { $count }
LossFinish = Holo-, Glitzer- und Galaxy-Veredelungen, als Non-Foil geschrieben, Zeilen: { $count }
LossCollectorNumber = Sammlernummern ohne Set, Zeilen: { $count }
LossMaybeboard = das Maybeboard, Zeilen: { $count }
ExportCopied = In die Zwischenablage kopiert.
ExportCopyFailed = Die Zwischenablage ließ sich nicht beschreiben. Speichere den Export stattdessen als Datei.
ExportSavedTo = Gespeichert als { $path }
ExportDownloaded = { $file } wird heruntergeladen
ExportSaveFailed = Die Datei ließ sich nicht speichern: { $error }
ImportKeys = Strg/Cmd+V fügt ein · Enter importiert · Esc schließt
ImportSearchKeys = Enter nimmt die erste Karte · Esc zurück zur Liste
ImportAdded = Zu „{ $deck }“ hinzugefügt. Zeilen: { $count } · Karten: { $copies }
ImportLeftOut = Ausgelassen, da nicht im Kartenpool dieses Gateways: { $count }
ImportDone = Deck importiert
ImportAnother = Weiteres importieren
ImportRawText = Eingefügter Text
ImportRawTextTip = Den Text so zeigen, wie er eingefügt wurde
ImportDeckNameLabel = DECKNAME
ImportShowAll = Alle { $count }
ImportShowUnknown = Unbekannt { $count }
ImportShowStubs = Platzhalter { $count }
ImportShowStubsTip = Karten, die Baylee noch nicht wie gedruckt spielen kann
ImportSearchHint = Karte hinzufügen: Name, Typ, Text…
ImportReplaceHint = Gemeinte Karte suchen…
ImportReplacing = „{ $name }“ ersetzen: Wähle die gemeinte Karte.
ImportAdding = Wähle eine Karte, um sie zur Liste hinzuzufügen.
ImportBackToList = Zurück zur Liste
ImportZoneCommander = COMMANDER · { $count }
ImportZoneMain = HAUPTDECK · { $count }
ImportZoneSide = SIDEBOARD · { $count }
ImportZoneMaybe = MAYBEBOARD · { $count } · wird nicht importiert
ImportUnknownCard = Nicht im Kartenpool
ImportDidYouMean = Meintest du { $name }?
ImportTakeGuess = Diese Karte nehmen
ImportReplace = Durch eine andere Karte ersetzen
ImportRowRemove = Aus dem Import entfernen
ImportRowToSide = Ins Sideboard verschieben
ImportRowToMain = Ins Hauptdeck verschieben
ImportRowLead = Zum Commander machen
ImportRowUnlead = Nicht mehr Commander
ImportAddMain = Zum Hauptdeck hinzufügen
ImportAddSide = Zum Sideboard hinzufügen
ImportInList = { $count } in der Liste
ImportNoResults = Keine Karte passt.
ImportNoNear = Kein ähnlicher Name gefunden. Tippe, um zu suchen.
ImportNoneUnknown = Alle Namen sind im Kartenpool.
ImportNoneStubs = Alle Karten hier sind spielbar.
ImportListEmpty = Die Liste ist leer. Füge über die Suche eine Karte hinzu oder füge ein Deck ein.
ImportTakeCount =
    { $count ->
        [one] { $count } Karte importieren
       *[other] { $count } Karten importieren
    }
ImportReset = Zurücksetzen
ImportResetTip = Alle Änderungen an dieser Liste verwerfen
ImportAsNew = Als neues Deck
ImportIntoDeck = Zu diesem Deck hinzufügen
ImportIntoDeckTip = Die Karten kommen zum Deck im Editor dazu. Name, Format und Commander bleiben.
ImportFormats = Textliste · Baylee · JSON · YAML · Moxfield
ImportDropHint = Oder ziehe eine Deck-Datei auf das Fenster.
ImportNotText = Diese Datei ist kein Text. Baylee liest ein Deck aus einer Textliste oder einem JSON- oder YAML-Export.
ImportAskTitle = Dieses Deck importieren?
ImportAskUnknown =
    { $count ->
        [one] { $count } Name ist nicht im Kartenpool und wird ausgelassen.
       *[other] { $count } Namen sind nicht im Kartenpool und werden ausgelassen.
    }
ImportAskUnsaved = Das Deck im Editor hat ungespeicherte Änderungen. Sie gehen verloren, wenn das neue Deck es ersetzt.
ImportResetNothing = Noch nichts geändert.
ImportNothingToTake = Keine Karte dieser Liste kann importiert werden.
ImportAddingTo = Wird zu „{ $deck }“ hinzugefügt
ImportPasteOver = Die Zwischenablage erneut lesen; sie ersetzt diese Liste.
ImportClearTip = Den Dialog leeren und neu beginnen.
ExportKeys = ← → Format · Strg/Cmd+C kopiert · Strg/Cmd+S speichert · Esc schließt
DeleteDeckQuestion = „{ $name }“ löschen?
ClearDeckQuestion = „{ $name }“ leeren?
DestructiveHint = Bitte bestätigen. Leeren entfernt Hauptdeck und Sideboard; Löschen entfernt das gespeicherte Deck.
CommanderSection = Commander
ChooseCommander = Auswählen / ersetzen
ChoosePartner = + Partner
DoneChoosing = Zurück zu allen Karten
CommanderHint = Hier wählst du deinen Commander. Entfernen hebt die Rolle auf; die Karte bleibt im Deck.
PartnerHint = Hier erscheinen nur passende Partner. Manche Commander können keinen Partner haben.
DeckStatistics = Statistiken
HubPlay = Spielen
HubDecks = Meine Sammlung
SelectedDeck = Dein nächstes Spiel
ChooseDeck = Deck auswählen
CreateTable = Tisch erstellen
CreateTableShort = Tisch
PlayerCount = { $count } Spieler
NoOwnDecks = Starte mit einem Hausdeck oder baue dein eigenes.
FirstDeck = Dein erstes Deck
EmptyTablesTitle = Platz für dein nächstes Spiel
ChooseDeckToBegin = Erstelle einen Tisch und wähle dein Deck im Raum. Freunde können über die Tischsuche beitreten.
NoMatches = Keine passenden Tische
ClearTableSearch = Alle Tische anzeigen
CollectionHint = Deine Decks, deine Ideen. Jede gespeicherte Änderung bleibt in deiner Historie.
ChooseGateway = Wähle dein Gateway
GatewayHint = Wo dein Account, deine Decks und Tische zu Hause sind.
ChooseGatewayFirst = Wähle ein Gateway, um dich anzumelden oder zu registrieren.
GatewayAddress = GATEWAY-ADRESSE
SaveGateway = Hinzufügen
GatewayUrlInvalid = Gib eine http://- oder https://-Adresse ohne Zugangsdaten, Abfrageparameter oder Fragment ein.
LanguageAndSettings = Sprache und Einstellungen
AllSettings = Alle Einstellungen
ForgetGateway = Aus dieser Liste entfernen
ForgetGatewayQuestion = „{ $name }“ aus dieser Liste entfernen?
ForgetGatewayHint = Nur dieses Gerät vergisst es. Dein Account und deine Decks bleiben auf dem Gateway.
GatewayAnswering = antwortet
SourceCode = Quellcode (AGPL-3.0): { $url }
ImpressumAction = Impressum
ImpressumLink = Impressum · { $host }
TileSource = Quellcode (AGPL-3.0)
TileDiscord = Community auf Discord
TileWhatsApp = Community auf WhatsApp
WhatsAppCommunity = WhatsApp-Community
DiscordCommunity = Discord-Community
ScryfallCredit = Kartendaten und -bilder bereitgestellt von Scryfall.
GatewayChecking = Prüfe { $url }…
GatewaySaved = { $url } gespeichert.
GatewayNotFound = Unter { $url } hat kein Baylee-Gateway geantwortet. Prüfe die Adresse oder versuche es erneut, sobald es läuft.
LinkGatewayQuestion = { $url } zu deinen Gateways hinzufügen?
LinkGatewayHint = Ein Link fragt danach. Gateways betreiben andere Leute: Füge eines nur hinzu, wenn du weißt, wer es betreibt. Dein Baylee-Central-Passwort geht nie an ein Gateway; fragt ein Gateway nach einem Passwort, ist es sein eigenes.
LinkGatewayJoinsAccount = Es kommt zu den Gateways deines Accounts.
LinkGatewayJoinsDevice = Es kommt zu den Gateways dieses Geräts.
LinkGatewayAdd = Gateway hinzufügen
LinkNotNow = Nicht jetzt
LinkGatewaySignInFirst = Melde dich an, dann fragt Baylee, ob { $url } zu deinem Account kommt. Oder geh zurück, um es diesem Gerät hinzuzufügen.
LinkGatewayKnown = { $url } ist schon unter deinen Gateways.
LinkGatewayListFull = Dein Account hält so viele Gateways, wie er kann. Entferne eines, bevor du ein weiteres hinzufügst.
PairTitle = Anmeldung über baylee.app
PairClaiming = Frage Baylee Central…
PairFinishing = Melde an…
PairWaitingTitle = Weiter auf baylee.app
PairWaitingHint = baylee.app zeigt einen Code neben dem Knopf zum Bestätigen. Bestätige nur, wenn es der Code unten ist; ist es ein anderer, brich dort und hier ab.
PairQuestion = Als { $who } anmelden?
PairQuestionHint = baylee.app hat diese Anmeldung bestätigt. Melde dich nur an, wenn es dein eigener Account ist.
PairCancelled = Die Anmeldung über baylee.app wurde abgebrochen.
PairExpired = Die Anmeldung über baylee.app hat zu lange gedauert. Starte sie auf baylee.app neu.
PairClaimedElsewhere = Ein anderes Programm auf diesem Computer hat den Anmelde-Link vor Baylee genommen. Bestätige ihn nicht auf baylee.app: Brich dort ab und starte neu.
PairEnded = Die Anmeldung über baylee.app ist beendet: dort abgebrochen, schon benutzt oder abgelaufen. Starte sie auf baylee.app neu.
PairRefused = Baylee Central hat die Anmeldung über baylee.app abgelehnt. Starte sie auf baylee.app neu.
PairUnavailable = Baylee Central ist nicht erreichbar, deshalb wurde die Anmeldung über baylee.app beendet. Versuche es gleich noch einmal.
PairSignedIn = Baylee ist schon angemeldet. Melde dich zuerst ab, um dich über baylee.app anzumelden.
GatewayCheckingShort = wird geprüft…
GatewayVersionUnknown = Version unbekannt
GatewayNotAnswering = antwortet nicht
GatewayProtocolMismatch = Dieses Gateway spricht Protokoll { $gateway_version } und dieser Client { $client_version }, deshalb öffnen sich seine Partien hier nicht.
GatewayViewMismatch = Die Partien dieses Gateways senden Ansichtsversion { $gateway_version } und dieser Client liest { $client_version }, deshalb öffnen sie sich hier nicht.
GatewayOlder = Dieses Gateway ist älter als die Versionsprüfung. Ob sich seine Partien hier öffnen, zeigt sich erst, wenn eine beginnt.
GatewaySilent = Dieses Gateway antwortet gerade nicht.
AccountNameHint = Andere sehen ihn als Name#Tag. 3–16 Zeichen: A–Z, 0–9, _ oder -, an beiden Enden ein Buchstabe oder eine Zahl.
AccountPasswordHint = Mindestens 8 Zeichen, kein häufiges Passwort und keiner deiner beiden Namen.
AccountPasswordInvalid = Wähle ein Passwort mit 8–256 Zeichen, das sich von Benutzer- und Anzeigenamen unterscheidet und kein häufiges Passwort ist.
LibraryReadFailed = Die Daten deiner Sammlung ließen sich nicht lesen. Bitte erneut versuchen.
GatewayDeckSubmissionUnavailable = Dieses Gateway kann keine Kontodecks annehmen. Wähle ein anderes Gateway oder bitte den Betreiber um ein Update.
DeckMigrateOpen = Gespeicherte Decks übernehmen
DeckMigrateDevice = Von diesem Gerät
DeckMigrateGateway = Vom ausgewählten Gateway
DeckMigrateHelp = Die Decks werden nach Central kopiert. Die Originale bleiben erhalten.
# Arguments: scanned, imported
DeckMigrateProgress = Geprüft { $scanned } · Übernommen { $imported }
DeckMigrateFailed = Übernahme pausiert. Prüfe Quelle und Verbindung und versuche es erneut. Bereits übernommene Decks bleiben in deiner Sammlung.
DeckMigrateDone = Übernahme abgeschlossen
WelcomeTitle = Dein nächstes Spiel beginnt hier.
WelcomeNote = Baue dein Deck. Finde deinen Tisch. Spiele deinen Stil.
OfflineBenefit = Spiele ohne Account. Offline-Decks bleiben auf diesem Gerät.
LobbyGuide = Wähle dein Deck und tritt einem Tisch bei oder eröffne einen.
DeckHistory = Historie
HistoryHint = Jeder Stand bleibt erhalten. Wiederherstellen erzeugt eine neue Version; spätere Stände bleiben verfügbar.
WorkingDiff = Änderungen gegenüber der zuletzt gespeicherten Version
GrantedActions = Gewährte Aktionen
GrantedLifeCost =
    { $amount ->
        [one] { $amount } Lebenspunkt zahlen
       *[other] { $amount } Lebenspunkte zahlen
    }
GrantedRecipient = Empfänger: { $recipient }
GrantedCancelLifeLoss =
    Diesen bevorstehenden Verlust von { $amount } { $amount ->
        [one] Lebenspunkt
       *[other] Lebenspunkten
    } vor deinem nächsten Ziehsegment aufheben
GrantedConfirm = Aktion ausführen
RestoreVersion = Diesen Stand wiederherstellen
ConfirmRestore = Wiederherstellen bestätigen
RestoreWarning = Dies ersetzt dein Arbeitsdeck einschließlich ungespeicherter Änderungen. Gespeicherte Versionen bleiben erhalten.
CurrentVersion = Aktuell
ChoosePrintShort = Bild
VersionSavedAt = Gespeichert
VersionSupersededAt = Durch nächsten Stand ersetzt
VersionLabel = Version { $version }
LibraryEmpty = Noch keine Decks veröffentlicht. Du kannst ein eigenes erstellen.
NoPastVersions = Mit dem nächsten Speichern beginnt deine Historie.
LibraryLoading = Deine Sammlung wird geladen…
LibraryRetry = Erneut versuchen
LibraryBack = Zurück
LibraryMain = Hauptdeck
LibrarySide = Sideboard
LibraryCommanders = Commander
NoChanges = Keine Änderungen in diesem Bereich.
LibraryCounts =
    { $count ->
        [one] { $count } Karte · { $sideboard } Sideboard
       *[other] { $count } Karten · { $sideboard } Sideboard
    }
LobbyCounts =
    { $count } { $count ->
        [one] Deck
       *[other] Decks
    } · { $tables } { $tables ->
        [one] passender Tisch
       *[other] passende Tische
    }
Composition = Deckübersicht
UniqueCards = Verschiedene Karten
AverageMana = Ø Manabetrag · ohne Länder
LandShare = Länderanteil
OpeningLand = Land in der Starthand
ConfirmDeleteDeck = Endgültig löschen?
AppName = Baylee
Username = BENUTZERNAME
DisplayName = ANZEIGENAME
Password = PASSWORT
PasswordAgain = PASSWORT WIEDERHOLEN
Continue = Weiter
SignIn = Anmelden
CreateAccount = Registrieren
WantAnAccount = Account erstellen
HaveAnAccount = Ich habe schon einen Account
PlayOffline = Offline spielen
PlayingOffline = Offline: deine Decks und ein Tisch voll Haus-KI
Settings = Einstellungen
MusicPlaying = Musik
MusicSilent = Musik aus
Language = Sprache
Graphics = Grafik
GraphicsPreset = Qualität
QualityLow = Niedrig
QualityMedium = Mittel
QualityHigh = Hoch
QualityUltra = Ultra
QualityCustom = Angepasst
AntiAliasing = Kantenglättung
VSync = VSync
VSyncAdaptive = adaptiv
FrameLimit = Bildratenlimit
Unlimited = unbegrenzt
BackgroundFrames = Im Hintergrund
RowRestLimit = Bildrate in Ruhe
AmbientEffects = Umgebungseffekte
Audio = Lautstärke
MasterVolume = Gesamt
EffectsVolume = Spielklänge
MuteInBackground = Im Hintergrund stumm
MuteAllAudio = Alles stummschalten
HelpMuteAllAudio = Schaltet Musik und Effekte stumm und behält die eingestellten Lautstärken
UpdateReady = Update { $version } bereit – wird beim Beenden installiert
UpdateAvailable = Update { $version } verfügbar – hier herunterladen
UpdatedTo = Aktualisiert auf { $version }
UpdateWhyOff = Automatische Updates sind in den Einstellungen aus.
UpdateWhyDev = Das ist ein Entwicklungs-Build: Er sucht nach Updates, installiert sie aber nie selbst.
UpdateWhyFolder = Baylee darf seinen eigenen Ordner nicht beschreiben und sich darum nicht ersetzen.
UpdateWhyMoveApp = macOS startet Baylee aus einer schreibgeschützten Kopie. Verschiebe es nach „Programme“, dann kann es sich selbst aktualisieren.
UpdateWhyReadOnly = Baylee installiert hier keine Updates: Es darf { $folder } nicht beschreiben ({ $error }). Verschiebe es in deinen Programme-Ordner, dann kann es das.
UpdateTranslocated = macOS startet Baylee aus einer schreibgeschützten Kopie, weil es noch dort liegt, wo es entpackt wurde. Updates installieren sich trotzdem; nach „Programme“ verschoben, startet es ohne diesen Umweg.
UpdateMoveHome = In meinen Programme-Ordner verschieben
UpdateMoveSystem = Für alle nach „Programme“ verschieben
UpdateMoveWhat = Kopiert Baylee dorthin, startet die Kopie und beendet die laufende. Die alte Kopie wird nur gelöscht, wenn du es sagst.
UpdateMoveFailed = Baylee ließ sich nicht verschieben: { $error }
UpdateMoved = Baylee läuft jetzt aus { $path }.
UpdateOldCopy = Die alte Kopie liegt noch unter { $path }.
UpdateTrashOld = Alte Kopie in den Papierkorb
UpdateKeepOld = Behalten
UpdateTrashFailed = Sie ließ sich nicht in den Papierkorb legen ({ $error }); zieh sie selbst hinein, wenn du magst.
UpdateWhyNotVerified = Der Download ließ sich nicht als unserer bestätigen und wurde nicht installiert.
UpdateWhyCancelled = Du hast diesen Download abgebrochen.
UpdateWhyOther = Dieses Update lässt sich nicht automatisch installieren.
ReleaseNotes = Versionshinweise
UpdateRestartOffer = Starte jetzt neu und mach genau hier weiter – oder später: Es wird beim Beenden installiert.
UpdateRestartNow = Jetzt neu starten
UpdateLater = Beim Beenden
UpdateRemindLater = Später erinnern
UpdateRestartFailed = Neustart nicht möglich: { $error }
ResumeFailed = Konnte nicht dort weitermachen, wo du warst – normaler Start.
ResumeGameDiffers = Die Partie ließ sich nicht genau so wiederherstellen und wurde nicht fortgesetzt.
ResumeHousePlayed = Zurück am Tisch – das Haus hat während des Neustarts für dich gespielt.
ResumeSeatHeld = Zurück am Tisch – dein Platz wurde während des Neustarts freigehalten.
UpdateAutoCheck = Automatisch nach Updates suchen
UpdateAutoCheckWhy = Fragt GitHub beim Start und alle sechs Stunden. GitHub sieht dabei deine IP-Adresse und diese Version. Aus: gar keine Anfrage.
UpdateAutoInstall = Automatisch aktualisieren
UpdateAutoInstallWhy = Lädt ein signiertes Update herunter und installiert es beim Beenden.
UpdateCheckNow = Nach Updates suchen
UpdateChecking = Suche läuft…
UpdateUpToDate = Baylee ist aktuell.
UpdateCheckFailed = Die Suche nach Updates hat nicht geklappt.
UpdateCardTitle = Update { $version }
UpdateCardReady = Update { $version } ist bereit
UpdateCardAvailable = Update { $version } verfügbar
UpdateDownloading = Wird heruntergeladen…
UpdateVerifying = Wird geprüft…
UpdateUnpacking = Wird entpackt…
UpdateBytesOf = { $received } von { $total }
UpdatePercent = { $percent } %
UpdateLeftSeconds = noch etwa { $count } s
UpdateLeftMinutes = noch etwa { $count } min
UpdateLeftMoment = nur noch wenige Sekunden
UpdateLeftHours = noch über eine Stunde
UpdateDownloaded = { $size } heruntergeladen
UpdateSignatureVerified = Signatur bestätigt
UpdateDownloadingLine = Update { $version } wird heruntergeladen
UpdateVerifyingLine = Update { $version } wird geprüft…
UpdateUnpackingLine = Update { $version } wird entpackt…
UpdateFailedLine = Update { $version } nicht heruntergeladen – neuer Versuch bei der nächsten Suche
UpdateFailedWhy = Der Download ist abgebrochen ({ $error }). Baylee versucht es bei der nächsten Suche erneut.
UpdateTryAgain = Erneut versuchen
UpdateParallel = Parallele Downloads
UpdateParallelWhy = Teilt große Updates auf mehrere Verbindungen für schnellere Downloads auf. Aus: eine Verbindung.
UpdateStepDownload = Download
UpdateStepVerify = Prüfen
UpdateStepUnpack = Entpacken
UpdateStepReady = Bereit
UpdatePaused = Pausiert
UpdatePausedLine = Update { $version } pausiert
UpdatePause = Pause
UpdateResume = Fortsetzen
UpdateCancel = Abbrechen
UpdateDownloadAgain = Herunterladen
UpdateWhatsNew = Neuigkeiten
UpdateDetails = Details
UpdateCopyDetails = Details kopieren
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
AccountDeleted = Account gelöscht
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
PlayTheHouse = Gegen das Haus
SeatHouse = Haus-KI
RoomPassword = RAUM-PASSWORT
OpenATableFor = Tisch eröffnen für
NoTablesOpen = Noch ist es ruhig an den Tischen. Eröffne deinen und lade jemanden zum Spielen ein.
OfflineReadyToPlay = Dein Deck ist bereit. Spiele direkt gegen die Haus-KI oder erstelle einen Tisch mit eigener Platz- und Teamaufteilung.
GatewayUnreachable = Das Gateway antwortet nicht. Neuer Versuch läuft…
GatewayBack = Das Gateway ist wieder da.
NoNewGames = Gerade können keine neuen Spiele beginnen – vielleicht wird der Server aktualisiert. Laufende Spiele gehen weiter.
NoTableMatches = Kein Tisch passt zu „{ $query }“
NoTableMatchesFilters = Kein Tisch passt zu diesen Filtern
PlayClearFilters = Filter zurücksetzen
Join = Mitspielen
Ready = Bereit
NotReady = Nicht bereit
Start = Starten
Leave = Verlassen
UseMyDeck = mein Deck
MakeHost = zum Gastgeber
SitHere = hier sitzen
SeatToAi = → KI
SeatToOpen = → frei
SeatToLlm = → Sprachmodell
RoomLlmPlays = Sprachmodell: { $model }, Aufwand { $effort }
RoomLlmEffortOwn = wie das Modell es vorgibt
RoomLlmNoEfforts = Für dieses Modell kennt dieser Build keine Aufwandsstufe.
RoomLlmRemove = Modell entfernen
RoomLlmStarting = Seine Seat-Bridge besetzt den Platz, sobald der Raum ihn als frei führt.
HostedEntry = Gateway-Modell
HostedTitle = Gateway-Modell für Platz { $seat }
HostedIntro = Ein Modell, das das Gateway betreibt, spielt auf diesem Platz. Wähle eines:
HostedAsking = Frage das Gateway…
HostedNone = Dieses Gateway bietet gerade kein Modell an.
HostedBackAt = wieder ab { $time }
HostedNotNow = gerade nicht verfügbar
HostedStarting = Startet…
HostedReady = Bereit
HostedFailed = Das Gateway-Modell ist ausgefallen: { $reason }
HostedNoReason = ohne Angabe
HostedDataGoesTo = Spieldaten gehen an { $vendor }
HostedTakeBack = Zurücknehmen
GameLlmTitle = Sprachmodell-Plätze (Debug: ab der nächsten Entscheidung)
GameLlmHouse = Haus-KI
AiNovice = Anfänger
AiCasual = Locker
AiSteady = Solide
AiSharp = Scharf
AiExpert = Experte
AiSeer = Seher (unfair)
PageBack = ‹ Zurück
PageMore = Mehr ›
PageOf = { $first }–{ $last } von { $total }
SeatOpen = Platz { $seat } · frei
SeatAi = Platz { $seat } · KI ({ $difficulty })
SeatTaken = Platz { $seat } · { $player }
SeatYours = Platz { $seat } · { $player } (du)
Seated = { $count }/{ $total } besetzt
SeatCount = { $count } Plätze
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
PlayAgain = Nochmal spielen
SignedIn = angemeldet
SignedOut = abgemeldet
NeedUsernameAndPassword = Bitte gib deinen Benutzernamen und dein Passwort ein.
UsernameInvisible = Dieser Benutzername enthält ein unsichtbares Zeichen.
UsernameCharacters = Ein Benutzername darf nur aus Buchstaben (A–Z), Ziffern sowie _, - und . bestehen.
UsernameLength = Ein Benutzername muss zwischen 3 und 24 Zeichen lang sein.
UsernameEdge = Ein Benutzername muss mit einem Buchstaben oder einer Ziffer beginnen und enden.
UsernameDoubled = In einem Benutzernamen dürfen _, - und . nicht direkt aufeinanderfolgen.
YourUsernameIs = angemeldet – dein Benutzername ist { $username }; die Adresse funktioniert noch bis Ende 2026
PlayAsGuest = Als Gast spielen
ContinueAsGuest = Weiter als { $handle }
GuestName = GASTNAME
GuestDefaultName = Guest
JoiningAsGuest = trete als Gast bei…
PlayingAsGuest = du spielst als Gast
GuestNotice = Du spielst als Gast. Dieser Account und seine Decks werden etwa 30 Tage nach deinem letzten Besuch gelöscht.
GuestEnded = Dieser Gast-Account ist abgelaufen. Bitte melde dich an oder starte als neuer Gast.
NoGuests = Dieses Gateway lässt derzeit keine Gäste zu.
GuestSignOutQuestion = { $name } abmelden?
GuestSignOutHint = Ein Gast kann sich nicht wieder anmelden. Abmelden löscht diesen Gast und seine Decks sofort.
GuestSwitchGatewayQuestion = Gateway wechseln?
GuestSwitchGatewayHint = Diesen Gast gibt es nur auf diesem Gateway, und er kann sich nicht wieder anmelden. Der Wechsel löscht ihn und seine Decks sofort.
NeedDisplayName = Bitte gib einen Anzeigenamen ein.
PasswordsDiffer = Die eingegebenen Passwörter stimmen nicht überein.
BannedUntil = Dieser Account ist bis { $until } gesperrt. Grund: { $reason }
BannedForGood = Dieser Account ist gesperrt. Grund: { $reason }
ChooseNewPassword = Neues Passwort wählen
PasswordWasReset = Ein Admin hat dein Passwort zurückgesetzt. Wähle ein neues, um dich anzumelden.
NewPassword = NEUES PASSWORT
SetNewPassword = Passwort setzen und anmelden
NewPasswordIsTheOld = Bitte wähle ein neues Passwort, das sich vom bisherigen unterscheidet.
SettingPassword = Dein Passwort wird gesetzt…
NoSignUps = Dieses Gateway nimmt derzeit keine neuen Registrierungen an.
CreatingAccount = erstelle den Account…
SigningIn = melde mich an…
AccountCreated = Account erstellt – melde mich an…
LoadingPool = lade den Kartenpool…
SavingDeck = speichere das Deck…
DeckSaved = Deck gespeichert
OpeningDeck = öffne das Deck…
DeletingDeck = lösche das Deck…
DeckDeleted = Deck gelöscht
OpeningTable = eröffne einen Tisch…
SittingDown = setze mich…
PlayingAgain = spiele nochmal…
SayingReady = bereit…
SayingNotReady = nicht bereit…
Starting = starte…
HandingOver = übergebe den Raum…
ArrangingTable = richte den Tisch her…
LeavingTable = verlasse den Tisch…
PickADeckFirst = wähle zuerst ein Deck
TableOpen = Tisch offen – warte auf Gegner
TableOpenHouse = Tisch offen – richte die Plätze ein und starte
OpponentSatDown = ein Gegner hat sich gesetzt
YouAreSeated = du sitzt – melde dich bereit, dann startet der Gastgeber
TakingTheSeat = nehme den Platz ein…
GameEnded = das Spiel ist vorbei
Unreadable = konnte { $what } vom Gateway nicht lesen
TheGameList = die Tischliste
TheDeckList = die Deck-Liste
TheSignIn = die Anmeldung
TheSeat = den Platz
ThePool = den Kartenpool
ThePrintings = die Drucke
TheDeck = das Deck
SettingsTitle = Einstellungen
Back = Zurück
SettingsOnAccount = In deinem Account gespeichert – sie begleiten dich an jeden Tisch.
SettingsOnDevice = Auf diesem Rechner gespeichert. Melde dich an, und sie folgen deinem Account.
Keys = Tasten
Automation = Automatik
WhereToStop = Wo angehalten wird
PressAKey = drücke eine Taste…
Unbound = nicht belegt
ResetAll = Alles zurücksetzen
Reset = zurücksetzen
SwitchOn = an
SwitchOff = aus
RailExplain = An einem hellen Schritt hält der Tisch an und fragt dich; die anderen gibt der Client für dich ab. Ein roter Schritt hält auch dann, wenn du zur nächsten Phase oder zum nächsten Zug springst oder in gegnerischen Zügen abgibst. Jeder Druck schaltet einen Schritt weiter: aus, hell, rot. Eine Voreinstellung ist ein Anfang: Jeden Schritt kannst du selbst umstellen.
UsePreset = nutzen
RailPresetEveryStep = Überall anhalten
RailPresetEveryStepDetail = Frag mich in jedem Schritt beider Züge.
RailPresetQuietSteps = Stille Schritte überspringen
RailPresetQuietStepsDetail = Nicht Enttappen, Versorgung, Ziehen, Schaden oder Aufräumen – dort wird nichts entschieden.
RailPresetStandard = Standard-Stopps
RailPresetStandardDetail = Deine Hauptphasen und jede Angriffs- und Blockansage, in fremden Zügen dazu deren Hauptphasen und das Endsegment. Deine Hauptphasen und ihr Endsegment sind rot: Dort hält der Tisch auch, wenn du vorspringst.
RailPresetCompetitive = Turnier-Stopps
RailPresetCompetitiveDetail = Deine beiden Hauptphasen, beide Kampfansagen und das gegnerische Endsegment.
YourTurns = Deine Züge
TheirTurns = Gegnerische Züge
HoldTheTableStill = Tisch ruhig halten
HoldTheTableStillWhy = Karten und Kamera springen hin, statt sich zu bewegen.
Sky = Himmel
SkyWhy = Wetter hinter dem Tisch. Am Spiel ändert es nichts.
SkyAuto = Automatisch
SkyDay = Tag
SkyNight = Nacht
Atmosphere = Atmosphäre
AtmosphereWhy = Polarlichter und wandernde Sterne am Nachthimmel.
AtmosphereOff = Aus
AtmosphereSoft = Zart
AtmosphereFull = Voll
Sound = Ton
SoundWhy = Kurze Töne für Lebenspunkte, deinen Zug und das Spielende.
SoundFull = An
SoundHalf = Leiser
SoundOff = Aus
ActPrimary = Das Naheliegende tun
ActConfirmTargetBatch = Ziele für diese Serie bestätigen
ActConfirm = Bestätigen / Priorität abgeben
ActCancel = Abbrechen
ActActivateCard = Karte spielen oder wählen
ActActivateGroup = Alle Karten der Gruppe wählen
ActCursorLeft = Cursor nach links
ActCursorRight = Cursor nach rechts
ActCursorUp = Cursor nach oben
ActCursorDown = Cursor nach unten
ActCombatFocusNext = Auf den nächsten Verteidiger zielen
ActCombatFocusPrev = Auf den vorigen Verteidiger zielen
ActCombatNone = Nichts deklarieren
ActNextPhase = Zur nächsten Phase springen
ActNextTurn = Zum nächsten Zug springen
ActToggleTextView = Kartentext statt Bild lesen
ActToggleBrowser = Zonenbrowser öffnen, auch wenn die oberste Karte eines Friedhofs leuchtet
ActToggleLog = Spielprotokoll öffnen
ActToggleTowerItems = Turm-Ausrüstung ansehen
ActHoldForStack = Stapel auflösen lassen
ActHoldForTurn = Nichts mehr in diesem Zug
ActMulliganKeep = Diese Hand behalten
ActMulliganTake = Mulligan
ActAnswerYes = Ja
AnswerYesBatch = Ja für alle { $count } gleichen Fähigkeiten
NoMaxHandSize = Keine maximale Handkartenzahl
AutoCombatDamage = Rest automatisch verteilen
CombatShareTitle = Kampfschaden verteilen
CombatShareRecipient = Kreatur, die Schaden erhält
CombatShareConfirm = Schaden zuweisen
CombatShareProgress = Ziel { $current } von { $total }
CombatSharePool = { $amount } Schaden verfügbar
CombatShareRemaining = Danach bleiben { $amount } Schaden übrig
CombatShareMinimum = Minimum · { $amount }
CombatShareLethal = Tödlich · { $amount }
CombatShareAll = Alles · { $amount }
CombatShareTrampleTarget = Trampelschaden → { $target }
CombatShareTrampleExact = { $amount } Schaden erreicht dieses Ziel
CombatShareTramplePending = Überschüssiger Schaden trifft das Ziel, sobald jedem Blocker tödlicher Schaden zugewiesen ist
CombatShareTrampleBlocked = Bei dieser Zuweisung geht kein Trampelschaden durch
ActAnswerNo = Nein
ActNumberUp = Zahl hoch
ActNumberDown = Zahl runter
ActTextPageUp = Text eines Stapeleintrags hochblättern
ActTextPageDown = Text eines Stapeleintrags runterblättern
ActRailUp = Phasenleiste hoch
ActRailDown = Phasenleiste runter
RowTableLean = Tischwinkel
HelpTableLean = Wie steil die Kamera auf einen Tisch mit drei oder mehr Plätzen blickt. Steil zeichnet dein eigenes Brett etwa ein Drittel größer und die fernen Plätze etwas kleiner; flach zeichnet alle Bretter gleich groß.
LeanSteep = Steil
LeanGentle = Flach
RowVisitCamera = Platz ansehen
HelpVisitCamera = Wo die Kamera steht, wenn du einen anderen Platz ansiehst (sein Button, F). Automatisch: hinter einem Mitspieler, als säßest du neben ihm, und gegenüber einem Gegner, dessen Brett du dann wie im Duell liest. Oder immer dahinter mit deiner Reihe oder der Uhr im Bild, dahinter immer mit der Uhr, oder gegenüber.
VisitAuto = Automatisch
VisitBehind = Dahinter
VisitBehindDial = Dahinter, Uhr
VisitAcross = Gegenüber
PriorityCueOn = Prioritätston: an
PriorityCueOff = Prioritätston: aus
FollowTurnOn = Tisch folgt dem Zug: an
FollowTurnOff = Tisch folgt dem Zug: aus
RowPriorityCue = Prioritätston
HelpPriorityCue = Ein weicher Schlag, wenn der Tisch auf dich zu warten beginnt – nur auf deinem eigenen Gerät, nie für die anderen. Er hat einen eigenen Schalter; der Musik-Schalter schaltet ihn nie stumm.
ActFocusNextSeat = Nächsten Platz ansehen
ActFocusPrevSeat = Vorigen Platz ansehen
ActFocusHome = Zurück zu meinem Platz
ActArrangementMenu = Anordnung wählen
ActNextArrangement = Nächste Anordnung
ActHandDrawer = Hand auf- oder zuklappen (Handy)
TypesInDeck = Am häufigsten in deinem Deck
TypesAll = Alle Typen
CastFirstQuestion = { $spell } wirken: { $question } – bezahlt wird danach
CancelCast = Wirken abbrechen
ActFoldDecision = Entscheidung ein- oder ausklappen
ArrRing = Ring
ArrRingBlurb = Alle Plätze am Ring; die Kamera besucht sie.
ArrUprightRing = Aufrechter Ring
ArrUprightRingShort = Aufrecht
ArrUprightRingBlurb = Der Ring, jedes Brett aufrecht zu dir; ein Besuch zoomt heran.
ArrTurntable = Drehteller
ArrTurntableBlurb = Du und ein Gegner wie im Duell, die anderen klein an den Seiten; die Wahl eines Platzes dreht den Tisch.
ArrArcRail = Bogenschiene
ArrArcRailBlurb = Die Gegner auf einem Bogen über dir; die Kamera fährt die Schiene entlang.
ArrPods = Raster
ArrPodsBlurb = Jeder Gegner aufrecht in einem Raster, von oben gesehen; ein Besuch zoomt heran.
ArrSpotlight = Rampenlicht
ArrSpotlightBlurb = Ein Duell gegen einen Platz, die anderen als Chips in der Leiste; mit „Tisch folgt dem Zug“ folgt es dem Spiel.
ArrTurntableRows = Drehteller+
ArrTurntableRowsBlurb = Drehteller bis vier Plätze, Rampenlicht ab fünf oder auf dem Handy.
ArrResolvedTo = Hier: { $arrangement }
ArrFocusRing = Fokusring
ArrFocusRingBlurb = Ein Duell in der Mitte, die anderen Plätze als Ausschnitte an den Rändern.
ArrNotInADuel = Im Duell gibt es nur eine Anordnung
ArrComing = Kommt ({ $package })
ArrNotHereSeats = Nicht bei so vielen Plätzen in einem Fenster dieser Größe
ArrNotHereWindow = Nicht in einem so kleinen Fenster
ArrNotOnAPhone = Nicht auf dem Handy
ArrExperimental = experimentell
ArrRememberForSeats = Für { $count } Plätze merken
ArrLettersNote = Die Buchstaben stehen für Bildzeichen, die noch gezeichnet werden.
ArrGameMenuRow = Anordnung › { $arrangement }
RowArrangement = Tischanordnung
HelpArrangement = Wie die Plätze an einem Tisch für drei oder mehr angeordnet sind. P wählt am Tisch eine Anordnung, Shift+P die nächste; dies ist der Standard.
RowFollowTurn = Tisch folgt dem Zug
HelpFollowTurn = Beginnt der Zug eines anderen Spielers, zeigt der Tisch dessen Platz – eine Kamera-Anordnung besucht ihn, die anderen holen ihn herüber – und in deinem Zug kehrt er zu deinem zurück. Er wartet, während du eine Frage beantwortest; ein Platz, den du selbst ansiehst, bleibt bis zum nächsten Zugbeginn.
RowArrangementBySeats = Je Tischgröße
HelpArrangementBySeats = Eine für eine Tischgröße gemerkte Anordnung gilt an jedem Tisch dieser Größe statt des Standards.
ArrSeats = { $count } Plätze
ArrAsDefault = Standard
ArrKeysHint = P wählt die Anordnung · Shift+P die nächste
GroupAnswering = Antworten
GroupMovingAround = Bewegen
GroupCombat = Kampf
GroupPhases = Phasen
GroupQuestions = Fragen
GroupDisplay = Darstellung
GroupChat = Chat
ActChatCommand = Chat: Befehl tippen (/)
ActChatReply = Chat: letztem Flüstern antworten
ActChatOpen = Chat: Eingabe öffnen
ActFriends = Freundesliste
AutoPassLabel = Abgeben, wenn nichts zu tun ist
AutoPassDetail = Kein Land, kein Zauberspruch, keine Fähigkeit, keine Karte zum Aussetzen: ohne Nachfrage abgeben.
AutoSkipTurnsLabel = In gegnerischen Zügen abgeben
AutoSkipTurnsDetail = Nur Priorität. Aufs Blocken verzichtet es nie für dich.
AutoSkipAttacksLabel = Leere Angriffsansage überspringen
AutoSkipAttacksDetail = Nur wenn nichts, das du kontrollierst, angreifen kann.
AutoSkipBlocksLabel = Leere Blockansage überspringen
AutoSkipBlocksDetail = Nur wenn nichts, das du kontrollierst, blocken kann.
RailUntap = Enttappen
RailUpkeep = Versorgung
RailDraw = Ziehen
RailMain1 = Haupt 1
RailCombatBegin = Kampfbeginn
RailAttackers = Angreifer
RailBlockers = Blocker
RailDamage = Schaden
RailCombatEnd = Kampfende
RailMain2 = Haupt 2
RailEndStep = Endsegment
RailCleanup = Aufräumen
MutateOnTop = Obenauf legen
MutateUnderneath = Darunter legen
ChooseMutatePosition = Position beim Mutieren wählen
ChooseSpellEnding = Wohin geht der Zauberspruch?
SpellEndingHand = Zurück auf deine Hand (Rückkauf)
SpellEndingRebound = Ins Exil, in deiner nächsten Versorgung kostenlos wirken
SpellEndingAdventure = Ins Exil, auf ein Abenteuer
SpellEndingOmen = In die Bibliothek des Besitzers mischen (Omen)
SpellEndingExile = Ins Exil
ChooseDungeon = Gewölbe wählen
ChooseDungeonRoom = Nächsten Raum wählen
ColorWhite = Weiß
ColorBlue = Blau
ColorBlack = Schwarz
ColorRed = Rot
ColorGreen = Grün
ColorColourless = Farblos
KindCreature = Kreatur
KindInstant = Spontanzauber
KindSorcery = Hexerei
KindArtifact = Artefakt
KindKindred = Stammeskarte
KindEnchantment = Verzauberung
KindPlaneswalker = Planeswalker
KindBattle = Schlacht
KindLand = Land
KindOther = Sonstiges
GroupCreatures = Kreaturen
GroupPlaneswalkers = Planeswalker
GroupInstants = Spontanzauber
GroupSorceries = Hexereien
GroupArtifacts = Artefakte
GroupEnchantments = Verzauberungen
GroupBattles = Schlachten
GroupLands = Länder
GroupOther = Sonstiges
SortName = A–Z
SortCost = Kosten
SortType = Typ
SortBy = Sortierung: { $order }
PaneCards = Karten ({ $count })
RoomDraft = Ungespeicherte Einstellungen · übernimm deine Änderungen vor dem Start.
RoomTitle = Dein Tisch
RoomName = Raumname
RoomRules = Regeln & Startaufstellung
RoomHostHelp = Du richtest den Tisch ein. Die Spieler wählen ihr Deck selbst und melden sich bereit.
RoomOfflineHelp = Wähle Decks und KI-Stärke. Passe bei Bedarf die Startregeln an und starte das Spiel.
RoomGuestHelp = Der Gastgeber richtet den Tisch ein. Wähle unten dein Deck und melde dich dann bereit.
RoomPlayers = Spieler & Plätze
RoomLife = Start-Lebenspunkte
RoomBoard = Permanents suchen
RoomStartingCards = Startkarten · { $count }
RoomApply = Einstellungen übernehmen
RoomLockHelp = Leer lassen, um das bisherige Passwort beizubehalten. Änderungen gelten nach „Einstellungen übernehmen“.
RoomUnlock = Passwort entfernen
RoomTemplate = Startvorlage
RoomCardAppearance = Edition & Foil
RoomCardCounters = Startmarken
RoomCounterKind = Markenart
RoomCounterHint = +1/+1, -1/-1, loyalty, lore, time, charge, poison, energy, rad, lifelink, level, flying, shadow, indestructible, hone; beliebige +X/+Y- oder -X/-Y-Paare; custom:ID
RoomAddCounter = Marke hinzufügen
RoomRemoveCard = Karte entfernen
RoomNoCardMatches = Kein passendes Permanent gefunden.
RoomFast = Start mit fünf Ländern
RoomPlanechase = Planechase · nicht verfügbar: Weltenkarten und Weltenwürfel sind noch nicht umgesetzt.
RoomSuccession = Verlässt der Gastgeber den Raum, übernimmt der am längsten anwesende Spieler.
RoomPickDeck = Deck auswählen
RoomDefault = Standard verwenden
RoomNoDeck = Noch kein Deck gewählt
PaneDeck = Deck ({ $count } / { $sideboard })
LeaveWithoutSaving = Ohne Speichern verlassen
BackToDecks = ‹ Decks
EditingADeck = Deck bearbeiten
ANewDeck = Neues Deck
SaveDeck = Deck speichern
DeckIsSaved = Gespeichert
HideFilters = Filter ausblenden
ShowFilters = Filter
ClearFilters = Zurücksetzen
PlayableOnly = Nur spielbare
PoolTally = { $count } von { $total } Karten{ $suffix }
PoolNarrow = {" "}– { $count } angezeigt, tippe weiter zum Eingrenzen
NothingMatches = nichts gefunden – versuche es mit weniger Filtern
NoPrintings = keine Drucke
LookingForPrintings = suche weitere Drucke…
PrintingAt = { $position } von { $total }
NoCatalogOnlyThis = Weitere Drucke konnten nicht geladen werden. Referenzdruck wird angezeigt.
ReferencePrinting = Referenzdruck
AllSets = Alle
FinishPlain = Normal
FinishFoil = Foil
FinishEtched = Geätzt
AddPrinting = Hinzufügen
CountInZone = { $count } { $zone }
ZoneDeck = im Deck
ZoneSideboard = im Sideboard
NoArtForPrinting = kein Bild für diesen Druck
NoRulesText = kein Regeltext – dieses Gateway hat keinen Kartenkatalog
NotAsPrinted = { $coverage } – diese Karte funktioniert nicht wie gedruckt
AddToDeck = + Deck
AddToSideboard = + Sideboard
MoveToSideboard = → Sideboard
MoveToDeck = → Deck
RemoveCard = entfernen
IsCommander = Commander ✓
SetCommander = als Commander
HeldInDeck = { $count } im Deck
HeldInSideboard = { $count } im Sideboard
HeldInBoth = { $count } im Deck, { $sideboard } im Sideboard
CoverageGenerated = ungetestet
CoveragePartial = teilweise
CoverageStub = Platzhalter
DeckNameLabel = DECKNAME
TabMain = Deck { $count }
TabSide = Sideboard { $count }
DeckMakeup =
    { $lands } { $lands ->
        [one] Land
       *[other] Länder
    } · { $creatures } { $creatures ->
        [one] Kreatur
       *[other] Kreaturen
    } · { $spells } { $spells ->
        [one] anderer Zauberspruch
       *[other] andere Zaubersprüche
    }
DeckEmptyHint = leer – tippe links auf eine Karte, um sie hinzuzufügen
EmptyTheDeck = Deck leeren
DroppedCards = entfallen: { $card }
DeckNeedsName = Das Deck braucht einen Namen.
DeckNameTooLong = Der Name ist zu lang (höchstens 64 Zeichen).
DeckIsEmpty = Das Deck ist leer.
TooManyLines = Höchstens { $count } verschiedene Karten je Liste.
TooManyCards = Höchstens { $count } Karten je Liste.
CardGoneFromPool = { $card } ist nicht mehr im Kartenpool.
CommanderNoLongerEligible = { $card } kann kein Commander mehr sein – dieses Deck wird ohne einen gespeichert.
DeckTooSmall =
    { $count ->
        [one] { $count } Karte – ein Constructed-Deck braucht mindestens { $min }.
       *[other] { $count } Karten – ein Constructed-Deck braucht mindestens { $min }.
    }
SideboardTooBig = Ein Sideboard hat üblicherweise höchstens { $count } Karten.
ThinOnLands =
    { $count ->
        [one] { $count } Land bei { $total } Karten ist knapp für diese Kurve.
       *[other] { $count } Länder bei { $total } Karten sind knapp für diese Kurve.
    }
ShakyCards =
    { $count ->
        [one] { $count } Karte ist noch nicht vollständig umgesetzt und funktioniert nicht wie gedruckt: { $names }.
       *[other] { $count } Karten sind noch nicht vollständig umgesetzt und funktionieren nicht wie gedruckt: { $names }.
    }
ImportNoneStubsShaky =
    { $count ->
        [one] Keine Platzhalter. { $count } Karte ist noch nicht vollständig umgesetzt: { $names }.
       *[other] Keine Platzhalter. { $count } Karten sind noch nicht vollständig umgesetzt: { $names }.
    }
CardUnderneath = DARUNTER
CardAttached = ANGELEGT
WaitingForPlayer = Warte auf { $player }
WaitingForPlayers = Warte auf { $count } Spieler
WaitingForHeldSeat = Warte auf das Haus – { $player } ist abwesend
PayOrPass = Du schuldest Mana. Klicke ein Land, um es zu tauschen; getappt wird erst beim Bezahlen.
PayGo = Bezahlen
DeclinePayment = Nicht zahlen
DeclinePaymentCast = Nicht zahlen – der Zauberspruch geht zurück
DeclinePact = Nicht zahlen – du verlierst das Spiel
PayCostHint = Gefüllte Symbole sind bezahlt, Ringe noch offen. Klicke eine Quelle auf dem Tisch, um sie zu tauschen; getappt wird erst beim Bezahlen.
PayCancelHint = Abbrechen
PaySpareHint = { $spare } mehr als nötig: ihr Mana bleibt im Pool
PayResetHint = Vorschlag wiederherstellen
PaymentShort = Nicht genug Mana: für die offenen Symbole ist keine Quelle mehr frei.
AiSaidHead = { $player } denkt
AiSaidThinking = Überlegung: { $thought }
AiSaidChose = Wahl: { $choice }
AiSaidCost =
    { $count ->
        [one] { $count } Token, { $seconds } s
       *[other] { $count } Tokens, { $seconds } s
    }
MaskChoose = Wähle eine Kreatur zum verdeckten Wirken (X = { $x }) oder lehne ab
MaskReceipt = Tatsächliche Manazahlung: { $mana }; feste Aktivierungskosten: { $fixed_cost }
CommandChoose = Wähle die Karte, die dieser Spieler nach Möglichkeit spielen muss
ConfirmFaceDown = Verdeckt wirken
DeclineCast = Nicht wirken
ChooseTextReplacement = Wähle das bisherige und das neue Wort
TextReplacementSummary = Wortänderung: { $from } → { $to }
TextOldWord = Bisheriges Wort
TextNewWord = Neues Wort
ChooseRequiredMana = Wähle eine Manafähigkeit eines Landes
RequiredManaProgress =
    { $count ->
        [one] Verpflichtend – { $count } Aktivierung ausgeführt
       *[other] Verpflichtend – { $count } Aktivierungen ausgeführt
    }
DecidingFor = Du entscheidest für { $player }
ForPlayer = Für { $player }: { $question }
ControlTakesYourTurn = { $player } steuert deinen Zug
ControlDecidesForYou = { $player } entscheidet für dich
ControlDecidesForOther = { $controller } entscheidet für { $player }
ControlUnderYours = Gesteuert
ControlUnderYoursShown = Angezeigt
ControlledBy = Gesteuert von { $player }
ControlHandOf = Hand von { $player } · unter deiner Kontrolle
ControlChipHint = Drücken, um vom Platz von { $player } aus zu spielen: Hand, Mana und Fragen dieses Spielers
ControlChipHintBack = Drücken, um zur eigenen Hand zurückzukehren
ControlTurnOf = Zug von { $player } — gesteuert von { $controller }
RowFollowControl = Dem gesteuerten Spieler folgen
HelpFollowControl = Steuerst du einen anderen Spieler (Mindslaver), zeigt der Tisch dessen Hand, Mana und Fragen, sobald eine seiner Entscheidungen ansteht, und wieder deine, sobald eine eigene kommt. Ein Platz, den du an seinem Chip wählst, bleibt bis zur nächsten Entscheidung. Aus bleibt der Tisch, wo du ihn hinstellst.
ActCyclePerspective = Vom nächsten gesteuerten Platz aus spielen
DamageTurnFaceUp = Vor dem Schaden aufdecken
GrantedPaymentHint = Mana erzeugen oder passen.
PrepareManaPayment = Du kannst Mana erzeugen, um bis zu { $amount } Schaden zu verhindern. Passe, um den Betrag zu wählen.
ChooseManaPayment = Wie viel Mana zahlen? ({ $min }–{ $max }; bis zu { $amount } Schaden verhindern)
PrepareVariableMana = Du kannst Mana erzeugen. Passe, um den Betrag zu wählen ({ $min }–{ $max }).
ChooseVariableMana = Wie viel Mana zahlen? ({ $min }–{ $max })
ChooseVariableEnergy = Wie viel Energie zahlen? ({ $min }–{ $max })
ChooseVariableLife = Wie viele Lebenspunkte zahlen? ({ $min }–{ $max })
ChooseDamageSource = Wähle eine Schadensquelle
LogFromStack = vom Stapel
LogIntoStack = auf den Stapel
SourceHand = Hand
SourceLibrary = Bibliothek
SourceCurrent = aktuell
SourceHistorical = früheres Objekt
SourceVersion = Objektversion { $version }
SourceReferences = { $count } auf dem Stapel
SourceFaceDown = Verdeckte Quelle
SourceUnknown = Unbekannte Quelle
DamageCombat = Kampfschaden
DamageNoncombat = Nichtkampfschaden
DamagePart = { $source } → { $recipient }: { $amount } ({ $kind })
DamageShield = Verhindere die nächsten Schadenspunkte; Schild übrig: { $remaining }
DamageReplaceAmount = Setze den Schaden jeder angegebenen Quelle an jedem Empfänger auf { $amount }; dies ist keine Schadensverhinderung
DamageMultiplyAmount = Vervielfache jeden angegebenen Schaden mit { $factor }; dies ist keine Schadensverhinderung
DamageAddAmount = Erhöhe den Schaden jeder angegebenen Quelle an jedem Empfänger um { $extra }; dies ist keine Schadensverhinderung
DamageReflect = Die Quelle dieses Effekts fügt { $player } zusätzlich den angegebenen Schaden zu
DamageShieldCounter = Entferne eine Schildmarke und verhindere den Schaden dieses Ereignisses
DamageEventShield = Verhindere Schaden dieses Ereignisses; übrig: { $remaining }; Rest verfällt
DamagePreventAll = Verhindere den gesamten angegebenen Schaden
DamagePreventCombat = Verhindere den gesamten angegebenen Kampfschaden
DamageProtection = Schutz verhindert den angegebenen Schaden
DamageRedirect = Leite den Schaden auf { $recipient } um
DamageRedirectNext = Leite den Schaden auf { $recipient } um; übrig: { $remaining }
DamageCounter = Entferne eine { $counter }-Marke und versuche, 1 Schaden zu verhindern; Marken übrig: { $remaining }
DamageSourceShield = Nutze den Schild gegen { $source }; { $amount } Schaden bleibt unverhindert
DamageShieldLife = ; { $player } erhält Lebenspunkte in Höhe des verhinderten Schadens
PreventionShare = { $part } – verhindere { $count } von höchstens { $max }
RedirectionShare = { $part } – leite { $count } von höchstens { $max } um
DamageRule = Regeleffekt
DamageUnpreventable = ; Schaden kann nicht verhindert werden
AllocateDamageCounters =
    Verteile { $count } { $count ->
        [one] Markenentfernung
       *[other] Markenentfernungen
    } – { $remaining } übrig. Wähle eine Quelle und gib ihren Anteil ein.
DamageCounterShare =
    { $part } – { $count } { $count ->
        [one] Markenentfernung
       *[other] Markenentfernungen
    } anwenden (höchstens { $max })
ChooseDamageEffect = Wähle, welcher Effekt den Schaden als Nächstes verändert
AllocatePrevention = Verteile { $count } Schadensverhinderung – { $remaining } übrig. Wähle eine Quelle und gib ihren Anteil ein.
AllocateRedirection = { $count } Schaden umleiten – { $remaining } übrig. Wähle eine Quelle und gib ihren Anteil ein.
OptionalPayment = Freiwillige Zahlung
SacrificeForPlayer = { $player } opfert die gewählten Permanents. { $selection }
JustWaiting = Warte
MulliganFree = Diese Hand behalten? (der nächste Mulligan ist frei)
MulliganTaken = Diese Hand behalten? ({ $count } genommen)
MulliganKeepBottom =
    { $count ->
        [0] Diese Hand behalten? Mulligans: { $taken } · Behalten: keine Karte nach unten
        [one] Diese Hand behalten? Mulligans: { $taken } · Behalten: { $count } Karte nach unten
       *[other] Diese Hand behalten? Mulligans: { $taken } · Behalten: { $count } Karten nach unten
    }
MulliganNextFree = · nächster Mulligan frei
MulliganNextCosts = · nächster Mulligan +1 Karte
PutOnBottom =
    { $count ->
        [one] Lege { $count } Karte nach unten
       *[other] Lege { $count } Karten nach unten
    }
DeclareAttackers = Angreifer deklarieren
AttackAim = Angriffsziel: { $defender } · { $count } zugewiesen
AttackRemaining = Mit allen übrigen angreifen → { $defender }
AttackWithdrawAll = Alle Angreifer zurückziehen
AttackListHide = Liste ausblenden ▾
AttackListShow = Liste zeigen ({ $count }) ▸
AttackSend = Angreifen: { $card } → { $defender }
AttackWithdraw = Zurückziehen: { $card } → { $defender }
AttackDraftHint = Angriffsziel wählen, dann Kreaturen. Zum Umverteilen hier zurückziehen. Zum Schluss bestätigen.
AttackPage = Seite { $page } von { $total }
DeclareBlockers = Blocker deklarieren
BlockDraftHint = Angreifer wählen, dann die Kreaturen, die ihn blocken. Erneut wählen nimmt einen Blocker zurück. Zum Schluss bestätigen.
BlockAim = Angreifer: { $attacker } · { $count } Blocker
BlockSend = Blocken: { $blocker } → { $attacker }
BlockWithdraw = Zurücknehmen: { $blocker } → { $attacker }
DiscardCards =
    { $count ->
        [one] Wirf { $count } Karte ab
       *[other] Wirf { $count } Karten ab
    }
LegendRule = Legendenregel: behalte eine
NounCards =
    { $count ->
        [one] Karte
       *[other] Karten
    }
NounTargets =
    { $count ->
        [one] Ziel
       *[other] Ziele
    }
NounCardsFromLibrary =
    { $count ->
        [one] Karte aus deiner Bibliothek
       *[other] Karten aus deiner Bibliothek
    }
NounCardsFromLibraryOrGraveyard =
    { $count ->
        [one] Karte aus deiner Bibliothek oder deinem Friedhof
       *[other] Karten aus deiner Bibliothek oder deinem Friedhof
    }
NounCardsFromLibraryTappedAndHand =
    { $count ->
        [one] Karte aus deiner Bibliothek (kommt getappt ins Spiel)
       *[other] Karten aus deiner Bibliothek (1. getappt ins Spiel, 2. auf deine Hand)
    }
NounCardsToTop =
    { $count ->
        [one] Karte, die oben auf deine Bibliothek kommt
       *[other] Karten, die oben auf deine Bibliothek kommen
    }
NounCardsToHand =
    { $count ->
        [one] Karte, die auf deine Hand kommt
       *[other] Karten, die auf deine Hand kommen
    }
NounCardsToBottom =
    { $count ->
        [one] Karte, die unter deine Bibliothek kommt
       *[other] Karten, die unter deine Bibliothek kommen
    }
NounCardsFromLibraryOf =
    { $count ->
        [one] Karte aus der Bibliothek von { $player }
       *[other] Karten aus der Bibliothek von { $player }
    }
NounCardsFromLibraryOrGraveyardOf =
    { $count ->
        [one] Karte aus der Bibliothek oder dem Friedhof von { $player }
       *[other] Karten aus der Bibliothek oder dem Friedhof von { $player }
    }
NounCardsToTopOf =
    { $count ->
        [one] Karte, die oben auf die Bibliothek von { $player } kommt
       *[other] Karten, die oben auf die Bibliothek von { $player } kommen
    }
NounCardsToBottomOf =
    { $count ->
        [one] Karte, die unter die Bibliothek von { $player } kommt
       *[other] Karten, die unter die Bibliothek von { $player } kommen
    }
NounCardsToPlay =
    { $count ->
        [one] Karte, die du in diesem Zug spielen darfst
       *[other] Karten, die du in diesem Zug spielen darfst
    }
NounCardsToBattlefield =
    { $count ->
        [one] Karte, die ins Spiel kommt
       *[other] Karten, die ins Spiel kommen
    }
NounCardsToGraveyard =
    { $count ->
        [one] Karte, die auf den Friedhof ihres Besitzers kommt
       *[other] Karten, die auf den Friedhof ihres Besitzers kommen
    }
InspectLibrary = Sieh dir die Bibliothekskarten an und bestätige ohne Auswahl.
BeholdInstructions = Wähle ein passendes Permanent unter deiner Kontrolle oder zeige eine passende Handkarte offen vor.
BeholdOptionalInstructions = Wähle ein passendes Permanent unter deiner Kontrolle oder zeige eine passende Handkarte offen vor. Bestätige ohne Auswahl, um abzulehnen.
BeholdOrPayInstructions = Wähle ein passendes Permanent unter deiner Kontrolle oder zeige eine passende Handkarte offen vor. Bestätige ohne Auswahl, um stattdessen zusätzlich { $mana } zu bezahlen.
InspectHand = Sieh dir die Hand an und bestätige, wenn du fertig bist
NounCardsForFirstPile =
    { $count ->
        [one] Karte für den ersten Haufen (der Rest ist der zweite)
       *[other] Karten für den ersten Haufen (der Rest ist der zweite)
    }
NounCardsFromGraveyard =
    { $count ->
        [one] Karte aus deinem Friedhof, oder keine, um deine Bibliothek zu durchsuchen
       *[other] Karten aus deinem Friedhof, oder keine, um deine Bibliothek zu durchsuchen
    }
NounCardsOutside =
    { $count ->
        [one] Karte von außerhalb der Partie
       *[other] Karten von außerhalb der Partie
    }
NounPermanentsToSacrifice =
    { $count ->
        [one] Permanent, das geopfert wird
       *[other] Permanents, die geopfert werden
    }
NounLandsToRemoveCounters =
    { $count ->
        [one] Land, von dem die Marken entfernt werden
       *[other] Länder, von denen die Marken entfernt werden
    }
NounLandsToKeep =
    { $count ->
        [one] Land, das du behältst
       *[other] Länder, die du behältst
    }
NounCreaturesToKeep =
    { $count ->
        [one] Kreatur, die du behältst
       *[other] Kreaturen, die du behältst
    }
NounPermanentsToKeep =
    { $count ->
        [one] Permanent, das du behältst
       *[other] Permanents, die du behältst
    }
NounCardsToKeep =
    { $count ->
        [one] Handkarte, die du behältst
       *[other] Handkarten, die du behältst
    }
NounCardsToDiscard =
    { $count ->
        [one] Karte, die abgeworfen wird
       *[other] Karten, die abgeworfen werden
    }
NounPermanentsToTap =
    { $count ->
        [one] ungetapptes Permanent, das getappt wird
       *[other] ungetappte Permanents, die getappt werden
    }
NounPermanentsToReturn =
    { $count ->
        [one] Permanent, das auf die Hand seines Besitzers zurückgebracht wird
       *[other] Permanents, die auf die Hand ihrer Besitzer zurückgebracht werden
    }
NounCardsToExile =
    { $count ->
        [one] Karte aus deinem Friedhof, die ins Exil geschickt wird
       *[other] Karten aus deinem Friedhof, die ins Exil geschickt werden
    }
NounPermanentsToRemoveCounter =
    { $count ->
        [one] Permanent, von dem eine Marke entfernt wird
       *[other] Permanents, von denen Marken entfernt werden
    }
NounPermanentsToLeaveTapped =
    { $count ->
        [one] Permanent, das getappt bleibt
       *[other] Permanents, die getappt bleiben
    }
NounNewHostsFor =
    { $count ->
        [one] Objekt, das { $aura } verzaubert
       *[other] Objekte, die { $aura } verzaubert
    }
NounTheAura = die Aura
NounPermanentsToCopy =
    { $count ->
        [one] Permanent, das kopiert wird
       *[other] Permanents, die kopiert werden
    }
NounPermanentsToUntap =
    { $count ->
        [one] Permanent, das enttappt wird
       *[other] Permanents, die enttappt werden
    }
NounDiscardsToReveal =
    { $count ->
        [one] abgeworfene Karte, die du mit Nephalia Academy offen vorzeigst (andere bleiben verdeckt)
       *[other] abgeworfene Karten, die du mit Nephalia Academy offen vorzeigst (andere bleiben verdeckt)
    }
NounCardsToReveal =
    { $count ->
        [one] Karte, die offen vorgezeigt wird
       *[other] Karten, die offen vorgezeigt werden
    }
NounCardsToAmplify =
    { $count ->
        [one] Karte zum Vorzeigen für Verstärken
       *[other] Karten zum Vorzeigen für Verstärken
    }
NounCreaturesToDevour =
    { $count ->
        [one] Kreatur zum Verschlingen
       *[other] Kreaturen zum Verschlingen
    }
NounCardsToManifest =
    { $count ->
        [one] Karte zum Manifestieren
       *[other] Karten zum Manifestieren
    }
NounCreaturesForRingBearer =
    { $count ->
        [one] Kreatur als Ringträger
       *[other] Kreaturen als Ringträger
    }
NounCardsToSplice =
    { $count ->
        [one] Karte zum Spleißen
       *[other] Karten zum Spleißen
    }
NounCreatureForCipher =
    { $count ->
        [one] Kreatur für die Chiffre
       *[other] Kreaturen für die Chiffre
    }
NounPermanentToChampion =
    { $count ->
        [one] Permanent zum Verfechten
       *[other] Permanents zum Verfechten
    }
NounAttackersToBand =
    { $count ->
        [one] Angreifer, der sich dem Bündnis anschließt
       *[other] Angreifer, die sich dem Bündnis anschließen
    }
NounCreaturesForPile =
    { $count ->
        [one] Kreatur für diesen Haufen
       *[other] Kreaturen für diesen Haufen
    }
NounCreaturesForPileOf =
    { $count ->
        [one] Kreatur für Haufen { $pile } von { $total } (jeder Haufen blockt einen zufälligen Angreifer)
       *[other] Kreaturen für Haufen { $pile } von { $total } (jeder Haufen blockt einen zufälligen Angreifer)
    }
NounCreaturesForLeft =
    { $count ->
        [one] Kreatur für den „linken“ Haufen (der Rest geht nach rechts)
       *[other] Kreaturen für den „linken“ Haufen (der Rest geht nach rechts)
    }
ChooseRiverLabel = Wähle „links“ (zuerst) oder „rechts“: nur dieser Haufen und Flieger dürfen ihn blocken
ChooseRiverLabelFor = { $attacker }: wähle „links“ oder „rechts“; nur dieser Haufen und Flieger dürfen ihn blocken
RiverLeftRow = Links: { $cards }
RiverRightRow = Rechts: { $cards }
NounAttackersToBlock =
    { $count ->
        [one] Angreifer, der geblockt wird
       *[other] Angreifer, die geblockt werden
    }
NounAttackersForBlocker =
    { $count ->
        [one] Angreifer, den { $blocker } blockt
       *[other] Angreifer, die { $blocker } blockt
    }
NounAttackersToBandWith =
    { $count ->
        [one] Angreifer, der mit { $leader } ein Bündnis bildet
       *[other] Angreifer, die mit { $leader } ein Bündnis bilden
    }
TapToHelpPay = Tappe Permanents, um mitzubezahlen – jedes bezahlt ein Mana
DelveToHelpPay = Schicke Karten aus deinem Friedhof ins Exil, um mitzubezahlen – jede bezahlt ein Mana
CrewWithPower = Bemannen { $power }: Tappe beliebig viele deiner anderen ungetappten Kreaturen mit einer Gesamtstärke von { $power } oder mehr
SaddleWithPower = Aufsatteln { $power }: Tappe beliebig viele deiner anderen ungetappten Kreaturen mit einer Gesamtstärke von { $power } oder mehr
CollectEvidenceWithManaValue = Beweise sichern { $mv }: Schicke beliebig viele Karten mit einem Gesamtmanabetrag von { $mv } oder mehr aus deinem Friedhof ins Exil
ChooseUpTo = Wähle bis zu { $count } { $noun }
ChooseNewTarget = Wähle ein neues Ziel
ChooseNewTargetOrKeep = Neues Ziel wählen oder ohne Auswahl dieses Ziel behalten
RetargetContext = Ziel { $position } von { $total }: { $target }. { $question }
TargetBeforeZoneChange = vor dem Zonenwechsel
TargetReturnedHint = Soll die zurückgekehrte Karte das Ziel sein, wähle sie unten erneut.
RetargetOriginal = Bisheriges Ziel { $position } von { $total }: { $target }
PreviousTarget = bisheriges Ziel
KeepCurrentTarget = Bisheriges Ziel behalten
ChangeTarget = Ziel ändern
RetargetKeepOrChange = Ziel { $position } von { $total }: behalten oder ein neues wählen
RetargetMustChange = Ziel { $position } von { $total }: wähle ein neues
KeepRemainingTargets = Alle übrigen behalten ({ $count })
KeepTargetsForAllCopies = Für alle Kopien behalten
ChooseExactlyOrNoTaps =
    { $count ->
        [one] Wähle genau { $count } Permanent zum Tappen oder keines
       *[other] Wähle genau { $count } Permanents zum Tappen oder keine
    }
ChooseExactly = Wähle { $count } { $noun }
ChooseBetween = Wähle { $min }–{ $max } { $noun }
ChooseCreatureType = Wähle einen Kreaturentyp
ChooseBasicLandType = Wähle einen Standardlandtyp
ChooseLandType = Wähle einen Landtyp
ChooseCardType = Wähle einen Kartentyp
ChooseCardName = Wähle einen Kartennamen
NameChooserHint = Tippe einen Namen, dann klicke ihn an oder drücke Enter.
NameChosenHint = „{ $name }“ ist gewählt: Enter oder ein Klick darauf nennt ihn.
ChooseColour = Wähle eine Farbe
ChooseColours = Wähle eine oder mehrere Farben
ChooseCounters = Wie viele { $counter }? ({ $min }–{ $max })
ChooseCountersNamed = Wie viele { $counter } auf { $target }? ({ $min }–{ $max })
ChooseReadAheadChapter = Vorauslesen: Startkapitel wählen ({ $min }–{ $max })
ChooseReadAheadChapterNamed = Vorauslesen für { $target }: Startkapitel wählen ({ $min }–{ $max })
ChooseNumberIn = Wähle eine Zahl ({ $min }–{ $max })
ChooseNumberFrom = Wähle eine Zahl ({ $min } oder mehr)
DamageShare = Schaden an Ziel { $position } von { $total }, noch { $remaining } zu verteilen ({ $min }–{ $max })
CounterShare = { $counter } auf Ziel { $position } von { $total }, noch { $remaining } zu verteilen ({ $min }–{ $max })
CounterShareNamed = { $counter } auf { $target } ({ $position } von { $total }), noch { $remaining } zu verteilen ({ $min }–{ $max })
CombatDamageShare = Kampfschaden an Kreatur { $position } von { $total }, noch { $remaining } zu verteilen ({ $min }–{ $max })
CombatDamageShareNamed = Kampfschaden von { $source } an { $recipient } ({ $position } von { $total }), noch { $remaining } zu verteilen ({ $min }–{ $max })
CombatDamageTrample = – { $lethal } ist hier tödlich. Sobald jeder Blocker tödlichen Schaden hat, geht der Rest als Trampelschaden an das Angriffsziel.
ReplicateHowOften = Reproduktion { $cost }: wie oft zahlen? ({ $min }–{ $max })
MultikickerHowOften = Mehrfachbonus { $cost }: wie oft zahlen? ({ $min }–{ $max })
SquadHowOften = Trupp { $price }: wie oft zahlen? ({ $min }–{ $max })
BuybackAsk = Rückkauf: { $price }? Der Zauberspruch kehrt beim Verrechnen auf deine Hand zurück.
KickerOptionAsk = Bonuskosten { $price } zahlen?
BargainAsk = Feilschen: ein Artefakt, eine Verzauberung oder einen Spielstein opfern?
OffspringAsk = Nachwuchs: { $price }? Erzeuge beim Ins-Spiel-Kommen eine 1/1-Spielsteinkopie.
CasualtyAsk = Blutzoll { $power }: eine Kreatur mit Stärke { $power } oder mehr opfern, um diesen Zauberspruch zu kopieren?
ConspireAsk = Verschwörung: zwei passende ungetappte Kreaturen tappen, um diesen Zauberspruch zu kopieren?
TributeAsk = Tribut { $count }: beim Ins-Spiel-Kommen { $count } { $counter } darauf legen?
GiftAskCard = Schenke eine Karte: einem Gegner eine Karte versprechen?
GiftAskFood = Schenke eine Speise: einem Gegner einen Speise-Spielstein versprechen?
GiftAskTappedFish = Schenke einen getappten Fisch: einem Gegner einen getappten blauen 1/1-Fisch-Spielstein versprechen?
GiftAskTreasure = Schenke einen Schatz: einem Gegner einen Schatz-Spielstein versprechen?
GiftAskOctopus = Schenke eine Krake: einem Gegner einen blauen 8/8-Krake-Spielstein versprechen?
GiftAskExtraTurn = Schenke einen zusätzlichen Zug: einem Gegner einen zusätzlichen Zug versprechen?
AssignDamageAsThoughUnblocked = Kampfschaden wie ungeblockt zuweisen? Ist das Angriffsziel aus dem Kampf, wird kein Schaden zugewiesen.
EndureAsk =
    { $count ->
        [one] Standhalten 1: eine +1/+1-Marke darauf legen, statt einen weißen 1/1-Geist-Spielstein zu erzeugen?
       *[other] Standhalten { $count }: { $count } +1/+1-Marken darauf legen, statt einen weißen { $count }/{ $count }-Geist-Spielstein zu erzeugen?
    }
BuybackPriceLife = { $amount } Lebenspunkte zahlen
BuybackPriceSacrifice =
    { $count ->
        [one] ein Permanent opfern
       *[other] { $count } Permanents opfern
    }
BuybackPriceDiscard =
    { $count ->
        [one] eine Karte abwerfen
       *[other] { $count } Karten abwerfen
    }
BuybackPriceDiscardRandom =
    { $count ->
        [one] eine zufällige Karte abwerfen
       *[other] { $count } zufällige Karten abwerfen
    }
StackBoughtBack = Rückkauf bezahlt: kehrt beim Verrechnen auf die Hand zurück
StackKicked =
    { $count ->
        [one] Mit Bonus
       *[other] { $count }-mal mit Bonus
    }
ChoosePlayer = Wähle einen Spieler
ChooseHowToCast = Wähle, wie gewirkt wird
ChooseMode = Wähle einen Modus
ChooseCardAction = Wähle eine Aktion für diese Karte
CastNormally = Wirken
SuspendCard = Aussetzen
ChoosePileForHand = Wähle einen Haufen für deine Hand; der andere kommt auf deinen Friedhof
PileRow = Haufen { $pile }: { $cards }
EmptyPile = keine Karten
CastModeNumber = Modus { $number }
CastBackFace = Rückseite
CastLandFace = Als Land spielen
CastMiracle = Mirakulum
CastMadness = Wahnsinn
CastFlashback = Rückblende
CastForetell = Vorhersage
CastPlot = Aushecken
CastImpending = Drohendes Unheil
CastAwaken = Erwachen
CastBeamMeUp = Beam mich hoch
CastMayhem = Chaos
DifferentManaValues = Wähle Ziele mit unterschiedlichen Manabeträgen
CastDash = Sturmangriff
CastBlitz = Blitzangriff
CastWarp = Warp
CastSneak = Anschleichen
CastEmerge = Auftauchen
CastFused = Fusion
CastMutate = Mutation
CastBestow = Göttergabe
CastJumpStart = Starthilfe
CastRetrace = Nachverfolgen
RiotAsk = Aufruhr: mit einer +1/+1-Marke ins Spiel kommen? (Nein verleiht stattdessen Eile)
RiotAskNamed = Aufruhr ({ $permanent }): mit einer +1/+1-Marke ins Spiel kommen? (Nein verleiht stattdessen Eile)
UnleashAsk = Entfesseln: mit einer +1/+1-Marke ins Spiel kommen? (Kann mit einer +1/+1-Marke nicht blocken)
UnleashAskNamed = Entfesseln ({ $permanent }): mit einer +1/+1-Marke ins Spiel kommen? (Kann mit einer +1/+1-Marke nicht blocken)
HudSuspected = Verdächtigt
HudDoesNotUntap = Enttappt nicht
ChooseFirstCostBranchAsk = Die erste Kostenoption zahlen? („Nein“ zahlt stattdessen die zweite Option.)
OpeningHandBattlefieldAsk = Starthand: das Spiel mit dieser Karte auf dem Schlachtfeld beginnen?
OpeningHandRevealAsk = Starthand: diese Karte aus deiner Starthand offen vorzeigen?
CastEscape = Befreiung
# Cast the visible library top, paying its mana value in life instead of mana.
# Arguments: life
CastLibraryTopLife = Oberste Bibliothekskarte: Zahle { $life } Leben anstelle der Manakosten
CastPermission = Diese Erlaubnis zum Wirken nutzen
CastPermissionUnlimited = Eine unbeschränkte Erlaubnis zum Wirken nutzen
HintClickHand = Klicke eine Karte auf deiner Hand an
HintClickBoard = Klicke an, was du wählst
HintTypeToFilter = Tippe, um die Liste einzugrenzen
NoAbilities = Keine Fähigkeiten
LevelShort = St. { $level }
LevelLong = Stufe { $level }
ClassLevel = Klassenstufe { $level }
LogClassLevel = { $object } hat Klassenstufe { $level } erreicht
AdditionalVoteAsk = Ein weiteres Mal abstimmen?
SearchLibraryAsk = Deine Bibliothek durchsuchen und danach mischen? Wähle Nein, um nur deinen Friedhof zu durchsuchen.
FilterPlaceholder = zum Suchen tippen…
PutInOrder = Bringe diese in eine Reihenfolge
OrderGraveyard = Friedhof ordnen: erste Karte oben
OrderOnTop = Lege diese oben zurück: die erste ist die neue oberste Karte
OrderOnBottom = Lege diese unter die Bibliothek: die letzte ist die unterste Karte
OrderOnTopOf = Lege diese oben auf die Bibliothek von { $player } zurück: die erste ist die neue oberste Karte
OrderOnBottomOf = Lege diese unter die Bibliothek von { $player }: die letzte ist die unterste Karte
TriggerOrderPrompt = Bringe deine ausgelösten Fähigkeiten in eine Reihenfolge: die erste wird zuerst verrechnet
ScryPrompt = Hellsicht: Karten oben lassen oder unter die Bibliothek legen
LookAtTopOf = Bibliothek von { $player }: Karten oben lassen oder darunter legen
SurveilPrompt = Karten oben lassen oder auf deinen Friedhof legen
DiscardToLibraryPrompt = Abwerfen: auf deinen Friedhof oder stattdessen oben auf deine Bibliothek
TheGameIsOver = Das Spiel ist vorbei
PayLifeOrTapped =
    { $amount ->
        [one] { $amount } Lebenspunkt zahlen? Sonst kommt es getappt ins Spiel
       *[other] { $amount } Lebenspunkte zahlen? Sonst kommt es getappt ins Spiel
    }
UseManaAnyType = North Star nutzen, um die Manakosten dieses Zauberspruchs mit Mana beliebigen Typs zu bezahlen? Zusätzliche Kosten gelten unverändert.
PayAdditionalCost = Die zusätzlichen Kosten zahlen?
PayLife =
    { $amount ->
        [one] { $amount } Lebenspunkt zahlen?
       *[other] { $amount } Lebenspunkte zahlen?
    }
PayLifeFor =
    { $amount ->
        [one] { $amount } Lebenspunkt für { $permanent } zahlen?
       *[other] { $amount } Lebenspunkte für { $permanent } zahlen?
    }
PayLifeForTheirs =
    { $amount ->
        [one] { $amount } Lebenspunkt für { $permanent } von { $player } zahlen?
       *[other] { $amount } Lebenspunkte für { $permanent } von { $player } zahlen?
    }
PayTax = {"{"}{ $mana }{"}"} zahlen?
PayMana = { $cost } zahlen?
PayManaAndLife =
    { $life ->
        [one] { $cost } und { $life } Lebenspunkt zahlen?
       *[other] { $cost } und { $life } Lebenspunkte zahlen?
    }
RemoveCountersInsteadOfUntapping = Statt zu enttappen { $count } { $counters } entfernen? „Nein“ wählt einen anderen Ersatzeffekt.
PayPact = Pakt: { $cost } zahlen. Jetzt Mana erzeugen? Wenn du ablehnst oder ohne genug Mana abschließt, verlierst du das Spiel.
CastForMiracle = Für die Mirakulum-Kosten wirken?
MiracleStackAbility = Mirakulum. Du kannst die vorgezeigte Karte für ihre Mirakulum-Kosten wirken.
RevealForMiracle = Die gezogene Karte für Mirakulum vorzeigen? Ob du sie wirkst, entscheidest du später.
RevealNamedForMiracle = { $card } für Mirakulum vorzeigen? Ob du die Karte wirkst, entscheidest du später.
CastForMadness = Für die Wahnsinn-Kosten wirken oder auf deinen Friedhof legen?
CastWithoutPaying = Wirken, ohne seine Manakosten zu bezahlen?
CastPaying = Jetzt wirken und seine Manakosten bezahlen? Du erzeugst zuerst das Mana.
DrawOfferedBy = { $player } bietet ein Unentschieden an. Annehmen?
CommanderToCommandZone = Deinen Commander in die Kommandozone legen?
CommanderInsteadOfHand = Dein Commander käme auf die Hand. Stattdessen in die Kommandozone?
CommanderInsteadOfLibrary = Dein Commander käme in die Bibliothek. Stattdessen in die Kommandozone?
UseRegenerationShield = Einen Regenerationsschild verbrauchen? „Nein“ nutzt die eigene Regeneration des Permanents und bewahrt den Schild.
UseShieldCounter = Eine Schildmarke statt Regeneration einsetzen?
UseDamageClearingReplacement = Zerstörung ersetzen und stattdessen allen markierten Schaden entfernen? „Nein“ nutzt einen anderen anwendbaren Ersatzeffekt.
ApplyAdditionalCountersNext =
    Als Nächstes { $count } { $count ->
        [one] zusätzliche Marke
       *[other] zusätzliche Marken
    } jeder Art hinzufügen? „Nein“ wendet zuerst einen anderen Ersatzeffekt an.
ApplyAdditionalCountersOfKindNext = Als Nächstes { $count } zusätzliche { $kind } hinzufügen? „Nein“ wendet zuerst einen anderen Ersatzeffekt an.
# Arguments: count
ContinueRemovingCounters =
    Noch { $count ->
        [one] eine Marke
       *[other] { $count } Marken
    } entfernen? „Nein“ beendet das Entfernen.
UseTheOptionalAbility = Diese Fähigkeit ist optional. Einsetzen?
TopOfLibraryOrBottom = Deine Karte kommt in deine Bibliothek. Oben drauf? („Nein“ legt sie nach unten.)
ClashPutOnBottom = Aufgedeckte Karte unter deine Bibliothek legen? („Nein“ lässt sie oben.)
TakeOneOfType = Nimm bis zu eine Karte vom Typ { $card_type } auf deine Hand
CastDiscovered = Du hast diese Karte entdeckt. Wirken, ohne ihre Manakosten zu bezahlen? („Nein“ nimmt sie auf deine Hand.)
SkipTurnToUntap = Diesen Zug überspringen, um dieses Permanent zu enttappen?
GuessNamedCardInHand = Rate: Hat { $player } eine Karte mit dem gewählten Namen auf der Hand?
RevealHandForGuessInHand = { $player } hat geraten, dass du die genannte Karte auf der Hand hast. Deine Hand vorzeigen? (Falls falsch geraten, ziehst du eine Karte.)
RevealHandForGuessNotInHand = { $player } hat geraten, dass du die genannte Karte nicht auf der Hand hast. Deine Hand vorzeigen? (Falls falsch geraten, ziehst du eine Karte.)
YesOrNo = Ja oder nein?
OfferADraw = Unentschieden anbieten
Concede = Aufgeben
Watch = Zuschauen
StopWatching = Zuschauen beenden
SpectatorCount = { $count } Zuschauer
TableWatchOn = Zuschauer erlaubt
TableWatchOff = Zuschauen nicht möglich
StoppedWatching = Du schaust nicht mehr zu
YouAreWatching = Du schaust zu
ConcedeConfirm = Aufgeben? Nochmal drücken
ConcedeYourself = Selbst aufgeben
ConcedeYourselfConfirm = Selbst aufgeben? Nochmal drücken
LeaveTable = Tisch verlassen
LeftTheTable = Du hast den Tisch verlassen
LeaveTableConfirm = Verlassen? Nochmal drücken
LeaveTableCost = Das Haus spielt für dich weiter.
LeaveTableCostOffline = Die Partie endet.
LeaveTableCostTower = Die Partie pausiert. Du kannst zurückkehren.
LeftTowerTable = Turm-Partie pausiert — du kannst jederzeit zum Tisch zurückkehren.
GameLogTitle = Spielprotokoll
GameLogEmpty = Noch ist nichts passiert
GameLogNewBelow = Neue Zeilen unten
GameLogLatest = Zurück zum Neuesten
GameLogTurnLines = { $count ->
        [one] { $count } Eintrag
       *[other] { $count } Einträge
    }
RevealedBy = { $player } zeigt offen vor
RevealedWaiting = Noch { $count } weitere
RevealedHint = Zeige auf eine Karte, um sie zu vergrößern
RevealNext = Nächste
RevealDone = Fertig
HoldingPriority = Du wirst nicht gefragt
HoldRelease = Wieder fragen
ArmedPlay = Diese Karte spielen
ArmedActivate = Fähigkeit aktivieren
ArmedSuspend = { $cost } zahlen und aussetzen
TraySuspended = Ausgesetzt { $count }
ArmedSuspendNow = Diese Karte aussetzen
ArmedForetell = { $cost } zahlen und Vorhersage nutzen
ArmedForetellNow = Vorhersage für diese Karte nutzen
ArmedCancel = Doch nicht
AimNext = Nächstes Ziel
Attack = Angreifen
Block = Blocken
DeclareNone = Keine
KeepHand = Behalten
TakeMulligan = Mulligan
TargetingFor = Ziele für { $source }
TargetingSecond = Zweites Ziel des Effekts
TargetingExactly =
    Ausgewählt: { $selected }/{ $min } • { $count } { $count ->
        [one] mögliches Ziel
       *[other] mögliche Ziele
    }
TargetingChoices =
    Wähle { $min }–{ $max } • { $count } { $count ->
        [one] gültiges Ziel
       *[other] gültige Ziele
    } • { $selected } ausgewählt
TargetingBatch = Für alle { $count } bestätigen
TargetingBatchHint = { $count } gleiche Auslöser warten. Einzeln bestätigen oder diese Auswahl für alle { $count } übernehmen.
TargetingSelected = Ausgewählt: { $targets }
TargetingAllSeats = Alle Spieler
TargetingShowFrom = Ziele zeigen von
TargetingTargets = Ziele
TargetAttacking = greift an
TargetBlocking = blockt
TargetTapped = getappt
TargetingPage = Ziele { $first }–{ $last } von { $total }. Auswahl auch direkt am Tisch möglich.
CastKicked = Mit Bonuskosten
CastOptionalCost = Mit Zusatzkosten
CastOptionalFlash = Mit Aufblitzen
CastDisguise = Verkleidung – 2/2, Abwehr {"{"}2{"}"}
CastMorph = Morph – 2/2 verdeckt
TurnFaceUp = Aufdecken
PlotCard = Aushecken
UnlockDoor = { $door } entsperren
CastPrototype = Prototyp
ConfirmOk = OK
PassPriority = Passen
SkipTheTurn = Zug überspringen
ResolveTheStack = Stapel abarbeiten
DesignationDay = Tag
DesignationNight = Nacht
SortByPlace = Der Reihe nach
SortByName = Nach Name
SortByCost = Nach Kosten
SortByType = Nach Typ
IsToken = Spielstein
YourMove = Du bist dran
YouMayRespond = Du kannst reagieren
StackRun = Stapel abarbeiten
StackRunTo = Bis zur Markierung abarbeiten
StackStopHint = Stopp vor der markierten Fähigkeit. Erneut klicken zum Aufheben.
StackSelectHint = Eintrag markieren, um davor anzuhalten.
StackAbilityPolicy = Für diese Kartenfähigkeit
StackAlwaysPass = Immer passen
StackAsk = Immer fragen
StackAlwaysYes = Immer Ja
StackAlwaysNo = Immer Nein
StackResetRules = Fähigkeitsautomatik zurücksetzen
StackNoPolicy = Dieser Eintrag hat keine wiederverwendbare Kartenfähigkeit.
StackPolicyHint = Ziele und Zahlungen entscheidest du weiterhin selbst.
StackRuleName = { $card } · Fähigkeit { $number }
FinishHolographic = Holografisch
FinishGlitter = Glitzer
FinishGalaxy = Galaxie
StackTitle = Stapel
StackSpell = Zauberspruch
StackAbilityBare = Fähigkeit
StackAbility = Fähigkeit · { $source }
StackMore = +{ $count } weitere
SeatNumbered = Platz { $seat }
YouNamed = Du ({ $player })
You = Du
AimedAt = Ziel: { $target } ({ $position } von { $total })
DeclaredCount = { $count } deklariert
IncomingAt = { $defender }: { $count } Angreifer, { $unblocked } Schaden ungeblockt
IncomingYou = Du
ASeat = ein Platz
APermanent = ein Permanent
AimingAtNothing = nichts
RailYou = DU
RailOpponent = GEGNER
LinkLost = Verbindung verloren – verbinde neu…
LinkStandIn = Verbinde noch immer neu – der Tisch wartet { $wait } auf dich, dann übernimmt das Haus deinen Platz, bis du zurück bist.
LinkPaused = Verbinde noch immer neu – das Spiel ist pausiert, bis du zurück bist.
LostWaiting = { $player } hat die Verbindung verloren – der Tisch wartet { $wait }
LostPaused = { $player } hat die Verbindung verloren – das Spiel ist pausiert, bis die Verbindung wieder steht
LostHousePlays = Die Haus-KI spielt für { $player }
LinkGaveUp = Der Tisch ist nicht erreichbar. Tritt aus der Lobby erneut bei.
LinkSignInEnded = Der Tisch nimmt diesen Platz von hier nicht mehr an: Deine Anmeldung ist abgelaufen, oder der Platz wurde auf einem anderen Gerät übernommen. Melde dich in der Lobby neu an, um zurückzukehren.
ClientOutdated = Dein Client ist veraltet: Aktualisiere ihn, um beizutreten.
TableOlder = Dieser Tisch läuft mit einer älteren Version als dein Client.
CardHasNoTarget = Für diese Karte gibt es kein gültiges Ziel mehr
CardWrongTime = Diese Karte lässt sich in diesem Zeitfenster nicht spielen
CardDecidedForYou = Deine Entscheidungen trifft gerade jemand anderes
OnlyDearerModeLeft = Der normale Modus hat kein legales Ziel; nur der teurere Modus (etwa Überlast) ist möglich, und dein Mana reicht dafür nicht
CardCostsUnavailable = Die Mittel zum Bezahlen dieser Karte fehlen
DeedWithdrawn = Die Engine bietet das nicht mehr an
CastModeWithdrawn = Die Engine bietet diese Art, sie zu wirken, nicht mehr an
PlanLandGone = Ein Land, mit dem der Plan gerechnet hat, lässt sich nicht mehr tappen
PlanColourGone = Diese Quelle kann die Farbe nicht erzeugen, die der Plan wollte
PlanSpellRefused = Das Mana steht bereit, aber der Zauberspruch lässt sich nicht wirken
PlanSuspendRefused = Das Mana steht bereit, aber die Karte lässt sich nicht aussetzen
PlanForetellRefused = Das Mana steht bereit, aber Vorhersage lässt sich nicht mehr nutzen
PlanCardGone = Der Ablauf hat die Karte verloren, für die er bezahlt hat
PlanQuestionChanged = Das Spiel hat etwas anderes gefragt
ManaPool = Manavorrat
PlateLife =
    { $amount ->
        [one] { $amount } Lebenspunkt
       *[other] { $amount } Lebenspunkte
    }
PlateHand = { $count } auf der Hand
PlateLibrary = { $count } in der Bibliothek
PlateGraveyard = { $count } im Friedhof
PlateExile = { $count } im Exil
PlatePoison = { $count } Gift
PlateRad = { $count } Strahlung
PayEnergy =
    { $count ->
        [one] { $count } Energiemarke zahlen?
       *[other] { $count } Energiemarken zahlen?
    }
ProliferatePlayer = { $player } eine weitere Marke jeder bereits vorhandenen Sorte geben?
NounProliferatePermanents =
    { $count ->
        [one] Permanent, das eine weitere Marke jeder Sorte erhält
       *[other] Permanents, die eine weitere Marke jeder Sorte erhalten
    }
PlateSpeed = Tempo { $speed }/4
PlateMaxSpeed = Maximaltempo (4/4)
PlateEnergy = { $count } Energie
PlateCommander = { $amount } Commander-Schaden
PlateMonarch = Monarch
PlateInitiative = Initiative
PlateLost = Ausgeschieden
PlateTurn = Am Zug
PlateWaiting = Der Tisch wartet
ActiveTurn = Am Zug
ChosenType = Gewählt: { $subtype }
ChosenName = Genannt: { $card }
ChosenNumber = Gewählt: { $number }
LockedDoors = Versperrt: { $doors }
TapForRestricted = Tappen für { $mana } (eingeschränkt)
TapForVariable = Tappen für X Mana ({ $mana })
SheetPressAgain = zum Bestätigen
SheetDigitPicks = Mit Ziffer wählen
SheetCloses = schließen
SheetMorePage = Weitere – Seite { $page } von { $total }
TapFor = Tappen für { $mana }
AnyColor = beliebige Farbe
OrLast = { $list } oder { $last }
GrantedAbility = Verliehene Fähigkeit
GrantedAbilities = Verliehene Fähigkeiten
NoRulesTextHere = Regeltext nicht verfügbar
TokenAbilitiesUnwritten =
    { $count ->
        [one] { $count } weitere Fähigkeit hier nicht ausgeschrieben
       *[other] { $count } weitere Fähigkeiten hier nicht ausgeschrieben
    }
ArrivalLogin = An der Schwelle
ArrivalTable = Ein Tisch. Eine neue Geschichte.
ArrivalHeld = Die Reise wartet
ArrivalPortal = Das Portal öffnet sich
ArrivalPlayers = Warte auf die Runde  ·  { $count } / { $total } bereit
ArrivalCountdown = Tisch bereit · Eintritt in { $seconds } s
ArrivalPreparing = Bereitet sich vor
ArrivalSeatReady = Bereit
ArrivalSeatAi = KI-Spieler
ArrivalTeam = Team { $number }
ArrivalPrivateDeck = Deckdetails privat
ArrivalDeckUndisclosed = Deckdetails nicht verfügbar
ArrivalDeckRating = Deckwertung geschätzt
ArrivalWaiting = Am Tisch
ArrivalStanding = { $rank } · { $elo } Elo
ArrivalWorld = Die Welt erwacht
ArrivalGateways = Gateways werden geprüft
ArrivalCards = Karten und Tisch werden vorbereitet
ArrivalGraphics = Der letzte Feinschliff
ArrivalReady = Alles bereit
ArrivalTableSteps = VORBEREITEN    ·    VERSAMMELN    ·    EINTRETEN
ArrivalLoginSteps = WELT    ·    VERBINDUNG    ·    ANKUNFT
ArrivalLeave = Zur Lobby  ·  Esc
ArrivalLeaveTable = Tisch verlassen  ·  Esc
ArrivalTimeout = Das Laden konnte nicht abgeschlossen werden. Prüfe die Verbindung und versuche es erneut.
ArrivalAssetsFailed = Benötigte Dateien für die Oberfläche konnten nicht geladen werden. Bitte starte den Client neu oder installiere ihn erneut.
ArrivalGraphicsFailed = Die Grafik konnte nicht vorbereitet werden. Bitte starte den Client neu.
VeilTakingSeat = Du nimmst Platz
VeilTalking = Im Gespräch mit dem Gateway
VeilWorking = Einen Moment
SeatSideNone = kein Team
SeatSide = Team { $team }
YouWon = Du hast gewonnen
YouLost = Du hast verloren
YourTeamWon = Team { $team } gewinnt – dein Team
TheirTeamWon = Team { $team } gewinnt
TheGameIsADraw = Das Spiel endet unentschieden
GameClosedVerdict = Das Spiel wurde beendet
GameClosedReason = Ein Admin hat es beendet: { $reason }
LocalGameInterruptedVerdict = Partie unterbrochen
LocalGameInterrupted = Die lokale Partie konnte nicht fortgesetzt werden. Es wurde kein Sieg oder Verlust gewertet. Du kannst in die Lobby zurückkehren.
EndedLastPlayer = Nur noch ein Spieler im Spiel
EndedLastTeam = Nur noch ein Team im Spiel
EndedByEffect = Ein Effekt hat entschieden
LostLifeYou = Deine Lebenspunkte fielen auf 0 oder weniger
LostLifeOther = Die Lebenspunkte von { $player } fielen auf 0 oder weniger
LostEmptyDrawYou = Du wolltest aus einer leeren Bibliothek ziehen
LostEmptyDrawOther = { $player } wollte aus einer leeren Bibliothek ziehen
LostPoisonYou = Du hattest zehn oder mehr Giftmarken
LostPoisonOther = { $player } hatte zehn oder mehr Giftmarken
LostCommanderDamageYou = Du hast 21 oder mehr Kampfschaden von einem Commander erhalten
LostCommanderDamageOther = { $player } hat 21 oder mehr Kampfschaden von einem Commander erhalten
LostConcededYou = Du hast aufgegeben
LostConcededOther = { $player } hat aufgegeben
LostEffectYou = Ein Effekt ließ dich verlieren
LostEffectOther = Ein Effekt ließ { $player } verlieren
HouseClockYou = Deine Zeit lief ab, und das Haus traf deine letzte Entscheidung
HouseClockOther = Die Zeit von { $player } lief ab, und das Haus traf die letzte Entscheidung
HouseStandInYou = Du warst nicht verbunden, und das Haus traf deine letzte Entscheidung
HouseStandInOther = { $player } war nicht verbunden, und das Haus traf die letzte Entscheidung
GatewayNoAnswer = das Gateway antwortete nicht: { $error }
GatewayAnswered = das Gateway antwortete mit { $status }
NoOfflineDuel = Offline-Duell konnte nicht gestartet werden
UnsavedChanges = ungespeicherte Änderungen – nochmal drücken zum Verlassen
NoRoomForCopy = kein Platz für noch eine Kopie davon
CouldNotReachTable = Tisch nicht erreichbar: { $error }
BrowseLooking = Gezeigt
BrowseHand = Hand
BrowseBattlefield = Spielfeld
BrowseGraveyard = Friedhof
BrowseExile = Exil
BrowseCommand = Kommandozone
BrowseAll = Alle
BrowseEmpty = nichts hier
BrowseFilter = Name, Typ…
BrowseTallyUpTo = { $count } von bis zu { $max } gewählt
BrowseTallyExact = { $count } von { $max } gewählt
BrowseConfirm = Bestätigen
BrowseKeysHint = { $tick } hakt eine Zeile an · { $send } bestätigt
FilterBuild = Filter einstellen
FilterAdd = Bedingung hinzufügen…
FilterDone = Fertig
FilterClear = Leeren
FilterAsTyped = wie getippt
FilterUnanswerable = Eine Bedingung kann hier nicht geprüft werden – die Liste bleibt leer, solange sie steht.
FilterAlsoChips = Zusätzlich grenzen Chips diese Liste ein: { $chips }

# Arguments: types
NameOnlyTypes = Diese Frage nimmt nur: { $types }

# Arguments: types
NameNoTypes = Diese Frage lässt aus: { $types }
FilterChipPlayable = nur spielbare
FilterChipCmc = Manabetrag { $mana_value }
FilterChipCmcUp = Manabetrag { $mana_value } oder mehr
FilterKindText = Text
FilterKindColor = Farbe
FilterKindNumber = Zahl
FilterKindFlag = Eigenschaft
FilterKindCost = Kosten
FilterKeyLoose = Überall
FilterKeyName = Name
FilterKeyExact = Genauer Name
FilterKeyOracle = Regeltext
FilterKeyType = Typ
FilterKeyColor = Farbe
FilterKeyIdentity = Farbidentität
FilterKeyMana = Manakosten
FilterKeyManaValue = Manabetrag
FilterKeyPower = Stärke
FilterKeyToughness = Widerstandskraft
FilterKeyLoyalty = Loyalität
FilterKindPrinting = Druck, Format und Liste
FilterKeyRarity = Seltenheit
FilterKeySet = Erweiterung
FilterKeyFormat = Legal in
FilterKeyBanned = Gebannt in
FilterKeyRestricted = Beschränkt in
FilterNoPoolFacts = Seltenheit, Erweiterung und Format brauchen den Kartenkatalog des Gateways, der hier nicht verfügbar ist. Die Liste bleibt leer, solange eine solche Bedingung steht.
RarityCommon = Häufig
RarityUncommon = Nicht so häufig
RarityRare = Selten
RaritySpecial = Spezial
RarityMythic = Sagenhaft selten
RarityBonus = Bonus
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
PlayFormatPioneer = Pioneer
PlayFormatPredh = PreDH
PlayFormatPremodern = Premodern
PlayFormatStandard = Standard
PlayFormatStandardBrawl = Standard Brawl
PlayFormatTimeless = Timeless
PlayFormatTlr = Tiny Leaders Reborn
PlayFormatVintage = Vintage
FilterAtLeast = mindestens
FilterExactly = genau
FilterAtMost = höchstens
FilterContains = enthält
FilterCount = Anzahl
FilterMulticolor = mehrfarbig
FilterEven = gerade
FilterOdd = ungerade
FlagPlayable = spielbar
FlagCommander = Commander
FlagBasic = Standardland
FlagDfc = doppelseitig
BrowseNone = Keine
BrowseOrderHint = Karte antippen, dann die, vor die sie soll, oder ein Stapelende
ArrangeLibraryTop = Oben auf die Bibliothek
ArrangeStack = Auf den Stapel
ArrangeLibraryBottom = Unter die Bibliothek
ArrangeGraveyard = Auf den Friedhof
ArrangeLibraryTopOf = Oben auf die Bibliothek von { $player }
ArrangeLibraryBottomOf = Unter die Bibliothek von { $player }
ArrangeUnplaced = Noch nicht gelegt
ArrangePutHere = Hierher legen
ArrangeEmptyPile = Leer
BrowseZoneOf = { $zone } · { $player }
BrowseTabCount = { $label } ({ $count })
LogACard = eine Karte
LogAFaceDownCard = eine verdeckte Karte
LogAPlaneswalker = einen Planeswalker
LogABattle = eine Schlacht
BattleProtectedBy = Beschützt von { $player }
BattleDefense = Verteidigung { $defense }
StackDividedDamage = { $amount } Schaden
LogAnd = { $list } und { $last }
LogYouInList = du
LogRepeated = { $line } (×{ $count })
LogTurnYou = Zug { $turn } · dein Zug
LogTurn = Zug { $turn } · { $player }
LogMulliganYou = { $you_subject } hast einen Mulligan genommen
LogMulligan = { $player } hat einen Mulligan genommen
LogKeptCardsYou =
    { $count ->
        [one] { $you_subject } hast { $count } Karte behalten
       *[other] { $you_subject } hast { $count } Karten behalten
    }
LogKeptCards =
    { $count ->
        [one] { $player } hat { $count } Karte behalten
       *[other] { $player } hat { $count } Karten behalten
    }
LogTimedPassedYou = { $you_subject } hattest keine Zeit mehr und hast gepasst
LogTimedPassed = { $player } hatte keine Zeit mehr und hat gepasst
LogTimedKeptYou = { $you_subject } hattest keine Zeit mehr und hast deine Hand behalten
LogTimedKept = { $player } hatte keine Zeit mehr und hat die Hand behalten
LogTimedNoAttackersYou = { $you_subject } hattest keine Zeit mehr und hast nicht angegriffen
LogTimedNoAttackers = { $player } hatte keine Zeit mehr und hat nicht angegriffen
LogTimedNoBlockersYou = { $you_subject } hattest keine Zeit mehr und hast nicht geblockt
LogTimedNoBlockers = { $player } hatte keine Zeit mehr und hat nicht geblockt
LogTimedDeclinedYou = { $you_subject } hattest keine Zeit mehr und hast abgelehnt
LogTimedDeclined = { $player } hatte keine Zeit mehr und hat abgelehnt
LogTimedChosenYou = { $you_subject } hattest keine Zeit mehr, und das Haus hat für { $you_object } gewählt
LogTimedChosen = { $player } hatte keine Zeit mehr, und das Haus hat gewählt
LogStandInYou = { $you_subject } bist weggegangen, und das Haus hat deinen Platz übernommen
LogStandIn = { $player } ist weggegangen, und das Haus hat den Platz übernommen
LogConnectionLostYou = { $you_subject } hast die Verbindung verloren – der Tisch wartete { $wait }, bevor das Haus übernommen hätte
LogConnectionLost = { $player } hat die Verbindung verloren – der Tisch wartet { $wait } auf die Rückkehr
LogConnectionLostPausedYou = { $you_subject } hast die Verbindung verloren – das Spiel war pausiert, bis die Verbindung zurück war
LogConnectionLostPaused = { $player } hat die Verbindung verloren – das Spiel ist pausiert, bis die Verbindung zurück ist
LogReturnedYou = { $you_subject } bist zurückgekommen
LogReturned = { $player } ist zurückgekommen
LogLandPlayedYou = { $you_subject } hast { $land }{ $from } gespielt
LogLandPlayed = { $player } hat { $land }{ $from } gespielt
LogCastYou = { $you_subject } hast { $spell }{ $from } gewirkt
LogCast = { $player } hat { $spell }{ $from } gewirkt
LogAbilityYou = { $you_subject } hast eine Fähigkeit auf den Stapel gelegt: { $source }
LogAbility = { $player } hat eine Fähigkeit auf den Stapel gelegt: { $source }
LogActivatedYou = { $you_subject } hast { $source } aktiviert
LogActivated = { $player } hat { $source } aktiviert
LogTriggeredYou = { $source } hat für { $you_object } ausgelöst
LogTriggered = { $source } hat für { $player } ausgelöst
LogLifeNowPoints =
    { $count ->
        [one] jetzt { $life } Lebenspunkt (vorher { $before })
       *[other] jetzt { $life } Lebenspunkte (vorher { $before })
    }
LogCountered = { $spell } wurde neutralisiert
LogDidNotResolve = { $object } wurde nicht verrechnet
LogAbilityDidNotResolve = Eine Fähigkeit von { $object } wurde nicht verrechnet
LogDrewYou = { $you_subject } hast { $cards } gezogen
LogDrew = { $player } hat { $cards } gezogen
LogDrewCardsYou =
    { $count ->
        [one] { $you_subject } hast { $count } Karte gezogen
       *[other] { $you_subject } hast { $count } Karten gezogen
    }
LogDrewCards =
    { $count ->
        [one] { $player } hat { $count } Karte gezogen
       *[other] { $player } hat { $count } Karten gezogen
    }
LogDiscardedYou = { $you_subject } hast { $card } abgeworfen
LogDiscarded = { $player } hat { $card } abgeworfen
LogMovedShuffled = { $object } wurde { $from } { $to } gemischt
LogOntoLibraryTopYou = oben auf deine Bibliothek
LogOntoLibraryTop = oben auf die Bibliothek von { $player }
LogOntoLibraryBottomYou = unter deine Bibliothek
LogOntoLibraryBottom = unter die Bibliothek von { $player }
LogIntoLibraryAtYou = als { $position }. Karte von oben in deine Bibliothek
LogIntoLibraryAt = als { $position }. Karte von oben in die Bibliothek von { $player }
LogFromOwnHand = aus der eigenen Hand
LogFromOwnLibrary = aus der eigenen Bibliothek
LogFromOwnGraveyard = aus dem eigenen Friedhof
LogYouSubject = du
LogYouObject = dich
LogYouIndirect = dir
LogLostEmptyDrawYou = { $you_subject } wolltest aus einer leeren Bibliothek ziehen
LogLostPoisonYou = { $you_subject } hattest zehn oder mehr Giftmarken
LogLostCommanderDamageYou = { $you_subject } hast 21 oder mehr Kampfschaden von einem einzigen Commander erhalten
LogLostConcededYou = { $you_subject } hast aufgegeben
LogLostEffectYou = Ein Effekt ließ { $you_object } verlieren
LogMoved = { $object } ist { $from } { $to } gelangt
LogFromLibraryYou = aus deiner Bibliothek
LogFromLibrary = aus der Bibliothek von { $player }
LogFromHandYou = aus deiner Hand
LogFromHand = aus der Hand von { $player }
LogFromGraveyardYou = aus deinem Friedhof
LogFromGraveyard = aus dem Friedhof von { $player }
LogFromBattlefield = vom Spielfeld
LogFromExile = aus dem Exil
LogFromCommand = aus der Kommandozone
LogIntoLibraryYou = in deine Bibliothek
LogIntoLibrary = in die Bibliothek von { $player }
LogIntoHandYou = auf deine Hand
LogIntoHand = auf die Hand von { $player }
LogIntoGraveyardYou = auf deinen Friedhof
LogIntoGraveyard = auf den Friedhof von { $player }
LogIntoBattlefield = ins Spiel
LogIntoExile = ins Exil
LogIntoCommand = in die Kommandozone
LogCreatedYou = { $you_subject } hast { $token } erzeugt
LogCreated = { $player } hat { $token } erzeugt
LogCombatDamageYou = { $source } hat { $you_indirect } { $amount } Kampfschaden zugefügt
LogDamageYou = { $source } hat { $you_indirect } { $amount } Schaden zugefügt
LogCombatDamage = { $recipient } hat { $amount } Kampfschaden durch { $source } erlitten
LogDamage = { $recipient } hat { $amount } Schaden durch { $source } erlitten
LogDamageUnsourcedYou = { $you_subject } hast { $amount } Schaden erlitten
LogDamageUnsourced = { $recipient } hat { $amount } Schaden erlitten
LogLifePointsYou =
    { $count ->
        [one] { $you_subject } hattest danach { $life } Lebenspunkt (vorher { $before })
       *[other] { $you_subject } hattest danach { $life } Lebenspunkte (vorher { $before })
    }
LogLifePoints =
    { $count ->
        [one] { $player } hatte danach { $life } Lebenspunkt (vorher { $before })
       *[other] { $player } hatte danach { $life } Lebenspunkte (vorher { $before })
    }
LogPlayerCountersYou = { $you_subject } hattest danach { $count } { $counter } (vorher { $before })
LogPlayerCounters = { $player } hatte danach { $count } { $counter } (vorher { $before })
LogCountersGot = { $object } hat { $count } { $counter } bekommen
LogCounters = { $object } hatte danach { $count } { $counter } (vorher { $before })
LogCountersPlus =
    { $count ->
        [one] +{ $power }/+{ $toughness }-Marke
       *[other] +{ $power }/+{ $toughness }-Marken
    }
LogCountersMinus =
    { $count ->
        [one] -{ $power }/-{ $toughness }-Marke
       *[other] -{ $power }/-{ $toughness }-Marken
    }
LogCountersLoyalty =
    { $count ->
        [one] Loyalitätsmarke
       *[other] Loyalitätsmarken
    }
LogCountersBore =
    { $count ->
        [one] Bohrungsmarke
       *[other] Bohrungsmarken
    }
LogCountersShield =
    { $count ->
        [one] Schildmarke
       *[other] Schildmarken
    }
LogCountersDefense =
    { $count ->
        [one] Verteidigungsmarke
       *[other] Verteidigungsmarken
    }
LogCountersLore =
    { $count ->
        [one] Sagenmarke
       *[other] Sagenmarken
    }
LogCountersTime =
    { $count ->
        [one] Zeitmarke
       *[other] Zeitmarken
    }
LogCountersAge =
    { $count ->
        [one] Altersmarke
       *[other] Altersmarken
    }
LogCountersCharge =
    { $count ->
        [one] Ladungsmarke
       *[other] Ladungsmarken
    }
LogCountersPoison =
    { $count ->
        [one] Giftmarke
       *[other] Giftmarken
    }
LogCountersEnergy =
    { $count ->
        [one] Energiemarke
       *[other] Energiemarken
    }
LogCountersRad =
    { $count ->
        [one] Verstrahlungsmarke
       *[other] Verstrahlungsmarken
    }
LogCountersFlying =
    { $count ->
        [one] Fliegend-Marke
       *[other] Fliegend-Marken
    }
LogCountersShadow =
    { $count ->
        [one] Irrealität-Marke
       *[other] Irrealität-Marken
    }
LogCountersIndestructible =
    { $count ->
        [one] Unzerstörbar-Marke
       *[other] Unzerstörbar-Marken
    }
LogCountersFirstStrike =
    { $count ->
        [one] Erstschlag-Marke
       *[other] Erstschlag-Marken
    }
LogCountersDoubleStrike =
    { $count ->
        [one] Doppelschlag-Marke
       *[other] Doppelschlag-Marken
    }
LogCountersHaste =
    { $count ->
        [one] Eile-Marke
       *[other] Eile-Marken
    }
LogCountersHexproof =
    { $count ->
        [one] Fluchsicher-Marke
       *[other] Fluchsicher-Marken
    }
LogCountersMenace =
    { $count ->
        [one] Bedrohlich-Marke
       *[other] Bedrohlich-Marken
    }
LogCountersReach =
    { $count ->
        [one] Reichweite-Marke
       *[other] Reichweite-Marken
    }
LogCountersTrample =
    { $count ->
        [one] Trampelschaden-Marke
       *[other] Trampelschaden-Marken
    }
LogCountersVigilance =
    { $count ->
        [one] Wachsamkeit-Marke
       *[other] Wachsamkeit-Marken
    }
LogCountersHone =
    { $count ->
        [one] Feinschliffmarke
       *[other] Feinschliffmarken
    }
LogCountersLifelink =
    { $count ->
        [one] Lebensverknüpfung-Marke
       *[other] Lebensverknüpfung-Marken
    }
LogCountersDeathtouch =
    { $count ->
        [one] Todesberührung-Marke
       *[other] Todesberührung-Marken
    }
LogCountersLevel =
    { $count ->
        [one] Stufenmarke
       *[other] Stufenmarken
    }
LogCountersOther =
    { $count ->
        [one] Marke
       *[other] Marken
    }
LogAttackedYou = { $attacker } hat { $you_object } angegriffen
LogAttacked = { $attacker } hat { $defender } angegriffen
LogBlocked = { $blocker } hat { $attacker } geblockt
LogBanded = { $attacker } greift in einem Bündnis mit { $leader } an
LogControlYou = { $you_subject } hast die Kontrolle über { $object } übernommen
LogControl = { $player } hat die Kontrolle über { $object } übernommen
LogTurnedFaceUp = { $object } wurde aufgedeckt
LogTransformed = { $object } wurde transformiert
LogCardsKeptYou = { $you_subject } hast gewählt, { $cards } zu behalten
LogCardsKept = { $player } hat gewählt, { $cards } zu behalten
LogCardsChosenSacrificeYou = { $you_subject } hast { $cards } zum Opfern gewählt
LogCardsChosenSacrifice = { $player } hat { $cards } zum Opfern gewählt
LogCardsChosenDiscardYou = { $you_subject } hast { $cards } zum Abwerfen gewählt
LogCardsChosenDiscard = { $player } hat { $cards } zum Abwerfen gewählt
LogCardsChosenDestroyYou = { $you_subject } hast { $cards } zum Zerstören gewählt
LogCardsChosenDestroy = { $player } hat { $cards } zum Zerstören gewählt
LogCardsChosenReturnYou = { $you_subject } hast { $cards } zum Zurückbringen auf die Hand gewählt
LogCardsChosenReturn = { $player } hat { $cards } zum Zurückbringen auf die Hand gewählt
LogVotedYou = { $you_subject } hast für { $object } gestimmt
LogVoted = { $player } hat für { $object } gestimmt
LogRevealedYou = { $you_subject } hast { $cards } offen vorgezeigt
LogRevealed = { $player } hat { $cards } offen vorgezeigt
LogShuffledYou = { $you_subject } hast deine Bibliothek gemischt
LogShuffled = { $player } hat die eigene Bibliothek gemischt
LogRolledYou = { $you_subject } hast mit einem W{ $sides } eine { $result } gewürfelt
LogRolled = { $player } hat mit einem W{ $sides } eine { $result } gewürfelt
LogFlipWonYou = { $you_subject } hast eine Münze geworfen und den Wurf gewonnen
LogFlipLostYou = { $you_subject } hast eine Münze geworfen und den Wurf verloren
LogFlipWon = { $player } hat eine Münze geworfen und den Wurf gewonnen
LogFlipLost = { $player } hat eine Münze geworfen und den Wurf verloren
LogWonYou = { $you_subject } hast das Spiel gewonnen
LogWonOne = { $player } hat das Spiel gewonnen
LogWonMany = { $players } haben das Spiel gewonnen
LogDrawn = Das Spiel endete unentschieden
LogLoopBroken = Eine Endlosschleife wurde erkannt und beendet
LogLoop = Eine Endlosschleife wurde erkannt
LogDay = Es wurde Tag
LogNight = Es wurde Nacht
LogMonarchYou = { $you_subject } bist zum Monarchen geworden
LogMonarch = { $player } ist zum Monarchen geworden
LogInitiativeYou = { $you_subject } hast die Initiative ergriffen
LogInitiative = { $player } hat die Initiative ergriffen
LogAimedMode = Modus: { $modes }
LogAimedModes = Modi: { $modes }
LogAimedTarget = Ziel: { $targets }
LogAimedTargets = Ziele: { $targets }
LogAimedSpell = { $source }: { $details }
LogAimedAbility = Fähigkeit von { $source }: { $details }
LogQuoted = „{ $text }“
LogPhaseBeginning = Beginn
LogPhaseFirstMain = Hauptphase
LogPhaseCombat = Kampf
LogPhaseSecondMain = Zweite Hauptphase
LogPhaseEnding = Ende des Zuges
ReportButton = Problem melden
ReportKindBug = Fehler
ReportKindImprovement = Vorschlag
ReportKindFeedback = Feedback
ReportKindCrash = Absturz
ReportKindOther = Sonstiges
ReportTextHint = Was ist passiert, und was hast du erwartet?
ReportChars = { $count } / { $max } Zeichen
ReportTextTooLong = Der Text ist länger als { $count } Zeichen.
ReportIncludeHeading = Außerdem senden (auf diesem Gerät gemerkt):
ReportAlways = Immer gesendet: dein Text, die Version dieses Clients und die Kennung der Partie. Das Gateway fügt seine eigene Aufzeichnung der Partie hinzu, die niemanden namentlich nennt.
ReportAlwaysLocal = Immer gesendet: dein Text und die Version dieses Clients.
ReportCatSystem = System und Hardware
ReportCatSystemHint = Plattform, Prozessoranzahl, Grafikadapter, Fenstergröße, Sprache.
ReportCatGame = Der Tisch, wie du ihn siehst
ReportCatGameHint = Deine Sicht aufs Spielfeld, die offene Frage und was du ausgewählt hattest. Nichts, was vor dir verborgen ist.
ReportCatLog = Dein Spielprotokoll
ReportCatLogHint = Die Namen anderer Spieler werden durch Player A, Player B, … ersetzt.
ReportCatSettings = Einstellungen
ReportCatSettingsHint = Sprache, Anzeige, Tastenbelegung und Daueranweisungen. Keine Namen, Adressen oder Tokens.
ReportCatScreenshot = Bild des Baylee-Fensters
ReportCatScreenshotHint = Nur das Baylee-Fenster selbst, wie es beim Öffnen dieses Formulars aussah: nie dein Desktop, andere Programme oder andere Fenster. Es kann Namen anderer Spieler zeigen.
ReportCatNothing = (hier gibt es nichts zu senden)
ReportCatNoShotOnWeb = (die Browser-Version macht kein Bild)
ReportCatScreenshotHintWeb = Die Browser-Version des Clients kann kein Bild ihres Fensters machen, ein Bericht von hier enthält also nie eines. Ist das Kästchen angehakt, gilt es, wenn du aus dem Desktop-Client meldest.
ReportShotSize = { $width } × { $height }, { $kilobytes } KB
ReportCrashesBox = Absturzberichte automatisch senden
ReportPreviewShow = Was gesendet wird
ReportPreviewHide = Vorschau aus
ReportSend = Senden
ReportClose = Schließen
ReportSending = Wird gesendet…
ReportPreparing = Anhänge werden vorbereitet…
ReportSent = Danke. Bericht { $id } ist angekommen.
ReportsUnavailable = Dieses Gateway nimmt gerade keine Berichte an.
ReportSignInAgain = Deine Sitzung ist abgelaufen. Melde dich erneut an und sende den Bericht dann.
ReportTooLarge = Der Bericht ist zu groß. Lass das Fensterbild oder das Protokoll weg und versuch es erneut.
ReportTooMany = Zu viele Berichte in kurzer Zeit. Warte etwas und sende dann erneut.
ReportUnreachable = Das Gateway war nicht erreichbar. Dein Bericht ist noch da.
ReportNotPassedOn = Das Gateway konnte den Bericht nicht weitergeben. Dein Bericht ist noch da; versuch es später erneut.
ReportFailed = Der Bericht konnte nicht gesendet werden. Versuch es später erneut.
ReportNeedsSession = Melde dich bei einem Gateway an, um einen Bericht zu senden. Eine andere Adresse, an die er gehen könnte, kennt dieser Client nicht.
ReportGoesDirect = Du bist nicht angemeldet, darum geht dieser Bericht direkt an Baylee unter { $url }, ohne Konto.
ReportsDirectUnavailable = Dort werden gerade keine Berichte direkt von einem Client angenommen. Melde dich bei einem Gateway an, um ihn zu senden.
ReportDirectUnreachable = Die Adresse für Berichte war nicht erreichbar. Dein Bericht ist noch da.
ReportRecordBox = Die vollständige Aufzeichnung dieses Spiels anhängen
ReportRecordHint = Jede Aktion des Spiels, das dieses Gerät ausgerichtet hat, ab dem Mischen ({ $kilobytes } KB). Sie zeigt die Karten aller Plätze, auch die verdeckten: Hände, Bibliotheken, verdeckte Karten. Sie nennt niemanden. Wird bei jedem Bericht neu gefragt.
ReportRecordNever = Nie anbieten, die Aufzeichnung eines Spiels anzuhängen
ReportConfirmTitle = Diesen Bericht senden?
ReportConfirmTo = An: { $url }
ReportConfirmText = Dein Text ({ $count } Zeichen) und die Version dieses Builds
ReportConfirmPart = und: { $label }
ReportConfirmRecord = und die vollständige Aufzeichnung des Spiels, das dieses Gerät ausgerichtet hat ({ $kilobytes } KB): die Karten aller Plätze, auch die verdeckten
ReportConfirmDevice = und eine zufällige Kennung, die dieses Gerät für Berichte erzeugt hat, damit sich Berichte eines Geräts zuordnen lassen; nie dein Name, dein Account oder deine Adresse
ReportConfirmSend = Jetzt senden
ReportConfirmBack = Zurück
ReportRecordLeftOut = Die Aufzeichnung des Spiels war zu groß zum Anhängen und wurde weggelassen.
ReportLeaked = Nicht gesendet: Der Bericht enthält einen geheimen Wert ({ $secret }). Entferne ihn und versuch es erneut.
ReportTrimmed = Um die Größengrenze einzuhalten, wurden das Fensterbild oder ältere Protokollzeilen weggelassen.
CrashAskTitle = Baylee wurde beim letzten Mal unerwartet beendet.
CrashAskBody = Darf der Client Absturzberichte an das Gateway senden, auf dem du spielst? Ein Absturzbericht enthält den Fehler, die Stelle im Programm, an der er auftrat (den Backtrace), die Version dieses Clients und, wenn du sie im Berichtsformular erlaubst, Systemangaben. Nichts über deine Partien oder deinen Account. Du kannst das jederzeit im Berichtsformular ändern.
CrashAskSend = Absturzberichte senden
CrashAskNever = Nicht senden
SeatPanelTitle = Sprachmodell-Plätze
SeatPanelAbout = Welches Modell die Seat-Bridge (baylee-seat) am Tisch spielt und was sie ausgeben darf. Kein Schlüssel steht je in dieser Datei: Jedes Profil nennt die Umgebungsvariable, aus der sein Schlüssel gelesen wird, oder legt ihn im Schlüsselbund dieses Rechners ab.
SeatFileAt = Datei: { $path }
SeatDesktopOnly = Sprachmodell-Plätze werden am Desktop eingerichtet, wo die Seat-Bridge läuft.
SeatNoConfigDir = Dieses System nennt kein Konfigurationsverzeichnis, daher gibt es keine Einstellungsdatei für die Seat-Bridge.
SeatEmpty = Noch keine Einstellungsdatei: Die Seat-Bridge spielt mit ihren eingebauten Vorgaben, und nichts begrenzt ihre Ausgaben über Partien hinweg. Füge ein Profil hinzu, um eine anzulegen.
SeatNoProfiles = Keine Profile: Ohne --mind oder --profile spielt die Bridge die Haus-KI.
SeatFileRefused = Die Einstellungsdatei ist nicht verwendbar und bleibt, wie sie ist: { $error }. Korrigiere sie von Hand; dieser Bereich liest sie neu, sobald sie sich ändert.
SeatChangedOnDisk = Die Datei hat sich auf der Festplatte geändert, seit sie gelesen wurde. Speichern überschreibt sie; Änderungen verwerfen zeigt sie.
SeatCliRemoved = Entfernt, weil diese Profile eine Agent-CLI spielten, die Baylee nicht mehr startet: { $names }. Deine anderen Profile bleiben, und die Datei verliert diese beim Speichern. Einen Agenten bindest du per MCP an (MCP-Agenten koppeln, an einem Stuhl).
SeatAdd = Profil hinzufügen
SeatDuplicate = Duplizieren
SeatRemove = Entfernen
SeatDefault = Standard
SeatChipDefault = { $profile } · Standard
SeatDefaultAbout = Das Standardprofil spielt, wenn die Bridge weder --mind noch --profile bekommt.
SeatDefaultNone = Kein Standardprofil: Ohne --mind und --profile spielt die Bridge die Haus-KI.
SeatName = Name
SeatProvider = Protokoll
SeatProviderAnthropic = Anthropic
SeatProviderOpenAi = OpenAI-kompatibel
SeatModel = Modell
SeatPriced = { $model }: { $input } Eingabe, { $output } Ausgabe
SeatPricedAbout = Preise in US-Dollar je Million Tokens, wie dieser Build sie kennt.
SeatEffort = Denkaufwand
SeatAnswer = Antwortet mit
SeatSessionApi = Verwaltete Spielsitzungen
SeatSessionApiAbout = Nur aktivieren, wenn dieser Server die Sitzungserweiterung unterstützt. Behält das Spielgespräch und beendet es beim Verlassen des Platzes.
SeatFaultSessionApi = Verwaltete Sitzungen benötigen einen OpenAI-kompatiblen Server mit Sitzungsunterstützung.
SeatSessionOff = Aus
SeatSessionOn = Ein
SeatAnswerBuild = Standard
SeatAnswerTools = Werkzeuge
SeatAnswerJson = JSON
SeatAnswerJsonSchema = JSON-Schema
SeatMaxTokens = Max. Ausgabe-Tokens
SeatPriceIn = Preis Eingabe ($ je Million)
SeatPriceOut = Preis Ausgabe ($ je Million)
SeatBuildPrice = Preis dieses Builds: { $input } Eingabe, { $output } Ausgabe je Million Tokens. Ein hier angegebener Preis ersetzt ihn.
SeatNoBuildPrice = Dieser Build kennt keinen Preis für dieses Modell: Gib hier einen an oder begrenze seine Partien in Tokens.
SeatGameUsd = Pro Partie ($)
SeatGameTokens = Pro Partie (Tokens)
SeatThinkSecs = Bedenkzeit (Sekunden)
SeatKeyEnv = Schlüssel-Variable
SeatKeySet = { $variable } ist in der Umgebung dieses Programms gesetzt.
SeatKeyUnset = { $variable } ist in der Umgebung dieses Programms nicht gesetzt. Die Bridge liest sie aus ihrer eigenen.
SeatPresets = Adapter hinzufügen (Protokoll und Adresse, danach änderbar):
SeatKeyBox = Schlüssel
SeatKeyHint = Schlüssel hier einfügen
SeatKeyReplaceHint = neuen Schlüssel einfügen, um ihn zu ersetzen
SeatKeyKeep = Merken
SeatKeyForget = Vergessen
SeatKeyAsking = Schlüsselbund dieses Rechners wird abgefragt…
SeatKeyKept = Im Schlüsselbund dieses Rechners liegt ein Schlüssel, nur für { $host }. Er wird nie angezeigt; die Variable geht vor, wo sie gesetzt ist.
SeatKeyNoneKept = Kein Schlüssel für { $host } gespeichert. Ein hier eingefügter geht in den Schlüsselbund dieses Rechners, nie in die Datei.
SeatKeyStoreUnavailable = Kein Schlüsselbund verfügbar ({ $reason }): Setze die Schlüssel-Variable in der Umgebung.
SeatKeyNoEntry = Ein Schlüssel kann gespeichert werden, sobald Schlüssel-Variable und Adresse stimmen.
SeatBaseUrl = Basis-URL
SeatByDefault = standardmäßig { $value }
SeatBaseByDefault = { $variable }, sonst { $url }
SeatEffortEndpoint = wie der Endpunkt es vorgibt
SeatGameCalls = Pro Partie (Aufrufe)
SeatNoCallLimit = keine Grenze
SeatCaps = Obergrenzen über alle Partien
SeatCapsAbout = In Dollar zählen die Partien von Modellen mit Preis, in Tokens die von Modellen ohne. Ein leeres Feld heißt: keine Grenze.
SeatDayUsd = Pro Tag ($)
SeatMonthUsd = Pro Monat ($)
SeatDayTokens = Pro Tag (Tokens)
SeatMonthTokens = Pro Monat (Tokens)
SeatUnpricedDay = Die Obergrenzen zählen Dollar pro Tag, und dieses Modell hat keinen Preis: Die Bridge verweigert seine Partien, bis es einen Preis hat oder die Obergrenzen ein Tageslimit in Tokens haben.
SeatUnpricedMonth = Die Obergrenzen zählen Dollar pro Monat, und dieses Modell hat keinen Preis: Die Bridge verweigert seine Partien, bis es einen Preis hat oder die Obergrenzen ein Monatslimit in Tokens haben.
SeatSpent = Ausgegeben
SeatZoneLocal = Gezählt in Ortszeit, { $offset }.
SeatZoneUtc = Gezählt in UTC.
SeatSpentDay = Heute, { $period }: { $spent }
SeatSpentMonth = Diesen Monat, { $period }: { $spent }
SeatOf = { $spent } von { $cap }
SeatTokens =
    { $count ->
        [one] { $tokens } Token
       *[other] { $tokens } Tokens
    }
SeatGames = Partien: { $count }, davon offen: { $open }
SeatBookUnreadable = Das Ausgabenbuch kann nicht gelesen werden: { $error }
SeatSave = Speichern
SeatRevert = Änderungen verwerfen
SeatUnsaved = Ungespeicherte Änderungen.
SeatFixFirst = Korrigiere das Markierte, dann speichere.
SeatSavedNote = Gespeichert.
SeatNotSaved = Nicht gespeichert: { $error }
SeatFaultWhole = Eine ganze Zahl, in Ziffern.
SeatFaultDollars = Ein Betrag in US-Dollar, nicht unter null, etwa 2,5.
SeatFaultHalfPrice = Gib beide Preise an, Eingabe und Ausgabe, oder keinen.
SeatFaultNameTaken = Ein anderes Profil hat diesen Namen.
SeatFaultKeyNamed = Benannt wie ein Schlüssel. Ein Schlüssel gehört nie in die Einstellungsdatei: Setze ihn in der Umgebung und nenne seine Variable unter Schlüssel-Variable.
SeatFaultKeyShaped = Das sieht aus wie ein API-Schlüssel. Ein Schlüssel gehört nie in die Einstellungsdatei: Setze ihn in der Umgebung und nenne seine Variable unter Schlüssel-Variable.
SeatFaultNoDefault = Der Standard nennt kein Profil.
SeatFaultName = Ein Name hat bis zu 32 Buchstaben, Ziffern, - und _ und beginnt mit einem Buchstaben oder einer Ziffer.
SeatFaultModel = Eine Modell-ID hat bis zu 100 Buchstaben, Ziffern und - _ . : / @.
SeatFaultGameCalls = Höchstzahl der Aufrufe pro Partie: mindestens 1.
SeatFaultEffort = Ein Denkaufwand ist ein kleingeschriebenes Wort, etwa low, medium oder high.
SeatFaultJson = JSON-Antworten sind für OpenAI-kompatible Endpunkte und CLIs; Anthropics Modelle antworten mit Werkzeugen.
SeatFaultMaxTokens = Höchstzahl an Tokens für eine Antwort: mindestens 1.
SeatFaultThinkSecs = Höchstdauer einer Antwort: mindestens 1 Sekunde.
SeatFaultUnpriced = Dieser Build kennt keinen Preis für dieses Modell, daher lässt sich keine Dollar-Grenze einhalten: Gib ihm einen Preis oder begrenze stattdessen die Tokens pro Partie.
SeatFaultKeyEnv = Der Name einer Umgebungsvariable, etwa { $example }: Großbuchstaben, Ziffern und _. Nie der Schlüssel selbst.
SeatFaultAddress = Eine https://-Adresse; http:// nur auf diesem Rechner.
SeatFaultFile = Diese Einstellungen lassen sich nicht schreiben.
ShellPlay = Lobby
ShellDecks = Decks
ShellThisDevice = Dieses Gerät
ShellYourAccount = Dein Account
ShellRetry = Erneut versuchen
ShellUndo = Rückgängig
SettingsMenuRow = Einstellungen
SettingsMenuRowAway = Einstellungen (nur in der Lobby)
ShellDetails = Details
ShellUseForNextGame = Fürs nächste Spiel
ShellEdit = Bearbeiten
ShellAddAndUse = Hinzufügen & nutzen
ShellReturnToGame = Zurück zum Spiel
ShellReturnToTable = Zurück zum Tisch
ShellNeedsGateway = Braucht das Gateway
ShellSeatedAt = Du sitzt an { $table }
ShellCouldNotReach = { $gateway } ist nicht erreichbar
ShellNoOneWaiting = Niemand wartet
DiscoveryGateway = DEIN GATEWAY
DiscoveryOnline = Online
DiscoveryWaiting = Offene Tische
DiscoveryPlaying = Im Spiel
DiscoveryLive = Live-Updates verbunden
DiscoveryConnecting = Live-Updates werden verbunden…
DiscoveryRefresh = Tische aktualisieren
DiscoveryRefreshShort = Aktualisieren
DiscoveryDetails = Gateway-Details
DiscoveryChoose = Finde deinen nächsten Tisch
DiscoveryHelp = Tritt einem Tisch bei und wähle dort dein Deck. Der Gastgeber legt Format und Spieltempo fest.
DiscoveryLoading = Tische werden aktualisiert
DiscoveryResults =
    { $count ->
        [one] { $count } Tisch angezeigt
       *[other] { $count } Tische angezeigt
    }
DiscoveryProtected = Mit Passwort
DiscoveryOpen = Beitritt möglich
ShellUpdatedJustNow = gerade aktualisiert
ShellOpenSeats = Freie Plätze
ShellNoPassword = Ohne Passwort
ShellMyDecks = Meine Decks
ShellHouseDecks = Vorlagen
ShellDeckDeleted = Deck gelöscht
ShellCopyHandle = Mein Handle kopieren
ShellDeckRecord = Deckstatistik
ShellProfileGames = Partien
ShellProfileStreak = Beste Serie
ShellProfileNoGames = Noch keine Partien erfasst
ShellProfileActions = Klick auf deinen Handle für Kontoaktionen
ShellTextSize = Textgröße
ShellTextSizeHelp = Strg/Cmd + und − ändern sie überall außerhalb eines Spiels.
ShellMasterVolume = Gesamtlautstärke
ShellHoldStill = Tisch ruhig halten
ShellAdvanced = Erweitert
ShellGallery = Shell-Bausteine
ShellKeySearch = Suchen
ShellKeyOverlay = Tastenkürzel
ShellKeyQuickSwitch = Gehe zu…
ShellKeyRefresh = Aktualisieren
ShellKeyTextLarger = Größerer Text
ShellKeyTextSmaller = Kleinerer Text
ShellKeyTextReset = Normale Textgröße
ShellKeyStart = Spiel starten
ShellKeySave = Deck speichern
ShellKeyExport = Exportieren
ShellOverlaySearch = Kürzel suchen
ShellOverlayEditKeys = Tasten ändern…
ShellClose = Schließen
ShellOverlayNoMatch = Kein Kürzel passt
ShellSeatedStrip = Am Tisch „{ $table }“ · { $count } von { $total } besetzt · { $ready } bereit
ShellPlayingStrip = Du spielst an „{ $table }“
ShellReturn = Zurück
ShellLeave = Verlassen
ShellTablesOnline =
    { $count ->
        [one] { $count } Tisch · { $online } online
       *[other] { $count } Tische · { $online } online
    }
ShellTablesWaiting =
    { $count ->
        [one] { $count } Tisch offen
       *[other] { $count } Tische offen
    }
ShellReconnecting = Verbinde neu…
ShellRetryNow = Jetzt versuchen
ShellSessionEnded = Abgemeldet – deine Sitzung ist abgelaufen · Melde dich neu an
ShellSignOut = Abmelden
ShellSwitchGateway = Gateway wechseln
ShellReportProblem = Problem melden
ShellKeyFriends = Freunde
ShellKeyChat = Chat öffnen
ShellChat = Chat
ShellChatPrivacy = Chat & Privatsphäre
ShellBellEmpty = Nichts Neues
ShellBellJoined = { $player } hat sich an deinen Tisch gesetzt
ShellBellLeft = { $player } hat deinen Tisch verlassen
ShellBellFilled = Dein Tisch ist voll
ShellBellTitle = Benachrichtigungen
ShellBellWaiting = Wartet auf dich
ShellBellTable = An deinem Tisch
ShellBellEmptyHint = Hier erscheinen Einladungen, Freundschaftsanfragen und was an deinem Tisch passiert.
ShellAgoNow = gerade eben
ShellAgoMinutes = vor { $minutes } Min.
ShellAgoHours = vor { $hours } Std.
ShellAgoDays = vor { $days } T.
ShellOfflinePill = Offline · lokale Decks
ShellThisClient = Dieser Client
ShellStatsLine = { $online } online · { $waiting } offen · { $playing } laufend
ShellUpdateRequired = Update nötig – dieses Gateway läuft mit einer neueren Version
ShellGatewayBehind = Dein Client ist neuer als dieses Gateway – seine Partien öffnen sich hier, sobald das Gateway aktualisiert ist
RefusalUpdateRequired = Update nötig – dieser Client ist zu alt. Er aktualisiert sich selbst und braucht dafür keine Anmeldung.
RefusalUpdateRequiredTo = Update nötig – dieser Client ist zu alt, Version { $version } oder neuer wird gebraucht. Er aktualisiert sich selbst und braucht dafür keine Anmeldung.
RefusalMaintenance = Dieser Server ist wegen Wartung geschlossen. Versuche es später noch einmal.
RefusalBanned = Dieses Konto ist hier gesperrt.
RefusalTerms = Akzeptiere die geltenden Nutzungsbedingungen, um weiterzumachen.
RefusalSessionEnded = Deine Sitzung ist beendet. Melde dich erneut an, um weiterzumachen.
RefusalBusy = Dieser Server ist gerade ausgelastet. Versuche es gleich noch einmal.
RefusalOther = Dieser Server hat abgelehnt. Ein Update dieses Clients sagt vielleicht mehr.
RefusalServerSaid = { $own } Der Server sagt: „{ $text }“
FrontCompatible = kompatibel
FrontThisClient = dieser Client { $version }
FrontUsernameHint = Zum Anmelden; niemand sonst sieht ihn
FrontCapsLock = Feststelltaste ist an
FrontUnreachable = { $gateway } ist nicht erreichbar
FrontRetry = Erneut
FrontGuestTitle = Als Gast spielen
FrontAbout = Über
ColophonNotice = Inoffizieller Fan-Content
ColophonScryfall = Kartendaten und -bilder von Scryfall
ColophonSource = Quellcode (AGPL-3.0)
AboutTitle = Über Baylee
AboutSubtitle = Inoffizielles, nichtkommerzielles Open-Source-Fanprojekt
AboutSectionLegal = Fan-Content & Kartendaten
AboutSectionSource = Freie Software & Quellcode
AboutLicenceLink = GNU-AGPL-v3.0-Lizenz
AboutLicence = Baylee ist freie Software: Du darfst sie unter der GNU Affero General Public License, Version 3, ausführen, untersuchen, weitergeben und verändern. Wer ein verändertes Gateway betreibt, bietet seinen Spielern den Quellcode dieser Fassung an. Eine veränderte Fassung sagt das und gibt sich nicht als das offizielle Baylee aus (NOTICE).
AboutThirdParty = Lizenzen Dritter
AboutCatTypography = Schriften
AboutFonts = Alegreya Sans (Juan Pablo del Peral, Huerta Tipográfica) und Faustina (Omnibus-Type): SIL Open Font License 1.1.
AboutCatIcons = Icons & Kartensymbole
AboutIcons = Font Awesome Free 6.7.2 (Fonticons, Inc.): die Schriftdateien unter der SIL Open Font License 1.1.
AboutMana = Mana 1.18 (Andrew Gioia): SIL Open Font License 1.1. Die Symbole, die sie zeichnet, gehören Wizards of the Coast.
AboutCatDecks = Vorgefertigte Decks
AboutPrecons = Vorgefertigte Deck-Listen von MTGJSON (Zach Halpern): MIT-Lizenz.
AboutCatEngine = Engine, Grafik & Video
AboutEngine = Bevy 0.20 sowie wgpu / Naga (MIT oder Apache-2.0) zeichnen den 3D-Tisch, die Shader und die Oberfläche; rav1d / dav1d über re_rav1d (VideoLAN, ISRG Prossimo & Rerun: BSD-2-Clause) dekodiert animierte AV1-/AVIF-Hintergründe und Porträts.
AboutCatNetwork = Netzwerk, Server & Datenbank
AboutNetwork = Tokio, Axum und Hyper (MIT), Rustls (Apache-2.0, ISC oder MIT), ureq / ehttp / ewebsock sowie SeaORM (MIT oder Apache-2.0) tragen Netzwerk, TLS-Transport und PostgreSQL-Datenhaltung.
AboutCatCrypto = Kryptografie & Kontoschutz
AboutCrypto = OPAQUE (opaque-ke), Argon2id, Ed25519 / X25519 (dalek), ChaCha20-Poly1305 und HKDF (RustCrypto: MIT, Apache-2.0 oder BSD-3-Clause) schützen Anmeldung, Signaturprüfung und Ende-zu-Ende-verschlüsselten Chat; GNOME libsecret (LGPL-2.1+) verwahrt Zugangsdaten unter Linux per D-Bus.
AboutCatAudio = Musik, Klangproben & Noten
AboutAudio = Eigene prozedurale Synthese und physikalische Saitenmodelle, ergänzt durch gemeinfreie CC0-1.0-Aufnahmen der VSCO 2 Community Edition & VCSL (Versilian Studios) und von FreePats (Gilles Sadowski) sowie gemeinfreie klassische Noteneditionen des Mutopia-Projekts.
AboutCatEcosystem = Lokalisierung, QR & Rust-Ökosystem
AboutCrates = Bevy und die anderen Rust-Crates dieses Builds: jede unter ihrer eigenen Lizenz (MIT, Apache-2.0 und ähnliche), von cargo-deny gegen eine Positivliste geprüft; NOTICE im Quellcode nennt den Rest.
AuthProgressTitle = Anmeldung läuft
AuthProgressRegisterTitle = Konto wird erstellt
AuthProgressGuestTitle = Gastsitzung wird geöffnet
AuthProgressQueueTitle = In der Warteschlange
AuthStepConnect = Verbindung
AuthStepVerify = Prüfung
AuthStepSession = Sitzung
AuthDescConnecting = Verschlüsselte Verbindung zu Baylee Central wird aufgebaut…
AuthDescConnectingGateway = Verbindung zum Gateway wird aufgebaut…
AuthDescAuthenticating = Kryptografischer Schlüsselabgleich (OPAQUE) läuft…
AuthDescOpeningSession = Profil, Gateways und Sitzung werden synchronisiert…
AuthQueueBanner = Warteschlange Platz #{ $position } · Dein Platz ist reserviert
AuthQueueEstimate = Geschätzte Wartezeit: ~{ $seconds } s
AuthQueueStandby = Hohe Serverlast · Dein Platz in der Warteschlange wird gehalten…
SheetClose = Schließen
TermsTitle = Bevor du bei { $gateway } spielst
TermsVersion = Bedingungen dieses Gateways · Version { $version }
TermsUpdated = aktualisiert { $date }
TermsLoading = Die Bedingungen werden geladen…
TermsLoadFailed = Die Bedingungen konnten nicht geladen werden
TermsRetry = Erneut
TermsNotNow = Nicht jetzt
TermsAccept = Annehmen & weiter
TermsScrollToAccept = Bis zum Ende lesen, um anzunehmen
TermsSending = Wird gesendet…
TermsStoredNote = Lies bis zum Ende, um anzunehmen. Deine Zustimmung (Version und Zeit) wird mit deinem Account auf diesem Gateway gespeichert; dieses Gerät merkt sie sich auch.
TermsGuestAsk = Ein Gast, der sich abmeldet, verliert seine Decks. Trotzdem abmelden?
TermsStay = Bleiben
TermsSignOut = Abmelden
TermsDecline = Ablehnen und Account löschen
TermsLater = Später (abmelden)
TermsLaterGateway = Später (dieses Gateway verlassen)
TermsDeleteHere = Meine Daten auf diesem Gateway löschen
TermsStoredCentral = Lies bis zum Ende, um anzunehmen. Deine Zustimmung (Version, Text und Zeit) wird mit deinem Baylee-Account bei Baylee Central gespeichert, damit ein anderes Gerät nicht erneut fragt.
TermsChatTitle = Chat
TermsChatNote = Wo ein Gateway Chat anbietet, sind Nachrichten an Freunde und an deinen Tisch Ende-zu-Ende-verschlüsselt: Dein Gerät verschlüsselt sie, nur die Geräte der Empfänger entschlüsseln sie, und das Gateway leitet sie weiter, ohne sie lesen zu können. Es sieht nur, wer wem wann wie viel schreibt. Meldest du eine Nachricht, schickt dein Gerät ihren Text an die Moderation dieses Gateways. Computergegner und Zuschauer nehmen am Chat nicht teil.
CentralTermsTitle = Nutzungsbedingungen von Baylee Central
CentralTermsVersion = Dein Baylee-Account · Version { $version }
DeleteGatewayDataHint = Deine Decks, Einstellungen und Freunde auf diesem Gateway werden endgültig gelöscht. Dein Baylee-Account bleibt.
ClockMinutes = { $count } Min.
RunningMinutes = { $count } Min.
RunningHours = { $count } Std. { $minutes } Min.
ClockSeconds = { $count } s
ClockClassic = klassisch
ClockCasual = gemütlich
ClockStandard = normal
ClockBlitz = Blitz
ClockUntimed = ohne Uhr
ClockBullet = Bullet
ClockRapid = rasch
ClockQuick = flott
ClockBrisk = zügig
ClockRelaxed = entspannt
ClockLeisurely = gemächlich
ClockPatient = geduldig
ClockUnhurried = ohne Eile
ClockMarathon = Marathon
ClockBulletHelp = Fünfzehn Sekunden pro Entscheidung: keine Zeit zum Zögern.
ClockRapidHelp = Fünfundvierzig Sekunden pro Entscheidung.
ClockQuickHelp = Eine Minute pro Entscheidung.
ClockBriskHelp = Neunzig Sekunden pro Entscheidung.
ClockRelaxedHelp = Fünf Minuten pro Entscheidung.
ClockLeisurelyHelp = Fünfzehn Minuten pro Entscheidung.
ClockPatientHelp = Zwanzig Minuten pro Entscheidung.
ClockUnhurriedHelp = Eine halbe Stunde pro Entscheidung.
ClockMarathonHelp = Eine Stunde pro Entscheidung, die längste Uhr.
ClockCasualHelp = Zehn Minuten pro Entscheidung.
ClockClassicHelp = Drei Minuten pro Entscheidung; die Voreinstellung.
ClockStandardHelp = Zwei Minuten pro Entscheidung.
ClockBlitzHelp = Dreißig Sekunden pro Entscheidung.
ClockUntimedHelp = Keine Entscheidungsuhr; für Abwesende springt trotzdem jemand ein.
PlayHideAiOnly = Ohne KI-Tische
PlayDuel = Duell
PlaySortNewest = Neueste zuerst
PlaySortOpenSeats = Freie Plätze
PlaySortName = Name
PlayFormatWarning = Dein Deck fürs nächste Spiel ist { $format }; der Gastgeber spielt { $host_format }. Im Raum kannst du ein anderes wählen.
TemplateCommander = Commander
TemplateDuel = Duell 20
TemplateFiveLand = Fünf Länder
TemplateMixed = Gemischt
RulesLife =
    { $amount ->
        [one] { $amount } Lebenspunkt
       *[other] { $amount } Lebenspunkte
    }
RulesMulligans =
    { $count ->
        [one] { $count } freier Mulligan
       *[other] { $count } freie Mulligans
    }
RulesFiveLands = fünf Länder im Spiel
RulesMixed = Decks jedes Formats
PlayHintJoin = auf einer Zeile: mitspielen
PlayPlayingAt = Du spielst an { $table }
PlayNoHost = Dieses Gateway hat gerade keinen Spielserver
PlayPickToStart = Wähle ein Deck zum Start
PlayYourNextGame = Dein nächstes Spiel
PlayChangeDeck = Deck wechseln
PlayRecentGames = Letzte Spiele · diese Sitzung
PlayVsHouse = gegen das Haus
PlayVs = gegen { $opponents }
PlayWon = gewonnen
PlayLost = verloren
PlayDrawn = unentschieden
PlayRematch = Revanche
PlayEditAndRematch = Ändern & Revanche
PlayJoinOff = Mitspielen ist aus, solange du an { $table } sitzt
PlayPlaying = läuft
PlaySeats = { $count }/{ $total } Plätze
PlayAiCount = KI ×{ $count }
PlayPassword = Passwort
SheetName = Name
SheetPlayers = Spieler
SheetTemplate = Vorlage
SheetNoPassword = Kein Passwort
SheetClock = Bedenkzeit
SheetCancel = Abbrechen
SheetApply = Übernehmen
SheetOpenTable = Tisch öffnen
SheetEditRules = Regeln ändern
SheetDefaultName = Tisch von { $player }
RoomPasswordSet = Passwort gesetzt
RoomCopyInvite = Einladung kopieren
RoomInviteCopied = Kopiert
RoomRulesPlayers = { $format } · { $count } Spieler
RoomTeamsOn = Teams: an
RoomTeamCreate = Zum Team hinzufügen
RoomTeamDrop = Spieler hierher ziehen, um ein neues Team zu bilden.
RoomTeamFree = Teamlos
RoomTeamDrag = Ziehe eine Kachel auf ein Team oder tippe sie an. Leere Teams verschwinden automatisch.
RoomTeamSelect = Team auswählen
RoomPlayerDetails = Platzdetails
RoomDetailsHint = Details und Teamwahl
RoomSeatMap = Sitzplan
RoomSeatMapHint = Gold markiert deinen Sitz, der helle Ring diesen Platz. Gleiche Farben zeigen ein Team.
RoomMoveSeat = Sitz wechseln
RoomTeamNew = Neues Team
RoomTeamsOff = Teams: aus
RoomSetTeams = Teams festlegen
RoomTeam = Team
RoomTeamsDone = Teams fertig
RoomBalance = Aufteilen
RoomEveryoneSolo = Jeder für sich
RoomSolo = Solo
RoomTeamHint = Die Plätze werden abwechselnd verteilt. Du kannst jeden Platz einzeln zuordnen. Wer das Team wechselt, muss erneut bestätigen.
RoomTeamInterrupted = Die Aufteilung wurde unterbrochen. Prüfe die Teams vor dem Start.
RoomTeamConflict = Alle sitzen im selben Team. Lass mindestens eine Gegenseite übrig.
RoomSaveAll = Änderungen speichern
RoomControls = Platz besetzen
RoomMcpGuide = Externen Agenten koppeln, Startbefehl kopieren und seine Anfrage am Tisch freigeben.
RoomMatchFormat = Passendes Format
RoomClearFilters = Filter löschen
RoomEmptyResults = Keine passenden Decks
HostAssistant = Tischassistent
HostBadge = Nur Gastgeber
HostHint = Wähle ein Beispiel oder beschreibe eine Änderung. Mit „KI fragen“ sendest du den Text und die Platzzahl. Keine Passwörter oder Schlüssel eingeben.
HostPrompt = z. B. Gib P2 und P4 je 30 LeP und einen Sol Ring
HostTeamsExample = Teile alle Plätze in zwei ausgeglichene Teams auf.
HostStartExample = Gib P1 und P2 je 30 Lebenspunkte und einen Sol Ring.
HostMoveExample = Tausche nur die Startaufstellungen von P1 und P2.
# Arguments: seat
HostPairExample = Bereite die MCP-Kopplung für P{ $seat } vor.
HostUnavailable = Diese Aktion ist hier nicht verfügbar. Prüfe Platz, Namen und Belegung oder formuliere eine einzelne Änderung.
HostPreview = Vorschlag · noch nicht ausgeführt
HostConfirm = Jetzt ausführen
HostExamples = Beispiele
HostRoomName = Tisch
StartOpen = Startaufstellung
StartClose = Editor schließen
StartTargets = Plätze
StartAll = Alle
StartQuick = Schnellwahl
StartReset = Auf Tischstandard
StartCopy = Startposition kopieren von
StartLands = + 5 Standardländer
StartAssistant = KI-Assistent
StartValues = Startwerte
StartList = Kartenliste
StartFind = Karten finden
StartExample = z. B. 35 Lebenspunkte und fünf Standardländer
StartCardsExample = z. B. 2 Forest, 1 Sol Ring, 1 Llanowar Elves
StartFindExample = z. B. grüne Kreaturen für ein Mana, die Mana erzeugen
StartAsk = KI fragen
StartLocal = Lokal prüfen
StartLocalHint = Gib im passenden Reiter 1–999 Lebenspunkte, eine Liste wie 2 Forest, 1 Sol Ring oder einen Kartenfilter ein. Die Eingabe bleibt auf diesem Gerät.
StartReview = Vorschau · Startposition nach Übernahme
StartTake = In den Entwurf
StartInvalid = Prüfe die Auswahl. Pro Platz sind höchstens 32 Startkarten erlaubt.
StartChanged = Der Tisch hat sich geändert. Erstelle eine neue Vorschau.
StartAllOnly = Freie Mulligans gelten für den ganzen Tisch. Wähle dafür alle Plätze.
StartNoResult = Kein passender Vorschlag. Prüfe die Eingabe und verwende für Startkarten nur bleibende Karten aus dem Kartenpool.
RoomEmptySeat = Freier Platz
RoomOccupied = Belegt
RoomResolveSeats = Lege zuerst fest, was mit den Startaufstellungen passiert.
PlaceOpen = Sitzwahl
PlaceClose = Sitzwahl schließen
PlacePick = Ziel wählen
PlaceAt = Aktueller Platz
PlaceTo = Ziel
PlaceNote = Wähle einen Zielplatz. Der Gastgeber kann zusätzlich die Person bestimmen, die den Platz wechselt.
PlaceSource = Versetzen
PlaceGo = Platz nehmen
PlaceSwap = Tausch anfragen
PlaceHouse = Mit KI tauschen
PlaceMove = Versetzen & fixieren
PlaceLock = Platz fixieren
PlaceUnlock = Platz freigeben
PlaceSwapSetup = Nur Startaufstellungen tauschen
PlaceChooseSetup = Was passiert mit den Startaufstellungen?
PlaceKeep = Am Platz lassen
PlaceFollow = Mitnehmen
PlaceCopy = Kopieren
PlaceWaiting = Antwort steht aus
PlaceIncoming = Tauschanfrage
PlaceAccept = Annehmen
PlaceDecline = Ablehnen
PlaceCancel = Zurückziehen
PlaceFixed = Vom Gastgeber fixiert
PlaceBound = An diesen Platz gebunden
PlaceExplain = Deck und Profil wechseln mit dem Spieler. Team und Sitznummer bleiben am Platz.
PlaceSaveFirst = Speichere zuerst die Änderungen am Tisch.
PlaceChanged = Die Sitzordnung hat sich geändert. Wähle den Platz erneut.
PlaceAvailable = Frei
RoomDecks = Decks
RoomRecord = { $games } Partien · { $wins } % Siege
RoomMcpJson = MCP-JSON kopieren
RoomSeatLife = { $life } LeP
RoomWaiting = Wartet
RoomWaitingFor = noch nicht bereit: { $players }
RoomNotStartable = noch ist nicht jeder Platz bereit
RoomMcpSeat = MCP-Agent · Platz { $seat }
RoomMcpPair = MCP-Agenten koppeln
RoomMcpRevoke = MCP-Zugriff widerrufen und Platz ans Haus zurückgeben
RoomMcpRevokeLive = Agenten trennen und Zugriff widerrufen
RoomMcpNotReady = Warte auf den MCP-Agenten
RoomMcpAwaitApproval = Instanz wartet auf deine Freigabe
RoomMcpDisconnected = Zugelassener Agent ist getrennt
RoomMcpOpening = Lokale Kopplung wird vorbereitet
RoomMcpTitle = Lokale MCP-Agenten
RoomMcpCopy = Startbefehl kopieren
RoomMcpSetup = Richte baylee-client --mcp-seat { $id } als MCP-Server für deinen Agenten ein und bitte ihn beizutreten.
RoomMcpApprove = Instanz { $request } zulassen
RoomMcpPairFailed = Der Platz konnte nicht vorbereitet werden. Prüfe, ob der lokale Anmeldedatenspeicher verfügbar ist, und versuche die Kopplung erneut.
RoomMcpRequestExpired = Die Kopplungsanfrage ist abgelaufen. Bitte den Agenten, erneut beizutreten.
RoomMcpOnlineFailed = Der Online-MCP-Platz konnte keine Verbindung aufbauen. Prüfe die Kopplung, die Sitzeinstellungen des Gateways und die Spielserver-Version.
RoomMcpOnlineReady = Bereitschaft wird mit dem Gateway abgeglichen
RoomMcpOnlineRetiring = Platz wird freigegeben
RoomMcpOnlineWaiting = der MCP-Platz ist noch nicht bereit
RoomMcpOnlineStop = MCP-Zugriff widerrufen
RoomMcpOnlineTakingOver = Das Haus übernimmt diesen Platz
RoomMakeHost = Zum Gastgeber machen
RoomNextTeam = Nächstes Team
RoomLifeOverride = Eigene Lebenspunkte…
RoomStartingPosition = Startposition…
RoomMakeOpen = Zum freien Platz machen
RoomHouseAi = Haus-KI
RoomLanguageModel = Sprachmodell
RoomHost = Gastgeber
RoomFor = für { $player }
RoomAi = KI
RoomDeckWord = Deck
RoomFits = passt
RoomOffList = von der Liste abgelehnt
RoomOtherFormat = { $format }-Tisch
RoomForTesting = Für Tests und Rätsel
RoomSeat = Setzen
RoomNoBridge = Dieser Installation fehlt die Seat-Bridge (baylee-seat) neben dem Spiel; installiere das neueste Release erneut.
RoomChairTitle = Platz { $seat } · Sprachmodell
ChairAbout = In Ruhe auswählen: Es startet nichts, bevor du „Setzen“ drückst.
ChairAboutSeated = Eine Änderung gilt erst, wenn du „Übernehmen“ drückst.
ChairEmpty = Auf diesem Rechner ist noch kein Sprachmodell eingerichtet. Füge hier einen API-Adapter hinzu, oder kopple einen Agenten per MCP (MCP-Agenten koppeln).
ChairFileRefused = Die Einstellungsdatei für Sprachmodelle lässt sich nicht verwenden: { $reason }
ChairAdapter = Adapter
ChairAdapterNone = Noch kein Adapter
ChairAdapterFirst = Füge zuerst einen Adapter hinzu.
ChairAdd = Hinzufügen
ChairAddAll = Alle Adapter, die dieser Build kennt, sind schon eingerichtet.
ChairAddApi = { $name } · API, braucht einen Schlüssel
ChairAccess = Zugang
ChairLocalReady = Ein Server auf diesem Rechner, kein Schlüssel nötig.
ChairServerListed =
    { $count ->
        [one] { $url } meldet { $count } Modell.
       *[other] { $url } meldet { $count } Modelle.
    }
ChairServerSilent = Unter { $url } antwortet nichts. Starte den Server und prüfe dann erneut.
ChairServerAsking = { $url } wird nach seinen Modellen gefragt …
ChairApiAt = Spielt über { $host }.
ChairKeyKept = Ein Schlüssel für { $host } liegt im Schlüsselbund dieses Rechners.
ChairKeyMissing = Noch kein Schlüssel für { $host }. Ein hier eingefügter kommt in den Schlüsselbund dieses Rechners, nie in eine Datei.
ChairKeep = Als Vorgabe dieses Adapters merken
ChairKeepNothing = Modell und Denkaufwand sind schon die Vorgabe dieses Adapters.
ChairDeck = Deck
ChairDeckBuiltIn = { $name } · mitgeliefert
ChairSeatNoAdapter = Füge zuerst einen Adapter hinzu: ein Programm, das auf diesem Rechner gefunden wurde, oder eine API mit ihrem Schlüssel.
ChairNothingChanged = Nichts geändert.
LeaveHostingQuestion = „{ $name }“ verlassen?
LeaveHostingHint = Du leitest diesen Tisch: Er geht an den, der am längsten sitzt, oder schließt, wenn sonst niemand sitzt.
RoomOpenSeats =
    { $count ->
        [one] Vor dem Start noch { $count } Platz besetzen.
       *[other] Vor dem Start noch { $count } Plätze besetzen.
    }
DecksSortSaved = Speicherdatum
DecksSortName = Name
DecksSortFormat = Format
DecksSortColours = Farben
FormatCommander = Commander
FormatFreeform = Freiform
FormatMixed = Gemischt
SavedJustNow = gerade gespeichert
SavedMinutesAgo = vor { $count } Min. gespeichert
SavedHoursAgo = vor { $count } Std. gespeichert
SavedYesterday = gestern gespeichert
SavedDaysAgo = vor { $count } Tagen gespeichert
DeckMeta = { $count } · SB { $sideboard }
DecksNextGame = nächstes Spiel
DecksUnplayable =
    { $count ->
        [one] { $count } Karte nicht spielbar
       *[other] { $count } Karten nicht spielbar
    }
DecksBlockedOne = { $card } hier gesperrt
DecksBlockedMany = { $count } Karten hier gesperrt
CardBlocked = { $card } ist auf diesem Server gesperrt: { $reason }
CardBlockedUntil = { $card } ist auf diesem Server bis { $until } gesperrt: { $reason }
BuildBlocked = hier gesperrt
DecksSearchHint = Decks suchen…
PlaySortBy = { $order }
DecksSortBy = Nach { $order }
DecksNoMatch = Kein Deck passt zu „{ $query }“
DecksDuplicate = Duplizieren
DecksHistory = Historie…
DecksFavourite = Favorit
DecksUnfavourite = Kein Favorit mehr
DecksEmptyTitle = Dein Regal ist leer – beginne mit einem Hausdeck, baue eins oder importiere eine Liste.
DecksNewTileHint = oder eine Liste importieren – Strg/Cmd+V oder Datei ablegen
DecksNewTileTouch = oder eine Liste importieren ›
HouseAdd = Hinzufügen
HousePreview = Ansehen
ArtCredit = Illus. · { $artist }
HistoryTitle = Historie · { $deck }
HistoryRow = v{ $version }
HistoryCurrentRow = v{ $version } · aktuell
HistoryAgainstCurrent = Gegenüber der aktuellen Version
HistoryIsCurrent = So ist das Deck jetzt
HistoryShowAll = Alle Karten
HistoryRestore = Wiederherstellen
HistoryRestoreCurrent = Das ist die aktuelle Version
HistoryRestored = Version wiederhergestellt
HistoryPrevious = Vorige
HistoryCurrent = Aktuell
HistoryPick = Wählen…
HistoryPicking = Wähle die andere Version in der Liste.
HistoryFirstSave = erster Stand
HistoryToday = heute
HistoryYesterday = gestern
HistoryDeltaCopies = +{ $added } −{ $removed }
HistoryDeltaPrinting = { $count }× Druck
HistoryDeltaFinish = { $count } Foil
HistoryDeltaLanguage = { $count }× Sprache
HistoryDeltaNote = { $count }× Notiz
HistoryTagAdded = hinzugefügt
HistoryTagRemoved = entfernt
HistoryTagCount = Anzahl
HistoryTagPrinting = Druck
HistoryTagFinish = Finish
HistoryTagLanguage = Sprache
HistoryTagNote = Notiz
HistoryNoteChanged = { $card } · Notiz geändert
HistoryHouseTag = Hausdeck · nur lesen
HistoryExport = Exportieren…
HistoryNeedsGateway = Die Historie braucht das Gateway
BuildUntitled = Neues Deck
BuildSave = Speichern
BuildNothingToSave = Nichts zu speichern
BuildUnsavedOne = Ungespeichert · 1 Änderung
BuildUnsavedMany = Ungespeichert · { $count } Änderungen
BuildSaving = Speichere…
BuildSavedNow = Gespeichert · gerade eben
BuildSavedAgo = Gespeichert · vor { $count } Min.
BuildSaved = Gespeichert
BuildNotSaved = Noch nicht gespeichert
BuildSaveFailed = Speichern fehlgeschlagen
BuildRename = Umbenennen
BuildEmptyDeck = Deck leeren…
BuildSettings = Einstellungen
BuildDiscardQuestion = Änderungen verwerfen?
BuildDiscardBody = Dieses Deck hat ungespeicherte Änderungen. Ein Entwurf bleibt auf diesem Gerät, bis du speicherst oder verwirfst.
BuildKeepEditing = Weiter bearbeiten
BuildDiscard = Verwerfen
BuildDraftRestored = Dein ungespeicherter Entwurf ist zurück
BuildSyntax = Syntax
BuildSyntaxTitle = Was die Suche versteht
BuildSyntaxType = Typzeile enthält
BuildSyntaxText = Regeltext enthält
BuildSyntaxColour = mindestens diese Farben
BuildSyntaxIdentity = Farbidentität innerhalb
BuildSyntaxMana = Manabetrag
BuildSyntaxPower = Stärke (auch tou, loy)
BuildSyntaxCost = Manakosten enthalten diese Symbole
BuildSyntaxCommander = kann ein Deck anführen
BuildSyntaxPartial = spielbar mit bekannter Lücke
BuildSyntaxNot = nicht
BuildSyntaxExact = genau dieser Name
BuildSyntaxOr = eines von beiden
BuildSyntaxRarity = Seltenheit eines Drucks
BuildSyntaxSet = in dieser Erweiterung gedruckt
BuildSyntaxFormat = in diesem Format spielbar
BuildSyntaxBanned = in diesem Format gebannt (auch restricted:)
BuildFilters = Filter
BuildRailType = Kartentyp
BuildRailMana = Manabetrag
BuildRailShow = Zeigen
BuildAlsoNarrowing = außerdem: { $chips }
BuildChoosePrinting = Druck wählen…
BuildOpenCard = Karte öffnen
CardAddToDeck = Ins Deck
CardApplyPrinting = Druck übernehmen
CardSetCommander = Als Commander
CardIsCommander = Ist Commander
CardFlip = Wenden
CardAnyFinish = jedes Finish
CardEnglishText = Englischer Text
CardMorePrintings = Weitere Drucke brauchen das Gateway
CardHeadPrinting = DRUCK
CardHeadInDeck = IN DIESEM DECK
CardMain = Hauptdeck
CardSide = Sideboard
CardLanguage = Sprache
CardFinish = Finish
BuildAddToMain = Ins Hauptdeck
BuildAddToSide = Ins Sideboard
BuildMoveToSide = Ins Sideboard schieben
BuildMoveToMain = Ins Hauptdeck schieben
BuildRemoveAll = Alle entfernen
BuildHintMove = bewegen
BuildHintAdd = hinzufügen
BuildHintOther = andere Liste
BuildHintSearch = suchen
BuildHintPreview = Karte
BuildCommander = Commander
BuildNoCommander = keiner
BuildChoose = Wählen
BuildPartner = Partner
BuildTabMain = Haupt
BuildTabSide = Sideboard
BuildTabStats = Statistik
BuildByType = Nach Typ
BuildByManaValue = Nach Manabetrag
BuildByColour = Nach Farbe
BuildCollapseAll = Alle zuklappen
BuildExpandAll = Alle aufklappen
BuildManaValue = Manabetrag { $mana_value }
BuildManaValueUp = Manabetrag { $mana_value }+
BuildMulticolour = Mehrfarbig
BuildShakyOne = 1 Karte ist nicht vollständig umgesetzt
BuildShakyMany = { $count } Karten sind nicht vollständig umgesetzt
BuildManaCurve = Manakurve
BuildCurveNote = Nichtland-Karten nach Manabetrag
BuildCurveLit = { $card_type } hervorgehoben
BuildColourPips = Farbsymbole
BuildLandShare = { $count } von { $total }
BuildDrawSeven = Sieben ziehen
BuildDrawNote = jedes Mal neu gemischt · keine Karte verlässt das Deck
BuildStatsEmpty = Füge Karten hinzu, um die Zahlen des Decks zu sehen
BuildLastAdded = Zuletzt hinzugefügt
BuildPanePool = Pool
BuildPaneDeck = Deck
BuildNoCatalog = Dieses Gateway hat keine Kartensuche – der Pool zeigt nur die eingebauten Karten
SectionGraphics = Grafik & Leistung
SectionGraphicsShort = Grafik
SettingsPersonalGroup = Spiel und Darstellung
SettingsServiceGroup = Konto und Dienste
SettingsWindowAndQuality = Fenster und Bildqualität
SettingsFramePacing = Bildraten
SettingsTableCamera = Tisch und Kamera
SettingsGameAtmosphere = Atmosphäre
SettingsOutput = Tonausgabe
SettingsSoundtrack = Musik
SettingsConnectionUnchecked = Noch nicht geprüft
SettingsConnectionChecking = Erreichbarkeit wird geprüft…
SectionAudio = Audio
SectionDisplay = Anzeige & Oberfläche
SectionControls = Steuerung
SectionGameplay = Spielablauf
SectionAccount = Account
SectionNetwork = Gateway & Downloads
SectionLanguageModels = Sprachmodelle
SectionUpdates = Updates
SectionPrivacy = Datenschutz & Daten
TagDevice = dieses Gerät
TagAccount = dein Account
TagMachine = dieser Rechner
SettingsSearch = Einstellungen suchen…
SettingsNoMatch = Nichts gefunden
SettingsResetSection = Bereich zurücksetzen
SettingsResetSectionQuestion = { $name } zurücksetzen?
SettingsResetSectionHint = Alle Einstellungen in diesem Bereich werden auf ihre Standardwerte zurückgesetzt.
SettingsResetSectionConfirm = Zurücksetzen
SectionDisplayShort = Anzeige
SectionNetworkShort = Netzwerk
SectionModelsShort = Modelle
SectionPrivacyShort = Datenschutz
SettingsSignInToChange = Zum Ändern anmelden
SettingsAccountRule = Die Zeilen deines Accounts gelten auf jedem Gerät; eine Gerätezeile hebt sie nie an
SettingsSaveLine = Sofort gespeichert · markierte Zeilen folgen deinem Account
SettingsSaveLineOffline = Auf diesem Gerät gespeichert · melde dich an, und die markierten Zeilen folgen deinem Account
RowPreset = Voreinstellung
HelpPreset = Setzt die Gerätezeilen darunter; Angepasst, sobald eine davon abweicht
HelpPresetAuto = Gewählt für { $gpu }
RowDisplayMode = Anzeigemodus
HelpDisplayMode = Eine Änderung fragt nach und wird nach 15 s zurückgenommen
DisplayWindowed = Fenster
DisplayBorderless = Randlos
DisplayFullscreen = Vollbild
KeepDisplayMode = Diese Einstellung behalten? Zurück in { $count } s
KeepIt = Behalten
RevertIt = Zurück
RowMonitor = Bildschirm
HelpMonitor = Auf welchem Bildschirm das Fenster steht
HelpAntiAliasing = Glättet Kartenkanten und Schrift · GPU ↑
AntiAliasingLocked = Auf Handys aus – Kachel-GPUs zahlen am meisten dafür
HelpVSync = Wartet auf den Bildschirm: kein Tearing, ein Bild Verzögerung · Strom ↓
HelpFrameLimit = Begrenzt die Bilder pro Sekunde · weniger ist kühler und leiser
HelpRestLimit = Bilder pro Sekunde am Tisch, wenn zwei Sekunden lang nichts geschieht · Strom ↓↓
HelpBackgroundLimit = Bilder pro Sekunde, während ein anderes Fenster vorn ist · Strom ↓↓
RowShowFrameRate = Bildrate anzeigen
HelpShowFrameRate = Ein kleiner Zähler in einer Ecke; ein Bericht enthält ihn auch
RowBackdrop = Hintergrund
HelpBackdrop = Das Gemälde hinter jedem Bildschirm; Schlicht liest sich am leichtesten und kostet am wenigsten
BackdropPainting = Gemälde
BackdropDimmed = Gedimmt
BackdropPlain = Schlicht
HelpAmbient = Treibendes Licht und Staub; nie über der Atmosphäre deines Accounts · GPU ↑
AmbientStill = Ruhig
AmbientSoft = Sanft
AmbientFull = Voll
HelpAtmosphere = Die Obergrenze für Umgebungsdetails auf jedem Gerät
RowHoldStill = Tisch ruhig halten
HelpHoldStill = Karten springen statt zu gleiten, überall; jede Regel bleibt
HelpSky = Das Licht hinter dem Tisch: folgt deiner Uhr oder bleibt bei Tag oder Nacht
HelpMaster = Jeder Klang, die Musik eingeschlossen
RowMusic = Musik
RowMusicTheme = Musikthema
HelpMusicTheme = Der Baylee-Soundtrack ist aufgenommene Musik für Anmeldung, Lobby, Partien, Ergebnisse und den Turm; seine Titelmelodie kehrt in den großen Momenten einer Partie zurück. Die fünfzehn Suiten werden für deine Partien synthetisiert; Wechselnd wählt für jede Partie eine andere.
MusicThemeSaga = Baylee-Soundtrack (Aufnahme)
MusicThemeSagaShort = Baylee-Soundtrack
MusicThemeEmber = Glutpfad
MusicThemeGlass = Mondglas
MusicThemeThorn = Dornenkrone
MusicThemeTide = Nebelhafen
MusicThemeVelvet = Samtnacht · Klavier
MusicThemeVelvetShort = Samtnacht
MusicThemeCopper = Kupferwerk · Barock
MusicThemeCopperShort = Kupferwerk
MusicThemeJuniper = Wacholder · Folk
MusicThemeJuniperShort = Wacholder
MusicThemeLagoon = Lagunenlicht · Bossa
MusicThemeLagoonShort = Lagunenlicht
MusicThemeLantern = Laternen · Jazzwalzer
MusicThemeLanternShort = Laternen
MusicThemeNeon = Neonpfad · Synthwave
MusicThemeNeonShort = Neonpfad
MusicThemeCircuit = Pixelsturm · Chiptune
MusicThemeCircuitShort = Pixelsturm
MusicThemeMosaic = Mosaik · Marimba
MusicThemeMosaicShort = Mosaik
MusicThemeOrbit = Umlaufbahn · Ambient
MusicThemeOrbitShort = Umlaufbahn
MusicThemeIron = Eisenpuls · Breakbeat
MusicThemeIronShort = Eisenpuls
MusicThemeStar = Sternfall
RowMusicSamples = Instrumentenklang
HelpMusicSamples = Für die Spielmusik bereitet Studio die CC0-Aufnahmen für 48 kHz auf; Original nutzt die Aufnahmen mit 44,1 kHz. Baylees Erinnerung spielt immer mit ihrem Stereo-Flügel und den Streichern bei 48 kHz.
MusicSamplesStudio = Studio
MusicSamplesOriginal = Original
MusicThemeRotating = Wechselnd
HelpMusic = Musik für Titelbildschirm, Lobby und Spiel
HelpEffects = Die Klänge des Tisches; nie über den Tischklängen deines Accounts
HelpMuteUnfocused = Stille, während ein anderes Fenster vorn ist
RowTableSounds = Tischklänge
HelpTableSounds = Aus, halb oder voll auf jedem Gerät; Aus hat Vorrang vor jedem Regler
HelpLanguage = Die Sprache der Oberfläche und, wo das Gateway sie hat, der Kartentexte
RowTextSize = Textgröße
HelpTextSize = Fünf Stufen für jeden Bildschirm außerhalb des Tisches · Strg/Cmd + = − 0
RowPreviewSize = Größe der Kartenvorschau
HelpPreviewSize = Wie groß eine Karte erscheint, auf die gezeigt wird
RowTextFace = Textansicht bevorzugen
HelpTextFace = Karten als Text statt als Druck zeichnen; die Zusatztaste schaltet um, solange du sie hältst
RowShellKeys = Tastenkürzel
HelpShellKeys = Die Tasten jedes Bildschirms außerhalb des Tisches; eine belegte Taste wird abgelehnt, ein zweiter Druck nimmt sie
RowTableKeys = Tasten am Tisch
HelpTableKeys = Die Tasten, während ein Spiel offen ist
HelpAutomation = Was der Client für dich beantwortet; keine Regel ändert sich
RowAbilityAnswers = Antworten auf Fähigkeiten
HelpAbilityAnswers = Antworten, die der Client weiterhin für dich geben soll
RowHandle = Handle
HelpHandle = Wie andere Spieler dich sehen
CopyHandle = Mein Handle kopieren
RowSignOut = Abmelden
HelpSignOut = Beendet diese Sitzung hier und auf dem Gateway
HelpDeleteAccount = Der Account, seine Decks und seine Einstellungen, für immer
RowGateway = Gateway
HelpGateway = Wo dieser Client spielt und welche Version dort läuft
HelpSwitchGateway = Zurück zur Liste der Gateways
RowDiagnostics = Diagnose
HelpDiagnostics = Der Zustand der Verbindung als Text, zum Kopieren in einen Bericht
CopyAsText = Als Text kopieren
NetworkOffline = Offline · lokale Decks, kein Gateway
RowProfiles = Profile
ProfileOpen = Bearbeiten
ReportAttachments = Anhänge
ReportAttachmentsCount = { $count } von { $total }
ReportSmallLine = { $count } / { $max } Zeichen · # eine Karte · @ ein Spieler
ReportNowhere = Kein Ziel bekannt
ReportWhatIsSent = Was gesendet wird
ReportRefHand = Hand
ReportRefBattlefield = Spielfeld
ReportRefStack = Stapel
ReportRefGraveyard = Friedhof
ReportRefExile = Exil
ReportRefCommand = Kommandozone
ReportRefShown = Gezeigt
ReportRefLibraryTop = Bibliothek oben
ReportRefLogged = In dieser Partie gesehen
ReportRefYours = deine
ReportConfirmCardRefs =
    { $count ->
        [one] { $count } Kartenverweis
       *[other] { $count } Kartenverweise
    }
ReportConfirmPlayerNames =
    { $count ->
        [one] { $count } Spielername
       *[other] { $count } Spielernamen
    }
ReportGoesGateway = Geht mit deiner Sitzung an { $gateway }
RowCheckUpdates = Automatisch prüfen
HelpCheckUpdates = Fragt GitHub beim Start und alle sechs Stunden; GitHub sieht deine IP-Adresse und diese Version. Aus: gar keine Anfrage
RowInstallUpdates = Automatisch installieren
HelpInstallUpdates = Lädt ein signiertes Update und installiert es beim Beenden
RowParallelDownloads = Parallele Downloads
HelpParallelDownloads = Teilt große Updates auf mehrere Verbindungen für schnellere Downloads auf
RowCheckNow = Jetzt prüfen
HelpCheckNow = Was die letzte Prüfung fand, und warum sich ein Update nicht selbst installiert
RowWhatIsKept = Was gespeichert und gesendet wird
HelpWhatIsKept = Das Gateway speichert deinen Account, deine Decks, Einstellungen und welche Bedingungen du angenommen hast. Von sich aus sendet dieser Client nur Update-Prüfungen an GitHub (Desktop, solange die Prüfung an ist), Absturzberichte nach deiner Zustimmung und während eines Offline-Spiels eine anonyme „spielt noch“-Zählung (außer du schaltest sie unten aus); im Browser fragt er außerdem Scryfall nach Kartenbildern
RowReportConsent = Was ein Bericht mitnehmen darf
HelpReportConsent = Hier angehakt, im Berichtsformular angehakt; ein Bericht zeigt genau, was gesendet wird
RowCrashReports = Absturzberichte
HelpCrashReports = Nach einem Absturz: Bericht senden, jedes Mal fragen oder nie
RowUsageCount = Anonyme Nutzungszahl senden
HelpUsageCount = Meldet beim Offline-Spielen einmal pro Minute, dass ein Spiel läuft: kein Account, keine Geräte-ID, nichts über das Spiel
CrashSend = Senden
CrashAsk = Fragen
CrashNever = Nie
HelpReportProblem = Öffnet das Berichtsformular (F8)
HelpChatPrivacy = Wer dir flüstern darf, Freundschaftsanfragen, Chat-Verlauf, Töne und die Chat-Geräte dieses Accounts
ReportOpen = Problem melden
LanguageModelsElsewhere = Sprachmodelle werden in einem Desktop-Client eingerichtet
KeyFixed = Diese Taste ist fest vergeben und lässt sich nicht belegen
KeyHeldBy = Schon für { $shortcut } belegt – drücke die Taste noch einmal oder nimm sie
KeyTake = Nehmen
NoAbilityAnswers = Noch keine
SliderOff = aus
GroupReplay = Replays
ActReplayTurnBack = Replay: einen Zug zurück
ActReplayTurnForward = Replay: einen Zug weiter
ActReplayStart = Replay: zum Anfang
ActReplayEnd = Replay: zum Ende
ActReplaySlower = Replay: langsamer
ActReplayFaster = Replay: schneller
ActReplayPerspective = Replay: Perspektive wechseln
ToastTitleInfo = Hinweis
ToastTitleAlert = Warnung
ToastTitleTable = Tisch
ToastTitleSocial = Kontakt & Chat
GatewayOnlinePlayers = Spieler online
GatewayInLobby = In der Lobby
GatewayInGames = Im Spiel
GatewayWaitingTables = Tische
GatewayRunningGames = Spiele
GatewayServerVersion = Server-Version
ShellGatewayInlineStats =
    { $tables ->
        [one] { $online } online ({ $lobby } Lobby · { $playing } im Spiel) · { $tables } Tisch
       *[other] { $online } online ({ $lobby } Lobby · { $playing } im Spiel) · { $tables } Tische
    }
SettingsQuickTitle = Schnelleinstellungen
SettingsAudioSection = Audio
SettingsDisplaySection = Anzeige & Bewegung
SettingsTextSize = Textgröße
HandOrderDraw = Zugfolge
HandOrderType = Typ
HandOrderColor = Farbe
CentralRegister = Registrieren
CentralSignInFailed = Anmeldung oder Wiederherstellung fehlgeschlagen. Bitte prüfe deine Zugangsdaten und die Verbindung.
CentralAdmissionRefused = Dieses Gateway hat deinen Account nicht eingelassen. Versuche es noch einmal oder wähle ein anderes Gateway.
CentralAdmissionUnavailable = Baylee Central oder dieses Gateway antwortet gerade nicht. Versuche es gleich noch einmal.
CentralSyncFailed = Account-Daten konnten nicht synchronisiert werden. Deine lokalen Änderungen bleiben erhalten. Bitte melde dich erneut an.
CentralSignOut = Abmelden
GatewayHintCentral = Wähle ein Gateway für deine Spiele. Dein Account wird zentral verwaltet.
ShellQuit = Beenden
PickerAllLanguages = Alle Sprachen
PickerForceFinish = Foil / Etched erzwingen
PickerHint = Shift halten: Rückseite · ← → Artwork wechseln
PickerSetSearch = Set · Kürzel oder Name suchen

# Table status and device display switches.
SeatEliminated = Du bist ausgeschieden · Der Tisch spielt weiter
CardViewText = Kartenansicht: Text
CardViewArt = Kartenansicht: Bild

# Baylees lokaler Erinnerungsort und Fotoalbum.
MemorialOpen = Baylees Erinnerungen öffnen
MemorialInvitation = Baylee · Für immer geliebt
MemorialDedication = Diese Welt ist einer kleinen Katze gewidmet, die unendlich geliebt wurde. Schlaf friedlich im Sonnenschein, Baylee. · 26. Oktober 2026
MemorialPrevious = Zurück
MemorialNext = Weiter

# Baylee’s story, approved by her family on 27 October 2026.
MemorialStoryTitle = Für Baylee. Für immer im Sonnenlicht.
MemorialTogether = Bei uns · 17. November 2025 – 26. Oktober 2026
MemorialChapters = Ihre Geschichte
MemorialChapterPrevious = Vorheriges Kapitel
MemorialChapterNext = Nächstes Kapitel
MemorialPhotos = Unsere Erinnerungen
MemorialRead = Zum Lesen scrollen

MemorialChapter1Title = Ein Zuhause für Baylee
MemorialChapter1Body =
    Am 17. November 2025 kam Baylee zu uns nach Hause.

    Meine Frau und ich hatten sie aus dem Tierheim in Krefeld geholt. Ihr Alter wurde auf ungefähr dreizehn Jahre geschätzt. Sie hatte bösartige Mammatumoren, und der Krebs hatte bereits Metastasen in ihrer Leber gebildet. Baylee war eine Palliativkatze. Wir wussten, dass unsere gemeinsame Zeit begrenzt sein würde. Sie sollte bei uns ein Zuhause haben, in dem sie geliebt wurde.

    Wie schnell sie dieses Zuhause für sich beanspruchen würde, zeigte sie uns gleich selbst.

    Schon am ersten Tag schlich sie sich auf meinen Schoß, während ich arbeitete. Und in ihrer ersten Nacht riss sie ein Loch in einen Beutel Katzenfutter, den ich eigentlich für die Katzen meiner Eltern bestellt hatte, und bediente sich daraus. Natürlich hatte sie ihr eigenes Futter bekommen und war am Abend gut gefüttert worden. Aber Baylee hatte offenbar beschlossen, dass dieser Vorrat trotzdem eine nähere Untersuchung verdiente.

    Die kleine Maus hatte einen erstaunlichen Appetit – und unglaublich viel Energie.

MemorialChapter2Title = Vertrauen wächst
MemorialChapter2Body =
    Weil uns auffiel, dass sie sehr viel Wasser trank, gingen wir mit ihr zum Tierarzt. Eine Blutuntersuchung zeigte eine Erkrankung der Schilddrüse, die auch ihren großen Hunger und ihre lebhafte Art erklärte. Sie bekam Schilddrüsenmedikamente und vorübergehend ein Antibiotikum, weil ihre Entzündungswerte erhöht waren.

    Als sie sich plötzlich überall rieb, viel maunzte und ungewöhnlich verschmust und anhänglich wurde, machten wir uns zunächst Sorgen, dass sie eines der neuen Medikamente nicht vertrug. Bei der erneuten Untersuchung stellte sich jedoch heraus: Unsere kleine Mausi war rollig. Sie war also nicht kastriert worden.

    Auch diese Zeit standen wir gemeinsam durch. Baylee vertraute uns immer mehr, und wir schlossen uns gegenseitig immer tiefer ins Herz.

MemorialChapter3Title = Unsere kleine Prinzessin
MemorialChapter3Body =
    Ich erinnere mich noch genau daran, wie sehr sie sich über ihren Kratzbaum freute. Sie setzte sich sofort ganz oben auf den Sitz und schaute zufrieden in die Wohnung. Erstaunlicherweise benutzte sie ausgerechnet diesen Platz danach nie wieder. Warum, blieb ihr Geheimnis.

    Andere Plätze ließ sie dafür kaum aus: meinen Schoß, meine Beine und unser Bett. Dort schlief sie meistens auf mir oder auf meiner Frau. Am liebsten schaffte sie es, auf uns beiden gleichzeitig zu liegen.

    Mit erhobenem Schwanz stolzierte sie durch die Wohnung, als wüsste sie ganz genau, dass sie hier die Prinzessin war. Sie hatte Temperament und konnte deutlich zeigen, wo ihre Grenzen lagen. Sie durfte bei uns ganz sie selbst sein. Auch mit ihren Eigenheiten, ihren Forderungen und ihrem kleinen Dickkopf wurde sie geliebt.

    Noch nie hatte ich zu einem Tier eine so tiefe Beziehung aufgebaut. Baylee wuchs meiner Frau und mir sehr tief ins Herz.

MemorialChapter4Title = Sonnenstunden
MemorialChapter4Body =
    Als es draußen wärmer wurde, entdeckte sie den Balkon für sich. Sie liebte es, die ersten Sonnenstrahlen des Tages in ihrem Fell zu spüren. Bald verbrachte sie dort beinahe den ganzen Tag.

    Besonders die Tauben und Gartenvögel hatten es ihr angetan. Sie beobachtete sie aufmerksam, lag ihnen auf der Lauer und versuchte immer wieder, sie zu erschrecken. Zwischen Sonnenbaden und Vogelbeobachtung hatte unsere kleine Prinzessin einen gut gefüllten Tagesplan.

MemorialChapter5Title = Ihr kleiner Dickkopf
MemorialChapter5Body =
    Währenddessen schritt ihre Krankheit weiter voran.

    Der Tumor entzündete sich, und Baylee leckte die betroffene Stelle immer wieder auf. Beim Tierarzt bekam sie ihren ersten Body, einen roten. Von da an musste sie täglich einen tragen, damit sie die Wunde nicht weiter verletzte.

    An das Tragen gewöhnte sie sich schnell. Das Anziehen konnte sie allerdings bis zum letzten Tag nicht leiden. Selbst mit einer Schale Futter ließ sie sich dann nur bedingt hervorlocken. So groß ihr Appetit auch war: Ihre Meinung zum Body blieb eindeutig.

    Die Wunde wurde schlimmer. Sie eiterte, begann irgendwann zu bluten und roch unangenehm. Gleichzeitig zeigte Baylee uns weiterhin, wie viel Freude sie an ihrem Alltag hatte. Sie spielte, fraß, erkundete ihre Umgebung und kletterte auf ihr Kratzbrett und auf die Schränke.

    Manchmal lag sie stundenlang auf der Bettkante neben uns und wartete darauf, dass wir endlich aufwachten und ihr Frühstück machten. Wenn ihr das zu lange dauerte, kletterte sie kurzerhand über uns hinweg. Unsere Gesichter waren dabei kein Hindernis.

    Beim Essen hatte sie genaue Vorstellungen. Geschmacklich gehörte sie eher zur „Fraktion Tiefkühlpizza“: Hochwertiges Katzenfutter konnte sie nach einer Weile nicht mehr begeistern, und Abwechslung war Pflicht. Zweimal hintereinander dasselbe Futter kam für sie nicht infrage. Huhn mit Leber, alles mit Käse, Thunfisch oder Lachs – damit konnte man ihr eine Freude machen.

MemorialChapter6Title = Mit erhobenem Schwanz
MemorialChapter6Body =
    Der Tumor wurde größer und nässte zunehmend. Baylee hatte sichtbar Schmerzen. Als diese nachließen, war sie wieder unsere kleine Katze, die mit erhobenem Schwanz durch die Räume zog und ihre Menschen für sich beanspruchte.

    Wir sahen, dass ihre Kräfte langsam weniger wurden. Doch ihr Appetit, ihre Neugier, ihre verschmuste Art und ihr lautes Schnurren waren noch da.

MemorialChapter7Title = Abschied nehmen
MemorialChapter7Body =
    Am Freitagabend, dem 23. Oktober 2026, bekam sie Symptome, die zunächst wie eine Erkältung wirkten. Ihre Nase lief, und sie atmete tief und angestrengt, als müsse sie um Luft ringen.

    Am Samstag wirkte sie wieder lebhafter. Die auffällige Atmung und der Schnupfen blieben, aber sie zeigte noch einmal die Energie und Lebensfreude, die wir von ihr kannten.

    Der Sonntagmorgen war schwer. Ihre Augen tränten, sie atmete mühsam und hatte Schmerzen. Ich gab ihr Schmerzmittel. Nach ungefähr einer Stunde ging es ihr wieder besser, doch ihre Atmung blieb verändert. Für uns war klar, dass wir mit ihr zum Tierarzt mussten.

    Am Montagmorgen verschlechterte sich ihr Zustand erneut. Zum Glück hatte meine Frau an diesem Tag frei. Wir riefen in der Praxis an, bekamen einen Termin und fuhren mit Baylee dorthin.

    Die Röntgenaufnahme zeigte, wie weit sich der Krebs inzwischen ausgebreitet hatte. Uns wurde erklärt, dass ihr nur noch ungefähr ein Drittel ihrer Lunge zum Atmen zur Verfügung stand. Sie weiterleben zu lassen hätte bedeutet, dass sie immer weniger Luft bekommen würde.

    Wir mussten Abschied nehmen.

    Am Montag, dem 26. Oktober 2026, gegen zwölf Uhr wurde unsere liebste Baylee eingeschläfert.

MemorialChapter8Title = Für immer im Sonnenlicht
MemorialChapter8Body =
    Sie war knapp ein Jahr bei uns. In dieser Zeit war sie ein Teil unserer Familie geworden und eine sehr enge Freundin. Sie gehörte zu unseren Arbeitstagen, zu unseren Nächten, zum Aufwachen am Morgen. Zu den Sonnenstunden auf dem Balkon und zu den kleinen Gewohnheiten, aus denen ein gemeinsames Leben besteht.

    Jetzt fehlt sie in all diesen Momenten.

    Die Leere ist noch frisch und tief. Uns fehlen ihr Schnurren, ihr Gewicht auf unseren Beinen, ihr erhobener Schwanz und ihre selbstverständliche Erwartung, dass wir uns endlich um ihr Frühstück kümmern.

    Wenn es etwas nach diesem Leben gibt, was auch immer es sein mag, dann wünsche ich mir, dieser Seele eines Tages wiederzubegegnen.

    Bis dahin tragen wir unser kleines Mäuschen für immer im Herzen.

    Deshalb ist dieses Hobbyprojekt Baylee gewidmet. Ihrem Temperament, ihrer Nähe, ihrer Freude an der Sonne und den Vögeln. Und der Liebe, die in unserer gemeinsamen Zeit gewachsen ist.

    Hier darf sie friedlich auf ihrer Wolke schlafen, im warmen Sonnenlicht, umgeben von Blumen, Tauben und Gartenvögeln.

    Ruhe in Frieden, meine liebste Baylee.

MemorialFirstChapter = Du bist am Anfang ihrer Geschichte.
MemorialLastChapter = Du bist am Ende ihrer Geschichte.

MemorialPhotoOpen = Foto groß ansehen
MemorialZoomIn = Vergrößern
MemorialZoomOut = Verkleinern
MemorialFit = Einpassen
MemorialZoomMinimum = Das Foto ist vollständig sichtbar.
MemorialZoomMaximum = Maximale Vergrößerung erreicht.
RowCardFill = Kartenbilder im Hintergrund
HelpCardFill = Lädt die Bilder aller Karten direkt von Scryfall, die spielbaren zuerst, damit Deckbau und Tisch sie sofort zeigen. Scryfall sieht dabei die Adresse dieses Geräts, wie bei jedem Bild. Ruht während einer Partie. Aus behält, was schon da ist.
RowCardFillPace = Downloadtempo
HelpCardFillPace = Wie viele Bilder gleichzeitig geladen werden: Gemächlich 1, Gleichmäßig 2, Zügig 3. Ein Bild, das du gerade ansiehst, geht immer vor.
CardFillPaceGentle = Gemächlich
CardFillPaceSteady = Gleichmäßig
CardFillPaceBrisk = Zügig
RowCardFillReach = Welche Bilder
HelpCardFillReach = Vorschaubilder sind für den ganzen Pool etwa 370 MB und machen die Listen schnell. Große Bilder kommen mit etwa 2,6 GB dazu und machen die Vorschau schnell; eine Grenze von 2 GB reicht für die der spielbaren Karten.
CardFillReachThumbnails = Vorschaubilder
CardFillReachEverything = Auch große
RowCardFillBudget = Größe des Caches
HelpCardFillBudget = Der Download im Hintergrund hält bei dieser Größe an, und sobald weniger als 2 GB auf der Festplatte frei sind. Bilder, die du öffnest, werden trotzdem behalten.
CardFillBudget = { $size } GB
CardFillPause = Anhalten
CardFillResume = Fortsetzen
CardFillTryAgain = Erneut versuchen
CardFillEmpty = Cache leeren
CardFillEmptyAsk = Das löscht alle Kartenbilder auf diesem Gerät. Sie werden neu geladen, wenn sie gebraucht werden.
CardFillEmptySure = Ja, alle löschen
CardFillStatusOff = Aus
CardFillStatusPaused = Angehalten
CardFillStatusMatch = Ruht während einer Partie
CardFillStatusChecking = Prüft, was schon da ist
CardFillStatusRunning = Lädt
CardFillStatusCooling = Der Server braucht eine Pause, weiter in { $time }
CardFillStatusFinished = Alle Bilder sind da
CardFillStopNoCache = Angehalten: Dieses Gerät hat keinen Cache-Ordner
CardFillStopCannotWrite = Angehalten: In den Cache-Ordner kann nicht geschrieben werden
CardFillStopBudget = Angehalten: Die Größengrenze ist erreicht
CardFillStopDisk = Angehalten: Weniger als 2 GB auf der Festplatte frei
CardFillStopUnreachable = Angehalten: Der Bildserver ist nicht erreichbar
CardFillStopBusy = Angehalten: Der Bildserver blieb zu beschäftigt
CardFillStopServer = Angehalten: Der Bildserver scheitert immer wieder ({ $code })
CardFillStopRefused = Angehalten: Der Bildserver hat abgelehnt ({ $code })
CardFillCards = { $done } von { $total } Karten
CardFillRoundThumbnails = Vorschaubilder, Runde { $round } von { $rounds }
CardFillRoundLarge = große Bilder, Runde { $round } von { $rounds }
CardFillMissing = { $count ->
        [one] ein Bild, das der Server nicht hat
       *[other] { $count } Bilder, die der Server nicht hat
    }
CardFillDownloaded = { $size } geladen
CardFillHours = { $hours } h { $minutes } min
CardFillMinutes = { $minutes } min
CardFillSeconds = { $seconds } s
CardFillElapsed = bisher { $time }
CardFillLeft = noch etwa { $time }
CardFillCache = Cache: { $used } von { $budget }
CardFillIndicator = Kartenbilder: { $status } · { $detail }
CheckFormat = Format
CheckNoFormat = Kein Format
CheckList = Bannliste
CheckNoList = Die des Formats
CheckFree = Kein Format gewählt, also wird nichts geprüft.
CheckLegal = Legal für { $name }
CheckIllegal =
    { $count ->
        [one] Nicht legal für { $name }: ein Problem
       *[other] Nicht legal für { $name }: { $count } Probleme
    }
CheckUnknown = Ob das für { $name } legal ist, lässt sich nicht sagen
CheckCountAtLeast =
    { $have } { $have ->
        [one] Karte
       *[other] Karten
    }, mindestens { $need }
CheckCountExactly =
    { $have } von { $need } { $need ->
        [one] Karte
       *[other] Karten
    }
CheckCount =
    { $have } { $have ->
        [one] Karte
       *[other] Karten
    }
CheckWaitsForPool = Die Prüfung wartet auf den Kartenpool.
CheckNoStatuses = Bann, Beschränkung und welche Karten das Format kennt, konnten nicht geprüft werden: Dafür braucht es die Kartentabelle des Gateways.
CheckNoShape = Deckgröße, Kopien und Anführer dieses Formats werden hier nicht geprüft.
CheckCardsUnknown =
    { $count ->
        [one] Eine Karte konnte nicht geprüft werden: Die Tabelle sagt zu ihr in diesem Format nichts.
       *[other] { $count } Karten konnten nicht geprüft werden: Die Tabelle sagt zu ihnen in diesem Format nichts.
    }
CheckUnscripted =
    { $count ->
        [one] Eine Karte hat kein Skript: Sie ist erlaubt und bewirkt im Spiel nichts.
       *[other] { $count } Karten haben kein Skript: Sie sind erlaubt und bewirken im Spiel nichts.
    }
ProblemUnknownCard = { $card } kennt dieser Build nicht.
ProblemTooFew = { $have } Karten im Deck; es braucht mindestens { $need }.
ProblemWrongSize = { $have } Karten im Deck; es braucht genau { $need }.
ProblemTooManyCopies = { $card }: { $have } Kopien, höchstens { $limit } erlaubt.
ProblemSideboardTooBig = { $have } Karten im Sideboard; höchstens { $limit } erlaubt.
ProblemNoSideboard = { $have } Karten im Sideboard; dieses Format hat keines.
ProblemNoLeader = Das Deck hat keinen Commander.
ProblemLeaders = { $have } Commander; ein Deck hat einen oder zwei, die gemeinsam führen dürfen.
ProblemNotALeader = { $card } kann kein Commander sein.
ProblemCannotLeadTogether = { $card } und { $other } können kein Deck gemeinsam führen.
ProblemOutsideIdentity = { $card } liegt außerhalb der Farbidentität des Commanders.
ProblemLeadersNotTaken = Dieses Format hat keine Commander.
ProblemBanned = { $card } ist in { $format } gebannt.
ProblemRestricted = { $card } ist in { $format } beschränkt: eine Kopie, nicht { $have }.
ProblemNotLegal = { $card } ist in { $format } nicht legal.
ProblemListBanned = { $card } ist durch { $list } gebannt.
ProblemListRestricted = { $card } ist durch { $list } beschränkt: eine Kopie, nicht { $have }.
ProblemListBannedAsCommander = { $card } darf unter { $list } kein Deck führen.
BadgeBanned = Gebannt
BadgeRestricted = Beschränkt
BadgeNotLegal = Nicht legal
BadgeTooMany = Zu viele
BadgeOffColour = Falsche Farbe
BadgeNoLeader = Kein Anführer
CheckOpen = Format und Liste
CheckTitle = Woran dieses Deck gemessen wird
CheckMore =
    { $count ->
        [one] und eins mehr
       *[other] und { $count } mehr
    }
RefusedNote = Die Liste { $list } weist dieses Deck ab.
RefusedTitle = Dieses Deck hält sich nicht an { $list }
ListNone = Keine
ListNew = Neue Liste
ListCopy = Kopieren
ListEdit = Bearbeiten
ListRead = Ansehen
ListDelete = Liste löschen
ListSave = Liste speichern
ListNameLabel = Name
ListSearchLabel = Karte suchen
ListOfficial = Offiziell
ListEmpty = Keine Karten auf dieser Liste.
ListStatusBanned = Gebannt
ListStatusRestricted = Beschränkt: eine Kopie
ListStatusBannedAsCommander = Als Commander gebannt
ListTitle = Bannliste
ListTitleOfficial = Offizielle Liste
ListCopyName = Kopie von { $name }
ListNewName = Meine Liste
RoomRulesList = Bannliste: { $list }
RoomRulesNoList = Keine Bannliste · Alle Decks sind erlaubt
RoomRulesOwnList = Bannliste: die des Gastgebers
RoomRulesFrozen = Für dieses Spiel auf Version { $version } festgelegt
RoomRulesChoose = Bannliste…
RoomRulesRead = Liste ansehen
RoomListTitle = Woran dieser Tisch ein Deck misst
DeckTileIllegal = Nicht legal
ListNeedsGateway = Bannlisten liegen auf einem Gateway; melde dich bei einem an.
FilterKeyList = Auf Bannliste
FilterNoLists = Bannlisten kommen vom Gateway, und hier sind keine. Die Liste bleibt leer, solange eine solche Bedingung steht.
BuildSyntaxList = auf dieser Bannliste

# Central login and gateway list controls.
CentralSigningIn = Anmeldung bei Baylee Central …
GatewayConnecting = Verbindung zum Gateway wird hergestellt …
CentralWebsite = baylee.app
CentralWebsiteHint = baylee.app im Browser öffnen
CentralRegisterDirect = Konto erstellen
CentralRegisterHint = Erstelle dein Baylee-Konto unter baylee.app/register
CentralWithoutAccount = Ohne Konto weiter
CentralWithoutAccountHint = Zeigt die auf diesem Gerät gespeicherten Gateways. Manche nehmen Gäste, manche haben eigene Konten.
CentralSignInInstead = Mit Konto anmelden
GatewaySearchPlaceholder = Gateways nach Name, Adresse oder Version suchen…
GatewayGroupCompatible = Online · Kompatibel
GatewayGroupIncompatible = Online · Version inkompatibel
GatewayGroupOffline = Offline
GatewayFilterAll = Alle
GatewayFilterCompatible = Kompatibel
GatewayFilterIncompatible = Inkompatibel
GatewayFilterOffline = Offline
GatewaySortLastUsed = Sortierung: Zuletzt genutzt
GatewaySortName = Sortierung: Name
GatewaySortAddress = Sortierung: Adresse
GatewaySortVersion = Sortierung: Version
GatewayRefresh = Gateways aktualisieren
GatewayOfficialBadge = Offiziell
GatewayLastUsedBadge = Zuletzt genutzt
GatewayCompatibleShort = Kompatibel
GatewayIncompatibleShort = Inkompatibel
GatewayEmptyGroup = Keine Gateways in dieser Gruppe.
GatewayNoMatches = Keine Gateways entsprechen deiner Suche oder deinem Filter.
GatewayClearSearch = Alle Gateways anzeigen

SortDirAscHint = Reihenfolge: Aufsteigend (Asc)
SortDirDescHint = Reihenfolge: Absteigend (Desc)
SortDirUnsetHint = Reihenfolge: Standard (Unset)
DeckTierUnranked = Ungeprüft
DeckTierInitiate = Kupfer-Novize
DeckTierApprentice = Eisen-Lehrling
DeckTierAdept = Bronze-Adept
DeckTierVanguard = Silber-Vorhut
DeckTierTactician = Smaragd-Stratege
DeckTierChampion = Saphir-Champion
DeckTierMaster = Gold-Meister
DeckTierGrandmaster = Rubin-Großmeister
DeckTierArchmage = Amethyst-Erzmagier
DeckTierMythic = Mythischer Funke
DeckTierTranscendent = Äther-Ewiger
DeckTierTooltipNext = Deck-Rang Stufe { $level }/11: { $title }{"\u000A"}{ $games } Spiele · { $wins } Siege ({ $rate }% Siegrate){"\u000A"}Nächster Rahmen ({ $next }): ab { $next_games } Spielen & { $next_wins } Siegen
DeckTierTooltipMax = Deck-Rang Stufe { $level }/11: { $title } (Höchste Stufe!){"\u000A"}{ $games } Spiele · { $wins } Siege ({ $rate }% Siegrate)
BuildCardFavDeckChip = ★ Deck-Favorit
BuildCardFavGlobalChip = ★ Allgemeiner Favorit
BuildCardFavDeckItem = Favorit (dieses Deck)
BuildCardFavGlobalItem = Favorit (allgemein)
BuildFavGlobalShort = Allg.
HeaderNotifications = Benachrichtigungen
HeaderContacts = Kontakte
BuildFavDeckTip = Nur Favoriten dieses Decks anzeigen
BuildFavGlobalChip = ★ Allgemein
BuildFavGlobalTip = Nur allgemeine Karten-Favoriten anzeigen
BuildGroupByType = Nach Typ
BuildViewList = Listenansicht
BuildViewGrid = Rasteransicht
BuildViewCompact = Kompaktansicht
BuildSortCriterionTip = Sortierkriterium wählen
BuildSortDirAscTip = Sortierung: Aufsteigend (klicken für Absteigend)
BuildSortDirDescTip = Sortierung: Absteigend (klicken für Zurücksetzen)
BuildSortDirUnsetTip = Sortierung: Standardreihenfolge (klicken für Aufsteigend)
BuildVariantsTitle = Format-Varianten dieses Decks
BuildVariantSave = + Stand als { $format }-Variante sichern
BuildVariantsNote = Speichere angepasste Kartenlisten dieses Decks für mehrere Formate gleichzeitig. Jede Variante wird gegen ihr Format und ihre Bannliste validiert.
BuildVariantLegal = Gültig
BuildVariantIssues =
    { $count } { $count ->
        [one] Problem
       *[other] Probleme
    }
BuildVariantUnchecked = Ungeprüft
BuildVariantActivate = Aktivieren
BuildStatAvgMana = Ø MANABETRAG
BuildStatManaSub = Σ { $total } Mana · { $spells } Zauber
BuildStatLandShare = LÄNDER-ANTEIL
BuildStatInstantSpeed = SPONTAN-TEMPO
BuildStatLegendary =
    { $count } { $count ->
        [one] legendäre Karte
       *[other] legendäre Karten
    }
BuildStatRecord = BILANZ & RANG
BuildStatNoGames = 0 Spiele
BuildStatRecordLine = { $wins }S / { $games }Sp ({ $percent }%)
BuildStatTierLine = Stufe { $level }/11 · { $title }
BuildPipsVsSources = Symbole in Kosten vs. Mana-Quellen
BuildPipsDetail =
    { $pips } { $pips ->
        [one] Pip
       *[other] Pips
    } · { $sources } { $sources ->
        [one] Quelle
       *[other] Quellen
    }
BuildRarityDistribution = Seltenheits-Verteilung
BuildOddsHead = Starthand-Chancen (7 Karten) & Simulator
BuildOddsText = ≥ 2 Länder: { $two_plus }% · 2–4 Länder: { $two_to_four }% · Spielzug MV ≤ 2: { $early }%
BuildHandSummary =
    Gezogene Hand: { $lands } { $lands ->
        [one] Land
       *[other] Länder
    } · { $spells } { $spells ->
        [one] Nichtland
       *[other] Nichtländer
    }
CardFillTileCards = Bilder im Cache
CardFillTileSpeed = Geschwindigkeit
CardFillTileDownloaded = In diesem Lauf geladen
CardFillTileActive = Aktive Zeit
CardFillTileMissing = Fehlende Bilder
CardFillPanelTitle = Kartenbilder
CardFillSpeedChart = Downloadtempo der letzten 24 Sekunden
# Arguments: value
CardFillChartPeak = Spitze { $value }
CardFillChartNow = Jetzt
CardFillPanelActions = Klick auf das Downloadsymbol für Optionen
CardFillTileRemaining = Restzeit (gesch.)
PlayFormatHighlander = Highlander
DecksAllFormats = Alle Formate
DecksViewGallery = Kachel-Ansicht
DecksViewList = Listen-Ansicht
DecksViewCompactGrid = Kompakt-Raster
DecksViewCardGrid = Karten-Raster
DecksViewCompact = Kompakt-Ansicht
DecksFavouritesFilter = Favoriten
DecksPlayableFilter = 100% spielbar
DecksResetFilters = Filter zurücksetzen
DecksShownOfMine = { $shown } von { $total } Decks
DecksTemplatesTotal = { $total } Vorlagen
DecksShownOfTemplates = { $shown } von { $total } Vorlagen
DecksVariantsBadge = +{ $count } Formate
DecksRankStep = Stufe { $level }/11
DecksStreak = Serie { $count }
DecksStatsLine = { $wins } S / { $games } Sp. ({ $rate }%){ $streak }
DecksNoGamesYet = Noch keine Spiele gespielt
DecksNoneMatchFilters = Keine Decks entsprechen den aktiven Filtern.
DecksNoTemplatesMatchFilters = Keine Vorlagen entsprechen den aktiven Filtern.
DecksEmptySubtitle = Erstelle dein erstes eigenes Deck im Deckbuilder, importiere eine bestehende Liste oder starte direkt mit einer fertigen Vorlage.
MoreActions = Weitere Aktionen
DecksSectionCreatures = Kreaturen
DecksSectionSpells = Zaubersprüche
DecksSectionArtifacts = Artefakte
DecksSectionEnchantments = Verzauberungen
DecksSectionLands = Länder
DecksSectionOther = Weitere Karten
DecksGroupByType = Nach Typ gruppieren
FrontAuthTitle = Baylee Authentifizierung
FrontChangelogHint = Versionshinweise (Changelog) öffnen
CommunityWhatsAppAbout = Tritt der deutschen & internationalen WhatsApp-Community bei, um Mitspieler zu finden und dich auszutauschen.
CommunityWhatsAppOpen = In WhatsApp / Browser öffnen
CommunityDiscordAbout = Unser Discord-Server für Turniere, Deckbau, Sprach-Kanäle, Bug-Reports und direkte Entwickler-Updates.
CommunityDiscordOpen = Discord im Browser öffnen
CommunitySourceAbout = Der vollständige Quellcode dieses Clients und Gateways (AGPL-3.0-or-later) auf GitHub.
CommunitySourceOpen = Repository im Browser öffnen
CommunityWebsiteAbout = Die zentrale Webseite für deinen Baylee-Account, Downloads, Versionshinweise und Community-Gateways.
CommunityWebsiteOpen = baylee.app im Browser öffnen
DonateButton = Baylee unterstützen
DonateCovered = { $have } von { $goal } im Monat
DonateTitle = Baylee am Laufen halten
DonateNav = Baylee unterstützen
DonateLead = Baylee ist kostenlos und bleibt es: keine Bezahlschranke, keine bezahlten Funktionen, keine Werbung. Es entsteht in der Freizeit und kostet trotzdem jeden Monat Geld. Wenn es dir gefällt, kannst du helfen, das zu tragen.
DonateGoalTitle = Das Monatsziel
DonateGoalAmount = etwa { $amount } im Monat
DonatePercent = { $percent } % gedeckt
DonateSupporters = Unterstützende: { $count }.
DonateMissing = Noch nicht mitgezählt: { $platforms }.
DonateFirst = Noch gibt es keine regelmäßige Spende. Deine wäre die erste.
DonateNoFigures = Die Plattformen haben uns noch keine Zahl genannt.
DonateCostsTitle = Wofür es ist
DonateCostAi = KI-Assistenten
DonateCostServers = Server
DonateCostFees = Gebühren
DonateCostArt = Bilder, Video und Musik
DonateCostTools = Entwicklungswerkzeuge
DonateWaysTitle = Drei Wege zu spenden
DonateWaysLead = Alle drei führen zum Entwickler von Baylee, AceVik, der diese Kosten bezahlt. Nimm den, der dir liegt.
DonateGitHubLead = Monatlich oder einmalig, mit deinem GitHub-Account.
DonateLiberapayLead = Eine regelmäßige Spende, per Karte oder PayPal. Liberapay wird von einem gemeinnützigen Verein betrieben.
DonateKofiLead = Ein einmaliges Trinkgeld, ohne Account, per Karte oder PayPal.
DonateOpen = { $platform } öffnen
DonateNothing = Eine Spende kauft nichts, und das ist Absicht: keine Funktion, keinen Vorteil im Spiel, keinen früheren Zugang, kein Abzeichen und keinen Namen auf einer Liste. Sie ist ein Geschenk an eine Privatperson und steuerlich nicht absetzbar.
DonatePrivacy = Bezahlt wird auf der Plattform, die du wählst. Baylee nimmt keine Zahlung an und erfährt nicht, wer gespendet hat.
DonateCornerTagline = 100 % kostenlos · Ziel { $goal }/Monat
DonateMilestonesTitle = Kostendeckungs-Meilensteine
DonateMilestoneServers = Server & Hosting
DonateMilestoneOps = Infrastruktur & Werkzeuge
DonateMilestoneFull = Volles Monatsziel
DonateMilestoneReached = Gedeckt
DonateMilestoneLeft = noch { $amount }
DonateCopyLink = Link kopieren
DonateCopied = Kopiert
DonateRefresh = Zahlen aktualisieren
DonatePlatformMonth = { $amount }/Monat
GatewayNoneSaved = Noch kein Community-Gateway gespeichert
GatewayNoneSavedHint = Füge unten eine Gateway-Adresse hinzu, um dich zu verbinden und online zu spielen.
CreateTemplateCommander = Legendärer Kommandeur
CreateTemplateDuel = Klassisches Duell
CreateTemplateFiveLand = 5 Standardländer im Spiel
CreateTemplateMixed = Alle Deck-Formate frei
CreateAccess = Zugang
CreateLife = Start-LeP
CreateMulligans = Freie Mulligans
CreateLoops = Schleifen
TableLifeRange = Gib 1 bis 999 Lebenspunkte ein.
TableMulliganRange = Gib 0 bis 7 freie Mulligans ein.
TableTimeFormat = 77 s, 1:17 oder 1 min 17 s · 0 für ein Spiel ohne Uhr
TablePerDecision = je Entscheidung
TableTimeRange = Gib 10 Sekunden bis 60 Minuten ein, z. B. 1:17. Mit 0 spielst du ohne Uhr.
TableLoopsOff = Aus
TableLoopsBreak = Schleife unterbrechen
TableLoopsDraw = Unentschieden
TableLoopsOffHint = Keine automatische Schleifenerkennung. Ihr könnt weiterhin ein Unentschieden vereinbaren.
TableLoopsBreakHint = Hausregel: Eine erkannte Endlosschleife wird einmal ausgeführt und dann unterbrochen.
TableLoopsDrawHint = Eine erkannte zwingende Endlosschleife beendet die Partie unentschieden.
ReplaysSortNewest = Neueste
ReplaysSortLongest = Längste Dauer
ReplaysSortMostTurns = Meiste Züge
ReplaysFilterAll = Alle Tische
ReplaysFilterDuel = 1v1 Duell
ReplaysFilterMultiplayer = Mehrspieler (3+)
ReplaysKpiRecorded = Aufgezeichnete Partien
ReplaysKpiRecordedSub = { $local } lokal · { $online } online
ReplaysKpiRecord = Siegbilanz & Quote
ReplaysKpiRecordValue = { $wins } S – { $losses } N ({ $rate }%)
ReplaysKpiStreaks = Beste Serie: { $best } · Aktuell: { $current }
ReplaysKpiPace = Ø Spieldauer & Tempo
ReplaysKpiPaceValue = Ø { $minutes } Min. · Ø { $turns } Züge
ReplaysKpiRecordTurns = Rekord: { $turns } Züge ({ $minutes } Min.)
ReplaysKpiVerification = Engine-Verifikation
ReplaysKpiVerified = { $verified }/{ $total } Geprüft
ReplaysKpiAllHands = { $count }× Alle Hände offen
ReplaysNoneYet = Noch keine Spielaufzeichnungen vorhanden
ReplaysPerkTimeline = Zug-für-Zug Zeitachse
ReplaysPerkPerspectives = Alle Perspektiven & Hände
ReplaysPerkDeterministic = Deterministische Engine-Prüfung
ReplaysPlayNow = Jetzt spielen
ReplaysCount = { $shown } / { $total } Partien
ReplaysViewDetailed = Detail-Ansicht
ReplaysPlayers = { $count } Spieler
ReplaysExact = Exakt
TriggerOrderWins = Diese Reihenfolge gewinnt: Dein Gegner fällt zuerst.
TriggerOrderSurvives = Diese Reihenfolge verhindert deine Niederlage.
TriggerOrderRemembered = So hast du diese zuletzt sortiert.
TriggerOrderCountedLater = Erst entsteht, was danach gezählt wird.
TriggerOrderShuffleFirst = Erst mischen, dann die obersten Karten ansehen.
TriggerOrderLookFirst = Erst die obersten Karten ansehen, dann ziehen.
TriggerOrderInformFirst = Erst mehr sehen, dann entscheiden.
TriggerOrderSourceStays = Die Karte bleibt, bis ihre anderen Trigger erledigt sind.
TriggerOrderRemovalFirst = Erst entfernen, dann verstärken.
TriggerOrderOpponentFirst = Dein Gegner wird vor dir getroffen.
TriggerOrderGainFirst = Erst Leben gewinnen, dann verlieren.
TriggerOrderNoOpinion = Hier ist keine Reihenfolge klar besser.
RowTriggerOrder = Trigger sortieren
HelpTriggerOrder = Lösen mehrere deiner Trigger gleichzeitig aus, schlägt der Client eine Reihenfolge vor und merkt sich die Paare, die du umdrehst.
TriggerOrderAccept = Ohne Rückfrage übernehmen
TriggerOrderAcceptDetail = Übernimmt deine gemerkte Reihenfolge von selbst, wenn jedes Paar darin bekannt ist.
TriggerOrderNothingKept = Noch nichts gemerkt
TriggerOrderKept = Gemerkte Paare: { $count }
TriggerOrderHow = Oben löst zuerst auf. Zeile ziehen, oder mit der Leertaste aufnehmen und mit den Pfeilen bewegen.
TriggerOrderChooseTarget = Ziel danach wählen
TriggerOrderChooseMode = Modus danach wählen
TriggerOrderOptional = Optional
TriggerOrderMark = Gemerkt
TriggerOrderAbout = Zu { $about }
TriggerOrderMoveUp = Früher auflösen
TriggerOrderMoveDown = Später auflösen
TriggerOrderResolvesFirst = Löst zuerst auf
TriggerOrderResolvesLast = Löst zuletzt auf
TriggerOrderSplit = Einzeln sortieren
TriggerOrderJoin = Zusammenfassen
DecksTotal = { $count ->
        [one] { $count } Deck
       *[other] { $count } Decks
    }
HistoryBackToVersion = Zurück auf Version { $version }
HandShareWithTeammate = Hand dauerhaft mit { $player } teilen
HandShareOnceWithTeammate = Aktuelle Hand { $player } einmalig zeigen
HandStopSharingWithTeammate = Hand nicht mehr mit { $player } teilen
HandRequestFromTeammate = { $player } um Handsicht bitten
HandDeclineRequestFromTeammate = Anfrage von { $player } ablehnen
HandRequestedByTeammate = { $player } möchte deine Hand sehen
HandSharingActiveWithTeammate = Hand wird mit { $player } geteilt
HandShareAllContinuous = Hand dauerhaft mit allen Teammitgliedern teilen
HandShareAllOnce = Aktuelle Hand allen Teammitgliedern einmalig zeigen

## Global Daily and Weekly challenges

# Global challenge interface.
ChallengeNav = Aufgaben

# Global challenge interface.
ChallengeIntro = Dieselbe Tages- und Wochenaufgabe für alle, auf jedem Gate. Dein Fortschritt gehört zu deinem Central-Konto.

# Global challenge interface.
ChallengeSignIn = Melde dich bei Baylee Central an, um globale Aufgaben zu spielen und Abzeichen zu sammeln.

# Global challenge interface.
ChallengeLoading = Aufgaben werden geladen …

# Global challenge interface.
ChallengeFailed = Der Vorgang konnte nicht bestätigt werden. Aktualisiere die Ansicht oder wähle erneut Spielen, um denselben Versuch aufzunehmen.
ChallengeHeldBy = Dein offener Versuch bei „{ $task }“ belegt diesen Platz. Öffne ihn, um ihn weiterzuspielen oder aufzugeben.
ChallengeHeldUnnamed = Ein offener Versuch einer anderen Aufgabe belegt diesen Platz. Öffne ihn, um ihn weiterzuspielen oder aufzugeben.
ChallengeHeldOpen = Offenen Versuch öffnen

# Global challenge interface.
ChallengeEmpty = Noch ist keine geprüfte Aufgabe verfügbar. Schau später wieder vorbei.

# Global challenge interface.
ChallengeDaily = Tagesaufgabe

# Global challenge interface.
ChallengeWeekly = Wochenaufgabe

# Global challenge interface.
ChallengeLive = Aktuell · mit Ranglistenwertung

# Global challenge interface.
ChallengeArchive = Archiv · Abschlüsse und Taktiker-Abzeichen zählen weiter

# Global challenge interface.
ChallengeWithdrawn = Zurückgezogen · kein neuer Start; erreichte Abschlüsse bleiben erhalten

# Global challenge interface.
# Arguments: start, end
ChallengeSchedule = { $start } — { $end } UTC

# Arguments: day, month, year, clock
ChallengeCalendarDate = { $day }. { $month } { $year } · { $clock }
CalendarJanuary = Jan.
CalendarFebruary = Feb.
CalendarMarch = März
CalendarApril = Apr.
CalendarMay = Mai
CalendarJune = Juni
CalendarJuly = Juli
CalendarAugust = Aug.
CalendarSeptember = Sept.
CalendarOctober = Okt.
CalendarNovember = Nov.
CalendarDecember = Dez.

ChallengeOpens = Beginn
ChallengeCloses = Ende
ChallengeLeftMinutes = noch { $minutes } Min.
ChallengeLeftHoursOnly = noch { $hours } Std.
ChallengeLeftHours = noch { $hours } Std. { $minutes } Min.
ChallengeLeftDaysOnly = noch { $days } T.
ChallengeLeftDays = noch { $days } T. { $hours } Std.
ChallengeStatStarts = Versuche
ChallengeStatTurns = Züge
ChallengeStatFailures = Fehlversuche
ChallengeStatBest = Bester Zug
ChallengeStatTime = Aktive Zeit
ChallengeStatFloors = Etappen
ChallengeStatDefeats = Niederlagen
ChallengeStatRank = Rang

# Global challenge interface.
# Arguments: turn, minutes
ChallengeTarget = Taktiker-Ziel: bis Spielzug { $turn } gewinnen. Plane etwa { $minutes } aktive Minuten ein.

# Global challenge interface.
ChallengeRules = Drei unabhängige Ranglisten: Fehlversuche vor dem ersten Sieg, wenigste Spielzüge und kürzeste aktive Entscheidungszeit. Hinweise schließen diese Aufgabe von den Ranglisten aus. Unterbrechungen schließen nur die Zeitwertung aus. Abzeichen verfallen nie und erfordern keine tägliche Serie.

# Global challenge interface.
ChallengePlay = Aufgabe spielen

# Global challenge interface.
ChallengeResume = Versuch fortsetzen

# Global challenge interface.
ChallengeActive = Deine laufenden Versuche

# Global challenge interface.
ChallengeLeaveTable = Verlasse deinen wartenden Tisch, bevor du eine Aufgabe startest.

# Global challenge interface.
ChallengeListed = Öffentliche Rangliste: an

# Global challenge interface.
ChallengePrivate = Öffentliche Rangliste: aus

# Global challenge interface.
ChallengeConsent = Schalte dies nur ein, wenn dein öffentlicher Name und deine Ergebnisse in den Ranglisten dieser Aufgabe erscheinen sollen. Du kannst sie jederzeit wieder verbergen.

# Global challenge interface.
ChallengeHint = Hinweis …

# Global challenge interface.
ChallengeHintConfirm = Hinweis aufdecken? Damit gilt diese Aufgabe für dein Konto dauerhaft als mit Hilfe gelöst, auch bei späteren Versuchen. Abschlüsse und Taktiker-Abzeichen bleiben möglich.

# Global challenge interface.
ChallengeAbandon = Versuch aufgeben …

# Global challenge interface.
ChallengeAbandonConfirm = Diesen Versuch aufgeben? Wenn das Spiel begonnen hat, zählt dies als Fehlversuch. Eine Verbindungsunterbrechung allein gibt den Versuch nicht auf.

# Global challenge interface.
ChallengeConfirm = Bestätigen

# Global challenge interface.
ChallengeCancel = Abbrechen

# Global challenge interface.
ChallengeDeck = Vorgegebenes Deck

# Global challenge interface.
# Arguments: starts, failures, best
ChallengePersonal = Starts: { $starts } · Fehlversuche: { $failures } · Bester Spielzug: { $best }

# Global challenge interface.
ChallengeCompleted = Abgeschlossen · dauerhafter Fortschritt erreicht

# Global challenge interface.
ChallengeAssisted = Mit Hilfe · der Abschluss zählt weiterhin

# Global challenge interface.
ChallengeBoards = Globale Ranglisten

# Global challenge interface.
ChallengeFirst = Erster Sieg

# Global challenge interface.
ChallengeTurns = Wenigste Züge

# Global challenge interface.
ChallengeTime = Kürzeste Zeit

# Global challenge interface.
ChallengeNoScores = Auf dieser Seite gibt es noch keine gültigen öffentlichen Ergebnisse.

# Global challenge interface.
# Arguments: rank, name, turn, failures, seconds
ChallengeStanding = { $rank }. { $name } · Zug { $turn } · Fehlversuche { $failures } · { $seconds } s

# Global challenge interface.
# Arguments: name
ChallengeYou = { $name } (du)

# Global challenge interface.
ChallengeOlder = Ältere Aufgaben

# Global challenge interface.
ChallengeNext = Nächste Seite

# Global challenge interface.
ChallengePrevious = Vorherige Seite

# Global challenge interface.
ChallengeBadges = Deine dauerhaften Abzeichen

# Global challenge interface.
ChallengeBadgeDaily = Tagesentdecker

# Global challenge interface.
ChallengeBadgeWeekly = Wochenabenteurer

# Global challenge interface.
ChallengeBadgeTactician = Taktiker

# Global challenge interface.
ChallengeBadgeFirst = Auf Anhieb

# Global challenge interface.
ChallengeBadgeRegular = Stammgast

# Global challenge interface.
ChallengeBadgeRules = Pro Aufgabe zählt ein Abschluss für ein Abzeichen. Stammgast: drei Tagessiege oder ein Wochensieg in einer UTC-Woche; die Wochen müssen nicht aufeinanderfolgen. Auf Anhieb erfordert einen aktuellen Sieg ohne Hinweise und ohne vorherigen Fehlversuch.

# Global challenge interface.
# Arguments: count, next
ChallengeBadgeProgress = { $count } erreicht · nächste Stufe bei { $next }

# Global challenge interface.
# Arguments: count
ChallengeBadgeMax = { $count } erreicht · höchste Stufe

# Global challenge interface.
ChallengeBronze = Bronze

# Global challenge interface.
ChallengeSilver = Silber

# Global challenge interface.
ChallengeGold = Gold

# Global challenge interface.
ChallengePlatinum = Platin

# Global challenge interface.
ChallengeObsidian = Obsidian

ChallengeHome = Deine nächste Herausforderung
TowerNav = Der grüne Turm
TowerLead = Fünf Duelle. Drei Leben. Ein Deck, das mit deinen Entscheidungen wächst.
TowerOpen = Aufstieg erkunden
TowerBegin = Expedition beginnen
TowerNext = Nächste Etappe betreten
TowerResume = Duell fortsetzen
TowerChoose = Diese Verbesserung schmieden
TowerRemove = Verlässt dein Deck
TowerAdd = Verstärkt dein Deck
TowerChooseLead = Sieg errungen. Wähle, wie dein Deck wächst.
TowerChoiceNotice = Diese Wahl gilt für die ganze Expedition. Prüfe alle drei Wege, bevor du bestätigst.
TowerAssault = Angriff
TowerPrecision = Präzision
TowerResolve = Standhaftigkeit
TowerLives = Verbleibende Leben
TowerRoute = Dein Aufstieg
TowerReady = Bereit für das nächste Duell
TowerPlaying = Ein Duell wartet auf deine Rückkehr
TowerChoosing = Wähle deine nächste Verbesserung
TowerConquered = Die Krone gehört dir
TowerExhausted = Diese Expedition ist beendet
TowerAbandoned = Expedition aufgegeben
TowerRestart = Neue Expedition wagen
TowerRetire = Expedition aufgeben
TowerRetireConfirm = Diese Expedition aufgeben? Ihr Weg endet hier. Errungene Abzeichen bleiben dir erhalten.
TowerRules = Du spielst jedes Duell selbst. Nach den ersten vier Siegen ersetzt du jeweils zwei Karten durch eine Verbesserung. Drei Niederlagen beenden die Expedition. Beim Wiederverbinden bleibt die Begegnung erhalten. Technisch ungültige Partien kosten kein Leben. Derselbe wöchentliche Turm gilt auf allen Gateways.
TowerPractice = Übungsaufstieg · dauerhafte Abzeichen wachsen weiter
TowerRanked = Aufstieg dieser Woche · zählt für die Ranglisten
TowerBoardAscent = Aufstieg
TowerBoardSprint = Makelloser Sprint
TowerRankingRules = Aufstieg: geschaffte Etappen, dann weniger Niederlagen, dann weniger Züge in gewonnenen Duellen. Sprint: aktive Bedenkzeit eines makellosen Gipfelsiegs ohne unterbrochenen Sieg. Nur dein bester gültiger Lauf zählt; gleiche Ergebnisse teilen sich einen Rang.
TowerRewards = Relikte des Aufstiegs
TowerPathfinder = Pfadfinder
TowerSummit = Hüter der Krone
TowerUnbroken = Ungebrochen
TowerEarnPathfinder = Gewinne unterschiedliche Etappen in wöchentlichen Türmen. Dieselbe Etappe in derselben Woche erneut zu gewinnen zählt nicht zusätzlich.
TowerEarnSummit = Erreiche den Gipfel in unterschiedlichen wöchentlichen Türmen. Deine Errungenschaften verfallen nie.
TowerEarnUnbroken = Erreiche den Gipfel in unterschiedlichen wöchentlichen Türmen, ohne ein Leben zu verlieren.
TowerNoSeason = Eine neue Expedition wird vorbereitet. Deine errungenen Relikte bleiben erhalten.
# Arguments: number, total
TowerFloor = Etappe { $number } von { $total }
# Arguments: copies, remove, add
TowerReplacement = Ersetze { $copies } × { $remove } durch { $copies } × { $add }
# Arguments: floors, losses, turns
TowerScore = { $floors } / 5 Etappen · { $losses } Niederlagen · { $turns } Züge
# Arguments: count
TowerLifeCount = { $count } / 3 Leben
ChallengeHomeLead = Eine Welt. Dieselbe Aufgabe für alle. Finde deinen eigenen Weg zum Sieg.
ChallengeExplore = Aufgabe entdecken
ChallengeMinutes = Etwa { $minutes } Min.
ChallengeTargetCompact = Taktiker-Ziel · Sieg bis Zug { $turn }
ChallengeTogether = Lust auf eine Partie mit anderen Spielern?
ChallengeMultiplayer = Mehrspieler
ChallengeConnection = Verbindung
ChallengeRulesToggle = Wertung & Belohnungen
ChallengeEarnDaily = Gewinne unterschiedliche Tagesaufgaben. Auch Siege im Archiv zählen.
ChallengeEarnWeekly = Schließe unterschiedliche Wochenaufgaben ab. Jeder Sieg bleibt dir erhalten.
ChallengeEarnTactician = Gewinne unterschiedliche Aufgaben innerhalb ihres Zugziels.
ChallengeEarnFirst = Gewinne eine aktuelle Aufgabe beim ersten Versuch, ohne Hinweise oder vorherigen Fehlversuch.
ChallengeEarnRegular = Sammle eine aktive Woche mit einem Wochensieg oder drei unterschiedlichen Tagessiegen. Die Wochen müssen nicht aufeinanderfolgen.
ChallengeTierPreview = Stufenvorschau · diese Belohnungen bleiben dauerhaft dein. Pausen kosten keinen Fortschritt.
# Arguments: count
ChallengeTierEarned = Erreicht · { $count }
# Arguments: count
ChallengeTierGoal = Ziel · { $count }

# Arguments: count, next
ChallengeBadgeCompact = { $count } / { $next } zur nächsten Stufe

# Global challenge interface.
ChallengeNotEarned = Noch nicht erreicht

# Global challenge interface.
ChallengePendingResult = Dein letztes Ergebnis wird geprüft. Aktualisiere die Ansicht, um die bestätigte Wertung und deinen Abzeichenfortschritt zu sehen.

# The Daily and Weekly pages' section captions and the ranking table's head.
ChallengeSectionProgress = Dein Fortschritt
ChallengeArchiveTitle = Archiv
ChallengeStatPlayer = Spieler
# A task's facts as three tiles: the turn its Tactician goal asks for, the
# play time to plan, and what is left of its time.
ChallengeFactGoal = Taktiker-Ziel
# Arguments: turn
ChallengeFactTurn = Zug { $turn }
ChallengeFactTime = Aktive Spielzeit
ChallengeFactLeft = Bis zum Ende
# Under a task's own numbers, where a completed task says when it was won.
ChallengeNotCompleted = Noch nicht abgeschlossen
# The places a ranking's page shows, between its two page buttons.
# Arguments: first, last
ChallengePlaces = Plätze { $first }–{ $last }

EchoesTitle = Echos des Turms
TowerRunTitle = Tower-Run
TowerRunEntry = Dein Deck. Deine Schätze. Dein Weg zur Krone.
EchoesDeck = Dein Deck
EchoesEditConflict = Dieser Run wurde während der Bearbeitung geändert. Deine Änderungen sind noch da; kehre zum Shop zurück und öffne das Deck erneut, um die aktuelle Sammlung zu verwenden.
EchoesDeckCheck = Deck prüfen
EchoesPlay = Nächste Partie
EchoesWithdraw = Zukünftige Echo-Nutzung widerrufen
EchoesWithdrawConfirm = Die zukünftige Nutzung deiner Builds und öffentlichen Identität als Gegner widerrufen? Bereits reservierte Partien und private Prüfbelege bleiben erhalten. Eine neue Expedition fragt erneut nach deiner Zustimmung.
EchoesWithdrawn = Die zukünftige Echo-Nutzung wurde widerrufen.
EchoesLead = Acht Siege bis zur Krone. Baue dein Deck, schmiede Relikte und stelle dich den Echos früherer Expeditionen.
EchoesShop = Händler
EchoesReturnShop = Zum Händler
EchoesEquipment = Ausrüstung & Fusion
EchoesRuns = Deine Expeditionen
EchoesNoRuns = Deine erste Expedition wartet. Wähle unten ein Startdeck.
EchoesNoEnrollment = Zurzeit beginnt keine neue Expedition. Deine gespeicherten Expeditionen kannst du fortsetzen.
EchoesStarterLead = Wähle deinen Commander und Spielstil. Jede Expedition beginnt von vorn; deine Wahl öffnet den ersten Shop.
EchoesStarter = Startdeck { $number }
EchoesConsent = Mit { $starter } beginnen? Bestätige die Echo-Freigabe: Deine geprüften Builds vor einer Partie dürfen anderen Spielern auf derselben Etappe begegnen, gespielt von der Experten-KI. Deine öffentliche Spieleridentität kann dabei erscheinen. Die zukünftige Echo-Nutzung kannst du jederzeit auf dieser Seite widerrufen; private Regelbelege bleiben erhalten. Hiermit beginnt eine neue Expedition, noch keine Partie.
EchoesStartSharing = Wähle ein Deck und beginne einen neuen Run. Deine geprüften Builds dürfen mit deinem öffentlichen Spielernamen als Experten-KI-Gegner auf derselben Etappe erscheinen. Die zukünftige Echo-Freigabe kannst du unten widerrufen; private Regelbelege bleiben erhalten.
EchoesShopReady = Bereite deine nächste Partie vor
EchoesVerifying = Deine Partie wird geprüft. Gold und der nächste Händler erscheinen nach der Bestätigung.
EchoesQuarantined = Diese Partie pausiert zur technischen Wiederherstellung. Es wurden weder Niederlage noch Einkommen vergeben.
EchoesQuarantinedChoice = Du kannst auf die Wiederherstellung warten oder die Expedition aufgeben: Sie endet dann hier, ohne Ergebnis.
EchoesReturnToTable = Zurück zum Tisch
EchoesDuelPausedTitle = Aktive Turm-Partie pausiert
EchoesDuelPausedBody = Dein Turm-Tisch läuft noch und wartet auf dich. Kehre zum Tisch zurück, um weiterzuspielen, oder gib dort im Spielmenü auf. Der Händler öffnet nach der Partie wieder.
EchoesVerifyingTitle = Partie wird ausgewertet
EchoesQuarantinedTitle = Turm-Partie wird wiederhergestellt
EchoesPhasePlayingShort = Partie pausiert
EchoesPhaseVerifyingShort = Wird ausgewertet
EchoesPhaseQuarantinedShort = Wird wiederhergestellt
EchoesShopLockedInDuel = Während einer aktiven Turm-Partie gesperrt — kehre zum Tisch zurück.
EchoesRetireInDuelTip = Partie läuft noch — kehre zum Tisch zurück und gib dort im Spielmenü auf.
EchoesInterrupted = Diese Expedition wurde nach einer technischen Unterbrechung beendet. Es wurde kein Spielergebnis erfunden.
EchoesWon = Sieg
EchoesLost = Niederlage
EchoesDraw = Unentschieden
EchoesVictories = Siege
EchoesGold = Gold
EchoesStage = Etappe { $number }
EchoesTurns = { $number } Züge
EchoesNoHost = Zurzeit ist kein passender Tisch frei. Dein Build und der Händler sind gespeichert. Aktualisiere die Ansicht, um erneut zu suchen.
EchoesMoreHosts = Weitere freie Tische
EchoesPlayAt = Spielen auf { $name }
EchoesUncertain = Deine letzte Auswahl ist noch nicht bestätigt. Wiederhole dieselbe Anfrage, bevor du etwas anderes kaufst oder eine Partie startest.
EchoesRetry = Letzte Auswahl klären
EchoesRejected = Die Anfrage konnte nicht bestätigt werden. Aktualisiere die Verbindung und wiederhole dann eine noch offene Auswahl.
EchoesConflict = Deine Expedition wurde anderswo verändert. Aktualisiere die Ansicht, um den aktuellen Stand zu sehen.
EchoesTerms = Akzeptiere die aktuellen Kontobedingungen, bevor du fortfährst.
EchoesUpdate = Aktualisiere Baylee, bevor du diese Expedition fortsetzt.
EchoesUnavailable = Diese Auswahl ist momentan nicht verfügbar.
EchoesUnreachable = Tower Echoes hat gerade nicht geantwortet. Versuche es gleich noch einmal.
EchoesUnsaved = Dein Deck enthält ungespeicherte Änderungen. Speichere oder verwerfe sie vor der nächsten Partie.
EchoesInspect = Auswählen
EchoesTiersShow = Aufwertungsstufen vergleichen
EchoesTiersHide = Stufenvergleich schließen
EchoesTiersLead = Aufwertungsvorschau: 3 gleiche Common → Uncommon; 3 gleiche Uncommon → Rare; 1 Rare + 1 Mythic-Trank → Mythic Rare.
EchoesChaliceTier = Dein Versorgungssegment: +{ $life } LeP.
EchoesHearthTier = Jede Kreatur, die unter deiner Kontrolle ins Spiel kommt: +{ $life } LeP.
EchoesAmberTier = Tappen + 2 Ladungen → { $damage } Schaden auf ein Ziel deiner Wahl.
EchoesAmberMythicTier = 2 Ladungen → { $damage } Schaden auf ein Ziel deiner Wahl. Ohne Tappen.
EchoesCoilTier = { $mana } Mana + Tappen + 2 LeP → 1 Karte ziehen.
EchoesCoilMythicTier = { $mana } Mana + 2 LeP → 1 Karte ziehen. Ohne Tappen.
EchoesGroveTier = { $count ->
    [one] Dein Versorgungssegment: Erzeuge eine grüne 1/1-Pflanze.
   *[other] Dein Versorgungssegment: Erzeuge { $count } grüne 1/1-Pflanzen.
    }
EchoesBuy = Kauf prüfen
EchoesBuyPrice = Kauf prüfen · { $price } Gold
EchoesActiveSlots = Ausgerüstet · wirkt in deiner nächsten Partie
EchoesReserveSlots = Reserve · zum Aufbewahren und Kombinieren
EchoesEquipped = Ausgerüstet
EchoesReserve = Reserve
EchoesSlotEmpty = Freier Platz
EchoesCardRulesLanguage = Kartenregeln · englisches Original
EchoesOpen = Deine Expedition betreten
EchoesNewRun = Neue Expedition beginnen
EchoesPublished = Startdecks vom { $date }
EchoesOrdinal = Etappe
EchoesDestination = Ziel: { $destination }
EchoesFusionDestination = Fusion → { $destination }
EchoesHandLimitEffect = Ausgerüstet: +{ $number } maximales Handkartenlimit.
EchoesEmptyEquipment = Hier beginnt deine Ausrüstung. Kaufe Relikte beim Händler, rüste bis zu drei aus und bewahre sechs für spätere Kombinationen in der Reserve auf.
EchoesSelectEquipment = Wähle ein Relikt zum Verschieben, Verkaufen oder Kombinieren. Nur ausgerüstete Relikte wirken in deiner nächsten Partie.
EchoesSold = Verkauft
EchoesPrice = { $price } Gold
EchoesPin = Angebot merken
EchoesUnpin = Vormerkung lösen
EchoesShopRules = Acht gespeicherte Angebote. Merke bis zu zwei für neue Angebote und spätere Händlerbesuche vor. Jede geprüfte Partie bringt 12 Gold, unabhängig vom Ergebnis.
EchoesRefreshSpent = Alle drei Erneuerungen verbraucht
EchoesRefreshPrice = Neu würfeln · { $price } Gold
EchoesMythicOffer = Etappe sieben: Ersetze ein Verbrauchsangebot durch einen Mythic-Trank zum vollen Preis. Deine erste Händleraktion beendet diese Auswahl.
EchoesReplaceOffer = Angebot { $number } ersetzen
EchoesStartingLife = Start-LeP
EchoesOpeningCards = Starthand
EchoesHandLimit = Handkartenlimit
EchoesMulligans = Freie Mulligans
EchoesCharges = Tränke am Tisch: { $healing } Heilung · { $mana } Mana. Zusammen zwei Ladungen; nutze sie in der Partie.
EchoesSlotRules = Drei aktive Plätze wirken in deiner nächsten Partie. Sechs Reserveplätze bewahren spätere Kombinationen auf. Beim Verschieben auf einen belegten Platz tauschen die Relikte ihre Plätze.
EchoesActiveSlot = Aktiv { $number }
EchoesReserveSlot = Reserve { $number }
EchoesMove = Verschieben prüfen
EchoesSellPrice = Verkauf prüfen · { $price } Gold
EchoesFuse = Fusion prüfen
EchoesFusionRules = Wähle die genauen Zutaten und den Zielplatz. Drei gleiche Common-Relikte werden Uncommon; drei Uncommon werden Rare. Ein Rare + ein Mythic-Trank ergibt Mythic Rare. Ein ausgewähltes Händlerrelikt kann die letzte Zutat direkt beim Kauf ergänzen.
EchoesInventory = Dein Inventar
EchoesHeartwood = Herzholz-Talisman
EchoesChalice = Quellkelch
EchoesHearth = Herdstein
EchoesAmber = Blutbernstein
EchoesCoil = Lebensspule
EchoesChaliceEffect = Zu Beginn deines Versorgungssegments erhältst du { $life } LeP.
EchoesHearthEffect = Immer wenn eine Kreatur unter deiner Kontrolle ins Spiel kommt, erhältst du { $life } LeP. Gilt auch für Spielsteine.
EchoesAmberEffect = Immer wenn du LeP erhältst, speichere eine Ladung. Tappen und 2 Ladungen bezahlen: Füge einem Ziel deiner Wahl { $damage } Schaden zu.
EchoesAmberMythicEffect = Immer wenn du LeP erhältst, speichere eine Ladung. Bezahle 2 Ladungen: Füge einem Ziel deiner Wahl { $damage } Schaden zu. Ohne Tappen.
EchoesCoilEffect = Bezahle { $mana } Mana beliebigen Typs, tappe und bezahle 2 LeP: Ziehe eine Karte.
EchoesCoilMythicEffect = Bezahle { $mana } Mana beliebigen Typs und 2 LeP: Ziehe eine Karte. Ohne Tappen.
EchoesRemovableArtifact = Beginnt jede Partie als entfernbares Artefakt. Nur ausgerüstete Gegenstände wirken.
EchoesCradle = Saatwiege
EchoesBanner = Schwarmbanner
EchoesHarvest = Ernterad
EchoesRoots = Wurzelspeicher
EchoesLantern = Glutlaterne
EchoesLens = Gezeitenlinse
EchoesBell = Grabglocke
EchoesSpindle = Sturmspindel
EchoesAegis = Morgenlicht-Ägide
EchoesAcorn = Goldene Eichel
# Arguments: gold
EchoesAcornEffect = Nach jedem geprüften Duell: +{ $gold } Gold, solange ausgerüstet.
EchoesAcornMythic = Legendär — ein Sieg gewährt weitere 3 Gold.
EchoesCradleEvent = Immer wenn du LeP erhältst, bietet dieses Artefakt eine freiwillige Zahlung an. Zählt Ereignisse, nicht einzelne LeP.
EchoesCradleTier = Du kannst { $mana } Mana beliebigen Typs bezahlen, um eine grüne 1/1-Pflanze zu erzeugen.
EchoesCradleTwoTier = Du kannst { $mana } Mana beliebigen Typs bezahlen, um zwei grüne 1/1-Pflanzen zu erzeugen.
EchoesBannerTier = Kreaturenspielsteine unter deiner Kontrolle erhalten +{ $power }/+{ $toughness }.
EchoesBannerTrample = Sie verursachen außerdem Trampelschaden.
EchoesHarvestEvent = Jeder Kreaturenspielstein unter deiner Kontrolle, der stirbt, speichert hier eine Ladung. Andere Todesfälle und Exil zählen nicht.
EchoesRootsEvent = Jeder Kreaturenspielstein, der unter deiner Kontrolle ins Spiel kommt, speichert hier eine Ladung. Kreaturenkarten zählen nicht.
EchoesStoredManaTier = { $count ->
    [one] Tappen und eine Ladung bezahlen: Erzeuge { $mana } { $color } Mana.
   *[other] Tappen und { $count } Ladungen bezahlen: Erzeuge { $mana } { $color } Mana.
    }
EchoesStoredManaFreeTier = { $count ->
    [one] Eine Ladung bezahlen: Erzeuge { $mana } { $color } Mana. Ohne Tappen.
   *[other] { $count } Ladungen bezahlen: Erzeuge { $mana } { $color } Mana. Ohne Tappen.
    }
EchoesColorlessMana = farbloses
EchoesGreenMana = grünes
EchoesSatchel = Gelehrtentasche
EchoesCompass = Pfadfinder-Kompass
EchoesGrove = Lebendiger Hain
EchoesHealing = Heiltrank
EchoesMana = Manatrank
EchoesMythic = Mythic-Trank
EchoesUnknownCard = Karte in diesem Client nicht verfügbar
EchoesCardEffect = Fügt deiner Sammlung ein Exemplar hinzu. Nimm es anschließend in dein Deck auf.
EchoesHealingEffect = Einmalig: Erhalte 5 LeP durch eine aktivierte Fähigkeit.
EchoesManaEffect = Einmalig: Erzeuge ein Mana einer beliebigen Farbe durch eine Manafähigkeit.
EchoesMythicEffect = Zutat: Kombiniere sie mit einem Rare-Relikt zu dessen Mythic-Rare-Form. Nicht am Tisch verwendbar.
EchoesLifeEffect = Ausgerüstet: +{ $life } Start-LeP.
EchoesCardsEffect = Ausgerüstet: +{ $cards } Starthandkarten · +{ $maximum } maximales Handkartenlimit.
EchoesMulliganEffect = Ausgerüstet: +{ $number } freie Mulligans.
EchoesGroveEffect = { $count ->
    [one] Beginne mit einem entfernbaren Artefakt, das zu Beginn jedes deiner Versorgungssegmente eine grüne 1/1-Pflanze erzeugt.
   *[other] Beginne mit einem entfernbaren Artefakt, das zu Beginn jedes deiner Versorgungssegmente { $count } grüne 1/1-Pflanzen erzeugt.
    }
EchoesDeckCount = Dein Deck · { $number } / 40–60 Karten
EchoesDeckRules = Standardländer sind kostenlos. Nutze deine eigenen Karten, jeweils bis zu vier Exemplare. Entwürfe bleiben bis zum Speichern lokal.
EchoesSaveDeck = Deck speichern
EchoesResetDeck = Änderungen verwerfen
EchoesAdd = Hinzufügen
EchoesRemove = Entfernen
EchoesConfirmBuy = { $goods } für { $price } Gold kaufen? Ziel: { $destination }. Das Angebot wird erst verbraucht, wenn der Server den Kauf bestätigt.
EchoesConfirmSell = { $goods } für { $price } Gold verkaufen? Dieses eigene Exemplar wird dabei verbraucht.
EchoesConfirmMove = { $goods } nach { $destination } verschieben? Ein dort vorhandenes Relikt wechselt auf den bisherigen Platz.
EchoesConfirmFuse = Diese Zutaten verbrauchen: { $ingredients }. Das stärkere Relikt kommt nach { $destination }. Verbrauchte Zutaten können nicht zurückgeholt werden.
EchoesConfirmDeck = Dieses Deck mit { $number } Karten für deine nächste Partie speichern?
EchoesConfirmPin = { $action }: { $goods }?
EchoesFreezeConfirm = Regal einfrieren? Nicht gekaufte Gegenstände bleiben beim nächsten Besuch erhalten. Leere Plätze werden aufgefüllt.
EchoesThawConfirm = Regal auftauen? Beim nächsten Neuwürfeln oder Besuch werden alle Gegenstände neu ausgewürfelt.
EchoesRewardReady = Wähle deine Beute
EchoesConfirmReward = Diese { $count } Karten nehmen? Bereits bekannte Karten bringen stattdessen das angezeigte Gold.
EchoesRewardCount = { $selected } von { $required } gewählt
EchoesRewardLead = Ein Stück des gegnerischen Builds, im Kampf verdient. Wähle Karten für diesen Run und baue sie im Shop in dein Deck ein. Bereits gesammelte Karten bringen stattdessen das angezeigte Gold.
# Arguments: gold
EchoesRewardDuplicate = Bereits vorhanden · +{ $gold } Gold
EchoesRewardInspect = Karte ansehen
EchoesRewardSelected = Ausgewählt
## Runenausrüstung: dieselben Regeln im Shop, Inventar und am Tisch.
# Arguments: vessel, sigil
RunicName = { $vessel } { $sigil }
RunicChalice = Kelch
RunicScepter = Zepter
RunicPrism = Prisma
RunicSeed = Saat
RunicTome = Foliant
RunicHorn = Horn
RunicFlask = Phiole
RunicBulwark = Bollwerk
RunicBanner = Banner
RunicLens = Linse
RunicDawn = des Morgens
RunicDusk = der Dämmerung
RunicRoot = der Wurzeln
RunicHearth = der Heimat
RunicBloom = der Blüte
RunicAsh = der Asche
RunicEmber = der Glut
RunicLore = des Wissens
RunicPulse = des Lebensbluts
RunicForge = der Schmiede
RunicVeil = des Schleiers
RunicValor = des Mutes
RunicFang = des Fangs
RunicEcho = des Echos
RunicWraith = der Geister
RunicStar = des Sternenfalls
RunicEventDawn = Zu Beginn deines Versorgungssegments
RunicEventDusk = Zu Beginn deines Endsegments
RunicEventRoot = Immer wenn ein Land unter deiner Kontrolle ins Spiel kommt
RunicEventHearth = Immer wenn eine Nichtspielsteinkreatur unter deiner Kontrolle ins Spiel kommt
RunicEventBloom = Immer wenn ein Kreaturenspielstein unter deiner Kontrolle ins Spiel kommt
RunicEventAsh = Immer wenn eine Kreatur unter deiner Kontrolle stirbt
RunicEventEmber = Immer wenn du einen Nichtkreaturenzauber wirkst
RunicEventLore = Immer wenn du eine Karte ziehst, außer der ersten in jedem deiner Ziehsegmente
RunicEventPulse = Immer wenn du Lebenspunkte dazuerhältst
RunicEventForge = Immer wenn ein Artefakt unter deiner Kontrolle ins Spiel kommt
RunicEventVeil = Immer wenn du einen Verzauberungszauber wirkst
RunicEventValor = Immer wenn eine oder mehrere Kreaturen unter deiner Kontrolle angreifen
RunicEventFang = Immer wenn eine Kreatur unter deiner Kontrolle einem Gegner Kampfschaden zufügt
RunicEventEcho = Immer wenn du eine Karte abwirfst
RunicEventWraith = Immer wenn eine Kreatur unter gegnerischer Kontrolle stirbt
RunicEventStar = Immer wenn du einen Spontanzauber oder eine Hexerei wirkst oder kopierst
# Arguments: event, count
RunicCharge =
    { $count ->
        [one] { $event }, lege { $count } Ladungsmarke auf diesen Gegenstand.
       *[other] { $event }, lege { $count } Ladungsmarken auf diesen Gegenstand.
    }
# Arguments: mana, charges, reward
RunicActivate =
    { $charges ->
        [one] { $mana }Entferne { $charges } Ladungsmarke von diesem Gegenstand: { $reward }. Aktiviere dies aus der Kommandozone.
       *[other] { $mana }Entferne { $charges } Ladungsmarken von diesem Gegenstand: { $reward }. Aktiviere dies aus der Kommandozone.
    }
RunicOnce = Aktiviere dies nur einmal pro Zug.
# Arguments: count
RunicLimit = Aktiviere dies nur { $count } Mal pro Zug.
# Arguments: reward
RunicLegend = Zu Beginn deines Versorgungssegments: { $reward }.
# Arguments: count
RunicRewardLife =
    { $count ->
        [one] Du erhältst { $count } Lebenspunkt dazu
       *[other] Du erhältst { $count } Lebenspunkte dazu
    }
# Arguments: count
RunicRewardDrain =
    { $count ->
        [one] Jeder Gegner verliert { $count } Lebenspunkt
       *[other] Jeder Gegner verliert { $count } Lebenspunkte
    }
# Arguments: count
RunicRewardScry = Hellsicht { $count }
# Arguments: count
RunicRewardPlant =
    { $count ->
        [one] Erzeuge { $count } grünen 1/1 Pflanzen-Kreaturenspielstein
       *[other] Erzeuge { $count } grüne 1/1 Pflanzen-Kreaturenspielsteine
    }
RunicRewardDraw = Ziehe eine Karte
# Arguments: count
RunicRewardSoldier =
    { $count ->
        [one] Erzeuge { $count } weißen 1/1 Soldaten-Kreaturenspielstein
       *[other] Erzeuge { $count } weiße 1/1 Soldaten-Kreaturenspielsteine
    }
RunicRewardMana = Erzeuge ein Mana einer beliebigen Farbe
# Arguments: count
RunicRewardGuard = Kreaturen unter deiner Kontrolle erhalten +0/+{ $count } bis zum Ende des Zuges
# Arguments: count
RunicRewardPower = Kreaturen unter deiner Kontrolle erhalten +{ $count }/+0 bis zum Ende des Zuges
RunicRewardLoot = Ziehe eine Karte und wirf dann eine Karte ab
RunicAttackDrain = Immer wenn eine oder mehrere Kreaturen unter deiner Kontrolle angreifen, verliert jeder Gegner 1 Lebenspunkt.
RunicDiscardLife = Immer wenn du eine Karte abwirfst, erhältst du 1 Lebenspunkt dazu.
EchoesRewardSelect = Wählen
EchoesRewardEmpty = Dieser Gegner hatte keine geeigneten Nichtstandardland-Karten. Dein Gold für das Duell erhältst du trotzdem.
EchoesRewardClaim = Beute nehmen & weiter
EchoesFreezeShelf = Regal einfrieren
EchoesRunWorkshop = Werkstatt
# Arguments: library, sideboard
EchoesRunDeckCount = Bibliothek { $library } / 39 · Commander 1 · Sideboard { $sideboard } / 5
EchoesRunDeckRules = 40 Karten mit Commander. Jede Nichtstandardkarte nur einmal über alle Zonen, in den Farben deines Commanders. Nur Karten dieses Runs; Standardländer sind unbegrenzt.
EchoesRunDeckInvalid = Vervollständige die Bibliothek auf 39 Karten und entferne Karten außerhalb der Farbidentität deines Commanders, bevor du speicherst.
EchoesRunCommander = Commander
EchoesRunLibrary = Bibliothek
EchoesRunSideboard = Sideboard
EchoesRunTableItems = Run-Ausrüstung
EchoesRunTableHint = Details beim Darüberfahren. Klicke auf einen verfügbaren Gegenstand, um seine Fähigkeit zu wählen. Nur dein eigener Trankvorrat ist sichtbar.
EchoesRunOpponent = Gegner
EchoesRunNoEquipment = Keine Ausrüstung
TowerRuleUpkeepLife = Zu Beginn deines Versorgungssegments erhältst du 1 LeP.
TowerRuleCreatureLife = Immer wenn eine Kreatur unter deiner Kontrolle ins Spiel kommt, erhältst du 1 LeP.
TowerRuleLifeDrain = Immer wenn du LeP erhältst, verliert jeder Gegner 1 LeP.
TowerRuleUpkeepScry = Zu Beginn deines Versorgungssegments: Hellsicht 1.
TowerRuleLoot = { "{2}" }: Ziehe eine Karte und wirf dann eine Karte ab. Nur einmal pro Zug aus der Kommandozone aktivierbar.
TowerRuleDrawLife = Immer wenn du eine Karte ziehst, erhältst du 1 LeP.
TowerRuleFilter = { "{1}" }: Erzeuge ein Mana einer beliebigen Farbe. Nur einmal pro Zug aus der Kommandozone aktivierbar.
TowerRuleFirstSpellDraw = Immer wenn du deinen ersten Nichtkreatur-Zauberspruch in einem Zug wirkst, ziehe eine Karte.
TowerRuleTokenLife = Immer wenn ein Kreaturenspielstein unter deiner Kontrolle ins Spiel kommt, erhältst du 1 LeP.
TowerRuleTokensPlusOne = Kreaturenspielsteine unter deiner Kontrolle erhalten +1/+1.
TowerRuleTokensTrample = Kreaturenspielsteine unter deiner Kontrolle verursachen Trampelschaden.
TowerRulePaidDraw = { "{2}" }, bezahle 2 LeP: Ziehe eine Karte. Nur einmal pro Zug aus der Kommandozone aktivierbar.
TowerRuleUpkeepDraw = Zu Beginn deines Versorgungssegments ziehe eine Karte.
TowerRuleUpkeepPlant = Zu Beginn deines Versorgungssegments erzeuge einen grünen 1/1-Pflanzen-Kreaturenspielstein.
TowerRuleTokensToughness = Kreaturenspielsteine unter deiner Kontrolle erhalten +0/+1.
TowerRuleUpkeepCharge = Zu Beginn deines Versorgungssegments lege eine Ladungsmarke auf diesen Gegenstand.
TowerRuleUpkeepTwoLife = Zu Beginn deines Versorgungssegments erhältst du 2 LeP.
TowerRuleDrawDrain = Immer wenn du eine Karte ziehst, verliert jeder Gegner 1 LeP.
TowerRuleTokensHaste = Kreaturenspielsteine unter deiner Kontrolle haben Eile.
TowerRuleTokensVigilance = Kreaturenspielsteine unter deiner Kontrolle haben Wachsamkeit.
TowerRuleTokensLifelink = Kreaturenspielsteine unter deiner Kontrolle haben Lebensverknüpfung.
TowerRuleDeathLife = Immer wenn eine Kreatur unter deiner Kontrolle stirbt, erhältst du 1 LeP.
TowerRuleSpellLife = Immer wenn du einen Nichtkreatur-Zauberspruch wirkst, erhältst du 1 LeP.
TowerRuleSpellPlant = Immer wenn du einen Nichtkreatur-Zauberspruch wirkst, erzeuge einen grünen 1/1-Pflanzen-Kreaturenspielstein.
TowerRuleDeathDraw = Immer wenn eine Nichtspielstein-Kreatur unter deiner Kontrolle stirbt, ziehe eine Karte.
TowerRuleVigilance = Kreaturen unter deiner Kontrolle haben Wachsamkeit.
TowerRuleLifelink = Kreaturen unter deiner Kontrolle haben Lebensverknüpfung.
TowerRuleHexproof = Kreaturen unter deiner Kontrolle haben Fluchsicherheit.
# Arguments: count
TowerRulePlants = { $count ->
    [one] Zu Beginn deines Versorgungssegments erzeuge einen grünen 1/1-Pflanzen-Kreaturenspielstein.
   *[other] Zu Beginn deines Versorgungssegments erzeuge { $count } grüne 1/1-Pflanzen-Kreaturenspielsteine.
    }
# Arguments: life
TowerRuleGainUpkeep = Zu Beginn deines Versorgungssegments erhältst du { $life } LeP.
# Arguments: life
TowerRuleGainCreature = Immer wenn eine Kreatur unter deiner Kontrolle ins Spiel kommt, erhältst du { $life } LeP.
TowerRuleLifeCharge = Immer wenn du LeP erhältst, lege eine Ladungsmarke auf diesen Gegenstand.
# Arguments: damage
TowerRuleDamage = Entferne zwei Ladungsmarken: Dieser Gegenstand fügt einem Ziel deiner Wahl { $damage } Schaden zu.
# Arguments: mana
TowerRuleDrawCost = { $mana }, bezahle 2 LeP: Ziehe eine Karte.
# Arguments: mana, count
TowerRuleCradle = { $count ->
    [one] Immer wenn du LeP erhältst, kannst du { $mana } bezahlen. Falls du dies tust, erzeuge einen grünen 1/1-Pflanzen-Kreaturenspielstein.
   *[other] Immer wenn du LeP erhältst, kannst du { $mana } bezahlen. Falls du dies tust, erzeuge { $count } grüne 1/1-Pflanzen-Kreaturenspielsteine.
    }
# Arguments: power, toughness
TowerRuleBanner = Kreaturenspielsteine unter deiner Kontrolle erhalten +{ $power }/+{ $toughness }.
TowerRuleDeathCharge = Immer wenn ein Kreaturenspielstein unter deiner Kontrolle stirbt, lege eine Ladungsmarke auf diesen Gegenstand.
# Arguments: count, mana
TowerRuleStoredMana = { $count ->
    [one] Entferne eine Ladungsmarke: Erzeuge { $mana }.
   *[other] Entferne { $count } Ladungsmarken: Erzeuge { $mana }.
    }
TowerRuleTokenCharge = Immer wenn ein Kreaturenspielstein unter deiner Kontrolle ins Spiel kommt, lege eine Ladungsmarke auf diesen Gegenstand.
# Arguments: life
TowerRuleSpellDrain = Immer wenn du einen Nichtkreatur-Zauberspruch wirkst, verliert jeder Gegner { $life } LeP.
TowerRuleDrawCharge = Immer wenn du eine Karte ziehst, lege eine Ladungsmarke auf diesen Gegenstand.
# Arguments: count
TowerRuleScry = Entferne drei Ladungsmarken: Hellsicht { $count }. Aus der Kommandozone aktivierbar.
# Arguments: life
TowerRuleDeathDrain = Immer wenn eine Nichtspielstein-Kreatur unter deiner Kontrolle stirbt, verliert jeder Gegner { $life } LeP.
TowerRuleSpellCharge = Immer wenn du einen Nichtkreatur-Zauberspruch wirkst, lege eine Ladungsmarke auf diesen Gegenstand.
# Arguments: count
TowerRuleStoredAny = { $count ->
    [one] Entferne eine Ladungsmarke: Erzeuge ein Mana einer beliebigen Farbe.
   *[other] Entferne { $count } Ladungsmarken: Erzeuge ein Mana einer beliebigen Farbe.
    }
# Arguments: toughness
TowerRuleAegis = Kreaturen unter deiner Kontrolle erhalten +0/+{ $toughness }.
TowerRuleActivate = Aus der Kommandozone aktivierbar.
TowerRuleOnce = Nur einmal pro Zug aus der Kommandozone aktivierbar.
TowerLevelsHint = Stufen vergleichen
TowerLevelCurrent = aktuell
TowerLevelsKept =
    { $count ->
        [one] und eine Zeile wie zuvor
       *[other] und { $count } Zeilen wie zuvor
    }
TowerRuleHealing = Verbrauche eine Ladung: Du erhältst 5 LeP. Aus der Kommandozone aktivierbar.
TowerRuleMana = Verbrauche eine Ladung: Erzeuge ein Mana einer beliebigen Farbe. Aus der Kommandozone aktivierbar.
EchoesRunFinished = Diese Expedition ist abgeschlossen. Deine Erfolge bleiben; der nächste Run beginnt mit einem neuen Deck, leerem Inventar und Startgold.
EchoesRunStarterFormat = 39 Karten + Commander · leeres Inventar · erster Shop
EchoesRunChoose = Deck wählen
EchoesRunEmmara = Baue eine Spielsteinarmee
EchoesRunElas = Opfern, Leben rauben und heilen
EchoesRunTalrand = Zauber werden zu fliegenden Verbündeten
EchoesRunSlimefoot = Wachsen, opfern, nachwachsen
EchoesRunPia = Artefakte befeuern deinen Angriff
EchoesPlanLands = Länder und Mana werden zu deinem Vorsprung
EchoesPlanEquipment = Rüste deinen Helden aus und ziehe neue Optionen
EchoesPlanCounters = Kleine Marken, große Kettenreaktionen
EchoesPlanAngels = Baue eine mächtige Armee über den Wolken
EchoesPlanElves = Gemeinsam wachsen deine Elfen über sich hinaus
EchoesPlanGoblins = Viele kleine Goblins, ein explosiver Plan
EchoesPlanEnchantments = Verwebe Verzauberungen zu mächtigen Synergien
EchoesPlanGraveyard = Dein Friedhof wird zur zweiten Hand
EchoesPlanReturns = Lass deine Verbündeten immer wieder wirken
EchoesPlanCombat = Setze auf starke Kreaturen und entschlossene Angriffe
EchoesPlanControl = Finde Antworten und gewinne durch Ausdauer
EchoesPlanLife = Gewinne Leben und halte länger durch
EchoesPlanStorm = Verkette Zauber und nutze jeden Manafunken
EchoesPlanLegends = Vereine legendäre Verbündete unter einem Banner
EchoesRunEquipmentHint = Rechtsklick zum Ausrüsten oder Einlagern. Zum Tauschen auf einen Platz ziehen.
EchoesRunBagEmpty = Dein Inventar ist leer. Gekaufte Gegenstände erscheinen hier.
EchoesRunNewest = Neueste
EchoesRunFamily = Gegenstandsfamilie
EchoesRunRarity = Seltenheit
EchoesRunGroups = Gruppieren
EchoesRunPrevious = Zurück
EchoesRunNext = Weiter
EchoesRunPage = Seite { $page } / { $pages }
EchoesRunPotions = Vorräte
EchoesRunPotionsHint = Tränke kannst du während einer Partie nutzen. Sie gelten nur für diesen Run.
EchoesRunEquip = Ausrüsten / Einlagern
EchoesRunUpgrade = Zu Mythic Rare aufwerten
EchoesRunSold = Verkauft
EchoesRunFull = Alle sechs Ausrüstungsplätze sind belegt. Ziehe den Gegenstand zum Tauschen auf einen Platz oder lagere zuerst einen ausgerüsteten Gegenstand ein.
EchoesRunShelfHint = Drei identische Gegenstände fusionieren automatisch. Friere das Regal ein, um unverkaufte Angebote für den nächsten Besuch zu behalten.
EchoesShelfFrozen = Regal eingefroren
EchoesConfirmRefresh = Für { $price } Gold alle nicht vorgemerkten Angebote ersetzen? Deine Vormerkungen bleiben erhalten.
EchoesConfirmMythic = Verbrauchsangebot { $number } durch einen Mythic-Trank für 24 Gold ersetzen? Eine vorhandene Vormerkung wird gelöst. Der Trank wird dadurch noch nicht gekauft.

## Dauerhafte, von Central bestätigte Tower-Abzeichen.
EchoesRanking = Rangliste
EchoesRankingLead = Mehr Siege, dann weniger Niederlagen oder Unentschieden. Gleiche Ergebnisse teilen einen Rang. Verglichen werden abgeschlossene Expeditionen mit denselben Spielregeln.
EchoesRankingCohort = Regelstand vom { $date }
EchoesRankingEchoes = Nur Spieler-Echos
EchoesRankingHouse = Mit Hausgegnern
EchoesRankingBest = Deine persönliche Bestleistung
EchoesRankingNoBest = Beende eine Expedition mit acht Siegen oder fünf Niederlagen/Unentschieden, um hier eine Bestleistung festzuhalten. Abgebrochene Runs zählen nicht.
EchoesRankingPublish = Bestleistungen veröffentlichen
EchoesRankingHide = Bestleistungen verbergen
EchoesRankingPublic = Dein öffentlicher Name und deine Bestleistungen stehen in den Ranglisten.
EchoesRankingPrivate = Deine Bestleistungen sind privat. Die Veröffentlichung ist freiwillig.
EchoesRankingConsent = Deinen Central-Anzeigenamen, deinen öffentlichen Tag und deine besten abgeschlossenen Ergebnisse in den Turm-Ranglisten veröffentlichen? Du kannst sie jederzeit wieder verbergen. Die Echo-Teilnahme und Spielbelohnungen ändern sich dadurch nicht.
EchoesRankingTop = Top 25 · geteilte Ränge
EchoesRankingEmpty = In dieser Liste gibt es noch keine veröffentlichten abgeschlossenen Expeditionen. Dein nächster Run könnte hier die erste Spur hinterlassen.
EchoesRankingYou = Du · privat
EchoesRankingScore = Siege: { $wins } · Niederlagen/Remis: { $defeats }
EchoesCollection = Turm-Abzeichen
EchoesCollectionLead = Deine Siege hinterlassen Spuren. Diese dauerhaften Abzeichen wachsen über Expeditionen hinweg von Bronze bis Obsidian. Sie verfallen nie und bringen keinen Spielvorteil.
EchoesCollectionUnavailable = Deine Sammlung konnte nicht aktualisiert werden. Bereits bestätigte Fortschritte bleiben sichtbar; versuche es gleich erneut.
EchoesBadgeVictories = Duellmeister
EchoesBadgeAscents = Kronenbezwinger
EchoesBadgeUnbroken = Makellos
EchoesEarnVictories = Gewinne bestätigte Duelle in den Echos des Turms. Jeder Sieg zählt, auch wenn die Expedition später mit einer Niederlage endet.
EchoesEarnAscents = Schließe Expeditionen mit acht Siegen ab. Jede eroberte Krone zählt einmal.
EchoesEarnUnbroken = Erreiche acht Siege ohne Niederlage oder Unentschieden in derselben Expedition.

## Deckbau-Filter & Verkauf ungenutzter Karten im Turm.
BuildHideInDeckChip = Ohne Deck
BuildHideInSideChip = Ohne Side
BuildHideInDeck = Karten im Deck ausblenden
BuildHideInSide = Karten im Sideboard ausblenden
BuildHideInDeckTip = Bereits im Hauptdeck enthaltene Karten im Pool ausblenden
BuildHideInSideTip = Bereits im Sideboard enthaltene Karten im Pool ausblenden
FilterChipHideInDeck = nicht im Deck
FilterChipHideInSide = nicht im Sideboard
FilterResetAll = Filter zurücksetzen
FilterSectionSort = Sortierung
FilterSectionQuery = Erweiterte Suchabfrage
EchoesSellCardBtn = Verkaufen +{ $gold }g
EchoesSellCardTip = Ungenutzte Karte für { $gold } Gold verkaufen
EchoesSellSaveFirstTip = Speichere zuerst deine Deck-Änderungen, um entfernte Karten zu verkaufen
EchoesCardSold = { $card } für +{ $gold } Gold verkauft

## Tower-Run-Oberfläche: Symbolsteuerung, übrige Karten & Beutefenster.
EchoesRunSortNewestTip = Nach Neuesten sortieren
EchoesRunSortNameTip = Nach Name sortieren (A–Z)
EchoesRunSortValueTip = Nach Goldwert sortieren
EchoesRunSortFamilyTip = Nach Gegenstandsfamilie sortieren
EchoesRunSortRarityTip = Nach Seltenheit sortieren
EchoesRunGroupsTip = Gegenstände gruppieren
EchoesFreezeShelfTip = Regal einfrieren — unverkaufte Angebote für den nächsten Besuch behalten
EchoesThawShelfTip = Regal eingefroren — Klicken zum Auftauen
EchoesDeckButtonTip = Deck bearbeiten ({ $count } Karten)
EchoesRetireTip = Aufgeben — diese Expedition vorzeitig beenden
EchoesNotEnoughGold = Nicht genug Gold
EchoesSpareCardsToggle = Übrige Karten ({ $count })
EchoesSpareCardsTitle = Übrige Karten verkaufen
EchoesSpareCardsLead = Nicht im aktiven Deck oder Sideboard verbaute Karten können hier direkt für Gold verkauft werden.
EchoesSpareCardsNoneTip = Keine ungenutzten Nichtstandardkarten außerhalb deines Decks
EchoesConfirmSellCard = { $card } für { $price } Gold verkaufen? Ein ungenutztes Exemplar wird aus deiner Run-Sammlung entfernt.
EchoesRewardClaimProgress = Beute nehmen ({ $selected } / { $required })
EchoesRewardNeedMore = { $count ->
    [one] Wähle noch 1 Karte aus, um fortzufahren
   *[other] Wähle noch { $count } Karten aus, um fortzufahren
    }
EchoesRewardMaxSelected = Auswahl voll — klicke zuerst eine ausgewählte Karte zum Abwählen
EchoesRewardEarnedGold = +{ $gold } Gold
EchoesRewardGoldBreakdownTip = Gold-Aufschlüsselung anzeigen
EchoesRewardSourceDuel = Duell-Abschluss
EchoesRewardSourceRelics = Ausgerüstete Relikte
EchoesRewardSourceDuplicates = Duplikat-Umwandlung (bei Annahme)
EchoesRewardDuplicateShort = Besitz · +{ $gold }g
EchoesRewardViewDeck = Deck ansehen ({ $count })
EchoesRewardCurveLabel = Manakurve

RankPromotionDivision = Divisionsaufstieg
RankPromotionLeague = Ligaaufstieg
RankPromotionElite = Eliterang erreicht
RankedPlayerProfile = Spielerprofil
ProfileReadAgain = Profil aktualisieren
ProfileReadFailed = Central konnte dieses Profil nicht aktualisieren.
ProfileRankedAwards = Ranglisten-Auszeichnungen
ProfileNoAwards = Bisher keine Auszeichnungen erspielt.
ProfilePeak = Rang erreicht
ProfileSeasonFinish = Saisonabschluss
ProfileDeck = Bestes Deck
ProfilePlayer = Spieler
ProfileSeason = Saison
ProfileCareer = Karriere
# Arguments: period, games, wins, losses, draws, rate
ProfileResults = { $period } · { $games } Partien · { $wins } S / { $losses } N / { $draws } U · { $rate } Siege
# Arguments: rank
ProfileNext = Nächster Rang · { $rank }
ProfileTrophies = Meine Turm- und Aufgabenmedaillen
ProfileAwardsFailed = Einige Medaillen konnten nicht aktualisiert werden.


RankedTitle = Ranglistenspiel
RankedModeEntry = Spiele im 1-gegen-1 um Spieler- und Deck-Elo.
RankedBoard = Bestenlisten
RankedStandings = Rangliste
RankedStandingOpenProfile = Zum vollständigen Profil klicken
RankedBoardLoading = Wird aktualisiert …
RankedLeagueSelection = Liga: { $league }
RankedQueue = Ranglistengegner finden
RankedPlayers = Spieler
PlatePlayerRank = Spieler
PlateDeckRank = Deck
PlateBestDeck = Bestes Deck
PlateTopAward = Höchstes Abzeichen
PlateEstimated = Deck (Schätzung)
RankedDecks = Decks
RankedAllDivisions = Alle Divisionen
RankedChosenDeck = Dein Deck
RankedStart = Gegner suchen
RankedCancel = Warteschlange verlassen
RankedDeclineMatch = Diese Partie ablehnen
RankedRestore = Deck wiederherstellen
RankedSignIn = Melde dich bei Baylee Central an, um Ranglistenspiele zu spielen.
RankedBoardEmpty = In dieser Gruppe gibt es noch keine Platzierungen.
RankedBoardFailed = Central konnte diese Bestenliste nicht aktualisieren. Versuche es mit „Aktualisieren“ erneut.
RankedNoPage = Keine weitere Seite verfügbar
RankedUnnamed = Spieler ohne Namen
RankedNoDeck = Speichere in deiner Deckbibliothek ein legales Deck für dieses Format.
RankedJoining = Central bestätigt dein Deck …
RankedRecover = Wähle das ursprünglich angemeldete Deck, um deinen Platz wieder einzunehmen.
RankedServiceError = Der Ranglistendienst ist nicht erreichbar. Versuche es erneut, sobald die Verbindung steht.
RankedBusy = Der Ranglistendienst ist ausgelastet. Versuche es gleich noch einmal.
RankedRejected = Central konnte die Anfrage nicht annehmen. Prüfe dein Deck und versuche es erneut.
RankedDeckChanged = Dein Deck oder deine Anmeldung wurde geändert. Aktualisiere die Ansicht und wähle dein Deck erneut.
RankedTerms = Akzeptiere die aktuellen Nutzungsbedingungen von Central, um Ranglistenspiele zu spielen.
RankedUpdate = Aktualisiere deinen Client, um Ranglistenspiele zu spielen.
RankedWon = Sieg
RankedLost = Niederlage
RankedDrawn = Unentschieden
RankedPlacementHelp = Nach zehn Platzierungsspielen erreichst du deine erste Liga. Jedes Format zählt deine Spiele und die jedes Decks getrennt.
RankedUnranked = Ungewertet
RankedPaper = Papier
RankedWood = Holz
RankedIron = Eisen
RankedBronze = Bronze
RankedSilver = Silber
RankedGold = Gold
RankedPlatinum = Platin
RankedDiamond = Diamant
RankedMaster = Master
RankedGrandmaster = Grandmaster
RankedChampion = Champion
RankedElapsed = Wartezeit { $elapsed }
RankedSearching = Gegner für { $format } wird gesucht
RankedSearchTitle = Suche · { $format }
RankedSearchNear = Ähnliche Spielstärke
RankedSearchWidening = Größerer Suchbereich
RankedSearchOpen = Offene Gegnersuche
RankedFillAny = Alle KIs
RankedAssigned = Gegner für { $format } gefunden. Verbindung zur Partie wird aufgebaut …
RankedOpponentWaiting = Dein Ranglistengegner ist bereit. Kehre zum Spielen in die Lobby zurück.
RankedHostHold = Verbindung zum verifizierten Spielhost wird hergestellt. Spiel und Entscheidungsuhren pausieren.
RankedReviewHold = Die Spielhosts melden unterschiedliche Ergebnisse für den letzten Zug. Central hat die Partie zur Prüfung pausiert.
RankedVerifierHold = Central stellt den verifizierten Spielbetrieb wieder her. Die Partie pausiert beim letzten bestätigten Zug.
RankedSeatsHold = Beide Spieler werden am Tisch erwartet. Die Entscheidungsuhren starten gemeinsam.
RankedSeatReleased = Central hat diesen Ranglistensitz freigegeben. Deine Heimlobby ist geöffnet.
RankedCommandHold = Die Spielhosts bestätigen deinen Zug …
RankedNewHostTerms = Deine Partie läuft auf einem neuen verifizierten Host. Prüfe dessen Bedingungen, um weiterzuspielen.
RankedHostsTitle = Hosts für diese Ranglistenpartie
RankedHostsPurpose = Beide Spieler entscheiden, ob sie ihr Spieldeck und ihre privaten Spielzüge mit den folgenden Betreibern teilen. Central leitet deine Verbindung zum Spielhost weiter. Ein aufgeführter Prüfhost überprüft jeden Zug unabhängig und kann die Partie übernehmen. Deine Heimlobby bleibt verbunden. Wenn du ablehnst, endet die Vermittlung ohne Elo-Änderung.
RankedHostPlayerFacing = Spielhost
RankedHostVerifier = Prüf- und Ersatzhost
RankedSingleHost = Für diese Partie steht ein verifizierter Spielhost bereit. Eine unabhängige Prüfung und ein Hostwechsel sind hier nicht verfügbar.
RankedHostsApprove = Diese Hosts für diese Partie zulassen
RankedHostsWaiting = Der andere Spieler prüft die Hosts für diese Partie.
RankedClockExpired = Die Wiederverbindungsfrist ist abgelaufen. Central prüft den Spielstand.
PrivateDeckChanged = Das Deck wurde inzwischen geändert. Lade die aktuelle Version vor dem Speichern.
PrivateDraftRecoveredCopy = Das Deck wurde auf einem anderen Gerät geändert. Deine ungespeicherten Änderungen wurden als eigene Kopie geöffnet.
RankedReceipt = { $format } · { $result } · { $delta } Elo ({ $elo })
RankedRecord = { $wins } S · { $losses } N · { $draws } U
RankedStatWinRate = Siegquote
RankedStatSeason = Partien Saison
RankedStatCareer = Partien gesamt
RankedElo = { $elo } Elo
RankedPage = Seite { $number }
RankedPlacements = { $number }/10 Platzierungsspiele
RankedPublicHelp = In { $format } sind deine Spieler- und Deckplatzierungen öffentlich. Deine eingereichte Deckliste bleibt für Mitspieler und Zuschauer verborgen.
RankedDeckResult = Deck · { $delta } Elo ({ $elo }) · { $rank }
RankedResume = Ranglistenpartie fortsetzen
RankedSeasons = Saisons
RankedCurrentSeason = Aktuelle Saison
RankedPreview = Deck-Elo ansehen
RankedPreviewRefresh = Deck-Elo aktualisieren
RankedPreviewDisclosure = Für die Vorschau erhält Central die gehashten Kartenkennungen und Kopienzahlen aus diesem Deck und Sideboard.
RankedPreviewFailed = Die Vorschau konnte nicht geladen werden. Versuche es erneut.
RankedPreviewNew = Dieses Deck startet mit einer neuen Wertung.
RankedPreviewRecorded = Diese exakte Deckversion behält ihre gespeicherte Wertung.
# Arguments: changed, compared, loss
RankedPreviewInherited = { $changed } von { $compared } Kopien geändert · Änderungsabzug { $loss } Elo

RankedOpponents = Gegner
RankedOpponentsPeople = Nur gegen Menschen
RankedOpponentsLocal = Lokale KIs
RankedOpponentsAny = Gegen Menschen und alle KIs
RankedOpponentsPeopleHelp = Du wartest auf einen Menschen, so lange es dauert.
RankedOpponentsLocalHelp = Kommt niemand, spielt die Haus-KI oder Baylee AI gegen dich. Deine Züge bleiben auf Baylees Servern.
RankedOpponentsAnyHelp = Findet sich kein Mensch, spielen auch KIs und Sprachmodelle gegen dich. Der Anbieter eines Sprachmodells erhält die Züge dieser Partie.
RankedOpponentsUnset = Wähle, wer gegen dich spielen darf. Bis dahin ist nichts gewählt.
RankedOpponentsQuestion = Wer darf gegen dich spielen?
RankedOpponentsIntro = Findet sich eine Weile kein Mensch, kann ein KI-Spieler den anderen Platz einnehmen. KI-Spieler sind immer als KI gekennzeichnet. Du kannst das jederzeit neben der Suche ändern, auch während du suchst.
RankedOpponentsSearch = Suchen
RankedLeaving = Die Suche wird beendet …
RankedFillIn = KI-Gegner in { $time }
RankedOpponent = Gegner
RankedAgainst = Gegen
RankedBoardEveryone = Alle
RankedBoardPeople = Menschen
RankedBoardAi = KIs
RankedBoardEmptyAi = In dieser Gruppe steht noch kein KI-Spieler.
RankedHumanOnly = Nur gegen menschliche Spieler
# Arguments: page, total
RankedPageOf = Seite { $page } / { $total }
RankedJumpToSelf = Zu mir
# Arguments: rank
RankedJumpToSelfHint = Zu meinem Rang springen ({ $rank })
RankedFirstPage = Erste Seite
RankedPrevPage = Vorherige Seite
RankedNextPage = Nächste Seite
RankedLastPage = Letzte Seite
AiKindHouse = Haus-KI
AiKindModel = Sprachmodell
AiKindNet = Baylee AI
AiKindOther = KI
AiBadgeSpoken = KI-Spieler: { $label } ({ $kind })
AiPlaysFair = Er spielt aus seiner eigenen Sicht, wie du.
AiModelProvider = Sein Anbieter erhält die Züge der Partien, die er spielt.
ProfileAiIntro = Ein KI-Spieler. Er spielt aus seiner eigenen Sicht, wie du, und ist immer als KI gekennzeichnet.
ProfileAgainstAi = Gegen KIs
ProfileAgainstAiNote = Auf diesem Gerät gezählt, aus den hier gespielten Partien.
ProfileConqueror = Bezwinger von
RankedFirstWin = Erster Sieg gegen diese KI

AdventCalendar = Wintertaverne · Adventskalender
AdventTavern = Wintertaverne
AdventName = Adventskalender
AdventGallery = Meine Sammlung
AdventDoors = Kalender
AdventUnavailable = Central konnte die Anfrage nicht abschließen.
AdventRetry = Erneut laden
AdventLoading = Wird von Central geladen …
AdventImageLoading = Das private Motiv wird geladen …
AdventImageFailed = Das Bild konnte nicht geladen werden.
AdventApplyDeck = Auf ein Deck anwenden
AdventEmpty = Deine eingesammelten Adventsbelohnungen erscheinen hier.
# Arguments: door
AdventDoor = Tür { $door }
AdventLocked = Noch geschlossen
AdventAvailable = Rätsel verfügbar
AdventSolved = Gelöst
AdventClaimed = Eingesammelt
AdventExpired = Beendet
AdventWon = Rätsel gelöst. Deine Belohnung ist bereit.
AdventUnguarded = Angriff · keine gegnerischen Blocker
AdventReveal = Belohnung ansehen
AdventMight = Stärke
AdventSpark = Funke
AdventBolt = Blitz
AdventFrost = Frost
AdventWings = Flügel
AdventEdge = Erstschlag
AdventRally = Sammelruf
AdventMend = Heilung
AdventMightRule = Eine eigene Kreatur erhält bis zum Zugende +2/+2.
AdventSparkRule = Fügt einem Ziel 1 Schaden zu.
AdventBoltRule = Fügt einem Ziel 3 Schaden zu.
AdventFrostRule = Tappe eine Kreatur.
AdventWingsRule = Eine eigene Kreatur erhält Flugfähigkeit bis zum Zugende.
AdventEdgeRule = Eine eigene Kreatur erhält Erstschlag bis zum Zugende.
AdventRallyRule = Eigene Kreaturen erhalten bis zum Zugende +1/+1.
AdventMendRule = Du erhältst 3 Lebenspunkte.
AdventFlying = Fliegend
AdventReach = Reichweite
AdventFirstStrike = Erstschlag
AdventDeathtouch = Todesberührung
AdventTrample = Trampelschaden
AdventLifelink = Lebensverknüpfung
AdventVigilance = Wachsamkeit
AdventYou = Du
AdventOpponent = Gegner
AdventPass = Passen
AdventNoAttack = Keine Angreifer
AdventNoBlocks = Nicht blocken
# Arguments: units
AdventAttackWith = Angriff mit { $units }
AdventCast = Zaubern oder passen
# Arguments: pairs
AdventGuards = Angriff · gegnerische Blocker → eigene Angreifer { $pairs }
# Arguments: units
AdventAttackers = Blocken · gegnerische Angreifer { $units }
AdventSurvive = Überlebe die Begegnung oder besiege den Gegner vorher.
AdventDefeat = Besiege den Gegner und überlebe.
# Arguments: side, life
AdventLife = { $side } · { $life } Leben
AdventTapped = Getappt
# Arguments: amount
AdventDamage = { $amount } Schaden
AdventMana = Mana
# Arguments: card
AdventDraw = Fester Zug vom Stapel · { $card }
AdventLost = Diese Zugfolge verfehlt das Ziel. Du kannst es erneut versuchen.
AdventSubmit = Zugfolge auswerten
# Arguments: mana
AdventChoose = Deine Entscheidung · { $mana } Mana
# Arguments: number
AdventHint = Kostenloser Hinweis { $number }
AdventReset = Rätsel neu beginnen
# Arguments: door
AdventStartDoor = Türchen { $door } starten
AdventPlayAgain = Nochmal spielen
AdventRestartTable = Neu starten
AdventBackCalendar = Kalender
# Arguments: shown, total
AdventHintToggle = Hinweis { $shown } / { $total }
AdventHintShort = Hinweis
AdventHideHints = Hinweise ausblenden
# Arguments: door
AdventDoorTitle = Türchen { $door }
# Arguments: turns
AdventTurnLimit = Zuglimit: { $turns }
AdventDifficultyBeginner = Einstieg
AdventDifficultyKeywords = Kampf-Stichwörter
AdventDifficultySynergy = Synergie
AdventDifficultyMaster = Meister
# Arguments: door
AdventVictoryTitle = Türchen { $door } gelöst!
AdventDefeatTitle = Noch nicht ganz!
AdventDefeatBody = Versuche eine andere Zugfolge — du kannst das Rätsel jederzeit neu starten oder einen Hinweis öffnen.
AdventSubmittingReward = Das Gateway prüft deine Zugfolge …
AdventRewardUnlocked = Neue Belohnung freigeschaltet!
AdventRewardAlreadyClaimed = Dieses Türchen ist bereits eingesammelt — danke fürs erneute Spielen!
AdventRewardOfficialOnly = Türchen schreibt nur das offizielle Gateway gut. Wähle es in der Lobby und spiele das Türchen dort noch einmal.
AdventRewardUnavailable = Das Gateway konnte das Türchen gerade nicht gutschreiben. Deine Lösung ist noch da: Sende sie gleich noch einmal.
AdventRewardClosed = Dieses Türchen ist gerade nicht offen, darum wurde es nicht gutgeschrieben.
AdventResend = Erneut senden
AdventRewardVerifyFailed = Das Gateway konnte diese Lösung nicht bestätigen. Versuch es gern noch einmal.
AdventOpenCollection = Zur Sammlung
AdventLaunchFailed = Das lokale Rätsel konnte nicht gestartet werden.
InviteLinkTitle = { $player } möchte mit dir befreundet sein
InviteLinkBody = Als Freunde seht ihr, wann der andere da ist, und könnt chatten und zusammen spielen. Nimm nur an, wenn du weißt, von wem der Link ist.
InviteLinkNote = Der Gruß dazu
InviteLinkGreeting = „{ $text }“
InviteLinkValid = Gültig bis { $date }
InviteLinkAccept = Annehmen
InviteLinkFriends = Du und { $player } seid jetzt Freunde.
InviteLinkUsed = Diese Einladung wurde schon angenommen.
InviteLinkExpired = Diese Einladung ist abgelaufen. Bitte um einen neuen Link.
InviteLinkWithdrawn = Diese Einladung wurde zurückgezogen.
InviteLinkOwn = Das ist deine eigene Einladung: Schick sie einem Freund.
InviteLinkUnknown = Dieser Einladungslink funktioniert nicht.
InviteLinkSignIn = Melde dich mit deinem Baylee-Konto an, um eine Freundeseinladung anzunehmen.
InviteLinkAlready = Du und { $player } seid schon Freunde.
InviteLinkFailed = Die Einladung ließ sich gerade nicht annehmen. Versuch es später noch mal.
AssistName = Assistent
AssistSearchHint = Beschreibe, was du suchst …
AssistTableHint = Beschreibe deinen Tisch …
AssistRefines = Verfeinert deinen aktuellen Filter.
AssistTierLow = Schnell
AssistTierMedium = Ausgewogen
AssistTierHigh = Gründlich
AssistVia = über { $provider } · { $left } von { $daily } heute
AssistPrivacy = Dein Text geht zur Verarbeitung an { $provider }, einen externen Anbieter.
AssistCreateFilter = Filter erstellen
AssistFillTable = Tisch ausfüllen
AssistCancel = Abbrechen
AssistProgress = { $secs } s von höchstens { $limit } s
AssistCount = { $count } / { $limit }
AssistFilterSet = Filter gesetzt.
AssistTableFilled = Tisch ausgefüllt. Prüfe die markierten Felder.
AssistUndo = Rückgängig
AssistMarked = Vom Assistenten gesetzt
AssistTimeout = Das hat zu lange gedauert. Versuch es kürzer oder mit „Schnell“.
AssistUnreadable = Die Antwort war nicht brauchbar. Formuliere es anders.
AssistUnavailable = Der Assistent ist gerade nicht verfügbar.
AssistNeedsCentral = Der Assistent braucht ein Konto bei Baylee Central. Melde dich an, um ihn zu nutzen.
AssistNotOffered = Baylee Central bietet den Assistenten gerade nicht an.
AssistRunning = Eine Anfrage läuft noch. Einen Moment.
AssistExhausted = Für heute aufgebraucht. Morgen geht es weiter.
AssistBusy = Gerade ist viel los. Versuch es gleich noch einmal.
AssistFailed = Das hat nicht geklappt. Versuch es noch einmal.
AssistDeckOffer = Die KI kann Karten und Drucke erkennen. Prüfe die Liste vor der Übernahme.
ImportPublicFile = Diese öffentliche Datei direkt von { $site } laden. Ob du den Text danach an die KI sendest, entscheidest du separat.
ImportFetch = Datei laden
ImportUndoAssistant = KI-Vorschlag verwerfen
ImportFetching = Öffentliche Datei wird geladen …
ImportFetchFailed = Datei nicht verfügbar. Verwende eine öffentliche UTF-8-Deckdatei bis 256 KiB oder füge den Text ein.
ImportFileHint = Liste, Beschreibung oder öffentlichen GitHub-Dateilink einfügen (z. B. .txt).
ImportPrintSummary = Druck angegeben · { $prints }    Foil · { $foils }    Etched · { $etched }
AssistReadDeck = Mit dem Assistenten lesen
AssistDeckTooLong = Der Assistent liest höchstens 60.000 Zeichen. Füge weniger ein.
AssistDeckRead = Vom Assistenten gelesen. Zeilen: { $count } · Karten: { $copies }. Er kann sich verlesen: Prüfe die Liste, bevor du sie übernimmst.
AssistDeckTook = Mit dem Assistenten importiert. Zeilen: { $count } · Karten: { $copies }
AssistNoDeck = Der Assistent hat in diesem Text keine Deckliste gefunden.
