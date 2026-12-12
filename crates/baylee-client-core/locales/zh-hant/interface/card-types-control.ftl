KindSorcery = 巫術
KindArtifact = 神器
KindKindred = 同族
KindEnchantment = 結界
KindPlaneswalker = 鵬洛客
KindBattle = 戰役
KindLand = 地
KindOther = 其他
GroupCreatures = 生物
GroupPlaneswalkers = 鵬洛客
GroupInstants = 瞬間
GroupSorceries = 巫術
GroupArtifacts = 神器
GroupEnchantments = 結界
GroupBattles = 戰役
GroupLands = 地
GroupOther = 其他
SortName = A–Z
SortCost = 費用
SortType = 類別
SortBy = 排序：{ $order }
PaneCards = 卡牌（{ $count }）
PaneDeck = Deck（{ $count } / { $sideboard }）
LeaveWithoutSaving = 不儲存並離開
BackToDecks = ‹ Deck
EditingADeck = 編輯 Deck
ANewDeck = 新 Deck
SaveDeck = 儲存 Deck
HideFilters = 隱藏篩選
ShowFilters = 篩選
ClearFilters = 清除
PoolTally = { $total } 張牌中有 { $count } 張{ $suffix }
PoolNarrow = { " " }– 顯示 { $count } 張，繼續輸入以縮小範圍
NothingMatches = 沒有符合的結果 – 請減少篩選條件
NoPrintings = 沒有版本
LookingForPrintings = 正在尋找其他版本…
NoCatalogOnlyThis = 無法載入其他版本。顯示參考版本。
ReferencePrinting = 參考版本
AllSets = 全部
FinishPlain = 一般
FinishFoil = 閃卡
FinishEtched = 蝕刻
AddPrinting = 新增
CountInZone = { $zone } 中有 { $count } 張
ZoneDeck = Deck
ZoneSideboard = Sideboard
NoArtForPrinting = 此版本沒有圖片
NoRulesText = 沒有規則敘述 – 此 Gateway 沒有卡牌目錄
NotAsPrinted = { $coverage } – 此牌的運作與印刷內容不同
AddToDeck = + Deck
AddToSideboard = + Sideboard
MoveToSideboard = → Sideboard
MoveToDeck = → Deck
RemoveCard = 移除
IsCommander = 指揮官 ✓
SetCommander = 設為指揮官
HeldInDeck = Deck 中有 { $count } 張
HeldInSideboard = Sideboard 中有 { $count } 張
HeldInBoth = Deck 中有 { $count } 張，Sideboard 中有 { $sideboard } 張
CoverageGenerated = 未測試
CoveragePartial = 部分實作
CoverageStub = 尚未實作
TabMain = 主牌 { $count }
TabSide = Sideboard { $count }
EmptyTheDeck = 清空 Deck
DroppedCards = 已移除：{ $card }
TooManyLines = 每個清單最多 { $count } 種不同的牌。
TooManyCards = 每個清單最多 { $count } 張牌。
CardGoneFromPool = { $card } 已不在牌池中。
CommanderNoLongerEligible = { $card } 已不能作為指揮官 – 此 Deck 儲存後將沒有指揮官。
ThinOnLands =
    { $count ->
       *[other] { $total } 張牌中有 { $count } 張地，對此曲線而言偏少。
    }
ShakyCards =
    { $count ->
       *[other] { $count } 張牌尚未完全實作，運作將與印刷內容不同：{ $names }。
    }
CardUnderneath = 下方
CardAttached = 結附
WaitingForPlayer = 等待 { $player }
WaitingForPlayers = 等待 { $count } 位玩家
WaitingForHeldSeat = 等待電腦 – { $player } 暫時離開
DeclinePayment = 不支付
DeclinePaymentCast = 不支付 – 咒語會退回
DeclinePact = 不支付 – 你會輸掉遊戲
AiSaidHead = { $player } 正在思考
AiSaidThinking = 推理：{ $thought }
AiSaidChose = 已選擇：{ $choice }
AiSaidCost =
    { $count ->
       *[other] { $count } 個 Token，{ $seconds } 秒
    }
MaskChoose = 選擇一張生物牌以面朝下施放（X = { $x }），或放棄
MaskReceipt = 實際支付的魔法力：{ $mana }；固定起動費用：{ $fixed_cost }
CommandChoose = 選擇該玩家若能使用就必須使用的牌
ConfirmFaceDown = 面朝下施放
DeclineCast = 放棄施放
TextReplacementSummary = 文字變更：{ $from } → { $to }
TextOldWord = 原文字
TextNewWord = 新文字
RequiredManaProgress =
    { $count ->
       *[other] 必須執行 – 已完成 { $count } 次起動
    }
DecidingFor = 你替 { $player } 決定
ForPlayer = 替 { $player } 決定：{ $question }
ControlTakesYourTurn = { $player } 操控你的回合
ControlDecidesForYou = { $player } 替你決定
ControlDecidesForOther = { $controller } 替 { $player } 決定
ControlUnderYours = 被操控
ControlUnderYoursShown = 已展示
