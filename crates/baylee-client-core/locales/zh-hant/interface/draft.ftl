DraftTitle = 補充包輪抽
DraftSets = 完整系列
DraftBaylee = Baylee 補充包
DraftCube = 方盒
DraftOpen = 開放的牌桌
DraftAllSets = 所有系列
DraftComplete = 完整
DraftMissing = 缺 { $count } 張
DraftPackPlay = 對戰補充包
DraftPackDraft = 輪抽補充包
DraftPackOther = 補充包
DraftPackBaylee = Baylee 補充包
DraftCards = { $count } 張牌
DraftPacksEach = 每人打開 { $count } 包
DraftPacksOf = { $packs } 包，每包 { $count } 張
DraftHolds = { $size } 張牌：{ $parts }。
DraftSlotCommon =
    { $count ->
       *[other] { $range } 張普通牌
    }
DraftSlotUncommon =
    { $count ->
       *[other] { $range } 張非普通牌
    }
DraftSlotRare =
    { $count ->
       *[other] { $range } 張稀有牌
    }
DraftSlotRareOrMythic =
    { $count ->
       *[other] { $range } 張稀有或祕稀牌
    }
DraftSlotAny = { $range } 張任意稀有度
DraftSlotSpecial = { $range } 張特殊牌
DraftSlotLand =
    { $count ->
       *[other] { $range } 張地
    }
DraftSlotOther = 另外 { $range } 張
DraftReplaced = 無法按印刷內容使用，由另一張牌代替：{ $names }
DraftNotBuilt = { $all } 張牌中有 { $missing } 張尚未實作，不會出現。
DraftSearch = 搜尋系列或代碼
DraftYear = 年份：{ $year }
DraftYearAll = 全部
DraftDecade = { $year } 年代
DraftNoMatch = 沒有系列符合「{ $query }」。
DraftClearSearch = 清除搜尋
DraftNoneComplete = 此版本還沒有完整的系列。
DraftSetsFailed = 無法載入系列。
DraftNoPod = 沒有開放的牌桌。建立一個吧。
# The gateway is older than the draft.
DraftNone = 此伺服器尚不支援輪抽。
DraftChooseSet = 請選擇一個系列。
DraftCubeHelp = 貼上一份清單，或選擇你的一副套牌。
DraftCubeCount = { $cards } 張牌 · 需要 { $need } 張
DraftCubeSmall = 還差 { $count } 張牌
DraftCreate = 建立牌桌
DraftJoin = 加入
DraftSeats = 座位
DraftRefresh = 重新整理
DraftBack = 返回
DraftError = 輪抽無法使用
DraftConfirm = 確認
DraftStart = 開始輪抽
DraftWaiting = 正在等待房主開始。
DraftHost = 房主
DraftChairOpen = 空位
DraftHouseFills = 空位由系統玩家補上。
DraftPodClosed = 牌桌已關閉。
# After eight wrong passwords. Said under the password box of a locked pod.
DraftAskInvite = 密碼錯誤次數過多。請等五分鐘，或請人邀請你：有邀請就能馬上加入。
# A draft that had begun and is no longer there.
DraftGone = 此輪抽已結束。伺服器已重新啟動或時間已用完。
DraftLeavePod = 要離開這張牌桌嗎？
DraftLeaveAsk = 要離開輪抽嗎？系統會替你抓完牌，你的對局將判負。
DraftLeaveDone = 輪抽已結束。離開後將無法再開啟結果和這副套牌。
DraftStay = 留下
DraftLeave = 離開
DraftPackOf = 第 { $pack } 包，共 { $packs } 包
DraftPickOf = 第 { $pick } 抓，共 { $picks } 抓
DraftPackShort = 包{ $pack } · { $pick }/{ $picks }
DraftPassLeft = 向左傳給 { $name }
DraftPassRight = 向右傳給 { $name }
DraftChoose = 請選擇一張牌
DraftPickCard = 抓取 { $name }
DraftPick = 抓取
DraftSending = 正在傳送…
DraftPickedForYou = 已替你抓取：{ $name }
DraftNextPack = 正在等待下一包
DraftStillPicking = { $count } 人仍在選擇
DraftLastPick = 上一抓
DraftPool = 牌池
DraftMoved = 那一包已經傳走了。請重新選擇。
DraftCreatures = { $count } 個生物
DraftOthers = { $count } 張其他
DraftLands = { $count } 張地
DraftPoolEmpty = 你抓的牌會顯示在這裡。
DraftByColour = 顏色
DraftByCurve = 曲線
DraftByOrder = 順序
DraftColourless = 無色
DraftManaValue = 魔法力值 { $value }
DraftSideboard = 備牌 · { $count }
DraftBuildTitle = 組建套牌
DraftAuto = 推薦
DraftSuggestLands = 推薦地牌
DraftReady = 準備好了
DraftDeckCount = { $spells } + { $lands } 張地 = { $total } / { $least }
DraftAddMore = 還需加入 { $count } 張牌
DraftReadyAsk = 要登記這副套牌嗎？之後無法更改。
DraftKeepBuilding = 繼續組牌
DraftAutoAsk = 要用推薦套牌取代你的套牌嗎？
DraftReplace = 取代
DraftLocked = 套牌已登記。正在等待 { $count } 位玩家。
DraftNotHandedIn = 你的套牌沒有提交：{ $reason }
DraftTimeRanOut = 時間已到：已登記推薦套牌。
DraftRoundOf = 第 { $round } 輪，共 { $rounds } 輪
DraftYourMatch = 你的對手：{ $name }
DraftPlay = 開始對局
DraftMatchRunning = 你的對局正在進行
DraftRejoin = 返回對局
DraftWaitMatches = 正在等待其他對局（{ $count } 場進行中）
DraftDone = 輪抽結束
DraftSaveDeck = 儲存到我的套牌
DraftRank = 名次
DraftPlayer = 玩家
DraftRecord = 戰績
DraftRoundShort = 第{ $round }輪
DraftWon = 勝 { $name }
DraftLost = 負 { $name }
# Lost because nobody was at the match for ten minutes.
# Arguments: name
DraftLostAway = 負 { $name } (缺席)
DraftDrawn = 平 { $name }
DraftLegend = 勝：獲勝 · 負：落敗 · 平：平手 · –：未進行
DraftPlaying = 正與 { $name } 對局
DraftVersus = 對 { $name }
DraftLineLost = 連線中斷。正在重試…
DraftHousePicks = 時間用完時，系統會替你選擇。
DraftNoConnection = 沒有連線
DraftNowPick = 你的輪抽正在進行 · 第 { $pack } 包第 { $pick } 抓
DraftNowBuild = 你的輪抽正在進行 · 組建套牌
DraftNowRound = 你的輪抽正在進行 · 第 { $round } 輪
DraftNowPod = 你的輪抽牌桌正在等待開始
DraftAway = 你不在時系統抓取了：{ $names }
DraftNewer = 此輪抽需要更新版本的 Baylee。
