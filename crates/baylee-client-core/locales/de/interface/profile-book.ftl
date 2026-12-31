# The awards, named and explained as on the website (baylee-central,
# locales/<lang>/badges.ftl): one set of words for both.
AwardAdvent = Advent
AwardRecruiter = Freundeswerber
AwardBugHunter = Bug Hunter
AwardReports = { $count ->
    [one] { $count } Bericht
   *[other] { $count } Berichte
}
AwardGroupRanked = Rangliste
AwardGroupChallenges = Aufgaben
AwardGroupTower = Turm
AwardGroupAdvent = Advent
AwardGroupCommunity = Gemeinschaft
AwardOfDeck = Deck
AwardOutOf = { $earned } von { $total }
AwardNextStep = { $metal } bei { $n }.
AwardTop = Höchste Stufe.
AwardNotYet = Noch nicht verdient.
AwardHowStanding = Rang in der laufenden Saison, { $format }. Zehn Ranglistenspiele bringen den ersten.
AwardHowDeck = Rang des besten Decks der laufenden Saison, { $format }. Zehn Ranglistenspiele mit einem Deck bringen den ersten.
AwardHowPeak = Höchster Rang in { $season }, { $format }.
AwardHowFinish = Rang am Ende von { $season }, { $format }.
# Stands for the name of a season the client does not know.
AwardEarlierSeason = einer früheren Saison
AwardHowDaily = Tagesaufgaben gelöst: { $n }.
AwardHowWeekly = Wochenaufgaben gelöst: { $n }.
AwardHowTactician = Aufgaben im Zugziel gelöst: { $n }.
AwardHowFirst = Aufgaben im ersten Versuch und ohne Hinweis gelöst: { $n }.
AwardHowRegular = Wochen mit einer gelösten Wochenaufgabe oder drei Tagesaufgaben: { $n }.
AwardHowEchoVictories = Duelle in den Turm-Echos gewonnen: { $n }.
AwardHowEchoAscents = Echo-Läufe mit acht Siegen: { $n }.
AwardHowEchoFlawless = Echo-Läufe ohne Niederlage: { $n }.
AwardHowPathfinder = Turmetagen erklommen: { $n }.
AwardHowSummit = Wochentürme bis zur Spitze erklommen: { $n }.
AwardHowUnbroken = Wochentürme ohne Niederlage erklommen: { $n }.
AwardHowAdvent = Alle 24 Türchen eines Adventskalenders bis zum 6. Januar geöffnet.
AwardHowRecruiter = Freunde, die einer persönlichen Einladung gefolgt sind: { $n }.
AwardHowBugHunter = { $count ->
    [one] { $count } Fehlerbericht eingereicht
   *[other] { $count } Fehlerberichte eingereicht
}

# The profile as a book: its bookmarks.
BookTabOverview = Übersicht
BookTabDecks = Decks
BookTabAwards = Auszeichnungen
BookTabGames = Partien
BookTabLook = Aussehen

# Its headings.
BookThisSeason = Diese Saison
BookInNumbers = In Zahlen
BookRecordsHead = Rekorde
BookNextDeck = Deck für die nächste Partie
BookNew = Neu
BookLastGames = Letzte Partien
BookNextUp = Als Nächstes
BookBestDecks = Beste Decks
BookYourSeasons = Saisons
BookHonoursHead = Auszeichnungen der Saison
BookEloCurve = Elo in dieser Saison

# What stands under a number.
BookGamesPlayed = Partien
BookWins = Siege
BookBestStreak = Beste Serie
PlayerCardAgainst = Gegen dich
PlayerCardBook = Buch
PlayerCardStreak = { $n } in Folge
PlayerCardPlace = Platz { $n } von { $total }
PlayerCardFigures = Partien { $games } · Siege { $wins } · { $share }%
BookHighestElo = Höchstes Elo
BookLargestGain = Größter Sprung
BookAisBeaten = KIs bezwungen
BookAgainstAis = Gegen KIs

# Its lines.
BookSince = dabei seit { $month } { $year }
BookStoryBegan = Dieses Buch wurde im { $month } { $year } begonnen.
BookStoryGames =
    { $count ->
        [one] Bisher wurde { $n } Partie gespielt.
       *[other] Bisher wurden { $n } Partien gespielt, { $share } davon gewonnen.
    }
BookStoryRanked =
    { $count ->
        [one] Bisher wurde { $n } gewertete Partie gespielt.
       *[other] Bisher wurden { $n } gewertete Partien gespielt, { $share } davon gewonnen.
    }
BookPlacement = Platzierung { $n } von 10
BookToTier = → { $tier }

# The ways on; a small sign follows them.
BookAll = alle
BookAllOf = alle { $n }
BookChooseOther = anderes wählen
BookGoOn = weiter
BookPlayNext = Für die nächste Partie wählen
BookPlaysNext = Für die nächste Partie gewählt
BookOpenDeck = öffnen
BookEloOfLast = Elo, letzte { $n } Partien
BookDeckElo = Deck-Elo { $elo }
BookPosition = Platz { $n } in der Liga
BookCareer = Alle Saisons: { $record }
BookAiConquered = Bezwungen: { $names }
BookNoRanked = Noch keine gewertete Partie.
BookNoDeck = Noch kein Deck.
BookOneDevice = Aus Partien, die auf diesem Gerät gespielt wurden.
BookGuestLine = Melde dich an, und dieses Buch führt deinen Rang, deine Decks und deine Auszeichnungen.
BookSignIn = Anmelden

# One mark for a game won, lost and drawn.
BookMarkWon = S
BookMarkLost = N
BookMarkDrawn = U
BookLobby = Lobby
BookClose = Buch schließen

# The Games chapter. An opponent whose name is not told.
BookSomebody = ein Spieler
# Under a visitor's list.
BookOnlyRanked = Freie und private Tische stehen nicht in diesem Buch.
BookStoryBegins = Noch keine Partie. Deine Geschichte beginnt mit der ersten.
BookGamesFailed = Die Partien konnten nicht gelesen werden.
# Arguments: name
BookProfileOf = Buch von { $name } öffnen
BookClosed = Dieses Profil ist nicht öffentlich.
BookGamesClosed = Von diesem Profil werden keine Partien gezeigt.
BookAwardsClosed = Von diesem Profil werden keine Auszeichnungen gezeigt.

BookShowCover = Im Profil zeigen
BookCoverScope = Andere sehen das Cover, aber nie die Karten im Deck.
BookPreview = Vorschau: so sehen dich andere
BookAgain = Nochmal
BookAgainstYou = Gegen dich
BookBestEver = Beste Platzierung
BookLastPlayed = Zuletzt gespielt
BookReadError = Dieser Teil konnte nicht geladen werden.
BookPlaces = Platzierung
BookNoRecording = Keine Aufzeichnung
BookNoCovers = Keine öffentlichen Decks.
BookNoPlace = Noch keine Platzierung.
