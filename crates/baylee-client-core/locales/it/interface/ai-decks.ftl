AiDecksTitle = Scegli i deck
AiDecksFixed = Un deck fisso
AiDecksRandom = A caso tra più deck
AiDecksFixedHint = L’IA gioca sempre questo deck.
AiDecksRandomHint = All’inizio della partita viene sorteggiato uno di questi deck. Prima nessuno sa quale.
AiDecksAllGroups = Tutti
AiDecksPrecons = Precostruiti
# Arguments: count
AiDecksOneOf =
    { $count ->
        [one] { $count } deck
       *[other] Uno di { $count } deck
    }
# Arguments: count, max
AiDecksChosen = { $count } di { $max } scelti
AiDecksUse = Usa questi deck
AiDecksUseOne = Usa questo deck
AiDecksPickFirst = Scegli almeno un deck.
# Arguments: max
AiDecksFull = Un’IA può avere fino a { $max } deck.
AiDecksOwn = Deck predefinito
AiDecksFixOne = Gioca un deck fisso
# Arguments: count
AiDecksAgain =
    { $count ->
        [one] Rigioca il suo deck memorizzato
       *[other] Rigioca uno dei suoi { $count } deck memorizzati
    }
AiDecksRemember = Ricorda per questa IA
AiDecksRemembered = Gli stessi deck dell’ultima volta
AiDecksOneHere = Questo server accetta un solo deck per IA. Se ne scegli più di uno, il sorteggio avviene subito.
AiDecksOnlyYours = Una IA non può giocare i deck di questo server. Scegli tra i tuoi.
# Arguments: deck
AiDecksDrawnNow = Sorteggiato ora: { $deck }. Questo server accetta un solo deck per IA.
AiDecksLoading = Caricamento degli altri deck…
AiDecksNoSideboard = Senza sideboard
