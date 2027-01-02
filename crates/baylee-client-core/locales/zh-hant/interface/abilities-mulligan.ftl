BuybackPriceLife = 支付 { $amount } 點生命
BuybackPriceSacrifice =
    { $count ->
       *[other] 犧牲 { $count } 個永久物
    }
BuybackPriceDiscard =
    { $count ->
       *[other] 棄掉 { $count } 張牌
    }
BuybackPriceDiscardRandom =
    { $count ->
       *[other] 隨機棄掉 { $count } 張牌
    }
SuspendCard = 延緩
PileRow = 牌堆 { $pile }：{ $cards }
EmptyPile = 沒有牌
DifferentManaValues = 選擇魔法力值各不相同的目標
RiotAsk = 暴動：進戰場時放置一個 +1/+1 指示物？（選否則改為獲得敏捷）
RiotAskNamed = 暴動（{ $permanent }）：進戰場時放置一個 +1/+1 指示物？（選否則改為獲得敏捷）
UnleashAsk = 釋放：進戰場時放置一個 +1/+1 指示物？（有 +1/+1 指示物時不能阻擋）
UnleashAskNamed = 釋放（{ $permanent }）：進戰場時放置一個 +1/+1 指示物？（有 +1/+1 指示物時不能阻擋）
HudSuspected = 遭懷疑
HudMonstrous = 已蛻化
HudRenowned = 具威名
HudSaddled = 已鞍乘
HudSolved = 已解決
HudHarnessed = 已啟用
HudGoaded = 被煽惑
HudGoadedRule = 被煽惑：每次戰鬥若能攻擊則必須攻擊，且若能則必須攻擊煽惑它的牌手以外的牌手
HudReturning = 會自行返回
AlreadyMonstrous = 已蛻化：不會再有效果
AlreadyHarnessed = 已啟用：不會再有效果
HudDoesNotUntap = 不重置
OpeningHandBattlefieldAsk = 起始手牌：讓此牌在戰場上開始遊戲？
OpeningHandRevealAsk = 起始手牌：從起始手牌展示此牌？
HintClickHand = 點選手牌
HintClickBoard = 點選你要選的項目
HintTypeToFilter = 輸入文字以縮小清單範圍
NoAbilities = 沒有異能
LevelShort = LV { $level }
LevelLong = 等級 { $level }
ClassLevel = 職業等級 { $level }
AdditionalVoteAsk = 額外投票一次？
SearchLibraryAsk = 搜尋你的牌庫，之後將其洗牌？選否則只搜尋你的墳墓場。
FilterPlaceholder = 輸入以搜尋…
PutInOrder = 排列順序
OrderGraveyard = 排列墳墓場中的牌：第一張在最上方
OrderOnTop = 將這些牌放回頂端：第一張成為最上面一張牌
OrderOnBottom = 將這些牌放到底：最後一張位於最底
OrderOnTopOf = 將這些牌放回 { $player } 牌庫頂：第一張成為最上面一張牌
OrderOnBottomOf = 將這些牌放到 { $player } 牌庫底：最後一張位於最底
TriggerOrderPrompt = 排列你的觸發式異能：第一個先結算
ScryPrompt = 占卜：將牌留在牌庫頂或置於牌庫底
LookAtTopOf = { $player } 的牌庫：將牌留在牌庫頂或置於牌庫底
SurveilPrompt = 將牌留在牌庫頂或置入你的墳墓場
DiscardToLibraryPrompt = 棄牌：置入你的墳墓場，或改為置於你的牌庫頂
TheGameIsOver = 遊戲結束
UseManaAnyType = 使用 North Star 以任意類別的魔法力支付此咒語的魔法力費用？額外費用仍須正常支付。
RemoveCountersInsteadOfUntapping = 移去 { $count } 個 { $counters } 而不重置？選否則選擇另一個替代效應。
MiracleStackAbility = 奇蹟。你可以其奇蹟費用施放展示的牌。
SuspendCountdownStackAbility = 延緩。從該牌上移去一個時間指示物。
SuspendCastStackAbility = 延緩。你可以從放逐區施放該牌，且不需支付其魔法力費用。
ReboundStackAbility = 彈回。你可以從放逐區施放該牌，且不需支付其魔法力費用。
RevealForMiracle = 為奇蹟展示抽到的牌？你稍後再決定是否施放。
RevealNamedForMiracle = 為奇蹟展示 { $card }？你稍後再決定是否施放。
DrawOfferedBy = { $player } 提議和局。接受嗎？
CommanderToCommandZone = 將你的指揮官置入統帥區？
ReturningCommanderToCommandZone = 將你的指揮官置入統帥區？留在放逐區，它會自行返回戰場。
CommanderInsteadOfHand = 你的指揮官將進入你的手牌。改置入統帥區？
CommanderInsteadOfLibrary = 你的指揮官將進入你的牌庫。改置入統帥區？
UseRegenerationShield = 消耗一次重生保護？選否則使用該永久物自身的重生，並保留保護。
UseShieldCounter = 使用護盾指示物而不重生？
UseDamageClearingReplacement = 移去所有已標記的傷害以替代消滅？選否則使用另一個適用的替代效應。
ReplaceDestructionBy = 以{ $card }的效應替代消滅？選否則使用另一個適用的替代效應。
UnspentManaBy = 未用的魔法力依{ $card }所述改變而不失去？選否則使用另一個效應。
AttackInstead = 它攻擊什麼？從中選擇一個，不選則攻擊該牌手。
ApplyAdditionalCountersNext =
    接著每種各放置額外 { $count } 個 { $count ->
       *[other] 指示物
    }？選否則先套用另一個替代效應。
ApplyAdditionalCountersOfKindNext = 接著額外放置 { $count } 個 { $kind }？選否則先套用另一個替代效應。
ContinueRemovingCounters =
    至多再移去 { $count ->
       *[other] { $count } 個指示物
    }？選否則停止移去。
UseTheOptionalAbility = 此異能可選擇使用。使用嗎？
TokenOffer = 改為派出{ $accepted }，而不是{ $declined }？
TokenOfferCopy = 選擇一個永久物，以派出{ $accepted }，而不是{ $declined }；也可以不選。
TokenOfferAgain = { $question }（若拒絕，其他替代之後會再問一次。）
TokenOfferKind = { $count }個{ $token }衍生物
TokenOfferCard = { $count }個{ $card }的複製品
TokenOfferChosen = { $count }個它的複製品
TokenOfferOthers = { $count }個其他衍生物
TopOfLibraryOrBottom = 你的牌將進入牌庫。置於頂端？（選否則置於底部。）
SecondFromTopOrBottom = 你的牌將進入牌庫。置於頂端第二張的位置？（選否則置於底部。）
ClashPutOnBottom = 將展示的牌置於你的牌庫底？（選否則留在頂端。）
TakeOneOfType = 將至多一張 { $card_type } 牌置入你手上
SkipTurnToUntap = 跳過此回合以重置此永久物？
GuessNamedCardInHand = 猜測：{ $player } 手牌中有指定名稱的牌嗎？
RevealHandForGuessInHand = { $player } 猜測你的手牌中有指定的牌。展示手牌？（若猜錯，你抽一張牌。）
RevealHandForGuessNotInHand = { $player } 猜測你的手牌中沒有指定的牌。展示手牌？（若猜錯，你抽一張牌。）
YesOrNo = 是或否？
OfferADraw = 提議和局
Concede = 認輸
Watch = 觀戰
StopWatching = 停止觀戰
SpectatorCount = { $count } 人觀戰中
TableWatchOn = 允許觀戰
TableWatchOff = 不允許觀戰
StoppedWatching = 你已停止觀戰
YouAreWatching = 你正在觀戰
ConcedeConfirm = 認輸？再次按下確認
ConcedeYourself = 自行認輸
ConcedeYourselfConfirm = 自行認輸？再次按下確認
LeaveTable = 離開牌桌
LeftTheTable = 你已離開牌桌
LeaveTableConfirm = 離開？再次按下確認
LeaveTableCost = 電腦將代你繼續遊戲。
LeaveTableCostOffline = 此局遊戲結束。
LeaveTableCostTower = 對決暫停。你可以隨時回來。
LeftTowerTable = Tower 對決已暫停 – 你可以隨時回到牌桌。
RevealedBy = { $player } 展示
RevealedWaiting = 還有 { $count } 個
RevealedHint = 將游標指向牌以放大
RevealNext = 下一步
RevealDone = 完成
HoldingPriority = 並非詢問你
HoldRelease = 再問我一次
ArmedPlay = 使用此牌
ArmedActivate = 起動異能
ArmedSuspend = 支付 { $cost } 並延緩
TraySuspended = 已延緩 { $count }
ArmedSuspendNow = 延緩此牌
ArmedForetell = 支付 { $cost } 並預示
ArmedForetellNow = 預示此牌
ArmedCancel = 暫不
AimNext = 接著選擇目標
DeclareNone = 無
KeepHand = 保留
TakeMulligan = 調度

LuckOfferAsk = 起始手牌：讓{ $card }帶著一個幸運指示物在戰場上開始遊戲？若你如此作，則從你手上放逐一張牌。
LuckOfferYes = 放進戰場，放逐一張牌
LuckOfferNo = 留在手上

ExertAttacker = 要耗竭此攻擊生物嗎？它於你的下一個重置步驟中不能重置。

ExertNamedAttacker = 要耗竭{ $card }嗎？它於你的下一個重置步驟中不能重置。

SearchAndShuffleAsk = 要搜尋你的牌庫，然後洗牌嗎？

OrderBothEnds = 將每張牌置於你的牌庫頂或牌庫底。將每堆牌從上到下排序。
