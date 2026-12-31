# The assistant at the table: what it proposes for the room, line by line
# (docs/client/room.md §"The assistant at the table").
RoomStepsHint = Say what should change at the table. You see every change first and decide. The AI gets your words and the seats in numbers, and names only where you write them.
RoomStepsPrompt = e.g. Seat the two teams alternately
RoomStepsMore = What should be different?
RoomStepsTitle = Proposed changes
RoomStepsGroupLeaves = Remove from the table
RoomStepsGroupSeats = Seats and teams
RoomStepsGroupPlayers = AIs and decks
RoomStepsGroupRules = Rules and start
RoomStepsGroupRoom = Room
RoomStepsGroupHost = New host
RoomStepsNow = Now
RoomStepsThen = After
# One change of a setting: what, from what, to what.
# Arguments: what, from, to
RoomStepsChange = { $what }: { $from } → { $to }
# Arguments: seat
RoomStepsSeat = Seat { $seat }
# Arguments: seat
RoomStepsAiAt = AI on seat { $seat }
RoomStepsSeating = New seating
RoomStepsSpread = Seat the teams alternately
# Arguments: player
RoomStepsFix = { $player } keeps this seat
# Arguments: player
RoomStepsUnfix = { $player } may change seats again
# Arguments: player, what
RoomStepsStart = { $player } starts with { $what }
# Arguments: player, what
RoomStepsStartMore = { $player } also starts with { $what }
RoomStepsCardUnknown = an unknown card
# Arguments: player
RoomStepsStartPlain = { $player } starts by the rules, with nothing extra
# Arguments: player, other
RoomStepsStartLike = { $player } starts like { $other }
# Arguments: player, decks
RoomStepsDeck = Deck for { $player }: { $decks }
# Arguments: count, player, decks
RoomStepsDecks =
    { $count ->
        [one] Deck for { $player }: { $decks }
       *[other] { $count } decks for { $player }, one is drawn: { $decks }
    }
# Arguments: player
RoomStepsDeckOwn = { $player } plays its default deck
# Arguments: player
RoomStepsRemove = Remove { $player } from the table
# Arguments: player
RoomStepsRemoveNote = { $player } will know it was you and can sit down again.
# Arguments: player
RoomStepsHost = { $player } becomes the host
# Arguments: player
RoomStepsHostNote = After that only { $player } can arrange this room and give it back.
RoomStepsReady = You are ready
RoomStepsNotReady = You are not ready
RoomStepsBegin = Start the game
RoomStepsModel = AI model
RoomStepsAlready = Already so
RoomStepsForGood = No undo
RoomStepsNews = Checked again
# Why a change cannot be made.
RoomStepsNoRemove = To remove a player, say so plainly and name them.
RoomStepsNoPlayerDeck = Players choose their own deck.
RoomStepsNoPlayerName = Players choose their own name.
RoomStepsNoPlayerReady = Players say themselves when they are ready.
# Arguments: control
RoomStepsNoPassword = Only you set the password, under “{ $control }”.
RoomStepsNoClock = The clock can’t be changed in an open room.
RoomStepsNoSpectators = Spectators can’t be changed in an open room.
RoomStepsNoCardDetails = You set counters and artwork of starting cards by hand.
RoomStepsNoOwnModel = You connect and disconnect your own AI by hand.
RoomStepsNoLeave = You leave the room yourself.
RoomStepsNoUnclear = One part wasn’t clear. Try saying it differently.
RoomStepsNoStart = The game starts only when you say so plainly.
RoomStepsNoOther = The room has no setting for this.
RoomStepsNoSeat = There is no such seat.
RoomStepsNoGone = Someone else has the seat by now.
RoomStepsNoTaken = A player has this seat.
RoomStepsNoNobody = Nobody has this seat.
RoomStepsNoModelMove = An AI model stays on its seat.
RoomStepsNoMoves = Nobody can be moved in this room.
RoomStepsNoTeams = There are no two teams yet.
RoomStepsNoPersonStays = A player would lose their seat.
RoomStepsNoGiantSeats = Two-Headed Giant has four seats.
RoomStepsNoGiantLife = Two-Headed Giant starts with 30 or 60 life, the same for everyone.
RoomStepsNoCard = This client doesn’t know one of these cards.
RoomStepsNoManyCards = Too many starting cards for one seat.
RoomStepsNoDeck = No matching deck found.
# Arguments: deck
RoomStepsNoDeckFits = “{ $deck }” doesn’t fit this room.
RoomStepsNoOneDeck = You play exactly one deck.
RoomStepsNoManyDecks = Too many decks for one AI.
RoomStepsNoOldServer = This server can’t do this yet.
RoomStepsNoWhichModel = Say which AI model you mean.
RoomStepsNoModel = No AI model is available here.
RoomStepsNoName = This name isn’t allowed.
RoomStepsNoTeam = There is no such team.
RoomStepsNoPerson = Only a player can be the host.
RoomStepsNoLocal = This only works in a room on a server.
RoomStepsNoReady = Not everyone is ready.
RoomStepsNoHostReady = With a deck you are always ready. The game waits for your start.
RoomStepsNoFreeSeats = A seat is still free.
RoomStepsNoOneSide = Everyone would be on the same team.
RoomStepsNoWay = The room doesn’t allow this.
# Arguments: count
RoomStepsAccept =
    { $count ->
        [one] Accept { $count } change
       *[other] Accept { $count } changes
    }
RoomStepsRefuse = Refuse
RoomStepsRefused = Refused, nothing was changed. Say what should be different.
RoomStepsChanged = The room has changed. The marked lines were checked again.
# Arguments: piece
RoomStepsUnsure = I didn’t take “{ $piece }” for a player’s name, because it can mean more than one thing here. Say the seat instead.
RoomStepsNothing = The assistant found nothing to change.
RoomStepsDraft = Save or discard your own changes first.
RoomStepsAsking = The assistant is still thinking.
RoomStepsNoLine = No possible change is selected.
RoomStepsNoEffect = Together these changes leave the room as it is.
# Arguments: done, count
RoomStepsRunning = Step { $done } of { $count }
RoomStepsStopping = Stopping after this change
RoomStepsStop = Stop
# Arguments: count
RoomStepsDone =
    { $count ->
        [one] { $count } change made
       *[other] { $count } changes made
    }
RoomStepsUndone = Undone. The room is as it was.
RoomStepsUndonePart = Undone, except for this:
RoomStepsStayPlayer = A player who has left doesn’t come back by themselves.
RoomStepsStayModel = An AI model that has left doesn’t come back by itself.
RoomStepsStayDecks = This device doesn’t know the AI’s earlier decks.
RoomStepsStayOwnDeck = Your own deck stays as it is now.
RoomStepsStayList = This device doesn’t know the earlier ban list.
RoomStepsStayReady = Players have to say again that they are ready.
# Arguments: done, count
RoomStepsStopped = Stopped. { $done } of { $count } steps are done.
# The change it stopped at.
# Arguments: change
RoomStepsStoppedAt = Not made: { $change }
# Arguments: change
RoomStepsOpen = Not confirmed: { $change }
RoomStepsStopRefused = The room didn’t accept it.
RoomStepsStopLost = The server couldn’t be reached. This change may have been made.
RoomStepsStopUnseen = The room doesn’t show this change yet. It may have been made.
RoomStepsStopChanged = Someone else changed the room in the meantime.
RoomStepsStopHost = You stopped it.
# Arguments: control
RoomStepsPassword = Passwords never go to the AI. You set yours under “{ $control }”.
RoomStepsTurns = Mix the teams
RoomStepsTurnsWords = Seat the teams alternately
RoomStepsTeams = Two teams
RoomStepsTeamsWords = Make two teams, seated alternately
RoomStepsFill = Fill with AIs
RoomStepsFillWords = Give the free seats to AIs with matching decks
RoomStepsQuick = Shorter game
RoomStepsQuickWords = Start with 30 life and one free mulligan
