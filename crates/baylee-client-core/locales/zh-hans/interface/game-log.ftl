LogReturned = { $player } 回来了
LogLandPlayedYou = { $you_subject } 使用了 { $land }{ $from }
LogLandPlayed = { $player } 使用了 { $land }{ $from }
LogCastYou = { $you_subject } 施放了 { $spell }{ $from }
LogCast = { $player } 施放了 { $spell }{ $from }
LogAbilityYou = { $you_subject } 将 { $source } 的一个异能放入堆叠
LogAbility = { $player } 将 { $source } 的一个异能放入堆叠
LogActivatedYou = { $you_subject } 起动了 { $source }
LogActivated = { $player } 起动了 { $source }
LogTriggeredYou = { $source } 为 { $you_object } 触发
LogTriggered = { $source } 为 { $player } 触发
LogLifeNowPoints =
    { $count ->
       *[other] 现在有 { $life } 点生命（原为 { $before }）
    }
LogCountered = { $spell } 被反击
LogDidNotResolve = { $object } 未结算
LogAbilityDidNotResolve = { $object } 的一个异能未结算
LogDrewYou = { $you_subject } 抓了 { $cards }
LogDrew = { $player } 抓了 { $cards }
LogDrewCardsYou =
    { $count ->
       *[other] { $you_subject } 抓了 { $count } 张牌
    }
LogDrewCards =
    { $count ->
       *[other] { $player } 抓了 { $count } 张牌
    }
LogDiscardedYou = { $you_subject } 弃掉了 { $card }
LogDiscarded = { $player } 弃掉了 { $card }
LogMovedShuffled = { $object } 从 { $from } 洗入 { $to }
LogOntoLibraryTopYou = 你的牌库顶
LogOntoLibraryTop = { $player } 的牌库顶
LogOntoLibraryBottomYou = 你的牌库底
LogOntoLibraryBottom = { $player } 的牌库底
LogIntoLibraryAtYou = 你的牌库顶第 { $position } 张
LogIntoLibraryAt = { $player } 的牌库顶第 { $position } 张
LogFromOwnHand = 从其手牌
LogFromOwnLibrary = 从其牌库
LogFromOwnGraveyard = 从其坟墓场
LogYouSubject = 你
LogYouObject = 你
LogYouIndirect = 你
LogLostEmptyDrawYou = { $you_subject } 尝试从空牌库抓牌
LogLostPoisonYou = { $you_subject } 有十个或更多中毒指示物
LogLostCommanderDamageYou = { $you_subject } 受到同一 Commander 的 21 点或更多战斗伤害
LogLostConcededYou = { $you_subject } 认输了
LogLostEffectYou = 一个效应使 { $you_object } 输掉游戏
LogMoved = { $object } 从 { $from } 移至 { $to }
LogFromLibraryYou = 你的牌库
LogFromLibrary = { $player } 的牌库
LogFromHandYou = 你的手牌
LogFromHand = { $player } 的手牌
LogFromGraveyardYou = 你的坟墓场
LogFromGraveyard = { $player } 的坟墓场
LogFromBattlefield = 战场
LogFromExile = 放逐区
LogFromCommand = 统帅区
LogIntoLibraryYou = 你的牌库
LogIntoLibrary = { $player } 的牌库
LogIntoHandYou = 你的手牌
LogIntoHand = { $player } 的手牌
LogIntoGraveyardYou = 你的坟墓场
LogIntoGraveyard = { $player } 的坟墓场
LogIntoBattlefield = 战场
LogIntoExile = 放逐区
LogIntoCommand = 统帅区
LogCreatedYou = { $you_subject } 派出了 { $token }
LogCreated = { $player } 派出了 { $token }
LogCombatDamageYou = { $source } 对 { $you_indirect } 造成了 { $amount } 点战斗伤害
LogDamageYou = { $source } 对 { $you_indirect } 造成了 { $amount } 点伤害
LogCombatDamage = { $source } 对 { $recipient } 造成了 { $amount } 点战斗伤害
LogDamage = { $source } 对 { $recipient } 造成了 { $amount } 点伤害
LogDamageUnsourcedYou = { $you_subject } 受到了 { $amount } 点伤害
LogDamageUnsourced = { $recipient } 受到了 { $amount } 点伤害
LogLifePointsYou =
    { $count ->
       *[other] { $you_subject } 的生命变为 { $life }（原为 { $before }）
    }
LogLifePoints =
    { $count ->
       *[other] { $player } 的生命变为 { $life }（原为 { $before }）
    }
LogPlayerCountersYou = { $you_subject } 的 { $counter } 变为 { $count } 个（原为 { $before }）
LogPlayerCounters = { $player } 的 { $counter } 变为 { $count } 个（原为 { $before }）
LogCountersGot = { $object } 获得了 { $count } 个 { $counter }
LogCounters = { $object } 的 { $counter } 变为 { $count } 个（原为 { $before }）
LogCountersPlus =
    { $count ->
       *[other] +{ $power }/+{ $toughness } 指示物
    }
LogCountersMinus =
    { $count ->
       *[other] -{ $power }/-{ $toughness } 指示物
    }
LogCountersLoyalty =
    { $count ->
       *[other] 忠诚指示物
    }
LogCountersBore =
    { $count ->
       *[other] 洞穴指示物
    }
LogCountersShield =
    { $count ->
       *[other] 护盾指示物
    }
LogCountersDefense =
    { $count ->
       *[other] 防御指示物
    }
LogCountersLore =
    { $count ->
       *[other] 传承指示物
    }
LogCountersTime =
    { $count ->
       *[other] 时间指示物
    }
LogCountersAge =
    { $count ->
       *[other] 年代指示物
    }
LogCountersCharge =
    { $count ->
       *[other] 充电指示物
    }
LogCountersPoison =
    { $count ->
       *[other] 中毒指示物
    }
LogCountersEnergy =
    { $count ->
       *[other] 能量指示物
    }
LogCountersRad =
    { $count ->
       *[other] 辐射指示物
    }
LogCountersFlying =
    { $count ->
       *[other] 飞行指示物
    }
LogCountersShadow =
    { $count ->
       *[other] 虚影指示物
    }
LogCountersIndestructible =
    { $count ->
       *[other] 不灭指示物
    }
LogCountersFirstStrike =
    { $count ->
       *[other] 先攻指示物
    }
LogCountersDoubleStrike =
    { $count ->
       *[other] 连击指示物
    }
LogCountersHaste =
    { $count ->
       *[other] 敏捷指示物
    }
LogCountersHexproof =
    { $count ->
       *[other] 辟邪指示物
    }
LogCountersMenace =
    { $count ->
       *[other] 威慑指示物
    }
LogCountersReach =
    { $count ->
       *[other] 延势指示物
    }
LogCountersTrample =
    { $count ->
       *[other] 践踏指示物
    }
LogCountersVigilance =
    { $count ->
       *[other] 警戒指示物
    }
LogCountersHone =
    { $count ->
       *[other] 精进指示物
    }
LogCountersLifelink =
    { $count ->
       *[other] 系命指示物
    }
LogCountersDeathtouch =
    { $count ->
       *[other] 死触指示物
    }
LogCountersLevel =
    { $count ->
       *[other] 等级指示物
    }
