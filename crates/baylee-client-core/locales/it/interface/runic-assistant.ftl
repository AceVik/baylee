RunicRewardDrain = Ogni avversario perde { $count } punti vita
RunicRewardScry = Profetizza { $count }
RunicRewardPlant =
    { $count ->
        [one] Crea { $count } pedina creatura Pianta verde 1/1
       *[other] Crea { $count } pedine creatura Pianta verdi 1/1
    }
RunicRewardDraw = Pesca una carta
RunicRewardSoldier =
    { $count ->
        [one] Crea { $count } pedina creatura Soldato bianca 1/1
       *[other] Crea { $count } pedine creatura Soldato bianche 1/1
    }
RunicRewardMana = Aggiungi un mana di un qualsiasi colore
RunicRewardGuard = Le creature che controlli prendono +0/+{ $count } fino alla fine del turno
RunicRewardPower = Le creature che controlli prendono +{ $count }/+0 fino alla fine del turno
RunicRewardLoot = Pesca una carta, poi scarta una carta
RunicAttackDrain = Ogniqualvolta una o più creature che controlli attaccano, ogni avversario perde 1 punto vita.
RunicDiscardLife = Ogniqualvolta scarti una carta, guadagni 1 punto vita.
FilterChipHideInDeck = non nel deck
FilterChipHideInSide = non nel sideboard
FilterResetAll = Reimposta filtri
FilterSectionSort = Ordina
FilterSectionQuery = Ricerca avanzata
PlatePlayerRank = Giocatore
PlateDeckRank = Deck
PlateTopAward = Medaglia migliore
PlateEstimated = Deck (stima)
PrivateDeckChanged = Questo deck è cambiato su un altro dispositivo. Carica la versione attuale prima di salvare.
PrivateDraftRecoveredCopy = Questo deck è cambiato su un altro dispositivo. Le modifiche non salvate sono state aperte come copia separata.
AiKindHouse = IA della casa
AiKindModel = modello linguistico
AiKindNet = IA Baylee
AiKindOther = IA
AiBadgeSpoken = Giocatore IA: { $label } ({ $kind })
# An AI account's name in a sentence.
# Arguments: name
AiNamed = { $name } (IA)
AiPlaysFair = Gioca dalla propria prospettiva, come te.
AiModelProvider = Il suo fornitore riceve le mosse delle partite che gioca.
AssistName = Assistente
AssistSearchHint = Descrivi cosa cerchi…
AssistTableHint = Descrivi il tuo tavolo…
AssistRefines = Affina il filtro attuale.
AssistTierLow = Veloce
AssistTierMedium = Bilanciato
AssistTierHigh = Approfondito
AssistVia = tramite { $provider } · { $left } di { $daily } oggi
AssistPrivacy = Il tuo testo viene inviato a { $provider }, un fornitore esterno, per essere elaborato.
AssistCreateFilter = Crea filtro
AssistFillTable = Compila tavolo
AssistCancel = Annulla
AssistProgress = { $secs } s su un massimo di { $limit } s
AssistCount = { $count } / { $limit }
AssistFilterSet = Filtro impostato.
AssistTableFilled = Tavolo compilato. Controlla i campi contrassegnati.
AssistUndo = Annulla
AssistMarked = Impostato dall’assistente
AssistTimeout = Ci è voluto troppo tempo. Prova con meno parole o «Veloce».
AssistUnreadable = La risposta non era utilizzabile. Prova altre parole.
AssistUnavailable = L’assistente non è disponibile al momento.
AssistNeedsCentral = L’assistente richiede un account Baylee Central. Accedi per usarlo.
AssistNotOffered = Baylee Central non offre l’assistente al momento.
AssistRunning = Una richiesta è ancora in corso. Un momento.
AssistExhausted = Esaurito per oggi. Altro domani.
AssistBusy = Ora è occupato. Riprova tra poco.
AssistFailed = Non ha funzionato. Riprova.
AssistDeckOffer = Chiedi all’IA di identificare carte ed edizioni. Controlla la lista prima di accettarla.
AssistReadDeck = Leggi con l’assistente
AssistDeckTooLong = L’assistente legge al massimo 60.000 caratteri. Incolla meno testo.
AssistDeckRead = Letto dall’assistente. Righe: { $count } · Carte: { $copies }. Può sbagliare: controlla la lista prima di accettarla.
AssistDeckTook = Importato con l’assistente. Righe: { $count } · Carte: { $copies }
AssistNoDeck = L’assistente non ha trovato una lista deck in questo testo.
