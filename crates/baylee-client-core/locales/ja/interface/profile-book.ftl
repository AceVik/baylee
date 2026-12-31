# The awards, named and explained as on the website (baylee-central,
# locales/<lang>/badges.ftl): one set of words for both.
AwardAdvent = アドベント
AwardRecruiter = リクルーター
AwardBugHunter = Bug Hunter
AwardReports = { $count ->
   *[other] { $count }件の報告
}
AwardGroupRanked = ランク戦
AwardGroupChallenges = チャレンジ
AwardGroupTower = タワー
AwardGroupAdvent = アドベント
AwardGroupCommunity = コミュニティ
AwardOfDeck = デッキ
AwardOutOf = { $total }個中{ $earned }個
AwardNextStep = { $n }で{ $metal }。
AwardTop = 最高ランクです。
AwardNotYet = まだ獲得していません。
AwardHowStanding = 今シーズンのランク（{ $format }）。ランク戦を10戦すると最初のランクが付きます。
AwardHowDeck = 今シーズンで最も高いデッキのランク（{ $format }）。同じデッキでランク戦を10戦すると最初のランクが付きます。
AwardHowPeak = { $season }で到達した最高ランク（{ $format }）。
AwardHowFinish = { $season }終了時のランク（{ $format }）。
# Stands for the name of a season the client does not know.
AwardEarlierSeason = 以前のシーズン
AwardHowDaily = クリアしたデイリー課題：{ $n }。
AwardHowWeekly = クリアしたウィークリー課題：{ $n }。
AwardHowTactician = 目標ターン数以内にクリアした課題：{ $n }。
AwardHowFirst = ヒントなし、最初の挑戦でクリアした課題：{ $n }。
AwardHowRegular = ウィークリー課題1つ、またはデイリー課題3つをクリアした週：{ $n }。
AwardHowEchoVictories = Tower Echoesで勝利した対戦：{ $n }。
AwardHowEchoAscents = 8勝したエコー遠征：{ $n }。
AwardHowEchoFlawless = 無敗のエコー遠征：{ $n }。
AwardHowPathfinder = 登ったタワーの階：{ $n }。
AwardHowSummit = 頂上まで登ったウィークリータワー：{ $n }。
AwardHowUnbroken = 無敗で登ったウィークリータワー：{ $n }。
AwardHowAdvent = アドベントカレンダーの24の扉を、1月6日までにすべて開く。
AwardHowRecruiter = 個人の招待で参加した友達：{ $n }。
AwardHowBugHunter = { $count ->
   *[other] バグ報告を{ $count }件送信
}

# The profile as a book: its bookmarks.
BookTabOverview = 概要
BookTabDecks = デッキ
BookTabAwards = 称号
BookTabGames = 対戦
BookTabLook = 外観

# Its headings.
BookThisSeason = 今シーズン
BookInNumbers = 数字で見る
BookRecordsHead = 記録
BookNextDeck = 次の対戦のデッキ
BookNew = お知らせ
BookLastGames = 最近の対戦
BookNextUp = 次の目標
BookBestDecks = 最高のデッキ
BookYourSeasons = シーズン
BookHonoursHead = シーズンの称号
BookEloCurve = 今シーズンのElo

# What stands under a number.
BookGamesPlayed = 対戦数
BookWins = 勝率
BookBestStreak = 最多連勝
PlayerCardAgainst = 対戦成績
PlayerCardBook = ブック
PlayerCardStreak = { $n } 連勝
PlayerCardPlace = { $total } 人中 { $n } 位
PlayerCardFigures = { $games }戦 · { $wins }勝 · 勝率{ $share }%
BookHighestElo = 最高Elo
BookLargestGain = 最大上昇
BookAisBeaten = 倒したAI
BookAgainstAis = 対AI戦

# Its lines.
BookSince = { $year }年{ $month }から参加
BookStoryBegan = この本は{ $year }年{ $month }に始まりました。
BookStoryGames =
    { $count ->
       *[other] これまでに{ $n }戦、勝率は{ $share }。
    }
BookStoryRanked =
    { $count ->
       *[other] ランク戦はこれまでに{ $n }戦、勝率は{ $share }。
    }
BookPlacement = 配置戦 { $n } / 10
BookToTier = → { $tier }

# The ways on; a small sign follows them.
BookAll = すべて
BookAllOf = 全{ $n }件
BookChooseOther = ほかを選ぶ
BookGoOn = 続ける
BookPlayNext = 次の対戦で使う
BookPlaysNext = 次の対戦で使用
BookOpenDeck = 開く
BookEloOfLast = Elo、直近{ $n }戦
BookDeckElo = デッキElo { $elo }
BookPosition = リーグ{ $n }位
BookCareer = 全シーズン：{ $record }
BookAiConquered = 撃破：{ $names }
BookNoRanked = まだランク戦がありません。
BookNoDeck = まだデッキがありません。
BookOneDevice = この端末で行った対戦から。
BookGuestLine = サインインすると、この本にランク、デッキ、称号が記録されます。
BookSignIn = サインイン

# One mark for a game won, lost and drawn.
BookMarkWon = 勝
BookMarkLost = 敗
BookMarkDrawn = 分
BookLobby = ロビー
BookClose = 本を閉じる

# The Games chapter. An opponent whose name is not told.
BookSomebody = プレイヤー
# Under a visitor's list.
BookOnlyRanked = カジュアルと非公開の卓はこの本に載りません。
BookStoryBegins = まだ対戦がありません。最初の一戦から物語が始まります。
BookGamesFailed = 対戦を読み込めませんでした。
# Arguments: name
BookProfileOf = { $name }の本を開く
BookClosed = このプロフィールは公開されていません。
BookGamesClosed = このプロフィールの対戦は公開されていません。
BookAwardsClosed = このプロフィールの称号は公開されていません。

BookShowCover = プロフィールに表示
BookCoverScope = 他の人に見えるのは表紙だけで、デッキの中身は公開されません。
BookPreview = 他の人からの見え方を確認
BookAgain = 再試行
BookAgainstYou = あなたとの対戦
BookBestEver = 最高順位
BookLastPlayed = 最後の対戦
BookReadError = 読み込めませんでした。
BookPlaces = 順位
BookNoRecording = 記録なし
BookNoCovers = 公開中のデッキはありません。
BookNoPlace = まだ順位はありません。
