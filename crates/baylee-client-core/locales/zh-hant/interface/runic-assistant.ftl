RunicRewardDrain = 每位對手各失去 { $count } 點生命
RunicRewardScry = 占卜 { $count }
RunicRewardPlant =
    { $count ->
       *[other] 派出 { $count } 個 1/1 綠色植物生物衍生物
    }
RunicRewardDraw = 抽一張牌
RunicRewardSoldier =
    { $count ->
       *[other] 派出 { $count } 個 1/1 白色士兵生物衍生物
    }
RunicRewardMana = 加一點任意顏色的魔法力
RunicRewardGuard = 由你操控的生物得 +0/+{ $count } 直到回合結束
RunicRewardPower = 由你操控的生物得 +{ $count }/+0 直到回合結束
RunicRewardLoot = 抽一張牌，然後棄一張牌
RunicAttackDrain = 每當一個或多個由你操控的生物攻擊時，每位對手各失去 1 點生命。
RunicDiscardLife = 每當你棄一張牌時，你獲得 1 點生命。
FilterChipHideInDeck = 不在 Deck 中
FilterChipHideInSide = 不在 Sideboard 中
FilterResetAll = 重設篩選
FilterSectionSort = 排序
FilterSectionQuery = 進階搜尋查詢
PlatePlayerRank = 玩家
PlateDeckRank = Deck
PlateTopAward = 最高徽章
PlateEstimated = Deck（估計）
PrivateDeckChanged = 此 Deck 已在另一台裝置上變更。儲存前請載入目前版本。
PrivateDraftRecoveredCopy = 此 Deck 已在另一台裝置上變更。你未儲存的編輯已作為獨立副本開啟。
AiKindHouse = 內建 AI
AiKindModel = 語言模型
AiKindNet = Baylee AI
AiKindOther = AI
AiBadgeSpoken = AI 玩家：{ $label }（{ $kind }）
# An AI account's name in a sentence.
# Arguments: name
AiNamed = { $name }（AI）
AiPlaysFair = 它和你一樣依自己的視角遊玩。
AiModelProvider = 其提供者會收到它所遊玩對局的操作。
AssistName = 助理
AssistSearchHint = 描述你要尋找的內容…
AssistTableHint = 描述你的牌桌…
AssistRefines = 進一步調整目前的篩選。
AssistTierLow = 快速
AssistTierMedium = 均衡
AssistTierHigh = 詳盡
AssistVia = 透過 { $provider } · 今日剩餘 { $left } / { $daily }
AssistPrivacy = 你的文字會傳送至外部提供者 { $provider } 處理。
AssistCreateFilter = 建立篩選
AssistFillTable = 填寫牌桌
AssistCancel = 取消
AssistProgress = { $secs } 秒，上限 { $limit } 秒
AssistCount = { $count } / { $limit }
AssistFilterSet = 已設定篩選。
AssistTableFilled = 已填寫牌桌。請檢查標記的欄位。
AssistUndo = 復原
AssistMarked = 由助理設定
AssistTimeout = 花費時間過長。請減少文字或選擇「快速」。
AssistUnreadable = 回答無法使用。請換個說法。
AssistUnavailable = 助理目前無法使用。
AssistNeedsCentral = 助理需要 Baylee Central Account。請登入後使用。
AssistNotOffered = Baylee Central 目前未提供助理。
AssistRunning = 仍有請求正在執行。請稍候。
AssistExhausted = 今日額度已用完。明天再來。
AssistBusy = 目前忙碌中。請稍後重試。
AssistFailed = 操作失敗。請重試。
AssistDeckOffer = 請 AI 辨識卡牌與版本。採用前請檢查清單。
AssistReadDeck = 使用助理讀取
AssistDeckTooLong = 助理最多讀取 60,000 個字元。請減少貼上的內容。
AssistDeckRead = 已由助理讀取。列數：{ $count } · 牌數：{ $copies }。它可能讀錯：採用前請檢查清單。
AssistDeckTook = 已使用助理匯入。列數：{ $count } · 牌數：{ $copies }
AssistNoDeck = 助理在此文字中找不到 Deck 清單。
