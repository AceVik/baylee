ControlledBy = Controlado por { $player }
ControlHandOf = Mão de { $player } · sob seu controle
ControlChipHint = Pressione para jogar do lugar de { $player }: mão, mana e perguntas dessa pessoa
ControlChipHintBack = Pressione para voltar à sua mão
ControlTurnOf = Turno de { $player } – controlado por { $controller }
RowFollowControl = Acompanhar o jogador por quem você decide
HelpFollowControl = Enquanto você controla outro jogador (Mindslaver), a mesa mostra a mão, o mana e as perguntas desse jogador quando uma decisão dele chega, e os seus quando chega uma decisão sua. Um lugar escolhido pelo ícone permanece até a próxima decisão. Desligado, a mesa permanece onde você a deixou.
RowOneTapLands = Jogar terrenos com um toque
HelpOneTapLands = Em telas sensíveis ao toque, um toque em um terreno da mão só o seleciona e o segundo o joga. Com isto ligado, o primeiro já joga.
ActCyclePerspective = Jogar do próximo lugar que você controla
DamageTurnFaceUp = Virar com a face para cima antes do dano
GrantedPaymentHint = Produza mana ou passe.
PrepareManaPayment = Você pode gerar mana para prevenir até { $amount } de dano. Passe para escolher a quantidade.
PrepareVariableMana = Você pode gerar mana. Passe para escolher quanto pagar ({ $min }–{ $max }).
SourceHand = mão
SourceLibrary = grimório
SourceCurrent = atual
SourceHistorical = encarnação anterior
SourceVersion = encarnação { $version }
SourceReferences = { $count } na pilha
SourceFaceDown = Fonte com a face para baixo
CardFaceDown = Virada para baixo
SourceUnknown = Fonte desconhecida
DamageCombat = dano de combate
DamageNoncombat = dano que não é de combate
DamagePart = { $source } → { $recipient }: { $amount } ({ $kind })
DamageShield = Prevenir o próximo dano; escudo restante: { $remaining }
DamageReplaceAmount = Definir o dano de cada fonte indicada a cada destinatário como { $amount }; isto não é prevenção
DamageMultiplyAmount = Multiplicar cada quantidade de dano indicada por { $factor }; isto não é prevenção
DamageAddAmount = Adicionar { $extra } ao dano de cada fonte indicada a cada destinatário; isto não é prevenção
DamageReflect = A fonte deste efeito também causa o dano indicado a { $player }
DamageShieldCounter = Remover um marcador de escudo e prevenir o dano deste evento
DamageEventShield = Prevenir o dano deste evento; restante: { $remaining }; o excesso expira
DamagePreventAll = Prevenir todo o dano indicado
DamagePreventCombat = Prevenir todo o dano de combate indicado
DamageProtection = Proteção previne o dano indicado
DamageRedirect = Redirecionar o dano para { $recipient }
DamageRedirectNext = Redirecionar dano para { $recipient }; restante: { $remaining }
DamageCounter = Remover um marcador { $counter } e tentar prevenir 1 de dano; marcadores restantes: { $remaining }
DamageSourceShield = Usar o escudo contra { $source }; deixar { $amount } de dano sem prevenir
DamageShieldLife = ; { $player } ganha vida igual ao dano prevenido
PreventionShare = { $part } – prevenir { $count } de no máximo { $max }
RedirectionShare = { $part } – redirecionar { $count } de no máximo { $max }
DamageRule = Efeito de regra
DamageUnpreventable = ; o dano não pode ser prevenido
AllocateDamageCounters =
    Distribua { $count } { $count ->
        [one] remoção de marcador
       *[other] remoções de marcadores
    } – restam { $remaining }. Selecione uma fonte e informe sua parte.
DamageCounterShare =
    { $part } – aplicar { $count } { $count ->
        [one] remoção de marcador
       *[other] remoções de marcadores
    } (máximo { $max })
AllocatePrevention = Distribua { $count } de prevenção – restam { $remaining }. Selecione uma fonte e informe sua parte.
AllocateRedirection = Redirecione { $count } de dano – restam { $remaining }. Selecione uma fonte e informe sua parte.
OptionalPayment = Pagamento opcional
JustWaiting = Aguardando
MulliganFree = Manter esta mão? (o próximo mulligan é grátis)
MulliganTaken = Manter esta mão? ({ $count } feitos)
MulliganKeepBottom =
    { $count ->
        [0] Manter esta mão? Mulligans: { $taken } · manter: nenhum card no fundo
        [one] Manter esta mão? Mulligans: { $taken } · manter: { $count } card no fundo
       *[other] Manter esta mão? Mulligans: { $taken } · manter: { $count } cards no fundo
    }
MulliganNextFree = · próximo mulligan grátis
MulliganNextCosts = · próximo mulligan +1 card
PutOnBottom =
    { $count ->
        [one] Coloque { $count } card no fundo
       *[other] Coloque { $count } cards no fundo
    }
DeclareAttackers = Declarar atacantes
DeclareBlockers = Declarar bloqueadores
DiscardCards =
    { $count ->
        [one] Descarte { $count } card
       *[other] Descarte { $count } cards
    }
LegendRule = Regra das lendas: mantenha um
InspectLibrary = Examine os cards do grimório e confirme sem selecionar nenhum.
BeholdInstructions = Escolha uma permanente correspondente que você controla ou revele um card correspondente da mão.
BeholdOptionalInstructions = Escolha uma permanente correspondente que você controla ou revele um card correspondente da mão. Confirme sem selecionar para recusar.
BeholdOrPayInstructions = Escolha uma permanente correspondente que você controla ou revele um card correspondente da mão. Confirme sem selecionar para pagar { $mana } adicional.
InspectHand = Olhe a mão e confirme quando terminar
RiverLeftRow = Esquerda: { $cards }
RiverRightRow = Direita: { $cards }
TapToHelpPay = Vire permanentes para ajudar a pagar – cada uma paga um
DelveToHelpPay = Exile cards do cemitério para ajudar a pagar – cada um paga um
CrewWithPower = Tripular { $power }: vire qualquer número de suas outras criaturas desviradas com poder total igual ou superior a { $power }
SaddleWithPower = Selar { $power }: vire qualquer número de suas outras criaturas desviradas com poder total igual ou superior a { $power }
TapWithPower = Vire qualquer número de suas criaturas desviradas com poder total igual ou superior a { $power }
PowerTally = Poder total escolhido: { $have } de { $need }
CollectEvidenceWithManaValue = Coletar evidências { $mv }: exile qualquer número de cards do seu cemitério com valor de mana total igual ou superior a { $mv }
ExileForSymbols = Exile do seu cemitério cards que somem { $need } ou mais símbolos de mana { $color } (escolhidos: { $have } de { $need })
SymbolsTally = { $have } de { $need } símbolos de mana { $color }
SymbolsMissing =
    { $missing ->
        [one] Falta { $missing } símbolo
       *[other] Faltam { $missing } símbolos
    }
ManaValueTally = Valor de mana total escolhido: { $have } de { $need }
TotalMissing =
    { $missing ->
        [one] Falta { $missing }
       *[other] Faltam { $missing }
    }
RetargetContext = Alvo { $position } de { $total }: { $target }. { $question }
TargetForPlayer = { $question } (só de { $player })
RetargetOriginal = Alvo anterior { $position } de { $total }: { $target }
PreviousTarget = alvo anterior
KeepCurrentTarget = Manter alvo atual
ChangeTarget = Alterar alvo
RetargetKeepOrChange = Alvo { $position } de { $total }: mantenha ou escolha outro
RetargetMustChange = Alvo { $position } de { $total }: escolha outro
KeepRemainingTargets = Manter todos os restantes ({ $count })
KeepTargetsForAllCopies = Manter para todas as cópias
NameChooserHint = Digite um nome e escolha-o ou pressione Enter.
NameChosenHint = “{ $name }” foi escolhido: pressione-o ou pressione Enter para nomeá-lo.
DamageShare = Dano ao alvo { $position } de { $total }, restam { $remaining } para dividir ({ $min }–{ $max })
DividedShieldShare = Dano prevenido ao alvo { $position } de { $total }, restam { $remaining } para dividir ({ $min }–{ $max })
ReplicateHowOften = Replicar { $cost }: pagar quantas vezes? ({ $min }–{ $max })
MultikickerHowOften = Multirreforço { $cost }: pagar quantas vezes? ({ $min }–{ $max })
SquadHowOften = Esquadrão { $price }: pagar quantas vezes? ({ $min }–{ $max })
BuybackAsk = Recapitular: { $price }? A mágica volta à sua mão ao resolver.
KickerOptionAsk = Pagar o custo de reforçar { $price }?
BargainAsk = Barganha: sacrificar um artefato, encantamento ou ficha?
OffspringAsk = Descendência: { $price }? Crie uma cópia de ficha 1/1 quando entrar.
CasualtyAsk = Baixa { $power }: sacrificar uma criatura com poder igual ou superior a { $power } para copiar esta mágica?
ConspireAsk = Conspirar: virar duas criaturas desviradas correspondentes para copiar esta mágica?
TributeAsk = Tributo { $count }: colocar { $count } { $counter } nela ao entrar?
GiftAskCard = Presentear um card: prometer um card a um oponente?
GiftAskFood = Presentear uma Comida: prometer uma ficha de Comida a um oponente?
GiftAskTappedFish = Presentear um Peixe virado: prometer uma ficha de Peixe azul 1/1 virada a um oponente?
GiftAskTreasure = Presentear um Tesouro: prometer uma ficha de Tesouro a um oponente?
GiftAskOctopus = Presentear um Polvo: prometer uma ficha de Polvo azul 8/8 a um oponente?
GiftAskExtraTurn = Presentear um turno extra: prometer um turno extra a um oponente?
AssignDamageAsThoughUnblocked = Atribuir dano de combate como se não estivesse bloqueado? Se o defensor saiu do combate, isso não atribui dano.
EndureAsk =
    { $count ->
        [one] Suportar 1: colocar um marcador +1/+1 nela em vez de criar uma ficha de Espírito branca 1/1?
       *[other] Suportar { $count }: colocar { $count } marcadores +1/+1 nela em vez de criar uma ficha de Espírito branca { $count }/{ $count }?
    }
