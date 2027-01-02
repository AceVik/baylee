BuybackPriceLife = 支付 { $amount } 点生命
BuybackPriceSacrifice =
    { $count ->
       *[other] 牺牲 { $count } 个永久物
    }
BuybackPriceDiscard =
    { $count ->
       *[other] 弃 { $count } 张牌
    }
BuybackPriceDiscardRandom =
    { $count ->
       *[other] 随机弃 { $count } 张牌
    }
SuspendCard = 延缓
PileRow = 牌堆 { $pile }：{ $cards }
EmptyPile = 没有牌
DifferentManaValues = 选择法术力值各不相同的目标
RiotAsk = 暴动：以一个+1/+1指示物进战场？（选否则获得敏捷）
RiotAskNamed = 暴动（{ $permanent }）：以一个+1/+1指示物进战场？（选否则获得敏捷）
UnleashAsk = 解放：以一个+1/+1指示物进战场？（有+1/+1指示物便不能阻挡）
UnleashAskNamed = 解放（{ $permanent }）：以一个+1/+1指示物进战场？（有+1/+1指示物便不能阻挡）
HudSuspected = 受嫌疑
HudMonstrous = 已蜕化
HudRenowned = 具威名
HudSaddled = 已上鞍
HudSolved = 已解决
HudHarnessed = 已启用
HudGoaded = 被煽惑
HudGoadedRule = 被煽惑：每次战斗若能攻击则必须攻击，且若能则必须攻击煽惑它的牌手以外的牌手
HudReturning = 会自行返回
AlreadyMonstrous = 已蜕化：不会再有效果
AlreadyHarnessed = 已启用：不会再有效果
HudDoesNotUntap = 不重置
OpeningHandBattlefieldAsk = 起始手牌：以此牌在战场上开始游戏？
OpeningHandRevealAsk = 起始手牌：从起始手牌中展示此牌？
HintClickHand = 选择你手中的一张牌
HintClickBoard = 直接在牌桌上选择对象
HintTypeToFilter = 输入文字筛选列表
NoAbilities = 没有异能
LevelShort = 等级 { $level }
LevelLong = 等级 { $level }
ClassLevel = 职业等级 { $level }
AdditionalVoteAsk = 额外投一次票？
SearchLibraryAsk = 搜索你的牌库，然后将其洗牌？选否则只搜索你的坟墓场。
FilterPlaceholder = 输入以搜索…
PutInOrder = 将这些牌排序
OrderGraveyard = 排列坟墓场中的牌：第一张在最上方
OrderOnTop = 将这些牌放回牌库顶：第一张成为顶牌
OrderOnBottom = 将这些牌置于牌库底：最后一张在最底部
OrderOnTopOf = 将这些牌放回 { $player } 的牌库顶：第一张成为顶牌
OrderOnBottomOf = 将这些牌置于 { $player } 的牌库底：最后一张在最底部
TriggerOrderPrompt = 排列你的触发式异能：第一个先结算
ScryPrompt = 占卜：将牌留在牌库顶或置于牌库底
LookAtTopOf = { $player } 的牌库：将牌留在牌库顶或置于牌库底
SurveilPrompt = 将牌留在牌库顶或置入你的坟墓场
DiscardToLibraryPrompt = 弃牌：置入你的坟墓场，或改为置于牌库顶
TheGameIsOver = 游戏已结束
UseManaAnyType = 使用北极星，以任意类别的法术力支付此咒语的法术力费用？仍须正常支付额外费用。
RemoveCountersInsteadOfUntapping = 移去 { $count } 个{ $counters }而非重置？选否则使用另一替代效应。
MiracleStackAbility = 奇迹。你可以支付奇迹费用来施放所展示的牌。
SuspendCountdownStackAbility = 延缓。从该牌上移去一个时间指示物。
SuspendCastStackAbility = 延缓。你可以从放逐区施放该牌，且不需支付其法术力费用。
ReboundStackAbility = 弹回。你可以从放逐区施放该牌，且不需支付其法术力费用。
RevealForMiracle = 为奇迹展示所抓的牌？你稍后再决定是否施放。
RevealNamedForMiracle = 为奇迹展示 { $card }？你稍后再决定是否施放。
DrawOfferedBy = { $player } 提议平局。接受吗？
CommanderToCommandZone = 将你的 Commander 置于统帅区？
ReturningCommanderToCommandZone = 将你的 Commander 置于统帅区？留在放逐区，它会自行返回战场。
CommanderInsteadOfHand = 你的 Commander 将进入你的手牌。改为置于统帅区？
CommanderInsteadOfLibrary = 你的 Commander 将进入你的牌库。改为置于统帅区？
UseRegenerationShield = 用掉一个重生护盾？选否则使用该永久物自身的重生并保留护盾。
UseShieldCounter = 使用护盾指示物代替重生？
UseDamageClearingReplacement = 改为移去所有标记的伤害来替代消灭？选否则使用其他适用的替代效应。
ReplaceDestructionBy = 用{ $card }的效应替代消灭？选否则使用其他适用的替代效应。
UnspentManaBy = 未用的法术力按{ $card }所述改变而不失去？选否则使用另一个效应。
AttackInstead = 它攻击什么？从中选择一个，不选则攻击该牌手。
ApplyAdditionalCountersNext =
    接下来每种额外放置 { $count } 个{ $count ->
       *[other] 指示物
    }？选否则先应用另一替代效应。
ApplyAdditionalCountersOfKindNext = 接下来额外放置 { $count } 个 { $kind }？选否则先应用另一替代效应。
ContinueRemovingCounters =
    再移去至多 { $count ->
       *[other] { $count } 个指示物
    }？选否则停止移去。
UseTheOptionalAbility = 此异能可选。使用吗？
TokenOffer = 改为派出{ $accepted }，而不是{ $declined }？
TokenOfferCopy = 选择一个永久物，以派出{ $accepted }，而不是{ $declined }；也可以不选。
TokenOfferAgain = { $question }（若拒绝，其他替代之后会再问一次。）
TokenOfferKind = { $count }个{ $token }衍生物
TokenOfferCard = { $count }个{ $card }的复制品
TokenOfferChosen = { $count }个它的复制品
TokenOfferOthers = { $count }个其他衍生物
TopOfLibraryOrBottom = 你的牌将进入你的牌库。置于牌库顶？（选否则置于牌库底。）
SecondFromTopOrBottom = 你的牌将进入你的牌库。置于牌库顶第二张的位置？（选否则置于牌库底。）
ClashPutOnBottom = 将展示的牌置于你的牌库底？（选否则留在牌库顶。）
TakeOneOfType = 将至多一张 { $card_type } 牌置于你手上
SkipTurnToUntap = 跳过此回合来重置此永久物？
GuessNamedCardInHand = 猜测：{ $player } 手牌中有指定名称的牌吗？
RevealHandForGuessInHand = { $player } 猜测你手牌中有指定名称的牌。展示你的手牌？（如果猜错，你抓一张牌。）
RevealHandForGuessNotInHand = { $player } 猜测你手牌中没有指定名称的牌。展示你的手牌？（如果猜错，你抓一张牌。）
YesOrNo = 是还是否？
OfferADraw = 提议平局
Concede = 认输
Watch = 观战
StopWatching = 停止观战
SpectatorCount = { $count } 人观战中
TableWatchOn = 允许观战
TableWatchOff = 不允许观战
StoppedWatching = 你已停止观战
YouAreWatching = 你正在观战
ConcedeConfirm = 确认认输？再次选择
ConcedeYourself = 自己认输
ConcedeYourselfConfirm = 确认自己认输？再次选择
LeaveTable = 离开牌桌
LeftTheTable = 你已离开牌桌
LeaveTableConfirm = 确认离开？再次选择
LeaveTableCost = 系统将代你继续游戏。
LeaveTableCostOffline = 此游戏将结束。
LeaveTableCostTower = 对局暂停。你可以随时返回。
LeftTowerTable = Tower 对局已暂停 – 你可以随时回到牌桌。
RevealedBy = { $player } 展示
RevealedWaiting = 还有 { $count } 个
RevealedHint = 指向一张牌以放大
RevealNext = 下一步
RevealDone = 完成
HoldingPriority = 不再询问
HoldRelease = 再次询问
ArmedPlay = 使用此牌
ArmedActivate = 起动异能
ArmedSuspend = 支付 { $cost } 并延缓
TraySuspended = 延缓 { $count }
ArmedSuspendNow = 延缓此牌
ArmedForetell = 支付 { $cost } 并预示
ArmedForetellNow = 预示此牌
ArmedCancel = 暂不
AimNext = 接下来指定目标
DeclareNone = 无
KeepHand = 保留
TakeMulligan = Mulligan

LuckOfferAsk = 起始手牌：让{ $card }带着一个幸运指示物在战场上开始游戏？若你如此作，则从你手上放逐一张牌。
LuckOfferYes = 放进战场，放逐一张牌
LuckOfferNo = 留在手上

ExertAttacker = 要耗竭此攻击生物吗？它于你的下一个重置步骤中不能重置。

ExertNamedAttacker = 要耗竭{ $card }吗？它于你的下一个重置步骤中不能重置。

SearchAndShuffleAsk = 要搜寻你的牌库，然后洗牌吗？

OrderBothEnds = 将每张牌置于你的牌库顶或牌库底。将每堆牌从上到下排序。
