## The lobby's home: a painted table

# The lobby's home, a painted table: the name on the shield's band. Short, it is
# set on a plate (at most about 12 letters).
HomeRanked = Ranked

# The home: the name on the tower's plaque (at most about 9 letters).
HomeTower = Tower

# The home, under Challenges: today's task is open; `$left` is one
# of the two counts below.
# Arguments: left
HomeTasksNew = new · { $left }

# The home, under Challenges: today's task is solved and the week's is open.
# Arguments: left
HomeTasksWeek = week · { $left }

# The home, under Challenges: every task there is, is solved.
HomeTasksDone = done

# The home: hours left, as short as can be.
# Arguments: count
HomeHours = { $count } h

# The home: days left, as short as can be.
# Arguments: count
HomeDays = { $count } d

# The home, on the slip of paper beside the deck box: open tables one may join.
# Arguments: count
HomeTables =
    { $count ->
        [one] { $count } table waiting
       *[other] { $count } tables waiting
    }

# The home, on the tower's slip: it is there, and nobody can climb it now.
HomeClosed = Closed right now

# The home, on the map's slip: how far the Adventure is.
HomePreAlpha = Pre-Alpha

# The home, on a place's slip: it wants an account.
HomeSignIn = Sign in first

# The home, on a place's slip: its server does not answer.
HomeUnreachable = Not reachable right now

# The home, on a place's slip: whether it can be entered is being asked.
HomeAsking = One moment…

# The guest book's red line: a game of the player's goes on without them.
HomeContinueGame = Continue: your game

# The guest book's red line: a draft of the player's is under way.
HomeContinueDraft = Continue: your draft

# The guest book's red line: the player sits at a table that has not begun.
HomeTableWaits = Your table waits

# The guest book's red line: this version has something to read about.
# Arguments: version
HomeNews = New: { $version }

# The guest book: the name of somebody who plays without an account.
HomeGuest = Guest

# The brass tab on the lobby's top line: a game of the player's goes on
# without them, and a press goes back to it.
HomeBack = Back to your game

# The same tab: the gateway runs a newer version than this client.
HomeUpdate = Update required

# The same tab: this client is newer than the gateway.
HomeGatewayOlder = Gateway is older

# The Advent calendar on the lobby's top line, with today's door.
# Arguments: door
HomeAdventDoor = Advent · door { $door }

# The lobby without a connection: under the name in the guest book, and on
# the top line where the gateway's name stands otherwise.
HomeNotConnected = not connected

# The guest book's red line without a connection: the way to one.
HomeConnect = Connect

# The guest book: an account that has not played a game yet. In place of a rank.
HomeFirstGame = Your first game waits

# Play's step, a table from close: the brass plate at the deck box, which opens
# a table of one's own. Short, it is set on a plate.
StepTable = Table

# Play's step: the plate at the card packs.
StepDraft = Draft

# Play's step: the plate at the bell, a game against the computer (at most
# about 18 letters).
StepHouse = Against the house

# Play's step, at the head of the sheet of open tables: how many there are.
# Arguments: count
StepWaiting = { $count } waiting

# Play's step: the small brass button on a line of that sheet.
StepSit = Sit down

# Play's step: what a draft that waits for players is called on that sheet.
StepRound = Draft round

# Play's step, after a draft's chairs: when it begins.
StepWhenFull = starts when full

# Play's step: chairs taken, of all a table has.
# Arguments: taken, chairs
StepSeats = { $taken } of { $chairs }

# Play's step, after a table's chairs: a friend of the player's opened it.
StepFriend = a friend

# Play's step, after a table's chairs: it asks for a password.
StepPassword = password

# Play's step: how many lines lie below the sheet's last visible one.
# Arguments: count
StepMore = … and { $count } more below

# Play's step: the whole sheet while no table is open. The three things stand
# above it on the table.
StepNobody = Nobody is waiting. Open a table yourself: choose one of the three above.

# Play's step, the quiet last line of the sheet of open tables: it unfolds the
# sheet to every table, those one can only watch included.
StepAll = All tables

# The same line when the sheet shows every table there is already: unfolding it
# adds the search, the filters and the order.
StepSearch = Search and filter

# The same line on the unfolded sheet: it folds it again.
StepFold = Fold the list

# Play's step, on a thing's slip: it cannot be had without a server.
StepOffline = Needs a connection

# The opened guest book, the player's own front page: its name on the top line.
BookTitle = Guest book

# The guest book: the small head over what waits for the player, a game of
# theirs or a table.
BookLeftOff = Where you left off

# The guest book: the head over the deck of the next game.
BookDeck = Chosen deck

# The guest book: the head over the seals for solved challenges and climbed
# towers.
BookHonours = Honours

# The guest book: the head over three numbers, the games played, those won and
# the most won in a row.
BookGames = Your games

# The guest book: under the number of games won. Short.
BookWon = Won

# The guest book: the head over the ways to the player's own pages.
BookMore = More of you

# The guest book: the way to the profile page.
BookRecords = Profile and records

# The guest book: the way to the list of games played.
BookReplays = Games and replays

# The guest book: the way to the list of decks.
BookDecks = Your decks

# The guest book without a connection: why the page has no numbers.
BookAway = Your rank, records and honours are kept with your account. They are back when you connect.

# The guest book without a connection: the head over the two ways on.
BookHere = From here

# The guest book without a connection: what can be played all the same.
BookOffline = You are not connected. Games against the house work as always.

# A passing notice: the player pressed "Return to table", and the table had
# ended or was closed before the lobby could take them there.
ReturnTableGone = This table no longer exists.
