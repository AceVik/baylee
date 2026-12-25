BuildRailType = 卡牌类别
BuildRailMana = 法术力值
BuildRailShow = 显示
BuildAlsoNarrowing = 也在筛选：{ $chips }
BuildChoosePrinting = 选择版本…
BuildOpenCard = 打开卡牌
BuildAddToMain = 加入主牌
BuildAddToSide = 加入 Sideboard
BuildMoveToSide = 移至 Sideboard
BuildMoveToMain = 移至主牌
BuildRemoveAll = 全部移除
BuildHintMove = 移动
BuildHintAdd = 添加
BuildHintOther = 另一列表
BuildHintSearch = 搜索
BuildHintPreview = 卡牌
BuildCommander = Commander
BuildNoCommander = 无
BuildChoose = 选择
BuildPartner = 搭档
BuildTabMain = 主牌
BuildTabSide = Sideboard
BuildTabStats = 统计
BuildByType = 按类别
BuildByManaValue = 按法术力值
BuildByColour = 按颜色
BuildCollapseAll = 全部折叠
BuildExpandAll = 全部展开
BuildManaValue = 法术力值 { $mana_value }
BuildManaValueUp = 法术力值 { $mana_value }+
BuildMulticolour = 多色
BuildShakyOne = 1 张牌尚未完全实现
BuildShakyMany = { $count } 张牌尚未完全实现
BuildManaCurve = 法术力曲线
BuildCurveNote = 非地牌按法术力值统计
BuildCurveLit = 已高亮 { $card_type }
BuildColourPips = 颜色符号
BuildLandShare = { $count } / { $total }
BuildDrawSeven = 抓七张
BuildDrawNote = 每次点击重新洗牌 · 不会从 Deck 移除卡牌
BuildStatsEmpty = 添加卡牌以查看 Deck 的统计数据
BuildLastAdded = 最近添加
BuildPanePool = 牌池
BuildPaneDeck = Deck
BuildNoCatalog = 此 Gateway 没有卡牌搜索 – 牌池仅显示编译内置的卡牌
DeckTileIllegal = 不合法
BuildSyntaxList = 在此禁牌表上
DeckTierUnranked = 未测试
DeckTierInitiate = 赤铜新秀
DeckTierApprentice = 黑铁学徒
DeckTierAdept = 青铜能手
DeckTierVanguard = 白银先锋
DeckTierTactician = 翡翠战术家
DeckTierChampion = 蓝宝石冠军
DeckTierMaster = 黄金大师
DeckTierGrandmaster = 红宝石宗师
DeckTierArchmage = 紫晶大法师
DeckTierMythic = 秘稀火花
DeckTierTranscendent = 乙太永恒者
DeckTierTooltipNext = Deck 段位等级 { $level }/11：{ $title }{ "\u000A" }{ $games } 场 · { $wins } 胜（胜率 { $rate }%）{ "\u000A" }下一边框（{ $next }）：达到 { $next_games } 场且 { $next_wins } 胜
DeckTierTooltipMax = Deck 段位等级 { $level }/11：{ $title }（最高等级！）{ "\u000A" }{ $games } 场 · { $wins } 胜（胜率 { $rate }%）
BuildCardFavDeckChip = ★ 此 Deck 收藏
BuildCardFavGlobalChip = ★ 通用收藏
BuildCardFavDeckItem = 收藏（此 Deck）
BuildCardFavGlobalItem = 收藏（通用）
BuildFavGlobalShort = 通用
BuildFavDeckTip = 只显示此 Deck 的收藏
BuildFavGlobalChip = ★ 通用
BuildFavGlobalTip = 只显示通用卡牌收藏
BuildGroupByType = 按类别
BuildViewList = 列表视图
BuildViewGrid = 网格视图
BuildViewCompact = 紧凑视图
BuildSortCriterionTip = 选择排序条件
BuildSortDirAscTip = 排序方向：升序（点击切换为降序）
BuildSortDirDescTip = 排序方向：降序（点击取消设置）
BuildSortDirUnsetTip = 排序方向：默认（点击切换为升序）
BuildVariantsTitle = 此 Deck 的赛制变体
BuildVariantSave = + 将当前状态保存为 { $format } 变体
BuildVariantsNote = 同时为多个赛制保存此 Deck 的定制牌表。每个变体都会按其赛制和禁牌表验证。
BuildVariantLegal = 合法
BuildVariantIssues =
    { $count } 个{ $count ->
       *[other] 问题
    }
BuildVariantUnchecked = 未检查
BuildVariantActivate = 启用
BuildStatAvgMana = 平均法术力值
BuildStatManaSub =
    共 { $total } 点法术力 · { $spells } 个{ $spells ->
       *[other] 咒语
    }
BuildStatLandShare = 地牌比例
BuildStatInstantSpeed = 瞬间时机
BuildStatLegendary =
    { $count } 张{ $count ->
       *[other] 传奇牌
    }
BuildStatRecord = 战绩与段位
BuildStatNoGames = 0 场
BuildStatRecordLine = { $wins } 胜 / { $games } 场（{ $percent }%）
BuildStatTierLine = 等级 { $level }/11 · { $title }
BuildPipsVsSources = 费用符号与法术力来源
BuildPipsDetail =
    { $pips } 个{ $pips ->
       *[other] 符号
    } · { $sources } 个{ $sources ->
       *[other] 来源
    }
BuildRarityDistribution = 稀有度分布
BuildOddsHead = 起始手牌概率（7 张）与模拟器
BuildOddsText = ≥ 2 张地：{ $two_plus }% · 2–4 张地：{ $two_to_four }% · 可使用 MV ≤ 2 的牌：{ $early }%
BuildHandSummary =
    抓到的手牌：{ $lands } 张{ $lands ->
       *[other] 地
    } · { $spells } 张{ $spells ->
       *[other] 非地牌
    }
DecksAllFormats = 所有赛制
DeckWithCommander = { $cards } + { $commanders } Commander
BuildStatsBesideCommander = 不含 Commander
