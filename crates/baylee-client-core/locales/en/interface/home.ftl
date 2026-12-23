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
