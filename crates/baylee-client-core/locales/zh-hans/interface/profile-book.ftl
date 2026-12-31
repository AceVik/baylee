# The awards, named and explained as on the website (baylee-central,
# locales/<lang>/badges.ftl): one set of words for both.
AwardAdvent = 降临节
AwardRecruiter = 招募者
AwardBugHunter = Bug Hunter
AwardReports = { $count ->
   *[other] { $count } 份报告
}
AwardGroupRanked = 排位赛
AwardGroupChallenges = 挑战
AwardGroupTower = 高塔
AwardGroupAdvent = 降临节
AwardGroupCommunity = 社区
AwardOfDeck = 套牌
AwardOutOf = { $earned } / { $total }
AwardNextStep = { $n } 时升为{ $metal }。
AwardTop = 最高等级。
AwardNotYet = 尚未获得。
AwardHowStanding = 当前赛季的段位（{ $format }）。打满十场排位赛即可获得首个段位。
AwardHowDeck = 当前赛季最高的套牌段位（{ $format }）。用一副套牌打满十场排位赛即可获得首个段位。
AwardHowPeak = { $season } 达到的最高段位（{ $format }）。
AwardHowFinish = { $season } 结束时的段位（{ $format }）。
# Stands for the name of a season the client does not know.
AwardEarlierSeason = 以往赛季
AwardHowDaily = 完成的每日任务：{ $n }。
AwardHowWeekly = 完成的每周任务：{ $n }。
AwardHowTactician = 在目标回合数内完成的任务：{ $n }。
AwardHowFirst = 首次尝试且不看提示完成的任务：{ $n }。
AwardHowRegular = 完成一个每周任务或三个每日任务的周数：{ $n }。
AwardHowEchoVictories = 在 Tower Echoes 中赢得的对局：{ $n }。
AwardHowEchoAscents = 取得八胜的回响远征：{ $n }。
AwardHowEchoFlawless = 没有失败的回响远征：{ $n }。
AwardHowPathfinder = 攀登的高塔楼层：{ $n }。
AwardHowSummit = 登顶的每周高塔：{ $n }。
AwardHowUnbroken = 没有失败登顶的每周高塔：{ $n }。
AwardHowAdvent = 在 1 月 6 日前（含当日）打开降临节日历的全部 24 扇门。
AwardHowRecruiter = 通过个人邀请加入的好友：{ $n }。
AwardHowBugHunter = { $count ->
   *[other] 已提交 { $count } 份错误报告
}

# The profile as a book: its bookmarks.
BookTabOverview = 概览
BookTabDecks = 套牌
BookTabAwards = 成就
BookTabGames = 对局
BookTabLook = 外观

# Its headings.
BookThisSeason = 本赛季
BookInNumbers = 数据
BookRecordsHead = 纪录
BookNextDeck = 下一局的套牌
BookNew = 新消息
BookLastGames = 最近对局
BookNextUp = 接下来
BookBestDecks = 最佳套牌
BookYourSeasons = 赛季
BookHonoursHead = 赛季成就
BookEloCurve = 本赛季 Elo

# What stands under a number.
BookGamesPlayed = 对局
BookWins = 胜率
BookBestStreak = 最长连胜
PlayerCardAgainst = 与你交手
PlayerCardBook = 档案
PlayerCardStreak = { $n } 连胜
PlayerCardPlace = 第 { $n } 名，共 { $total } 人
PlayerCardFigures = { $games } 局 · { $wins } 胜 · 胜率 { $share }%
BookHighestElo = 最高 Elo
BookLargestGain = 最大涨幅
BookAisBeaten = 战胜的 AI
BookAgainstAis = 对阵 AI

# Its lines.
BookSince = { $year } 年{ $month }加入
BookStoryBegan = 这本书始于 { $year } 年{ $month }。
BookStoryGames =
    { $count ->
       *[other] 至今共 { $n } 局，胜率 { $share }。
    }
BookStoryRanked =
    { $count ->
       *[other] 至今共 { $n } 局排位对局，胜率 { $share }。
    }
BookPlacement = 定级 { $n } / 10
BookToTier = → { $tier }

# The ways on; a small sign follows them.
BookAll = 全部
BookAllOf = 全部 { $n }
BookChooseOther = 选择其他
BookGoOn = 继续
BookPlayNext = 选为下局使用
BookPlaysNext = 已选为下局使用
BookOpenDeck = 打开
BookEloOfLast = Elo，最近 { $n } 局
BookDeckElo = 套牌 Elo { $elo }
BookPosition = 联赛第 { $n } 名
BookCareer = 全部赛季：{ $record }
BookAiConquered = 已战胜：{ $names }
BookNoRanked = 还没有排位对局。
BookNoDeck = 还没有套牌。
BookOneDevice = 来自此设备上的对局。
BookGuestLine = 登录后，这本书会记下你的段位、套牌和成就。
BookSignIn = 登录

# One mark for a game won, lost and drawn.
BookMarkWon = 胜
BookMarkLost = 负
BookMarkDrawn = 平
BookLobby = 大厅
BookClose = 合上书

# The Games chapter. An opponent whose name is not told.
BookSomebody = 一名玩家
# Under a visitor's list.
BookOnlyRanked = 休闲对局和私人牌桌不在这本书里。
BookStoryBegins = 还没有对局。你的故事从第一局开始。
BookGamesFailed = 无法读取对局。
# Arguments: name
BookProfileOf = 打开{ $name }的书
BookClosed = 此个人资料未公开。
BookGamesClosed = 此个人资料不显示对局。
BookAwardsClosed = 此个人资料不显示成就。

BookShowCover = 在个人资料中显示
BookCoverScope = 其他人只能看到封面，无法查看套牌中的牌。
BookPreview = 预览其他人看到的个人资料
BookAgain = 重试
BookAgainstYou = 与你的对战
BookBestEver = 最高排名
BookLastPlayed = 最近对战
BookReadError = 此部分加载失败。
BookPlaces = 名次
BookNoRecording = 无录像
BookNoCovers = 没有公开的套牌。
BookNoPlace = 暂无排名。
