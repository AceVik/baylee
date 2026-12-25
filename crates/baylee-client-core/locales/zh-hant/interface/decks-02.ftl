BuildRailType = 卡牌類別
BuildRailMana = 魔法力值
BuildRailShow = 顯示
BuildAlsoNarrowing = 也在篩選：{ $chips }
BuildChoosePrinting = 選擇版本…
BuildOpenCard = 開啟卡牌
BuildAddToMain = 加入主牌
BuildAddToSide = 加入 Sideboard
BuildMoveToSide = 移至 Sideboard
BuildMoveToMain = 移至主牌
BuildRemoveAll = 全部移除
BuildHintMove = 移動
BuildHintAdd = 加入
BuildHintOther = 其他清單
BuildHintSearch = 搜尋
BuildHintPreview = 卡牌
BuildCommander = 指揮官
BuildNoCommander = 無
BuildChoose = 選擇
BuildPartner = 拍檔
BuildTabMain = 主牌
BuildTabSide = Sideboard
BuildTabStats = 統計
BuildByType = 依類別
BuildByManaValue = 依魔法力值
BuildByColour = 依顏色
BuildCollapseAll = 全部收合
BuildExpandAll = 全部展開
BuildManaValue = 魔法力值 { $mana_value }
BuildManaValueUp = 魔法力值 { $mana_value }+
BuildMulticolour = 多色
BuildShakyOne = 1 張牌尚未完全實作
BuildShakyMany = { $count } 張牌尚未完全實作
BuildManaCurve = 魔法力曲線
BuildCurveNote = 依魔法力值排列的非地牌
BuildCurveLit = 已突顯 { $card_type }
BuildColourPips = 顏色符號
BuildLandShare = { $count } / { $total }
BuildDrawSeven = 抽七張
BuildDrawNote = 每次按下都重新洗牌 · 沒有牌離開 Deck
BuildStatsEmpty = 加入卡牌以查看 Deck 的數據
BuildLastAdded = 最近加入
BuildPanePool = 牌池
BuildPaneDeck = Deck
BuildNoCatalog = 此 Gateway 沒有卡牌搜尋功能 – 牌池只顯示編譯進來的卡牌
DeckTileIllegal = 不合法
BuildSyntaxList = 在此禁牌表上
DeckTierUnranked = 未測試
DeckTierInitiate = 赤銅初學者
DeckTierApprentice = 鐵之學徒
DeckTierAdept = 青銅能手
DeckTierVanguard = 白銀先鋒
DeckTierTactician = 翡翠戰術家
DeckTierChampion = 藍寶石冠軍
DeckTierMaster = 黃金大師
DeckTierGrandmaster = 紅寶石宗師
DeckTierArchmage = 紫水晶大法師
DeckTierMythic = 秘稀火花
DeckTierTranscendent = 乙太永恆者
DeckTierTooltipNext = Deck 排名階級 { $level }/11：{ $title }{ "\u000A" }{ $games } 場 · { $wins } 勝（勝率 { $rate }%）{ "\u000A" }下一個框飾（{ $next }）：達到 { $next_games } 場及 { $next_wins } 勝
DeckTierTooltipMax = Deck 排名階級 { $level }/11：{ $title }（最高階！）{ "\u000A" }{ $games } 場 · { $wins } 勝（勝率 { $rate }%）
BuildCardFavDeckChip = ★ Deck 最愛
BuildCardFavGlobalChip = ★ 一般最愛
BuildCardFavDeckItem = 最愛（此 Deck）
BuildCardFavGlobalItem = 最愛（一般）
BuildFavGlobalShort = 一般
BuildFavDeckTip = 只顯示此 Deck 的最愛
BuildFavGlobalChip = ★ 一般
BuildFavGlobalTip = 只顯示一般卡牌最愛
BuildGroupByType = 依類別
BuildViewList = 清單檢視
BuildViewGrid = 網格檢視
BuildViewCompact = 精簡檢視
BuildSortCriterionTip = 選擇排序條件
BuildSortDirAscTip = 排序方向：遞增（點選切換遞減）
BuildSortDirDescTip = 排序方向：遞減（點選取消設定）
BuildSortDirUnsetTip = 排序方向：預設順序（點選切換遞增）
BuildVariantsTitle = 此 Deck 的賽制變體
BuildVariantSave = + 將目前狀態儲存為 { $format } 變體
BuildVariantsNote = 為此 Deck 同時儲存多種賽制專用的卡牌清單。每個變體都會依其賽制和禁牌表驗證。
BuildVariantLegal = 合法
BuildVariantIssues =
    { $count } { $count ->
       *[other] 個問題
    }
BuildVariantUnchecked = 未檢查
BuildVariantActivate = 啟用
BuildStatAvgMana = 平均魔法力值
BuildStatManaSub =
    Σ { $total } 點魔法力 · { $spells } { $spells ->
       *[other] 個咒語
    }
BuildStatLandShare = 地牌比例
BuildStatInstantSpeed = 瞬間時機
BuildStatLegendary =
    { $count } { $count ->
       *[other] 張傳奇牌
    }
BuildStatRecord = 戰績與排名
BuildStatNoGames = 0 場
BuildStatRecordLine = { $wins } 勝 / { $games } 場（{ $percent }%）
BuildStatTierLine = 階級 { $level }/11 · { $title }
BuildPipsVsSources = 費用符號與魔法力來源
BuildPipsDetail =
    { $pips } { $pips ->
       *[other] 個符號
    } · { $sources } { $sources ->
       *[other] 個來源
    }
BuildRarityDistribution = 稀有度分布
BuildOddsHead = 起始手牌機率（7 張）與模擬器
BuildOddsText = ≥ 2 張地：{ $two_plus }% · 2–4 張地：{ $two_to_four }% · 可使用 MV ≤ 2 的牌：{ $early }%
BuildHandSummary =
    抽到的手牌：{ $lands } { $lands ->
       *[other] 張地
    } · { $spells } { $spells ->
       *[other] 張非地牌
    }
DecksAllFormats = 所有賽制
DeckWithCommander = { $cards } + { $commanders } 指揮官
BuildStatsBesideCommander = 不含指揮官
