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
ReportOpen = Problem melden
