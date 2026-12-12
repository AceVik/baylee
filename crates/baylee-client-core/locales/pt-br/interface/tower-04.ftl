EchoesCradleTier = Você pode pagar { $mana } de mana de qualquer tipo para criar uma Planta verde 1/1.
EchoesCradleTwoTier = Você pode pagar { $mana } de mana de qualquer tipo para criar duas Plantas verdes 1/1.
EchoesBannerTier = Fichas de criatura que você controla recebem +{ $power }/+{ $toughness }.
EchoesBannerTrample = Elas também têm atropelar.
EchoesHarvestEvent = Cada ficha de criatura que você controla que morre armazena uma carga aqui. Outras mortes e exílio não contam.
EchoesRootsEvent = Cada ficha de criatura que entra sob seu controle armazena uma carga aqui. Criaturas que não sejam fichas não contam.
EchoesStoredManaTier =
    { $count ->
        [one] Vire e gaste uma carga: adicione { $mana } de mana { $color }.
       *[other] Vire e gaste { $count } cargas: adicione { $mana } de mana { $color }.
    }
EchoesStoredManaFreeTier =
    { $count ->
        [one] Gaste uma carga: adicione { $mana } de mana { $color }. Sem virar.
       *[other] Gaste { $count } cargas: adicione { $mana } de mana { $color }. Sem virar.
    }
EchoesColorlessMana = incolor
EchoesGreenMana = verde
EchoesSatchel = Bolsa do estudioso
EchoesCompass = Bússola do explorador
EchoesGrove = Bosque vivo
EchoesHealing = Poção de cura
EchoesMana = Poção de mana
EchoesMythic = Poção Mítica
EchoesUnknownCard = Card indisponível neste cliente
EchoesCardEffect = Adiciona uma cópia à sua coleção. Edite seu deck para incluí-la.
EchoesHealingEffect = Um uso: ganhe 5 pontos de vida por uma habilidade ativada.
EchoesManaEffect = Um uso: adicione um mana de qualquer cor por uma habilidade de mana.
EchoesMythicEffect = Material de criação: combine com uma relíquia Rara para criar sua forma Rara Mítica. Não pode ser usado na mesa.
EchoesLifeEffect = +{ $life } de vida inicial enquanto equipado.
EchoesCardsEffect = +{ $cards } cards iniciais · +{ $maximum } ao tamanho máximo da mão enquanto equipado.
EchoesMulliganEffect = +{ $number } mulligans grátis enquanto equipado.
EchoesGroveEffect =
    { $count ->
        [one] Comece com um artefato removível que cria uma Planta verde 1/1 no início de cada uma de suas manutenções.
       *[other] Comece com um artefato removível que cria { $count } Plantas verdes 1/1 no início de cada uma de suas manutenções.
    }
EchoesDeckCount = Seu deck · { $number } / 40–60 cards
EchoesDeckRules = Terrenos básicos são grátis. Use seus cards, até quatro cópias de cada. Alterações do rascunho ficam locais até salvar.
EchoesSaveDeck = Salvar deck
EchoesResetDeck = Descartar alterações
EchoesAdd = Adicionar
EchoesRemove = Remover
EchoesConfirmBuy = Comprar { $goods } por { $price } de ouro? Destino: { $destination }. A oferta só é consumida após o servidor confirmar a compra.
EchoesConfirmSell = Vender { $goods } por { $price } de ouro? Isso consome essa unidade sua.
EchoesConfirmMove = Mover { $goods } para { $destination }? Um ocupante troca para o espaço anterior.
EchoesConfirmFuse = Consumir estes ingredientes: { $ingredients }. A relíquia mais forte vai para { $destination }. Ingredientes consumidos não podem ser recuperados.
EchoesConfirmDeck = Salvar este deck de { $number } cards para seu próximo duelo?
EchoesConfirmPin = { $action }: { $goods }?
EchoesFreezeConfirm = Congelar a prateleira? Itens não vendidos ficam para sua próxima visita. Espaços vazios são preenchidos.
EchoesThawConfirm = Descongelar a prateleira? Todos os itens serão sorteados novamente na próxima atualização ou visita.
EchoesRewardReady = Escolha seus espólios
EchoesConfirmReward = Pegar estes { $count } cards? Cards já adquiridos dão o ouro exibido.
EchoesRewardCount = { $selected } de { $required } selecionados
EchoesRewardLead = Uma parte da composição do oponente, conquistada em batalha. Escolha cards para esta jornada; adicione-os ao deck na loja. Cards já na sua coleção dão o ouro exibido.
EchoesRewardDuplicate = Já adquirido · +{ $gold } de ouro
EchoesRewardInspect = Ler card
EchoesRewardSelected = Selecionado
EchoesRewardSelect = Escolher
EchoesRewardEmpty = Este oponente não tinha cards não básicos elegíveis. Você ainda recebe o ouro do duelo.
EchoesRewardClaim = Pegar espólios e continuar
EchoesFreezeShelf = Congelar prateleira
EchoesShelfFrozen = Prateleira congelada
EchoesConfirmRefresh = Gastar { $price } de ouro para substituir todas as ofertas não fixadas? Suas fixações permanecem.
EchoesConfirmMythic = Substituir a oferta utilitária { $number } por uma Poção Mítica de 24 de ouro? Uma fixação existente nessa oferta será removida. Isso não compra a poção.
EchoesSellCardBtn = Vender +{ $gold } ouro
EchoesSellCardTip = Vender card não usado por { $gold } de ouro
EchoesSellSaveFirstTip = Salve as alterações do deck antes de vender cards removidos
EchoesCardSold = { $card } vendido por +{ $gold } de ouro
EchoesRunSortNewestTip = Ordenar por mais recentes
EchoesRunSortNameTip = Ordenar por nome (A–Z)
EchoesRunSortValueTip = Ordenar por valor em ouro
EchoesRunSortFamilyTip = Ordenar por família do item
EchoesRunSortRarityTip = Ordenar por raridade
EchoesRunGroupsTip = Agrupar itens
EchoesFreezeShelfTip = Congelar prateleira – manter itens não vendidos para a próxima visita
EchoesThawShelfTip = Prateleira congelada – clique para descongelar
EchoesDeckButtonTip = Editar deck ({ $count } cards)
EchoesRetireTip = Encerrar – abandonar esta expedição
EchoesNotEnoughGold = Ouro insuficiente
EchoesSpareCardsToggle = Cards sobressalentes ({ $count })
EchoesSpareCardsTitle = Vender cards sobressalentes
EchoesSpareCardsLead = Cards não básicos adquiridos fora do deck ativo e sideboard podem ser vendidos por ouro.
EchoesSpareCardsNoneTip = Nenhum card não básico sem uso fora do deck
EchoesConfirmSellCard = Vender { $card } por { $price } de ouro? Uma cópia não usada é removida da coleção da jornada.
EchoesRewardClaimProgress = Pegar espólios ({ $selected } / { $required })
EchoesRewardNeedMore =
    { $count ->
        [one] Escolha mais 1 card para continuar
       *[other] Escolha mais { $count } cards para continuar
    }
EchoesRewardMaxSelected = Seleção cheia – clique em um card selecionado para desmarcá-lo primeiro
EchoesRewardEarnedGold = +{ $gold } de ouro
EchoesRewardGoldBreakdownTip = Mostrar detalhamento do ouro
EchoesRewardSourceDuel = Conclusão do duelo
EchoesRewardSourceRelics = Relíquias equipadas
EchoesRewardSourceDuplicates = Conversão de duplicatas (ao pegar)
EchoesRewardDuplicateShort = Adquirido · +{ $gold } ouro
EchoesRewardViewDeck = Ver deck ({ $count })
EchoesRewardCurveLabel = Curva de mana
AdventCalendar = Taverna de Inverno · Calendário do Advento
AdventTavern = Taverna de Inverno
AdventName = Calendário do Advento
AdventGallery = Minha coleção
AdventDoors = Calendário
AdventUnavailable = O Central não conseguiu concluir a solicitação.
AdventRetry = Tentar novamente
AdventLoading = Carregando do Central…
AdventImageLoading = Carregando suas artes privadas…
AdventImageFailed = Não foi possível carregar a arte.
AdventApplyDeck = Aplicar a um deck
AdventEmpty = As recompensas do Advento coletadas aparecerão aqui.
AdventDoor = Porta { $door }
AdventLocked = Ainda não aberta
AdventAvailable = Desafio disponível
AdventSolved = Resolvido
