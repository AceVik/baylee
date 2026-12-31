RankPromotionDivision = Division promotion
RankPromotionLeague = League promotion
RankPromotionElite = Elite rank earned
RankDemotionDivision = Division demotion
RankDemotionLeague = League demotion
RankedPlayerProfile = Player profile
# Central's competitive one-on-one ladders.
RankedTitle = Ranked play
RankedModeEntry = Play a 1v1 match for player and deck Elo.
RankedBoard = Leaderboards
RankedStandings = Standings
RankedStandingOpenProfile = Press to open the full profile
RankedBoardLoading = Updating…
# Arguments: league
RankedLeagueSelection = League: { $league }
RankedQueue = Find a ranked opponent
RankedPlayers = Players
RankedDecks = Decks
RankedAllDivisions = All divisions
RankedChosenDeck = Your deck
RankedStart = Find opponent
RankedCancel = Leave queue
RankedDeclineMatch = Decline this match
RankedRestore = Restore deck
RankedSignIn = Sign in with Baylee Central to enter the ranked queue.
RankedBoardEmpty = No standings in this group yet.
RankedBoardFailed = Central could not refresh this leaderboard. Try Refresh.
RankedNoPage = No further page available
RankedUnnamed = Unnamed player
RankedNoDeck = Save a legal deck in this format in your deck library.
RankedJoining = Confirming your deck with Central…
RankedRecover = Select the deck you originally queued with to reclaim your seat.
RankedServiceError = Could not reach the ranked service. Retry when the connection returns.
RankedBusy = The ranked service is busy. Try again shortly.
RankedRejected = Central could not accept this request. Check your deck and try again.
# An administrator of Baylee Central excluded this player from ranked matches.
# Arguments: day
RankedBarred = You are excluded from ranked matches until { $day }.
# Arguments: reason
RankedBarredWhy = Reason: { $reason }
RankedDeckChanged = Your deck or queue entry changed. Refresh and select your deck again.
RankedTerms = Accept the current Central terms to play ranked.
RankedUpdate = Update your client to play ranked.
RankedWon = Victory
RankedLost = Defeat
RankedDrawn = Draw
RankedPlacementHelp = Complete 10 placement games to earn your first league. Each format tracks you and each deck separately.
RankedUnranked = Unranked
RankedPaper = Paper
RankedWood = Wood
RankedIron = Iron
RankedBronze = Bronze
RankedSilver = Silver
RankedGold = Gold
RankedPlatinum = Platinum
RankedDiamond = Diamond
RankedMaster = Master
RankedGrandmaster = Grandmaster
RankedChampion = Champion
# Arguments: elapsed
RankedElapsed = Waiting { $elapsed }
# Arguments: format
RankedSearching = Searching for a { $format } opponent
# Arguments: format
RankedSearchTitle = Searching · { $format }
RankedSearchNear = Similar skill rating
RankedSearchWidening = Wider skill range
RankedSearchOpen = Open matchmaking
RankedFillAny = All AIs
# Arguments: format
RankedAssigned = { $format } opponent found. Connecting to the match…
RankedOpponentWaiting = Your ranked opponent is ready. Return to the lobby to play.
RankedHostHold = Connecting to the verified match host… Your clock may still be running.
RankedReviewHold = The match hosts disagree on the last move. The match ends unrated within five minutes.
RankedVerifierHold = The match is paused while Central restores its hosts. If that takes five minutes, it ends unrated.
RankedSeatsHold = Waiting for both players to reach the table. Decision clocks start together.
RankedSeatReleased = Central has released this ranked seat. Your home lobby is open.
RankedCommandHold = Confirming your move with the match hosts…
RankedNewHostTerms = The match has moved to another verified host. Review its terms to resume your seat.
RankedHostsTitle = Hosts for this ranked match
RankedHostsPurpose = Both players choose whether to share their playable deck and private moves with the operators below. Central relays your connection to the game host. A verifier, when listed, independently checks each move and may take over. Your home lobby stays connected. Declining releases the match without an Elo change.
RankedHostPlayerFacing = Game host
RankedHostVerifier = Verifier and backup host
RankedSingleHost = One verified host is available for this match. Independent verification and host failover are unavailable.
RankedHostsApprove = Allow these hosts for this match
RankedHostsWaiting = Waiting for the other player to approve the match hosts.
RankedClockExpired = The reconnect window has ended. Waiting for Central to resolve the match.
# Arguments: format, result, delta, elo
RankedReceipt = { $format } · { $result } · { $delta } Elo ({ $elo })
# Arguments: wins, losses, draws
RankedRecord = { $wins } W · { $losses } L · { $draws } D

# The ranked desk's figures: the season's share of games won.
RankedStatWinRate = Win rate

# The ranked desk's figures: games played this season.
RankedStatSeason = Season games

# The ranked desk's figures: games played over every season.
RankedStatCareer = All games
# Arguments: elo
RankedElo = { $elo } Elo
# Arguments: number
RankedPage = Page { $number }
# Arguments: number
RankedPlacements = { $number }/10 placements
# Arguments: format
RankedPublicHelp = In { $format }, your player and deck standings are public. Other players and spectators cannot inspect the submitted deck list. Once play starts, your opponent sees your deck’s name and record.
# Arguments: delta, elo, rank
RankedDeckResult = Deck · { $delta } Elo ({ $elo }) · { $rank }
RankedDeckNoGain = Both decks and both players were rated. As the clear favourite, your deck gained less than half a point, rounded to 0.
# The result sheet, when Central released the match without a rating.
RankedResultVoid = This game was not rated
# The result sheet, when no rating has come after a while; one can still follow.
RankedResultLate = Rating not confirmed yet
RankedResume = Return to ranked match
RankedSeasons = Seasons
RankedCurrentSeason = Current season
RankedPreview = Preview deck Elo
RankedPreviewRefresh = Refresh deck Elo
RankedPreviewDisclosure = To calculate the preview, Central receives hashed card identifiers and copy counts from this deck and sideboard.
RankedPreviewFailed = The preview could not be loaded. Try again.
RankedPreviewNew = This deck starts with a new rating.
RankedPreviewRecorded = This exact deck version keeps its recorded rating.
# Arguments: changed, compared, loss
RankedPreviewInherited = { $changed } of { $compared } copies changed · edit deduction { $loss } Elo

# The ranked desk's choice of whom a search accepts
# (docs/history/2026-12-30-proposals/ai-players.md).
RankedOpponents = Opponents
# The choice that keeps AI players out of a search.
RankedOpponentsPeople = Humans only
# The choice that lets the house AI and Baylee AI fill a search.
RankedOpponentsLocal = Local AIs
# The choice that also lets language models fill a search.
RankedOpponentsAny = Humans and all AIs
RankedOpponentsPeopleHelp = You wait for a person, however long it takes.
RankedOpponentsLocalHelp = If nobody comes, the house AI or Baylee AI plays you. Your moves stay on Baylee's servers.
RankedOpponentsAnyHelp = If nobody comes, AIs and language models may play you too. A language model's provider receives this game's moves. If the model notices a fault of the program, it reports it, without your name.
# Under the choice before a person has made it.
RankedOpponentsUnset = Choose who may play you. Nothing is chosen until you do.
# The sheet the first search opens.
RankedOpponentsQuestion = Who may play you?
RankedOpponentsIntro = When no person is found for a while, an AI player can take the other seat. AI players are always marked as AI. You can change this beside the search at any time, even while searching.
# The sheet's answer: remember the choice and search.
RankedOpponentsSearch = Search
# Why Leave queue is grey while Central answers it.
RankedLeaving = Leaving the queue…
# The fill-in countdown on a waiting search.
# Arguments: time
RankedFillIn = AI opponent in { $time }
# Before the badge of the opponent a match found.
RankedOpponent = Opponent
# Before the badge of the opponent on a result card.
RankedAgainst = Against
# The ladder's groups: people and AI players together.
RankedBoardEveryone = Everyone
# The ladder's groups: people only.
RankedBoardPeople = People
# The ladder's groups: AI players only.
RankedBoardAi = AIs
RankedBoardEmptyAi = No AI player stands in this group yet.
# Switch label on the Ranked desk: only match against human players.
RankedHumanOnly = Human players only
# Compact current page out of total or discovered pages on the Ranked ladder.
# Arguments: page, total
RankedPageOf = Page { $page } / { $total }
# Quick-jump button on the Ranked ladder to locate the signed-in player.
RankedJumpToSelf = To me
# Tooltip for the quick-jump button on the Ranked ladder.
# Arguments: rank
RankedJumpToSelfHint = Jump to your rank ({ $rank })
# Pagination tooltip: jump to the first page of standings.
RankedFirstPage = First page
# Pagination tooltip: go to the previous page of standings.
RankedPrevPage = Previous page
# Pagination tooltip: go to the next page of standings.
RankedNextPage = Next page
# Pagination tooltip: jump to the last page of standings.
RankedLastPage = Last page
# On a result card, a first win against that AI.
RankedFirstWin = First win against this AI
