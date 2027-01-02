NounArmiesToAmass =
    { $count ->
       *[other] 個將集結的軍隊
    }
EnterTappedForCounters = 橫置進戰場並獲得 { $count } 個 { $counter }？
RevealToEnterUntapped = 從你手上展示其中一張牌，使此地以未橫置的狀態進戰場？
RevealNothing = 不展示
ChooseEntryOrder = 先套用哪個永久物進戰場的替代效應？
ChooseEntryReplacement = 接著套用哪個進戰場的替代效應？
ChooseDredge = 以牌的發掘替代抽牌？從你的墳墓場選擇一張牌，或不選擇直接確認以抽牌。
ChooseDrawReplacement = 接著對此次抽牌套用哪個替代效應？
ChooseLifeGainReplacement = 對此次獲得生命套用哪個替代效應？
CastYourVote = 投票：選擇一項。
VotesSoFar = 目前票數：{ $ballots }
BallotFor = { $voter } 投給 { $choice }
ChoicesSoFar = 目前的選擇：{ $choices }
ChoiceToSacrifice = { $player } 犧牲 { $object }
ChoiceToDiscard = { $player } 棄掉 { $object }
ChoiceToDestroy = { $player } 消滅 { $object }
ChoiceToReturn = { $player } 移回 { $object }
SacrificeToEnter =
    { $count ->
       *[other] 犧牲 { $count } 個符合條件的永久物，讓此牌進戰場？
    }
ChooseSacrificeCount = 你要犧牲多少個永久物？（{ $min }–{ $max }）
ChooseEnergyPayment =
    支付能量（{ $min }–{ $max }）；最多 { $count } { $count ->
       *[other] 個橫置的永久物
    }可以獲得指示物
NounTappedForCounters =
    { $count ->
       *[other] 個獲得指示物的橫置永久物
    }
NounForTimeCounter =
    { $count ->
       *[other] 個再獲得一個時間指示物的永久物或牌
    }
ChooseCounterKind = 選擇指示物種類
LogCountersStun =
    { $count ->
       *[other] 個暈眩指示物
    }
LogCountersFinality =
    { $count ->
       *[other] 個終結指示物
    }
ChooseCommander = 選擇 / 更換
ChoosePartner = + 拍檔
ChooseDeck = 選擇 Deck
ChooseDeckToBegin = 開啟牌桌並在房間中選擇 Deck。好友可透過牌桌搜尋加入。
ChooseGateway = 選擇 Gateway
ChooseGatewayFirst = 選擇 Gateway 以登入或註冊。
LibraryReadFailed = 無法讀取牌庫回應。請重試。
ChoosePrintShort = 美術
LibraryEmpty = 尚未發布任何 Deck。你仍可自行構築。
LibraryLoading = 正在載入你的牌庫…
LibraryRetry = 重試
LibraryBack = 返回
LibraryMain = 主牌
LibrarySide = Sideboard
LibraryCommanders = 指揮官
LibraryCounts =
    { $count ->
       *[other] { $count } 張牌 · Sideboard { $sideboard } 張
    }
ChooseNewPassword = 選擇新密碼
HandingOver = 正在移交房間…
RemovingPlayer = 正在空出席位…
CombatShareTitle = 分配戰鬥傷害
CombatShareRecipient = 受到傷害的生物
CombatShareConfirm = 分配此傷害
CombatShareProgress = 接收者 { $current } / { $total }
CombatSharePool = 可分配 { $amount } 點傷害
CombatShareRemaining = 此次分配後剩餘 { $amount } 點傷害
CombatShareMinimum = 最少 · { $amount }
CombatShareLethal = 致命 · { $amount }
CombatShareAll = 全部 · { $amount }
CombatShareTrampleTarget = 踐踏 → { $target }
CombatShareTrampleExact = 此目標受到 { $amount } 點傷害
CombatShareTramplePending = 所有阻擋者都分配到致命傷害後，多餘傷害才會穿透
CombatShareTrampleBlocked = 此分配方式會阻止傷害踐踏穿透
CastFirstQuestion = 施放 { $spell }：{ $question } – 之後支付
ChooseMutatePosition = 選擇合併方式
ChooseSpellEnding = 咒語要去哪裡？
SpellEndingHand = 回到你手上（回購）
SpellEndingRebound = 放逐，下個維持免費施放（彈回）
SpellEndingAdventure = 放逐，歷險
SpellEndingOmen = 洗入其擁有者的牌庫（預兆）
SpellEndingExile = 放逐
ChooseDungeon = 選擇地下城
ChooseDungeonRoom = 選擇下一個房間
PayOrPass = 你需要支付魔法力。點選地以加入或移出；支付前不會橫置任何地。
PayGo = 支付
PayCostHint = 實心符號已支付，圓環仍待支付。點選牌桌上的來源以加入或移出；支付前不會橫置任何來源。
PayCancelHint = 取消
PaySpareHint = 多出 { $spare }：其魔法力留在魔法力池中
PayResetHint = 還原建議
PaymentShort = 魔法力不足：沒有來源可支付未填滿的符號。
ChooseTextReplacement = 選擇原文字及其替代文字
ChooseRequiredMana = 選擇地的魔法力異能
ChooseManaPayment = 你要支付多少魔法力？（{ $min }–{ $max }；防止至多 { $amount } 點傷害）
ChooseVariableMana = 你要支付多少魔法力？（{ $min }–{ $max }）
ChooseVariableEnergy = 你要支付多少能量？（{ $min }–{ $max }）
ChooseVariableLife = 你要支付多少生命？（{ $min }–{ $max }）
ChooseDamageSource = 選擇傷害來源
LogFromStack = 從堆疊
LogIntoStack = 至堆疊
ChooseDamageEffect = 接著選擇哪個效應修改傷害
SacrificeForPlayer = { $player } 犧牲選定的永久物。{ $selection }
AttackAim = 目標：{ $defender } · 已分配 { $count } 個
AttackRemaining = 剩餘全部攻擊 → { $defender }
AttackWithdrawAll = 撤回所有攻擊者
AttackListHide = 隱藏清單 ▾
AttackListShow = 顯示清單（{ $count }）▸
AttackSend = 攻擊：{ $card } → { $defender }
AttackWithdraw = 撤回：{ $card } → { $defender }
AttackDraftHint = 選擇防禦者，再選擇生物。在此撤回攻擊者以重新分配。準備好後確認。
AttackPage = 第 { $page } 頁，共 { $total } 頁
BlockDraftHint = 選擇攻擊者，再選擇阻擋它的生物。再次選擇阻擋者可撤回。準備好後確認。
BlockAim = 攻擊者：{ $attacker } · { $count } 個阻擋中
BlockSend = 阻擋：{ $blocker } → { $attacker }
BlockWithdraw = 撤回：{ $blocker } → { $attacker }
NounCards =
    { $count ->
       *[other] 張牌
    }
NounTargets =
    { $count ->
       *[other] 個目標
    }
NounCardsFromLibrary =
    { $count ->
       *[other] 張你牌庫中的牌
    }
NounCardsFromLibraryOrGraveyard =
    { $count ->
       *[other] 張你牌庫或墳墓場中的牌
    }
NounCardsFromLibraryTappedAndHand =
    { $count ->
        [1] 張你牌庫中的牌（橫置進戰場）
       *[other] 張你牌庫中的牌（第一張橫置進戰場，第二張置入你手上）
    }
NounCardsToTop =
    { $count ->
       *[other] 張置於你牌庫頂的牌
    }

ChoiceToGiveControl = { $player } 交出 { $object } 的操控權
