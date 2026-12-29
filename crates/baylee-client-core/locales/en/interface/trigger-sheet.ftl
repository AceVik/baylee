### Ordering a player's own triggers: the dialog, its rules and its counts.

# The head of the dialog that orders a player's triggers.
TriggerSortTitle = Order your triggers

# How many triggers wait.
# Arguments: count
TriggerSortCount =
    { $count ->
        [one] { $count } trigger
       *[other] { $count } triggers
    }

# Said where the order changes nothing.
TriggerSortSame = Any order comes out the same.

# Why a rule did not answer this time.
TriggerSortHeldLoss = Your rule would lose the game here, so you decide.

# Why a rule did not answer this time.
TriggerSortHeldWin = Your rule would miss a win here, so you decide.

# The order on show loses where another does not.
TriggerSortLoses = This order loses. The suggestion does not.

# The order on show gives a win away.
TriggerSortMisses = This order gives a win away. The suggestion wins.

# Folds the dialog to a bar.
TriggerSortLook = Look at the table

# Unfolds the dialog again.
TriggerSortBack = Back to the order

# A quick order: its tooltip.
TriggerSortSuggestedWay = Suggestion

# A quick order: its tooltip.
TriggerSortLastWay = As last time

# A quick order: its tooltip.
TriggerSortCameWay = As they came

# A quick order: its tooltip.
TriggerSortBySourceWay = By card

# A quick order: its tooltip.
TriggerSortOptionalWay = Optional first

# A quick order: its tooltip.
TriggerSortTargetsWay = With targets first

# A quick order: its tooltip.
TriggerSortLifeWay = My life gain first

# Goes forward again after an undo.
TriggerSortRedo = Redo

# Folds triggers of one ability into one row.
TriggerSortGroup = Group by ability

# The keys of the dialog: a name, then on each line a key and what it does,
# parted by a bar.
TriggerSortKeys =
    Keys
    Space | take a row up, or set it down
    ↑ ↓ | walk along the rows, or move the one taken up
    1–99 | go to a place, or put the row there
    Home End | to the ends
    Enter | confirm
    Shift+Enter | confirm an order that loses
    Esc | back to the suggestion
    M | how long it is remembered
    X | look at the table

# How far an order reaches: its name, or what the name says about itself.
TriggerReachOnce = Only this time

# How far an order reaches: its name, or what the name says about itself.
TriggerReachOnceTip = Nothing is kept.

# How far an order reaches: its name, or what the name says about itself.
TriggerReachSuggest = Remember

# How far an order reaches: its name, or what the name says about itself.
TriggerReachSuggestTip = Suggested the next time they wait together.

# How far an order reaches: its name, or what the name says about itself.
TriggerReachGame = Whole game

# How far an order reaches: its name, or what the name says about itself.
TriggerReachGameTip = Not asked again in this game, however many copies wait.

# How far an order reaches: its name, or what the name says about itself.
TriggerReachAlways = Always

# How far an order reaches: its name, or what the name says about itself.
TriggerReachAlwaysTip = Never asked again about exactly these abilities, in any game.

# Why "without asking" cannot be chosen.
# Arguments: card
TriggerNoRuleNameless = A rule could not recognise this trigger of { $card } again.

# Why "without asking" cannot be chosen.
# Arguments: card
TriggerNoRuleApart = A rule keeps all triggers of { $card } together, in the suggested order.

# Why "without asking" cannot be chosen.
TriggerNoRuleTooMany = Too many different abilities for one rule.

# What the numbers in the foot are: a name, then a sentence.
TriggerForecast =
    What it leads to
    Only what is certain. What a row leaves open, and what it sets off, is not in it.

# A player's life before and after.
# Arguments: who, from, to
TriggerForecastLife = { $who }: life { $from } → { $to }

# A player's poison counters afterwards.
# Arguments: who, to
TriggerForecastPoison = { $who }: { $to } poison

# Cards a player draws.
# Arguments: who, count
TriggerForecastCards = { $who }: cards drawn: { $count }

# A player is out of the game.
# Arguments: who
TriggerForecastFalls = { $who }: out of the game

# Several opponents to whom the same happens.
TriggerForecastEach = Each opponent

# A row about which something is still to be decided.
TriggerForecastOpen = Open until you choose

# A row below the one that ends the game.
TriggerForecastNever = The game is over before this

# How the order ends the game.
TriggerForecastWon = You win

# How the order ends the game.
TriggerForecastLost = You lose

# How the order ends the game.
TriggerForecastDrawn = A draw

# The counts this device keeps: a name, then where they are.
TriggerStats =
    Statistics
    Counted on this device and never sent.

# No count yet for this combination.
TriggerStatsNone = These wait together for the first time.

# How often the combination came up before.
TriggerStatsMet = These together

# How many questions rules answered.
TriggerStatsRules = Sorted by rules

# What sorted triggers brought in this game.
TriggerStatsBrought = Brought this game

# The note after a rule has answered.
# Arguments: count

# Lifts the rule: the player is asked from now on.
TriggerRuleAsk = Ask again

# What "Ask again" does.
TriggerRuleAskTip = The rule ends. Its order stays as the suggestion.

# A switch in the settings.
TriggerSettingNote = Say when a rule has ordered

# What the switch does.
TriggerSettingNoteTip = A short note over the table, with the way to be asked again.

# A choice in the settings.
TriggerSettingReach = After confirming an order

# How many rules the account keeps.
# Arguments: count
TriggerSettingRules = Rules without asking: { $count }

# The button that takes the suggestion instead of an order that loses.
TriggerSortTake = Use the suggestion

# The quiet button beside it: the order on show is sent all the same.
TriggerSortAnyway = Confirm anyway

# What that button does.
TriggerSortAnywayTip = This order is sent, and not remembered.

# Why nothing can be remembered for the order on show.
TriggerSortNotKept = An order that gives the game away is not remembered.

# Beside a row about which something is still to be decided: one short word.
TriggerForecastOpenCell = open

# How many triggers in the foot are still to be decided.
# Arguments: count
TriggerForecastOpenCount = { $count } open

# Why the suggestion stands as it does: the player sorted these so before.
# Arguments: times, of
TriggerSortQuoted = As { $times } of { $of } times.

# After the third time the same order was confirmed by hand in one game.
# Arguments: times, reach
TriggerSortOffer = Confirmed like this { $times } times. “{ $reach }” would spare you the question.

# A switch in the dialog and in the settings.
TriggerSkipSame = Never ask when it makes no difference

# What the switch does.
TriggerSkipSameTip = Only where nothing is left to choose and nobody can lose.

# The head of a column of counts: this game.
TriggerStatsGame = Game

# The head of a column of counts: every game.
TriggerStatsAll = All

# Over the orders the player has chosen before.
TriggerStatsOrders = How you sorted them

# Opens the list of rules.
TriggerRuleList = Rules

# Why a rule did not answer this time: it is not certain that it costs nothing.
TriggerSortHeldDoubt = Your rule might cost you the game here, so you decide.

# The order on show may lose; something is still open.
TriggerSortMayLose = This order may lose. The suggestion is safer.

# The order on show may give a win away; something is still open.
TriggerSortMayMiss = This order may give a win away. The suggestion may win.

# Why the suggestion stands as it does; something is still open.
TriggerOrderMayWin = This order may win: your opponent would fall first.

# Why the suggestion stands as it does; something is still open.
TriggerOrderMaySurvive = This order may keep you from losing.

# What the order leads to, as far as is known.
TriggerForecastMayWin = You may win

# What the order leads to, as far as is known.
TriggerForecastMayLose = You may lose

# What the order leads to, as far as is known.
TriggerForecastMayDraw = A draw is possible

# A line of a tooltip. A player may be out after this trigger.
# Arguments: who
TriggerForecastMayFall = { $who }: may be out of the game

# Stands where a number would: the player still has a choice to make. Very short.
TriggerForecastChoice = your choice

# Why there is no number: something in play decides it, or only the resolving does.
TriggerForecastUnknown = Only known once it resolves

# Beside the clock: what happens when the time runs out.
TriggerZeroShown = then this order

# Beside the clock: what happens when the time runs out.
TriggerZeroOffered = then as they came

# Over the first row on show, once the list has been scrolled.
# Arguments: count
TriggerMoreAbove = Further up: { $count }

# The head of the dialog while the player decides for somebody else.
# Arguments: who
TriggerForAnother = You decide for { $who }.

# A note over the table: a rule has ordered these cards, the first to resolve first.
# Arguments: order
TriggerRuleOrdered = Ordered: { $order }

# Beside the clock, in two lines: what happens when the time runs out, and what comes of it.
TriggerZeroLoses =
    then as they came:
    you lose

# Beside the clock, in two lines: what happens when the time runs out, and what comes of it.
TriggerZeroMayLose =
    then as they came:
    you may lose

# A row below the one that may end the game.
TriggerForecastMayNever = The game may be over before this
