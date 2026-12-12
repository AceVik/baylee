KindSorcery = ソーサリー
KindArtifact = アーティファクト
KindKindred = 部族
KindEnchantment = エンチャント
KindPlaneswalker = プレインズウォーカー
KindBattle = バトル
KindLand = 土地
KindOther = その他
GroupCreatures = クリーチャー
GroupPlaneswalkers = プレインズウォーカー
GroupInstants = インスタント
GroupSorceries = ソーサリー
GroupArtifacts = アーティファクト
GroupEnchantments = エンチャント
GroupBattles = バトル
GroupLands = 土地
GroupOther = その他
SortName = A–Z
SortCost = コスト
SortType = タイプ
SortBy = 並び順：{ $order }
PaneCards = カード（{ $count }）
PaneDeck = デッキ（{ $count } / { $sideboard }）
LeaveWithoutSaving = 保存せずに閉じる
BackToDecks = ‹ デッキ
EditingADeck = デッキを編集中
ANewDeck = 新しいデッキ
SaveDeck = デッキを保存
HideFilters = フィルターを隠す
ShowFilters = フィルター
ClearFilters = クリア
PoolTally = { $total }枚中{ $count }枚{ $suffix }
PoolNarrow = { " " }– { $count }枚を表示中。入力を続けて絞り込む
NothingMatches = 一致なし – フィルターを減らしてください
NoPrintings = 印刷版なし
LookingForPrintings = 他の印刷版を検索中…
NoCatalogOnlyThis = 他の印刷版を読み込めませんでした。参照印刷版を表示します。
ReferencePrinting = 参照印刷版
AllSets = すべて
FinishPlain = 通常
FinishFoil = フォイル
FinishEtched = エッチング
AddPrinting = 追加
CountInZone = { $zone }に{ $count }枚
ZoneDeck = デッキ
ZoneSideboard = サイドボード
NoArtForPrinting = この印刷版の画像はありません
NoRulesText = ルール・テキストなし – このGatewayにはカードカタログがありません
NotAsPrinted = { $coverage } – このカードは印刷どおりには動作しません
AddToDeck = + デッキ
AddToSideboard = + サイドボード
MoveToSideboard = → サイドボード
MoveToDeck = → デッキ
RemoveCard = 削除
IsCommander = 統率者 ✓
SetCommander = 統率者に設定
HeldInDeck = デッキに{ $count }枚
HeldInSideboard = サイドボードに{ $count }枚
HeldInBoth = デッキに{ $count }枚、サイドボードに{ $sideboard }枚
CoverageGenerated = 未テスト
CoveragePartial = 一部実装
CoverageStub = 未実装
TabMain = メイン { $count }
TabSide = サイドボード { $count }
EmptyTheDeck = デッキを空にする
DroppedCards = 削除：{ $card }
TooManyLines = 各リストには異なるカードを最大{ $count }種類まで入れられます。
TooManyCards = 各リストにはカードを最大{ $count }枚まで入れられます。
CardGoneFromPool = { $card }はカードプールに存在しなくなりました。
CommanderNoLongerEligible = { $card }は統率者にできなくなりました – 統率者なしで保存されます。
ThinOnLands =
    { $count ->
       *[other] { $total }枚中土地{ $count }枚は、このマナカーブには少なめです。
    }
ShakyCards =
    { $count ->
       *[other] { $count }枚はまだ完全に実装されておらず、印刷どおりには動作しません：{ $names }。
    }
CardUnderneath = 下にあるカード
CardAttached = ついているカード
WaitingForPlayer = { $player }を待機中
WaitingForPlayers = { $count }人のプレイヤーを待機中
WaitingForHeldSeat = ハウスAIを待機中 – { $player }は離席中
DeclinePayment = 支払わない
DeclinePaymentCast = 支払わない – 呪文は元に戻る
DeclinePact = 支払わない – ゲームに敗北する
AiSaidHead = { $player }が思考中
AiSaidThinking = 推論：{ $thought }
AiSaidChose = 選択：{ $choice }
AiSaidCost =
    { $count ->
       *[other] { $count }トークン、{ $seconds }秒
    }
MaskChoose = 裏向きに唱えるクリーチャーを選ぶ（X = { $x }）か、辞退する
MaskReceipt = 実際のマナ支払い：{ $mana }、固定の起動コスト：{ $fixed_cost }
CommandChoose = 可能ならこのプレイヤーがプレイしなければならないカードを選ぶ
ConfirmFaceDown = 裏向きに唱える
DeclineCast = 唱えない
TextReplacementSummary = 単語の変更：{ $from } → { $to }
TextOldWord = 変更前
TextNewWord = 変更後
RequiredManaProgress =
    { $count ->
       *[other] 必須 – { $count }回の起動が完了
    }
DecidingFor = { $player }の代わりに選択
ForPlayer = { $player }の代わり：{ $question }
ControlTakesYourTurn = { $player }があなたのターンをコントロール中
ControlDecidesForYou = { $player }があなたの代わりに選択中
ControlDecidesForOther = { $controller }が{ $player }の代わりに選択中
ControlUnderYours = コントロール中
ControlUnderYoursShown = 公開中
