UpdateCopied = Copiado
UpdateNoSpace = Espaço livre insuficiente para instalar esta atualização ({ $need } necessário, { $free } livre).
UpdateHintNetwork = Confira sua conexão; Baylee retoma de onde parou.
UpdateHintServer = O servidor de download retornou um erro; tentar novamente em instantes costuma ajudar.
UpdateStatAverage = média { $rate }
UpdateStatPeak = pico { $rate }
UpdateStatStreams =
    { $count ->
        [one] { $count } conexão
       *[other] { $count } conexões
    }
UpdateStatResumed = retomado em { $size }
UpdateRetrying = Problema de conexão ({ $why }) – nova tentativa em { $secs } s, tentativa { $attempt } de { $of }
UpdateConnecting = Conectando…
UpdateRetryNow = Reconectando (tentativa { $attempt } de { $of })…
UpdateTransferSpeed = Taxa de transferência
UpdateTookSeconds = { $secs } s
UpdateTookMinutes = { $mins } min { $secs } s
UpdateAgoNow = agora
UpdateAgoMinutes = há { $count } min
UpdateAgoHours = há { $count } h
UpdateAgoDays =
    { $count ->
        [one] há { $count } dia
       *[other] há { $count } dias
    }
UpdateLastChecked = Última verificação { $when }
UpdateDetailVersion = Versão: { $from } → { $to }
UpdateDetailTarget = Destino: { $target }
UpdateDetailSize = Tamanho: { $size }
UpdateDetailPublished = Publicado: { $date }
UpdateDetailVerified = Assinatura verificada (Ed25519 + SHA-256)
UpdateDetailTook = Transferência: { $elapsed } · média { $avg } · pico { $peak }
UpdateDetailRetries =
    { $count ->
        [one] { $count } nova tentativa
       *[other] { $count } novas tentativas
    }
SignOut = Sair da conta
DeleteAccount = Excluir conta
DeleteAccountQuestion = Excluir a conta { $account }?
DeleteAccountHint = A conta, seus decks e configurações serão removidos permanentemente deste gateway, e todos os dispositivos conectados serão desconectados. Digite sua senha para confirmar.
DeleteGuestHint = O visitante, seus decks e configurações serão removidos permanentemente deste gateway.
DeleteAccountConfirm = Excluir permanentemente
DeleteAccountNeedsPassword = sua senha, por favor
YourDecks = Seus decks
NewDeck = Novo deck
NewDeckShort = Deck
AddStarterDeck = Adicionar deck inicial
NoDecksYet = nenhum deck ainda – adicione o deck inicial
Edit = Editar
Delete = Excluir
Tables = Mesas
Search = BUSCAR
SearchTables = Mesa ou anfitrião…
SearchCards = Nome, tipo, texto…
DoSearch = Buscar
Refresh = Atualizar
OpenATableFor = Abrir uma mesa para
NoTablesOpen = As mesas estão tranquilas por enquanto. Abra a sua e convide alguém para jogar.
OfflineReadyToPlay = Jogue contra a IA da casa agora ou crie uma mesa para escolher lugares e equipes.
GatewayUnreachable = O gateway não está respondendo. Tentando novamente…
GatewayBack = O gateway voltou.
NoNewGames = Nenhum jogo novo pode começar agora – o servidor pode estar atualizando. Jogos em andamento continuam.
NoTableMatches = Nenhuma mesa corresponde a “{ $query }”
NoTableMatchesFilters = Nenhuma mesa corresponde a estes filtros
Ready = Pronto
NotReady = Não pronto
Start = Iniciar
Leave = Sair
UseMyDeck = usar meu deck
MakeHost = tornar anfitrião
SitHere = sentar aqui
AiNovice = Novato
AiCasual = Casual
AiSteady = Constante
AiSharp = Hábil
AiExpert = Especialista
AiSeer = Vidente (injusto)
PageBack = ‹ Voltar
PageMore = Mais ›
PageOf = { $first }–{ $last } de { $total }
WaitingFor = aguardando { $player }
WaitingForYou = aguardando você
AllReady = todos prontos
Locked = bloqueado
StateWaiting = aguardando
StatePlaying = jogando
StateOver = encerrado
TableOpenWaiting = sua mesa { $table } está aberta – aguardando um oponente
TableOpenHouseWaiting = sua mesa está aberta – organize os lugares e comece
TakingYourSeat = ocupando seu lugar…
BackToLobby = Voltar ao lobby
SignedIn = conectado
SignedOut = desconectado
NeedUsernameAndPassword = um nome de usuário e uma senha, por favor
UsernameInvisible = esse nome de usuário contém um caractere invisível
UsernameCharacters = nome de usuário aceita apenas letras A–Z, dígitos e _ - .
UsernameLength = nome de usuário tem de 3 a 24 caracteres
UsernameEdge = nome de usuário começa e termina com letra ou dígito
UsernameDoubled = nome de usuário não tem dois caracteres de _ - . seguidos
YourUsernameIs = conectado – seu nome de usuário é { $username }; o endereço funciona até o fim de 2026
ContinueAsGuest = Continuar como { $handle }
GuestName = NOME DE VISITANTE
GuestDefaultName = Visitante
GuestNotice = Você está jogando como visitante. Esta conta e seus decks serão excluídos cerca de 30 dias após sua última visita.
GuestEnded = este visitante expirou – jogue como novo visitante ou entre na conta
NoGuests = este gateway não aceita visitantes
GuestSignOutQuestion = Sair de { $name }?
GuestSignOutHint = Um visitante não pode entrar novamente. Sair exclui este visitante e seus decks agora.
GuestSwitchGatewayQuestion = Trocar de gateway?
GuestSwitchGatewayHint = Este visitante existe apenas neste gateway e não pode entrar novamente. Trocar exclui o visitante e seus decks agora.
NeedDisplayName = um nome de exibição, por favor
BannedUntil = Esta conta está banida até { $until }. Motivo: { $reason }
BannedForGood = Esta conta está banida. Motivo: { $reason }

HomeUpdateComing = Atualização a caminho
HomeUpdateReady = Reinicie para atualizar
NewerGatewayAwaited = Este gateway usa uma versão mais nova. A sua está sendo preparada e chega sozinha.
NewerGatewayArriving = Este gateway usa uma versão mais nova. A sua está sendo baixada.
NewerGatewayReady = Este gateway usa uma versão mais nova. A sua está pronta: reinicie o Baylee.
UpdateExpecting = A versão { $version } está sendo preparada e chega sozinha
PageReload = Recarregar
UpdateReadyAfterGame = Atualização { $version } pronta – será instalada ao sair depois da sua partida
UpdateWaitsForGame = Sua atualização está pronta. Ela espera a sua partida em andamento e será instalada quando você sair depois dela.
UpdatePreparing = A versão { $version } está sendo preparada
NewerGatewayPreparing = Este gateway usa uma versão mais nova. A sua está sendo preparada.
