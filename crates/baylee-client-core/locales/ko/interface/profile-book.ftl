# The awards, named and explained as on the website (baylee-central,
# locales/<lang>/badges.ftl): one set of words for both.
AwardAdvent = 어드벤트
AwardRecruiter = 리크루터
AwardBugHunter = Bug Hunter
AwardReports = { $count ->
   *[other] 보고서 { $count }건
}
AwardGroupRanked = 랭크
AwardGroupChallenges = 과제
AwardGroupTower = 탑
AwardGroupAdvent = 어드벤트
AwardGroupCommunity = 커뮤니티
AwardOfDeck = 덱
AwardOutOf = { $total }개 중 { $earned }개
AwardNextStep = { $n }에서 { $metal }.
AwardTop = 최고 등급이에요.
AwardNotYet = 아직 받지 못했어요.
AwardHowStanding = 진행 중인 시즌의 랭크, { $format }. 랭크 경기 10판을 치르면 첫 랭크를 받아요.
AwardHowDeck = 진행 중인 시즌에서 가장 높은 덱의 랭크, { $format }. 한 덱으로 랭크 경기 10판을 치르면 첫 랭크를 받아요.
AwardHowPeak = { $season }에 도달한 최고 랭크, { $format }.
AwardHowFinish = { $season } 종료 시 랭크, { $format }.
# Stands for the name of a season the client does not know.
AwardEarlierSeason = 이전 시즌
AwardHowDaily = 해결한 일일 과제: { $n }.
AwardHowWeekly = 해결한 주간 과제: { $n }.
AwardHowTactician = 목표 턴 안에 해결한 과제: { $n }.
AwardHowFirst = 힌트 없이 첫 시도에 해결한 과제: { $n }.
AwardHowRegular = 주간 과제 1개나 일일 과제 3개를 해결한 주: { $n }.
AwardHowEchoVictories = Tower Echoes에서 이긴 대결: { $n }.
AwardHowEchoAscents = 8승을 거둔 메아리 탐험: { $n }.
AwardHowEchoFlawless = 패배 없는 메아리 탐험: { $n }.
AwardHowPathfinder = 오른 탑의 층: { $n }.
AwardHowSummit = 정상까지 오른 주간 탑: { $n }.
AwardHowUnbroken = 패배 없이 오른 주간 탑: { $n }.
AwardHowAdvent = 1월 6일까지 어드벤트 달력의 문 24개를 모두 여세요.
AwardHowRecruiter = 개인 초대로 가입한 친구: { $n }.
AwardHowBugHunter = { $count ->
   *[other] 버그 보고서 { $count }건 제출
}

# The profile as a book: its bookmarks.
BookTabOverview = 개요
BookTabDecks = 덱
BookTabAwards = 업적
BookTabGames = 게임
BookTabLook = 꾸미기

# Its headings.
BookThisSeason = 이번 시즌
BookInNumbers = 숫자로 보기
BookRecordsHead = 기록
BookNextDeck = 다음 게임의 덱
BookNew = 새 소식
BookLastGames = 최근 게임
BookNextUp = 다음 목표
BookBestDecks = 최고의 덱
BookYourSeasons = 시즌
BookHonoursHead = 시즌 업적
BookEloCurve = 이번 시즌 Elo

# What stands under a number.
BookGamesPlayed = 게임
BookWins = 승률
BookBestStreak = 최고 연승
PlayerCardAgainst = 나와의 전적
PlayerCardBook = 책
PlayerCardStreak = { $n }연승
PlayerCardPlace = { $total }명 중 { $n }위
PlayerCardFigures = { $games }전 · { $wins }승 · 승률 { $share }%
BookHighestElo = 최고 Elo
BookLargestGain = 최대 상승
BookAisBeaten = 이긴 AI
BookAgainstAis = AI 상대

# Its lines.
BookSince = { $year }년 { $month }부터 함께
BookStoryBegan = 이 책은 { $year }년 { $month }에 시작되었습니다.
BookStoryGames =
    { $count ->
       *[other] 지금까지 { $n }판, 승률 { $share }.
    }
BookStoryRanked =
    { $count ->
       *[other] 지금까지 랭크 게임 { $n }판, 승률 { $share }.
    }
BookPlacement = 배치 { $n } / 10
BookToTier = → { $tier }

# The ways on; a small sign follows them.
BookAll = 전체
BookAllOf = 전체 { $n }
BookChooseOther = 다른 덱 고르기
BookGoOn = 계속하기
BookPlayNext = 다음 게임에 사용
BookPlaysNext = 다음 게임에 선택됨
BookOpenDeck = 열기
BookEloOfLast = Elo, 최근 { $n }게임
BookDeckElo = 덱 Elo { $elo }
BookPosition = 리그 { $n }위
BookCareer = 모든 시즌: { $record }
BookAiConquered = 승리: { $names }
BookNoRanked = 아직 랭크 게임이 없습니다.
BookNoDeck = 아직 덱이 없습니다.
BookOneDevice = 이 기기에서 한 게임 기준.
BookGuestLine = 로그인하면 이 책에 랭크, 덱, 업적이 기록됩니다.
BookSignIn = 로그인

# One mark for a game won, lost and drawn.
BookMarkWon = 승
BookMarkLost = 패
BookMarkDrawn = 무
BookLobby = 로비
BookClose = 책 닫기

# The Games chapter. An opponent whose name is not told.
BookSomebody = 플레이어
# Under a visitor's list.
BookOnlyRanked = 캐주얼 테이블과 비공개 테이블은 이 책에 없습니다.
BookStoryBegins = 아직 게임이 없습니다. 첫 게임부터 이야기가 시작됩니다.
BookGamesFailed = 게임을 읽지 못했습니다.
# Arguments: name
BookProfileOf = { $name }의 책 열기
BookClosed = 공개되지 않은 프로필입니다.
BookGamesClosed = 이 프로필의 게임은 공개되지 않습니다.
BookAwardsClosed = 이 프로필의 업적은 공개되지 않습니다.

BookShowCover = 프로필에 표시
BookCoverScope = 다른 사람에게는 표지만 보이며 덱의 카드는 공개되지 않습니다.
BookPreview = 다른 사람에게 보이는 내 프로필
BookAgain = 다시 시도
BookAgainstYou = 나와의 전적
BookBestEver = 최고 순위
BookLastPlayed = 마지막 플레이
BookReadError = 이 부분을 불러오지 못했습니다.
BookPlaces = 순위
BookNoRecording = 녹화 없음
BookNoCovers = 공개된 덱이 없습니다.
BookNoPlace = 아직 순위가 없습니다.
