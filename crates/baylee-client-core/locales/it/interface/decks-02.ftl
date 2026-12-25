BuildRailType = Tipo di carta
BuildRailMana = Valore di mana
BuildRailShow = Mostra
BuildAlsoNarrowing = altri filtri: { $chips }
BuildChoosePrinting = Scegli edizione…
BuildOpenCard = Apri carta
BuildAddToMain = Aggiungi al principale
BuildAddToSide = Aggiungi al sideboard
BuildMoveToSide = Sposta nel sideboard
BuildMoveToMain = Sposta nel principale
BuildRemoveAll = Rimuovi tutto
BuildHintMove = sposta
BuildHintAdd = aggiungi
BuildHintOther = altra lista
BuildHintSearch = cerca
BuildHintPreview = carta
BuildCommander = Commander
BuildNoCommander = nessuno
BuildChoose = Scegli
BuildPartner = Partner
BuildTabMain = Principale
BuildTabSide = Sideboard
BuildTabStats = Statistiche
BuildByType = Per tipo
BuildByManaValue = Per valore di mana
BuildByColour = Per colore
BuildCollapseAll = Chiudi tutto
BuildExpandAll = Espandi tutto
BuildManaValue = Valore di mana { $mana_value }
BuildManaValueUp = Valore di mana { $mana_value }+
BuildMulticolour = Multicolore
BuildShakyOne = 1 carta non è completamente implementata
BuildShakyMany = { $count } carte non sono completamente implementate
BuildManaCurve = Curva di mana
BuildCurveNote = carte non terra per valore di mana
BuildCurveLit = { $card_type } evidenziato
BuildColourPips = Simboli di mana
BuildLandShare = { $count } di { $total }
BuildDrawSeven = Pesca sette
BuildDrawNote = un nuovo rimescolamento a ogni pressione · nessuna carta lascia il deck
BuildStatsEmpty = Aggiungi carte per vedere i numeri del deck
BuildLastAdded = Ultime aggiunte
BuildPanePool = Catalogo
BuildPaneDeck = Deck
BuildNoCatalog = Questo gateway non ha ricerca carte – il catalogo mostra solo le carte compilate
DeckTileIllegal = Non legale
BuildSyntaxList = in questa lista di carte bandite
DeckTierUnranked = Non testata
DeckTierInitiate = Iniziato di rame
DeckTierApprentice = Apprendista di ferro
DeckTierAdept = Adepto di bronzo
DeckTierVanguard = Avanguardia d’argento
DeckTierTactician = Tattico di smeraldo
DeckTierChampion = Campione di zaffiro
DeckTierMaster = Maestro d’oro
DeckTierGrandmaster = Gran maestro di rubino
DeckTierArchmage = Arcimago d’ametista
DeckTierMythic = Scintilla mitica
DeckTierTranscendent = Eterno dell’etere
DeckTierTooltipNext = Livello deck { $level }/11: { $title }{ "\u000A" }{ $games } partite · { $wins } vittorie ({ $rate }% vittorie){ "\u000A" }Prossima cornice ({ $next }): a { $next_games } partite e { $next_wins } vittorie
DeckTierTooltipMax = Livello deck { $level }/11: { $title } (livello massimo!){ "\u000A" }{ $games } partite · { $wins } vittorie ({ $rate }% vittorie)
BuildCardFavDeckChip = ★ Preferita del deck
BuildCardFavGlobalChip = ★ Preferita generale
BuildCardFavDeckItem = Preferita (questo deck)
BuildCardFavGlobalItem = Preferita (generale)
BuildFavGlobalShort = Gen.
BuildFavDeckTip = Mostra solo le preferite di questo deck
BuildFavGlobalChip = ★ Generale
BuildFavGlobalTip = Mostra solo le carte preferite generali
BuildGroupByType = Per tipo
BuildViewList = Vista elenco
BuildViewGrid = Vista griglia
BuildViewCompact = Vista compatta
BuildSortCriterionTip = Scegli criterio di ordinamento
BuildSortDirAscTip = Ordine: crescente (clicca per decrescente)
BuildSortDirDescTip = Ordine: decrescente (clicca per disattivare)
BuildSortDirUnsetTip = Ordine: predefinito (clicca per crescente)
BuildVariantsTitle = Varianti di formato di questo deck
BuildVariantSave = + Salva stato come variante { $format }
BuildVariantsNote = Conserva contemporaneamente liste personalizzate di questo deck per più formati. Ogni variante è verificata rispetto al formato e alla lista delle carte bandite.
BuildVariantLegal = Legale
BuildVariantIssues =
    { $count } { $count ->
        [one] problema
       *[other] problemi
    }
BuildVariantUnchecked = Non verificato
BuildVariantActivate = Attiva
BuildStatAvgMana = VALORE DI MANA MEDIO
BuildStatManaSub =
    Σ { $total } mana · { $spells } { $spells ->
        [one] magia
       *[other] magie
    }
BuildStatLandShare = QUOTA TERRE
BuildStatInstantSpeed = VELOCITÀ ISTANTANEO
BuildStatLegendary =
    { $count } { $count ->
        [one] carta leggendaria
       *[other] carte leggendarie
    }
BuildStatRecord = RISULTATI E GRADO
BuildStatNoGames = 0 partite
BuildStatRecordLine = { $wins }V / { $games }P ({ $percent }%)
BuildStatTierLine = Livello { $level }/11 · { $title }
BuildPipsVsSources = Simboli di costo e fonti di mana
BuildPipsDetail =
    { $pips } { $pips ->
        [one] simbolo
       *[other] simboli
    } · { $sources } { $sources ->
        [one] fonte
       *[other] fonti
    }
BuildRarityDistribution = Distribuzione rarità
BuildOddsHead = Probabilità della mano iniziale (7 carte) e simulatore
BuildOddsText = ≥ 2 terre: { $two_plus }% · 2–4 terre: { $two_to_four }% · giocata VM ≤ 2: { $early }%
BuildHandSummary =
    Mano pescata: { $lands } { $lands ->
        [one] terra
       *[other] terre
    } · { $spells } { $spells ->
        [one] non terra
       *[other] non terre
    }
DecksAllFormats = Tutti i formati
DeckWithCommander =
    { $cards } + { $commanders } { $commanders ->
        [one] comandante
       *[other] comandanti
    }
BuildStatsBesideCommander = senza comandante
