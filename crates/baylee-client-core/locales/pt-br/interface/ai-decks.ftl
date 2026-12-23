AiDecksTitle = Escolher decks
AiDecksFixed = Um deck fixo
AiDecksRandom = Aleatório entre vários
AiDecksFixedHint = A IA sempre joga com este deck.
AiDecksRandomHint = Um destes decks é sorteado no início da partida. Antes disso, ninguém sabe qual.
AiDecksAllGroups = Todos
AiDecksPrecons = Pré-construídos
# Arguments: count
AiDecksOneOf =
    { $count ->
        [one] { $count } deck
       *[other] Um de { $count } decks
    }
# Arguments: count, max
AiDecksChosen = { $count } de { $max } escolhidos
AiDecksUse = Usar estes decks
AiDecksUseOne = Usar este deck
AiDecksPickFirst = Escolha pelo menos um deck.
# Arguments: max
AiDecksFull = Uma IA pode ter até { $max } decks.
AiDecksOwn = Deck padrão
AiDecksFixOne = Jogar com um deck fixo
# Arguments: count
AiDecksAgain =
    { $count ->
        [one] Jogar de novo com o deck lembrado
       *[other] Jogar de novo com um dos { $count } decks lembrados
    }
AiDecksRemember = Lembrar para esta IA
AiDecksRemembered = Os mesmos decks da última vez
AiDecksOneHere = Este servidor aceita só um deck por IA. Se você escolher vários, um é sorteado na hora.
AiDecksOnlyYours = Uma IA não pode jogar os decks deste servidor. Escolha entre os seus.
# Arguments: deck
AiDecksDrawnNow = Sorteado agora: { $deck }. Este servidor aceita só um deck por IA.
AiDecksLoading = Carregando os outros decks…
AiDecksNoSideboard = Sem sideboard
