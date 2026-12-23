RoomStepsHint = Diga o que deve mudar na mesa. Você vê cada alteração antes e decide. A IA recebe suas palavras e os lugares em números, e nomes só onde você os escreve.
RoomStepsPrompt = ex.: Sente as duas equipes alternadas
RoomStepsMore = O que deve ser diferente?
RoomStepsTitle = Proposta
RoomStepsGroupLeaves = Remover da mesa
RoomStepsGroupSeats = Lugares e equipes
RoomStepsGroupPlayers = IAs e decks
RoomStepsGroupRules = Regras e início
RoomStepsGroupRoom = Sala
RoomStepsGroupHost = Novo anfitrião
RoomStepsNow = Agora
RoomStepsThen = Depois
# Arguments: what, from, to
RoomStepsChange = { $what }: { $from } → { $to }
# Arguments: seat
RoomStepsSeat = Lugar { $seat }
# Arguments: seat
RoomStepsAiAt = IA no lugar { $seat }
RoomStepsSeating = Nova disposição
RoomStepsSpread = Sentar as equipes alternadas
# Arguments: player
RoomStepsFix = { $player } fica neste lugar
# Arguments: player
RoomStepsUnfix = { $player } pode trocar de lugar de novo
# Arguments: player, what
RoomStepsStart = { $player } começa com { $what }
# Arguments: player, what
RoomStepsStartMore = { $player } começa também com { $what }
RoomStepsCardUnknown = uma carta desconhecida
# Arguments: player
RoomStepsStartPlain = { $player } começa pelas regras, sem extras
# Arguments: player, other
RoomStepsStartLike = { $player } começa como { $other }
# Arguments: player, decks
RoomStepsDeck = Deck para { $player }: { $decks }
# Arguments: count, player, decks
RoomStepsDecks =
    { $count ->
        [one] Deck para { $player }: { $decks }
        [many] { $count } decks para { $player }, um é sorteado: { $decks }
       *[other] { $count } decks para { $player }, um é sorteado: { $decks }
    }
# Arguments: player
RoomStepsDeckOwn = { $player } joga com seu deck padrão
# Arguments: player
RoomStepsRemove = Remover { $player } da mesa
# Arguments: player
RoomStepsRemoveNote = { $player } saberá que foi você e poderá se sentar de novo.
# Arguments: player
RoomStepsHost = { $player } passa a ser o anfitrião
# Arguments: player
RoomStepsHostNote = Depois disso, só { $player } poderá organizar esta sala e devolvê-la.
RoomStepsReady = Você está pronto
RoomStepsNotReady = Você não está pronto
RoomStepsBegin = Iniciar a partida
RoomStepsModel = Modelo de IA
RoomStepsAlready = Já está assim
RoomStepsForGood = Definitivo
RoomStepsNews = Verificado de novo
RoomStepsNoRemove = Para remover alguém, diga isso claramente e indique a pessoa.
RoomStepsNoPlayerDeck = Cada jogador escolhe o próprio deck.
RoomStepsNoPlayerName = Cada jogador escolhe o próprio nome.
RoomStepsNoPlayerReady = Cada jogador diz por si quando está pronto.
# Arguments: control
RoomStepsNoPassword = Só você define a senha, em “{ $control }”.
RoomStepsNoClock = O relógio não pode ser alterado em uma sala aberta.
RoomStepsNoSpectators = Os espectadores não podem ser alterados em uma sala aberta.
RoomStepsNoCardDetails = Você ajusta à mão os marcadores e as imagens das cartas iniciais.
RoomStepsNoOwnModel = Você conecta e desconecta a sua própria IA à mão.
RoomStepsNoLeave = Você mesmo sai da sala.
RoomStepsNoUnclear = Uma parte não ficou clara. Diga de outro jeito.
RoomStepsNoStart = A partida só começa se você disser isso com clareza.
RoomStepsNoOther = A sala não tem ajuste para isso.
RoomStepsNoSeat = Este lugar não existe.
RoomStepsNoGone = Outra pessoa já ocupa esse lugar.
RoomStepsNoTaken = Um jogador ocupa este lugar.
RoomStepsNoNobody = Ninguém ocupa este lugar.
RoomStepsNoModelMove = Um modelo de IA fica no seu lugar.
RoomStepsNoMoves = Ninguém pode ser movido nesta sala.
RoomStepsNoTeams = Ainda não há duas equipes.
RoomStepsNoPersonStays = Um jogador perderia o lugar.
RoomStepsNoGiantSeats = Gigante de Duas Cabeças tem quatro lugares.
RoomStepsNoGiantLife = Gigante de Duas Cabeças começa com 30 ou 60 pontos de vida, iguais para todos.
RoomStepsNoCard = O cliente não conhece uma destas cartas.
RoomStepsNoManyCards = Cartas iniciais demais para um lugar.
RoomStepsNoDeck = Nenhum deck adequado encontrado.
# Arguments: deck
RoomStepsNoDeckFits = “{ $deck }” não serve para esta sala.
RoomStepsNoOneDeck = Você joga com exatamente um deck.
RoomStepsNoManyDecks = Decks demais para uma IA.
RoomStepsNoOldServer = Este servidor ainda não consegue fazer isso.
RoomStepsNoWhichModel = Diga qual modelo de IA você quer.
RoomStepsNoModel = Nenhum modelo de IA está disponível aqui.
RoomStepsNoName = Este nome não é permitido.
RoomStepsNoTeam = Esta equipe não existe.
RoomStepsNoPerson = Só um jogador pode ser o anfitrião.
RoomStepsNoLocal = Isso só funciona em uma sala de um servidor.
RoomStepsNoReady = Nem todos estão prontos.
RoomStepsNoHostReady = Com um deck você está sempre pronto. A partida espera você iniciar.
RoomStepsNoFreeSeats = Ainda há um lugar livre.
RoomStepsNoOneSide = Todos ficariam na mesma equipe.
RoomStepsNoWay = A sala não permite isso.
# Arguments: count
RoomStepsAccept =
    { $count ->
        [one] Aceitar { $count } alteração
        [many] Aceitar { $count } alterações
       *[other] Aceitar { $count } alterações
    }
RoomStepsRefuse = Recusar
RoomStepsRefused = Recusado, nada mudou. Diga o que deve ser diferente.
RoomStepsChanged = A sala mudou. As linhas marcadas foram verificadas de novo.
# Arguments: piece
RoomStepsUnsure = Não entendi “{ $piece }” como o nome de um jogador, porque aqui é ambíguo. Diga o lugar.
RoomStepsNothing = O assistente não encontrou nada para mudar.
RoomStepsDraft = Salve ou descarte primeiro as suas próprias alterações.
RoomStepsAsking = O assistente ainda está pensando.
RoomStepsNoLine = Nenhuma alteração possível está selecionada.
RoomStepsNoEffect = Juntas, estas alterações deixam a sala como está.
# Arguments: done, count
RoomStepsRunning = Passo { $done } de { $count }
RoomStepsStopping = Para depois desta alteração
RoomStepsStop = Parar
# Arguments: count
RoomStepsDone =
    { $count ->
        [one] { $count } alteração feita
        [many] { $count } alterações feitas
       *[other] { $count } alterações feitas
    }
RoomStepsUndone = Desfeito. A sala está como antes.
RoomStepsUndonePart = Desfeito, exceto isto:
RoomStepsStayPlayer = Um jogador que saiu não volta sozinho.
RoomStepsStayModel = Um modelo de IA que saiu não volta sozinho.
RoomStepsStayDecks = Este aparelho não conhece os decks anteriores da IA.
RoomStepsStayOwnDeck = Seu próprio deck fica como está agora.
RoomStepsStayList = Este aparelho não conhece a lista de banimentos anterior.
RoomStepsStayReady = Os jogadores precisam dizer de novo que estão prontos.
# Arguments: done, count
RoomStepsStopped = Parado. Passos feitos: { $done } de { $count }.
# Arguments: change
RoomStepsStoppedAt = Não feito: { $change }
# Arguments: change
RoomStepsOpen = Sem confirmação: { $change }
RoomStepsStopRefused = A sala não aceitou.
RoomStepsStopLost = Não foi possível falar com o servidor. A mudança pode ter sido feita.
RoomStepsStopUnseen = A sala ainda não mostra esta mudança. Ela pode ter sido feita.
RoomStepsStopChanged = Outra pessoa mudou a sala nesse meio-tempo.
RoomStepsStopHost = Você parou.
# Arguments: control
RoomStepsPassword = Senhas nunca vão para a IA. A sua você define em “{ $control }”.
RoomStepsTurns = Alternar equipes
RoomStepsTurnsWords = Sente as equipes alternadas
RoomStepsTeams = Duas equipes
RoomStepsTeamsWords = Forme duas equipes, sentadas alternadas
RoomStepsFill = Completar com IAs
RoomStepsFillWords = Dê os lugares livres a IAs com decks adequados
RoomStepsQuick = Partida mais curta
RoomStepsQuickWords = Comecem com 30 pontos de vida e um mulligan grátis
