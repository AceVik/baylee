LogReturned = { $player } 回來了
LogLandPlayedYou = { $you_subject } 使用了 { $land }{ $from }
LogLandPlayed = { $player } 使用了 { $land }{ $from }
LogCastYou = { $you_subject } 施放了 { $spell }{ $from }
LogCast = { $player } 施放了 { $spell }{ $from }
LogAbilityYou = { $you_subject } 將 { $source } 的一個異能置入堆疊
LogAbility = { $player } 將 { $source } 的一個異能置入堆疊
LogActivatedYou = { $you_subject } 起動了 { $source }
LogActivated = { $player } 起動了 { $source }
LogTriggeredYou = { $source } 為 { $you_object } 觸發
LogTriggered = { $source } 為 { $player } 觸發
LogLifeNowPoints =
    { $count ->
       *[other] 目前生命為 { $life }（原為 { $before }）
    }
LogCountered = { $spell } 被反擊
LogDidNotResolve = { $object } 未結算
LogAbilityDidNotResolve = { $object } 的一個異能未結算
LogDrewYou = { $you_subject } 抽了 { $cards }
LogDrew = { $player } 抽了 { $cards }
LogDrewCardsYou =
    { $count ->
       *[other] { $you_subject } 抽了 { $count } 張牌
    }
LogDrewCards =
    { $count ->
       *[other] { $player } 抽了 { $count } 張牌
    }
LogDiscardedYou = { $you_subject } 棄掉了 { $card }
LogDiscarded = { $player } 棄掉了 { $card }
LogMovedShuffled = { $object } 被洗牌，{ $from } { $to }
LogOntoLibraryTopYou = 於你的牌庫頂
LogOntoLibraryTop = 於 { $player } 的牌庫頂
LogOntoLibraryBottomYou = 於你的牌庫底
LogOntoLibraryBottom = 於 { $player } 的牌庫底
LogIntoLibraryAtYou = 於你的牌庫頂往下第 { $position } 張
LogIntoLibraryAt = 於 { $player } 的牌庫頂往下第 { $position } 張
LogFromOwnHand = 從其手上
LogFromOwnLibrary = 從其牌庫
LogFromOwnGraveyard = 從其墳墓場
LogYouSubject = 你
LogYouObject = 你
LogYouIndirect = 你
LogLostEmptyDrawYou = { $you_subject } 試圖從空牌庫抽牌
LogLostPoisonYou = { $you_subject } 有十個或更多中毒指示物
LogLostCommanderDamageYou = { $you_subject } 受到同一個指揮官造成的 21 點或更多戰鬥傷害
LogLostConcededYou = { $you_subject } 認輸
LogLostEffectYou = 一個效應使 { $you_object } 輸掉遊戲
LogMoved = { $object } 移動：{ $from } { $to }
LogFromLibraryYou = 從你的牌庫
LogFromLibrary = 從 { $player } 的牌庫
LogFromHandYou = 從你手上
LogFromHand = 從 { $player } 手上
LogFromGraveyardYou = 從你的墳墓場
LogFromGraveyard = 從 { $player } 的墳墓場
LogFromBattlefield = 從戰場
LogFromExile = 從放逐區
LogFromCommand = 從統帥區
LogIntoLibraryYou = 至你的牌庫
LogIntoLibrary = 至 { $player } 的牌庫
LogIntoHandYou = 至你手上
LogIntoHand = 至 { $player } 手上
LogIntoGraveyardYou = 至你的墳墓場
LogIntoGraveyard = 至 { $player } 的墳墓場
LogIntoBattlefield = 至戰場
LogIntoExile = 至放逐區
LogIntoCommand = 至統帥區
LogCreatedYou = { $you_subject } 派出了 { $token }
LogCreated = { $player } 派出了 { $token }
LogCombatDamageYou = { $source } 對 { $you_indirect } 造成 { $amount } 點戰鬥傷害
LogDamageYou = { $source } 對 { $you_indirect } 造成 { $amount } 點傷害
LogCombatDamage = { $source } 對 { $recipient } 造成 { $amount } 點戰鬥傷害
LogDamage = { $source } 對 { $recipient } 造成 { $amount } 點傷害
LogDamageUnsourcedYou = { $you_subject } 受到 { $amount } 點傷害
LogDamageUnsourced = { $recipient } 受到 { $amount } 點傷害
LogLifePointsYou =
    { $count ->
       *[other] { $you_subject } 生命變為 { $life }（原為 { $before }）
    }
LogLifePoints =
    { $count ->
       *[other] { $player } 生命變為 { $life }（原為 { $before }）
    }
LogPlayerCountersYou = { $you_subject } 的 { $counter } 變為 { $count } 個（原為 { $before }）
LogPlayerCounters = { $player } 的 { $counter } 變為 { $count } 個（原為 { $before }）
LogCountersGot = { $object } 獲得 { $count } 個 { $counter }
LogCounters = { $object } 的 { $counter } 變為 { $count } 個（原為 { $before }）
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
       *[other] 忠誠指示物
    }
LogCountersBore =
    { $count ->
       *[other] 鑽孔指示物
    }
LogCountersShield =
    { $count ->
       *[other] 護盾指示物
    }
LogCountersDefense =
    { $count ->
       *[other] 防衛指示物
    }
LogCountersLore =
    { $count ->
       *[other] 傳承指示物
    }
LogCountersTime =
    { $count ->
       *[other] 時間指示物
    }
LogCountersAge =
    { $count ->
       *[other] 時代指示物
    }
LogCountersCharge =
    { $count ->
       *[other] 充電指示物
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
       *[other] 輻射指示物
    }
LogCountersFlying =
    { $count ->
       *[other] 飛行指示物
    }
LogCountersShadow =
    { $count ->
       *[other] 虛影指示物
    }
LogCountersIndestructible =
    { $count ->
       *[other] 不滅指示物
    }
LogCountersFirstStrike =
    { $count ->
       *[other] 先攻指示物
    }
LogCountersDoubleStrike =
    { $count ->
       *[other] 連擊指示物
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
       *[other] 威懾指示物
    }
LogCountersReach =
    { $count ->
       *[other] 延勢指示物
    }
LogCountersTrample =
    { $count ->
       *[other] 踐踏指示物
    }
LogCountersVigilance =
    { $count ->
       *[other] 警戒指示物
    }
LogCountersHone =
    { $count ->
       *[other] 磨礪指示物
    }
LogCountersLifelink =
    { $count ->
       *[other] 繫命指示物
    }
LogCountersDeathtouch =
    { $count ->
       *[other] 死觸指示物
    }
LogCountersLevel =
    { $count ->
       *[other] 等級指示物
    }
