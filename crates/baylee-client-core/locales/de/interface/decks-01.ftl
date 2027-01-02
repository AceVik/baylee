DeckAppearance = Deck-Aussehen
DeckAppearanceOffline = Melde dich bei Central an, um Hülle und Spielmatte auszuwählen.
DeckAppearancePrivate = Speichere ein Deck in deiner Central-Bibliothek, um sein Aussehen zu wählen.
DeckAppearanceSleeve = Kartenhülle
DeckAppearanceMat = Spielmatte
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

SpiresCircles = Zwei Farben für dieses Exemplar einkreisen
SpiresNeedsCircles = Cryptic Spires benötigt zwei eingekreiste Farben. Wähle sie in der Druckauswahl.
SpiresOutsideIdentity = Die eingekreisten Farben von Cryptic Spires liegen außerhalb der Farbidentität des Commanders.
DeckStatistics = Statistiken
DeckMigrateOpen = Gespeicherte Decks übernehmen
DeckMigrateDevice = Von diesem Gerät
DeckMigrateGateway = Vom ausgewählten Gateway
DeckMigrateHelp = Die Decks werden nach Central kopiert. Die Originale bleiben erhalten.
# Arguments: scanned, imported
DeckMigrateProgress = Geprüft { $scanned } · Übernommen { $imported }
DeckMigrateFailed = Übernahme pausiert. Prüfe Quelle und Verbindung und versuche es erneut. Bereits übernommene Decks bleiben in deiner Sammlung.
DeckMigrateDone = Übernahme abgeschlossen
DeckHistory = Historie
DeckSaved = Deck gespeichert
DeckDeleted = Deck gelöscht
DeckIsSaved = Gespeichert
PrintingAt = { $position } von { $total }
DeckNameLabel = DECKNAME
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
DeckNeedsName = Das Deck braucht einen Namen.
DeckNameTooLong = Der Name ist zu lang (höchstens 64 Zeichen).
DeckIsEmpty = Das Deck ist leer.
DeckTooSmall =
    { $count ->
        [one] { $count } Karte – ein Constructed-Deck braucht mindestens { $min }.
       *[other] { $count } Karten – ein Constructed-Deck braucht mindestens { $min }.
    }
SideboardTooBig = Ein Sideboard hat üblicherweise höchstens { $count } Karten.
DecksSortSaved = Speicherdatum
DecksSortName = Name
DecksSortFormat = Format
DecksSortColours = Farben
DeckMeta = { $count } · SB { $sideboard }
DecksNextGame = nächstes Spiel
DecksUnplayable =
    { $count ->
        [one] { $count } Karte ist noch nicht spielbar
       *[other] { $count } Karten sind noch nicht spielbar
    }
DecksBlockedOne = { $card } hier gesperrt
DecksBlockedMany = { $count } Karten hier gesperrt
BuildBlocked = hier gesperrt
DecksSearchHint = Decks suchen…
DecksSortBy = Nach { $order }
DecksNoMatch = Kein Deck passt zu „{ $query }“
DecksDuplicate = Duplizieren
DecksHistory = Historie…
DecksFavourite = Favorit
DecksUnfavourite = Kein Favorit mehr
DecksEmptyTitle = Dein Regal ist leer – beginne mit einem Hausdeck, baue eins oder importiere eine Liste.
DecksNewTileHint = oder eine Liste importieren – Strg/Cmd+V oder Datei ablegen
DecksNewTileTouch = oder eine Liste importieren ›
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
