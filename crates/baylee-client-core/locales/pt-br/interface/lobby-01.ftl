PlayerCount = { $count } jogadores
LobbyGuide = Escolha seu deck e entre ou abra uma mesa.
LobbyCounts =
    { $count } { $count ->
        [one] deck
       *[other] decks
    } · { $tables } { $tables ->
        [one] mesa correspondente
       *[other] mesas correspondentes
    }
PlayOffline = Jogar offline
PlayingOffline = Offline: seus decks e uma mesa com IA da casa
PlayTheHouse = Jogar contra a casa
SeatHouse = IA da casa
RoomPassword = SENHA DA SALA
PlayClearFilters = Limpar filtros
Join = Entrar
SeatToAi = → IA
SeatToOpen = → aberto
SeatToLlm = → modelo de linguagem
RoomLlmPlays = Modelo de linguagem: { $model }, esforço { $effort }
RoomLlmEffortOwn = o do próprio modelo
RoomLlmNoEfforts = Este modelo não tem esforço que esta versão possa nomear.
RoomLlmRemove = Remover modelo
RoomLlmStarting = Seu bridge ocupa o lugar quando a sala o indicar como aberto.
HostedEntry = Agente do gateway
HostedTitle = Agente do gateway para o lugar { $seat }
HostedIntro = Escolha um agente. O gateway envia os dados de jogo deste lugar ao provedor escolhido.
HostedAsking = Consultando o gateway…
HostedNone = Este gateway não oferece modelo hospedado agora.
HostedBackAt = retorna em { $time }
HostedNotNow = indisponível agora
HostedStarting = Iniciando…
HostedReady = Pronto
HostedFailed = Falha no modelo hospedado: { $reason }
HostedNoReason = nenhum motivo informado
HostedDataGoesTo = Dados do jogo vão para { $vendor }
HostedTakeBack = Retomar
GameLlmTitle = Lugares de modelos de linguagem (depuração: a partir da próxima decisão)
GameLlmHouse = IA da casa
SeatOpen = lugar { $seat } · aberto
SeatAi = lugar { $seat } · IA ({ $difficulty })
SeatTaken = lugar { $seat } · { $player }
SeatYours = lugar { $seat } · { $player } (você)
Seated = { $count }/{ $total } sentados
SeatCount = { $count } lugares
PlayAgain = Jogar novamente
PlayAsGuest = Jogar como visitante
JoiningAsGuest = entrando como visitante…
PlayingAsGuest = jogando como visitante
PlayingAgain = jogando novamente…
OpponentSatDown = um oponente sentou
GameEnded = o jogo terminou
RoomDraft = Configurações não salvas · aplique suas alterações antes de começar.
RoomTitle = Sua mesa
RoomName = Nome da sala
RoomRules = Regras e posição inicial
RoomHostHelp = Você organiza a mesa. Jogadores escolhem seus decks e confirmam que estão prontos.
RoomOfflineHelp = Escolha decks e força da IA. Ajuste as regras iniciais se quiser e inicie o jogo.
RoomGuestHelp = O anfitrião organiza a mesa. Escolha seu deck abaixo e marque que está pronto.
RoomPlayers = Jogadores e lugares
RoomLife = Vida inicial
RoomBoard = Buscar permanentes iniciais
RoomStartingCards = Cards iniciais · { $count }
RoomApply = Aplicar configurações
RoomLockHelp = Deixe em branco para manter a senha atual. Alterações entram em vigor ao aplicar.
RoomUnlock = Remover senha
RoomTemplate = Modelo inicial
RoomCardAppearance = Edição e acabamento
RoomCardCounters = Marcadores iniciais
RoomCounterKind = Tipo de marcador
RoomCounterHint = +1/+1, -1/-1, loyalty, lore, time, charge, poison, energy, rad, lifelink, level, flying, shadow, indestructible, hone; qualquer par +X/+Y ou -X/-Y; custom:ID
RoomAddCounter = Adicionar marcador
RoomRemoveCard = Remover card
RoomNoCardMatches = Nenhuma permanente correspondente.
RoomFast = Início com cinco terrenos
RoomPlanechase = Planechase · indisponível: cards planares e dado planar ainda não estão implementados.
RoomSuccession = Se o anfitrião sair, o jogador há mais tempo na sala assume.
RoomPickDeck = Escolha um deck
RoomDefault = Usar padrão
RoomNoDeck = Nenhum deck selecionado
PlayableOnly = Apenas jogáveis
GameLogTitle = Registro do jogo
GameLogEmpty = Nada aconteceu ainda
GameLogNewBelow = Novas linhas abaixo
GameLogLatest = Voltar ao mais recente
GameLogTurnLines =
    { $count ->
        [one] { $count } linha
       *[other] { $count } linhas
    }
SeatNumbered = Lugar { $seat }
SeatSideNone = sem equipe
SeatSide = equipe { $team }
GameClosedVerdict = O jogo foi encerrado
GameClosedReason = Um administrador encerrou: { $reason }
PlayFormatAlchemy = Alchemy
PlayFormatBrawl = Brawl
PlayFormatCommander = Commander
PlayFormatCompetitiveBrawl = Competitive Brawl
PlayFormatDuel = Duel Commander
PlayFormatFuture = Future Standard
PlayFormatGladiator = Gladiator
PlayFormatHistoric = Historic
PlayFormatLegacy = Legacy
PlayFormatModern = Modern
PlayFormatOathbreaker = Oathbreaker
PlayFormatOldschool = Old School
PlayFormatPauper = Pauper
PlayFormatPauperCommander = Pauper Commander
PlayFormatPenny = Penny Dreadful
HostedBusy = Todas as vagas ocupadas
HostedLimit = Cota esgotada
HostedChecking = Verificando conexão
HostedOff = Desativado pelo gateway
HostedAuth = O gateway precisa fazer login
HostedCheckFailed = Falha no teste de conexão
