NounArmiesToAmass =
    { $count ->
       *[other] 要囤集的军团
    }
EnterTappedForCounters = 横置进战场并获得 { $count } 个 { $counter }？
RevealToEnterUntapped = 从你手上展示其中一张牌，使此地以未横置的状态进战场？
RevealNothing = 不展示
ChooseEntryOrder = 先应用哪个永久物的进场替代效应？
ChooseEntryReplacement = 接下来应用哪个进场替代效应？
ChooseDredge = 疏浚一张牌来代替抓牌？从坟墓场选择一张牌，或不选择直接确认以抓牌。
ChooseDrawReplacement = 接下来对此次抓牌应用哪个替代效应？
ChooseLifeGainReplacement = 对此次获得生命应用哪个替代效应？
CastYourVote = 投票：选择一项。
VotesSoFar = 当前票数：{ $ballots }
BallotFor = { $voter } 投给 { $choice }
ChoicesSoFar = 当前选择：{ $choices }
ChoiceToSacrifice = { $player } 牺牲 { $object }
ChoiceToDiscard = { $player } 弃掉 { $object }
ChoiceToDestroy = { $player } 消灭 { $object }
ChoiceToReturn = { $player } 移回 { $object }
SacrificeToEnter =
    { $count ->
       *[other] 牺牲 { $count } 个符合条件的永久物，让此牌进战场？
    }
ChooseSacrificeCount = 你要牺牲多少个永久物？（{ $min }–{ $max }）
ChooseEnergyPayment =
    支付能量（{ $min }–{ $max }）；最多 { $count } 个{ $count ->
       *[other] 横置的永久物
    }可获得指示物
NounTappedForCounters =
    { $count ->
       *[other] 要获得指示物的横置永久物
    }
NounForTimeCounter =
    { $count ->
       *[other] 要再获得一个时间指示物的永久物或牌
    }
ChooseCounterKind = 选择一种指示物
LogCountersStun =
    { $count ->
       *[other] 晕眩指示物
    }
LogCountersFinality =
    { $count ->
       *[other] 终局指示物
    }
ChooseCommander = 选择 / 替换
ChoosePartner = + 搭档
ChooseDeck = 选择 Deck
ChooseDeckToBegin = 创建牌桌并在房间中选择 Deck。好友可通过牌桌搜索加入。
ChooseGateway = 选择 Gateway
ChooseGatewayFirst = 选择一个 Gateway 以登录或注册。
LibraryReadFailed = 无法读取收藏库响应。请重试。
ChoosePrintShort = 插画
LibraryEmpty = 尚未发布 Deck。你仍可构筑自己的 Deck。
LibraryLoading = 正在加载你的收藏库…
LibraryRetry = 重试
LibraryBack = 返回
LibraryMain = 主牌
LibrarySide = Sideboard
LibraryCommanders = Commander
LibraryCounts =
    { $count ->
       *[other] { $count } 张牌 · Sideboard { $sideboard } 张
    }
ChooseNewPassword = 选择新密码
HandingOver = 正在转交房间…
RemovingPlayer = 正在空出席位…
CombatShareTitle = 分配战斗伤害
CombatShareRecipient = 受到伤害的生物
CombatShareConfirm = 分配此伤害
CombatShareProgress = 接受者 { $current } / { $total }
CombatSharePool = 可用伤害 { $amount } 点
CombatShareRemaining = 此次分配后剩余 { $amount } 点伤害
CombatShareMinimum = 最少 · { $amount }
CombatShareLethal = 致命 · { $amount }
CombatShareAll = 全部 · { $amount }
CombatShareTrampleTarget = 践踏 → { $target }
CombatShareTrampleExact = { $amount } 点伤害到达此目标
CombatShareTramplePending = 所有阻挡者都被分配致命伤害后，多余伤害穿透
CombatShareTrampleBlocked = 此分配阻止伤害通过践踏穿透
CastFirstQuestion = 施放 { $spell }：{ $question } – 之后支付
ChooseMutatePosition = 选择如何合并
ChooseSpellEnding = 咒语去往何处？
SpellEndingHand = 返回你的手牌（回购）
SpellEndingRebound = 放逐，下个维持免费施放（弹回）
SpellEndingAdventure = 放逐，进行历险
SpellEndingOmen = 洗入其拥有者的牌库（预兆）
SpellEndingExile = 放逐
ChooseDungeon = 选择一个地下城
ChooseDungeonRoom = 选择下一个房间
PayOrPass = 你需要支付法术力。选择地以加入或移出；支付前不会横置任何地。
PayGo = 支付
PayCostHint = 实心符号已支付，圆环仍未支付。选择牌桌上的来源以加入或移出；支付前不会横置任何来源。
PayCancelHint = 取消
PaySpareHint = 超出所需 { $spare }：其法术力将留在池中
PayResetHint = 恢复建议
PaymentShort = 法术力不足：没有来源可支付剩余符号。
ChooseTextReplacement = 选择原词及其替换词
ChooseRequiredMana = 选择一个地的法术力异能
ChooseManaPayment = 你要支付多少法术力？（{ $min }–{ $max }；防止至多 { $amount } 点伤害）
ChooseVariableMana = 你要支付多少法术力？（{ $min }–{ $max }）
ChooseVariableEnergy = 你要支付多少能量？（{ $min }–{ $max }）
ChooseVariableLife = 你要支付多少生命？（{ $min }–{ $max }）
ChooseDamageSource = 选择伤害来源
LogFromStack = 从堆叠
LogIntoStack = 进入堆叠
ChooseDamageEffect = 选择接下来由哪个效应修改伤害
SacrificeForPlayer = { $player } 牺牲所选永久物。{ $selection }
AttackAim = 目标：{ $defender } · 已分配 { $count } 个
AttackRemaining = 用剩余全部生物进攻 → { $defender }
AttackWithdrawAll = 撤回所有进攻生物
AttackListHide = 隐藏列表 ▾
AttackListShow = 显示列表（{ $count }） ▸
AttackSend = 进攻：{ $card } → { $defender }
AttackWithdraw = 撤回：{ $card } → { $defender }
AttackDraftHint = 先选择防御者，再选择生物。在此撤回进攻生物可重新分配。准备好后确认。
AttackPage = 第 { $page } 页，共 { $total } 页
BlockDraftHint = 先选择进攻生物，再选择阻挡它的生物。再次选择阻挡生物可撤回。准备好后确认。
BlockAim = 进攻生物：{ $attacker } · { $count } 个阻挡
BlockSend = 阻挡：{ $blocker } → { $attacker }
BlockWithdraw = 撤回：{ $blocker } → { $attacker }
NounCards =
    { $count ->
       *[other] 张牌
    }
NounTargets =
    { $count ->
       *[other] 个目标
    }
NounCardsFromLibrary =
    { $count ->
       *[other] 张来自你牌库的牌
    }
NounCardsFromLibraryOrGraveyard =
    { $count ->
       *[other] 张来自你牌库或坟墓场的牌
    }
NounCardsFromLibraryTappedAndHand =
    { $count ->
        [1] 张来自你牌库的牌（横置进战场）
       *[other] 张来自你牌库的牌（第一张横置进战场，第二张置于你手上）
    }
NounCardsToTop =
    { $count ->
       *[other] 张要置于你牌库顶的牌
    }

ChoiceToGiveControl = { $player } 交出 { $object } 的操控权
