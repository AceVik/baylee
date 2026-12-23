AiDecksTitle = Elegir decks
AiDecksFixed = Un deck fijo
AiDecksRandom = Al azar entre varios
AiDecksFixedHint = La IA juega siempre con este deck.
AiDecksRandomHint = Al empezar la partida se sortea uno de estos decks. Antes nadie sabe cuál.
AiDecksAllGroups = Todos
AiDecksPrecons = Preconstruidos
# Arguments: count
AiDecksOneOf =
    { $count ->
        [one] { $count } deck
       *[other] Uno de { $count } decks
    }
# Arguments: count, max
AiDecksChosen = { $count } de { $max } elegidos
AiDecksUse = Usar estos decks
AiDecksUseOne = Usar este deck
AiDecksPickFirst = Elige al menos un deck.
# Arguments: max
AiDecksFull = Una IA puede tener hasta { $max } decks.
AiDecksOwn = Deck predeterminado
AiDecksFixOne = Jugar con un deck fijo
# Arguments: count
AiDecksAgain =
    { $count ->
        [one] Volver a jugar con su deck guardado
       *[other] Volver a jugar con uno de sus { $count } decks guardados
    }
AiDecksRemember = Recordar para esta IA
AiDecksRemembered = Los mismos decks que la última vez
AiDecksOneHere = Este servidor acepta un solo deck por IA. Si eliges varios, se sortea uno al momento.
AiDecksOnlyYours = Una IA no puede jugar los decks de este servidor. Elige entre los tuyos.
# Arguments: deck
AiDecksDrawnNow = Sorteado ahora: { $deck }. Este servidor acepta un solo deck por IA.
AiDecksLoading = Cargando los demás decks…
AiDecksNoSideboard = Sin sideboard
