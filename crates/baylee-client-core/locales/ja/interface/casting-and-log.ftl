CastJumpStart = 再活
CastRetrace = 回顧
ChooseFirstCostBranchAsk = 最初のコストを支払う？（「いいえ」なら2番目のコストを支払う）
CastEscape = 脱出
CastLibraryTopLife = ライブラリーの一番上：マナ・コストの代わりにライフを{ $life }点支払う
CastPermission = この詠唱許可を使う
CastPermissionUnlimited = 制限のない詠唱許可を使う
LogClassLevel = { $object }がクラス・レベル{ $level }に到達
PayLifeOrTapped = ライフを{ $amount }点支払う？支払わなければタップ状態で戦場に出る
PayAdditionalCost = 追加コストを支払う？
PayLife = ライフを{ $amount }点支払う？
PayLifeFor = { $permanent }のためにライフを{ $amount }点支払う？
PayLifeForTheirs = { $player }の{ $permanent }のためにライフを{ $amount }点支払う？
PayTax = { "{" }{ $mana }{ "}" }を支払う？
PayMana = { $cost }を支払う？
PayManaAndLife = { $cost }とライフ{ $life }点を支払う？
PayPact = 契約：{ $cost }を支払う。今マナを出す？辞退するか、マナが足りないまま終了するとゲームに敗北します。
CastForMiracle = 奇跡コストで唱える？
CastForMadness = マッドネス・コストで唱える？それとも墓地に置く？
CastWithoutPaying = マナ・コストを支払わずに唱える？
CastPaying = マナ・コストを支払って今唱える？先にマナを出します。
CastDiscovered = このカードを発見しました。マナ・コストを支払わずに唱える？（「いいえ」なら手札に加える）
Attack = 攻撃
Block = ブロック
TargetingFor = { $source }の対象
TargetingSecond = 2つ目の対象指定
TargetingForAnother = 発生源は{ $player }がコントロールしていますが、対象はあなたが選びます。
TargetingExactly =
    選択：{ $selected }/{ $min } • 対象候補{ $count ->
       *[other] { $count }個
    }
TargetingChoices =
    { $min }～{ $max }個を選択 • 適正な選択肢{ $count ->
       *[other] { $count }個
    } • { $selected }個選択済み
TargetingBatch = { $count }個すべてに確定
TargetingBatchHint = 同じ誘発型能力が{ $count }個待機中。1回だけ確定するか、この選択を{ $count }個すべてに適用できます。
TargetingSelected = 選択：{ $targets }
TargetingAllSeats = すべてのプレイヤー
TargetingShowFrom = 対象を表示：
TargetingTargets = 対象
TargetAttacking = 攻撃中
TargetBlocking = ブロック中
TargetTapped = タップ状態
TargetingPage = { $total }件中{ $first }～{ $last }件。卓上でも選択できます。
CastKicked = キッカーあり
CastOptionalCost = 追加コストあり
CastOptionalFlash = 瞬速あり
CastDisguise = 変装 – 2/2、護法{ "{" }2{ "}" }
CastMorph = 変異 – 裏向きの2/2
TurnFaceUp = 表向きにする
CastPrototype = 試作
StackRun = スタックを解決
StackRunTo = 選択した項目まで解決
StackStopHint = 指定した能力の前で停止します。再度クリックで解除。
StackSelectHint = 項目を選ぶとその前で停止します。
StackAbilityPolicy = このカードの能力
StackAlwaysPass = 常にパス
StackAsk = 常に確認
StackAlwaysYes = 常にはい
StackAlwaysNo = 常にいいえ
StackResetRules = 能力の自動化をリセット
StackNoPolicy = この項目に再利用可能なカード能力はありません。
StackPolicyHint = 対象と支払いは引き続き選択が必要です。
StackRuleName = { $card } · 能力{ $number }
StackTitle = スタック
StackSpell = 呪文
StackAbilityBare = 能力
StackAbility = 能力 · { $source }
StackMore = ほか{ $count }件
CastModeWithdrawn = エンジンはその唱え方を提示していません
ManaPool = マナ・プール
PayEnergy =
    { $count ->
       *[other] エネルギー・カウンターを{ $count }個支払う？
    }
NounProliferatePermanents =
    { $count ->
       *[other] 各種類のカウンターを追加で1個ずつ置くパーマネント
    }
LogACard = カード
LogAFaceDownCard = 裏向きのカード
LogAPlaneswalker = プレインズウォーカー
LogABattle = バトル
StackDividedDamage = { $amount }点のダメージ
LogAnd = { $list }と{ $last }
LogYouInList = あなた
LogRepeated = { $line }（×{ $count }）
LogTurnYou = ターン{ $turn } · あなたのターン
LogTurn = ターン{ $turn } · { $player }
LogMulliganYou = { $you_subject }はマリガンした
LogMulligan = { $player }はマリガンした
LogKeptCardsYou =
    { $count ->
       *[other] { $you_subject }は{ $count }枚をキープした
    }
LogKeptCards =
    { $count ->
       *[other] { $player }は{ $count }枚をキープした
    }
LogTimedPassedYou = { $you_subject }は時間切れでパスした
LogTimedPassed = { $player }は時間切れでパスした
LogTimedKeptYou = { $you_subject }は時間切れで手札をキープした
LogTimedKept = { $player }は時間切れで手札をキープした
LogTimedNoAttackersYou = { $you_subject }は時間切れで攻撃しなかった
LogTimedNoAttackers = { $player }は時間切れで攻撃しなかった
LogTimedNoBlockersYou = { $you_subject }は時間切れでブロックしなかった
LogTimedNoBlockers = { $player }は時間切れでブロックしなかった
LogTimedDeclinedYou = { $you_subject }は時間切れで辞退した
LogTimedDeclined = { $player }は時間切れで辞退した
LogTimedChosenYou = { $you_subject }は時間切れとなり、ハウスAIが{ $you_object }の代わりに選択した
LogTimedChosen = { $player }は時間切れとなり、ハウスAIが代わりに選択した
LogStandInYou = { $you_subject }は離席し、ハウスAIが席を引き継いだ
LogStandIn = { $player }は離席し、ハウスAIが席を引き継いだ
LogConnectionLostYou = { $you_subject }の接続が切れた – ハウスAIが引き継ぐ前に{ $wait }待機した
LogConnectionLost = { $player }の接続が切れた – 再接続を{ $wait }待機中
LogConnectionLostPausedYou = { $you_subject }の接続が切れた – 接続が戻るまでゲームは一時停止した
LogConnectionLostPaused = { $player }の接続が切れた – 再接続までゲームは一時停止中
LogReturnedYou = { $you_subject }が戻った
