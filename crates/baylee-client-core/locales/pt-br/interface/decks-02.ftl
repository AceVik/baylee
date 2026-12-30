BuildRailType = Tipo de card
BuildRailMana = Valor de mana
BuildRailShow = Mostrar
BuildAlsoNarrowing = também filtrando: { $chips }
BuildChoosePrinting = Escolher edição…
BuildOpenCard = Abrir card
BuildAddToMain = Adicionar ao principal
BuildAddToSide = Adicionar ao sideboard
BuildMoveToSide = Mover para sideboard
BuildMoveToMain = Mover para principal
BuildRemoveAll = Remover todos
BuildHintMove = mover
BuildHintAdd = adicionar
BuildHintOther = outra lista
BuildHintSearch = buscar
BuildHintPreview = card
BuildCommander = Commander
BuildNoCommander = nenhum
BuildChoose = Escolher
BuildPartner = Parceiro
BuildTabMain = Principal
BuildTabSide = Sideboard
BuildTabStats = Estatísticas
BuildByType = Por tipo
BuildByManaValue = Por valor de mana
BuildByColour = Por cor
BuildCollapseAll = Recolher tudo
BuildExpandAll = Expandir tudo
BuildManaValue = Valor de mana { $mana_value }
BuildManaValueUp = Valor de mana { $mana_value }+
BuildMulticolour = Multicolorido
BuildShakyOne = 1 card não está totalmente implementado
BuildShakyMany = { $count } cards não estão totalmente implementados
BuildManaCurve = Curva de mana
BuildCurveNote = cards que não são terrenos por valor de mana
BuildCurveLit = { $card_type } em destaque
BuildColourPips = Símbolos de mana
BuildLandShare = { $count } de { $total }
BuildDrawSeven = Comprar sete
BuildDrawNote = novo embaralhamento a cada clique · nenhum card sai do deck
BuildStatsEmpty = Adicione cards para ver os números do deck
BuildLastAdded = Adicionados recentemente
BuildPanePool = Catálogo
BuildPaneDeck = Deck
BuildNoCatalog = Este gateway não tem busca de cards – o catálogo mostra apenas os cards compilados
DeckTileIllegal = Inválido
BuildSyntaxList = nesta lista de banimentos
DeckTierUnranked = Não testado
DeckTierInitiate = Iniciado de Cobre
DeckTierApprentice = Aprendiz de Ferro
DeckTierAdept = Adepto de Bronze
DeckTierVanguard = Vanguarda de Prata
DeckTierTactician = Estrategista de Esmeralda
DeckTierChampion = Campeão de Safira
DeckTierMaster = Mestre de Ouro
DeckTierGrandmaster = Grão-mestre de Rubi
DeckTierArchmage = Arquimago de Ametista
DeckTierMythic = Centelha Mítica
DeckTierTranscendent = Eterno do Éter
DeckTierTooltipNext = Nível do deck { $level }/11: { $title }{ "\u000A" }{ $games } jogos · { $wins } vitórias ({ $rate }% de vitórias){ "\u000A" }Próxima moldura ({ $next }): com { $next_games } jogos e { $next_wins } vitórias
DeckTierTooltipMax = Nível do deck { $level }/11: { $title } (nível máximo!){ "\u000A" }{ $games } jogos · { $wins } vitórias ({ $rate }% de vitórias)
BuildCardFavDeckChip = ★ Favorito do deck
BuildCardFavGlobalChip = ★ Favorito geral
BuildCardFavDeckItem = Favorito (neste deck)
BuildCardFavGlobalItem = Favorito (geral)
BuildFavGlobalShort = Geral
BuildFavDeckTip = Mostrar apenas favoritos deste deck
BuildFavGlobalChip = ★ Geral
BuildFavGlobalTip = Mostrar apenas cards favoritos gerais
BuildGroupByType = Por tipo
BuildViewList = Lista
BuildViewGrid = Grade
BuildViewCompact = Compacto
BuildSortCriterionTip = Escolher critério de ordenação
BuildSortDirAscTip = Ordem: Crescente (pressione para decrescente)
BuildSortDirDescTip = Ordem: Decrescente (pressione para limpar)
BuildSortDirUnsetTip = Ordem: Padrão (pressione para crescente)
BuildVariantsTitle = Variantes de formato deste deck
BuildVariantSave = + Salvar estado como variante de { $format }
BuildVariantsNote = Guarde listas adaptadas deste deck para vários formatos. Cada variante é validada pelo formato e lista de banimentos.
BuildVariantLegal = Válido
BuildVariantIssues =
    { $count } { $count ->
        [one] problema
       *[other] problemas
    }
BuildVariantUnchecked = Não verificado
BuildVariantActivate = Ativar
BuildStatAvgMana = VALOR DE MANA MÉDIO
BuildStatManaSub =
    Σ { $total } mana · { $spells } { $spells ->
        [one] mágica
       *[other] mágicas
    }
BuildStatLandShare = PROPORÇÃO DE TERRENOS
BuildStatInstantSpeed = VELOCIDADE INSTANTÂNEA
BuildStatLegendary =
    { $count } { $count ->
        [one] card lendário
       *[other] cards lendários
    }
BuildStatRecord = RESULTADOS E CLASSIFICAÇÃO
BuildStatNoGames = 0 jogos
BuildStatRecordLine = { $wins }V / { $games }J ({ $percent }%)
BuildStatTierLine = Nível { $level }/11 · { $title }
BuildPipsVsSources = Símbolos de custo vs. fontes de mana
BuildPipsDetail =
    { $pips } { $pips ->
        [one] símbolo
       *[other] símbolos
    } · { $sources } { $sources ->
        [one] fonte
       *[other] fontes
    }
BuildRarityDistribution = Distribuição de raridade
BuildOddsHead = Chances da mão inicial (7 cards) e simulador
BuildOddsText = ≥ 2 terrenos: { $two_plus }% · 2–4 terrenos: { $two_to_four }% · jogada VM ≤ 2: { $early }%
BuildHandSummary =
    Mão comprada: { $lands } { $lands ->
        [one] terreno
       *[other] terrenos
    } · { $spells } { $spells ->
        [one] não terreno
       *[other] não terrenos
    }
DecksAllFormats = Todos os formatos
DeckWithCommander =
    { $cards } + { $commanders } { $commanders ->
        [one] comandante
       *[other] comandantes
    }
BuildStatsBesideCommander = sem comandante
