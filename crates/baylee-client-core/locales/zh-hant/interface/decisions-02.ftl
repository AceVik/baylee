NounCardsToHand =
    { $count ->
       *[other] 張置入你手上的牌
    }
NounCardsToHandOf =
    { $count ->
       *[other] 張置入 { $player } 手上的牌
    }
NounCardsToBottom =
    { $count ->
       *[other] 張置於你牌庫底的牌
    }
NounCardsFromLibraryOf =
    { $count ->
       *[other] 張 { $player } 牌庫中的牌
    }
NounCardsFromLibraryOrGraveyardOf =
    { $count ->
       *[other] 張 { $player } 牌庫或墳墓場中的牌
    }
NounCardsToTopOf =
    { $count ->
       *[other] 張置於 { $player } 牌庫頂的牌
    }
NounCardsToBottomOf =
    { $count ->
       *[other] 張置於 { $player } 牌庫底的牌
    }
NounCardsToPlay =
    { $count ->
       *[other] 張此回合可使用的牌
    }
NounCardsToBattlefield =
    { $count ->
       *[other] 張置於戰場的牌
    }
NounCardsToGraveyard =
    { $count ->
       *[other] 張置入其擁有者墳墓場的牌
    }
NounCardsForFirstPile =
    { $count ->
       *[other] 張放入第一堆的牌（其餘放入第二堆）
    }
NounCardsFromGraveyard =
    { $count ->
       *[other] 張你墳墓場中的牌，或不選以搜尋牌庫
    }
NounCardsOutside =
    { $count ->
       *[other] 張遊戲外的牌
    }
NounPermanentsToSacrifice =
    { $count ->
       *[other] 個要犧牲的永久物
    }
NounLandsToRemoveCounters =
    { $count ->
       *[other] 個要移去指示物的地
    }
NounLandsToKeep =
    { $count ->
       *[other] 個要保留的地
    }
NounCreaturesToKeep =
    { $count ->
       *[other] 個要保留的生物
    }
NounPermanentsToKeep =
    { $count ->
       *[other] 個要保留的永久物
    }
NounCardsToKeep =
    { $count ->
       *[other] 張要保留的手牌
    }
NounCardsToDiscard =
    { $count ->
       *[other] 張要棄掉的牌
    }
NounPermanentsToTap =
    { $count ->
       *[other] 個要橫置的未橫置永久物
    }
NounPermanentsToReturn =
    { $count ->
       *[other] 個要移回其擁有者手上的永久物
    }
NounCardsToExile =
    { $count ->
       *[other] 張要從你墳墓場放逐的牌
    }
NounPermanentsToRemoveCounter =
    { $count ->
       *[other] 個要移去指示物的永久物
    }
NounPermanentsToLeaveTapped =
    { $count ->
       *[other] 個維持橫置的永久物
    }
NounNewHostsFor =
    { $count ->
       *[other] 個讓 { $aura } 結附的物件
    }
NounTheAura = 該靈氣
NounPermanentsToCopy =
    { $count ->
       *[other] 個要複製的永久物
    }
NounPermanentsToUntap =
    { $count ->
       *[other] 個要重置的永久物
    }
NounDiscardsToReveal =
    { $count ->
       *[other] 張要以 Nephalia Academy 展示的棄牌（其餘保持隱藏）
    }
NounCardsToReveal =
    { $count ->
       *[other] 張要展示的牌
    }
NounCardsToAmplify =
    { $count ->
       *[other] 張為增強而展示的牌
    }
NounCreaturesToDevour =
    { $count ->
       *[other] 個要吞噬的生物
    }
NounCardsToManifest =
    { $count ->
       *[other] 張要顯化的牌
    }
NounCreaturesForRingBearer =
    { $count ->
       *[other] 個作為你的持戒者的生物
    }
NounCardsToSplice =
    { $count ->
       *[other] 張要連繫的牌
    }
NounCreatureForCipher =
    { $count ->
       *[other] 個要編碼其上的生物
    }
NounPermanentToChampion =
    { $count ->
       *[other] 個要擁護的永久物
    }
NounAttackersToBand =
    { $count ->
       *[other] 個加入組隊的攻擊者
    }
NounCreaturesForPile =
    { $count ->
       *[other] 個放入此堆的生物
    }
NounCreaturesForPileOf =
    { $count ->
       *[other] 個放入第 { $pile } 堆（共 { $total } 堆）的生物（每堆阻擋隨機選擇的攻擊者）
    }
NounCreaturesForLeft =
    { $count ->
       *[other] 個放入「左」堆的生物（其餘放在右邊）
    }
ChooseRiverLabel = 選擇「左」（第一堆）或「右」：只有該堆和具飛行異能的生物能阻擋它
ChooseRiverLabelFor = { $attacker }：選擇「左」或「右」；只有該堆和具飛行異能的生物能阻擋它
NounAttackersToBlock =
    { $count ->
       *[other] 個要阻擋的攻擊者
    }
NounAttackersForBlocker =
    { $count ->
       *[other] 個讓 { $blocker } 阻擋的攻擊者
    }
NounAttackersToBandWith =
    { $count ->
       *[other] 個與 { $leader } 組隊的攻擊者
    }
ChooseUpTo = 選擇至多 { $count } { $noun }
ChooseNewTarget = 選擇新目標
ChooseNewTargetOrKeep = 選擇新目標，或不選擇以保留目前目標
TargetBeforeZoneChange = 它改變區域之前
TargetReturnedHint = 要以移回的牌為目標，請在下方重新選擇。
ChooseExactlyOrNoTaps =
    { $count ->
       *[other] 選擇剛好 { $count } 個永久物橫置，或不選擇
    }
ChooseExactly = 選擇 { $count } { $noun }
ChooseBetween = 選擇 { $min }–{ $max } { $noun }
ChooseCreatureType = 選擇生物類別
ChooseBasicLandType = 選擇基本地類別
ChooseLandType = 選擇地類別
ChooseCardType = 選擇卡牌類別
ChooseCardName = 選擇牌名
ChooseColour = 選擇顏色
ChooseColours = 選擇一種或多種顏色
ChooseCounters = 多少個 { $counter }？（{ $min }–{ $max }）
ChooseCountersNamed = 在 { $target } 上放多少個 { $counter }？（{ $min }–{ $max }）
ChooseReadAheadChapter = 超前閱讀：選擇起始章節（{ $min }–{ $max }）
ChooseReadAheadChapterNamed = 對 { $target } 超前閱讀：選擇起始章節（{ $min }–{ $max }）
ChooseNumberIn = 選擇數字（{ $min }–{ $max }）
ChooseNumberFrom = 選擇數字（{ $min } 或以上）
CounterShare = 對目標 { $position } / { $total } 分配 { $counter }，剩餘 { $remaining } 個待分配（{ $min }–{ $max }）
CounterShareNamed = 在 { $target } 上放置 { $counter }（{ $position } / { $total }），剩餘 { $remaining } 個待分配（{ $min }–{ $max }）
CombatDamageShare = 對生物 { $position } / { $total } 分配戰鬥傷害，剩餘 { $remaining } 點（{ $min }–{ $max }）
CombatDamageShareNamed = 從 { $source } 對 { $recipient } 分配戰鬥傷害（{ $position } / { $total }），剩餘 { $remaining } 點（{ $min }–{ $max }）
CombatDamageTrample = – 在此 { $lethal } 點為致命傷害。每個阻擋者都分配到致命傷害後，其餘傷害會踐踏至其攻擊的目標。
StackBoughtBack = 已支付回購：結算時回到手上
StackKicked =
    { $count ->
       *[other] 已增幅 { $count } 次
    }
ChoosePlayer = 選擇玩家
ChooseHowToCast = 選擇施放方式
ChooseMode = 選擇模式
ChooseModes = 勾選模式，然後施放
ChooseCardAction = 選擇如何處理此牌
CastNormally = 施放
ChoosePileForHand = 選擇一堆置入你手上；另一堆置入你的墳墓場
CastModeNumber = 模式 { $number }
CastBackFace = 背面
CastLandFace = 作為地使用
CastMiracle = 奇蹟
CastMadness = 瘋魔
CastFlashback = 返照
CastForetell = 預示
CastPlot = 密謀
CastImpending = 降臨
CastAwaken = 覺醒
CastBeamMeUp = 傳送上艦
CastMayhem = 混亂
CastDash = 疾襲
CastBlitz = 突擊
CastWarp = 扭曲
CastSneak = 潛行
CastEmerge = 浮現
CastFused = 熔合
CastMutate = 變容
CastBestow = 授禮

ChosenManaValueOfMost = （總魔法力值：{ $chosen }，至多 { $most }）
ChosenPowerOfMost = （總力量：{ $chosen }，至多 { $most }）
ChosenToughnessOfMost = （總防禦力：{ $chosen }，至多 { $most }）
