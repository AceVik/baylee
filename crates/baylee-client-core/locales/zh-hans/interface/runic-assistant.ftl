RunicRewardDrain = 每位对手失去 { $count } 点生命
RunicRewardScry = 占卜 { $count }
RunicRewardPlant =
    { $count ->
       *[other] 派出 { $count } 个 1/1 绿色植物衍生生物
    }
RunicRewardDraw = 抓一张牌
RunicRewardSoldier =
    { $count ->
       *[other] 派出 { $count } 个 1/1 白色士兵衍生生物
    }
RunicRewardMana = 加一点任意颜色的法术力
RunicRewardGuard = 由你操控的生物得 +0/+{ $count } 直到回合结束
RunicRewardPower = 由你操控的生物得 +{ $count }/+0 直到回合结束
RunicRewardLoot = 抓一张牌，然后弃一张牌
RunicAttackDrain = 每当一个或多个由你操控的生物进攻时，每位对手失去 1 点生命。
RunicDiscardLife = 每当你弃一张牌时，你获得 1 点生命。
FilterChipHideInDeck = 不在 Deck 中
FilterChipHideInSide = 不在 Sideboard 中
FilterResetAll = 重置筛选
FilterSectionSort = 排序
FilterSectionQuery = 高级搜索查询
PlatePlayerRank = 玩家
PlateDeckRank = Deck
PlateTopAward = 最高徽章
PlateEstimated = Deck（估计）
PrivateDeckChanged = 此 Deck 已在另一设备上更改。保存前请加载其当前版本。
PrivateDraftRecoveredCopy = 此 Deck 已在另一设备上更改。你的未保存编辑已作为单独副本打开。
AiKindHouse = 系统 AI
AiKindModel = 语言模型
AiKindNet = Baylee AI
AiKindOther = AI
AiBadgeSpoken = AI 玩家：{ $label }（{ $kind }）
# An AI account's name in a sentence.
# Arguments: name
AiNamed = { $name }（AI）
AiPlaysFair = 它和你一样只能根据自己的视角行动。
AiModelProvider = 其提供商会收到它参与的游戏操作。
AssistName = 助手
AssistSearchHint = 描述你要找的内容…
AssistTableHint = 描述你的牌桌…
AssistRefines = 细化当前筛选。
AssistTierLow = 快速
AssistTierMedium = 均衡
AssistTierHigh = 深入
AssistVia = 通过 { $provider } · 今日剩余 { $left } / { $daily }
AssistPrivacy = 你的文字将发送给外部提供商 { $provider } 处理。
AssistCreateFilter = 创建筛选
AssistFillTable = 填写牌桌
AssistCancel = 取消
AssistProgress = { $secs } 秒，最多 { $limit } 秒
AssistCount = { $count } / { $limit }
AssistFilterSet = 筛选已设置。
AssistTableFilled = 牌桌已填写。请检查标记的字段。
AssistUndo = 撤销
AssistMarked = 由助手设置
AssistTimeout = 耗时过长。请尝试减少文字或选择“快速”。
AssistUnreadable = 回答不可用。请换一种说法。
AssistUnavailable = 助手目前不可用。
AssistNeedsCentral = 助手需要 Baylee Central Account。请登录后使用。
AssistNotOffered = Baylee Central 目前不提供助手。
AssistRunning = 仍有请求在运行。请稍候。
AssistExhausted = 今日额度已用完。明天再来。
AssistBusy = 目前繁忙。请稍后重试。
AssistFailed = 操作失败。请重试。
AssistDeckOffer = 请求 AI 识别卡牌和版本。采用前请检查列表。
AssistReadDeck = 使用助手读取
AssistDeckTooLong = 助手最多读取 60,000 个字符。请减少粘贴内容。
AssistDeckRead = 由助手读取。行数：{ $count } · 卡牌：{ $copies }。它可能读错：采用前请检查列表。
AssistDeckTook = 由助手导入。行数：{ $count } · 卡牌：{ $copies }
AssistNoDeck = 助手未在此文本中找到 Deck 列表。
