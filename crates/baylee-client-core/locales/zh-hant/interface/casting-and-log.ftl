CastJumpStart = 躍動
CastRetrace = 回溯
ChooseFirstCostBranchAsk = 支付第一個費用選項？（選「否」則改為支付第二個選項。）
CastEscape = 脫逃
CastLibraryTopLife = 牌庫頂：支付 { $life } 點生命而不支付其魔法力費用
CastPermission = 使用此施放許可
CastPermissionUnlimited = 使用無限制的施放許可
LogClassLevel = { $object } 達到職業等級 { $level }
PayLifeOrTapped = 支付 { $amount } 點生命？否則它將橫置進戰場
PayAdditionalCost = 支付額外費用？
PayLife = 支付 { $amount } 點生命？
PayLifeFor = 為 { $permanent } 支付 { $amount } 點生命？
PayLifeForTheirs = 為 { $player } 的 { $permanent } 支付 { $amount } 點生命？
PayTax = 支付 { "{" }{ $mana }{ "}" }？
PayMana = 支付 { $cost }？
PayManaAndLife = 支付 { $cost } 和 { $life } 點生命？
PayPact = 契約：支付 { $cost }。現在產生魔法力？若拒絕或結束時魔法力不足，你會輸掉遊戲。
CastForMiracle = 以其奇蹟費用施放？
CastForMadness = 以其瘋魔費用施放，或將它置入你的墳墓場？
CastWithoutPaying = 不支付其魔法力費用施放？
CastPaying = 現在支付其魔法力費用施放？你會先產生魔法力。
CastDiscovered = 你發現了此牌。不支付其魔法力費用施放？（選否則將它置入你手上。）
Attack = 攻擊
Block = 阻擋
TargetingFor = { $source } 的目標
TargetingSecond = 第二個目標條款
TargetingForAnother = 來源由{ $player }操控，但目標由你選擇。
TargetingExactly =
    已選：{ $selected }/{ $min } • { $count } { $count ->
       *[other] 個可用目標
    }
TargetingChoices =
    選擇 { $min }–{ $max } 個 • { $count } { $count ->
       *[other] 個合法選項
    } • 已選 { $selected } 個
TargetingBatch = 為全部 { $count } 個確認
TargetingBatchHint = 有 { $count } 個相同的觸發式異能等待處理。確認一次，或將此選擇套用至全部 { $count } 個。
TargetingSelected = 已選：{ $targets }
TargetingAllSeats = 所有玩家
TargetingShowFrom = 顯示目標：
TargetingTargets = 目標
TargetAttacking = 攻擊中
TargetBlocking = 阻擋中
TargetTapped = 已橫置
TargetingPage = 選項 { $first }–{ $last }，共 { $total } 個。你也可以在牌桌上選擇。
CastKicked = 帶增幅
CastOptionalCost = 帶額外費用
CastOptionalFlash = 具閃現
CastDisguise = 偽裝 – 2/2，護法 { "{" }2{ "}" }
CastMorph = 變身 – 面朝下的 2/2
TurnFaceUp = 翻回正面
CastPrototype = 雛形
StackRun = 結算堆疊
StackRunTo = 結算至選定項目
StackStopHint = 在標記的異能前停止。再次點選以清除。
StackSelectHint = 選擇要在其前停止的項目。
StackAbilityPolicy = 針對此牌的異能
StackAlwaysPass = 一律讓過
StackAsk = 一律詢問
StackAlwaysYes = 一律選是
StackAlwaysNo = 一律選否
StackResetRules = 重設異能自動處理
StackNoPolicy = 此項目沒有可重複使用的卡牌異能。
StackPolicyHint = 目標和支付仍需由你決定。
StackRuleName = { $card } · 異能 { $number }
StackTitle = 堆疊
StackSpell = 咒語
StackAbilityBare = 異能
StackAbility = 異能 · { $source }
StackMore = 另有 { $count } 個
CastModeWithdrawn = 引擎已不再提供該施放方式
ManaPool = 魔法力池
PayEnergy =
    { $count ->
       *[other] 支付 { $count } 個能量指示物？
    }
NounProliferatePermanents =
    { $count ->
       *[other] 個永久物，各增加每種已有指示物一個
    }
LogACard = 一張牌
LogAFaceDownCard = 一張面朝下的牌
LogAPlaneswalker = 一個鵬洛客
LogABattle = 一個戰役
StackDividedDamage = { $amount } 點傷害
LogAnd = { $list } 和 { $last }
LogYouInList = 你
LogRepeated = { $line }（×{ $count }）
LogTurnYou = 回合 { $turn } · 你的回合
LogTurn = 回合 { $turn } · { $player }
LogMulliganYou = { $you_subject } 調度了
LogMulligan = { $player } 調度了
LogKeptCardsYou =
    { $count ->
       *[other] { $you_subject } 保留了 { $count } 張牌
    }
LogKeptCards =
    { $count ->
       *[other] { $player } 保留了 { $count } 張牌
    }
LogTimedPassedYou = { $you_subject } 時間用盡並讓過
LogTimedPassed = { $player } 時間用盡並讓過
LogTimedKeptYou = { $you_subject } 時間用盡並保留手牌
LogTimedKept = { $player } 時間用盡並保留手牌
LogTimedNoAttackersYou = { $you_subject } 時間用盡並未攻擊
LogTimedNoAttackers = { $player } 時間用盡並未攻擊
LogTimedNoBlockersYou = { $you_subject } 時間用盡並未阻擋
LogTimedNoBlockers = { $player } 時間用盡並未阻擋
LogTimedDeclinedYou = { $you_subject } 時間用盡並拒絕
LogTimedDeclined = { $player } 時間用盡並拒絕
LogTimedChosenYou = { $you_subject } 時間用盡，電腦替 { $you_object } 選擇
LogTimedChosen = { $player } 時間用盡，電腦替其選擇
LogStandInYou = { $you_subject } 離開，電腦接手了你的席位
LogStandIn = { $player } 離開，電腦接手了其席位
LogConnectionLostYou = { $you_subject } 連線中斷 – 牌桌等候 { $wait } 後電腦才會接手
LogConnectionLost = { $player } 連線中斷 – 等候 { $wait } 讓其重新連線
LogConnectionLostPausedYou = { $you_subject } 連線中斷 – 遊戲暫停直到連線恢復
LogConnectionLostPaused = { $player } 連線中斷 – 遊戲暫停直到其重新連線
LogReturnedYou = { $you_subject } 回來了
