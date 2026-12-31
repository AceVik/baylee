# The awards, named and explained as on the website (baylee-central,
# locales/<lang>/badges.ftl): one set of words for both.
AwardAdvent = Avvento
AwardRecruiter = Reclutatore
AwardBugHunter = Bug Hunter
AwardReports = { $count ->
    [one] { $count } segnalazione
   *[other] { $count } segnalazioni
}
AwardGroupRanked = Classificata
AwardGroupChallenges = Sfide
AwardGroupTower = Torre
AwardGroupAdvent = Avvento
AwardGroupCommunity = Comunità
AwardOfDeck = Mazzo
AwardOutOf = { $earned } su { $total }
AwardNextStep = { $metal } a { $n }.
AwardTop = Livello più alto.
AwardNotYet = Non ancora ottenuto.
AwardHowStanding = Grado nella stagione in corso, { $format }. Dieci partite classificate danno il primo.
AwardHowDeck = Grado del miglior mazzo nella stagione in corso, { $format }. Dieci partite classificate con un mazzo danno il primo.
AwardHowPeak = Grado più alto raggiunto in { $season }, { $format }.
AwardHowFinish = Grado alla fine di { $season }, { $format }.
# Stands for the name of a season the client does not know.
AwardEarlierSeason = una stagione precedente
AwardHowDaily = Sfide giornaliere risolte: { $n }.
AwardHowWeekly = Sfide settimanali risolte: { $n }.
AwardHowTactician = Sfide risolte entro l’obiettivo di turni: { $n }.
AwardHowFirst = Sfide risolte al primo tentativo e senza suggerimenti: { $n }.
AwardHowRegular = Settimane con una sfida settimanale o tre giornaliere risolte: { $n }.
AwardHowEchoVictories = Duelli vinti negli Echi della Torre: { $n }.
AwardHowEchoAscents = Spedizioni degli Echi con otto vittorie: { $n }.
AwardHowEchoFlawless = Spedizioni degli Echi senza sconfitte: { $n }.
AwardHowPathfinder = Piani della Torre scalati: { $n }.
AwardHowSummit = Torri settimanali scalate fino in cima: { $n }.
AwardHowUnbroken = Torri settimanali scalate senza sconfitte: { $n }.
AwardHowAdvent = Tutte le 24 porte di un calendario dell’Avvento aperte entro il 6 gennaio.
AwardHowRecruiter = Amici arrivati con un invito personale: { $n }.
AwardHowBugHunter = { $count ->
    [one] { $count } segnalazione di bug inviata
   *[other] { $count } segnalazioni di bug inviate
}

# The profile as a book: its bookmarks.
BookTabOverview = Panoramica
BookTabDecks = Mazzi
BookTabAwards = Riconoscimenti
BookTabGames = Partite
BookTabLook = Aspetto

# Its headings.
BookThisSeason = Questa stagione
BookInNumbers = In numeri
BookRecordsHead = Record
BookNextDeck = Mazzo per la prossima partita
BookNew = Novità
BookLastGames = Ultime partite
BookNextUp = Prossimi
BookBestDecks = Mazzi migliori
BookYourSeasons = Stagioni
BookHonoursHead = Riconoscimenti della stagione
BookEloCurve = Elo di questa stagione

# What stands under a number.
BookGamesPlayed = Partite
BookWins = Vittorie
BookBestStreak = Serie migliore
PlayerCardAgainst = Contro di te
PlayerCardBook = Libro
PlayerCardStreak = { $n } di fila
PlayerCardPlace = Posizione { $n } su { $total }
PlayerCardFigures = Partite { $games } · Vittorie { $wins } · { $share }%
BookHighestElo = Elo più alto
BookLargestGain = Salto maggiore
BookAisBeaten = IA battute
BookAgainstAis = Contro le IA

# Its lines.
BookSince = con noi da { $month } { $year }
BookStoryBegan = Questo libro è con noi da { $month } { $year }.
BookStoryGames =
    { $count ->
        [one] Finora { $n } partita giocata.
       *[other] Finora { $n } partite giocate, { $share } delle quali vinte.
    }
BookStoryRanked =
    { $count ->
        [one] Finora { $n } partita classificata giocata.
       *[other] Finora { $n } partite classificate giocate, { $share } delle quali vinte.
    }
BookPlacement = Piazzamento { $n } di 10
BookToTier = → { $tier }

# The ways on; a small sign follows them.
BookAll = tutti
BookAllOf = tutti e { $n }
BookChooseOther = scegline un altro
BookGoOn = continua
BookPlayNext = Scegli per la prossima partita
BookPlaysNext = Scelto per la prossima partita
BookOpenDeck = apri
BookEloOfLast = Elo, ultime { $n } partite
BookDeckElo = Elo del mazzo { $elo }
BookPosition = Posto { $n } nella lega
BookCareer = Tutte le stagioni: { $record }
BookAiConquered = Battute: { $names }
BookNoRanked = Ancora nessuna partita classificata.
BookNoDeck = Ancora nessun mazzo.
BookOneDevice = Dalle partite giocate su questo dispositivo.
BookGuestLine = Accedi e questo libro terrà il tuo grado, i tuoi mazzi e i tuoi riconoscimenti.
BookSignIn = Accedi

# One mark for a game won, lost and drawn.
BookMarkWon = V
BookMarkLost = S
BookMarkDrawn = P
BookLobby = Lobby
BookClose = Chiudi il libro

# The Games chapter. An opponent whose name is not told.
BookSomebody = un giocatore
# Under a visitor's list.
BookOnlyRanked = I tavoli liberi e privati non sono in questo libro.
BookStoryBegins = Ancora nessuna partita. La tua storia comincia con la prima.
BookGamesFailed = Non è stato possibile leggere le partite.
# Arguments: name
BookProfileOf = Apri il libro di { $name }
BookClosed = Questo profilo non è pubblico.
BookGamesClosed = Questo profilo non mostra partite.
BookAwardsClosed = Questo profilo non mostra riconoscimenti.

BookShowCover = Mostra nel profilo
BookCoverScope = Gli altri vedono la copertina, mai le carte del mazzo.
BookPreview = Anteprima del profilo pubblico
BookAgain = Riprova
BookAgainstYou = Contro di te
BookBestEver = Miglior piazzamento
BookLastPlayed = Ultima partita
BookReadError = Impossibile caricare questa parte.
BookPlaces = Piazzamento
BookNoRecording = Nessuna registrazione
BookNoCovers = Nessun mazzo pubblico.
BookNoPlace = Ancora senza piazzamento.
