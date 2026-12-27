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

# The keys of the dialog, on its help icon: a name, then a sentence.
TriggerSortKeys =
    Keys
    Space takes a row up, arrows or its new number place it, Home and End go to the ends. Enter confirms, Esc goes back.

# What the control beside Confirm sets.
TriggerSortReach = After confirming

# How far an order reaches: its name, or what the name says about itself.
TriggerReachOnce = Only this time

# How far an order reaches: its name, or what the name says about itself.
TriggerReachOnceTip = Nothing is kept.

# How far an order reaches: its name, or what the name says about itself.
TriggerReachSuggest = Remember

# How far an order reaches: its name, or what the name says about itself.
TriggerReachSuggestTip = Suggested the next time they wait together.

# How far an order reaches: its name, or what the name says about itself.
TriggerReachGame = This whole game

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

# A count in this game and one in all.
# Arguments: game, all
TriggerStatsSplit = { $game } this game · { $all } in all

# The note after a rule has answered.
# Arguments: count
TriggerRuleSorted =
    { $count ->
        [one] { $count } trigger ordered by your rule
       *[other] { $count } triggers ordered by your rule
    }

# Lifts the rule: the player is asked from now on.
TriggerRuleAsk = Ask again

# What "Ask again" does.
TriggerRuleAskTip = The rule ends. Its order stays as the suggestion.

# A rule in the list of what is remembered.
# Arguments: reach
TriggerRuleHead = Sorted without asking · { $reach }

# A switch in the settings.
TriggerSettingNote = Say when a rule has ordered

# What the switch does.
TriggerSettingNoteTip = A short note over the table, with the way to be asked again.

# A choice in the settings.
TriggerSettingReach = After confirming an order

# How many rules the account keeps.
# Arguments: count
TriggerSettingRules = Rules without asking: { $count }
