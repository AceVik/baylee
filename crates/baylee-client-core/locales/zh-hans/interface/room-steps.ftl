RoomStepsHint = 说说牌桌上要改什么。每项更改都会先给你看，由你决定。AI 会收到你的文字和用数字表示的座位，名字只有你写了才会发送。
RoomStepsPrompt = 例如：让两队交替入座
RoomStepsMore = 哪里需要不同？
RoomStepsTitle = 提议
RoomStepsGroupLeaves = 移出牌桌
RoomStepsGroupSeats = 座位与队伍
RoomStepsGroupPlayers = AI 与 Deck
RoomStepsGroupRules = 规则与开局
RoomStepsGroupRoom = 房间
RoomStepsGroupHost = 新房主
RoomStepsNow = 现在
RoomStepsThen = 之后
# Arguments: what, from, to
RoomStepsChange = { $what }：{ $from } → { $to }
# Arguments: seat
RoomStepsSeat = 座位 { $seat }
# Arguments: seat
RoomStepsAiAt = 座位 { $seat } 的 AI
RoomStepsSeating = 新座次
RoomStepsSpread = 让各队交替入座
# Arguments: player
RoomStepsFix = { $player } 固定在此座位
# Arguments: player
RoomStepsUnfix = { $player } 可以再次换座
# Arguments: player, what
RoomStepsStart = { $player } 开局：{ $what }
# Arguments: player, what
RoomStepsStartMore = { $player } 开局另加：{ $what }
RoomStepsCardUnknown = 未知的牌
# Arguments: player
RoomStepsStartPlain = { $player } 开局：按规则，无额外内容
# Arguments: player, other
RoomStepsStartLike = { $player } 开局：与 { $other } 相同
# Arguments: player, decks
RoomStepsDeck = { $player } 的 Deck：{ $decks }
# Arguments: count, player, decks
RoomStepsDecks =
    { $count ->
       *[other] { $player } 的 { $count } 套 Deck，抽取一套：{ $decks }
    }
# Arguments: player
RoomStepsDeckOwn = { $player } 使用默认 Deck
# Arguments: player
RoomStepsRemove = 将 { $player } 移出牌桌
# Arguments: player
RoomStepsRemoveNote = { $player } 会知道是你移出的，并可重新入座。
# Arguments: player
RoomStepsHost = { $player } 成为房主
# Arguments: player
RoomStepsHostNote = 之后只有 { $player } 能管理并归还这个房间。
RoomStepsReady = 你已准备
RoomStepsNotReady = 你未准备
RoomStepsBegin = 开始游戏
RoomStepsModel = AI 模型
RoomStepsAlready = 已经如此
RoomStepsForGood = 无法撤销
RoomStepsNews = 已重新检查
RoomStepsNoRemove = 要移出玩家，请明确说出是谁。
RoomStepsNoPlayerDeck = 玩家自己选择 Deck。
RoomStepsNoPlayerName = 玩家自己选择名字。
RoomStepsNoPlayerReady = 玩家自己表示准备好。
# Arguments: control
RoomStepsNoPassword = 密码只能由你在“{ $control }”中设置。
RoomStepsNoClock = 房间开放后无法更改计时。
RoomStepsNoSpectators = 房间开放后无法更改观战设置。
RoomStepsNoCardDetails = 起始牌的指示物和画面由你手动设置。
RoomStepsNoOwnModel = 你自己的 AI 由你手动连接和断开。
RoomStepsNoLeave = 离开房间要由你自己操作。
RoomStepsNoUnclear = 有一部分不清楚，请换个说法。
RoomStepsNoStart = 只有明确说明时，对局才会开始。
RoomStepsNoOther = 房间没有这项设置。
RoomStepsNoSeat = 没有这个座位。
RoomStepsNoGone = 这个座位现在已有别人。
RoomStepsNoTaken = 这个座位上有玩家。
RoomStepsNoNobody = 这个座位上没有人。
RoomStepsNoModelMove = AI 模型留在自己的座位上。
RoomStepsNoMoves = 这个房间无法移动任何人。
RoomStepsNoTeams = 还没有两支队伍。
RoomStepsNoPersonStays = 会有玩家失去座位。
RoomStepsNoGiantSeats = 双头巨人需要四个座位。
RoomStepsNoGiantLife = 双头巨人以 30 或 60 点生命开始，所有人相同。
RoomStepsNoCard = 其中有一张牌此客户端不认识。
RoomStepsNoManyCards = 一个座位的起始牌太多。
RoomStepsNoDeck = 没有找到合适的 Deck。
# Arguments: deck
RoomStepsNoDeckFits = “{ $deck }”不适合这个房间。
RoomStepsNoOneDeck = 你只使用一套 Deck。
RoomStepsNoManyDecks = 一个 AI 的 Deck 太多。
RoomStepsNoOldServer = 这台服务器还做不到。
RoomStepsNoWhichModel = 请说明是哪个 AI 模型。
RoomStepsNoModel = 这里没有可用的 AI 模型。
RoomStepsNoName = 不能使用这个名字。
RoomStepsNoTeam = 没有这支队伍。
RoomStepsNoPerson = 只有玩家可以当房主。
RoomStepsNoLocal = 只在服务器上的房间有效。
RoomStepsNoReady = 还有人没准备好。
RoomStepsNoHostReady = 有 Deck 时你始终是已准备。游戏等你来开始。
RoomStepsNoFreeSeats = 还有一个空位。
RoomStepsNoOneSide = 所有人会在同一队。
RoomStepsNoWay = 房间不允许这样做。
# Arguments: count
RoomStepsAccept =
    { $count ->
       *[other] 接受 { $count } 项更改
    }
RoomStepsRefuse = 拒绝
RoomStepsRefused = 已拒绝，没有任何更改。说说哪里需要不同。
RoomStepsChanged = 房间已变化。标记的行已重新检查。
# Arguments: piece
RoomStepsUnsure = “{ $piece }”在这里可能有多种意思，所以没有当作玩家的名字。请改说座位号。
RoomStepsNothing = 助手没有找到要更改的内容。
RoomStepsDraft = 请先保存或放弃你自己的更改。
RoomStepsAsking = 助手还在思考。
RoomStepsNoLine = 没有选中可行的更改。
RoomStepsNoEffect = 这些更改合在一起，房间不会有任何变化。
# Arguments: done, count
RoomStepsRunning = 第 { $done } 步，共 { $count } 步
RoomStepsStopping = 此项更改后停止
RoomStepsStop = 停止
# Arguments: count
RoomStepsDone =
    { $count ->
       *[other] 已完成 { $count } 项更改
    }
RoomStepsUndone = 已撤销。房间恢复原样。
RoomStepsUndonePart = 已撤销，以下除外：
RoomStepsStayPlayer = 离开的玩家不会自己回来。
RoomStepsStayModel = 离开的 AI 模型不会自己回来。
RoomStepsStayDecks = 此设备不知道 AI 之前的 Deck。
RoomStepsStayOwnDeck = 你自己的 Deck 保持现在的样子。
RoomStepsStayList = 此设备不知道之前的禁牌表。
RoomStepsStayReady = 玩家需要再次表示准备好。
# Arguments: done, count
RoomStepsStopped = 已停止。{ $count } 步中完成了 { $done } 步。
# Arguments: change
RoomStepsStoppedAt = 未执行：{ $change }
# Arguments: change
RoomStepsOpen = 未确认：{ $change }
RoomStepsStopRefused = 房间没有接受。
RoomStepsStopLost = 无法连接服务器。这项更改可能已经完成。
RoomStepsStopUnseen = 房间还没有显示这项更改。它可能已经完成。
RoomStepsStopChanged = 期间有别人更改了房间。
RoomStepsStopHost = 你已停止。
# Arguments: control
RoomStepsPassword = 密码绝不会发给 AI。请在“{ $control }”中自行设置。
RoomStepsTurns = 队伍交替
RoomStepsTurnsWords = 让各队交替入座
RoomStepsTeams = 两支队伍
RoomStepsTeamsWords = 分成两队并交替入座
RoomStepsFill = 用 AI 补满
RoomStepsFillWords = 让带有合适 Deck 的 AI 坐到空位上
RoomStepsQuick = 较短的游戏
RoomStepsQuickWords = 以 30 点生命和一次免费 Mulligan 开始
