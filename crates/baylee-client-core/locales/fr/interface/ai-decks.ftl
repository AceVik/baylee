AiDecksTitle = Choisir des decks
AiDecksFixed = Un deck fixe
AiDecksRandom = Au hasard parmi plusieurs
AiDecksFixedHint = L’IA joue toujours ce deck.
AiDecksRandomHint = Un de ces decks est tiré au sort au début de la partie. Personne ne sait lequel avant.
AiDecksAllGroups = Tous
AiDecksPrecons = Préconstruits
# Arguments: count
AiDecksOneOf =
    { $count ->
        [one] { $count } deck
       *[other] Un des { $count } decks
    }
# Arguments: count, max
AiDecksChosen = { $count } sur { $max } choisis
AiDecksUse = Utiliser ces decks
AiDecksUseOne = Utiliser ce deck
AiDecksPickFirst = Choisissez au moins un deck.
# Arguments: max
AiDecksFull = Une IA peut avoir jusqu’à { $max } decks.
AiDecksOwn = Deck par défaut
AiDecksFixOne = Jouer un deck fixe
# Arguments: count
AiDecksAgain =
    { $count ->
        [one] Rejouer son deck mémorisé
       *[other] Rejouer un de ses { $count } decks mémorisés
    }
AiDecksRemember = Mémoriser pour cette IA
AiDecksRemembered = Les mêmes decks que la dernière fois
AiDecksOneHere = Ce serveur accepte un seul deck par IA. Si vous en choisissez plusieurs, un deck est tiré tout de suite.
AiDecksOnlyYours = Une IA ne peut pas jouer les decks de ce serveur. Choisissez parmi les vôtres.
# Arguments: deck
AiDecksDrawnNow = Tiré maintenant : { $deck }. Ce serveur accepte un seul deck par IA.
AiDecksLoading = Chargement des autres decks…
AiDecksNoSideboard = Sans sideboard
