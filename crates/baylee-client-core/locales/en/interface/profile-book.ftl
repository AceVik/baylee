# The awards, named and explained as on the website (baylee-central,
# locales/<lang>/badges.ftl): one set of words for both.
AwardAdvent = Advent
AwardRecruiter = Recruiter
AwardBugHunter = Bug Hunter
# Arguments: count
AwardReports = { $count ->
    [one] { $count } report
   *[other] { $count } reports
}
AwardGroupRanked = Ranked
AwardGroupChallenges = Challenges
AwardGroupTower = Tower
AwardGroupAdvent = Advent
AwardGroupCommunity = Community
AwardOfDeck = Deck
# Arguments: earned, total
AwardOutOf = { $earned } of { $total }
# Arguments: metal, n
AwardNextStep = { $metal } at { $n }.
AwardTop = Highest tier.
AwardNotYet = Not earned yet.
# Arguments: format
AwardHowStanding = Rank in the running season, { $format }. Ten ranked games earn the first one.
# Arguments: format
AwardHowDeck = Rank of the best deck in the running season, { $format }. Ten ranked games with a deck earn its first one.
# Arguments: season, format
AwardHowPeak = Highest rank reached in { $season }, { $format }.
# Arguments: season, format
AwardHowFinish = Rank at the end of { $season }, { $format }.
# Stands for the name of a season the client does not know.
AwardEarlierSeason = an earlier season
# Arguments: n
AwardHowDaily = Daily tasks solved: { $n }.
# Arguments: n
AwardHowWeekly = Weekly tasks solved: { $n }.
# Arguments: n
AwardHowTactician = Tasks solved within the turn target: { $n }.
# Arguments: n
AwardHowFirst = Tasks solved at the first attempt, without a hint: { $n }.
# Arguments: n
AwardHowRegular = Weeks with a weekly task or three daily tasks solved: { $n }.
# Arguments: n
AwardHowEchoVictories = Duels won in Tower Echoes: { $n }.
# Arguments: n
AwardHowEchoAscents = Echoes runs with eight wins: { $n }.
# Arguments: n
AwardHowEchoFlawless = Echoes runs without a loss: { $n }.
# Arguments: n
AwardHowPathfinder = Tower floors climbed: { $n }.
# Arguments: n
AwardHowSummit = Weekly Towers climbed to the top: { $n }.
# Arguments: n
AwardHowUnbroken = Weekly Towers climbed without a loss: { $n }.
AwardHowAdvent = All 24 doors of an Advent calendar opened by 6 January.
# Arguments: n
AwardHowRecruiter = Friends who joined by a personal invitation: { $n }.
# Arguments: count
AwardHowBugHunter = { $count ->
    [one] { $count } bug report submitted
   *[other] { $count } bug reports submitted
}

# The profile as a book: its bookmarks.
BookTabOverview = Overview
BookTabDecks = Decks
BookTabAwards = Awards
BookTabGames = Games
BookTabLook = Look

# Its headings.
BookThisSeason = This season
BookInNumbers = In numbers
BookRecordsHead = Records
BookNextDeck = Deck for the next game
BookNew = New
BookLastGames = Last games
BookNextUp = Next
BookBestDecks = Best decks
BookYourSeasons = Seasons
BookHonoursHead = Honours of the season
BookEloCurve = Elo this season

# What stands under a number.
BookGamesPlayed = Games
BookWins = Wins
BookBestStreak = Best streak
PlayerCardAgainst = Against you
PlayerCardBook = Book
# Arguments: n
PlayerCardStreak = { $n } straight
# Arguments: n, total
PlayerCardPlace = Place { $n } of { $total }
# Arguments: games, wins, share
PlayerCardFigures = Games { $games } · Wins { $wins } · { $share }%
BookHighestElo = Highest Elo
BookLargestGain = Largest gain
BookAisBeaten = AIs beaten
BookAgainstAis = Against AIs

# Its lines.
# Arguments: month, year
BookSince = with us since { $month } { $year }
# The player's story under the name, in whole sentences: when the book was
# begun. The month is the calendar's short name, as in `BookSince`.
# Arguments: month, year
BookStoryBegan = This book was begun in { $month } { $year }.
# Its second sentence: the games played and the share of them won. `$count`
# picks the form, `$n` is the same number as it is written.
# Arguments: count, n, share
BookStoryGames =
    { $count ->
        [one] { $n } game has been played so far.
       *[other] { $n } games have been played so far, { $share } of them won.
    }
# The same sentence where only ranked games are counted: on a visit, or when
# the ranked record holds more games than this device has seen.
# Arguments: count, n, share
BookStoryRanked =
    { $count ->
        [one] { $n } ranked game has been played so far.
       *[other] { $n } ranked games have been played so far, { $share } of them won.
    }
# Arguments: n
BookPlacement = Placement { $n } of 10
# Arguments: tier
BookToTier = → { $tier }

# The ways on; a small sign follows them.
BookAll = all
# Arguments: n
BookAllOf = all { $n }
BookChooseOther = choose another
BookGoOn = go on
BookPlayNext = Choose for the next game
BookPlaysNext = Chosen for the next game
BookOpenDeck = open
# Arguments: n
BookEloOfLast = Elo, last { $n } games
# Arguments: elo
BookDeckElo = Deck Elo { $elo }
# Arguments: n
BookPosition = Place { $n } in the league
# Arguments: record
BookCareer = All seasons: { $record }
# Arguments: names
BookAiConquered = Beaten: { $names }
BookNoRanked = No ranked game yet.
BookNoDeck = No deck yet.
BookOneDevice = From games played on this device.
BookGuestLine = Sign in and this book keeps your rank, your decks and your awards.
BookSignIn = Sign in

# One mark for a game won, lost and drawn.
BookMarkWon = W
BookMarkLost = L
BookMarkDrawn = D
BookLobby = Lobby
BookClose = Close the book

# The Games chapter. An opponent whose name is not told.
BookSomebody = a player
# Under a visitor's list.
BookOnlyRanked = Casual and private tables are not in this book.
BookStoryBegins = No game yet. Your story starts with the first one.
BookGamesFailed = The games could not be read.
# Arguments: name
BookProfileOf = Open { $name }’s book
BookClosed = This profile is not public.
BookGamesClosed = No games are shown from this profile.
BookAwardsClosed = No awards are shown from this profile.

BookShowCover = Show on profile
BookCoverScope = Others can see the cover, never the cards in your deck.
BookPreview = Preview how others see you
BookAgain = Try again
BookAgainstYou = Against you
BookBestEver = Best place
BookLastPlayed = Last played
BookReadError = Couldn’t load this part.
BookPlaces = Placement
BookNoRecording = No recording
BookNoCovers = No public decks.
BookNoPlace = No placement yet.
