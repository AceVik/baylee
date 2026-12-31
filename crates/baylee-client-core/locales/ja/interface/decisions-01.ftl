NounArmiesToAmass =
    { $count ->
       *[other] 動員する軍団
    }
EnterTappedForCounters = タップ状態で戦場に出て、{ $counter }を{ $count }個得る？
RevealToEnterUntapped = 手札からこれらのカードを1枚公開して、この土地をアンタップ状態で戦場に出す？
RevealNothing = 公開しない
ChooseEntryOrder = どのパーマネントの戦場に出る際の置換効果を先に適用する？
ChooseEntryReplacement = 次にどの戦場に出る際の置換効果を適用する？
ChooseDredge = カードを引く代わりに発掘する？墓地から1枚選ぶか、何も選ばず確定してカードを引く。
ChooseDrawReplacement = このドローに次に適用する置換効果は？
ChooseLifeGainReplacement = このライフ獲得に適用する置換効果は？
CastYourVote = 投票：1つ選んでください。
VotesSoFar = 現在の投票：{ $ballots }
BallotFor = { $voter }は{ $choice }に投票
ChoicesSoFar = 現在の選択：{ $choices }
ChoiceToSacrifice = { $player }が{ $object }を生け贄に捧げる
ChoiceToDiscard = { $player }が{ $object }を捨てる
ChoiceToDestroy = { $player }が{ $object }を破壊する
ChoiceToReturn = { $player }が{ $object }を戻す
SacrificeToEnter =
    { $count ->
       *[other] このカードを戦場に出すために、条件に合うパーマネントを{ $count }個生け贄に捧げる？
    }
ChooseSacrificeCount = パーマネントを何個生け贄に捧げる？（{ $min }～{ $max }）
ChooseEnergyPayment =
    エネルギーを支払う（{ $min }～{ $max }）。最大{ $count ->
       *[other] { $count }個のタップ状態のパーマネント
    }にカウンターを置ける
NounTappedForCounters =
    { $count ->
       *[other] カウンターを置くタップ状態のパーマネント
    }
NounForTimeCounter =
    { $count ->
       *[other] 時間カウンターをもう1個置くパーマネントやカード
    }
ChooseCounterKind = カウンターの種類を選ぶ
LogCountersStun =
    { $count ->
       *[other] 麻痺カウンター
    }
LogCountersFinality =
    { $count ->
       *[other] 終局カウンター
    }
ChooseCommander = 選択 / 変更
ChoosePartner = + パートナー
ChooseDeck = デッキを選択
ChooseDeckToBegin = 卓を開き、部屋でデッキを選びます。フレンドは卓の検索から参加できます。
ChooseGateway = Gatewayを選択
ChooseGatewayFirst = サインインまたは登録するGatewayを選んでください。
LibraryReadFailed = ライブラリーの応答を読み取れませんでした。再試行してください。
ChoosePrintShort = アート
LibraryEmpty = 公開済みのデッキはまだありません。自分で作ることはできます。
LibraryLoading = ライブラリーを読み込み中…
LibraryRetry = 再試行
LibraryBack = 戻る
LibraryMain = メインデッキ
LibrarySide = サイドボード
LibraryCommanders = 統率者
LibraryCounts =
    { $count ->
       *[other] { $count }枚 · サイドボード{ $sideboard }枚
    }
ChooseNewPassword = 新しいパスワードを選択
HandingOver = 部屋を引き継ぎ中…
RemovingPlayer = 席を空けています…
CombatShareTitle = 戦闘ダメージを割り振る
CombatShareRecipient = ダメージを受けるクリーチャー
CombatShareConfirm = このダメージを割り振る
CombatShareProgress = 対象{ $current } / { $total }
CombatSharePool = 割り振れるダメージ{ $amount }点
CombatShareRemaining = 割り振り後の残り{ $amount }点
CombatShareMinimum = 最小 · { $amount }
CombatShareLethal = 致死 · { $amount }
CombatShareAll = すべて · { $amount }
CombatShareTrampleTarget = トランプル → { $target }
CombatShareTrampleExact = この対象に{ $amount }点のダメージが届く
CombatShareTramplePending = すべてのブロック・クリーチャーに致死ダメージを割り振った後、余剰分が貫通する
CombatShareTrampleBlocked = この割り振りではトランプルのダメージは貫通しない
CastFirstQuestion = { $spell }を唱える：{ $question } – 支払いは後
ChooseMutatePosition = 合同の方法を選ぶ
ChooseSpellEnding = 呪文の行き先は？
SpellEndingHand = 手札に戻す（バイバック）
SpellEndingRebound = 追放し、次のアップキープに無料で唱える（反復）
SpellEndingAdventure = 追放し、出来事に出る
SpellEndingOmen = オーナーのライブラリーに加えて切り直す（兆候）
SpellEndingExile = 追放する
ChooseDungeon = ダンジョンを選ぶ
ChooseDungeonRoom = 次の部屋を選ぶ
PayOrPass = マナの支払いが必要です。土地を選んで出し入れできます。支払うまでタップされません。
PayGo = 支払う
PayCostHint = 塗りつぶされたシンボルは支払い済み、輪は未払いです。卓上の発生源を選んで出し入れできます。支払うまでタップされません。
PayCancelHint = キャンセル
PaySpareHint = 必要量より{ $spare }多い：余分なマナはプールに残ります
PayResetHint = 提案を復元
PaymentShort = マナ不足：未払いのシンボルに使える発生源がありません。
ChooseTextReplacement = 元の単語と変更先を選ぶ
ChooseRequiredMana = 土地のマナ能力を選ぶ
ChooseManaPayment = マナをいくつ支払う？（{ $min }～{ $max }、最大{ $amount }点のダメージを軽減）
ChooseVariableMana = マナをいくつ支払う？（{ $min }～{ $max }）
ChooseVariableEnergy = エネルギーをいくつ支払う？（{ $min }～{ $max }）
ChooseVariableLife = ライフを何点支払う？（{ $min }～{ $max }）
ChooseDamageSource = ダメージの発生源を選ぶ
LogFromStack = スタックから
LogIntoStack = スタックへ
ChooseDamageEffect = 次にダメージを変更する効果を選ぶ
SacrificeForPlayer = { $player }が選択したパーマネントを生け贄に捧げる。{ $selection }
AttackAim = 攻撃先：{ $defender } · { $count }体を指定
AttackRemaining = 残りすべてで攻撃 → { $defender }
AttackWithdrawAll = 攻撃をすべて取り消す
AttackListHide = リストを隠す ▾
AttackListShow = リストを表示（{ $count }） ▸
AttackSend = 攻撃：{ $card } → { $defender }
AttackWithdraw = 取り消す：{ $card } → { $defender }
AttackDraftHint = 防御側を選び、クリーチャーを選択します。攻撃を取り消すと再指定できます。準備ができたら確定してください。
AttackPage = { $page } / { $total }ページ
BlockDraftHint = 攻撃クリーチャーを選び、ブロックするクリーチャーを選択します。もう一度選ぶとブロックを取り消します。準備ができたら確定してください。
BlockAim = 攻撃：{ $attacker } · { $count }体がブロック
BlockSend = ブロック：{ $blocker } → { $attacker }
BlockWithdraw = 取り消す：{ $blocker } → { $attacker }
NounCards =
    { $count ->
       *[other] カード
    }
NounTargets =
    { $count ->
       *[other] 対象
    }
NounCardsFromLibrary =
    { $count ->
       *[other] あなたのライブラリーからのカード
    }
NounCardsFromLibraryOrGraveyard =
    { $count ->
       *[other] あなたのライブラリーか墓地からのカード
    }
NounCardsFromLibraryTappedAndHand =
    { $count ->
        [1] あなたのライブラリーからのカード（タップ状態で戦場に出る）
       *[other] あなたのライブラリーからのカード（1枚目はタップ状態で戦場に、2枚目は手札に）
    }
NounCardsToTop =
    { $count ->
       *[other] あなたのライブラリーの一番上に置くカード
    }

ChoiceToGiveControl = { $player }が{ $object }のコントロールを渡す
