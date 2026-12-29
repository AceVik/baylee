ControlledBy = { $player }がコントロール
ControlHandOf = { $player }の手札 · あなたがコントロール中
ControlChipHint = 押すと{ $player }の席からプレイ：手札、マナ、質問
ControlChipHintBack = 押すと自分の手札に戻る
ControlTurnOf = { $player }のターン – { $controller }がコントロール
RowFollowControl = 選択を代行するプレイヤーを追う
HelpFollowControl = 他のプレイヤーをコントロール中（精神隷属器）、そのプレイヤーの選択時にはその手札、マナ、質問を表示し、自分の選択時には自分のものに戻ります。チップで選んだ席は次の選択まで維持されます。オフでは卓は指定した位置に留まります。
RowOneTapLands = 土地を1回のタップでプレイ
HelpOneTapLands = タッチ画面では、手札の土地は1回目のタップで選択され、2回目でプレイされます。オンにすると1回目でプレイします。
ActCyclePerspective = 次にコントロールする席からプレイ
DamageTurnFaceUp = ダメージの前に表向きにする
GrantedPaymentHint = マナを出すかパスしてください。
PrepareManaPayment = 最大{ $amount }点のダメージを軽減するためにマナを出せます。パスして量を選択。
PrepareVariableMana = マナを出せます。パスして支払う量を選択（{ $min }～{ $max }）。
SourceHand = 手札
SourceLibrary = ライブラリー
SourceCurrent = 現在
SourceHistorical = 以前の状態
SourceVersion = 状態{ $version }
SourceReferences = スタックに{ $count }個
SourceFaceDown = 裏向きの発生源
CardFaceDown = 裏向き
SourceUnknown = 不明な発生源
DamageCombat = 戦闘ダメージ
DamageNoncombat = 戦闘でないダメージ
DamagePart = { $source } → { $recipient }：{ $amount }（{ $kind }）
DamageShield = 次のダメージを軽減、盾の残り：{ $remaining }
DamageReplaceAmount = 指定された各発生源から各対象へのダメージを{ $amount }にする。これは軽減ではありません
DamageMultiplyAmount = 指定された各ダメージを{ $factor }倍にする。これは軽減ではありません
DamageAddAmount = 指定された各発生源から各対象へのダメージに{ $extra }を加える。これは軽減ではありません
DamageReflect = この効果の発生源も{ $player }に指定されたダメージを与える
DamageShieldCounter = 盾カウンターを1個取り除き、このダメージを軽減する
DamageEventShield = このダメージを軽減。残り：{ $remaining }。余剰分は失われる
DamagePreventAll = 指定されたダメージをすべて軽減
DamagePreventCombat = 指定された戦闘ダメージをすべて軽減
DamageProtection = プロテクションが指定されたダメージを軽減
DamageRedirect = ダメージの移し替え先：{ $recipient }
DamageRedirectNext = ダメージを{ $recipient }に移し替え。残り：{ $remaining }
DamageCounter = { $counter }カウンターを1個取り除き、1点のダメージを軽減する。残りのカウンター：{ $remaining }
DamageSourceShield = { $source }に盾を使う。{ $amount }点のダメージは軽減されない
DamageShieldLife = ；{ $player }は軽減されたダメージに等しい点数のライフを得る
PreventionShare = { $part } – 最大{ $max }点のうち{ $count }点を軽減
RedirectionShare = { $part } – 最大{ $max }点のうち{ $count }点を移し替え
DamageRule = ルール効果
DamageUnpreventable = ；ダメージは軽減できない
AllocateDamageCounters =
    カウンターの除去{ $count ->
       *[other] { $count }回
    }を配分 – 残り{ $remaining }。発生源を選び、配分を入力してください。
DamageCounterShare =
    { $part } – カウンターを{ $count ->
       *[other] { $count }個取り除く
    }（最大{ $max }個）
AllocatePrevention = 軽減{ $count }点を配分 – 残り{ $remaining }。発生源を選び、配分を入力してください。
AllocateRedirection = ダメージ{ $count }点を移し替え – 残り{ $remaining }。発生源を選び、配分を入力してください。
OptionalPayment = 任意の支払い
JustWaiting = 待機中
MulliganFree = この手札をキープする？（次のマリガンは無料）
MulliganTaken = この手札をキープする？（{ $count }回マリガン済み）
MulliganKeepBottom =
    { $count ->
       *[other] この手札をキープする？マリガン：{ $taken }回 · キープ：{ $count }枚を下に置く
    }
MulliganNextFree = · 次のマリガンは無料
MulliganNextCosts = · 次のマリガンではさらに1枚
PutOnBottom =
    { $count ->
       *[other] { $count }枚を一番下に置く
    }
DeclareAttackers = 攻撃クリーチャーを指定
DeclareBlockers = ブロック・クリーチャーを指定
DiscardCards =
    { $count ->
       *[other] カードを{ $count }枚捨てる
    }
LegendRule = レジェンド・ルール：1つ残す
InspectLibrary = ライブラリーのカードを確認し、何も選ばず確定してください。
BeholdInstructions = 条件に合うあなたのパーマネントを選ぶか、手札から条件に合うカードを公開してください。
BeholdOptionalInstructions = 条件に合うあなたのパーマネントを選ぶか、手札から条件に合うカードを公開してください。辞退するには何も選ばず確定します。
BeholdOrPayInstructions = 条件に合うあなたのパーマネントを選ぶか、手札から条件に合うカードを公開してください。代わりに追加の{ $mana }を支払うには何も選ばず確定します。
InspectHand = 手札を見て、終わったら確定
RiverLeftRow = 左：{ $cards }
RiverRightRow = 右：{ $cards }
TapToHelpPay = パーマネントをタップして支払いを補助 – 1つにつき1を支払う
DelveToHelpPay = 墓地からカードを追放して支払いを補助 – 1枚につき1を支払う
CrewWithPower = 搭乗{ $power }：あなたの他のアンタップ状態のクリーチャーを、パワーの合計が{ $power }以上になるよう好きな数タップする
SaddleWithPower = 鞍乗{ $power }：あなたの他のアンタップ状態のクリーチャーを、パワーの合計が{ $power }以上になるよう好きな数タップする
TapWithPower = あなたのアンタップ状態のクリーチャーを、パワーの合計が{ $power }以上になるよう好きな数タップする
PowerTally = 選んだパワーの合計：{ $have } / { $need }
CollectEvidenceWithManaValue = 証拠収集{ $mv }：墓地からマナ総量の合計が{ $mv }以上になるよう好きな枚数のカードを追放する
ExileForSymbols = 墓地から、{ $color }マナ・シンボルの合計が{ $need }個以上になるようカードを追放する（選択：{ $have } / { $need }）
SymbolsTally = { $color }マナ・シンボル：{ $have } / { $need }
SymbolsMissing = シンボルがあと{ $missing }個必要
ManaValueTally = 選んだマナ総量の合計：{ $have } / { $need }
TotalMissing = あと{ $missing }必要
RetargetContext = 対象{ $position } / { $total }：{ $target }。{ $question }
TargetForPlayer = { $question }（{ $player }のもののみ）
RetargetOriginal = 前の対象{ $position } / { $total }：{ $target }
PreviousTarget = 前の対象
KeepCurrentTarget = 現在の対象を維持
ChangeTarget = 対象を変更
RetargetKeepOrChange = 対象{ $position } / { $total }：維持するか、新しい対象を選ぶ
RetargetMustChange = 対象{ $position } / { $total }：新しい対象を選ぶ
KeepRemainingTargets = 残りすべてを維持（{ $count }）
KeepTargetsForAllCopies = すべてのコピーで維持
NameChooserHint = 名前を入力し、クリックするかEnterを押してください。
NameChosenHint = 「{ $name }」を選択中。Enterまたはクリックで指定します。
DamageShare = 対象{ $position } / { $total }へのダメージ、残り{ $remaining }点（{ $min }～{ $max }）
DividedShieldShare = 対象{ $position } / { $total }への軽減するダメージ、残り{ $remaining }点（{ $min }～{ $max }）
ReplicateHowOften = 複製{ $cost }：何回支払う？（{ $min }～{ $max }）
MultikickerHowOften = 多重キッカー{ $cost }：何回支払う？（{ $min }～{ $max }）
SquadHowOften = 分隊{ $price }：何回支払う？（{ $min }～{ $max }）
BuybackAsk = バイバック：{ $price }？解決時に呪文が手札に戻ります。
KickerOptionAsk = キッカー・コスト{ $price }を支払う？
BargainAsk = 協約：アーティファクト、エンチャント、トークンを生け贄に捧げる？
OffspringAsk = 新生：{ $price }？戦場に出たときに1/1のトークン・コピーを生成します。
CasualtyAsk = 犠牲{ $power }：パワー{ $power }以上のクリーチャーを生け贄に捧げ、この呪文をコピーする？
ConspireAsk = 共謀：条件に合うアンタップ状態のクリーチャー2体をタップし、この呪文をコピーする？
TributeAsk = 貢納{ $count }：戦場に出る際に{ $counter }を{ $count }個置く？
GiftAskCard = カードの贈呈：対戦相手にカードを贈る約束をする？
GiftAskFood = 食物の贈呈：対戦相手に食物トークンを贈る約束をする？
GiftAskTappedFish = タップ状態の魚の贈呈：対戦相手にタップ状態の青の1/1の魚トークンを贈る約束をする？
GiftAskTreasure = 宝物の贈呈：対戦相手に宝物トークンを贈る約束をする？
GiftAskOctopus = タコの贈呈：対戦相手に青の8/8のタコ・トークンを贈る約束をする？
GiftAskExtraTurn = 追加ターンの贈呈：対戦相手に追加ターンを贈る約束をする？
AssignDamageAsThoughUnblocked = ブロックされなかったかのように戦闘ダメージを割り振る？防御側が戦闘を離れていた場合、ダメージは割り振られません。
EndureAsk =
    { $count ->
       *[other] 耐久{ $count }：白の{ $count }/{ $count }のスピリット・トークンを生成する代わりに、+1/+1カウンターを{ $count }個置く？
    }
