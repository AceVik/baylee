BuybackPriceLife = ライフを{ $amount }点支払う
BuybackPriceSacrifice =
    { $count ->
       *[other] パーマネントを{ $count }個生け贄に捧げる
    }
BuybackPriceDiscard =
    { $count ->
       *[other] カードを{ $count }枚捨てる
    }
BuybackPriceDiscardRandom =
    { $count ->
       *[other] カードを無作為に{ $count }枚捨てる
    }
SuspendCard = 待機
PileRow = 山{ $pile }：{ $cards }
EmptyPile = カードなし
DifferentManaValues = マナ総量が異なる対象を選ぶ
RiotAsk = 暴動：+1/+1カウンターを置いた状態で戦場に出す？（「いいえ」なら速攻を得る）
RiotAskNamed = 暴動（{ $permanent }）：+1/+1カウンターを置いた状態で戦場に出す？（「いいえ」なら速攻を得る）
UnleashAsk = 解鎖：+1/+1カウンターを置いた状態で戦場に出す？（+1/+1カウンターがあるとブロックできない）
UnleashAskNamed = 解鎖（{ $permanent }）：+1/+1カウンターを置いた状態で戦場に出す？（+1/+1カウンターがあるとブロックできない）
HudSuspected = 容疑
HudMonstrous = 怪物的
HudRenowned = 高名
HudSaddled = 鞍乗
HudSolved = 解決済み
HudHarnessed = 制御済み
HudGoaded = 使嗾
HudGoadedRule = 使嗾：可能なら各戦闘で攻撃し、可能なら使嗾したプレイヤー以外のプレイヤーを攻撃する
HudReturning = 自動的に戻る
AlreadyMonstrous = すでに怪物的：何も起こらない
AlreadyHarnessed = すでに制御済み：何も起こらない
HudDoesNotUntap = アンタップしない
OpeningHandBattlefieldAsk = 初手：このカードを戦場に出した状態でゲームを開始する？
OpeningHandRevealAsk = 初手：このカードを初手から公開する？
HintClickHand = 手札のカードを選んでください
HintClickBoard = 卓上で選んでください
HintTypeToFilter = 入力してリストを絞り込む
NoAbilities = 能力なし
LevelShort = LV { $level }
LevelLong = レベル{ $level }
ClassLevel = クラス・レベル{ $level }
AdditionalVoteAsk = 追加で投票する？
SearchLibraryAsk = ライブラリーを探してから切り直す？「いいえ」なら墓地のみを探す。
FilterPlaceholder = 入力して検索…
PutInOrder = 順番を決める
OrderGraveyard = 墓地のカードを並べる：最初のカードが一番上
OrderOnTop = ライブラリーの上に戻す：最初のカードが一番上
OrderOnBottom = ライブラリーの下に置く：最後のカードが一番下
OrderOnTopOf = { $player }のライブラリーの上に戻す：最初のカードが一番上
OrderOnBottomOf = { $player }のライブラリーの下に置く：最後のカードが一番下
TriggerOrderPrompt = 誘発型能力を並べる：最初のものから解決
ScryPrompt = 占術：カードを上に残すか下に置く
LookAtTopOf = { $player }のライブラリー：カードを上に残すか下に置く
SurveilPrompt = カードを上に残すか墓地に置く
DiscardToLibraryPrompt = 捨てる：墓地に置くか、代わりにライブラリーの一番上に置く
TheGameIsOver = ゲーム終了
UseManaAnyType = North Starを使い、この呪文のマナ・コストを好きなタイプのマナで支払う？追加コストは通常どおり支払う。
RemoveCountersInsteadOfUntapping = アンタップする代わりに{ $counters }を{ $count }個取り除く？「いいえ」なら別の置換効果を選ぶ。
MiracleStackAbility = 奇跡。公開したカードを奇跡コストで唱えてもよい。
SuspendCountdownStackAbility = 待機。そのカードから時間カウンターを1個取り除く。
SuspendCastStackAbility = 待機。追放領域にあるそのカードを、マナ・コストを支払わずに唱えてもよい。
ReboundStackAbility = 反復。追放領域にあるそのカードを、マナ・コストを支払わずに唱えてもよい。
RevealForMiracle = 奇跡のために引いたカードを公開する？唱えるかどうかは後で選ぶ。
RevealNamedForMiracle = 奇跡のために{ $card }を公開する？唱えるかどうかは後で選ぶ。
DrawOfferedBy = { $player }から引き分けの提案。受け入れる？
CommanderToCommandZone = 統率者を統率領域に置く？
ReturningCommanderToCommandZone = 統率者を統率領域に置く？追放されたままなら、自動的に戦場に戻る。
CommanderInsteadOfHand = 統率者が手札に戻る。代わりに統率領域に置く？
CommanderInsteadOfLibrary = 統率者がライブラリーに戻る。代わりに統率領域に置く？
UseRegenerationShield = 再生の盾を使う？「いいえ」ならパーマネント自身の再生を使い、盾を残す。
UseShieldCounter = 再生の代わりに盾カウンターを使う？
UseDamageClearingReplacement = 破壊の代わりに記録されたダメージをすべて取り除く？「いいえ」なら適用可能な別の置換効果を使う。
ReplaceDestructionBy = 破壊を{ $card }の効果で置き換える？「いいえ」なら適用可能な別の置換効果を使う。
UnspentManaBy = 未使用のマナを失う代わりに{ $card }の効果で変える？「いいえ」ならもう一方の効果を使う。
AttackInstead = 何を攻撃する？この中から1つ選ぶか、選ばずにプレイヤーを攻撃する。
ApplyAdditionalCountersNext =
    次に各種類のカウンターを追加で{ $count ->
       *[other] { $count }個
    }置く？「いいえ」なら別の置換効果を先に適用する。
ApplyAdditionalCountersOfKindNext = 次に{ $kind }を追加で{ $count }個置く？「いいえ」なら別の置換効果を先に適用する。
ContinueRemovingCounters =
    さらに最大{ $count ->
       *[other] { $count }個のカウンター
    }を取り除く？「いいえ」で終了。
UseTheOptionalAbility = この能力は任意です。使う？
TokenOffer = { $declined }の代わりに{ $accepted }を生成する？
TokenOfferCopy = パーマネントを選ぶと、{ $declined }の代わりに{ $accepted }を生成する。選ばなくてもよい。
TokenOfferAgain = { $question }（「いいえ」なら、他の置換の後でもう一度聞かれる）
TokenOfferKind = { $token }・トークン{ $count }個
TokenOfferCard = { $card }のコピー{ $count }個
TokenOfferChosen = そのコピー{ $count }個
TokenOfferOthers = 他のトークン{ $count }個
TopOfLibraryOrBottom = あなたのカードをライブラリーに置く。一番上に置く？（「いいえ」なら一番下）
SecondFromTopOrBottom = あなたのカードをライブラリーに置く。上から2枚目に置く？（「いいえ」なら一番下）
ClashPutOnBottom = 公開したカードをライブラリーの一番下に置く？（「いいえ」なら一番上に残す）
TakeOneOfType = { $card_type }カードを最大1枚手札に加える
SkipTurnToUntap = このターンを飛ばしてこのパーマネントをアンタップする？
GuessNamedCardInHand = 推測：{ $player }は選んだ名前のカードを手札に持っている？
RevealHandForGuessInHand = { $player }は、あなたが指定された名前のカードを手札に持っていると推測した。手札を公開する？（推測が外れた場合、カードを1枚引く）
RevealHandForGuessNotInHand = { $player }は、あなたが指定された名前のカードを手札に持っていないと推測した。手札を公開する？（推測が外れた場合、カードを1枚引く）
YesOrNo = はい、またはいいえ？
OfferADraw = 引き分けを提案
Concede = 投了
Watch = 観戦
StopWatching = 観戦をやめる
SpectatorCount = 観戦者{ $count }人
TableWatchOn = 観戦を許可
TableWatchOff = 観戦を許可しない
StoppedWatching = 観戦を終了しました
YouAreWatching = 観戦中
ConcedeConfirm = 投了する？もう一度押して確定
ConcedeYourself = 自分が投了
ConcedeYourselfConfirm = 自分が投了する？もう一度押して確定
LeaveTable = 卓を離れる
LeftTheTable = 卓を離れました
LeaveTableConfirm = 離れる？もう一度押して確定
LeaveTableCost = あなたに代わってハウスAIが続けます。
LeaveTableCostOffline = このゲームは終了します。
LeaveTableCostTower = 対戦は一時停止します。いつでも戻れます。
LeftTowerTable = Towerの対戦は一時停止中です。いつでも卓に戻れます。
RevealedBy = { $player }が公開
RevealedWaiting = あと{ $count }枚
RevealedHint = カードを指して拡大
RevealNext = 次へ
RevealDone = 完了
HoldingPriority = 次から確認しない
HoldRelease = 次も確認する
ArmedPlay = このカードをプレイ
ArmedActivate = 能力を起動
ArmedSuspend = { $cost }を支払って待機
TraySuspended = 待機 { $count }
ArmedSuspendNow = このカードを待機
ArmedForetell = { $cost }を支払って予顕
ArmedForetellNow = このカードを予顕
ArmedCancel = まだ
AimNext = 次の対象を選ぶ
DeclareNone = なし
KeepHand = キープ
TakeMulligan = マリガン

LuckOfferAsk = 初手：{ $card }を幸運カウンターが1個置かれた状態で戦場に出してゲームを開始する？そうした場合、手札からカードを1枚追放する。
LuckOfferYes = 戦場に出し、1枚追放する
LuckOfferNo = 手札に残す

ExertAttacker = この攻撃クリーチャーを督励しますか？ あなたの次のアンタップ・ステップにアンタップしません。

ExertNamedAttacker = { $card }を督励しますか？ あなたの次のアンタップ・ステップにアンタップしません。

SearchAndShuffleAsk = ライブラリーを探してから切り直しますか？

OrderBothEnds = 各カードをあなたのライブラリーの一番上か一番下に置きます。それぞれの束を上から順に並べてください。
