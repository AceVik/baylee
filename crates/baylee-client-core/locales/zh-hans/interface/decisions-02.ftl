NounCardsToHand =
    { $count ->
       *[other] 张要置于你手上的牌
    }
NounCardsToHandOf =
    { $count ->
       *[other] 张要置于 { $player } 手上的牌
    }
NounCardsToBottom =
    { $count ->
       *[other] 张要置于你牌库底的牌
    }
NounCardsFromLibraryOf =
    { $count ->
       *[other] 张来自 { $player } 牌库的牌
    }
NounCardsFromLibraryOrGraveyardOf =
    { $count ->
       *[other] 张来自 { $player } 牌库或坟墓场的牌
    }
NounCardsToTopOf =
    { $count ->
       *[other] 张要置于 { $player } 牌库顶的牌
    }
NounCardsToBottomOf =
    { $count ->
       *[other] 张要置于 { $player } 牌库底的牌
    }
NounCardsToPlay =
    { $count ->
       *[other] 张你本回合可以使用的牌
    }
NounCardsToBattlefield =
    { $count ->
       *[other] 张要放进战场的牌
    }
NounCardsToGraveyard =
    { $count ->
       *[other] 张要置入其拥有者坟墓场的牌
    }
NounCardsForFirstPile =
    { $count ->
       *[other] 张放入第一堆的牌（其余放入第二堆）
    }
NounCardsFromGraveyard =
    { $count ->
       *[other] 张来自你坟墓场的牌，或不选择以搜索你的牌库
    }
NounCardsOutside =
    { $count ->
       *[other] 张游戏外的牌
    }
NounPermanentsToSacrifice =
    { $count ->
       *[other] 个要牺牲的永久物
    }
NounLandsToRemoveCounters =
    { $count ->
       *[other] 个要移去指示物的地
    }
NounLandsToKeep =
    { $count ->
       *[other] 个要保留的地
    }
NounCreaturesToKeep =
    { $count ->
       *[other] 个要保留的生物
    }
NounPermanentsToKeep =
    { $count ->
       *[other] 个要保留的永久物
    }
NounCardsToKeep =
    { $count ->
       *[other] 张要保留的手牌
    }
NounCardsToDiscard =
    { $count ->
       *[other] 张要弃掉的牌
    }
NounPermanentsToTap =
    { $count ->
       *[other] 个要横置的未横置永久物
    }
NounPermanentsToReturn =
    { $count ->
       *[other] 个要移回其拥有者手牌的永久物
    }
NounCardsToExile =
    { $count ->
       *[other] 张要从你的坟墓场放逐的牌
    }
NounPermanentsToRemoveCounter =
    { $count ->
       *[other] 个要移去指示物的永久物
    }
NounPermanentsToLeaveTapped =
    { $count ->
       *[other] 个要保持横置的永久物
    }
NounNewHostsFor =
    { $count ->
       *[other] 个要由 { $aura } 结附的对象
    }
NounTheAura = 该灵气
NounPermanentsToCopy =
    { $count ->
       *[other] 个要复制的永久物
    }
NounPermanentsToUntap =
    { $count ->
       *[other] 个要重置的永久物
    }
NounDiscardsToReveal =
    { $count ->
       *[other] 张要用 Nephalia Academy 展示的弃牌（其他牌保持隐藏）
    }
NounCardsToReveal =
    { $count ->
       *[other] 张要展示的牌
    }
NounCardsToAmplify =
    { $count ->
       *[other] 张要为增效展示的牌
    }
NounCreaturesToDevour =
    { $count ->
       *[other] 个要吞噬的生物
    }
NounCardsToManifest =
    { $count ->
       *[other] 张要显化的牌
    }
NounCreaturesForRingBearer =
    { $count ->
       *[other] 个要成为你的魔戒使者的生物
    }
NounCardsToSplice =
    { $count ->
       *[other] 张要通联的牌
    }
NounCreatureForCipher =
    { $count ->
       *[other] 个要铭码其上的生物
    }
NounPermanentToChampion =
    { $count ->
       *[other] 个要拥护的永久物
    }
NounAttackersToBand =
    { $count ->
       *[other] 个要加入战队的进攻生物
    }
NounCreaturesForPile =
    { $count ->
       *[other] 个要放入此堆的生物
    }
NounCreaturesForPileOf =
    { $count ->
       *[other] 个要放入第 { $pile } / { $total } 堆的生物（每堆阻挡随机选择的进攻生物）
    }
NounCreaturesForLeft =
    { $count ->
       *[other] 个要放入“左”堆的生物（其余放入右堆）
    }
ChooseRiverLabel = 选择“左”（第一堆）或“右”：只有该堆和具有飞行异能的生物可以阻挡它
ChooseRiverLabelFor = { $attacker }：选择“左”或“右”；只有该堆和具有飞行异能的生物可以阻挡它
NounAttackersToBlock =
    { $count ->
       *[other] 个要阻挡的进攻生物
    }
NounAttackersForBlocker =
    { $count ->
       *[other] 个要由 { $blocker } 阻挡的进攻生物
    }
NounAttackersToBandWith =
    { $count ->
       *[other] 个要与 { $leader } 组成战队的进攻生物
    }
ChooseUpTo = 选择至多 { $count } { $noun }
ChooseNewTarget = 选择新目标
ChooseNewTargetOrKeep = 选择新目标，或不选择以保留此目标
TargetBeforeZoneChange = 改变区域之前
TargetReturnedHint = 要指定返回的牌为目标，请在下方重新选择。
ChooseExactlyOrNoTaps =
    { $count ->
       *[other] 选择恰好 { $count } 个永久物横置，或不选择
    }
ChooseExactly = 选择 { $count } { $noun }
ChooseBetween = 选择 { $min }–{ $max } { $noun }
ChooseCreatureType = 选择一种生物类别
ChooseBasicLandType = 选择一种基本地类别
ChooseLandType = 选择一种地类别
ChooseCardType = 选择一种牌的类别
ChooseCardName = 选择一个牌名
ChooseColour = 选择一种颜色
ChooseColours = 选择一种或多种颜色
ChooseCounters = 多少个 { $counter }？（{ $min }–{ $max }）
ChooseCountersNamed = 在 { $target } 上放多少个 { $counter }？（{ $min }–{ $max }）
ChooseReadAheadChapter = 超前阅读：选择起始章节（{ $min }–{ $max }）
ChooseReadAheadChapterNamed = 为 { $target } 超前阅读：选择起始章节（{ $min }–{ $max }）
ChooseNumberIn = 选择一个数字（{ $min }–{ $max }）
ChooseNumberFrom = 选择一个数字（至少 { $min }）
CounterShare = 将 { $counter } 分配给目标 { $position } / { $total }，剩余 { $remaining } 个待分配（{ $min }–{ $max }）
CounterShareNamed = { $target } 上的 { $counter }（{ $position } / { $total }），剩余 { $remaining } 个待分配（{ $min }–{ $max }）
CombatDamageShare = 分配给生物 { $position } / { $total } 的战斗伤害，剩余 { $remaining } 点待分配（{ $min }–{ $max }）
CombatDamageShareNamed = 从 { $source } 分配给 { $recipient } 的战斗伤害（{ $position } / { $total }），剩余 { $remaining } 点待分配（{ $min }–{ $max }）
CombatDamageTrample = – 此处 { $lethal } 点为致命伤害。所有阻挡者都被分配致命伤害后，其余伤害践踏至被进攻者。
StackBoughtBack = 已支付回购：结算时返回手牌
StackKicked =
    { $count ->
       *[other] 已增幅 { $count } 次
    }
ChoosePlayer = 选择一位玩家
ChooseHowToCast = 选择施放方式
ChooseMode = 选择一个模式
ChooseModes = 勾选模式，然后施放
ChooseCardAction = 选择如何处理此牌
CastNormally = 施放
ChoosePileForHand = 选择一堆置于你手上；另一堆进入你的坟墓场
CastModeNumber = 模式 { $number }
CastBackFace = 背面
CastLandFace = 作为地使用
CastMiracle = 奇迹
CastMadness = 癫狂
CastFlashback = 闪回
CastForetell = 预示
CastPlot = 密谋
CastImpending = 临兆
CastAwaken = 觉醒
CastBeamMeUp = 传送我
CastMayhem = 混乱
CastDash = 突袭
CastBlitz = 疾袭
CastWarp = 扭曲
CastSneak = 潜袭
CastEmerge = 现出
CastFused = 融合
CastMutate = 合变
CastBestow = 授予

ChosenManaValueOfMost = （法术力值总和：{ $chosen }，至多 { $most }）
ChosenPowerOfMost = （总力量：{ $chosen }，至多 { $most }）
ChosenToughnessOfMost = （总防御力：{ $chosen }，至多 { $most }）
