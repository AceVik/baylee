BuildRailType = Tipo de carta
BuildRailMana = Valor de maná
BuildRailShow = Mostrar
BuildAlsoNarrowing = también filtran: { $chips }
BuildChoosePrinting = Elegir edición…
BuildOpenCard = Abrir carta
BuildAddToMain = Añadir al principal
BuildAddToSide = Añadir al sideboard
BuildMoveToSide = Mover al sideboard
BuildMoveToMain = Mover al principal
BuildRemoveAll = Quitar todas
BuildHintMove = mover
BuildHintAdd = añadir
BuildHintOther = otra lista
BuildHintSearch = buscar
BuildHintPreview = carta
BuildCommander = Commander
BuildNoCommander = ninguno
BuildChoose = Elegir
BuildPartner = Camarada
BuildTabMain = Principal
BuildTabSide = Sideboard
BuildTabStats = Estadísticas
BuildByType = Por tipo
BuildByManaValue = Por valor de maná
BuildByColour = Por color
BuildCollapseAll = Contraer todo
BuildExpandAll = Expandir todo
BuildManaValue = Valor de maná { $mana_value }
BuildManaValueUp = Valor de maná { $mana_value }+
BuildMulticolour = Multicolor
BuildShakyOne = 1 carta no está completamente implementada
BuildShakyMany = { $count } cartas no están completamente implementadas
BuildManaCurve = Curva de maná
BuildCurveNote = cartas que no son tierras por valor de maná
BuildCurveLit = { $card_type } resaltado
BuildColourPips = Símbolos de color
BuildLandShare = { $count } de { $total }
BuildDrawSeven = Robar siete
BuildDrawNote = se baraja de nuevo cada vez · ninguna carta sale del deck
BuildStatsEmpty = Añade cartas para ver las cifras del deck
BuildLastAdded = Añadidas recientemente
BuildPanePool = Catálogo
BuildPaneDeck = Deck
BuildNoCatalog = Este gateway no tiene búsqueda de cartas – el catálogo muestra solo las cartas compiladas
DeckTileIllegal = No legal
BuildSyntaxList = en esta lista de prohibidas
DeckTierUnranked = Sin probar
DeckTierInitiate = Iniciado de cobre
DeckTierApprentice = Aprendiz de hierro
DeckTierAdept = Adepto de bronce
DeckTierVanguard = Vanguardia de plata
DeckTierTactician = Estratega de esmeralda
DeckTierChampion = Campeón de zafiro
DeckTierMaster = Maestro dorado
DeckTierGrandmaster = Gran maestro de rubí
DeckTierArchmage = Archimago de amatista
DeckTierMythic = Chispa mítica
DeckTierTranscendent = Eterno del éter
DeckTierTooltipNext = Nivel de rango del deck { $level }/11: { $title }{ "\u000A" }{ $games } partidas · { $wins } victorias ({ $rate }% de victorias){ "\u000A" }Siguiente marco ({ $next }): con { $next_games } partidas y { $next_wins } victorias
DeckTierTooltipMax = Nivel de rango del deck { $level }/11: { $title } (¡nivel máximo!){ "\u000A" }{ $games } partidas · { $wins } victorias ({ $rate }% de victorias)
BuildCardFavDeckChip = ★ Favorita del deck
BuildCardFavGlobalChip = ★ Favorita general
BuildCardFavDeckItem = Favorita (este deck)
BuildCardFavGlobalItem = Favorita (general)
BuildFavGlobalShort = Gen.
BuildFavDeckTip = Mostrar solo favoritas de este deck
BuildFavGlobalChip = ★ General
BuildFavGlobalTip = Mostrar solo cartas favoritas generales
BuildGroupByType = Por tipo
BuildViewList = Vista de lista
BuildViewGrid = Vista de cuadrícula
BuildViewCompact = Vista compacta
BuildSortCriterionTip = Elegir criterio de ordenación
BuildSortDirAscTip = Dirección: ascendente (pulsa para descendente)
BuildSortDirDescTip = Dirección: descendente (pulsa para quitar)
BuildSortDirUnsetTip = Dirección: orden predeterminado (pulsa para ascendente)
BuildVariantsTitle = Variantes de formato de este deck
BuildVariantSave = + Guardar estado como variante de { $format }
BuildVariantsNote = Guarda listas de cartas adaptadas de este deck para varios formatos a la vez. Cada variante se valida según su formato y lista de prohibidas.
BuildVariantLegal = Legal
BuildVariantIssues =
    { $count } { $count ->
        [one] problema
       *[other] problemas
    }
BuildVariantUnchecked = Sin comprobar
BuildVariantActivate = Activar
BuildStatAvgMana = VALOR DE MANÁ MEDIO
BuildStatManaSub =
    Σ { $total } manás · { $spells } { $spells ->
        [one] hechizo
       *[other] hechizos
    }
BuildStatLandShare = PROPORCIÓN DE TIERRAS
BuildStatInstantSpeed = VELOCIDAD DE INSTANTÁNEO
BuildStatLegendary =
    { $count } { $count ->
        [one] carta legendaria
       *[other] cartas legendarias
    }
BuildStatRecord = RESULTADOS Y RANGO
BuildStatNoGames = 0 partidas
BuildStatRecordLine = { $wins }V / { $games }P ({ $percent }%)
BuildStatTierLine = Nivel { $level }/11 · { $title }
BuildPipsVsSources = Símbolos de coste frente a fuentes de maná
BuildPipsDetail =
    { $pips } { $pips ->
        [one] símbolo
       *[other] símbolos
    } · { $sources } { $sources ->
        [one] fuente
       *[other] fuentes
    }
BuildRarityDistribution = Distribución por rareza
BuildOddsHead = Probabilidades de mano inicial (7 cartas) y simulador
BuildOddsText = ≥ 2 tierras: { $two_plus }% · 2–4 tierras: { $two_to_four }% · jugada VM ≤ 2: { $early }%
BuildHandSummary =
    Mano robada: { $lands } { $lands ->
        [one] tierra
       *[other] tierras
    } · { $spells } { $spells ->
        [one] otra carta
       *[other] otras cartas
    }
DecksAllFormats = Todos los formatos
DeckWithCommander =
    { $cards } + { $commanders } { $commanders ->
        [one] comandante
       *[other] comandantes
    }
BuildStatsBesideCommander = sin comandante
