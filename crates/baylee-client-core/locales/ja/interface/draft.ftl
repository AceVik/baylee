DraftTitle = ブースタードラフト
DraftSets = 完成したセット
DraftBaylee = Bayleeパック
DraftCube = キューブ
DraftOpen = 募集中の卓
DraftAllSets = すべてのセット
DraftComplete = 完成
DraftMissing = 残り{ $count }枚
DraftPackPlay = プレイ・ブースター
DraftPackDraft = ドラフト・ブースター
DraftPackOther = ブースター
DraftPackBaylee = Bayleeパック
DraftCards = { $count }枚
DraftPacksEach = 1人{ $count }パックずつ開けます
DraftPacksOf = { $count }枚入り{ $packs }パック
DraftHolds = { $size }枚入り：{ $parts }。
DraftSlotCommon =
    { $count ->
       *[other] コモン{ $range }枚
    }
DraftSlotUncommon =
    { $count ->
       *[other] アンコモン{ $range }枚
    }
DraftSlotRare =
    { $count ->
       *[other] レア{ $range }枚
    }
DraftSlotRareOrMythic =
    { $count ->
       *[other] レアまたは神話レア{ $range }枚
    }
DraftSlotAny = レアリティ不問{ $range }枚
DraftSlotSpecial = 特別枠{ $range }枚
DraftSlotLand =
    { $count ->
       *[other] 土地{ $range }枚
    }
DraftSlotOther = その他{ $range }枚
DraftReplaced = 印刷どおりには遊べないため、代わりに別のカードが入ります：{ $names }
DraftNotBuilt = { $all }枚中{ $missing }枚は未実装のため出現しません。
DraftSearch = セット名かコードを検索
DraftYear = 年：{ $year }
DraftYearAll = すべて
DraftDecade = { $year }年代
DraftNoMatch = 「{ $query }」に合うセットはありません。
DraftClearSearch = 検索を消す
DraftNoneComplete = このバージョンには完成したセットがまだありません。
DraftSetsFailed = セットを読み込めませんでした。
DraftNoPod = 募集中の卓はありません。作成してください。
# The gateway is older than the draft.
DraftNone = このサーバーはまだドラフトに対応していません。
DraftChooseSet = セットを選んでください。
DraftCubeHelp = リストを貼り付けるか、自分のデッキを選んでください。
DraftCubeCount = { $cards }枚・{ $need }枚必要
DraftCubeSmall = あと{ $count }枚必要です
DraftCreate = 卓を作成
DraftJoin = 参加
DraftSeats = 席数
DraftRefresh = 更新
DraftBack = 戻る
DraftError = ドラフトを利用できません
DraftConfirm = 確定
DraftStart = ドラフトを開始
DraftWaiting = 主催者の開始を待っています。
DraftHost = 主催者
DraftChairOpen = 空席
DraftHouseFills = 空席にはハウスが入ります。
DraftPodClosed = 卓は閉じられました。
# After eight wrong passwords. Said under the password box of a locked pod.
DraftAskInvite = パスワードを何度も間違えました。5分待つか、招待してもらってください。招待があればすぐに入れます。
# A draft that had begun and is no longer there.
DraftGone = このドラフトは終了しました。サーバーが再起動したか、制限時間を過ぎました。
DraftLeavePod = この卓を離れますか？
DraftLeaveAsk = ドラフトを離れますか？残りのピックはハウスが行い、対戦は不戦敗になります。
DraftLeaveDone = ドラフトは終了しました。離れると、結果とこのデッキはもう開けません。
DraftStay = 残る
DraftLeave = 離れる
DraftPackOf = パック{ $pack }/{ $packs }
DraftPickOf = ピック{ $pick }/{ $picks }
DraftPackShort = P{ $pack } · { $pick }/{ $picks }
DraftPassLeft = 左の{ $name }へ
DraftPassRight = 右の{ $name }へ
DraftChoose = カードを選んでください
DraftPickCard = { $name }を取る
DraftPick = 取る
DraftSending = 送信中…
DraftPickedForYou = 自動で選ばれたカード：{ $name }
DraftNextPack = 次のパックを待っています
DraftStillPicking = { $count }人が選択中
DraftLastPick = 直前のピック
DraftPool = 選んだカード
DraftMoved = そのパックはもう回っていました。もう一度選んでください。
DraftCreatures = クリーチャー{ $count }
DraftOthers = その他{ $count }
DraftLands = 土地{ $count }
DraftPoolEmpty = 選んだカードはここに表示されます。
DraftByColour = 色
DraftByCurve = カーブ
DraftByOrder = 順番
DraftColourless = 無色
DraftManaValue = マナ総量{ $value }
DraftSideboard = サイドボード · { $count }
DraftBuildTitle = デッキを組む
DraftAuto = おすすめ
DraftSuggestLands = 土地のおすすめ
DraftReady = 準備完了
DraftDeckCount = { $spells } + 土地{ $lands } = { $total } / { $least }
DraftAddMore = あと{ $count }枚加えてください
DraftReadyAsk = このデッキを登録しますか？登録後は変更できません。
DraftKeepBuilding = 続けて組む
DraftAutoAsk = 今のデッキをおすすめのデッキに置き換えますか？
DraftReplace = 置き換える
DraftLocked = デッキを登録しました。あと{ $count }人を待っています。
DraftNotHandedIn = デッキは提出されませんでした：{ $reason }
DraftTimeRanOut = 時間切れのため、おすすめのデッキが登録されました。
DraftRoundOf = 第{ $round }回戦/全{ $rounds }回戦
DraftYourMatch = 対戦相手：{ $name }
DraftPlay = 対戦する
DraftMatchRunning = 対戦が進行中です
DraftRejoin = 対戦に戻る
DraftWaitMatches = 他の対戦を待っています（{ $count }件進行中）
DraftDone = ドラフト終了
DraftSaveDeck = 自分のデッキに保存
DraftRank = 順位
DraftPlayer = プレイヤー
DraftRecord = 戦績
DraftRoundShort = { $round }回戦
DraftWon = 勝 { $name }
DraftLost = 敗 { $name }
# Lost because nobody was at the match for ten minutes.
# Arguments: name
DraftLostAway = 敗 { $name } (不在)
DraftDrawn = 分 { $name }
DraftLegend = 勝：勝ち · 敗：負け · 分：引き分け · –：対戦なし
DraftPlaying = { $name }と対戦中
DraftVersus = 対 { $name }
DraftLineLost = 接続が切れました。再試行中…
DraftHousePicks = 時間切れになると、ハウスが代わりに選びます。
DraftNoConnection = 接続なし
DraftNowPick = ドラフト進行中 · パック{ $pack }、ピック{ $pick }
DraftNowBuild = ドラフト進行中 · デッキを組む
DraftNowRound = ドラフト進行中 · 第{ $round }回戦
DraftNowPod = ドラフトの卓が開始を待っています
DraftAway = 不在の間にハウスが選んだカード：{ $names }
DraftNewer = このドラフトには新しいバージョンのBayleeが必要です。
