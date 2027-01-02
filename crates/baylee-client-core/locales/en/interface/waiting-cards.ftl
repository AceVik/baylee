# The red sign on a card no game takes yet, short enough for a tile.
CardNotYet = Not playable yet

# The red sign on a card that will not come.
CardNever = Will not come

# Why a card wears the red sign: nobody has written it yet.
CardNotYetTip = A deck may keep this card, but no game takes the deck until the card arrives or is replaced.

# Why a card wears the red sign: only part of what it says works.
CardInPartTip = Only part of what this card says works so far.

# Why a card will not come: it asks for a real hand, like flipping it onto the table.
CardNeverDexterity = This card is thrown or flicked by hand, which no screen can judge.

# Why a card will not come: it starts another game inside the game.
CardNeverSubgame = This card starts a second game inside the game.

# Why a card will not come: an Un-set card that leaves the rules on purpose.
CardNeverUnset = This card was printed for fun and steps outside the rules.

# Why a card will not come: it exists only in online games.
CardNeverDigital = This card was never printed on paper.

# Why a card will not come, for a reason only a newer server knows.
CardNeverOther = This card will not come.

# The pool filter: every card. A chip on a phone, a tooltip elsewhere.
OfferAll = All cards

# Tooltip of the pool filter that shows every card.
OfferAllTip = All cards, playable ones first

# The pool filter: only cards no game takes yet.
OfferMissing = Not playable yet only

# What else narrows the pool: only cards no game takes yet. In the middle of a line.
FilterChipMissing = not playable yet only

# Why a deck cannot be saved on an older server. $names the cards.
# Arguments: names
GatewayKeepsNoWaiting = This server is older and cannot keep these cards: { $names }. Replace them to save the deck here.

# Press on the red line of a deck: list only the cards that cannot be played yet.
DeckWaitingShow = Show them

# Press that lists the whole deck again.
DeckWaitingAll = Show the whole deck

# The button on a card no game takes: choose another one in its place.
CardReplace = Replace

# Tooltip of that button.
CardReplaceTip = Choose a card to play in its place

# The title of the sheet that trades a card for another.
# Arguments: card
ReplaceTitle = Replace { $card }

# Under that title: what one press does.
# Arguments: count
ReplaceHint =
    { $count ->
        [one] The card you choose takes its place.
       *[other] The card you choose takes the place of all { $count } copies.
    }

# The empty search box of that sheet; under it stand the closest cards.
ReplaceSearchHint = Search all playable cards

# That sheet when nothing fits.
ReplaceNone = No card fits. Try other words.

# Why a card is offered as a replacement: its rules text resembles the missing card's. Under a small picture.
ReplaceWhyWords = Similar text

# Why a card is offered as a replacement: it has the same mana value.
ReplaceWhyCost = Same cost

# Why a card is offered as a replacement: it has the same card type.
ReplaceWhyKind = Same type

# Under a card the player searched for that the deck's format or colours do not take.
ReplaceNotHere = Not legal in this deck

# Over the small pictures of the deck's other cards no game takes yet.
ReplaceMore = Also missing

# The toast after a card was replaced, with Undo beside it.
# Arguments: old, new
ReplaceDone = { $new } now stands in for { $old }.

# The button that opens the deck to replace the cards no game takes yet.
DeckRepair = Replace cards

# The title when a deck is turned away because of cards no game takes yet.
DeckNotReady = This deck is not ready

# Why a deck is turned away. The names are the cards', joined with commas.
# Arguments: cards
DeckNotReadyWhy = No game takes this deck yet. Not playable: { $cards }

# In the import's report, over the pictures of the cards no game takes yet.
ImportWaitingHint = They stay in your deck. Replace them to play now, or keep them until they arrive.

# A pleasant toast: an update brought the last card a stored deck was waiting for.
# Arguments: deck
DeckReadyNow = { $deck } can be played now: every card has arrived.

# Under "This deck is not ready" and the number of cards no game takes yet.
DeckNotReadyHint = Replace them to play now, or pick another deck.

# A section of the administration: the cards that lie in stored decks and that no game takes yet.
ManageSectionWanted = Wanted cards

# The wanted cards that can still be written. Also a figure over the list.
ManageWantedOpen = Still to come

# The wanted cards of which a part works already.
ManageWantedPart = Half done

# The wanted cards that will not come.
ManageWantedNever = Will not come

# A figure: how many stored decks hold a card no game takes yet.
ManageWantedDecks = Decks waiting

# A figure: to how many accounts those decks belong.
ManageWantedAccounts = Accounts waiting

# Under the figure of the cards still to come: how many of them work in part.
# Arguments: count
ManageWantedInPart =
    { $count ->
        [one] { $count } of them half done
       *[other] { $count } of them half done
    }

# How far a wanted card is: nothing of it works yet.
ManageWantedMissing = Missing

# Under the title of the list of wanted cards.
ManageWantedHow = Sums only, no names. Decks at Baylee Central are encrypted, so they count by account and not by deck. Copied as text, the list orders our next cards.

# The list of wanted cards is empty.
ManageWantedNone = No deck here waits for such a card.

# Under a card offered as a replacement: what it has in common with the missing one. At most 16 letters.
ReplaceWhyFrame = Type and cost

# How many of a deck's cards no game takes yet, where there is no room for a sentence: on a red button, or beside an hourglass in a narrow row.
# Arguments: count
DeckWaitingShort =
    { $count ->
        [one] { $count } not playable yet
       *[other] { $count } not playable yet
    }

# Under the figure of the accounts whose decks wait: how many of them have such a deck at Baylee Central.
# Arguments: count
ManageWantedCentral =
    { $count ->
        [one] { $count } with decks at Central
       *[other] { $count } with decks at Central
    }

# With a card no game takes yet: a card somebody has in a deck is written first. No promise and no date.
CardSoon = If it is in a deck, we build it first. It usually comes soon with an update.

# The same of the cards a deck waits for.
CardsSoon = We build cards that are in decks first. They usually come soon with an update.
