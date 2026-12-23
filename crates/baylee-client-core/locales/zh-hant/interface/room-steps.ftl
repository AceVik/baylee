RoomStepsHint = 說說牌桌上要改什麼。每項變更都會先給你看，由你決定。AI 會收到你的文字和以數字表示的座位，名稱只有你寫了才會傳送。
RoomStepsPrompt = 例如：讓兩隊交替入座
RoomStepsMore = 哪裡需要不同？
RoomStepsTitle = 提議
RoomStepsGroupLeaves = 移出牌桌
RoomStepsGroupSeats = 座位與隊伍
RoomStepsGroupPlayers = AI 與 Deck
RoomStepsGroupRules = 規則與開局
RoomStepsGroupRoom = 房間
RoomStepsGroupHost = 新房主
RoomStepsNow = 現在
RoomStepsThen = 之後
# Arguments: what, from, to
RoomStepsChange = { $what }：{ $from } → { $to }
# Arguments: seat
RoomStepsSeat = 座位 { $seat }
# Arguments: seat
RoomStepsAiAt = 座位 { $seat } 的 AI
RoomStepsSeating = 新座次
RoomStepsSpread = 讓各隊交替入座
# Arguments: player
RoomStepsFix = { $player } 固定在此座位
# Arguments: player
RoomStepsUnfix = { $player } 可以再次換座
# Arguments: player, what
RoomStepsStart = { $player } 開局：{ $what }
# Arguments: player, what
RoomStepsStartMore = { $player } 開局另加：{ $what }
RoomStepsCardUnknown = 未知的牌
# Arguments: player
RoomStepsStartPlain = { $player } 開局：依規則，無額外內容
# Arguments: player, other
RoomStepsStartLike = { $player } 開局：與 { $other } 相同
# Arguments: player, decks
RoomStepsDeck = { $player } 的 Deck：{ $decks }
# Arguments: count, player, decks
RoomStepsDecks =
    { $count ->
       *[other] { $player } 的 { $count } 副 Deck，抽取一副：{ $decks }
    }
# Arguments: player
RoomStepsDeckOwn = { $player } 使用預設 Deck
# Arguments: player
RoomStepsRemove = 將 { $player } 移出牌桌
# Arguments: player
RoomStepsRemoveNote = { $player } 會知道是你移出的，並可重新入座。
# Arguments: player
RoomStepsHost = { $player } 成為房主
# Arguments: player
RoomStepsHostNote = 之後只有 { $player } 能管理並交還這個房間。
RoomStepsReady = 你已準備
RoomStepsNotReady = 你未準備
RoomStepsBegin = 開始遊戲
RoomStepsModel = AI 模型
RoomStepsAlready = 已經如此
RoomStepsForGood = 無法復原
RoomStepsNews = 已重新檢查
RoomStepsNoRemove = 要移出玩家，請明確說出是誰。
RoomStepsNoPlayerDeck = 玩家自己選擇 Deck。
RoomStepsNoPlayerName = 玩家自己選擇名稱。
RoomStepsNoPlayerReady = 玩家自己表示準備好。
# Arguments: control
RoomStepsNoPassword = 密碼只能由你在「{ $control }」中設定。
RoomStepsNoClock = 房間開放後無法變更計時。
RoomStepsNoSpectators = 房間開放後無法變更觀戰設定。
RoomStepsNoCardDetails = 起始牌的指示物和圖像由你手動設定。
RoomStepsNoOwnModel = 你自己的 AI 由你手動連接和中斷。
RoomStepsNoLeave = 離開房間要由你自己操作。
RoomStepsNoUnclear = 有一部分不清楚，請換個說法。
RoomStepsNoStart = 只有明確說明時，對局才會開始。
RoomStepsNoOther = 房間沒有這項設定。
RoomStepsNoSeat = 沒有這個座位。
RoomStepsNoGone = 這個座位現在已有別人。
RoomStepsNoTaken = 這個座位上有玩家。
RoomStepsNoNobody = 這個座位上沒有人。
RoomStepsNoModelMove = AI 模型留在自己的座位上。
RoomStepsNoMoves = 這個房間無法移動任何人。
RoomStepsNoTeams = 還沒有兩支隊伍。
RoomStepsNoPersonStays = 會有玩家失去座位。
RoomStepsNoGiantSeats = 雙頭巨人需要四個座位。
RoomStepsNoGiantLife = 雙頭巨人以 30 或 60 點生命開始，所有人相同。
RoomStepsNoCard = 其中有一張牌此用戶端不認識。
RoomStepsNoManyCards = 一個座位的起始牌太多。
RoomStepsNoDeck = 沒有找到合適的 Deck。
# Arguments: deck
RoomStepsNoDeckFits = 「{ $deck }」不適合這個房間。
RoomStepsNoOneDeck = 你只使用一副 Deck。
RoomStepsNoManyDecks = 一個 AI 的 Deck 太多。
RoomStepsNoOldServer = 這台伺服器還做不到。
RoomStepsNoWhichModel = 請說明是哪個 AI 模型。
RoomStepsNoModel = 這裡沒有可用的 AI 模型。
RoomStepsNoName = 不能使用這個名稱。
RoomStepsNoTeam = 沒有這支隊伍。
RoomStepsNoPerson = 只有玩家可以當房主。
RoomStepsNoLocal = 只在伺服器上的房間有效。
RoomStepsNoReady = 還有人沒準備好。
RoomStepsNoHostReady = 有 Deck 時你始終是已準備。遊戲等你來開始。
RoomStepsNoFreeSeats = 還有一個空位。
RoomStepsNoOneSide = 所有人會在同一隊。
RoomStepsNoWay = 房間不允許這樣做。
# Arguments: count
RoomStepsAccept =
    { $count ->
       *[other] 接受 { $count } 項變更
    }
RoomStepsRefuse = 拒絕
RoomStepsRefused = 已拒絕，沒有任何變更。說說哪裡需要不同。
RoomStepsChanged = 房間已變更。標記的行已重新檢查。
# Arguments: piece
RoomStepsUnsure = 「{ $piece }」在這裡可能有多種意思，所以沒有當作玩家的名字。請改說座位號碼。
RoomStepsNothing = 助理沒有找到要變更的內容。
RoomStepsDraft = 請先儲存或捨棄你自己的變更。
RoomStepsAsking = 助理還在思考。
RoomStepsNoLine = 沒有選取可行的變更。
RoomStepsNoEffect = 這些變更合在一起，房間不會有任何變化。
# Arguments: done, count
RoomStepsRunning = 第 { $done } 步，共 { $count } 步
RoomStepsStopping = 此項變更後停止
RoomStepsStop = 停止
# Arguments: count
RoomStepsDone =
    { $count ->
       *[other] 已完成 { $count } 項變更
    }
RoomStepsUndone = 已復原。房間恢復原樣。
RoomStepsUndonePart = 已復原，以下除外：
RoomStepsStayPlayer = 離開的玩家不會自己回來。
RoomStepsStayModel = 離開的 AI 模型不會自己回來。
RoomStepsStayDecks = 此裝置不知道 AI 之前的 Deck。
RoomStepsStayOwnDeck = 你自己的 Deck 保持現在的樣子。
RoomStepsStayList = 此裝置不知道之前的禁牌表。
RoomStepsStayReady = 玩家需要再次表示準備好。
# Arguments: done, count
RoomStepsStopped = 已停止。{ $count } 步中完成了 { $done } 步。
# Arguments: change
RoomStepsStoppedAt = 未執行：{ $change }
# Arguments: change
RoomStepsOpen = 未確認：{ $change }
RoomStepsStopRefused = 房間沒有接受。
RoomStepsStopLost = 無法連線到伺服器。這項變更可能已經完成。
RoomStepsStopUnseen = 房間還沒有顯示這項變更。它可能已經完成。
RoomStepsStopChanged = 期間有別人變更了房間。
RoomStepsStopHost = 你已停止。
# Arguments: control
RoomStepsPassword = 密碼絕不會傳給 AI。請在「{ $control }」中自行設定。
RoomStepsTurns = 隊伍交替
RoomStepsTurnsWords = 讓各隊交替入座
RoomStepsTeams = 兩支隊伍
RoomStepsTeamsWords = 分成兩隊並交替入座
RoomStepsFill = 用 AI 補滿
RoomStepsFillWords = 讓帶有合適 Deck 的 AI 坐到空位上
RoomStepsQuick = 較短的遊戲
RoomStepsQuickWords = 以 30 點生命和一次免費調度開始
