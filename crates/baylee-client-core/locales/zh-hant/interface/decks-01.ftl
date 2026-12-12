DeckAppearance = Deck 外觀
DeckAppearanceOffline = 登入 Central 以選擇牌套和遊戲墊。
DeckAppearancePrivate = 將 Deck 儲存至 Central 收藏庫以選擇外觀。
DeckAppearanceSleeve = 牌套
DeckAppearanceMat = 遊戲墊
DeckAppearanceDefault = 標準設計
DeckAppearanceNoItems = 你尚未收集此欄位的設計。
DeckAppearanceApply = 套用至此 Deck
DeckAppearanceSaved = 已為此 Deck 儲存
DeckAppearanceCurrent = 已裝備至此 Deck
DeckAppearanceUnavailable = 所選設計無法使用。
DeckAppearanceRetry = 重試
DeckAppearanceChanged = 選擇已在另一台裝置上變更。請重新載入 Deck 以繼續。
DeckAppearanceFailed = Central 無法載入或儲存此選擇。
DeckAppearancePrevious = 上一頁
DeckAppearanceNext = 下一頁
DeckAppearanceNoDecks = 你的私人 Deck 收藏庫是空的。
DeckAppearanceChooseDeck = 選擇 Deck
SpiresCircles = 為此張牌圈選兩種顏色
SpiresNeedsCircles = Cryptic Spires 需要圈選兩種顏色。請在版本選擇器中選擇。
SpiresOutsideIdentity = Cryptic Spires 圈選的顏色超出指揮官的顏色識別。
DeckStatistics = 統計
DeckMigrateOpen = 匯入已儲存的 Deck
DeckMigrateDevice = 從此裝置
DeckMigrateGateway = 從選定的 Gateway
DeckMigrateHelp = 已複製至 Central。原本的 Deck 仍可使用。
DeckMigrateProgress = 已檢查 { $scanned } · 已匯入 { $imported }
DeckMigrateFailed = 匯入暫停。請檢查來源和連線後重試。已儲存的 Deck 保留在你的收藏中。
DeckMigrateDone = 匯入完成
DeckHistory = 歷史紀錄
DeckSaved = Deck 已儲存
DeckDeleted = Deck 已刪除
DeckIsSaved = 已儲存
PrintingAt = 第 { $position } 個，共 { $total } 個
DeckNameLabel = DECK 名稱
DeckMakeup =
    { $lands } { $lands ->
       *[other] 張地
    } · { $creatures } { $creatures ->
       *[other] 張生物
    } · { $spells } { $spells ->
       *[other] 張其他咒語
    }
DeckEmptyHint = 空的 – 點選左側卡牌以加入
DeckNeedsName = Deck 需要名稱。
DeckNameTooLong = 名稱太長（最多 64 個字元）。
DeckIsEmpty = Deck 是空的。
DeckTooSmall =
    { $count ->
       *[other] { $count } 張牌 – 構築賽 Deck 至少需要 { $min } 張。
    }
SideboardTooBig = Sideboard 通常最多 { $count } 張牌。
DecksSortSaved = 上次儲存
DecksSortName = 名稱
DecksSortFormat = 賽制
DecksSortColours = 顏色
DeckMeta = { $count } · SB { $sideboard }
DecksNextGame = 下一場遊戲
DecksUnplayable =
    { $count ->
       *[other] { $count } 張牌無法運作
    }
DecksBlockedOne = { $card } 在此被封鎖
DecksBlockedMany = { $count } 張牌在此被封鎖
BuildBlocked = 在此被封鎖
DecksSearchHint = 搜尋 Deck…
DecksSortBy = 排序：{ $order }
DecksNoMatch = 沒有符合「{ $query }」的 Deck
DecksDuplicate = 複製
DecksHistory = 歷史紀錄…
DecksFavourite = 加入最愛
DecksUnfavourite = 不再是最愛
DecksEmptyTitle = 你的收藏架是空的 – 從內建 Deck 開始、自行構築或匯入清單。
DecksNewTileHint = 或匯入清單 – Ctrl/Cmd+V 或拖放檔案
DecksNewTileTouch = 或匯入清單 ›
BuildUntitled = 新 Deck
BuildSave = 儲存
BuildNothingToSave = 沒有可儲存的內容
BuildUnsavedOne = 未儲存 · 1 項變更
BuildUnsavedMany = 未儲存 · { $count } 項變更
BuildSaving = 儲存中…
BuildSavedNow = 已儲存 · 剛才
BuildSavedAgo = 已儲存 · { $count } 分鐘前
BuildSaved = 已儲存
BuildNotSaved = 尚未儲存
BuildSaveFailed = 無法儲存
BuildRename = 重新命名
BuildEmptyDeck = 清空 Deck…
BuildSettings = 構築器設定
BuildDiscardQuestion = 捨棄變更？
BuildDiscardBody = 此 Deck 有未儲存的變更。草稿會保留在此裝置上，直到你儲存或捨棄。
BuildKeepEditing = 繼續編輯
BuildDiscard = 捨棄
BuildDraftRestored = 未儲存的草稿已恢復
BuildSyntax = 語法
BuildSyntaxTitle = 搜尋支援的語法
BuildSyntaxType = 類別列包含
BuildSyntaxText = 規則敘述包含
BuildSyntaxColour = 至少包含這些顏色
BuildSyntaxIdentity = 顏色識別限於
BuildSyntaxMana = 魔法力值
BuildSyntaxPower = 力量（也可用 tou、loy）
BuildSyntaxCost = 魔法力費用包含這些符號
BuildSyntaxCommander = 可帶領 Deck
BuildSyntaxPartial = 遊玩時有已知缺漏
BuildSyntaxNot = 非
BuildSyntaxExact = 完全符合此名稱
BuildSyntaxOr = 任一
BuildSyntaxRarity = 版本的稀有度
BuildSyntaxSet = 曾在此系列印製
BuildSyntaxFormat = 可在此賽制使用
BuildSyntaxBanned = 在此賽制中禁用（也可用 restricted:）
BuildFilters = 篩選
