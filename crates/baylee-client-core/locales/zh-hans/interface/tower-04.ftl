EchoesCradleTier = 你可以支付任意类别的 { $mana } 点法术力，派出一个绿色 1/1 植物。
EchoesCradleTwoTier = 你可以支付任意类别的 { $mana } 点法术力，派出两个绿色 1/1 植物。
EchoesBannerTier = 由你操控的生物衍生物得 +{ $power }/+{ $toughness }。
EchoesBannerTrample = 它们还具有践踏异能。
EchoesHarvestEvent = 每当一个由你操控的生物衍生物死去，在此储存一个充能。其他死亡和放逐不计入。
EchoesRootsEvent = 每当一个生物衍生物在你的操控下进战场，在此储存一个充能。非衍生物生物不计入。
EchoesStoredManaTier =
    { $count ->
       *[other] 横置并消耗 { $count } 个充能：加 { $mana } 点{ $color }法术力。
    }
EchoesStoredManaFreeTier =
    { $count ->
       *[other] 消耗 { $count } 个充能：加 { $mana } 点{ $color }法术力。无需横置。
    }
EchoesColorlessMana = 无色
EchoesGreenMana = 绿色
EchoesSatchel = 学者的挎包
EchoesCompass = 寻路者罗盘
EchoesGrove = 活力林地
EchoesHealing = 治疗药水
EchoesMana = 法术力药水
EchoesMythic = 秘稀药水
EchoesUnknownCard = 此 Client 中没有此牌
EchoesCardEffect = 向你的收藏添加一张。编辑 Deck 将其加入。
EchoesHealingEffect = 一次使用：通过起动式异能获得 5 点生命。
EchoesManaEffect = 一次使用：通过法术力异能加一点任意颜色的法术力。
EchoesMythicEffect = 制作材料：与一个稀有遗物合成其秘稀形态。不能在牌桌使用。
EchoesLifeEffect = 装备时起始生命 +{ $life }。
EchoesCardsEffect = 装备时起始手牌 +{ $cards } · 手牌上限 +{ $maximum }。
EchoesMulliganEffect = 装备时免费 Mulligan +{ $number } 次。
EchoesGroveEffect =
    { $count ->
       *[other] 从一个可移除的神器开始，它在你的每个维持开始时派出 { $count } 个绿色 1/1 植物。
    }
EchoesDeckCount = 你的 Deck · { $number } / 40–60 张牌
EchoesDeckRules = 基本地免费。使用你拥有的牌，每种最多四张。草稿更改在保存前仅保存在本地。
EchoesSaveDeck = 保存 Deck
EchoesResetDeck = 放弃更改
EchoesAdd = 添加
EchoesRemove = 移除
EchoesConfirmBuy = 以 { $price } 金币购买 { $goods }？目标：{ $destination }。仅在服务器确认购买后消耗该商品。
EchoesConfirmSell = 以 { $price } 金币出售 { $goods }？这会消耗该件已拥有的物品。
EchoesConfirmMove = 将 { $goods } 移至 { $destination }？原有物品会交换至之前的栏位。
EchoesConfirmFuse = 消耗这些材料：{ $ingredients }。更强的遗物将移至 { $destination }。消耗的材料无法恢复。
EchoesConfirmDeck = 保存这个 { $number } 张牌的 Deck 供下一场对局使用？
EchoesConfirmPin = { $action }：{ $goods }？
EchoesFreezeConfirm = 冻结货架？未售出物品会保留到下次造访。空栏位会补货。
EchoesThawConfirm = 解冻货架？下次刷新或造访时所有物品都会重新随机生成。
EchoesRewardReady = 选择战利品
EchoesConfirmReward = 获得这 { $count } 张牌？已拥有的牌会改为给予显示的金币。
EchoesRewardCount = 已选择 { $selected } / { $required }
EchoesRewardLead = 在战斗中赢得的对手构筑的一部分。为此次远征选择卡牌；在商店将其加入 Deck。收藏中已有的牌会改为给予显示的金币。
EchoesRewardDuplicate = 已拥有 · +{ $gold } 金币
EchoesRewardInspect = 阅读卡牌
EchoesRewardSelected = 已选择
EchoesRewardSelect = 选择
EchoesRewardEmpty = 此对手没有符合条件的非基本牌。你仍会获得对局金币。
EchoesRewardClaim = 领取战利品并继续
EchoesFreezeShelf = 冻结货架
EchoesShelfFrozen = 货架已冻结
EchoesConfirmRefresh = 花费 { $price } 金币替换所有未固定的商品？已固定商品会保留。
EchoesConfirmMythic = 将功能商品 { $number } 替换为售价 24 金币的秘稀药水？该商品现有的固定状态会解除。此操作不会购买药水。
EchoesSellCardBtn = 出售 +{ $gold } 金币
EchoesSellCardTip = 以 { $gold } 金币出售未使用的牌
EchoesSellSaveFirstTip = 请先保存 Deck 更改，才能出售移除的牌
EchoesCardSold = 已出售 { $card }，获得 { $gold } 金币
EchoesRunSortNewestTip = 按最新排序
EchoesRunSortNameTip = 按名称排序（A–Z）
EchoesRunSortValueTip = 按金币价值排序
EchoesRunSortFamilyTip = 按物品系列排序
EchoesRunSortRarityTip = 按稀有度排序
EchoesRunGroupsTip = 物品分组
EchoesFreezeShelfTip = 冻结货架 – 未售出物品保留到下次造访
EchoesThawShelfTip = 货架已冻结 – 点击解冻
EchoesDeckButtonTip = 编辑 Deck（{ $count } 张牌）
EchoesRetireTip = 终止 – 放弃此次远征
EchoesNotEnoughGold = 金币不足
EchoesSpareCardsToggle = 多余卡牌（{ $count }）
EchoesSpareCardsTitle = 出售多余卡牌
EchoesSpareCardsLead = 活跃 Deck 和 Sideboard 以外拥有的非基本牌可出售换取金币。
EchoesSpareCardsNoneTip = Deck 以外没有未使用的非基本牌
EchoesConfirmSellCard = 以 { $price } 金币出售 { $card }？本次远征收藏中会移除一张未使用的该牌。
EchoesRewardClaimProgress = 领取战利品（{ $selected } / { $required }）
EchoesRewardNeedMore =
    { $count ->
       *[other] 再选择 { $count } 张牌以继续
    }
EchoesRewardMaxSelected = 已选满 – 请先点击已选卡牌取消选择
EchoesRewardEarnedGold = +{ $gold } 金币
EchoesRewardGoldBreakdownTip = 显示金币明细
EchoesRewardSourceDuel = 完成对局
EchoesRewardSourceRelics = 已装备遗物
EchoesRewardSourceDuplicates = 重复卡牌转换（领取时）
EchoesRewardDuplicateShort = 已拥有 · +{ $gold } 金币
EchoesRewardViewDeck = 查看 Deck（{ $count }）
EchoesRewardCurveLabel = 法术力曲线
AdventCalendar = 冬日酒馆 · 降临节日历
AdventTavern = 冬日酒馆
AdventName = 降临节日历
AdventGallery = 我的收藏
AdventDoors = 日历
AdventUnavailable = Central 无法完成请求。
AdventRetry = 重试
AdventLoading = 正在从 Central 加载…
AdventImageLoading = 正在加载你的私人插画…
AdventImageFailed = 无法加载插画。
AdventApplyDeck = 应用于 Deck
AdventEmpty = 你收集的降临节奖励会显示在这里。
AdventDoor = 第 { $door } 扇门
AdventLocked = 尚未开放
AdventAvailable = 谜题可用
AdventSolved = 已解开
