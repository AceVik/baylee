# The awards, named and explained as on the website (baylee-central,
# locales/<lang>/badges.ftl): one set of words for both.
AwardAdvent = Advento
AwardRecruiter = Recrutador
AwardBugHunter = Bug Hunter
AwardReports = { $count ->
    [one] { $count } relatório
   *[other] { $count } relatórios
}
AwardGroupRanked = Ranqueada
AwardGroupChallenges = Desafios
AwardGroupTower = Torre
AwardGroupAdvent = Advento
AwardGroupCommunity = Comunidade
AwardOfDeck = Deck
AwardOutOf = { $earned } de { $total }
AwardNextStep = { $metal } com { $n }.
AwardTop = Nível mais alto.
AwardNotYet = Ainda não conquistado.
AwardHowStanding = Classificação na temporada atual, { $format }. Dez partidas ranqueadas rendem a primeira.
AwardHowDeck = Classificação do melhor deck na temporada atual, { $format }. Dez partidas ranqueadas com um deck rendem a primeira.
AwardHowPeak = Classificação mais alta alcançada em { $season }, { $format }.
AwardHowFinish = Classificação no fim de { $season }, { $format }.
# Stands for the name of a season the client does not know.
AwardEarlierSeason = uma temporada anterior
AwardHowDaily = Tarefas diárias resolvidas: { $n }.
AwardHowWeekly = Tarefas semanais resolvidas: { $n }.
AwardHowTactician = Tarefas resolvidas dentro da meta de turnos: { $n }.
AwardHowFirst = Tarefas resolvidas na primeira tentativa, sem dicas: { $n }.
AwardHowRegular = Semanas com uma tarefa semanal ou três diárias resolvidas: { $n }.
AwardHowEchoVictories = Duelos vencidos em Ecos da Torre: { $n }.
AwardHowEchoAscents = Expedições de Ecos com oito vitórias: { $n }.
AwardHowEchoFlawless = Expedições de Ecos sem derrota: { $n }.
AwardHowPathfinder = Andares da Torre escalados: { $n }.
AwardHowSummit = Torres semanais escaladas até o topo: { $n }.
AwardHowUnbroken = Torres semanais escaladas sem derrota: { $n }.
AwardHowAdvent = As 24 portas de um calendário do Advento abertas até 6 de janeiro.
AwardHowRecruiter = Amigos que entraram por um convite pessoal: { $n }.
AwardHowBugHunter = { $count ->
    [one] { $count } relatório de erro enviado
   *[other] { $count } relatórios de erro enviados
}

# The profile as a book: its bookmarks.
BookTabOverview = Visão geral
BookTabDecks = Decks
BookTabAwards = Conquistas
BookTabGames = Partidas
BookTabLook = Aparência

# Its headings.
BookThisSeason = Esta temporada
BookInNumbers = Em números
BookRecordsHead = Recordes
BookNextDeck = Deck da próxima partida
BookNew = Novidades
BookLastGames = Últimas partidas
BookNextUp = A seguir
BookBestDecks = Melhores decks
BookYourSeasons = Temporadas
BookHonoursHead = Conquistas da temporada
BookEloCurve = Elo nesta temporada

# What stands under a number.
BookGamesPlayed = Partidas
BookWins = Vitórias
BookBestStreak = Melhor sequência
PlayerCardAgainst = Contra você
PlayerCardBook = Livro
PlayerCardStreak = { $n } seguidas
PlayerCardPlace = Posição { $n } de { $total }
PlayerCardFigures = Partidas { $games } · Vitórias { $wins } · { $share }%
BookHighestElo = Maior Elo
BookLargestGain = Maior ganho
BookAisBeaten = IAs vencidas
BookAgainstAis = Contra IAs

# Its lines.
BookSince = conosco desde { $month } de { $year }
BookStoryBegan = Este livro começou em { $month } de { $year }.
BookStoryGames =
    { $count ->
        [one] Até agora, { $n } partida jogada.
       *[other] Até agora, { $n } partidas jogadas, { $share } delas vencidas.
    }
BookStoryRanked =
    { $count ->
        [one] Até agora, { $n } partida ranqueada jogada.
       *[other] Até agora, { $n } partidas ranqueadas jogadas, { $share } delas vencidas.
    }
BookPlacement = Classificatória { $n } de 10
BookToTier = → { $tier }

# The ways on; a small sign follows them.
BookAll = todos
BookAllOf = todas as { $n }
BookChooseOther = escolher outro
BookGoOn = continuar
BookPlayNext = Escolher para a próxima partida
BookPlaysNext = Escolhido para a próxima partida
BookOpenDeck = abrir
BookEloOfLast = Elo, últimas { $n } partidas
BookDeckElo = Elo do deck { $elo }
BookPosition = Posição { $n } na liga
BookCareer = Todas as temporadas: { $record }
BookAiConquered = Vencidas: { $names }
BookNoRanked = Nenhuma partida ranqueada ainda.
BookNoDeck = Nenhum deck ainda.
BookOneDevice = De partidas jogadas neste dispositivo.
BookGuestLine = Entre e este livro guarda seu ranque, seus decks e suas conquistas.
BookSignIn = Entrar

# One mark for a game won, lost and drawn.
BookMarkWon = V
BookMarkLost = D
BookMarkDrawn = E
BookLobby = Lobby
BookClose = Fechar o livro

# The Games chapter. An opponent whose name is not told.
BookSomebody = um jogador
# Under a visitor's list.
BookOnlyRanked = Mesas casuais e privadas não estão neste livro.
BookStoryBegins = Nenhuma partida ainda. Sua história começa com a primeira.
BookGamesFailed = Não foi possível ler as partidas.
# Arguments: name
BookProfileOf = Abrir o livro de { $name }
BookClosed = Este perfil não é público.
BookGamesClosed = Este perfil não mostra partidas.
BookAwardsClosed = Este perfil não mostra conquistas.

BookShowCover = Mostrar no perfil
BookCoverScope = Os outros veem a capa, nunca as cartas do deck.
BookPreview = Veja como os outros veem você
BookAgain = Tentar de novo
BookAgainstYou = Contra você
BookBestEver = Melhor posição
BookLastPlayed = Última partida
BookReadError = Não foi possível carregar esta parte.
BookPlaces = Classificação
BookNoRecording = Sem gravação
BookNoCovers = Nenhum deck público.
BookNoPlace = Ainda sem classificação.
