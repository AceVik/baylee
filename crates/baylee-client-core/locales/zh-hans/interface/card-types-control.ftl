KindSorcery = 法术
KindArtifact = 神器
KindKindred = 部族
KindEnchantment = 结界
KindPlaneswalker = 鹏洛客
KindBattle = 战役
KindLand = 地
KindOther = 其他
GroupCreatures = 生物
GroupPlaneswalkers = 鹏洛客
GroupInstants = 瞬间
GroupSorceries = 法术
GroupArtifacts = 神器
GroupEnchantments = 结界
GroupBattles = 战役
GroupLands = 地
GroupOther = 其他
SortName = A–Z
SortCost = 费用
SortType = 类别
SortBy = 排序：{ $order }
PaneCards = 卡牌（{ $count }）
PaneDeck = Deck（{ $count } / { $sideboard }）
LeaveWithoutSaving = 不保存并离开
BackToDecks = ‹ Deck
EditingADeck = 编辑 Deck
ANewDeck = 新建 Deck
SaveDeck = 保存 Deck
HideFilters = 隐藏筛选
ShowFilters = 筛选
ClearFilters = 清除
PoolTally = { $count } / { $total } 张牌{ $suffix }
PoolNarrow = { " " }– 显示 { $count } 张，继续输入以缩小范围
NothingMatches = 没有匹配结果 – 请减少筛选条件
NoPrintings = 没有版本
LookingForPrintings = 正在查找其他版本…
NoCatalogOnlyThis = 无法加载其他版本。正在显示参考版本。
ReferencePrinting = 参考版本
AllSets = 全部
FinishPlain = 普通
FinishFoil = 闪卡
FinishEtched = 镀膜
AddPrinting = 添加
CountInZone = { $zone } 中有 { $count } 张
ZoneDeck = Deck
ZoneSideboard = Sideboard
NoArtForPrinting = 此版本没有插画
NoRulesText = 无规则文字 – 此 Gateway 没有卡牌目录
NotAsPrinted = { $coverage } – 此牌的行为与牌面不符
AddToDeck = + Deck
AddToSideboard = + Sideboard
MoveToSideboard = → Sideboard
MoveToDeck = → Deck
RemoveCard = 移除
IsCommander = Commander ✓
SetCommander = 设为 Commander
HeldInDeck = Deck 中有 { $count } 张
HeldInSideboard = Sideboard 中有 { $count } 张
HeldInBoth = Deck 中有 { $count } 张，Sideboard 中有 { $sideboard } 张
CoverageGenerated = 未测试
CoveragePartial = 部分实现
CoverageStub = 占位
TabMain = 主牌 { $count }
TabSide = Sideboard { $count }
EmptyTheDeck = 清空 Deck
DroppedCards = 已移除：{ $card }
TooManyLines = 每个列表最多 { $count } 种不同的牌。
TooManyCards = 每个列表最多 { $count } 张牌。
CardGoneFromPool = { $card } 已不在牌池中。
CommanderNoLongerEligible = { $card } 已不能担任 Commander – 此 Deck 保存后将没有 Commander。
ThinOnLands =
    { $count ->
       *[other] 对于这条曲线，{ $total } 张牌中只有 { $count } 张地偏少。
    }
ShakyCards =
    { $count ->
       *[other] { $count } 张牌尚未完全实现，行为与牌面不符：{ $names }。
    }
CardUnderneath = 下方
CardAttached = 已结附
WaitingForPlayer = 等待 { $player }
WaitingForPlayers = 等待 { $count } 名玩家
WaitingForHeldSeat = 等待系统 – { $player } 已离开
DeclinePayment = 不支付
DeclinePaymentCast = 不支付 – 咒语返回
DeclinePact = 不支付 – 你输掉游戏
AiSaidHead = { $player } 正在思考
AiSaidThinking = 推理：{ $thought }
AiSaidChose = 已选择：{ $choice }
AiSaidCost =
    { $count ->
       *[other] { $count } 个 Token，{ $seconds } 秒
    }
MaskChoose = 选择一张生物牌以面朝下施放（X = { $x }），或拒绝
MaskReceipt = 实际支付的法术力：{ $mana }；固定起动费用：{ $fixed_cost }
CommandChoose = 选择该玩家若能使用就必须使用的牌
ConfirmFaceDown = 面朝下施放
DeclineCast = 拒绝施放
TextReplacementSummary = 字词替换：{ $from } → { $to }
TextOldWord = 原词
TextNewWord = 新词
RequiredManaProgress =
    { $count ->
       *[other] 必须 – 已完成 { $count } 次起动
    }
DecidingFor = 你替 { $player } 决定
ForPlayer = 替 { $player } 决定：{ $question }
ControlTakesYourTurn = { $player } 操控你的回合
ControlDecidesForYou = { $player } 替你决定
ControlDecidesForOther = { $controller } 替 { $player } 决定
ControlUnderYours = 被操控
ControlUnderYoursShown = 已显示
