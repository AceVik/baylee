# The awards, named and explained as on the website (baylee-central,
# locales/<lang>/badges.ftl): one set of words for both.
AwardAdvent = 降臨節
AwardRecruiter = 招募者
AwardBugHunter = Bug Hunter
AwardReports = { $count ->
   *[other] { $count } 份報告
}
AwardGroupRanked = 積分對戰
AwardGroupChallenges = 挑戰
AwardGroupTower = 高塔
AwardGroupAdvent = 降臨節
AwardGroupCommunity = 社群
AwardOfDeck = 牌組
AwardOutOf = { $earned } / { $total }
AwardNextStep = { $n } 時升為{ $metal }。
AwardTop = 最高等級。
AwardNotYet = 尚未獲得。
AwardHowStanding = 本賽季的段位（{ $format }）。打滿十場積分對戰即可獲得首個段位。
AwardHowDeck = 本賽季最高的牌組段位（{ $format }）。用一副牌組打滿十場積分對戰即可獲得首個段位。
AwardHowPeak = { $season } 達到的最高段位（{ $format }）。
AwardHowFinish = { $season } 結束時的段位（{ $format }）。
# Stands for the name of a season the client does not know.
AwardEarlierSeason = 以往賽季
AwardHowDaily = 完成的每日任務：{ $n }。
AwardHowWeekly = 完成的每週任務：{ $n }。
AwardHowTactician = 在目標回合數內完成的任務：{ $n }。
AwardHowFirst = 第一次嘗試且不看提示完成的任務：{ $n }。
AwardHowRegular = 完成一個每週任務或三個每日任務的週數：{ $n }。
AwardHowEchoVictories = 在 Tower Echoes 中贏得的對決：{ $n }。
AwardHowEchoAscents = 取得八勝的回響遠征：{ $n }。
AwardHowEchoFlawless = 沒有敗場的回響遠征：{ $n }。
AwardHowPathfinder = 攀登的高塔樓層：{ $n }。
AwardHowSummit = 登頂的每週高塔：{ $n }。
AwardHowUnbroken = 沒有敗場登頂的每週高塔：{ $n }。
AwardHowAdvent = 在 1 月 6 日前（含當日）打開降臨節日曆的全部 24 扇門。
AwardHowRecruiter = 透過個人邀請加入的好友：{ $n }。
AwardHowBugHunter = { $count ->
   *[other] 已提交 { $count } 份錯誤報告
}

# The profile as a book: its bookmarks.
BookTabOverview = 概覽
BookTabDecks = 套牌
BookTabAwards = 成就
BookTabGames = 對局
BookTabLook = 外觀

# Its headings.
BookThisSeason = 本賽季
BookInNumbers = 數據
BookRecordsHead = 紀錄
BookNextDeck = 下一局的套牌
BookNew = 新消息
BookLastGames = 最近對局
BookNextUp = 接下來
BookBestDecks = 最佳套牌
BookYourSeasons = 賽季
BookHonoursHead = 賽季成就
BookEloCurve = 本賽季 Elo

# What stands under a number.
BookGamesPlayed = 對局
BookWins = 勝率
BookBestStreak = 最長連勝
PlayerCardAgainst = 與你交手
PlayerCardBook = 檔案
PlayerCardStreak = { $n } 連勝
PlayerCardPlace = 第 { $n } 名，共 { $total } 人
PlayerCardFigures = { $games } 局 · { $wins } 勝 · 勝率 { $share }%
BookHighestElo = 最高 Elo
BookLargestGain = 最大漲幅
BookAisBeaten = 戰勝的 AI
BookAgainstAis = 對陣 AI

# Its lines.
BookSince = { $year } 年{ $month }加入
BookStoryBegan = 這本書始於 { $year } 年{ $month }。
BookStoryGames =
    { $count ->
       *[other] 至今共 { $n } 局，勝率 { $share }。
    }
BookStoryRanked =
    { $count ->
       *[other] 至今共 { $n } 局排位對局，勝率 { $share }。
    }
BookPlacement = 定級 { $n } / 10
BookToTier = → { $tier }

# The ways on; a small sign follows them.
BookAll = 全部
BookAllOf = 全部 { $n }
BookChooseOther = 選擇其他
BookGoOn = 繼續
BookPlayNext = 選為下局使用
BookPlaysNext = 已選為下局使用
BookOpenDeck = 打開
BookEloOfLast = Elo，最近 { $n } 局
BookDeckElo = 套牌 Elo { $elo }
BookPosition = 聯賽第 { $n } 名
BookCareer = 全部賽季：{ $record }
BookAiConquered = 已戰勝：{ $names }
BookNoRanked = 還沒有排位對局。
BookNoDeck = 還沒有套牌。
BookOneDevice = 來自此裝置上的對局。
BookGuestLine = 登入後，這本書會記下你的段位、套牌和成就。
BookSignIn = 登入

# One mark for a game won, lost and drawn.
BookMarkWon = 勝
BookMarkLost = 負
BookMarkDrawn = 和
BookLobby = 大廳
BookClose = 闔上書

# The Games chapter. An opponent whose name is not told.
BookSomebody = 一名玩家
# Under a visitor's list.
BookOnlyRanked = 休閒對局和私人牌桌不在這本書裡。
BookStoryBegins = 還沒有對局。你的故事從第一局開始。
BookGamesFailed = 無法讀取對局。
# Arguments: name
BookProfileOf = 打開{ $name }的書
BookClosed = 此個人檔案未公開。
BookGamesClosed = 此個人檔案不顯示對局。
BookAwardsClosed = 此個人檔案不顯示成就。

BookShowCover = 在個人資料中顯示
BookCoverScope = 其他人只能看到封面，無法查看套牌中的牌。
BookPreview = 預覽其他人看到的個人資料
BookAgain = 重試
BookAgainstYou = 與你的對戰
BookBestEver = 最高排名
BookLastPlayed = 最近對戰
BookReadError = 無法載入此部分。
BookPlaces = 名次
BookNoRecording = 無錄影
BookNoCovers = 沒有公開的套牌。
BookNoPlace = 尚無排名。
