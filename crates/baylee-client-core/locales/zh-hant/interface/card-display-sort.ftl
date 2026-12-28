CardFillRoundLarge = 大圖，第 { $round } 輪，共 { $rounds } 輪
CardFillMissing =
    { $count ->
       *[other] Server 沒有 { $count } 張圖片
    }
CardFillDownloaded = 已下載 { $size }
CardFillHours = { $hours } 小時 { $minutes } 分鐘
CardFillMinutes = { $minutes } 分鐘
CardFillSeconds = { $seconds } 秒
CardFillElapsed = 已用 { $time }
CardFillLeft = 約剩 { $time }
CardFillCache = 快取：{ $used } / { $budget }
CardFillIndicator = 卡牌圖片：{ $status } · { $detail }
CheckFormat = 賽制
CheckNoFormat = 無賽制
CheckList = 禁牌表
CheckNoList = 賽制專用
CheckFree = 未選擇賽制，因此不進行檢查。
CheckLegal = 在 { $name } 中合法
CheckIllegal =
    { $count ->
       *[other] 在 { $name } 中不合法：{ $count } 個問題
    }
CheckUnknown = 無法判定是否在 { $name } 中合法
CheckCountAtLeast =
    { $have } { $have ->
       *[other] 張牌
    }，至少需要 { $need } 張
CheckCountExactly =
    { $have } / { $need } { $need ->
       *[other] 張牌
    }
CheckCount =
    { $have } { $have ->
       *[other] 張牌
    }
CheckWaitsForPool = 檢查正在等待牌池。
CheckNoStatuses = 無法檢查禁牌、限牌和賽制包含哪些牌：這需要 Gateway 的卡牌資料表。
CheckGatewayNoTable = 無法檢查禁牌、限牌和賽制包含哪些牌：此 Gateway 還沒有卡牌資料表，填入資料是其營運者的工作。你仍可參加排名賽：對局的 Gateway 會檢查套牌。
CheckNoShape = 此處不檢查此賽制的 Deck 張數、同名牌數量及領導者。
CheckCardsUnknown =
    { $count ->
       *[other] 無法檢查 { $count } 張牌：資料表沒有它們在此賽制中的資訊。
    }
CheckUnscripted =
    { $count ->
       *[other] { $count } 張牌沒有腳本：允許使用，但在遊戲中沒有作用。
    }
ProblemUnknownCard = 此版本不認識 { $card } 這張牌。
ProblemTooFew = Deck 有 { $have } 張牌；至少需要 { $need } 張。
ProblemWrongSize = Deck 有 { $have } 張牌；必須正好有 { $need } 張。
ProblemTooManyCopies = { $card }：有 { $have } 張，最多允許 { $limit } 張。
ProblemSideboardTooBig = Sideboard 有 { $have } 張牌；最多允許 { $limit } 張。
ProblemNoSideboard = Sideboard 有 { $have } 張牌；此賽制沒有 Sideboard。
ProblemNoLeader = Deck 沒有指揮官。
ProblemLeaders = 有 { $have } 個指揮官；Deck 可有一個，或兩個可共同帶領的指揮官。
ProblemNotALeader = { $card } 不能作為指揮官。
ProblemCannotLeadTogether = { $card } 和 { $other } 不能共同帶領一副 Deck。
ProblemOutsideIdentity = { $card } 不符合指揮官的顏色識別。
ProblemLeadersNotTaken = 此賽制沒有指揮官。
ProblemBanned = { $card } 在 { $format } 中被禁用。
ProblemRestricted = { $card } 在 { $format } 中被限用：只能有一張，而非 { $have } 張。
ProblemNotLegal = { $card } 在 { $format } 中不合法。
ProblemListBanned = { $card } 被 { $list } 禁用。
ProblemListRestricted = { $card } 被 { $list } 限用：只能有一張，而非 { $have } 張。
ProblemListBannedAsCommander = 依 { $list }，{ $card } 不可帶領 Deck。
BadgeBanned = 禁用
BadgeRestricted = 限用
BadgeNotLegal = 不合法
BadgeTooMany = 數量過多
BadgeOffColour = 顏色不符
BadgeNoLeader = 不能帶領
CheckOpen = 賽制與清單
CheckTitle = 此 Deck 適用的規則
CheckMore =
    { $count ->
       *[other] 及另外 { $count } 項
    }
RefusedNote = 清單 { $list } 拒絕了此 Deck。
RefusedTitle = 此 Deck 不符合 { $list }
ListNone = 無
ListNew = 新清單
ListCopy = 複製
ListEdit = 編輯
ListRead = 閱讀
ListDelete = 刪除清單
ListSave = 儲存清單
ListNameLabel = 名稱
ListSearchLabel = 尋找卡牌
ListOfficial = 官方
ListEmpty = 此清單沒有卡牌。
ListStatusBanned = 禁用
ListStatusRestricted = 限用：一張
ListStatusBannedAsCommander = 禁止作為指揮官
ListTitle = 禁牌表
ListTitleOfficial = 官方清單
ListCopyName = { $name } 的副本
ListNewName = 我的清單
ListNeedsGateway = 禁牌表儲存在 Gateway 上；請登入 Gateway。
FilterKeyList = 在禁牌表上
FilterNoLists = 禁牌表來自 Gateway，此處沒有可用的清單。保留此類條件時清單會是空的。
GatewayConnecting = 正在連線至 Gateway…
GatewaySearchPlaceholder = 依名稱、地址或版本搜尋 Gateway…
GatewayGroupCompatible = 線上 · 相容
GatewayGroupIncompatible = 線上 · 版本不相容
GatewayGroupOffline = 離線
GatewayFilterAll = 全部
GatewayFilterCompatible = 相容
GatewayFilterIncompatible = 不相容
GatewayFilterOffline = 離線
GatewaySortLastUsed = 排序：上次使用
GatewaySortName = 排序：名稱
GatewaySortAddress = 排序：地址
GatewaySortVersion = 排序：版本
GatewayRefresh = 重新整理 Gateway
GatewayOfficialBadge = 官方
GatewayLastUsedBadge = 上次使用
GatewayCompatibleShort = 相容
GatewayIncompatibleShort = 不相容
GatewayEmptyGroup = 此群組沒有 Gateway。
GatewayNoMatches = 沒有符合搜尋或篩選條件的 Gateway。
GatewayClearSearch = 顯示所有 Gateway
SortDirAscHint = 順序：遞增（Asc）
SortDirDescHint = 順序：遞減（Desc）
SortDirUnsetHint = 順序：預設（未設定）
