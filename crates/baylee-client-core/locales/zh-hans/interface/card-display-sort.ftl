CardFillRoundLarge = 大图，第 { $round } / { $rounds } 轮
CardFillMissing =
    { $count ->
       *[other] 服务器缺少 { $count } 张图片
    }
CardFillDownloaded = 已下载 { $size }
CardFillHours = { $hours } 小时 { $minutes } 分钟
CardFillMinutes = { $minutes } 分钟
CardFillSeconds = { $seconds } 秒
CardFillElapsed = 已用 { $time }
CardFillLeft = 约剩 { $time }
CardFillCache = 缓存：{ $used } / { $budget }
CardFillIndicator = 卡牌图片：{ $status } · { $detail }
CheckFormat = 赛制
CheckNoFormat = 无赛制
CheckList = 禁牌表
CheckNoList = 赛制自带
CheckFree = 未选择赛制，因此不会进行检查。
CheckLegal = 在 { $name } 中合法
CheckIllegal =
    { $count ->
       *[other] 在 { $name } 中不合法：{ $count } 个问题
    }
CheckUnknown = 无法判断是否在 { $name } 中合法
CheckCountAtLeast =
    { $have } 张{ $have ->
       *[other] 牌
    }，至少需要 { $need } 张
CheckCountExactly =
    { $have } / { $need } 张{ $need ->
       *[other] 牌
    }
CheckCount =
    { $have } 张{ $have ->
       *[other] 牌
    }
CheckWaitsForPool = 检查正在等待牌池。
CheckNoStatuses = 无法检查禁限牌及赛制牌池：需要 Gateway 的卡牌表。
CheckGatewayNoTable = 无法检查禁限牌及赛制牌池：此 Gateway 还没有卡牌表，填充它是其运营者的工作。你仍可参加排名赛：对局的 Gateway 会检查套牌。
CheckNoShape = 此处不检查此赛制的 Deck 张数、同名牌数量及指挥官。
CheckCardsUnknown =
    { $count ->
       *[other] 无法检查 { $count } 张牌：牌表中没有它们在此赛制的信息。
    }
CheckUnscripted =
    { $count ->
       *[other] { $count } 张牌没有脚本：可以使用，但在游戏中没有作用。
    }
ProblemUnknownCard = 此版本不认识 { $card }。
ProblemTooFew = Deck 中有 { $have } 张牌；至少需要 { $need } 张。
ProblemWrongSize = Deck 中有 { $have } 张牌；需要恰好 { $need } 张。
ProblemTooManyCopies = { $card }：有 { $have } 张，最多允许 { $limit } 张。
ProblemSideboardTooBig = Sideboard 中有 { $have } 张牌；最多允许 { $limit } 张。
ProblemNoSideboard = Sideboard 中有 { $have } 张牌；此赛制没有 Sideboard。
ProblemNoLeader = Deck 没有 Commander。
ProblemLeaders = 有 { $have } 个 Commander；一个 Deck 可有一个，或两个可共同担任的 Commander。
ProblemNotALeader = { $card } 不能担任 Commander。
ProblemCannotLeadTogether = { $card } 和 { $other } 不能共同统率一个 Deck。
ProblemOutsideIdentity = { $card } 超出 Commander 的颜色标识。
ProblemLeadersNotTaken = 此赛制没有 Commander。
ProblemBanned = { $card } 在 { $format } 中被禁用。
ProblemRestricted = { $card } 在 { $format } 中被限制：只能有一张，而非 { $have } 张。
ProblemNotLegal = { $card } 在 { $format } 中不合法。
ProblemListBanned = { $card } 被 { $list } 禁用。
ProblemListRestricted = { $card } 被 { $list } 限制：只能有一张，而非 { $have } 张。
ProblemListBannedAsCommander = 根据 { $list }，{ $card } 不能担任 Commander。
BadgeBanned = 禁用
BadgeRestricted = 限用
BadgeNotLegal = 不合法
BadgeTooMany = 数量过多
BadgeOffColour = 颜色不符
BadgeNoLeader = 不能担任 Commander
CheckOpen = 赛制和列表
CheckTitle = 此 Deck 遵循的规则
CheckMore =
    { $count ->
       *[other] 以及另外 { $count } 个
    }
RefusedNote = 列表 { $list } 不接受此 Deck。
RefusedTitle = 此 Deck 不符合 { $list }
ListNone = 无
ListNew = 新建列表
ListCopy = 复制
ListEdit = 编辑
ListRead = 查看
ListDelete = 删除列表
ListSave = 保存列表
ListNameLabel = 名称
ListSearchLabel = 查找卡牌
ListOfficial = 官方
ListEmpty = 此列表没有卡牌。
ListStatusBanned = 禁用
ListStatusRestricted = 限用：一张
ListStatusBannedAsCommander = 禁止担任 Commander
ListTitle = 禁牌表
ListTitleOfficial = 官方列表
ListCopyName = { $name } 的副本
ListNewName = 我的列表
ListNeedsGateway = 禁牌表保存在 Gateway 上；请登录一个 Gateway。
FilterKeyList = 在禁牌表上
FilterNoLists = 禁牌表来自 Gateway，此处没有列表。只要有此条件，列表就会保持为空。
GatewayConnecting = 正在连接 Gateway …
GatewaySearchPlaceholder = 按名称、地址或版本搜索 Gateway…
GatewayGroupCompatible = 在线 · 兼容
GatewayGroupIncompatible = 在线 · 版本不兼容
GatewayGroupOffline = 离线
GatewayFilterAll = 全部
GatewayFilterCompatible = 兼容
GatewayFilterIncompatible = 不兼容
GatewayFilterOffline = 离线
GatewaySortLastUsed = 排序：最近使用
GatewaySortName = 排序：名称
GatewaySortAddress = 排序：地址
GatewaySortVersion = 排序：版本
GatewayRefresh = 刷新 Gateway
GatewayOfficialBadge = 官方
GatewayLastUsedBadge = 最近使用
GatewayCompatibleShort = 兼容
GatewayIncompatibleShort = 不兼容
GatewayEmptyGroup = 此分组中没有 Gateway。
GatewayNoMatches = 没有符合搜索或筛选条件的 Gateway。
GatewayClearSearch = 显示所有 Gateway
SortDirAscHint = 顺序：升序（Asc）
SortDirDescHint = 顺序：降序（Desc）
SortDirUnsetHint = 顺序：默认（未设置）
