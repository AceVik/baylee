# The default names no profile.
SeatFaultNoDefault = The default names no profile.

# Not a profile's name.
SeatFaultName = A name is up to 32 letters, digits, - and _, starting with a letter or digit.

# Not a model id.
SeatFaultModel = A model id is up to 100 letters, digits and - _ . : / @.

# No calls at all.
SeatFaultGameCalls = The most calls a game may make: at least 1.

# Not an effort.
SeatFaultEffort = An effort is one lowercase word, such as low, medium or high.

# JSON asked of Anthropic.
SeatFaultJson = JSON answers are for OpenAI-compatible endpoints and CLIs; Anthropic's models answer with tools.

# No reply at all.
SeatFaultMaxTokens = The most one reply may take: at least 1.

# No time at all.
SeatFaultThinkSecs = The longest one answer may take: at least 1 second.

# A dollar budget with no price.
SeatFaultUnpriced = This build has no price for this model, so a dollar limit cannot be held: give it a price, or make its tokens per game the limit.

# Not a variable's name. `$example` an example.
# Arguments: example
SeatFaultKeyEnv = The name of an environment variable, such as { $example }: capitals, digits and _. Never the key itself.

# An address a key may not go to.
SeatFaultAddress = An https:// address; http:// only on this machine.

# Settings that cannot be written at all.
SeatFaultFile = These settings cannot be written.

# A table filter: leave out tables of house AIs only.
PlayHideAiOnly = Hide AI-only

# A table filter: two-chair tables.
PlayDuel = Duel

# The tables' sort: the gateway's order.
PlaySortNewest = newest

# The tables' sort: most open chairs first.
PlaySortOpenSeats = open seats

# The tables' sort: by name.
PlaySortName = name

# Before a Join: the next game's deck is of another format than the
# host's. `$format` mine, `$host_format` the host's.
# Arguments: format, host_format
PlayFormatWarning = Your next-game deck is { $format }; this table's host plays { $host_format }. You can pick another deck in the room.

# The footer hint: Enter on a table row.
PlayHintJoin = on a row to join

# Why the starts are off while the player's game runs. `$table` the table.
# Arguments: table
PlayPlayingAt = You are playing at { $table }

# Why the starts are off without a game host (`POST /lobby/games` 503).
PlayNoHost = This gateway has no game host right now

# The hero on first run, and why Play the house waits.
PlayPickToStart = Pick a deck to start

# The hero's caption.
PlayYourNextGame = Your next game

# The hero: choose another deck.
PlayChangeDeck = Change deck

# Recent games' caption.
PlayRecentGames = Recent games · this session

# A recent game against the house alone.
PlayVsHouse = vs the house

# A recent game's opponents. `$opponents` their names.
# Arguments: opponents
PlayVs = vs { $opponents }

# A recent game won.
PlayWon = won

# A recent game lost.
PlayLost = lost

# A recent game drawn.
PlayDrawn = draw

# A recent game again, one press.
PlayRematch = Rematch

# A recent game's settings in the Create-table sheet.
PlayEditAndRematch = Edit and rematch

# Over the tables while the player holds a chair. `$table` the table.
# Arguments: table
PlayJoinOff = Join is off while you are seated at { $table }

# A table being played.
PlayPlaying = playing

# A table's chairs. `$count` taken, `$total` chairs.
# Arguments: count, total
PlaySeats = { $count }/{ $total } seats

# A table's house chairs. `$count` the count.
# Arguments: count
PlayAiCount = AI ×{ $count }

# A locked table's inline password box, while empty.
PlayPassword = Password

# The room's badge, and its rules line, for a locked room.
RoomPasswordSet = password set

# The room's Copy invite.
RoomCopyInvite = Copy invite

# Copy invite, once copied.
RoomInviteCopied = Invite copied

# The rules rail's first line. `$format` the format, `$count` the chairs.
# Arguments: format, count
RoomRulesPlayers = { $format } · { $count } players

# The rail: sides.
RoomTeamsOn = Teams: on

# The rail: no sides.
RoomTeamsOff = Teams: off

# The rail: sides for each chair.
RoomSetTeams = Set teams
RoomTeam = Team
RoomTeamCreate = Add to team
RoomTeamDrop = Drag a player here to form a new team.
RoomTeamFree = No team
RoomTeamDrag = Drag a tile onto a team or tap the tile. Empty teams disappear automatically.
RoomTeamSelect = Choose a team
RoomPlayerDetails = Seat details
RoomDetailsHint = Details and team selection
RoomSeatMap = Seating chart
RoomSeatMapHint = Gold marks your seat and a bright ring marks this seat. Matching colours indicate teammates.
RoomMoveSeat = Change seat
RoomTeamNew = New team
RoomTeamsDone = Done with teams
RoomBalance = Split seats
RoomEveryoneSolo = Free for all
RoomSolo = Solo
RoomTeamHint = Seats alternate between teams. You can reassign any seat below. Players who switch teams must ready up again.
RoomTeamInterrupted = The split was interrupted. Check the teams before starting.
RoomTeamConflict = Everyone is on the same team. Leave at least one opposing side.
RoomSaveAll = Save changes
RoomControls = Fill seat
RoomMcpGuide = Pair an external agent, copy its launch command and approve its request at the table.
RoomMatchFormat = Matching format
RoomClearFilters = Clear filters
RoomEmptyResults = No matching decks
HostAssistant = Table assistant
HostBadge = Host only
HostHint = Pick an example or describe one change. “Ask AI” shares your text and the seat count. Keep passwords and keys out of the request.
HostPrompt = e.g. Give P2 and P4 30 life and a Sol Ring each
HostTeamsExample = Split all seats into two balanced teams.
HostStartExample = Give P1 and P2 30 life and one Sol Ring each.
HostMoveExample = Swap the starting positions of P1 and P2
# Arguments: seat
HostPairExample = Prepare MCP pairing for P{ $seat }.
HostUnavailable = This action is unavailable here. Check the seat, name and occupant or ask for one change at a time.
HostPreview = Proposal · awaiting confirmation
HostConfirm = Apply now
HostExamples = Examples
HostRoomName = Table
# A chair nobody holds.
RoomEmptySeat = Open seat
RoomOccupied = Seated
RoomResolveSeats = Decide what to do with the starting positions first.
RoomDecks = Decks
# Arguments: games, wins
RoomRecord = { $games } games · { $wins }% wins
RoomMcpJson = Copy MCP JSON
# Arguments: life
RoomSeatLife = { $life } life
RoomWaiting = Waiting

# Why Start waits. `$players` who.
# Arguments: players
RoomWaitingFor = waiting for { $players } to be ready

# Why Start waits, said by the gateway's listing.
RoomNotStartable = not every chair is settled yet

# The seat number matches the numbered chairs in the offline room.
# Arguments: seat
RoomMcpSeat = MCP agent · seat { $seat }
RoomMcpPair = Pair an MCP agent
RoomMcpRevoke = Revoke MCP access and return this chair to the house
RoomMcpRevokeLive = Disconnect agent and revoke access
RoomMcpNotReady = Waiting for the MCP agent
RoomMcpAwaitApproval = Companion waiting for your approval
RoomMcpDisconnected = Approved agent disconnected
RoomMcpOpening = Preparing local pairing
