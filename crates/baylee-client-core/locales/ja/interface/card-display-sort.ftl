CardFillRoundLarge = 大きな画像、第{ $round } / { $rounds }回
CardFillMissing =
    { $count ->
       *[other] サーバーにない画像{ $count }枚
    }
CardFillDownloaded = { $size }ダウンロード済み
CardFillHours = { $hours }時間{ $minutes }分
CardFillMinutes = { $minutes }分
CardFillSeconds = { $seconds }秒
CardFillElapsed = 経過：{ $time }
CardFillLeft = 残り約{ $time }
CardFillCache = キャッシュ：{ $used } / { $budget }
CardFillIndicator = カード画像：{ $status } · { $detail }
CheckFormat = フォーマット
CheckNoFormat = フォーマットなし
CheckList = 禁止リスト
CheckNoList = フォーマット固有のリスト
CheckFree = フォーマットが未選択のため、チェックされません。
CheckLegal = { $name }で使用可能
CheckIllegal =
    { $count ->
       *[other] { $name }では使用不可：問題{ $count }件
    }
CheckUnknown = { $name }で使用可能か判定できません
CheckCountAtLeast =
    { $have } { $have ->
       *[other] 枚
    }、最低{ $need }枚
CheckCountExactly =
    { $have } / { $need } { $need ->
       *[other] 枚
    }
CheckCount =
    { $have } { $have ->
       *[other] 枚
    }
CheckWaitsForPool = カードプールを待機中です。
CheckNoStatuses = 禁止、制限、フォーマット内のカードを確認できませんでした。Gatewayのカードテーブルが必要です。
CheckGatewayNoTable = 禁止、制限、フォーマット内のカードを確認できませんでした。このGatewayにはまだカードテーブルがありません。用意するのは運営者の役目です。ランク戦には参加できます。デッキは対戦のGatewayが確認します。
CheckNoShape = このフォーマットのデッキ枚数、同名カードの枚数、統率者はここでは確認されません。
CheckCardsUnknown =
    { $count ->
       *[other] { $count }枚を確認できませんでした。このフォーマットについてテーブルに情報がありません。
    }
CheckUnscripted =
    { $count ->
       *[other] { $count }枚にスクリプトがありません。使用できますが、ゲーム中は機能しません。
    }
ProblemUnknownCard = { $card }はこのビルドに存在しないカードです。
ProblemTooFew = デッキは{ $have }枚です。最低{ $need }枚必要です。
ProblemWrongSize = デッキは{ $have }枚です。ちょうど{ $need }枚必要です。
ProblemTooManyCopies = { $card }：{ $have }枚。最大{ $limit }枚までです。
ProblemSideboardTooBig = サイドボードは{ $have }枚。最大{ $limit }枚までです。
ProblemNoSideboard = サイドボードは{ $have }枚。このフォーマットにサイドボードはありません。
ProblemNoLeader = デッキに統率者がいません。
ProblemLeaders = 統率者が{ $have }枚います。デッキには1枚、または共に統率できる2枚を指定します。
ProblemNotALeader = { $card }は統率者にできません。
ProblemCannotLeadTogether = { $card }と{ $other }は同じデッキを統率できません。
ProblemOutsideIdentity = { $card }は統率者の固有色に含まれません。
ProblemLeadersNotTaken = このフォーマットに統率者はいません。
ProblemBanned = { $card }は{ $format }で禁止されています。
ProblemRestricted = { $card }は{ $format }で制限されています。{ $have }枚ではなく1枚までです。
ProblemNotLegal = { $card }は{ $format }で使用できません。
ProblemListBanned = { $card }は{ $list }で禁止されています。
ProblemListRestricted = { $card }は{ $list }で制限されています。{ $have }枚ではなく1枚までです。
ProblemListBannedAsCommander = { $card }は{ $list }ではデッキを統率できません。
BadgeBanned = 禁止
BadgeRestricted = 制限
BadgeNotLegal = 使用不可
BadgeTooMany = 枚数超過
BadgeOffColour = 固有色外
BadgeNoLeader = 統率不可
CheckOpen = フォーマットとリスト
CheckTitle = このデッキに適用されるルール
CheckMore =
    { $count ->
       *[other] ほか{ $count }件
    }
RefusedNote = リスト{ $list }によりこのデッキは使用できません。
RefusedTitle = このデッキは{ $list }に準拠していません
ListNone = なし
ListNew = 新しいリスト
ListCopy = コピー
ListEdit = 編集
ListRead = 表示
ListDelete = リストを削除
ListSave = リストを保存
ListNameLabel = 名前
ListSearchLabel = カードを探す
ListOfficial = 公式
ListEmpty = このリストにカードはありません。
ListStatusBanned = 禁止
ListStatusRestricted = 制限：1枚
ListStatusBannedAsCommander = 統率者として禁止
ListTitle = 禁止リスト
ListTitleOfficial = 公式リスト
ListCopyName = { $name }のコピー
ListNewName = マイリスト
ListNeedsGateway = 禁止リストはGatewayに保存されます。サインインしてください。
FilterKeyList = 禁止リストに追加
FilterNoLists = 禁止リストはGatewayから取得しますが、ここにはありません。この条件がある間、リストは空になります。
GatewayConnecting = Gatewayに接続中…
GatewaySearchPlaceholder = 名前、アドレス、バージョンでGatewayを検索…
GatewayGroupCompatible = オンライン · 互換性あり
GatewayGroupIncompatible = オンライン · バージョンに互換性なし
GatewayGroupOffline = オフライン
GatewayFilterAll = すべて
GatewayFilterCompatible = 互換性あり
GatewayFilterIncompatible = 互換性なし
GatewayFilterOffline = オフライン
GatewaySortLastUsed = 並び順：最終使用
GatewaySortName = 並び順：名前
GatewaySortAddress = 並び順：アドレス
GatewaySortVersion = 並び順：バージョン
GatewayRefresh = Gatewayを更新
GatewayOfficialBadge = 公式
GatewayLastUsedBadge = 最終使用
GatewayCompatibleShort = 互換性あり
GatewayIncompatibleShort = 互換性なし
GatewayEmptyGroup = このグループにGatewayはありません。
GatewayNoMatches = 検索またはフィルターに一致するGatewayはありません。
GatewayClearSearch = すべてのGatewayを表示
SortDirAscHint = 並び順：昇順（Asc）
SortDirDescHint = 並び順：降順（Desc）
SortDirUnsetHint = 並び順：既定（未設定）
