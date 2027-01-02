### The zone dialog: a question that waits, and the ways to leave it for a while.

# A question of this seat's waits, and the player pressed something else.
GuardAnswerFirst = Answer the question first: it is waiting for you.

# The question is put aside, and the player pressed something that would answer it.
GuardPutAside = The question is put aside. Open it again to answer.

# The game does not offer what the player asked for, now.
GuardNotOffered = The game does not offer that right now.

# A press on a card the question does not take, where its own words say whose
# it must be (Cyclonic Rift: "you don't control").
TargetMustBeTheirs = Only something you don’t control can be chosen.

# The same where the card must be your own.
TargetMustBeYours = Only something you control can be chosen.

# On the bar a question leaves behind when it is put aside: opens it again.
GuardBack = Back to the choice

# On that bar: the card that asks.
# Arguments: card
GuardBy = by { $card }

# The button that puts a question aside, on hover.
GuardAsideTip = Put aside to look at the table. Your choice stays.

# Asked after the first press on "None", where there was something to take.
# Beside it stand "Back" and "None".
GuardNoneSure = Really none?

# In the dialog's list of piles: the top cards of a library this seat knows.
BrowseKnown = Known

# The scales, the two columns and the strip above the list.
BrowseCompare = Compare cards
BrowseEndCompare = End comparison
BrowseSides = Show piles side by side
BrowseGather = Which cards do you want to compare? Choose 2 to 4.
BrowseGatherTwo = Which two cards do you want to compare?
# Arguments: card
BrowseCompareWith = Compare { $card } with …
BrowseCompareMore = Add another card
BrowseCompareRemove = Remove from comparison

# The button that lets the dialog fill the table, on hover, and the way back.
BrowseGrow = Make it large
BrowseShrink = Back to its size

# In the row of chosen cards, while there are none.
BrowseTakenNone = Nothing chosen yet

# The cross on a chosen card, on hover: takes it out of the answer.
BrowsePutBack = Put back

# Takes every card that is offered, where all of them may be taken.
# Arguments: count
BrowseTakeAll = Take all { $count }

# Beside the chosen cards: how many the answer still needs.
# Arguments: count
BrowseStillMissing = { $count } more

# Over a pile looked at while the question is about another.
BrowsePeek = Only to look at

# Over the cards the question lets the player choose. Its count follows.
BrowseOffered = Can be chosen

# Over the cards of the same pile the question does not take.
BrowseOthers = Cannot be chosen

# The question asks for a card and the pile has none it would take.
BrowseNothingHere = Nothing here can be chosen.

# The name of a tray: cards that stay on top of the library. Very short.
ArrangeTop = Top

# The name of a tray: cards that go to the bottom of the library. Very short.
ArrangeBottom = Bottom

# On several equal cards, on hover: chooses one more of them, or one fewer.
BrowseOneMore = One more

BrowseOneFewer = One fewer

# A filter of a pile: cards that came since the player last looked there.
FlagNew = new

# A filter of a pile: cards this player can cast or play from there now.
FlagCastable = playable now

# A filter of a question: cards already chosen.
FlagTaken = chosen

# A filter of a pile: every card but basic lands.
ChipNonbasic = Nonbasic

# On a filter button that reads "≤ 3", on hover.
# Arguments: value
ChipAtMost = Mana value { $value } or less

# On a small "+4" behind the filter buttons, on hover.
ChipsMore = More filters

# Beside a card in a pile: when it came there and from where.
# Arguments: turn, from
RowCame = Turn { $turn } · { $from }

# Beside a card in exile: the permanent that holds it there.
# Arguments: card
RowExiledWith = exiled with { $card }

# Beside a card in a pile: this player can cast or play it from there now.
RowPlayable = playable from here

# Under the kinds of a very small pile: the mana values in it, lowest first.
# Arguments: values
FiguresCosts = Mana values { $values }

# The creatures of a pile, by their printed numbers. The largest is named after it.
# Arguments: count, power, size, card
FiguresCreatures =
    { $count ->
        [one] One creature with power { $power }: { $size } { $card }
       *[other] { $count } creatures with { $power } power together, the largest { $size } { $card }
    }

# Under the line on the creatures: the numbers are the printed ones.
FiguresPrinted = Printed values

# A gauge of a graveyard: how many of the cards a mechanic asks for lie there. The name is the mechanic's.
# Arguments: name, have, need
GaugeCards = { $name }: { $have } of { $need } cards

# The same, counted in card types.
# Arguments: name, have, need
GaugeTypes = { $name }: { $have } of { $need } card types

# The same, counted in permanent cards.
# Arguments: name, have, need
GaugePermanents = { $name }: { $have } of { $need } permanent cards

# The same, counted in instants and sorceries.
# Arguments: name, have, need
GaugeSpells = { $name }: { $have } of { $need } instants and sorceries

# How many cards of a graveyard can pay for a card that takes them from there. The name is the mechanic's.
# Arguments: name, card, have
GaugeFuel = { $name }, { $card }: up to { $have } cards can pay

# A card that can be cast from the graveyard by exiling others. The name is the mechanic's.
# Arguments: name, card, need, have
GaugeOthers = { $name }, { $card }: needs { $need } others, { $have } are here

# The heading over the chances of the player's own library.
OddsLibrary = Your library

# How many lands are left in the player's own library.
# Arguments: count, cards
OddsLands =
    { $count ->
        [one] 1 land is left among { $cards } cards
       *[other] { $count } lands are left among { $cards } cards
    }

# The same where some cards may lie elsewhere unseen, in a face-down pile for one.
# Arguments: count, cards
OddsUnseen =
    { $count ->
        [one] 1 land is left among your { $cards } unseen cards
       *[other] { $count } lands are left among your { $cards } unseen cards
    }

# How many copies of one card are left in the player's own library.
# Arguments: card, count
OddsCard = { $card }: { $count } left

# The heading over the chances to draw a land.
OddsLand = Chance of a land

# The heading over the chances to draw one card the player pointed out.
# Arguments: card
OddsOneCard = Chance of { $card }

# Beside a chance: with the next card.
OddsNext = Next card

# Beside a chance: with one of the next three cards.
OddsNextThree = Next three cards

# Beside a chance: by the player's draw in that turn, one card a turn.
# Arguments: turn
OddsByTurn = By turn { $turn }

# Under the chances.
OddsPlain = One card per draw step; extra draws are not counted.

# The player knows what lies on top of the own library.
# Arguments: card
OddsKnown = You know the next card: { $card }.

# No copy of the chosen card, or no land, is left.
OddsNone = None left in your library.

# Shown in place of the chances where counting would mislead.
OddsForeign = Cards from outside your list are in here. Odds would be a guess.

# One of the two things the assistant beside a list does: words into a filter.
ZoneHelpFilter = Filter

# The other one: a question about the cards of the list. Also on the button that sends it.
ZoneHelpCards = Ask

# On the wand in the search box, on hover.
ZoneHelpWand = Filter in your own words

# In the empty field of a question about the cards.
ZoneHelpHint = Ask about these cards …

# A ready question to the assistant while the game asks to choose cards.
ZoneHelpTake = What would you take, and why?

# A ready question to the assistant.
ZoneHelpAgainst = What helps against the board across?

# A ready question to the assistant while the game asks to discard, sacrifice or pay with cards.
ZoneHelpLeast = What do I miss least?

# A ready question to the assistant while cards go to the top or the bottom of a library.
ZoneHelpTop = What belongs on top?

# A ready question to the assistant while the player only looks at a pile.
ZoneHelpBack = What is worth getting back?

# A ready question to the assistant while two cards are chosen.
ZoneHelpTogether = How do these two work together?

# A ready question to the assistant about the card pointed at.
# Arguments: card
ZoneHelpExplain = Explain { $card }

# A ready question to the assistant about what the game asks.
ZoneHelpAsked = What is being asked here?

# A ready filter in words.
ZoneHelpUntapped = Lands that enter untapped

# A ready filter in words.
ZoneHelpFliers = Creatures with flying, mana value 3 or less

# A ready filter in words.
ZoneHelpAnswers = Cards that destroy an enchantment

# Beside the questions to the assistant at a table with other people: it explains there and recommends nothing.
ZoneHelpNoAdvice = It gives advice only where no other person plays.

# Why the assistant cannot be asked: the clock of this decision is nearly out.
ZoneHelpShort = Too little time left for a question.

# The question to the assistant held too much text.
ZoneHelpTooMany = Too many cards for one question. Narrow the list with the search first.

# While the assistant works: the player’s time for this decision goes on.
ZoneHelpClock = Your time keeps running.

# What goes along with a question that explains.
ZoneHelpSendsCards = Sent along: what the game asks, and the cards you point at.

# What goes along with a question that asks for advice.
ZoneHelpSendsBoard = Sent along: these cards, your hand, the board and the life totals. No names.

# Under every answer of the assistant.
ZoneHelpErrs = From the assistant. It can be wrong.

# Takes the assistant’s answer and its marks on the cards away.
ZoneHelpClear = Remove marks

# The list was longer than one question can be.
# Arguments: seen, all
ZoneHelpSaw = It saw { $seen } of { $all } cards.

# On a card the assistant marked, on hover.
# Arguments: why
ZoneHelpMark = Assistant: { $why }

# The player tried to choose one more card, and the answer holds as many as it may.
GuardFull = That is as many as may be chosen. Put one back first.
