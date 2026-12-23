# The answer to an optional trigger's target question: no target, the trigger does nothing
RunDont = Don't

# The same for a run of equal triggers, none of them aimed
# Arguments: count
RunDontAll = None of the { $count }

# The same for those of a run that have no target yet
# Arguments: count
RunDontRest =
    { $count ->
        [one] Not for the last one
       *[other] Not for the other { $count }
    }

# One target for every trigger of a run, and sent
# Arguments: count, target
RunAllAt = All { $count } at { $target }

# Sends the targets chosen so far; the rest of the run is asked again
# Arguments: chosen, count
RunSend = Send { $chosen } of { $count }

# Sends a run in which every trigger has its target
# Arguments: count
RunSendAll = Send all { $count }

# The counter of a run being answered
# Arguments: chosen, count
RunCounter = { $chosen } of { $count } aimed

# Under the headline of a run, before the first target
# Arguments: count
RunHint = { $count } equal triggers wait. Choose a target for each, or one for all.

# Under the headline of one trigger: choosing its target is the answer
RunClickSends = The target you choose is sent at once.

# A target picked on the player's own side is not sent by the click
RunOwnSide = This is your own side. Confirm it if you mean it.

# What a target loses: life, in the hover preview
# Arguments: amount
RunLoses = Loses { $amount } life

# No to every equal ability that waits on the stack
# Arguments: count
RunNoAll = No to all { $count }

# The switch beside a question's answers: remember what is answered now
RecallChip = Remember

# Its hint under the pointer
RecallChipHint = From now on the client gives this answer for you. Press again for longer. It asks as soon as something has changed.

# How long an answer is remembered
RecallTurn = This turn

# How long an answer is remembered
RecallGame = This game

# How long an answer is remembered: whenever this deck is played
RecallDeck = This deck

# How long an answer is remembered
RecallAlways = Always

# A remembered answer
RecallYes = Yes

# A remembered answer
RecallNo = No

# A remembered answer: the optional trigger is not used
RecallNoTarget = No target

# Remembered: priority is passed while the ability is on top of the stack
RecallPass = Pass

# A remembered target: the player
RecallMyself = You

# A remembered target: the only opponent, whoever that is
RecallOpponent = Your opponent

# A remembered target: a permanent of the player's own
# Arguments: name
RecallMine = Your { $name }

# A remembered target: an opponent's permanent
# Arguments: name
RecallTheirs = An opponent's { $name }

# On the stack panel: the ability's target is chosen as before
RecallSameTarget = Same target

# In the settings: an answer that is remembered for one deck only
RecallOneDeck = One deck

# A remembered target that is no longer in this game
RecallTargetGone = Target gone

# Said while the client waits a moment before it gives a remembered answer
# Arguments: answer
RecallAnswering = Answering as remembered: { $answer }

# Said after a remembered answer was given: the card and the answer
# Arguments: name, answer
RecallAnswered = { $name }: { $answer }

# Said when an answer was remembered: how long and which
# Arguments: span, answer
RecallLearned = Remembered · { $span } · { $answer }

# On the button that gives the remembered answer again, where the client asks instead of giving it
# Arguments: answer
RecallAsBefore = As before: { $answer }

# Stops every remembered answer until the turn ends
RecallStop = Stop

# Its hint under the pointer
RecallStopHint = You answer everything yourself until this turn ends.

# Lets the remembered answers speak again
RecallResume = Use them again

# Why a remembered answer is not given: the player stopped them
RecallPaused = Remembered answers are stopped this turn.

# Why a remembered answer is not given
RecallGone = The remembered target is not there.

# Why a remembered answer is not given
RecallSeveral = More than one target fits what you remembered.

# Why a remembered answer is not given
RecallSpent = An earlier trigger already destroys it.

# Why a remembered answer is not given
RecallOwnSide = This time the target is on your own side.

# Why a remembered answer is not given
RecallOtherController = Another player controls the target now.

# Why a remembered answer is not given
RecallKills = This time it is lethal.

# Why a remembered answer is not given
RecallKillsNoMore = This time it is not lethal.

# Why a remembered answer is not given
RecallCostsYou = It would cost you the game.

# Why a remembered answer is not given: the client cannot tell what the ability does, or how much life it takes
RecallUncounted = The client cannot work out what it would do now.

# Why a remembered answer is not given
RecallResponse = An opponent has something on the stack.

# Why a remembered answer is not given: the response is off the stack again
RecallResponded = An opponent has responded.

# Why a remembered answer is not given
RecallOtherChooser = You are deciding for another player.

# The list of everything remembered
RecallTitle = Remembered answers

# The empty list
RecallEmpty = Nothing yet. Press “Remember” beside an answer and it stands here.

# Under the list's title
RecallHow = The client gives these answers for you, and asks when something has changed.

# Empties the list
RecallForgetAll = Forget all

# The second press that empties the list
RecallForgetSure = Really forget all?

# Heading over the cards of a library search that were found before with the
# same card; also the title of that list where it can be forgotten.
# Arguments: card
OftenSearchedWith = Often searched with { $card }
# Button: forget what every search of this deck found.
ForgetDeckSearches = Forget all searches of this deck
