# Failed card: confirmation once copied.
UpdateCopied = Copied

# Failed card: disk space pre-flight check refused.
# Arguments: need, free
UpdateNoSpace = Not enough free space to install this update ({ $need } needed, { $free } free).

# Failed card hint: network issue.
UpdateHintNetwork = Check your connection; Baylee resumes where it stopped.

# Failed card hint: server error.
UpdateHintServer = The download server returned an error; trying again shortly usually helps.

# Under the speed graph: average rate.
# Arguments: rate
UpdateStatAverage = avg { $rate }

# Under the speed graph: peak rate.
# Arguments: rate
UpdateStatPeak = peak { $rate }

# Under the speed graph: parallel connections count.
# Arguments: count
UpdateStatStreams =
    { $count ->
        [one] { $count } connection
       *[other] { $count } connections
    }

# Under the speed graph: resumed bytes already on disk.
# Arguments: size
UpdateStatResumed = resumed at { $size }

# Beside the speed graph while retrying a failed connection.
# Arguments: why, secs, attempt, of
UpdateRetrying = Connection trouble ({ $why }) – retrying in { $secs } s, attempt { $attempt } of { $of }

# Waiting for the update download to start or resume.
UpdateConnecting = Connecting…

# The reconnect countdown is over and an attempt is in progress.
# Arguments: attempt, of
UpdateRetryNow = Reconnecting (attempt { $attempt } of { $of })…

# Label for the download speed graph.
UpdateTransferSpeed = Transfer speed

# Duration under a minute.
# Arguments: secs
UpdateTookSeconds = { $secs } s

# Duration of a minute or more.
# Arguments: mins, secs
UpdateTookMinutes = { $mins } min { $secs } s

# Relative time under a minute.
UpdateAgoNow = just now

# Relative time in minutes.
# Arguments: count
UpdateAgoMinutes = { $count } min ago

# Relative time in hours.
# Arguments: count
UpdateAgoHours = { $count } h ago

# Relative time in days.
# Arguments: count
UpdateAgoDays =
    { $count ->
        [one] { $count } day ago
       *[other] { $count } days ago
    }

# Settings status: when the last update check finished.
# Arguments: when
UpdateLastChecked = Last checked { $when }

# Details fold: version transition.
# Arguments: from, to
UpdateDetailVersion = Version: { $from } → { $to }

# Details fold: target triple.
# Arguments: target
UpdateDetailTarget = Target: { $target }

# Details fold: archive size.
# Arguments: size
UpdateDetailSize = Size: { $size }

# Details fold: release publication date.
# Arguments: date
UpdateDetailPublished = Published: { $date }

# Details fold: signature verified badge.
UpdateDetailVerified = Signature verified (Ed25519 + SHA-256)

# Details fold: transfer timing and speed summary.
# Arguments: elapsed, avg, peak
UpdateDetailTook = Transfer: { $elapsed } · avg { $avg } · peak { $peak }

# Details fold: connection retry count.
# Arguments: count
UpdateDetailRetries =
    { $count ->
        [one] { $count } retry
       *[other] { $count } retries
    }

# Leaves the account.
SignOut = Sign out

# Opens the confirmation that deletes the account (#292), on the
# settings screen.
DeleteAccount = Delete account

# Asked before an account is deleted. `$account` is its name.
# Arguments: account
DeleteAccountQuestion = Delete the account { $account }?

# Under that question, for an account with a password.
DeleteAccountHint = The account, its decks and its settings leave this gateway for good, and every device signed in to it is signed out. Type your password to confirm.

# The same, for a guest, which has no password to type.
DeleteGuestHint = The guest, its decks and its settings leave this gateway for good.

# The confirmation's button that deletes.
DeleteAccountConfirm = Delete for good

# The confirmation was sent with no password typed.
DeleteAccountNeedsPassword = your password, please

# Heading over the account's decks.
YourDecks = Your decks

# Opens the builder on a new deck.
NewDeck = New deck

# Concise button label for creating a new deck (paired with a + icon).
NewDeckShort = Deck

# Saves the acceptance file's starter deck.
AddStarterDeck = Add the starter deck

# Shown in place of an empty deck list.
NoDecksYet = no decks yet — add the starter deck

# Opens a saved deck in the builder.
Edit = Edit

# Throws a saved deck away.
Delete = Delete

# Heading over the tables.
Tables = Tables

# Caption over the table search box.
Search = SEARCH

# Inside the lobby's table search box while it is empty.
SearchTables = Table or host…

# Inside the deck builder's search box while it is empty.
#
# Three words and not a syntax lesson: the box takes the whole query
# language, and the gear beside it is where that is taught. What a
# placeholder can honestly say is where a bare word looks — which here
# is one field wider than the zone browser's, because a pool row has
# the card's rules text and a projected object does not.
SearchCards = Name, type, text…

# Runs the search.
DoSearch = Search

# Re-reads decks and tables.
Refresh = Refresh

# Before the row of table sizes.
OpenATableFor = Open a table for

# Shown in place of an empty table list.
NoTablesOpen = The tables are quiet for now. Open yours and invite someone to play.

# Empty offline play area: only the local house AI is available.
OfflineReadyToPlay = Play the house AI now, or create a table to choose its seats and teams.

# The gateway stopped answering: the feed closed or a request found
# nobody there. Stays until it answers again.
GatewayUnreachable = The gateway is not answering. Trying again…

# The gateway answered again after [`Phrase::GatewayUnreachable`].
GatewayBack = The gateway is back.

# The listing said no agent is there: no room can open or start.
NoNewGames = No new games can start right now — the server may be updating. Games already running go on.

# Shown when a search matched nothing. `$query` is what was searched for.
# Arguments: query
NoTableMatches = No table matches “{ $query }”

# Shown when active filter chips hide every table.
NoTableMatchesFilters = No table matches these filters

# Says this player is ready.
Ready = Ready

# Takes that back.
NotReady = Not ready

# The host's go.
Start = Start

# Gives up a chair.
Leave = Leave

# Puts the selected deck in a chair.
UseMyDeck = use my deck

# Hands the room to the player in a chair.
MakeHost = make host

# Takes a named chair.
SitHere = sit here

# The gentlest house AI.
AiNovice = Novice

# The relaxed house AI.
AiCasual = Casual

# The middle one.
AiSteady = Steady

# The one that plays to win.
AiSharp = Sharp

# The deepest house AI combat search.
AiExpert = Expert

# The one house AI that is unfair on purpose: it sees hidden cards (opponents'
# hands and decklists, the next cards of every library). The label says so
# wherever levels are listed.
AiSeer = Seer (unfair)

# One page back through the table list.
PageBack = ‹ Back

# One page on.
PageMore = More ›

# Which rows are shown. `$first`–`$last` of `$total`.
# Arguments: first, last, total
PageOf = { $first }–{ $last } of { $total }

# The line under the stack's title: whose answer the table is waiting for. `$player` is that player's name.
# Arguments: player
WaitingFor = waiting for { $player }

# The same, when the seat being waited for is the one reading it.
#
# A phrase of its own rather than [`Phrase::WaitingFor`] filled with a
# pronoun, because a name and a pronoun do not decline alike: German
# wants the accusative after "auf", so this slot would have to be handed
# "dich" while every other line that names the local seat wants "Du". A
# slot that needs a different word in different sentences is a slot that
# gets filled wrongly, and the sentence is what to split.
WaitingForYou = waiting for you

# A room whose chairs are all ready.
AllReady = all ready

# A room that is locked.
Locked = locked

# A table's state, as the listing gives it.
StateWaiting = waiting

# The same, for one being played.
StatePlaying = playing

# The same, for one that is over.
StateOver = over

# The banner over a table of ours nobody has joined yet. `$table` is its id.
# Arguments: table
TableOpenWaiting = your table { $table } is open — waiting for an opponent

# The same banner offline, where the table carries no id worth reading
# and nobody is on their way to it.
TableOpenHouseWaiting = your table is open — arrange the chairs and start

# The veil over the moment between a granted seat and the duel.
TakingYourSeat = taking your seat…

# Back to the lobby from a finished game.
BackToLobby = Back to the lobby

# Signed in, nothing happening.
SignedIn = signed in

# Signed out.
SignedOut = signed out

# The form was submitted with something missing.
NeedUsernameAndPassword = a username and a password, please

# Registering, and the username has an invisible or direction-turning
# character in it (`names::UsernameFault::Invisible`).
UsernameInvisible = that username holds a character that cannot be seen

# Registering, and the username has a character the rule does not allow.
UsernameCharacters = a username is letters A–Z, digits and _ - . only

# Registering, and the username is too short or too long.
UsernameLength = a username has 3 to 24 characters

# Registering, and the username begins or ends with a separator.
UsernameEdge = a username starts and ends with a letter or a digit

# Registering, and the username has two separators in a row.
UsernameDoubled = a username has no two of _ - . in a row

# Signed in with an address: the name to sign in with from now on.
# `$username` is the username.
# Arguments: username
YourUsernameIs = signed in — your username is { $username }; the address works until the end of 2026

# The same button, for the guest this device already holds here. `$handle`
# is its handle.
# Arguments: handle
ContinueAsGuest = Continue as { $handle }

# Caption of the box for a guest's name.
GuestName = GUEST NAME

# What that box says while empty: the name the gateway gives a guest
# that chose none. The gateway's word, in every language, because it is
# the name the other players will read.
GuestDefaultName = Guest

# On the tables screen for the whole of a guest's visit: what a guest is.
GuestNotice = You are playing as a guest. This account and its decks are deleted about 30 days after your last visit.

# The guest this device held has ended on the gateway.
GuestEnded = that guest has ended — play as a new one, or sign in

# The gateway takes no guests (its `/auth/config` said so).
NoGuests = this gateway takes no guests

# Asked before a guest signs out. `$name` is its handle.
# Arguments: name
GuestSignOutQuestion = Sign out { $name }?

# Under that question: what signing out does to a guest.
GuestSignOutHint = A guest cannot sign in again. Signing out deletes this guest and its decks now.

# Asked before a guest switches gateway, which ends it as signing out does.
GuestSwitchGatewayQuestion = Switch gateway?

# Under that question: what switching gateway does to a guest.
GuestSwitchGatewayHint = This guest exists on this gateway alone and cannot sign in again. Switching deletes it and its decks now.

# The same, registering.
NeedDisplayName = a display name, please

# A sign-in refused for a ban with an end (beta.8): `$until` the end,
# `$reason` the admin's reason.
# Arguments: until, reason
BannedUntil = This account is banned until { $until }. Reason: { $reason }

# A sign-in refused for a ban for good: `$reason` the admin's reason.
# Arguments: reason
BannedForGood = This account is banned. Reason: { $reason }

# The front page's beam, in a word or two: the gateway is newer, and this client's update comes by itself.
HomeUpdateComing = Update on its way

# The same once the update is on this device.
HomeUpdateReady = Restart to update

# The gateway is newer than this client, whose own update is not published yet. In the strip under the header and at a table that cannot be joined.
NewerGatewayAwaited = This gateway runs a newer version. Yours is being prepared and comes by itself.

# The same while the update downloads.
NewerGatewayArriving = This gateway runs a newer version. Yours is downloading.

# The same once the update is ready.
NewerGatewayReady = This gateway runs a newer version. Yours is ready: restart Baylee.

# Settings, Updates: a newer version was announced and its package is not published yet. `$version` which.
# Arguments: version
UpdateExpecting = Version { $version } is being prepared and comes by itself

# The button beside `WebReload`: loads the browser's page again.
PageReload = Reload

# The update is ready, and this player still has a seat at a networked game that runs on the older version. `$version` its version.
# Arguments: version
UpdateReadyAfterGame = Update { $version } ready – installs when you quit after your game

# The same in full, under the lobby's header: why no restart is offered.
UpdateWaitsForGame = Your update is ready. It waits for the game you are in and installs when you quit after it.

# Settings, Updates: a newer version is not published for this device yet, and will not install itself here. `$version` which.
# Arguments: version
UpdatePreparing = Version { $version } is being prepared

# As `NewerGatewayAwaited`, where updates do not install by themselves.
NewerGatewayPreparing = This gateway runs a newer version. Yours is being prepared.
