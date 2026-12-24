DraftTitle = Draft de boosters
DraftSets = Coleções completas
DraftBaylee = Boosters Baylee
DraftCube = Cubo
DraftOpen = Mesas abertas
DraftAllSets = Todas as coleções
DraftComplete = Completa
DraftMissing =
    { $count ->
        [one] Falta { $count }
       *[other] Faltam { $count }
    }
DraftPackPlay = booster de jogo
DraftPackDraft = booster de draft
DraftPackOther = booster
DraftPackBaylee = booster Baylee
DraftCards =
    { $count ->
        [one] { $count } card
       *[other] { $count } cards
    }
DraftPacksEach =
    { $count ->
        [one] Cada jogador abre { $count } booster
       *[other] Cada jogador abre { $count } boosters
    }
DraftPacksOf = { $packs } boosters de { $count } cards
DraftHolds = { $size } cards: { $parts }.
DraftSlotCommon =
    { $count ->
        [one] { $range } comum
       *[other] { $range } comuns
    }
DraftSlotUncommon =
    { $count ->
        [one] { $range } incomum
       *[other] { $range } incomuns
    }
DraftSlotRare =
    { $count ->
        [one] { $range } raro
       *[other] { $range } raros
    }
DraftSlotRareOrMythic =
    { $count ->
        [one] { $range } raro ou mítico
       *[other] { $range } raros ou míticos
    }
DraftSlotAny = { $range } de qualquer raridade
DraftSlotSpecial = { $range } especial
DraftSlotLand =
    { $count ->
        [one] { $range } terreno
       *[other] { $range } terrenos
    }
DraftSlotOther = { $range } a mais
DraftReplaced = Não pode ser jogado como impresso; outro card entra no lugar: { $names }
DraftNotBuilt = { $missing } de { $all } cards ainda não estão prontos e nunca aparecem.
DraftSearch = Buscar coleção ou código
DraftYear = Ano: { $year }
DraftYearAll = todos
DraftDecade = anos { $year }
DraftNoMatch = Nenhuma coleção corresponde a “{ $query }”.
DraftClearSearch = Limpar busca
DraftNoneComplete = Ainda não há coleção completa nesta versão.
DraftSetsFailed = Não foi possível carregar as coleções.
DraftNoPod = Nenhuma mesa aberta. Crie uma.
# The gateway is older than the draft.
DraftNone = Este servidor ainda não oferece drafts.
DraftChooseSet = Escolha uma coleção.
DraftCubeHelp = Cole uma lista ou escolha um dos seus decks.
DraftCubeCount = { $cards } cards · precisa de { $need }
DraftCubeSmall =
    { $count ->
        [one] Falta { $count } card
       *[other] Faltam { $count } cards
    }
DraftCreate = Criar mesa
DraftJoin = Entrar
DraftSeats = Lugares
DraftRefresh = Atualizar
DraftBack = Voltar
DraftError = Draft indisponível
DraftConfirm = Confirmar
DraftStart = Iniciar draft
DraftWaiting = Aguardando o anfitrião iniciar.
DraftHost = anfitrião
DraftChairOpen = livre
DraftHouseFills = A casa ocupa os lugares livres.
DraftPodClosed = A mesa foi fechada.
# After eight wrong passwords. Said under the password box of a locked pod.
DraftAskInvite = Senhas incorretas demais. Espere cinco minutos ou peça um convite: ele abre a mesa na hora.
# A draft that had begun and is no longer there.
DraftGone = Este draft não existe mais. O servidor foi reiniciado ou o tempo acabou.
DraftLeavePod = Sair desta mesa?
DraftLeaveAsk = Sair do draft? A casa termina suas escolhas e você perde suas partidas.
DraftLeaveDone = O draft acabou. Depois de sair, não será mais possível abrir os resultados nem este deck.
DraftStay = Ficar
DraftLeave = Sair
DraftPackOf = Booster { $pack } de { $packs }
DraftPickOf = Escolha { $pick } de { $picks }
DraftPackShort = B{ $pack } · { $pick }/{ $picks }
DraftPassLeft = passa à esquerda para { $name }
DraftPassRight = passa à direita para { $name }
DraftChoose = Escolha um card
DraftPickCard = Pegar { $name }
DraftPick = Pegar
DraftSending = Enviando…
DraftPickedForYou = Escolhido para você: { $name }
DraftNextPack = Aguardando o próximo booster
DraftStillPicking =
    { $count ->
        [one] { $count } ainda escolhendo
       *[other] { $count } ainda escolhendo
    }
DraftLastPick = Última escolha
DraftPool = Seus cards
DraftMoved = Esse booster já tinha seguido. Escolha de novo.
DraftCreatures =
    { $count ->
        [one] { $count } criatura
       *[other] { $count } criaturas
    }
DraftOthers =
    { $count ->
        [one] { $count } outro
       *[other] { $count } outros
    }
DraftLands =
    { $count ->
        [one] { $count } terreno
       *[other] { $count } terrenos
    }
DraftPoolEmpty = Suas escolhas aparecem aqui.
DraftByColour = Cor
DraftByCurve = Curva
DraftByOrder = Ordem
DraftColourless = Incolor
DraftManaValue = Valor de mana { $value }
DraftSideboard = Sideboard · { $count }
DraftBuildTitle = Monte seu deck
DraftAuto = Sugerir
DraftSuggestLands = Sugerir terrenos
DraftReady = Pronto
DraftDeckCount = { $spells } + { $lands } terrenos = { $total } / { $least }
DraftAddMore =
    { $count ->
        [one] Adicione mais { $count } card
       *[other] Adicione mais { $count } cards
    }
DraftReadyAsk = Registrar este deck? Depois ele não pode ser alterado.
DraftKeepBuilding = Continuar montando
DraftAutoAsk = Trocar seu deck pelo sugerido?
DraftReplace = Trocar
DraftLocked =
    { $count ->
        [one] Deck registrado. Aguardando { $count } jogador.
       *[other] Deck registrado. Aguardando { $count } jogadores.
    }
DraftNotHandedIn = Seu deck não foi entregue: { $reason }
DraftTimeRanOut = O tempo acabou: o deck sugerido foi registrado.
DraftRoundOf = Rodada { $round } de { $rounds }
DraftYourMatch = Sua partida: { $name }
DraftPlay = Jogar
DraftMatchRunning = Sua partida está em andamento
DraftRejoin = Voltar à partida
DraftWaitMatches = Aguardando as outras partidas ({ $count } em andamento)
DraftDone = Draft encerrado
DraftSaveDeck = Salvar nos meus decks
DraftRank = Posição
DraftPlayer = Jogador
DraftRecord = Campanha
DraftRoundShort = R{ $round }
DraftWon = V { $name }
DraftLost = D { $name }
# Lost because nobody was at the match for ten minutes.
# Arguments: name
DraftLostAway = D { $name } (ausente)
DraftDrawn = E { $name }
DraftLegend = V vitória · D derrota · E empate · – não jogada
DraftPlaying = joga contra { $name }
DraftVersus = contra { $name }
DraftLineLost = Conexão perdida. Tentando de novo…
DraftHousePicks = Quando o tempo acabar, a casa escolhe por você.
DraftNoConnection = Sem conexão
DraftNowPick = Seu draft está em andamento · Booster { $pack }, escolha { $pick }
DraftNowBuild = Seu draft está em andamento · Monte seu deck
DraftNowRound = Seu draft está em andamento · Rodada { $round }
DraftNowPod = Sua mesa de draft aguarda o início
DraftAway = Na sua ausência a casa escolheu: { $names }
DraftNewer = Este draft precisa de uma versão mais nova do Baylee.
