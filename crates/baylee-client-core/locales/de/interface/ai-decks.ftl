AiDecksTitle = Decks auswählen
AiDecksFixed = Ein festes Deck
AiDecksRandom = Zufällig aus mehreren
AiDecksFixedHint = Die KI spielt immer dieses Deck.
AiDecksRandomHint = Beim Start der Partie wird eines dieser Decks ausgelost. Vorher weiß niemand, welches.
AiDecksAllGroups = Alle
AiDecksPrecons = Fertige Decks
# Arguments: count
AiDecksOneOf =
    { $count ->
        [one] { $count } Deck
       *[other] Eines von { $count } Decks
    }
# Arguments: count, max
AiDecksChosen = { $count } von { $max } gewählt
AiDecksUse = Diese Decks nehmen
AiDecksUseOne = Dieses Deck nehmen
AiDecksPickFirst = Wähle mindestens ein Deck.
# Arguments: max
AiDecksFull = Eine KI kann höchstens { $max } Decks haben.
AiDecksOwn = Standarddeck
AiDecksFixOne = Ein festes Deck spielen
# Arguments: count
AiDecksAgain =
    { $count ->
        [one] Wieder ihr gemerktes Deck spielen
       *[other] Wieder eines ihrer { $count } gemerkten Decks spielen
    }
AiDecksRemember = Für diese KI merken
AiDecksRemembered = Dieselben Decks wie beim letzten Mal
AiDecksOneHere = Dieser Server nimmt nur ein Deck je KI an. Wählst du mehrere, wird sofort eines ausgelost.
AiDecksOnlyYours = Eine KI kann die Decks dieses Servers nicht spielen. Wähle aus deinen eigenen.
# Arguments: deck
AiDecksDrawnNow = Jetzt ausgelost: { $deck }. Dieser Server nimmt nur ein Deck je KI an.
AiDecksLoading = Weitere Decks werden geladen…
AiDecksNoSideboard = Ohne Sideboard
