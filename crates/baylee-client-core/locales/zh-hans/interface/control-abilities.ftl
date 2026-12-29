ControlledBy = 由 { $player } 操控
ControlHandOf = { $player } 的手牌 · 由你操控
ControlChipHint = 点击以从 { $player } 的席位游戏：其手牌、法术力和问题
ControlChipHintBack = 点击返回自己的手牌
ControlTurnOf = { $player } 的回合 – 由 { $controller } 操控
RowFollowControl = 跟随你代为决定的玩家
HelpFollowControl = 当你操控另一位玩家（如 Mindslaver）时，该玩家需要决定时牌桌会显示其手牌、法术力和问题，你需要决定时则显示你自己的。通过席位标签手动选择的席位会保留到下一个决定。关闭后，牌桌保持你选择的位置。
RowOneTapLands = 轻触一次即使用地牌
HelpOneTapLands = 用手指操作时，轻触手牌中的地只会选中它，再触一次才使用。开启后，第一次轻触即使用。
ActCyclePerspective = 从你操控的下一个席位游戏
DamageTurnFaceUp = 伤害前翻至正面朝上
GrantedPaymentHint = 产生法术力或让过。
PrepareManaPayment = 你可以产生法术力以防止至多 { $amount } 点伤害。让过后选择数量。
PrepareVariableMana = 你可以产生法术力。让过后选择支付多少（{ $min }–{ $max }）。
SourceHand = 手牌
SourceLibrary = 牌库
SourceCurrent = 当前
SourceHistorical = 先前化身
SourceVersion = 化身 { $version }
SourceReferences = 堆叠上有 { $count } 个
SourceFaceDown = 面朝下的来源
CardFaceDown = 面朝下
SourceUnknown = 未知来源
DamageCombat = 战斗伤害
DamageNoncombat = 非战斗伤害
DamagePart = { $source } → { $recipient }：{ $amount }（{ $kind }）
DamageShield = 防止接下来的伤害；护盾剩余：{ $remaining }
DamageReplaceAmount = 将每个指定来源对每位接受者造成的伤害设为 { $amount }；这不是防止伤害
DamageMultiplyAmount = 将每个指定伤害数量乘以 { $factor }；这不是防止伤害
DamageAddAmount = 每个指定来源对每位接受者造成的伤害增加 { $extra }；这不是防止伤害
DamageReflect = 此效应的来源也对 { $player } 造成指定伤害
DamageShieldCounter = 移去一个护盾指示物并防止此次事件的伤害
DamageEventShield = 防止此次事件的伤害；剩余：{ $remaining }；多余部分失效
DamagePreventAll = 防止所有指定伤害
DamagePreventCombat = 防止所有指定战斗伤害
DamageProtection = 保护异能防止指定伤害
DamageRedirect = 将伤害转移给 { $recipient }
DamageRedirectNext = 将伤害转移给 { $recipient }；剩余：{ $remaining }
DamageCounter = 移去一个 { $counter } 指示物并尝试防止 1 点伤害；剩余指示物：{ $remaining }
DamageSourceShield = 对 { $source } 使用护盾；留下 { $amount } 点未防止的伤害
DamageShieldLife = ；{ $player } 获得等同于所防止伤害的生命
PreventionShare = { $part } – 防止 { $count }，最多 { $max }
RedirectionShare = { $part } – 转移 { $count }，最多 { $max }
DamageRule = 规则效应
DamageUnpreventable = ；伤害不能被防止
AllocateDamageCounters =
    分配 { $count } 次{ $count ->
       *[other] 指示物移除
    } – 剩余 { $remaining } 次。选择一个来源并输入其分配数量。
DamageCounterShare =
    { $part } – 执行 { $count } 次{ $count ->
       *[other] 指示物移除
    }（最多 { $max } 次）
AllocatePrevention = 分配 { $count } 点伤害防止 – 剩余 { $remaining } 点。选择一个来源并输入其分配数量。
AllocateRedirection = 转移 { $count } 点伤害 – 剩余 { $remaining } 点。选择一个来源并输入其分配数量。
OptionalPayment = 可选支付
JustWaiting = 等待中
MulliganFree = 保留此手牌？（下次 Mulligan 免费）
MulliganTaken = 保留此手牌？（已 Mulligan { $count } 次）
MulliganKeepBottom =
    { $count ->
        [0] 保留此手牌？Mulligan：{ $taken } 次 · 保留：无须将牌置于牌库底
       *[other] 保留此手牌？Mulligan：{ $taken } 次 · 保留：将 { $count } 张牌置于牌库底
    }
MulliganNextFree = · 下次 Mulligan 免费
MulliganNextCosts = · 下次 Mulligan 多抓一张牌
PutOnBottom =
    { $count ->
       *[other] 将 { $count } 张牌置于牌库底
    }
DeclareAttackers = 宣告进攻生物
DeclareBlockers = 宣告阻挡生物
DiscardCards =
    { $count ->
       *[other] 弃 { $count } 张牌
    }
LegendRule = 传奇规则：保留一个
InspectLibrary = 查看牌库中的牌，然后不选择任何牌直接确认。
BeholdInstructions = 选择一个由你操控且符合条件的永久物，或从手牌中展示一张符合条件的牌。
BeholdOptionalInstructions = 选择一个由你操控且符合条件的永久物，或从手牌中展示一张符合条件的牌。不选择直接确认即为拒绝。
BeholdOrPayInstructions = 选择一个由你操控且符合条件的永久物，或从手牌中展示一张符合条件的牌。不选择直接确认则改为额外支付 { $mana }。
InspectHand = 查看手牌，完成后确认
RiverLeftRow = 左：{ $cards }
RiverRightRow = 右：{ $cards }
TapToHelpPay = 横置永久物协助支付 – 每个支付一点
DelveToHelpPay = 从你的坟墓场放逐牌协助支付 – 每张支付一点
CrewWithPower = 搭载 { $power }：横置任意数量由你操控且未横置的其他生物，其总力量须至少为 { $power }
SaddleWithPower = 上鞍 { $power }：横置任意数量由你操控且未横置的其他生物，其总力量须至少为 { $power }
TapWithPower = 横置任意数量由你操控且未横置的生物，其总力量须至少为 { $power }
PowerTally = 已选总力量：{ $have } / { $need }
CollectEvidenceWithManaValue = 搜证 { $mv }：从你的坟墓场放逐任意数量的牌，其法术力值总和须至少为 { $mv }
ExileForSymbols = 从你的坟墓场放逐总共至少有 { $need } 个{ $color }法术力符号的牌（已选：{ $have } / { $need }）
SymbolsTally = { $color }法术力符号：{ $have } / { $need }
SymbolsMissing = 还差 { $missing } 个符号
ManaValueTally = 已选法术力值总和：{ $have } / { $need }
TotalMissing = 还差 { $missing }
RetargetContext = 目标 { $position } / { $total }：{ $target }。{ $question }
TargetForPlayer = { $question }（仅限{ $player }的）
RetargetOriginal = 上一个目标 { $position } / { $total }：{ $target }
PreviousTarget = 上一个目标
KeepCurrentTarget = 保留当前目标
ChangeTarget = 更改目标
RetargetKeepOrChange = 目标 { $position } / { $total }：保留或选择新目标
RetargetMustChange = 目标 { $position } / { $total }：选择新目标
KeepRemainingTargets = 保留剩余全部（{ $count }）
KeepTargetsForAllCopies = 为所有复制品保留
NameChooserHint = 输入名称，然后点击它或按 Enter。
NameChosenHint = 已选择“{ $name }”：按 Enter 或点击以指定它。
DamageShare = 分配给目标 { $position } / { $total } 的伤害，还剩 { $remaining } 点可分配（{ $min }–{ $max }）
DividedShieldShare = 为目标 { $position } / { $total } 防止的伤害，还剩 { $remaining } 点可分配（{ $min }–{ $max }）
ReplicateHowOften = 复制 { $cost }：支付多少次？（{ $min }–{ $max }）
MultikickerHowOften = 多重增幅 { $cost }：支付多少次？（{ $min }–{ $max }）
SquadHowOften = 小队 { $price }：支付多少次？（{ $min }–{ $max }）
BuybackAsk = 回购：{ $price }？此咒语结算时会返回你的手牌。
KickerOptionAsk = 支付增幅费用 { $price }？
BargainAsk = 协商：牺牲一个神器、结界或衍生物？
OffspringAsk = 后代：{ $price }？它进战场时派出一个 1/1 衍生物复制品。
CasualtyAsk = 牺牲 { $power }：牺牲一个力量等于或大于 { $power } 的生物以复制此咒语？
ConspireAsk = 共谋：横置两个符合条件且未横置的生物以复制此咒语？
TributeAsk = 进贡 { $count }：它进战场时在其上放置 { $count } 个 { $counter }？
GiftAskCard = 赠礼一张牌：承诺给一位对手一张牌？
GiftAskFood = 赠礼一个食品：承诺给一位对手一个食品衍生物？
GiftAskTappedFish = 赠礼一条横置的鱼：承诺给一位对手一个横置的 1/1 蓝色鱼衍生物？
GiftAskTreasure = 赠礼一个珍宝：承诺给一位对手一个珍宝衍生物？
GiftAskOctopus = 赠礼一只章鱼：承诺给一位对手一个 8/8 蓝色章鱼衍生物？
GiftAskExtraTurn = 赠礼一个额外回合：承诺给一位对手一个额外回合？
AssignDamageAsThoughUnblocked = 如同未受阻挡般分配战斗伤害？若防御者已离开战斗，则不会分配伤害。
EndureAsk =
    { $count ->
       *[other] 忍耐 { $count }：在其上放置 { $count } 个+1/+1指示物，而非派出一个 { $count }/{ $count } 白色精怪衍生物？
    }
