EchoesCradleTier = 好きなタイプのマナを{ $mana }点支払い、緑の1/1の植物を1体生成してもよい。
EchoesCradleTwoTier = 好きなタイプのマナを{ $mana }点支払い、緑の1/1の植物を2体生成してもよい。
EchoesBannerTier = あなたがコントロールするクリーチャー・トークンは+{ $power }/+{ $toughness }の修整を受ける。
EchoesBannerTrample = それらはトランプルも持つ。
EchoesHarvestEvent = あなたがコントロールするクリーチャー・トークンが死亡するたび、ここにチャージを1つ蓄えます。他の死亡や追放は数えません。
EchoesRootsEvent = あなたのコントロール下でクリーチャー・トークンが戦場に出るたび、ここにチャージを1つ蓄えます。トークンでないクリーチャーは数えません。
EchoesStoredManaTier =
    { $count ->
       *[other] タップしてチャージを{ $count }個使う：{ $color }マナを{ $mana }点加える。
    }
EchoesStoredManaFreeTier =
    { $count ->
       *[other] チャージを{ $count }個使う：{ $color }マナを{ $mana }点加える。タップ不要。
    }
EchoesColorlessMana = 無色
EchoesGreenMana = 緑
EchoesSatchel = 学者の鞄
EchoesCompass = 道案内の羅針盤
EchoesGrove = 生ける森
EchoesHealing = 回復ポーション
EchoesMana = マナポーション
EchoesMythic = 神話ポーション
EchoesUnknownCard = このクライアントではカードを利用できません
EchoesCardEffect = コレクションに1枚追加します。デッキを編集して入れてください。
EchoesHealingEffect = 1回使用：起動型能力でライフを5点得る。
EchoesManaEffect = 1回使用：マナ能力で好きな色のマナ1点を加える。
EchoesMythicEffect = 合成素材：レア遺物1つと組み合わせて神話レアにします。卓では使用できません。
EchoesLifeEffect = 装備中、開始ライフ+{ $life }。
EchoesCardsEffect = 装備中、初手+{ $cards }枚 · 手札の上限+{ $maximum }。
EchoesMulliganEffect = 装備中、無料マリガン+{ $number }回。
EchoesGroveEffect =
    { $count ->
       *[other] 各アップキープの開始時に緑の1/1の植物を{ $count }体生成する、除去可能なアーティファクトと共に開始。
    }
EchoesDeckCount = デッキ · { $number } / 40～60枚
EchoesDeckRules = 基本土地は無料です。所有するカードは各4枚まで使えます。下書きの変更は保存までローカルに残ります。
EchoesSaveDeck = デッキを保存
EchoesResetDeck = 変更を破棄
EchoesAdd = 追加
EchoesRemove = 削除
EchoesConfirmBuy = { $goods }を{ $price }ゴールドで購入する？移動先：{ $destination }。商品はサーバーが購入を確認した後にのみ消費されます。
EchoesConfirmSell = { $goods }を{ $price }ゴールドで売却する？所有するこのアイテムは消費されます。
EchoesConfirmMove = { $goods }を{ $destination }に移動する？移動先にあるアイテムは元のスロットに移ります。
EchoesConfirmFuse = 素材を消費：{ $ingredients }。強化された遺物は{ $destination }に移ります。消費した素材は戻せません。
EchoesConfirmDeck = この{ $number }枚のデッキを次の対戦用に保存する？
EchoesConfirmPin = { $action }：{ $goods }？
EchoesFreezeConfirm = 棚を凍結する？売れ残ったアイテムは次の来店まで残り、空きスロットは補充されます。
EchoesThawConfirm = 棚の凍結を解除する？次の更新または来店時にすべての商品が再抽選されます。
EchoesRewardReady = 戦利品を選択
EchoesConfirmReward = この{ $count }枚を受け取る？所有済みのカードは代わりに表示されたゴールドを獲得します。
EchoesRewardCount = { $required }枚中{ $selected }枚を選択
EchoesRewardLead = 戦いで得た対戦相手の構成の一部です。この遠征で使うカードを選び、ショップでデッキに追加します。所有済みのカードは代わりに表示されたゴールドを獲得します。
EchoesRewardDuplicate = 所有済み · +{ $gold }ゴールド
EchoesRewardInspect = カードを読む
EchoesRewardSelected = 選択済み
EchoesRewardSelect = 選択
EchoesRewardEmpty = この対戦相手に対象となる基本でないカードはありませんでした。対戦のゴールドは獲得できます。
EchoesRewardClaim = 戦利品を受け取って続行
EchoesFreezeShelf = 棚を凍結
EchoesShelfFrozen = 棚は凍結中
EchoesConfirmRefresh = { $price }ゴールドを使って固定されていない商品をすべて入れ替える？固定した商品は残ります。
EchoesConfirmMythic = 通常商品{ $number }を24ゴールドの神話ポーションに置き換える？この商品に固定があれば解除されます。ポーションはまだ購入されません。
EchoesSellCardBtn = 売却 +{ $gold }G
EchoesSellCardTip = 未使用カードを{ $gold }ゴールドで売却
EchoesSellSaveFirstTip = 削除したカードを売却するには先にデッキの変更を保存してください
EchoesCardSold = { $card }を売却：+{ $gold }ゴールド
EchoesRunSortNewestTip = 新しい順
EchoesRunSortNameTip = 名前順（A–Z）
EchoesRunSortValueTip = ゴールド価値順
EchoesRunSortFamilyTip = アイテム系統順
EchoesRunSortRarityTip = レアリティ順
EchoesRunGroupsTip = アイテムをまとめる
EchoesFreezeShelfTip = 棚を凍結 – 売れ残りを次の来店まで保持
EchoesThawShelfTip = 棚は凍結中 – クリックして解除
EchoesDeckButtonTip = デッキを編集（{ $count }枚）
EchoesRetireTip = 終了 – この遠征を放棄
EchoesNotEnoughGold = ゴールド不足
EchoesSpareCardsToggle = 余りのカード（{ $count }枚）
EchoesSpareCardsTitle = 余りのカードを売却
EchoesSpareCardsLead = 使用中のデッキとサイドボード以外にある所有済みの基本でないカードはゴールドで売却できます。
EchoesSpareCardsNoneTip = デッキ以外に未使用の基本でないカードはありません
EchoesConfirmSellCard = { $card }を{ $price }ゴールドで売却する？遠征コレクションから未使用の1枚が削除されます。
EchoesRewardClaimProgress = 戦利品を受け取る（{ $selected } / { $required }）
EchoesRewardNeedMore =
    { $count ->
       *[other] 続行するにはあと{ $count }枚選んでください
    }
EchoesRewardMaxSelected = 選択数が上限です – 選択済みのカードをクリックして解除してください
EchoesRewardEarnedGold = +{ $gold }ゴールド
EchoesRewardGoldBreakdownTip = ゴールドの内訳を表示
EchoesRewardSourceDuel = 対戦完了
EchoesRewardSourceRelics = 装備中の遺物
EchoesRewardSourceDuplicates = 重複分の換金（受取時）
EchoesRewardDuplicateShort = 所有済み · +{ $gold }G
EchoesRewardViewDeck = デッキを見る（{ $count }枚）
EchoesRewardCurveLabel = マナカーブ
AdventCalendar = 冬の酒場 · アドベントカレンダー
AdventTavern = 冬の酒場
AdventName = アドベントカレンダー
AdventGallery = マイコレクション
AdventDoors = カレンダー
AdventUnavailable = Centralはリクエストを完了できませんでした。
AdventRetry = 再試行
AdventLoading = Centralから読み込み中…
AdventImageLoading = 非公開アートを読み込み中…
AdventImageFailed = アートを読み込めませんでした。
AdventApplyDeck = デッキに適用
AdventEmpty = 集めたアドベント報酬はここに表示されます。
AdventDoor = 扉{ $door }
AdventLocked = まだ開いていません
AdventAvailable = パズルに挑戦できます
AdventSolved = 解決済み
