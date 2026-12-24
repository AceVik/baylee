DraftTitle = 补充包轮抽
DraftSets = 完整系列
DraftBaylee = Baylee 补充包
DraftCube = 方盒
DraftOpen = 开放的牌桌
DraftAllSets = 所有系列
DraftComplete = 完整
DraftMissing = 缺 { $count } 张
DraftPackPlay = 对战补充包
DraftPackDraft = 轮抽补充包
DraftPackOther = 补充包
DraftPackBaylee = Baylee 补充包
DraftCards = { $count } 张牌
DraftPacksEach = 每人打开 { $count } 包
DraftPacksOf = { $packs } 包，每包 { $count } 张
DraftHolds = { $size } 张牌：{ $parts }。
DraftSlotCommon =
    { $count ->
       *[other] { $range } 张普通牌
    }
DraftSlotUncommon =
    { $count ->
       *[other] { $range } 张非普通牌
    }
DraftSlotRare =
    { $count ->
       *[other] { $range } 张稀有牌
    }
DraftSlotRareOrMythic =
    { $count ->
       *[other] { $range } 张稀有或秘稀牌
    }
DraftSlotAny = { $range } 张任意稀有度
DraftSlotSpecial = { $range } 张特殊牌
DraftSlotLand =
    { $count ->
       *[other] { $range } 张地
    }
DraftSlotOther = 另外 { $range } 张
DraftReplaced = 无法按印刷内容使用，由另一张牌代替：{ $names }
DraftNotBuilt = { $all } 张牌中有 { $missing } 张尚未实现，不会出现。
DraftSearch = 搜索系列或代码
DraftYear = 年份：{ $year }
DraftYearAll = 全部
DraftDecade = { $year } 年代
DraftNoMatch = 没有系列符合“{ $query }”。
DraftClearSearch = 清除搜索
DraftNoneComplete = 此版本还没有完整的系列。
DraftSetsFailed = 无法载入系列。
DraftNoPod = 没有开放的牌桌。创建一个吧。
# The gateway is older than the draft.
DraftNone = 此服务器尚不支持轮抽。
DraftChooseSet = 请选择一个系列。
DraftCubeHelp = 粘贴一份列表，或选择你的一副套牌。
DraftCubeCount = { $cards } 张牌 · 需要 { $need } 张
DraftCubeSmall = 还差 { $count } 张牌
DraftCreate = 创建牌桌
DraftJoin = 加入
DraftSeats = 座位
DraftRefresh = 刷新
DraftBack = 返回
DraftError = 轮抽不可用
DraftConfirm = 确认
DraftStart = 开始轮抽
DraftWaiting = 正在等待房主开始。
DraftHost = 房主
DraftChairOpen = 空位
DraftHouseFills = 空位由系统玩家补上。
DraftPodClosed = 牌桌已关闭。
# After eight wrong passwords. Said under the password box of a locked pod.
DraftAskInvite = 密码错误次数过多。请等五分钟，或请人邀请你：有邀请就能马上加入。
# A draft that had begun and is no longer there.
DraftGone = 此轮抽已结束。服务器已重启或时间已用完。
DraftLeavePod = 要离开这张牌桌吗？
DraftLeaveAsk = 要离开轮抽吗？系统会替你抓完牌，你的对局将判负。
DraftLeaveDone = 轮抽已结束。离开后将无法再打开结果和这副套牌。
DraftStay = 留下
DraftLeave = 离开
DraftPackOf = 第 { $pack } 包，共 { $packs } 包
DraftPickOf = 第 { $pick } 抓，共 { $picks } 抓
DraftPackShort = 包{ $pack } · { $pick }/{ $picks }
DraftPassLeft = 向左传给 { $name }
DraftPassRight = 向右传给 { $name }
DraftChoose = 请选择一张牌
DraftPickCard = 抓取 { $name }
DraftPick = 抓取
DraftSending = 正在发送…
DraftPickedForYou = 已替你抓取：{ $name }
DraftNextPack = 正在等待下一包
DraftStillPicking = { $count } 人仍在选择
DraftLastPick = 上一抓
DraftPool = 牌池
DraftMoved = 那一包已经传走了。请重新选择。
DraftCreatures = { $count } 个生物
DraftOthers = { $count } 张其他
DraftLands = { $count } 张地
DraftPoolEmpty = 你抓的牌会显示在这里。
DraftByColour = 颜色
DraftByCurve = 曲线
DraftByOrder = 顺序
DraftColourless = 无色
DraftManaValue = 法术力值 { $value }
DraftSideboard = 备牌 · { $count }
DraftBuildTitle = 组建套牌
DraftAuto = 推荐
DraftSuggestLands = 推荐地牌
DraftReady = 准备好了
DraftDeckCount = { $spells } + { $lands } 张地 = { $total } / { $least }
DraftAddMore = 还需加入 { $count } 张牌
DraftReadyAsk = 要登记这副套牌吗？之后无法更改。
DraftKeepBuilding = 继续组牌
DraftAutoAsk = 要用推荐套牌替换你的套牌吗？
DraftReplace = 替换
DraftLocked = 套牌已登记。正在等待 { $count } 位玩家。
DraftNotHandedIn = 你的套牌没有提交：{ $reason }
DraftTimeRanOut = 时间已到：已登记推荐套牌。
DraftRoundOf = 第 { $round } 轮，共 { $rounds } 轮
DraftYourMatch = 你的对手：{ $name }
DraftPlay = 开始对局
DraftMatchRunning = 你的对局正在进行
DraftRejoin = 返回对局
DraftWaitMatches = 正在等待其他对局（{ $count } 场进行中）
DraftDone = 轮抽结束
DraftSaveDeck = 保存到我的套牌
DraftRank = 名次
DraftPlayer = 玩家
DraftRecord = 战绩
DraftRoundShort = 第{ $round }轮
DraftWon = 胜 { $name }
DraftLost = 负 { $name }
# Lost because nobody was at the match for ten minutes.
# Arguments: name
DraftLostAway = 负 { $name } (缺席)
DraftDrawn = 平 { $name }
DraftLegend = 胜：获胜 · 负：落败 · 平：平局 · –：未进行
DraftPlaying = 正与 { $name } 对局
DraftVersus = 对 { $name }
DraftLineLost = 连接中断。正在重试…
DraftHousePicks = 时间用完时，系统会替你选择。
DraftNoConnection = 没有连接
DraftNowPick = 你的轮抽正在进行 · 第 { $pack } 包第 { $pick } 抓
DraftNowBuild = 你的轮抽正在进行 · 组建套牌
DraftNowRound = 你的轮抽正在进行 · 第 { $round } 轮
DraftNowPod = 你的轮抽牌桌正在等待开始
DraftAway = 你不在时系统抓取了：{ $names }
DraftNewer = 此轮抽需要更新版本的 Baylee。
