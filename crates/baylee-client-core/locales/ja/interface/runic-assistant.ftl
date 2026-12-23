RunicRewardDrain = 各対戦相手はそれぞれライフを{ $count }点失う
RunicRewardScry = 占術{ $count }を行う
RunicRewardPlant =
    { $count ->
       *[other] 緑の1/1の植物・クリーチャー・トークンを{ $count }体生成する
    }
RunicRewardDraw = カードを1枚引く
RunicRewardSoldier =
    { $count ->
       *[other] 白の1/1の兵士・クリーチャー・トークンを{ $count }体生成する
    }
RunicRewardMana = 好きな色のマナ1点を加える
RunicRewardGuard = あなたがコントロールするクリーチャーはターン終了時まで+0/+{ $count }の修整を受ける
RunicRewardPower = あなたがコントロールするクリーチャーはターン終了時まで+{ $count }/+0の修整を受ける
RunicRewardLoot = カードを1枚引き、その後カードを1枚捨てる
RunicAttackDrain = あなたがコントロールする1体以上のクリーチャーが攻撃するたび、各対戦相手はそれぞれライフを1点失う。
RunicDiscardLife = あなたがカードを捨てるたび、ライフを1点得る。
FilterChipHideInDeck = デッキに含まれない
FilterChipHideInSide = サイドボードに含まれない
FilterResetAll = フィルターをリセット
FilterSectionSort = 並び替え
FilterSectionQuery = 詳細検索クエリ
PlatePlayerRank = プレイヤー
PlateDeckRank = デッキ
PlateTopAward = 最高バッジ
PlateEstimated = デッキ（推定）
PrivateDeckChanged = このデッキは別の端末で変更されました。保存前に現在のバージョンを読み込んでください。
PrivateDraftRecoveredCopy = このデッキは別の端末で変更されました。未保存の編集は別のコピーとして開かれました。
AiKindHouse = ハウスAI
AiKindModel = 言語モデル
AiKindNet = Baylee AI
AiKindOther = AI
AiBadgeSpoken = AIプレイヤー：{ $label }（{ $kind }）
# An AI account's name in a sentence.
# Arguments: name
AiNamed = { $name }（AI）
AiPlaysFair = あなたと同じく自分の視点でプレイします。
AiModelProvider = 提供者はこのAIがプレイするゲームの操作を受け取ります。
AssistName = アシスタント
AssistSearchHint = 探しているものを説明…
AssistTableHint = 卓の設定を説明…
AssistRefines = 現在のフィルターを絞り込みます。
AssistTierLow = 高速
AssistTierMedium = バランス
AssistTierHigh = 詳細
AssistVia = { $provider }経由 · 今日の残り{ $left } / { $daily }
AssistPrivacy = 入力内容は処理のため外部プロバイダー{ $provider }に送信されます。
AssistCreateFilter = フィルターを作成
AssistFillTable = 卓に入力
AssistCancel = キャンセル
AssistProgress = { $secs }秒 / 最大{ $limit }秒
AssistCount = { $count } / { $limit }
AssistFilterSet = フィルターを設定しました。
AssistTableFilled = 卓に入力しました。印のある項目を確認してください。
AssistUndo = 元に戻す
AssistMarked = アシスタントが設定
AssistTimeout = 時間がかかりすぎました。入力を短くするか「高速」を試してください。
AssistUnreadable = 回答を使用できませんでした。別の言葉で試してください。
AssistUnavailable = アシスタントは現在利用できません。
AssistNeedsCentral = アシスタントにはBaylee Centralアカウントが必要です。サインインしてください。
AssistNotOffered = Baylee Centralは現在アシスタントを提供していません。
AssistRunning = リクエストを実行中です。しばらくお待ちください。
AssistExhausted = 今日の利用上限に達しました。明日また利用できます。
AssistBusy = 現在混雑しています。しばらくしてから再試行してください。
AssistFailed = うまくいきませんでした。再試行してください。
AssistDeckOffer = AIにカードと印刷版の識別を依頼します。適用前にリストを確認してください。
AssistReadDeck = アシスタントで読み取る
AssistDeckTooLong = アシスタントは最大60,000文字を読み取れます。入力を短くしてください。
AssistDeckRead = アシスタントが読み取りました。行：{ $count } · カード：{ $copies }。誤読することがあるため、適用前にリストを確認してください。
AssistDeckTook = アシスタントでインポートしました。行：{ $count } · カード：{ $copies }
AssistNoDeck = アシスタントはこのテキストにデッキリストを見つけられませんでした。
