CastJumpStart = 迅起
CastRetrace = 重溯
ChooseFirstCostBranchAsk = 支付第一个费用选项？（选“否”则支付第二个选项。）
CastEscape = 脱缰
CastLibraryTopLife = 牌库顶：支付 { $life } 点生命代替其法术力费用
CastPermission = 使用此施放许可
CastPermissionUnlimited = 使用无限制的施放许可
LogClassLevel = { $object } 达到职业等级 { $level }
PayLifeOrTapped = 支付 { $amount } 点生命？否则它将横置进战场
PayAdditionalCost = 支付额外费用？
PayLife = 支付 { $amount } 点生命？
PayLifeFor = 为 { $permanent } 支付 { $amount } 点生命？
PayLifeForTheirs = 为 { $player } 的 { $permanent } 支付 { $amount } 点生命？
PayTax = 支付 { "{" }{ $mana }{ "}" }？
PayMana = 支付 { $cost }？
PayManaAndLife = 支付 { $cost } 和 { $life } 点生命？
PayPact = 契约：支付 { $cost }。现在产生法术力？若拒绝或完成时法术力不足，你将输掉游戏。
CastForMiracle = 支付奇迹费用施放它？
CastForMadness = 支付癫狂费用施放它，还是将它置入你的坟墓场？
CastWithoutPaying = 不支付法术力费用施放它？
CastPaying = 现在支付法术力费用施放它？你先产生法术力。
CastDiscovered = 你发现了此牌。不支付法术力费用施放它？（选否则将其置于你手上。）
Attack = 进攻
Block = 阻挡
TargetingFor = { $source } 的目标
TargetingSecond = 第二个目标条件
TargetingForAnother = 来源由{ $player }操控，但目标由你选择。
TargetingExactly =
    已选：{ $selected }/{ $min } • { $count } 个{ $count ->
       *[other] 可用目标
    }
TargetingChoices =
    选择 { $min }–{ $max } 个 • { $count } 个{ $count ->
       *[other] 合法选项
    } • 已选 { $selected } 个
TargetingBatch = 对全部 { $count } 个确认
TargetingBatchHint = 有 { $count } 个相同触发式异能等待处理。可确认一次，或对全部 { $count } 个使用此选择。
TargetingSelected = 已选择：{ $targets }
TargetingAllSeats = 所有玩家
TargetingShowFrom = 显示目标：
TargetingTargets = 目标
TargetAttacking = 正在进攻
TargetBlocking = 正在阻挡
TargetTapped = 已横置
TargetingPage = 选项 { $first }–{ $last }，共 { $total } 个。也可在牌桌上选择。
CastKicked = 已增幅
CastOptionalCost = 含额外费用
CastOptionalFlash = 具有闪现
CastDisguise = 乔装 – 2/2，护法 { "{" }2{ "}" }
CastMorph = 变身 – 面朝下的 2/2
TurnFaceUp = 翻至正面朝上
CastPrototype = 原型
StackRun = 结算堆叠
StackRunTo = 结算至选中项
StackStopHint = 在标记的异能前停止。再次点击可清除。
StackSelectHint = 选择一项以在其前停止。
StackAbilityPolicy = 对此牌的异能
StackAlwaysPass = 始终让过
StackAsk = 始终询问
StackAlwaysYes = 始终选是
StackAlwaysNo = 始终选否
StackResetRules = 重置异能自动操作
StackNoPolicy = 此项没有可重复使用的卡牌异能。
StackPolicyHint = 目标和支付仍需由你决定。
StackRuleName = { $card } · 异能 { $number }
StackTitle = 堆叠
StackSpell = 咒语
StackAbilityBare = 异能
StackAbility = 异能 · { $source }
StackMore = 另有 { $count } 个
CastModeWithdrawn = 引擎已不再提供这种施放方式
ManaPool = 法术力池
PayEnergy =
    { $count ->
       *[other] 支付 { $count } 个能量指示物？
    }
NounProliferatePermanents =
    { $count ->
       *[other] 每种指示物各增加一个的永久物
    }
LogACard = 一张牌
LogAFaceDownCard = 一张面朝下的牌
LogAPlaneswalker = 一个鹏洛客
LogABattle = 一个战役
StackDividedDamage = { $amount } 点伤害
LogAnd = { $list } 和 { $last }
LogYouInList = 你
LogRepeated = { $line }（×{ $count }）
LogTurnYou = 回合 { $turn } · 你的回合
LogTurn = 回合 { $turn } · { $player }
LogMulliganYou = { $you_subject } 调度了手牌
LogMulligan = { $player } 调度了手牌
LogKeptCardsYou =
    { $count ->
       *[other] { $you_subject } 保留了 { $count } 张牌
    }
LogKeptCards =
    { $count ->
       *[other] { $player } 保留了 { $count } 张牌
    }
LogTimedPassedYou = { $you_subject } 时间用尽并让过
LogTimedPassed = { $player } 时间用尽并让过
LogTimedKeptYou = { $you_subject } 时间用尽并保留了手牌
LogTimedKept = { $player } 时间用尽并保留了手牌
LogTimedNoAttackersYou = { $you_subject } 时间用尽，没有进攻
LogTimedNoAttackers = { $player } 时间用尽，没有进攻
LogTimedNoBlockersYou = { $you_subject } 时间用尽，没有阻挡
LogTimedNoBlockers = { $player } 时间用尽，没有阻挡
LogTimedDeclinedYou = { $you_subject } 时间用尽并拒绝
LogTimedDeclined = { $player } 时间用尽并拒绝
LogTimedChosenYou = { $you_subject } 时间用尽，系统替 { $you_object } 做出了选择
LogTimedChosen = { $player } 时间用尽，系统代其做出了选择
LogStandInYou = { $you_subject } 离开，系统接管了你的席位
LogStandIn = { $player } 离开，系统接管了其席位
LogConnectionLostYou = { $you_subject } 连接中断 – 牌桌等待 { $wait } 后系统才会接管
LogConnectionLost = { $player } 连接中断 – 等待 { $wait } 让其重新连接
LogConnectionLostPausedYou = { $you_subject } 连接中断 – 游戏暂停至连接恢复
LogConnectionLostPaused = { $player } 连接中断 – 游戏暂停至其重新连接
LogReturnedYou = { $you_subject } 回来了
