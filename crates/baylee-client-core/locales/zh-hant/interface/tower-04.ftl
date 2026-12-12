EchoesCradleTier = 你可以支付 { $mana } 點任意類別的魔法力以派出一個綠色 1/1 植物。
EchoesCradleTwoTier = 你可以支付 { $mana } 點任意類別的魔法力以派出兩個綠色 1/1 植物。
EchoesBannerTier = 由你操控的生物衍生物得 +{ $power }/+{ $toughness }。
EchoesBannerTrample = 它們也具有踐踏異能。
EchoesHarvestEvent = 每個由你操控的生物衍生物死去時，在此儲存一個充電指示物。其他死亡和放逐不計入。
EchoesRootsEvent = 每個在你操控下進戰場的生物衍生物在此儲存一個充電指示物。非衍生物生物不計入。
EchoesStoredManaTier =
    { $count ->
       *[other] 橫置並消耗 { $count } 個充電指示物：加 { $mana } 點{ $color }魔法力。
    }
EchoesStoredManaFreeTier =
    { $count ->
       *[other] 消耗 { $count } 個充電指示物：加 { $mana } 點{ $color }魔法力。不需橫置。
    }
EchoesColorlessMana = 無色
EchoesGreenMana = 綠色
EchoesSatchel = 學者背包
EchoesCompass = 尋路者羅盤
EchoesGrove = 活生樹林
EchoesHealing = 治療藥水
EchoesMana = 魔法力藥水
EchoesMythic = 秘稀藥水
EchoesUnknownCard = 此 Client 無法使用此牌
EchoesCardEffect = 將一張加入你的收藏。編輯 Deck 以納入它。
EchoesHealingEffect = 使用一次：透過起動式異能獲得 5 點生命。
EchoesManaEffect = 使用一次：透過魔法力異能加一點任意顏色的魔法力。
EchoesMythicEffect = 製作材料：與一件稀有遺物合成其秘稀形態。不能在牌桌上使用。
EchoesLifeEffect = 裝備時起始生命 +{ $life }。
EchoesCardsEffect = 裝備時起始手牌 +{ $cards } 張 · 手牌數量上限 +{ $maximum }。
EchoesMulliganEffect = 裝備時免費調度 +{ $number } 次。
EchoesGroveEffect =
    { $count ->
       *[other] 開始時有一個可移除神器，在你的每個維持開始時派出 { $count } 個綠色 1/1 植物。
    }
EchoesDeckCount = 你的 Deck · { $number } / 40–60 張牌
EchoesDeckRules = 基本地免費。使用你擁有的牌，每種最多四張。草稿變更會保留在本機直到儲存。
EchoesSaveDeck = 儲存 Deck
EchoesResetDeck = 捨棄變更
EchoesAdd = 加入
EchoesRemove = 移除
EchoesConfirmBuy = 以 { $price } 金幣購買 { $goods }？目的地：{ $destination }。只有 Server 確認購買後才會消耗商品。
EchoesConfirmSell = 以 { $price } 金幣出售 { $goods }？這會消耗你擁有的該件物品。
EchoesConfirmMove = 將 { $goods } 移至 { $destination }？該欄位的物品會交換至原欄位。
EchoesConfirmFuse = 消耗這些材料：{ $ingredients }。較強的遺物會放至 { $destination }。消耗的材料無法取回。
EchoesConfirmDeck = 為下一場對決儲存這副 { $number } 張牌的 Deck？
EchoesConfirmPin = { $action }：{ $goods }？
EchoesFreezeConfirm = 凍結貨架？未售出的物品會保留至下次造訪。空欄位會補貨。
EchoesThawConfirm = 解除凍結貨架？下次重新整理或造訪時所有物品都會重新抽選。
EchoesRewardReady = 選擇戰利品
EchoesConfirmReward = 取得這 { $count } 張牌？已擁有的牌會改為提供顯示的金幣。
EchoesRewardCount = 已選 { $selected } / { $required }
EchoesRewardLead = 從對手構築中贏得的戰利品。為本次遠征選擇卡牌；在商店將它們加入 Deck。收藏中已有的牌會改為提供顯示的金幣。
EchoesRewardDuplicate = 已擁有 · +{ $gold } 金幣
EchoesRewardInspect = 閱讀卡牌
EchoesRewardSelected = 已選
EchoesRewardSelect = 選擇
EchoesRewardEmpty = 此對手沒有符合條件的非基本牌。你仍會獲得對決金幣。
EchoesRewardClaim = 領取戰利品並繼續
EchoesFreezeShelf = 凍結貨架
EchoesShelfFrozen = 貨架已凍結
EchoesConfirmRefresh = 花費 { $price } 金幣替換所有未釘選商品？釘選的商品會保留。
EchoesConfirmMythic = 以售價 24 金幣的秘稀藥水替換功能商品 { $number }？該商品原有的釘選會解除。此操作不會購買藥水。
EchoesSellCardBtn = 出售 +{ $gold } 金幣
EchoesSellCardTip = 以 { $gold } 金幣出售未使用的牌
EchoesSellSaveFirstTip = 請先儲存 Deck 變更，才能出售移除的牌
EchoesCardSold = 已出售 { $card }，獲得 +{ $gold } 金幣
EchoesRunSortNewestTip = 依最新排序
EchoesRunSortNameTip = 依名稱排序（A–Z）
EchoesRunSortValueTip = 依金幣價值排序
EchoesRunSortFamilyTip = 依物品系列排序
EchoesRunSortRarityTip = 依稀有度排序
EchoesRunGroupsTip = 物品分組
EchoesFreezeShelfTip = 凍結貨架 – 保留未售出的物品至下次造訪
EchoesThawShelfTip = 貨架已凍結 – 點選解除凍結
EchoesDeckButtonTip = 編輯 Deck（{ $count } 張牌）
EchoesRetireTip = 退出 – 放棄此次遠征
EchoesNotEnoughGold = 金幣不足
EchoesSpareCardsToggle = 多餘的牌（{ $count }）
EchoesSpareCardsTitle = 出售多餘的牌
EchoesSpareCardsLead = 你擁有但不在目前 Deck 或 Sideboard 中的非基本牌可出售換取金幣。
EchoesSpareCardsNoneTip = Deck 以外沒有未使用的非基本牌
EchoesConfirmSellCard = 以 { $price } 金幣出售 { $card }？將從本次遠征收藏中移除一張未使用的同名牌。
EchoesRewardClaimProgress = 領取戰利品（{ $selected } / { $required }）
EchoesRewardNeedMore =
    { $count ->
       *[other] 再選擇 { $count } 張牌以繼續
    }
EchoesRewardMaxSelected = 選擇已滿 – 請先點選已選卡牌取消選擇
EchoesRewardEarnedGold = +{ $gold } 金幣
EchoesRewardGoldBreakdownTip = 顯示金幣明細
EchoesRewardSourceDuel = 完成對決
EchoesRewardSourceRelics = 已裝備遺物
EchoesRewardSourceDuplicates = 重複牌轉換（領取時）
EchoesRewardDuplicateShort = 已擁有 · +{ $gold } 金幣
EchoesRewardViewDeck = 查看 Deck（{ $count }）
EchoesRewardCurveLabel = 魔法力曲線
AdventCalendar = 冬日酒館 · 降臨節日曆
AdventTavern = 冬日酒館
AdventName = 降臨節日曆
AdventGallery = 我的收藏
AdventDoors = 日曆
AdventUnavailable = Central 無法完成請求。
AdventRetry = 重試
AdventLoading = 正在從 Central 載入…
AdventImageLoading = 正在載入你的私人美術…
AdventImageFailed = 無法載入美術。
AdventApplyDeck = 套用至 Deck
AdventEmpty = 你收集的降臨節獎勵會顯示在此。
AdventDoor = 第 { $door } 扇門
AdventLocked = 尚未開啟
AdventAvailable = 謎題可用
AdventSolved = 已解開
