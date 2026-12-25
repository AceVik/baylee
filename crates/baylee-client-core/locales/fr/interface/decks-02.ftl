BuildRailType = Type de carte
BuildRailMana = Valeur de mana
BuildRailShow = Afficher
BuildAlsoNarrowing = autres filtres : { $chips }
BuildChoosePrinting = Choisir l’édition…
BuildOpenCard = Ouvrir la carte
BuildAddToMain = Ajouter au deck principal
BuildAddToSide = Ajouter au sideboard
BuildMoveToSide = Déplacer vers le sideboard
BuildMoveToMain = Déplacer vers le deck principal
BuildRemoveAll = Tout retirer
BuildHintMove = déplacer
BuildHintAdd = ajouter
BuildHintOther = autre liste
BuildHintSearch = recherche
BuildHintPreview = carte
BuildCommander = Commander
BuildNoCommander = aucun
BuildChoose = Choisir
BuildPartner = Partenaire
BuildTabMain = Principal
BuildTabSide = Sideboard
BuildTabStats = Stats
BuildByType = Par type
BuildByManaValue = Par valeur de mana
BuildByColour = Par couleur
BuildCollapseAll = Tout replier
BuildExpandAll = Tout déplier
BuildManaValue = Valeur de mana { $mana_value }
BuildManaValueUp = Valeur de mana { $mana_value }+
BuildMulticolour = Multicolore
BuildShakyOne = 1 carte n’est pas entièrement implémentée
BuildShakyMany = { $count } cartes ne sont pas entièrement implémentées
BuildManaCurve = Courbe de mana
BuildCurveNote = cartes non-terrain par valeur de mana
BuildCurveLit = { $card_type } en évidence
BuildColourPips = Symboles de mana coloré
BuildLandShare = { $count } sur { $total }
BuildDrawSeven = Piocher sept cartes
BuildDrawNote = nouveau mélange à chaque appui · aucune carte ne quitte le deck
BuildStatsEmpty = Ajoutez des cartes pour voir les statistiques du deck
BuildLastAdded = Dernières cartes ajoutées
BuildPanePool = Pool
BuildPaneDeck = Deck
BuildNoCatalog = Ce gateway n’a pas de recherche de cartes – le pool ne montre que les cartes intégrées
DeckTileIllegal = Non autorisée
BuildSyntaxList = sur cette liste d’interdictions
DeckTierUnranked = Non testée
DeckTierInitiate = Initié de cuivre
DeckTierApprentice = Apprenti de fer
DeckTierAdept = Adepte de bronze
DeckTierVanguard = Avant-garde d’argent
DeckTierTactician = Tacticien d’émeraude
DeckTierChampion = Champion de saphir
DeckTierMaster = Maître d’or
DeckTierGrandmaster = Grand maître de rubis
DeckTierArchmage = Archimage d’améthyste
DeckTierMythic = Étincelle mythique
DeckTierTranscendent = Éternel de l’éther
DeckTierTooltipNext = Rang du deck palier { $level }/11 : { $title }{ "\u000A" }{ $games } parties · { $wins } victoires ({ $rate }% de victoires){ "\u000A" }Prochain cadre ({ $next }) : à { $next_games } parties et { $next_wins } victoires
DeckTierTooltipMax = Rang du deck palier { $level }/11 : { $title } (palier maximal !){ "\u000A" }{ $games } parties · { $wins } victoires ({ $rate }% de victoires)
BuildCardFavDeckChip = ★ Favori du deck
BuildCardFavGlobalChip = ★ Favori général
BuildCardFavDeckItem = Favori (ce deck)
BuildCardFavGlobalItem = Favori (général)
BuildFavGlobalShort = Gén.
BuildFavDeckTip = Afficher uniquement les favoris de ce deck
BuildFavGlobalChip = ★ Général
BuildFavGlobalTip = Afficher uniquement les cartes favorites générales
BuildGroupByType = Par type
BuildViewList = Vue en liste
BuildViewGrid = Vue en grille
BuildViewCompact = Vue compacte
BuildSortCriterionTip = Choisir le critère de tri
BuildSortDirAscTip = Sens du tri : croissant (cliquer pour décroissant)
BuildSortDirDescTip = Sens du tri : décroissant (cliquer pour réinitialiser)
BuildSortDirUnsetTip = Sens du tri : ordre par défaut (cliquer pour croissant)
BuildVariantsTitle = Variantes de format de ce deck
BuildVariantSave = + Enregistrer l’état comme variante { $format }
BuildVariantsNote = Conservez des listes adaptées de ce deck pour plusieurs formats à la fois. Chaque variante est vérifiée selon son format et sa liste d’interdictions.
BuildVariantLegal = Autorisé
BuildVariantIssues =
    { $count } { $count ->
        [one] problème
       *[other] problèmes
    }
BuildVariantUnchecked = Non vérifié
BuildVariantActivate = Activer
BuildStatAvgMana = VALEUR DE MANA MOYENNE
BuildStatManaSub =
    Σ { $total } mana · { $spells } { $spells ->
        [one] sort
       *[other] sorts
    }
BuildStatLandShare = PART DE TERRAINS
BuildStatInstantSpeed = VITESSE ÉPHÉMÈRE
BuildStatLegendary =
    { $count } { $count ->
        [one] carte légendaire
       *[other] cartes légendaires
    }
BuildStatRecord = RÉSULTATS ET RANG
BuildStatNoGames = 0 partie
BuildStatRecordLine = { $wins }V / { $games }P ({ $percent }%)
BuildStatTierLine = Palier { $level }/11 · { $title }
BuildPipsVsSources = Symboles de coût et sources de mana
BuildPipsDetail =
    { $pips } { $pips ->
        [one] symbole
       *[other] symboles
    } · { $sources } { $sources ->
        [one] source
       *[other] sources
    }
BuildRarityDistribution = Répartition des raretés
BuildOddsHead = Probabilités de main de départ (7 cartes) et simulateur
BuildOddsText = ≥ 2 terrains : { $two_plus }% · 2–4 terrains : { $two_to_four }% · jeu VM ≤ 2 : { $early }%
BuildHandSummary =
    Main piochée : { $lands } { $lands ->
        [one] terrain
       *[other] terrains
    } · { $spells } { $spells ->
        [one] carte non-terrain
       *[other] cartes non-terrain
    }
DecksAllFormats = Tous les formats
DeckWithCommander =
    { $cards } + { $commanders } { $commanders ->
        [one] commander
       *[other] commanders
    }
BuildStatsBesideCommander = sans commander
