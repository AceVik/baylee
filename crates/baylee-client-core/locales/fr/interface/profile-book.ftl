# The awards, named and explained as on the website (baylee-central,
# locales/<lang>/badges.ftl): one set of words for both.
AwardAdvent = Avent
AwardRecruiter = Recruteur
AwardBugHunter = Bug Hunter
AwardReports = { $count ->
    [one] { $count } rapport
   *[other] { $count } rapports
}
AwardGroupRanked = Classé
AwardGroupChallenges = Défis
AwardGroupTower = Tour
AwardGroupAdvent = Avent
AwardGroupCommunity = Communauté
AwardOfDeck = Deck
AwardOutOf = { $earned } sur { $total }
AwardNextStep = { $metal } à { $n }.
AwardTop = Palier le plus élevé.
AwardNotYet = Pas encore obtenu.
AwardHowStanding = Rang de la saison en cours, { $format }. Dix parties classées donnent le premier.
AwardHowDeck = Rang du meilleur deck de la saison en cours, { $format }. Dix parties classées avec un deck donnent le premier.
AwardHowPeak = Meilleur rang atteint : { $season }, { $format }.
AwardHowFinish = Rang en fin de saison : { $season }, { $format }.
# Stands for the name of a season the client does not know.
AwardEarlierSeason = une saison passée
AwardHowDaily = Défis quotidiens réussis : { $n }.
AwardHowWeekly = Défis hebdomadaires réussis : { $n }.
AwardHowTactician = Défis réussis dans la limite de tours visée : { $n }.
AwardHowFirst = Défis réussis du premier coup et sans indice : { $n }.
AwardHowRegular = Semaines avec un défi hebdomadaire ou trois défis quotidiens réussis : { $n }.
AwardHowEchoVictories = Duels gagnés dans Tower Echoes : { $n }.
AwardHowEchoAscents = Expéditions d’Échos avec huit victoires : { $n }.
AwardHowEchoFlawless = Expéditions d’Échos sans défaite : { $n }.
AwardHowPathfinder = Étages de la Tour gravis : { $n }.
AwardHowSummit = Tours hebdomadaires gravies jusqu’au sommet : { $n }.
AwardHowUnbroken = Tours hebdomadaires gravies sans défaite : { $n }.
AwardHowAdvent = Les 24 portes d’un calendrier de l’Avent ouvertes au plus tard le 6 janvier.
AwardHowRecruiter = Amis venus par une invitation personnelle : { $n }.
AwardHowBugHunter = { $count ->
    [one] { $count } rapport de bug envoyé
   *[other] { $count } rapports de bugs envoyés
}

# The profile as a book: its bookmarks.
BookTabOverview = Aperçu
BookTabDecks = Decks
BookTabAwards = Distinctions
BookTabGames = Parties
BookTabLook = Apparence

# Its headings.
BookThisSeason = Cette saison
BookInNumbers = En chiffres
BookRecordsHead = Records
BookNextDeck = Deck de la prochaine partie
BookNew = Du neuf
BookLastGames = Dernières parties
BookNextUp = À suivre
BookBestDecks = Meilleurs decks
BookYourSeasons = Saisons
BookHonoursHead = Distinctions de la saison
BookEloCurve = Elo cette saison

# What stands under a number.
BookGamesPlayed = Parties
BookWins = Victoires
BookBestStreak = Meilleure série
PlayerCardAgainst = Face à vous
PlayerCardBook = Livre
PlayerCardStreak = { $n } de suite
PlayerCardPlace = Place { $n } sur { $total }
PlayerCardFigures = Parties { $games } · Victoires { $wins } · { $share } %
BookHighestElo = Elo le plus haut
BookLargestGain = Plus forte hausse
BookAisBeaten = IA vaincues
BookAgainstAis = Contre les IA

# Its lines.
BookSince = parmi nous depuis { $month } { $year }
BookStoryBegan = Ce livre a été commencé en { $month } { $year }.
BookStoryGames =
    { $count ->
        [one] Jusqu’ici, { $n } partie jouée.
       *[other] Jusqu’ici, { $n } parties jouées, dont { $share } gagnées.
    }
BookStoryRanked =
    { $count ->
        [one] Jusqu’ici, { $n } partie classée jouée.
       *[other] Jusqu’ici, { $n } parties classées jouées, dont { $share } gagnées.
    }
BookPlacement = Placement { $n } sur 10
BookToTier = → { $tier }

# The ways on; a small sign follows them.
BookAll = tout
BookAllOf = les { $n }
BookChooseOther = en choisir un autre
BookGoOn = continuer
BookPlayNext = Choisir pour la prochaine partie
BookPlaysNext = Choisi pour la prochaine partie
BookOpenDeck = ouvrir
BookEloOfLast = Elo, { $n } dernières parties
BookDeckElo = Elo du deck { $elo }
BookPosition = Place { $n } dans la ligue
BookCareer = Toutes les saisons : { $record }
BookAiConquered = Vaincues : { $names }
BookNoRanked = Pas encore de partie classée.
BookNoDeck = Pas encore de deck.
BookOneDevice = D’après les parties jouées sur cet appareil.
BookGuestLine = Connecte-toi et ce livre garde ton rang, tes decks et tes distinctions.
BookSignIn = Se connecter

# One mark for a game won, lost and drawn.
BookMarkWon = V
BookMarkLost = D
BookMarkDrawn = N
BookLobby = Salon
BookClose = Fermer le livre

# The Games chapter. An opponent whose name is not told.
BookSomebody = un joueur
# Under a visitor's list.
BookOnlyRanked = Les tables libres et privées ne figurent pas dans ce livre.
BookStoryBegins = Pas encore de partie. Votre histoire commence avec la première.
BookGamesFailed = Les parties n’ont pas pu être lues.
# Arguments: name
BookProfileOf = Ouvrir le livre de { $name }
BookClosed = Ce profil n’est pas public.
BookGamesClosed = Ce profil ne montre aucune partie.
BookAwardsClosed = Ce profil ne montre aucune distinction.

BookShowCover = Afficher sur le profil
BookCoverScope = Les autres voient la couverture, jamais les cartes du deck.
BookPreview = Aperçu de ton profil public
BookAgain = Réessayer
BookAgainstYou = Contre toi
BookBestEver = Meilleur classement
BookLastPlayed = Dernière partie
BookReadError = Chargement impossible.
BookPlaces = Classement
BookNoRecording = Aucun enregistrement
BookNoCovers = Aucun deck public.
BookNoPlace = Pas encore de classement.
