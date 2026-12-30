NounArmiesToAmass =
    { $count ->
        [one] Armata da radunare
       *[other] Armate da radunare
    }
EnterTappedForCounters = Entra TAPpato e riceve { $count } { $counter }?
RevealToEnterUntapped = Rivelare una di queste carte dalla tua mano perché la terra entri STAPpata?
RevealNothing = Non rivelare nulla
ChooseEntryOrder = Le sostituzioni di entrata di quale permanente applichi per prime?
ChooseEntryReplacement = Quale sostituzione di entrata applichi ora?
ChooseDredge = Draghi una carta invece di pescare? Scegline una dal cimitero o conferma senza selezione per pescare.
ChooseDrawReplacement = Quale sostituzione applichi ora a questa pescata?
ChooseLifeGainReplacement = Quale sostituzione applichi a questo guadagno di punti vita?
CastYourVote = Esprimi il tuo voto: scegline uno.
VotesSoFar = Voti finora: { $ballots }
BallotFor = { $voter } per { $choice }
ChoicesSoFar = Scelte finora: { $choices }
ChoiceToSacrifice = { $player } sacrifica { $object }
ChoiceToDiscard = { $player } scarta { $object }
ChoiceToDestroy = { $player } distrugge { $object }
ChoiceToReturn = { $player } riprende { $object }
SacrificeToEnter =
    { $count ->
        [one] Sacrifichi { $count } permanente idoneo affinché questa carta entri?
       *[other] Sacrifichi { $count } permanenti idonei affinché questa carta entri?
    }
ChooseSacrificeCount = Quanti permanenti sacrifichi? ({ $min }–{ $max })
ChooseEnergyPayment =
    Paga energia ({ $min }–{ $max }); fino a { $count } { $count ->
        [one] permanente TAPpato
       *[other] permanenti TAPpati
    } possono ricevere segnalini
NounTappedForCounters =
    { $count ->
        [one] permanente TAPpato che riceve un segnalino
       *[other] permanenti TAPpati che ricevono un segnalino
    }
NounForTimeCounter =
    { $count ->
        [one] permanente o carta che riceve un altro segnalino tempo
       *[other] permanenti o carte che ricevono un altro segnalino tempo
    }
ChooseCounterKind = Scegli un tipo di segnalino
LogCountersStun =
    { $count ->
        [one] segnalino stordimento
       *[other] segnalini stordimento
    }
LogCountersFinality =
    { $count ->
        [one] segnalino definitività
       *[other] segnalini definitività
    }
ChooseCommander = Scegli / sostituisci
ChoosePartner = + Partner
ChooseDeck = Scegli un deck
ChooseDeckToBegin = Apri un tavolo e scegli il tuo deck nella stanza. Gli amici possono unirsi tramite la ricerca tavoli.
ChooseGateway = Scegli il tuo gateway
ChooseGatewayFirst = Seleziona un gateway per accedere o registrarti.
LibraryReadFailed = Impossibile leggere la risposta della libreria. Riprova.
ChoosePrintShort = Illustrazione
LibraryEmpty = Nessun deck ancora pubblicato. Puoi comunque costruirne uno.
LibraryLoading = Caricamento della libreria…
LibraryRetry = Riprova
LibraryBack = Indietro
LibraryMain = Deck principale
LibrarySide = Sideboard
LibraryCommanders = Comandanti
LibraryCounts =
    { $count ->
        [one] { $count } carta · { $sideboard } sideboard
       *[other] { $count } carte · { $sideboard } sideboard
    }
ChooseNewPassword = Scegli una nuova password
HandingOver = trasferimento della stanza…
RemovingPlayer = liberazione del posto…
CombatShareTitle = Assegna il danno da combattimento
CombatShareRecipient = Creatura che riceve danno
CombatShareConfirm = Assegna questo danno
CombatShareProgress = Destinatario { $current } di { $total }
CombatSharePool = { $amount } danni disponibili
CombatShareRemaining = { $amount } danni rimasti dopo questo
CombatShareMinimum = Minimo · { $amount }
CombatShareLethal = Letale · { $amount }
CombatShareAll = Tutto · { $amount }
CombatShareTrampleTarget = Travolgere → { $target }
CombatShareTrampleExact = { $amount } danni raggiungono questo bersaglio
CombatShareTramplePending = L’eccesso passa dopo che tutti i bloccanti hanno danni letali
CombatShareTrampleBlocked = Questa assegnazione impedisce al danno di passare con travolgere
CastFirstQuestion = Lancia { $spell }: { $question } – pagato dopo
ChooseMutatePosition = Scegli come unire
ChooseSpellEnding = Dove va la magia?
SpellEndingHand = Torna nella tua mano (riscatto)
SpellEndingRebound = Esiliala, lanciala gratis al prossimo mantenimento (ripresa)
SpellEndingAdventure = Esiliala, in un’avventura
SpellEndingOmen = Rimescolala nel grimorio del proprietario (presagio)
SpellEndingExile = Esiliala
ChooseDungeon = Scegli un dungeon
ChooseDungeonRoom = Scegli la prossima stanza
PayOrPass = Devi pagare mana. Scegli una terra per aggiungerla o toglierla; nulla viene TAPpato finché non paghi.
PayGo = Paga
PayCostHint = I simboli pieni sono pagati, gli anelli sono ancora aperti. Scegli una fonte sul tavolo per aggiungerla o toglierla; nulla viene TAPpato finché non paghi.
PayCancelHint = Annulla
PaySpareHint = { $spare } in più del necessario: il loro mana resta in riserva
PayResetHint = Ripristina il suggerimento
PaymentShort = Mana insufficiente: nessuna fonte rimasta per i simboli aperti.
ChooseTextReplacement = Scegli la vecchia parola e la sua sostituta
ChooseRequiredMana = Scegli un’abilità di mana di una terra
ChooseManaPayment = Quanto mana paghi? ({ $min }–{ $max }; previeni fino a { $amount } danni)
ChooseVariableMana = Quanto mana paghi? ({ $min }–{ $max })
ChooseVariableEnergy = Quanta energia paghi? ({ $min }–{ $max })
ChooseVariableLife = Quanti punti vita paghi? ({ $min }–{ $max })
ChooseDamageSource = Scegli una fonte di danno
LogFromStack = dalla pila
LogIntoStack = sulla pila
ChooseDamageEffect = Scegli quale effetto modifica il danno ora
SacrificeForPlayer = { $player } sacrifica i permanenti scelti. { $selection }
AttackAim = Bersaglio: { $defender } · { $count } assegnati
AttackRemaining = Attacca con tutti i rimanenti → { $defender }
AttackWithdrawAll = Ritira tutti gli attaccanti
AttackListHide = Nascondi la lista ▾
AttackListShow = Mostra la lista ({ $count }) ▸
AttackSend = Attacca: { $card } → { $defender }
AttackWithdraw = Ritira: { $card } → { $defender }
AttackDraftHint = Scegli un difensore, poi le creature. Ritira un attaccante qui per riassegnarlo. Conferma quando sei pronto.
AttackPage = Pagina { $page } di { $total }
BlockDraftHint = Scegli un attaccante, poi le creature che lo bloccano. Scegli di nuovo un bloccante per ritirarlo. Conferma quando sei pronto.
BlockAim = Attaccante: { $attacker } · { $count } bloccanti
BlockSend = Blocca: { $blocker } → { $attacker }
BlockWithdraw = Ritira: { $blocker } → { $attacker }
NounCards =
    { $count ->
        [one] carta
       *[other] carte
    }
NounTargets =
    { $count ->
        [one] bersaglio
       *[other] bersagli
    }
NounCardsFromLibrary =
    { $count ->
        [one] carta dal tuo grimorio
       *[other] carte dal tuo grimorio
    }
NounCardsFromLibraryOrGraveyard =
    { $count ->
        [one] carta dal tuo grimorio o cimitero
       *[other] carte dal tuo grimorio o cimitero
    }
NounCardsFromLibraryTappedAndHand =
    { $count ->
        [one] carta dal tuo grimorio (entra TAPpata)
       *[other] carte dal tuo grimorio (la prima sul campo TAPpata, la seconda nella tua mano)
    }
NounCardsToTop =
    { $count ->
        [one] carta da mettere in cima al tuo grimorio
       *[other] carte da mettere in cima al tuo grimorio
    }

ChoiceToGiveControl = { $player } cede il controllo di { $object }
