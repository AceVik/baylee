NounCardsToHand =
    { $count ->
       *[other] 手札に加えるカード
    }
NounCardsToHandOf =
    { $count ->
       *[other] { $player }の手札に加えるカード
    }
NounCardsToBottom =
    { $count ->
       *[other] あなたのライブラリーの一番下に置くカード
    }
NounCardsFromLibraryOf =
    { $count ->
       *[other] { $player }のライブラリーからのカード
    }
NounCardsFromLibraryOrGraveyardOf =
    { $count ->
       *[other] { $player }のライブラリーか墓地からのカード
    }
NounCardsToTopOf =
    { $count ->
       *[other] { $player }のライブラリーの一番上に置くカード
    }
NounCardsToBottomOf =
    { $count ->
       *[other] { $player }のライブラリーの一番下に置くカード
    }
NounCardsToPlay =
    { $count ->
       *[other] このターンにプレイできるカード
    }
NounCardsToBattlefield =
    { $count ->
       *[other] 戦場に出すカード
    }
NounCardsToGraveyard =
    { $count ->
       *[other] オーナーの墓地に置くカード
    }
NounCardsForFirstPile =
    { $count ->
       *[other] 1つ目の山に置くカード（残りは2つ目）
    }
NounCardsFromGraveyard =
    { $count ->
       *[other] あなたの墓地からのカード。選ばなければライブラリーを探す
    }
NounCardsOutside =
    { $count ->
       *[other] ゲームの外部からのカード
    }
NounPermanentsToSacrifice =
    { $count ->
       *[other] 生け贄に捧げるパーマネント
    }
NounLandsToRemoveCounters =
    { $count ->
       *[other] カウンターを取り除く土地
    }
NounLandsToKeep =
    { $count ->
       *[other] 残す土地
    }
NounCreaturesToKeep =
    { $count ->
       *[other] 残すクリーチャー
    }
NounPermanentsToKeep =
    { $count ->
       *[other] 残すパーマネント
    }
NounCardsToKeep =
    { $count ->
       *[other] 手札に残すカード
    }
NounCardsToDiscard =
    { $count ->
       *[other] 捨てるカード
    }
NounPermanentsToTap =
    { $count ->
       *[other] タップするアンタップ状態のパーマネント
    }
NounPermanentsToReturn =
    { $count ->
       *[other] オーナーの手札に戻すパーマネント
    }
NounCardsToExile =
    { $count ->
       *[other] あなたの墓地から追放するカード
    }
NounPermanentsToRemoveCounter =
    { $count ->
       *[other] カウンターを取り除くパーマネント
    }
NounPermanentsToLeaveTapped =
    { $count ->
       *[other] タップ状態のままにするパーマネント
    }
NounNewHostsFor =
    { $count ->
       *[other] { $aura }がエンチャントするオブジェクト
    }
NounTheAura = オーラ
NounPermanentsToCopy =
    { $count ->
       *[other] コピーするパーマネント
    }
NounPermanentsToUntap =
    { $count ->
       *[other] アンタップするパーマネント
    }
NounDiscardsToReveal =
    { $count ->
       *[other] Nephalia Academyで公開する捨てたカード（他は非公開）
    }
NounCardsToReveal =
    { $count ->
       *[other] 公開するカード
    }
NounCardsToAmplify =
    { $count ->
       *[other] 増幅のために公開するカード
    }
NounCreaturesToDevour =
    { $count ->
       *[other] 貪食するクリーチャー
    }
NounCardsToManifest =
    { $count ->
       *[other] 予示するカード
    }
NounCreaturesForRingBearer =
    { $count ->
       *[other] 指輪所持者にするクリーチャー
    }
NounCardsToSplice =
    { $count ->
       *[other] 連繋するカード
    }
NounCreatureForCipher =
    { $count ->
       *[other] 暗号化する先のクリーチャー
    }
NounPermanentToChampion =
    { $count ->
       *[other] 覇権で追放するパーマネント
    }
NounAttackersToBand =
    { $count ->
       *[other] バンドに加える攻撃クリーチャー
    }
NounCreaturesForPile =
    { $count ->
       *[other] この山に入れるクリーチャー
    }
NounCreaturesForPileOf =
    { $count ->
       *[other] { $total }個中{ $pile }番目の山に入れるクリーチャー（各山は無作為に選んだ攻撃クリーチャーをブロック）
    }
NounCreaturesForLeft =
    { $count ->
       *[other] 「左」の山に入れるクリーチャー（残りは右へ）
    }
ChooseRiverLabel = 「左」（先）か「右」を選ぶ。その山と飛行を持つもののみがこれをブロックできる
ChooseRiverLabelFor = { $attacker }：「左」か「右」を選ぶ。その山と飛行を持つもののみがこれをブロックできる
NounAttackersToBlock =
    { $count ->
       *[other] ブロックする攻撃クリーチャー
    }
NounAttackersForBlocker =
    { $count ->
       *[other] { $blocker }でブロックする攻撃クリーチャー
    }
NounAttackersToBandWith =
    { $count ->
       *[other] { $leader }とバンドを組む攻撃クリーチャー
    }
ChooseUpTo = 最大{ $count } { $noun }を選ぶ
ChooseNewTarget = 新しい対象を選ぶ
ChooseNewTargetOrKeep = 新しい対象を選ぶか、何も選ばず現在の対象を維持
TargetBeforeZoneChange = 領域を移動する前
TargetReturnedHint = 戻ったカードを対象にするには、以下で再度選択してください。
ChooseExactlyOrNoTaps =
    { $count ->
       *[other] タップするパーマネントをちょうど{ $count }個選ぶか、何も選ばない
    }
ChooseExactly = { $noun }を{ $count }個選ぶ
ChooseBetween = { $noun }を{ $min }～{ $max }個選ぶ
ChooseCreatureType = クリーチャー・タイプを選ぶ
ChooseBasicLandType = 基本土地タイプを選ぶ
ChooseLandType = 土地タイプを選ぶ
ChooseCardType = カード・タイプを選ぶ
ChooseCardName = カード名を選ぶ
ChooseColour = 色を選ぶ
ChooseColours = 色を選ぶ
ChooseCounters = { $counter }はいくつ？（{ $min }～{ $max }）
ChooseCountersNamed = { $target }に置く{ $counter }はいくつ？（{ $min }～{ $max }）
ChooseReadAheadChapter = 先読：開始する章を選ぶ（{ $min }～{ $max }）
ChooseReadAheadChapterNamed = { $target }の先読：開始する章を選ぶ（{ $min }～{ $max }）
ChooseNumberIn = 数を選ぶ（{ $min }～{ $max }）
ChooseNumberFrom = 数を選ぶ（{ $min }以上）
CounterShare = 対象{ $position } / { $total }への{ $counter }、残り{ $remaining }個（{ $min }～{ $max }）
CounterShareNamed = { $target }への{ $counter }（{ $position } / { $total }）、残り{ $remaining }個（{ $min }～{ $max }）
CombatDamageShare = クリーチャー{ $position } / { $total }への戦闘ダメージ、残り{ $remaining }点（{ $min }～{ $max }）
CombatDamageShareNamed = { $source }から{ $recipient }への戦闘ダメージ（{ $position } / { $total }）、残り{ $remaining }点（{ $min }～{ $max }）
CombatDamageTrample = – ここでは{ $lethal }点が致死ダメージ。すべてのブロック・クリーチャーに致死ダメージを割り振ると、残りが攻撃先に貫通する。
StackBoughtBack = バイバック支払い済み：解決時に手札に戻る
StackKicked =
    { $count ->
       *[other] キッカー{ $count }回
    }
ChoosePlayer = プレイヤーを選ぶ
ChooseHowToCast = 唱え方を選ぶ
ChooseMode = モードを選ぶ
ChooseModes = モードを選んでから唱える
ChooseCardAction = このカードの扱いを選ぶ
CastNormally = 唱える
ChoosePileForHand = 手札に加える山を選ぶ。もう一方は墓地に置く
CastModeNumber = モード{ $number }
CastBackFace = 裏面
CastLandFace = 土地としてプレイ
CastMiracle = 奇跡
CastMadness = マッドネス
CastFlashback = フラッシュバック
CastForetell = 予顕
CastPlot = 計画
CastImpending = 到来
CastAwaken = 覚醒
CastBeamMeUp = ビーム・ミー・アップ
CastMayhem = 大騒ぎ
CastDash = 疾駆
CastBlitz = 電撃
CastWarp = ワープ
CastSneak = 忍び
CastEmerge = 現出
CastFused = 融合
CastMutate = 変容
CastBestow = 授与

ChosenManaValueOfMost = （マナ総量の合計：{ $chosen }／最大{ $most }）
ChosenPowerOfMost = （パワーの合計：{ $chosen }／最大{ $most }）
ChosenToughnessOfMost = （タフネスの合計：{ $chosen }／最大{ $most }）
