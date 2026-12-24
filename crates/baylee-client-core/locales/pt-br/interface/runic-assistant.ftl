RunicRewardDrain = Cada oponente perde { $count } de vida
RunicRewardScry = Vidência { $count }
RunicRewardPlant =
    { $count ->
        [one] Crie { $count } ficha de criatura Planta verde 1/1
       *[other] Crie { $count } fichas de criatura Planta verde 1/1
    }
RunicRewardDraw = Compre um card
RunicRewardSoldier =
    { $count ->
        [one] Crie { $count } ficha de criatura Soldado branca 1/1
       *[other] Crie { $count } fichas de criatura Soldado branca 1/1
    }
RunicRewardMana = Adicione um mana de qualquer cor
RunicRewardGuard = Criaturas que você controla recebem +0/+{ $count } até o final do turno
RunicRewardPower = Criaturas que você controla recebem +{ $count }/+0 até o final do turno
RunicRewardLoot = Compre um card e depois descarte um card
RunicAttackDrain = Toda vez que uma ou mais criaturas que você controla atacam, cada oponente perde 1 ponto de vida.
RunicDiscardLife = Toda vez que você descarta um card, você ganha 1 ponto de vida.
FilterChipHideInDeck = fora do deck
FilterChipHideInSide = fora do sideboard
FilterResetAll = Redefinir filtros
FilterSectionSort = Ordenar
FilterSectionQuery = Consulta de busca avançada
PlatePlayerRank = Jogador
PlateDeckRank = Deck
PlateTopAward = Maior emblema
PlateEstimated = Deck (estimativa)
PrivateDeckChanged = Este deck mudou em outro dispositivo. Carregue a versão atual antes de salvar.
PrivateDraftRecoveredCopy = Este deck mudou em outro dispositivo. Suas alterações não salvas foram abertas como cópia separada.
AiKindHouse = IA da casa
AiKindModel = modelo de linguagem
AiKindNet = Baylee AI
AiKindOther = IA
AiBadgeSpoken = Jogador de IA: { $label } ({ $kind })
# An AI account's name in a sentence.
# Arguments: name
AiNamed = { $name } (IA)
AiPlaysFair = Ele joga com sua própria visão, como você.
AiModelProvider = Seu provedor recebe as jogadas dos jogos que disputa.
AssistName = Assistente
AssistSearchHint = Descreva o que procura…
AssistTableHint = Descreva sua mesa…
AssistRefines = Refina seu filtro atual.
AssistTierLow = Rápido
AssistTierMedium = Equilibrado
AssistTierHigh = Detalhado
AssistVia = via { $provider } · { $left } de { $daily } hoje
AssistPrivacy = Seu texto é enviado a { $provider }, um provedor externo, para processamento.
AssistCreateFilter = Criar filtro
AssistFillTable = Preencher mesa
AssistCancel = Cancelar
AssistProgress = { $secs } s de no máximo { $limit } s
AssistCount = { $count } / { $limit }
AssistFilterSet = Filtro definido.
AssistTableFilled = Mesa preenchida. Confira os campos marcados.
AssistUndo = Desfazer
AssistMarked = Definido pelo assistente
AssistTimeout = Demorou demais. Tente menos palavras ou “Rápido”.
AssistUnreadable = A resposta não pôde ser usada. Tente outras palavras.
AssistUnavailable = O assistente não está disponível agora.
AssistNeedsCentral = O assistente precisa de uma conta Baylee Central. Entre para usá-lo.
AssistNotOffered = O Baylee Central não oferece o assistente agora.
AssistRunning = Uma solicitação ainda está em andamento. Um momento.
AssistExhausted = Limite de hoje esgotado. Amanhã tem mais.
AssistBusy = Está ocupado agora. Tente novamente em instantes.
AssistFailed = Não deu certo. Tente novamente.
AssistDeckOffer = Peça à IA para identificar cards e edições. Confira a lista antes de aceitá-la.
AssistReadDeck = Ler com o assistente
AssistDeckTooLong = O assistente lê no máximo 60.000 caracteres. Cole menos.
AssistDeckRead = Lido pelo assistente. Linhas: { $count } · Cards: { $copies }. Ele pode interpretar errado: confira a lista antes de aceitá-la.
AssistDeckTook = Importado com o assistente. Linhas: { $count } · Cards: { $copies }
AssistNoDeck = O assistente não encontrou uma lista de deck neste texto.
