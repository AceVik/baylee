ControlledBy = 由 { $player } 操控
ControlHandOf = { $player } 的手牌 · 由你操控
ControlChipHint = 按下以從 { $player } 的席位遊玩：其手牌、魔法力與問題
ControlChipHintBack = 按下以返回自己的手牌
ControlTurnOf = { $player } 的回合 – 由 { $controller } 操控
RowFollowControl = 跟隨你替其決定的玩家
HelpFollowControl = 當你操控另一位玩家時（Mindslaver），該玩家的決定出現時牌桌會顯示其手牌、魔法力與問題，你自己的決定出現時則恢復顯示你的資訊。點選標籤選擇的席位會維持到下一個決定。關閉時，牌桌會停在你選定的位置。
RowOneTapLands = 輕觸一次即使用地牌
HelpOneTapLands = 在觸控螢幕上，輕觸手牌中的地只會選取它，再觸一次才使用。開啟後，第一次輕觸即使用。
ActCyclePerspective = 從你操控的下一個席位遊玩
DamageTurnFaceUp = 傷害前翻回正面
GrantedPaymentHint = 產生魔法力或讓過。
PrepareManaPayment = 你可以產生魔法力以防止至多 { $amount } 點傷害。讓過後選擇數量。
PrepareVariableMana = 你可以產生魔法力。讓過後選擇支付數量（{ $min }–{ $max }）。
SourceHand = 手牌
SourceLibrary = 牌庫
SourceCurrent = 目前
SourceHistorical = 先前的存在
SourceVersion = 第 { $version } 次存在
SourceReferences = 堆疊上有 { $count } 個
SourceFaceDown = 面朝下的來源
CardFaceDown = 面朝下
SourceUnknown = 未知來源
DamageCombat = 戰鬥傷害
DamageNoncombat = 非戰鬥傷害
DamagePart = { $source } → { $recipient }：{ $amount }（{ $kind }）
DamageShield = 防止接下來的傷害；剩餘護盾：{ $remaining }
DamageReplaceAmount = 將每個指定來源對各接收者的傷害設為 { $amount }；這不是防止傷害
DamageMultiplyAmount = 將每個指定傷害數量乘以 { $factor }；這不是防止傷害
DamageAddAmount = 每個指定來源對各接收者的傷害增加 { $extra }；這不是防止傷害
DamageReflect = 此效應的來源也對 { $player } 造成指定傷害
DamageShieldCounter = 移去一個護盾指示物並防止此次事件的傷害
DamageEventShield = 防止此次事件的傷害；剩餘：{ $remaining }；多餘部分失效
DamagePreventAll = 防止所有指定傷害
DamagePreventCombat = 防止所有指定戰鬥傷害
DamageProtection = 保護異能防止指定傷害
DamageRedirect = 將傷害轉移給 { $recipient }
DamageRedirectNext = 將傷害轉移給 { $recipient }；剩餘：{ $remaining }
DamageCounter = 移去一個 { $counter } 指示物並嘗試防止 1 點傷害；剩餘指示物：{ $remaining }
DamageSourceShield = 對 { $source } 使用護盾；留下 { $amount } 點傷害未防止
DamageShieldLife = ；{ $player } 獲得等同於所防止傷害的生命
PreventionShare = { $part } – 防止 { $count }，最多 { $max }
RedirectionShare = { $part } – 轉移 { $count }，最多 { $max }
DamageRule = 規則效應
DamageUnpreventable = ；傷害不能被防止
AllocateDamageCounters =
    分配 { $count } { $count ->
       *[other] 次指示物移除
    } – 剩餘 { $remaining } 次。選擇來源並輸入其分配量。
DamageCounterShare =
    { $part } – 執行 { $count } { $count ->
       *[other] 次指示物移除
    }（最多 { $max } 次）
AllocatePrevention = 分配 { $count } 點防止量 – 剩餘 { $remaining } 點。選擇來源並輸入其分配量。
AllocateRedirection = 轉移 { $count } 點傷害 – 剩餘 { $remaining } 點。選擇來源並輸入其分配量。
OptionalPayment = 可選支付
JustWaiting = 等待中
MulliganFree = 保留這手牌？（下次調度免費）
MulliganTaken = 保留這手牌？（已調度 { $count } 次）
MulliganKeepBottom =
    { $count ->
        [0] 保留這手牌？調度：{ $taken } 次 · 保留：不將牌置於牌庫底
       *[other] 保留這手牌？調度：{ $taken } 次 · 保留：將 { $count } 張牌置於牌庫底
    }
MulliganNextFree = · 下次調度免費
MulliganNextCosts = · 下次調度多置底一張牌
PutOnBottom =
    { $count ->
       *[other] 將 { $count } 張牌置於牌庫底
    }
DeclareAttackers = 宣告攻擊者
DeclareBlockers = 宣告阻擋者
DiscardCards =
    { $count ->
       *[other] 棄掉 { $count } 張牌
    }
LegendRule = 傳奇規則：保留一個
InspectLibrary = 查看牌庫中的牌，然後不選任何牌直接確認。
BeholdInstructions = 選擇一個你操控且符合條件的永久物，或從手上展示一張符合條件的牌。
BeholdOptionalInstructions = 選擇一個你操控且符合條件的永久物，或從手上展示一張符合條件的牌。不選擇直接確認即可拒絕。
BeholdOrPayInstructions = 選擇一個你操控且符合條件的永久物，或從手上展示一張符合條件的牌。不選擇直接確認則改為額外支付 { $mana }。
InspectHand = 查看手牌，完成後確認
RiverLeftRow = 左：{ $cards }
RiverRightRow = 右：{ $cards }
TapToHelpPay = 橫置永久物協助支付 – 每個支付一點
DelveToHelpPay = 從你的墳墓場放逐牌協助支付 – 每張支付一點
CrewWithPower = 搭載 { $power }：橫置任意數量你操控的其他未橫置生物，其總力量須為 { $power } 或更大
SaddleWithPower = 鞍乘 { $power }：橫置任意數量你操控的其他未橫置生物，其總力量須為 { $power } 或更大
TapWithPower = 橫置任意數量你操控的未橫置生物，其總力量須為 { $power } 或更大
PowerTally = 已選總力量：{ $have } / { $need }
CollectEvidenceWithManaValue = 收集證據 { $mv }：從你的墳墓場放逐任意數量的牌，其總魔法力值須為 { $mv } 或更大
ExileForSymbols = 從你的墳墓場放逐總共至少有 { $need } 個{ $color }魔法力符號的牌（已選：{ $have } / { $need }）
SymbolsTally = { $color }魔法力符號：{ $have } / { $need }
SymbolsMissing = 還差 { $missing } 個符號
ManaValueTally = 已選總魔法力值：{ $have } / { $need }
TotalMissing = 還差 { $missing }
RetargetContext = 目標 { $position } / { $total }：{ $target }。{ $question }
TargetForPlayer = { $question }（僅限{ $player }的）
RetargetOriginal = 上一個目標 { $position } / { $total }：{ $target }
PreviousTarget = 上一個目標
KeepCurrentTarget = 保留目前目標
ChangeTarget = 更改目標
RetargetKeepOrChange = 目標 { $position } / { $total }：保留或選擇新目標
RetargetMustChange = 目標 { $position } / { $total }：選擇新目標
KeepRemainingTargets = 保留所有剩餘目標（{ $count }）
KeepTargetsForAllCopies = 所有複製品皆保留
NameChooserHint = 輸入名稱，然後點選或按 Enter。
NameChosenHint = 已選擇「{ $name }」：按 Enter 或點選以指定。
DamageShare = 目標 { $position } / { $total } 的傷害，剩餘 { $remaining } 點待分配（{ $min }–{ $max }）
DividedShieldShare = 為目標 { $position } / { $total } 防止的傷害，剩餘 { $remaining } 點待分配（{ $min }–{ $max }）
ReplicateHowOften = 複製 { $cost }：支付幾次？（{ $min }–{ $max }）
MultikickerHowOften = 多重增幅 { $cost }：支付幾次？（{ $min }–{ $max }）
SquadHowOften = 小隊 { $price }：支付幾次？（{ $min }–{ $max }）
BuybackAsk = 回購：{ $price }？此咒語結算時回到你手上。
KickerOptionAsk = 支付增幅費用 { $price }？
BargainAsk = 協議：犧牲一個神器、結界或衍生物？
OffspringAsk = 後嗣：{ $price }？它進戰場時派出一個 1/1 衍生物複製品。
CasualtyAsk = 傷亡 { $power }：犧牲一個力量等於或大於 { $power } 的生物以複製此咒語？
ConspireAsk = 共謀：橫置兩個符合條件的未橫置生物以複製此咒語？
TributeAsk = 進貢 { $count }：它進戰場時在其上放置 { $count } 個 { $counter }？
GiftAskCard = 贈禮一張牌：承諾給對手一張牌？
GiftAskFood = 贈禮食物：承諾給對手一個食物衍生物？
GiftAskTappedFish = 贈禮橫置的魚：承諾給對手一個橫置的 1/1 藍色魚衍生物？
GiftAskTreasure = 贈禮珍寶：承諾給對手一個珍寶衍生物？
GiftAskOctopus = 贈禮章魚：承諾給對手一個 8/8 藍色章魚衍生物？
GiftAskExtraTurn = 贈禮額外回合：承諾給對手一個額外回合？
AssignDamageAsThoughUnblocked = 如同未受阻擋般分配戰鬥傷害？若防禦者已離開戰鬥，則不會分配傷害。
EndureAsk =
    { $count ->
       *[other] 忍耐 { $count }：在其上放置 { $count } 個 +1/+1 指示物，而非派出一個 { $count }/{ $count } 白色精怪衍生物？
    }
