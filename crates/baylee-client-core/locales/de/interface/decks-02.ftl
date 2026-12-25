BuildRailType = Kartentyp
BuildRailMana = Manabetrag
BuildRailShow = Zeigen
BuildAlsoNarrowing = außerdem: { $chips }
BuildChoosePrinting = Druck wählen…
BuildOpenCard = Karte öffnen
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
DeckTileIllegal = Nicht legal
BuildSyntaxList = auf dieser Bannliste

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
DecksAllFormats = Alle Formate
DeckWithCommander = { $cards } + { $commanders } Commander
BuildStatsBesideCommander = ohne Commander
