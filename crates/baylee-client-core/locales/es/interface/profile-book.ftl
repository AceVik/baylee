# The awards, named and explained as on the website (baylee-central,
# locales/<lang>/badges.ftl): one set of words for both.
AwardAdvent = Adviento
AwardRecruiter = Reclutador
AwardBugHunter = Bug Hunter
AwardReports = { $count ->
    [one] { $count } informe
   *[other] { $count } informes
}
AwardGroupRanked = Clasificatoria
AwardGroupChallenges = Retos
AwardGroupTower = Torre
AwardGroupAdvent = Adviento
AwardGroupCommunity = Comunidad
AwardOfDeck = Mazo
AwardOutOf = { $earned } de { $total }
AwardNextStep = { $metal } con { $n }.
AwardTop = Nivel más alto.
AwardNotYet = Aún sin conseguir.
AwardHowStanding = Rango en la temporada en curso, { $format }. Diez partidas clasificatorias dan el primero.
AwardHowDeck = Rango del mejor mazo de la temporada en curso, { $format }. Diez partidas clasificatorias con un mazo dan el primero.
AwardHowPeak = Rango más alto alcanzado en { $season }, { $format }.
AwardHowFinish = Rango al final de { $season }, { $format }.
# Stands for the name of a season the client does not know.
AwardEarlierSeason = una temporada anterior
AwardHowDaily = Tareas diarias resueltas: { $n }.
AwardHowWeekly = Tareas semanales resueltas: { $n }.
AwardHowTactician = Tareas resueltas dentro del objetivo de turnos: { $n }.
AwardHowFirst = Tareas resueltas al primer intento y sin pistas: { $n }.
AwardHowRegular = Semanas con una tarea semanal o tres diarias resueltas: { $n }.
AwardHowEchoVictories = Duelos ganados en Tower Echoes: { $n }.
AwardHowEchoAscents = Expediciones de Ecos con ocho victorias: { $n }.
AwardHowEchoFlawless = Expediciones de Ecos sin derrota: { $n }.
AwardHowPathfinder = Pisos de la Torre superados: { $n }.
AwardHowSummit = Torres semanales coronadas: { $n }.
AwardHowUnbroken = Torres semanales coronadas sin derrota: { $n }.
AwardHowAdvent = Las 24 puertas de un calendario de Adviento abiertas a más tardar el 6 de enero.
AwardHowRecruiter = Amigos que se unieron por una invitación personal: { $n }.
AwardHowBugHunter = { $count ->
    [one] { $count } informe de error enviado
   *[other] { $count } informes de errores enviados
}

# The profile as a book: its bookmarks.
BookTabOverview = Resumen
BookTabDecks = Mazos
BookTabAwards = Distinciones
BookTabGames = Partidas
BookTabLook = Aspecto

# Its headings.
BookThisSeason = Esta temporada
BookInNumbers = En cifras
BookRecordsHead = Récords
BookNextDeck = Mazo para la próxima partida
BookNew = Novedades
BookLastGames = Últimas partidas
BookNextUp = A continuación
BookBestDecks = Mejores mazos
BookYourSeasons = Temporadas
BookHonoursHead = Distinciones de la temporada
BookEloCurve = Elo esta temporada

# What stands under a number.
BookGamesPlayed = Partidas
BookWins = Victorias
BookBestStreak = Mejor racha
PlayerCardAgainst = Contra ti
PlayerCardBook = Libro
PlayerCardStreak = { $n } seguidas
PlayerCardPlace = Puesto { $n } de { $total }
PlayerCardFigures = Partidas { $games } · Victorias { $wins } · { $share }%
BookHighestElo = Elo más alto
BookLargestGain = Mayor subida
BookAisBeaten = IA vencidas
BookAgainstAis = Contra IA

# Its lines.
BookSince = con nosotros desde { $month } de { $year }
BookStoryBegan = Este libro se empezó en { $month } de { $year }.
BookStoryGames =
    { $count ->
        [one] Hasta hoy, { $n } partida jugada.
       *[other] Hasta hoy, { $n } partidas jugadas, { $share } de ellas ganadas.
    }
BookStoryRanked =
    { $count ->
        [one] Hasta hoy, { $n } partida clasificatoria jugada.
       *[other] Hasta hoy, { $n } partidas clasificatorias jugadas, { $share } de ellas ganadas.
    }
BookPlacement = Clasificatoria { $n } de 10
BookToTier = → { $tier }

# The ways on; a small sign follows them.
BookAll = todo
BookAllOf = las { $n }
BookChooseOther = elegir otro
BookGoOn = seguir
BookPlayNext = Elegir para la próxima partida
BookPlaysNext = Elegido para la próxima partida
BookOpenDeck = abrir
BookEloOfLast = Elo, últimas { $n } partidas
BookDeckElo = Elo del mazo { $elo }
BookPosition = Puesto { $n } en la liga
BookCareer = Todas las temporadas: { $record }
BookAiConquered = Vencidas: { $names }
BookNoRanked = Aún no hay partidas clasificatorias.
BookNoDeck = Aún no hay mazo.
BookOneDevice = De partidas jugadas en este dispositivo.
BookGuestLine = Inicia sesión y este libro guardará tu rango, tus mazos y tus distinciones.
BookSignIn = Iniciar sesión

# One mark for a game won, lost and drawn.
BookMarkWon = V
BookMarkLost = D
BookMarkDrawn = E
BookLobby = Sala
BookClose = Cerrar el libro

# The Games chapter. An opponent whose name is not told.
BookSomebody = un jugador
# Under a visitor's list.
BookOnlyRanked = Las mesas informales y privadas no están en este libro.
BookStoryBegins = Aún no hay partidas. Tu historia empieza con la primera.
BookGamesFailed = No se han podido leer las partidas.
# Arguments: name
BookProfileOf = Abrir el libro de { $name }
BookClosed = Este perfil no es público.
BookGamesClosed = Este perfil no muestra partidas.
BookAwardsClosed = Este perfil no muestra distinciones.

BookShowCover = Mostrar en el perfil
BookCoverScope = Los demás ven la portada, nunca las cartas del mazo.
BookPreview = Vista previa de tu perfil público
BookAgain = Reintentar
BookAgainstYou = Contra ti
BookBestEver = Mejor puesto
BookLastPlayed = Última partida
BookReadError = No se pudo cargar esta parte.
BookPlaces = Clasificación
BookNoRecording = Sin grabación
BookNoCovers = No hay mazos públicos.
BookNoPlace = Aún sin clasificación.
