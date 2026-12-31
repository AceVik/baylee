# Several decks for an AI's chair, one of them drawn at the start
# (docs/client-lobby/teams.md §"Several decks for an AI").
AiDecksTitle = Choose decks
AiDecksFixed = One fixed deck
AiDecksRandom = Random from several
AiDecksFixedHint = The AI always plays this deck.
AiDecksRandomHint = One of these decks is drawn when the game starts. Nobody knows which one before that.
AiDecksAllGroups = All
AiDecksPrecons = Preconstructed
# Arguments: count
AiDecksOneOf =
    { $count ->
        [one] { $count } deck
       *[other] One of { $count } decks
    }
# Arguments: count, max
AiDecksChosen = { $count } of { $max } chosen
AiDecksUse = Use these decks
AiDecksUseOne = Use this deck
AiDecksPickFirst = Choose at least one deck.
# Arguments: max
AiDecksFull = An AI can have up to { $max } decks.
AiDecksOwn = Default deck
AiDecksFixOne = Play one fixed deck
# Arguments: count
AiDecksAgain =
    { $count ->
        [one] Play its { $count } remembered deck again
       *[other] Play one of its { $count } remembered decks again
    }
AiDecksRemember = Remember for this AI
AiDecksRemembered = Same decks as last time
# An older server takes one deck for an AI.
AiDecksOneHere = This server takes one deck per AI. If you choose several, one is drawn right away.
# Decks of the server's shelf were chosen before it was known that an older
# server cannot give them to an AI.
AiDecksOnlyYours = An AI cannot play this server's own decks. Choose from yours.
# Arguments: deck
AiDecksDrawnNow = Drawn now: { $deck }. This server takes only one deck per AI.
AiDecksLoading = Loading the other decks…
# On a deck an AI may be given: its main deck plays, its sideboard stays out,
# because this format has none. Short, in a tile's corner.
AiDecksNoSideboard = Without sideboard
