DeckAppearance = デッキの外観
DeckAppearanceOffline = スリーブとプレイマットを選ぶにはCentralにサインインしてください。
DeckAppearancePrivate = 外観を選ぶにはCentralライブラリーにデッキを保存してください。
DeckAppearanceSleeve = カードスリーブ
DeckAppearanceMat = プレイマット
DeckAppearanceDefault = 標準デザイン
DeckAppearanceNoItems = この枠のデザインはまだ持っていません。
DeckAppearanceApply = このデッキに適用
DeckAppearanceSaved = このデッキに保存済み
DeckAppearanceCurrent = このデッキに装備中
DeckAppearanceUnavailable = 選択したデザインは利用できません。
DeckAppearanceRetry = 再試行
DeckAppearanceChanged = 別の端末で選択が変更されました。続行するにはデッキを再読み込みしてください。
DeckAppearanceFailed = Centralはこの選択を読み込みまたは保存できませんでした。
DeckAppearancePrevious = 前のページ
DeckAppearanceNext = 次のページ
DeckAppearanceNoDecks = 非公開デッキライブラリーは空です。
DeckAppearanceChooseDeck = デッキを選択
SpiresCircles = このカードの色を2色選ぶ
SpiresNeedsCircles = Cryptic Spiresには丸で囲む2色が必要です。印刷版の選択画面で選んでください。
SpiresOutsideIdentity = Cryptic Spiresで選んだ色が統率者の固有色を超えています。
DeckStatistics = 統計
DeckMigrateOpen = 保存済みデッキをインポート
DeckMigrateDevice = この端末から
DeckMigrateGateway = 選択したGatewayから
DeckMigrateHelp = Centralにコピーしました。元のデッキも利用できます。
DeckMigrateProgress = 確認：{ $scanned } · インポート：{ $imported }
DeckMigrateFailed = インポートを一時停止しました。接続元と接続を確認して再試行してください。保存済みデッキはコレクションに残ります。
DeckMigrateDone = インポート完了
DeckHistory = 履歴
DeckSaved = デッキを保存しました
DeckDeleted = デッキを削除しました
DeckIsSaved = 保存済み
PrintingAt = { $position } / { $total }
DeckNameLabel = デッキ名
DeckMakeup =
    土地{ $lands }{ $lands ->
       *[other] 枚
    } · クリーチャー{ $creatures }{ $creatures ->
       *[other] 枚
    } · その他の呪文{ $spells }{ $spells ->
       *[other] 枚
    }
DeckEmptyHint = 空です – 左のカードを押して追加
DeckNeedsName = デッキ名が必要です。
DeckNameTooLong = 名前が長すぎます（最大64文字）。
DeckIsEmpty = デッキは空です。
DeckTooSmall =
    { $count ->
       *[other] { $count }枚 – 構築デッキには最低{ $min }枚必要です。
    }
SideboardTooBig = サイドボードは通常最大{ $count }枚です。
DecksSortSaved = 最終保存
DecksSortName = 名前
DecksSortFormat = フォーマット
DecksSortColours = 色
DeckMeta = { $count } · SB { $sideboard }
DecksNextGame = 次のゲーム
DecksUnplayable =
    { $count ->
       *[other] { $count }枚がまだ使用できません
    }
DecksBlockedOne = { $card }はここでブロックされています
DecksBlockedMany = { $count }枚はここでブロックされています
BuildBlocked = ここではブロック
DecksSearchHint = デッキを検索…
DecksSortBy = 並び順：{ $order }
DecksNoMatch = 「{ $query }」に一致するデッキはありません
DecksDuplicate = 複製
DecksHistory = 履歴…
DecksFavourite = お気に入り
DecksUnfavourite = お気に入りを解除
DecksEmptyTitle = 棚は空です – ハウスデッキから始めるか、作成またはリストをインポートしてください。
DecksNewTileHint = またはリストをインポート – Ctrl/Cmd+Vかファイルをドロップ
DecksNewTileTouch = またはリストをインポート ›
BuildUntitled = 新しいデッキ
BuildSave = 保存
BuildNothingToSave = 保存するものがありません
BuildUnsavedOne = 未保存 · 変更1件
BuildUnsavedMany = 未保存 · 変更{ $count }件
BuildSaving = 保存中…
BuildSavedNow = 保存済み · たった今
BuildSavedAgo = 保存済み · { $count }分前
BuildSaved = 保存済み
BuildNotSaved = 未保存
BuildSaveFailed = 保存できませんでした
BuildRename = 名前を変更
BuildEmptyDeck = デッキを空にする…
BuildSettings = デッキビルダー設定
BuildDiscardQuestion = 変更を破棄する？
BuildDiscardBody = このデッキには未保存の変更があります。下書きは保存または破棄するまでこの端末に残ります。
BuildKeepEditing = 編集を続ける
BuildDiscard = 破棄
BuildDraftRestored = 未保存の下書きを復元しました
BuildSyntax = 構文
BuildSyntaxTitle = 検索で使える構文
BuildSyntaxType = タイプ行に含む
BuildSyntaxText = ルール・テキストに含む
BuildSyntaxColour = 少なくともこれらの色を含む
BuildSyntaxIdentity = 固有色が範囲内
BuildSyntaxMana = マナ総量
BuildSyntaxPower = パワー（tou、loyも可）
BuildSyntaxCost = マナ・コストにこれらのシンボルを含む
BuildSyntaxCommander = デッキを統率できる
BuildSyntaxPartial = 既知の未実装部分がある
BuildSyntaxNot = 除外
BuildSyntaxExact = この名前と完全一致
BuildSyntaxOr = いずれか
BuildSyntaxRarity = 印刷版のレアリティ
BuildSyntaxSet = このセットに収録
BuildSyntaxFormat = このフォーマットで使用可能
BuildSyntaxBanned = このフォーマットで禁止（restricted:も可）
BuildFilters = フィルター
