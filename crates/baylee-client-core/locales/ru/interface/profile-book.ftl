# The awards, named and explained as on the website (baylee-central,
# locales/<lang>/badges.ftl): one set of words for both.
AwardAdvent = Адвент
AwardRecruiter = Рекрутер
AwardBugHunter = Bug Hunter
AwardReports = { $count ->
    [one] { $count } отчёт
    [few] { $count } отчёта
   *[many] { $count } отчётов
}
AwardGroupRanked = Рейтинг
AwardGroupChallenges = Задания
AwardGroupTower = Башня
AwardGroupAdvent = Адвент
AwardGroupCommunity = Сообщество
AwardOfDeck = Колода
AwardOutOf = { $earned } из { $total }
AwardNextStep = { $metal }: { $n }.
AwardTop = Высшая ступень.
AwardNotYet = Пока не получено.
AwardHowStanding = Ранг в текущем сезоне, { $format }. Первый дают десять рейтинговых игр.
AwardHowDeck = Ранг лучшей колоды текущего сезона, { $format }. Первый дают десять рейтинговых игр одной колодой.
AwardHowPeak = Высший ранг: { $season }, { $format }.
AwardHowFinish = Итоговый ранг: { $season }, { $format }.
# Stands for the name of a season the client does not know.
AwardEarlierSeason = прошлый сезон
AwardHowDaily = Выполнено ежедневных заданий: { $n }.
AwardHowWeekly = Выполнено еженедельных заданий: { $n }.
AwardHowTactician = Заданий выполнено за целевое число ходов: { $n }.
AwardHowFirst = Заданий выполнено с первой попытки и без подсказки: { $n }.
AwardHowRegular = Недель с одним еженедельным или тремя ежедневными заданиями: { $n }.
AwardHowEchoVictories = Побед в дуэлях «Эха Башни»: { $n }.
AwardHowEchoAscents = Экспедиций Эха с восемью победами: { $n }.
AwardHowEchoFlawless = Экспедиций Эха без поражений: { $n }.
AwardHowPathfinder = Пройдено этажей Башни: { $n }.
AwardHowSummit = Еженедельных башен пройдено до вершины: { $n }.
AwardHowUnbroken = Еженедельных башен пройдено без поражений: { $n }.
AwardHowAdvent = Открыты все 24 двери адвент-календаря до 6 января включительно.
AwardHowRecruiter = Друзей пришло по личному приглашению: { $n }.
AwardHowBugHunter = { $count ->
    [one] Отправлен { $count } отчёт об ошибке
    [few] Отправлено { $count } отчёта об ошибках
   *[many] Отправлено { $count } отчётов об ошибках
}

# The profile as a book: its bookmarks.
BookTabOverview = Обзор
BookTabDecks = Колоды
BookTabAwards = Награды
BookTabGames = Партии
BookTabLook = Вид

# Its headings.
BookThisSeason = Этот сезон
BookInNumbers = В цифрах
BookRecordsHead = Рекорды
BookNextDeck = Колода для следующей партии
BookNew = Новое
BookLastGames = Последние партии
BookNextUp = Дальше
BookBestDecks = Лучшие колоды
BookYourSeasons = Сезоны
BookHonoursHead = Награды сезона
BookEloCurve = Эло в этом сезоне

# What stands under a number.
BookGamesPlayed = Партии
BookWins = Победы
BookBestStreak = Лучшая серия
PlayerCardAgainst = Против вас
PlayerCardBook = Книга
PlayerCardStreak = { $n } подряд
PlayerCardPlace = Место { $n } из { $total }
PlayerCardFigures = Партий { $games } · Побед { $wins } · { $share }%
BookHighestElo = Высший Эло
BookLargestGain = Крупнейший рост
BookAisBeaten = ИИ побеждено
BookAgainstAis = Против ИИ

# Its lines.
BookSince = с нами с { $year } г., { $month }
BookStoryBegan = Эта книга начата в { $year } г. ({ $month }).
BookStoryGames =
    { $count ->
       *[other] Сыграно партий: { $n }, из них выиграно: { $share }.
    }
BookStoryRanked =
    { $count ->
       *[other] Сыграно рейтинговых партий: { $n }, из них выиграно: { $share }.
    }
BookPlacement = Отбор: { $n } из 10
BookToTier = → { $tier }

# The ways on; a small sign follows them.
BookAll = все
BookAllOf = все { $n }
BookChooseOther = выбрать другую
BookGoOn = продолжить
BookPlayNext = Выбрать для следующей партии
BookPlaysNext = Выбрана для следующей партии
BookOpenDeck = открыть
BookEloOfLast = Эло, последние { $n }
BookDeckElo = Эло колоды { $elo }
BookPosition = Место { $n } в лиге
BookCareer = Все сезоны: { $record }
BookAiConquered = Побеждены: { $names }
BookNoRanked = Рейтинговых партий ещё не было.
BookNoDeck = Колод пока нет.
BookOneDevice = По партиям на этом устройстве.
BookGuestLine = Войди, и эта книга сохранит твой ранг, колоды и награды.
BookSignIn = Войти

# One mark for a game won, lost and drawn.
BookMarkWon = В
BookMarkLost = П
BookMarkDrawn = Н
BookLobby = Лобби
BookClose = Закрыть книгу

# The Games chapter. An opponent whose name is not told.
BookSomebody = игрок
# Under a visitor's list.
BookOnlyRanked = Обычных и закрытых столов в этой книге нет.
BookStoryBegins = Партий пока нет. Эта история начнётся с первой.
BookGamesFailed = Не удалось прочитать партии.
# Arguments: name
BookProfileOf = Открыть книгу игрока { $name }
BookClosed = Этот профиль не публичный.
BookGamesClosed = Партии этого профиля не показаны.
BookAwardsClosed = Награды этого профиля не показаны.

BookShowCover = Показывать в профиле
BookCoverScope = Другие видят обложку, но не карты в колоде.
BookPreview = Как вас видят другие
BookAgain = Повторить
BookAgainstYou = Против вас
BookBestEver = Лучшее место
BookLastPlayed = Последняя игра
BookReadError = Не удалось загрузить раздел.
BookPlaces = Место в рейтинге
BookNoRecording = Нет записи
BookNoCovers = Нет открытых колод.
BookNoPlace = Места в рейтинге пока нет.
