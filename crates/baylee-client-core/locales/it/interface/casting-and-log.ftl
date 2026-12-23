CastJumpStart = Ripartenza
CastRetrace = Rievocare
ChooseFirstCostBranchAsk = Paghi la prima opzione di costo? («No» paga invece la seconda.)
CastEscape = Fuga
CastLibraryTopLife = Cima del grimorio: paga { $life } punti vita invece del costo di mana
CastPermission = Usa questo permesso di lancio
CastPermissionUnlimited = Usa un permesso di lancio senza restrizioni
LogClassLevel = { $object } ha raggiunto il livello { $level } della classe
PayLifeOrTapped = Paghi { $amount } punti vita? Altrimenti entra TAPpato
PayAdditionalCost = Paghi il costo addizionale?
PayLife = Paghi { $amount } punti vita?
PayLifeFor = Paghi { $amount } punti vita per { $permanent }?
PayLifeForTheirs = Paghi { $amount } punti vita per { $permanent } di { $player }?
PayTax = Paghi { "{" }{ $mana }{ "}" }?
PayMana = Paghi { $cost }?
PayManaAndLife = Paghi { $cost } e { $life } punti vita?
PayPact = Patto: paga { $cost }. Produci mana ora? Se rifiuti o termini senza abbastanza mana, perdi la partita.
CastForMiracle = La lanci per il suo costo di miracolo?
CastForMadness = La lanci per il suo costo di follia o la metti nel tuo cimitero?
CastWithoutPaying = La lanci senza pagare il suo costo di mana?
CastPaying = La lanci ora pagando il suo costo di mana? Prima produci il mana.
CastDiscovered = Hai scoperto questa carta. La lanci senza pagare il suo costo di mana? (No la mette nella tua mano.)
Attack = Attacca
Block = Blocca
TargetingFor = Bersagli per { $source }
TargetingSecond = Seconda clausola di bersaglio
TargetingTotal = Scegli un bersaglio alla volta. Sono offerti solo quelli che rientrano ancora nel totale; non sceglierne nessuno per finire.
TargetingExactly =
    Selezionati: { $selected }/{ $min } • { $count } { $count ->
        [one] bersaglio disponibile
       *[other] bersagli disponibili
    }
TargetingChoices =
    Scegli { $min }–{ $max } • { $count } { $count ->
        [one] scelta valida
       *[other] scelte valide
    } • { $selected } selezionate
TargetingBatch = Conferma per tutte e { $count }
TargetingBatchHint = { $count } abilità innescate identiche in attesa. Conferma una volta o usa questa scelta per tutte e { $count }.
TargetingSelected = Selezionati: { $targets }
TargetingAllSeats = Tutti i giocatori
TargetingShowFrom = Mostra i bersagli di
TargetingTargets = Bersagli
TargetAttacking = attacca
TargetBlocking = blocca
TargetTapped = TAPpato
TargetingPage = Scelte da { $first } a { $last } di { $total }. Puoi selezionare anche sul tavolo.
CastKicked = Con potenziamento
CastOptionalCost = Con costo addizionale
CastOptionalFlash = Con lampo
CastDisguise = Camuffare – 2/2, egida { "{" }2{ "}" }
CastMorph = Metamorfosi – 2/2 a faccia in giù
TurnFaceUp = Gira a faccia in su
CastPrototype = Prototipo
StackRun = Risolvi la pila
StackRunTo = Risolvi fino alla selezione
StackStopHint = Fermati prima dell’abilità contrassegnata. Clicca di nuovo per annullare.
StackSelectHint = Seleziona una voce per fermarti prima di essa.
StackAbilityPolicy = Per questa abilità della carta
StackAlwaysPass = Passa sempre
StackAsk = Chiedi sempre
StackAlwaysYes = Sempre sì
StackAlwaysNo = Sempre no
StackResetRules = Ripristina automazione abilità
StackNoPolicy = Questa voce non ha un’abilità riutilizzabile della carta.
StackPolicyHint = Bersagli e pagamenti richiedono comunque la tua decisione.
StackRuleName = { $card } · Abilità { $number }
StackTitle = Pila
StackSpell = Magia
StackAbilityBare = Abilità
StackAbility = Abilità · { $source }
StackMore = +{ $count } altre
CastModeWithdrawn = Il motore non offre più questo modo di lanciarla
ManaPool = Riserva di mana
PayEnergy =
    { $count ->
        [one] Paghi { $count } segnalino energia?
       *[other] Paghi { $count } segnalini energia?
    }
NounProliferatePermanents =
    { $count ->
        [one] permanente a cui dare un altro segnalino di ogni tipo
       *[other] permanenti a cui dare un altro segnalino di ogni tipo
    }
LogACard = una carta
LogAFaceDownCard = una carta a faccia in giù
LogAPlaneswalker = un planeswalker
LogABattle = una battaglia
StackDividedDamage = { $amount } danni
LogAnd = { $list } e { $last }
LogYouInList = tu
LogRepeated = { $line } (×{ $count })
LogTurnYou = Turno { $turn } · il tuo turno
LogTurn = Turno { $turn } · { $player }
LogMulliganYou = { $you_subject } hai fatto mulligan
LogMulligan = { $player } ha fatto mulligan
LogKeptCardsYou =
    { $count ->
        [one] { $you_subject } hai tenuto { $count } carta
       *[other] { $you_subject } hai tenuto { $count } carte
    }
LogKeptCards =
    { $count ->
        [one] { $player } ha tenuto { $count } carta
       *[other] { $player } ha tenuto { $count } carte
    }
LogTimedPassedYou = { $you_subject } hai esaurito il tempo e hai passato
LogTimedPassed = Il tempo di { $player } è scaduto e ha passato
LogTimedKeptYou = { $you_subject } hai esaurito il tempo e hai tenuto la mano
LogTimedKept = Il tempo di { $player } è scaduto e ha tenuto la mano
LogTimedNoAttackersYou = { $you_subject } hai esaurito il tempo e non hai attaccato
LogTimedNoAttackers = Il tempo di { $player } è scaduto e non ha attaccato
LogTimedNoBlockersYou = { $you_subject } hai esaurito il tempo e non hai bloccato
LogTimedNoBlockers = Il tempo di { $player } è scaduto e non ha bloccato
LogTimedDeclinedYou = { $you_subject } hai esaurito il tempo e hai rifiutato
LogTimedDeclined = Il tempo di { $player } è scaduto e ha rifiutato
LogTimedChosenYou = { $you_subject } hai esaurito il tempo e la casa ha scelto per { $you_object }
LogTimedChosen = Il tempo di { $player } è scaduto e la casa ha scelto al suo posto
LogStandInYou = { $you_subject } ti sei allontanato e la casa ha preso il tuo posto
LogStandIn = { $player } si è allontanato e la casa ha preso il suo posto
LogConnectionLostYou = { $you_subject } hai perso la connessione – il tavolo ha aspettato { $wait } prima che la casa subentrasse
LogConnectionLost = { $player } ha perso la connessione – attesa di { $wait } per la riconnessione
LogConnectionLostPausedYou = { $you_subject } hai perso la connessione – la partita è stata sospesa fino al ripristino
LogConnectionLostPaused = { $player } ha perso la connessione – la partita è in pausa fino alla riconnessione
LogReturnedYou = { $you_subject } sei tornato
