BuybackPriceLife = paga { $amount } punti vita
BuybackPriceSacrifice =
    { $count ->
        [one] sacrifica un permanente
       *[other] sacrifica { $count } permanenti
    }
BuybackPriceDiscard =
    { $count ->
        [one] scarta una carta
       *[other] scarta { $count } carte
    }
BuybackPriceDiscardRandom =
    { $count ->
        [one] scarta una carta a caso
       *[other] scarta { $count } carte a caso
    }
SuspendCard = Sospendere
PileRow = Pila { $pile }: { $cards }
EmptyPile = nessuna carta
DifferentManaValues = Scegli bersagli con valori di mana diversi
RiotAsk = Sommossa: entra con un segnalino +1/+1? (No le dà rapidità)
RiotAskNamed = Sommossa ({ $permanent }): entra con un segnalino +1/+1? (No le dà rapidità)
UnleashAsk = Scatenare: entra con un segnalino +1/+1? (Non può bloccare finché ha un segnalino +1/+1)
UnleashAskNamed = Scatenare ({ $permanent }): entra con un segnalino +1/+1? (Non può bloccare finché ha un segnalino +1/+1)
HudSuspected = Sospettato
HudMonstrous = Mostruosa
HudRenowned = Rinomata
HudSaddled = Sellata
HudSolved = Risolto
HudHarnessed = Imbrigliato
HudGoaded = Spronata
HudGoadedRule = Spronata: attacca in ogni combattimento, se può, e attacca un giocatore diverso da chi l’ha spronata, se può
HudReturning = Ritorna da sola
AlreadyMonstrous = Già mostruosa: non ha effetto
AlreadyHarnessed = Già imbrigliato: non ha effetto
HudDoesNotUntap = Non STAPpa
OpeningHandBattlefieldAsk = Mano iniziale: inizi la partita con questa carta sul campo di battaglia?
OpeningHandRevealAsk = Mano iniziale: riveli questa carta dalla tua mano iniziale?
HintClickHand = Scegli una carta nella tua mano
HintClickBoard = Scegli direttamente sul tavolo
HintTypeToFilter = Scrivi per filtrare la lista
NoAbilities = Nessuna abilità
LevelShort = LIV { $level }
LevelLong = Livello { $level }
ClassLevel = Livello della classe { $level }
AdditionalVoteAsk = Voti una volta in più?
SearchLibraryAsk = Passi in rassegna il tuo grimorio e poi lo rimescoli? Scegli No per cercare solo nel cimitero.
FilterPlaceholder = scrivi per cercare…
PutInOrder = Metti in ordine
OrderGraveyard = Ordina le carte del cimitero: la prima va in cima
OrderOnTop = Rimetti queste carte in cima: la prima sarà in cima
OrderOnBottom = Metti queste carte in fondo: l’ultima sarà in fondo
OrderOnTopOf = Rimetti queste carte in cima al grimorio di { $player }: la prima sarà in cima
OrderOnBottomOf = Metti queste carte in fondo al grimorio di { $player }: l’ultima sarà in fondo
TriggerOrderPrompt = Ordina le tue abilità innescate: la prima si risolve per prima
ScryPrompt = Profetizza: lascia le carte in cima o mettile in fondo
LookAtTopOf = Grimorio di { $player }: lascia le carte in cima o mettile in fondo
SurveilPrompt = Lascia le carte in cima o mettile nel tuo cimitero
DiscardToLibraryPrompt = Scarta: nel tuo cimitero, oppure in cima al tuo grimorio
TheGameIsOver = La partita è finita
UseManaAnyType = Usi North Star per pagare il costo di mana di questa magia con mana di qualsiasi tipo? I costi addizionali si applicano normalmente.
RemoveCountersInsteadOfUntapping = Rimuovi { $count } { $counters } invece di STAPpare? No sceglie un’altra sostituzione.
MiracleStackAbility = Miracolo. Puoi lanciare la carta rivelata per il suo costo di miracolo.
SuspendCountdownStackAbility = Sospendere. Rimuovi un segnalino tempo dalla carta.
SuspendCastStackAbility = Sospendere. Puoi lanciare la carta dall’esilio senza pagare il suo costo di mana.
ReboundStackAbility = Ripresa. Puoi lanciare la carta dall’esilio senza pagare il suo costo di mana.
RevealForMiracle = Riveli la carta pescata per miracolo? Sceglierai dopo se lanciarla.
RevealNamedForMiracle = Riveli { $card } per miracolo? Sceglierai dopo se lanciarla.
DrawOfferedBy = { $player } propone una patta. Accetti?
CommanderToCommandZone = Metti il tuo comandante nella zona di comando?
ReturningCommanderToCommandZone = Metti il tuo comandante nella zona di comando? In esilio, ritorna da solo sul campo di battaglia.
CommanderInsteadOfHand = Il tuo comandante starebbe per andare in mano. Lo metti invece nella zona di comando?
CommanderInsteadOfLibrary = Il tuo comandante starebbe per andare nel grimorio. Lo metti invece nella zona di comando?
UseRegenerationShield = Usi una protezione da rigenerazione? No usa la rigenerazione del permanente e conserva la protezione.
UseShieldCounter = Usi un segnalino scudo invece di rigenerare?
UseDamageClearingReplacement = Sostituisci la distruzione rimuovendo tutti i danni assegnati? No usa un’altra sostituzione applicabile.
ReplaceDestructionBy = Sostituisci la distruzione con ciò che fa { $card }? No usa un’altra sostituzione applicabile.
UnspentManaBy = Cambiare il mana non speso come dice { $card } invece di perderlo? No usa l’altro effetto.
AttackInstead = Che cosa attacca? Scegli uno di questi, o nessuno per attaccare il giocatore.
ApplyAdditionalCountersNext =
    Applichi ora { $count } { $count ->
        [one] segnalino addizionale
       *[other] segnalini addizionali
    } di ogni tipo? No applica prima un’altra sostituzione.
ApplyAdditionalCountersOfKindNext = Applichi ora { $count } { $kind } addizionali? No applica prima un’altra sostituzione.
ContinueRemovingCounters =
    Rimuovi fino a { $count ->
        [one] un altro segnalino
       *[other] { $count } altri segnalini
    }? No interrompe la rimozione.
UseTheOptionalAbility = Questa abilità è facoltativa. La usi?
TokenOffer = Crei { $accepted } invece di { $declined }?
TokenOfferCopy = Scegli un permanente per creare { $accepted } invece di { $declined }, oppure non sceglierne nessuno.
TokenOfferAgain = { $question } (Se rifiuti, ti verrà chiesto di nuovo dopo le altre sostituzioni.)
TokenOfferKind =
    { $count ->
        [one] { $count } pedina { $token }
       *[other] { $count } pedine { $token }
    }
TokenOfferCard =
    { $count ->
        [one] { $count } copia di { $card }
       *[other] { $count } copie di { $card }
    }
TokenOfferChosen =
    { $count ->
        [one] { $count } sua copia
       *[other] { $count } sue copie
    }
TokenOfferOthers =
    { $count ->
        [one] { $count } altra pedina
       *[other] { $count } altre pedine
    }
TopOfLibraryOrBottom = La tua carta va nel grimorio. La metti in cima? (No la mette in fondo.)
SecondFromTopOrBottom = La tua carta va nel grimorio. La metti al secondo posto dalla cima? (No la mette in fondo.)
ClashPutOnBottom = Metti la carta rivelata in fondo al tuo grimorio? (No la lascia in cima.)
TakeOneOfType = Metti fino a una carta { $card_type } nella tua mano
SkipTurnToUntap = Salti questo turno per STAPpare questo permanente?
GuessNamedCardInHand = Indovina: { $player } ha in mano una carta con il nome scelto?
RevealHandForGuessInHand = { $player } ha indovinato che hai in mano la carta nominata. Riveli la tua mano? (Se ha sbagliato, peschi una carta.)
RevealHandForGuessNotInHand = { $player } ha indovinato che non hai in mano la carta nominata. Riveli la tua mano? (Se ha sbagliato, peschi una carta.)
YesOrNo = Sì o no?
OfferADraw = Proponi una patta
Concede = Concedi
Watch = Guarda
StopWatching = Smetti di guardare
SpectatorCount = { $count } spettatori
TableWatchOn = Spettatori ammessi
TableWatchOff = Spettatori non ammessi
StoppedWatching = Hai smesso di guardare
YouAreWatching = Stai guardando
ConcedeConfirm = Concedi? Premi di nuovo
ConcedeYourself = Concedi tu
ConcedeYourselfConfirm = Concedi tu? Premi di nuovo
LeaveTable = Lascia il tavolo
LeftTheTable = Hai lasciato il tavolo
LeaveTableConfirm = Esci? Premi di nuovo
LeaveTableCost = La casa gioca al tuo posto.
LeaveTableCostOffline = La partita termina.
LeaveTableCostTower = Il duello è in pausa. Puoi tornare quando vuoi.
LeftTowerTable = Duello della Torre in pausa – puoi tornare al tavolo quando vuoi.
RevealedBy = { $player } rivela
RevealedWaiting = Altre { $count } in arrivo
RevealedHint = Punta una carta per ingrandirla
RevealNext = Avanti
RevealDone = Fatto
HoldingPriority = Non chiedermelo
HoldRelease = Chiedimelo di nuovo
ArmedPlay = Gioca questa carta
ArmedActivate = Attiva abilità
ArmedSuspend = Paga { $cost } e sospendi
TraySuspended = Sospesa { $count }
ArmedSuspendNow = Sospendi questa carta
ArmedForetell = Paga { $cost } e predici
ArmedForetellNow = Predici questa carta
ArmedCancel = Non ancora
AimNext = Punta il prossimo
DeclareNone = Nessuno
KeepHand = Tieni
TakeMulligan = Mulligan

LuckOfferAsk = Mano iniziale: inizi la partita con { $card } sul campo di battaglia con un segnalino fortuna? Se lo fai, esili una carta dalla tua mano.
LuckOfferYes = Sul campo di battaglia, esilia una carta
LuckOfferNo = Tienila in mano

ExertAttacker = Stremare questa creatura attaccante? Non STAPperà durante la tua prossima sottofase di STAP.

ExertNamedAttacker = Stremare { $card }? Non STAPperà durante la tua prossima sottofase di STAP.

SearchAndShuffleAsk = Vuoi passare in rassegna il tuo grimorio e poi rimescolarlo?

OrderBothEnds = Metti ogni carta in cima o in fondo al tuo grimorio. Ordina ogni pila dall’alto verso il basso.
