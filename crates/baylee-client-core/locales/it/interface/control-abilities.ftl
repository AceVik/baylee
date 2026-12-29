ControlledBy = Controllato da { $player }
ControlHandOf = Mano di { $player } · sotto il tuo controllo
ControlChipHint = Premi per giocare dal posto di { $player }: la sua mano, il suo mana e le sue domande
ControlChipHintBack = Premi per tornare alla tua mano
ControlTurnOf = Turno di { $player } – controllato da { $controller }
RowFollowControl = Segui il giocatore per cui decidi
HelpFollowControl = Quando controlli un altro giocatore (Mindslaver), il tavolo mostra la sua mano, il suo mana e le sue domande all’arrivo di una sua decisione, e i tuoi quando arriva una tua. Un posto scelto tramite il suo indicatore resta fino alla decisione successiva. Se disattivato, il tavolo resta dove lo hai messo.
RowOneTapLands = Gioca le terre con un tocco
HelpOneTapLands = Sugli schermi tattili un tocco su una terra in mano la seleziona soltanto e il secondo la gioca. Se attivo, basta il primo.
ActCyclePerspective = Gioca dal prossimo posto che controlli
DamageTurnFaceUp = Gira a faccia in su prima dei danni
GrantedPaymentHint = Produci mana o passa.
PrepareManaPayment = Puoi produrre mana per prevenire fino a { $amount } danni. Passa per scegliere la quantità.
PrepareVariableMana = Puoi produrre mana. Passa per scegliere quanto pagare ({ $min }–{ $max }).
SourceHand = mano
SourceLibrary = grimorio
SourceCurrent = attuale
SourceHistorical = incarnazione precedente
SourceVersion = incarnazione { $version }
SourceReferences = { $count } in pila
SourceFaceDown = Fonte a faccia in giù
CardFaceDown = A faccia in giù
SourceUnknown = Fonte sconosciuta
DamageCombat = danno da combattimento
DamageNoncombat = danno non da combattimento
DamagePart = { $source } → { $recipient }: { $amount } ({ $kind })
DamageShield = Previeni il prossimo danno; protezione rimanente: { $remaining }
DamageReplaceAmount = Imposta a { $amount } il danno di ogni fonte indicata a ogni destinatario; non è prevenzione
DamageMultiplyAmount = Moltiplica ogni quantità di danno indicata per { $factor }; non è prevenzione
DamageAddAmount = Aggiungi { $extra } al danno di ogni fonte indicata a ogni destinatario; non è prevenzione
DamageReflect = Anche la fonte di questo effetto infligge il danno indicato a { $player }
DamageShieldCounter = Rimuovi un segnalino scudo e previeni il danno di questo evento
DamageEventShield = Previeni il danno di questo evento; rimanente: { $remaining }; l’eccesso scade
DamagePreventAll = Previeni tutto il danno indicato
DamagePreventCombat = Previeni tutto il danno da combattimento indicato
DamageProtection = Protezione previene il danno indicato
DamageRedirect = Ridireziona il danno a { $recipient }
DamageRedirectNext = Ridireziona il danno a { $recipient }; rimanente: { $remaining }
DamageCounter = Rimuovi un segnalino { $counter } e prova a prevenire 1 danno; segnalini rimanenti: { $remaining }
DamageSourceShield = Usa lo scudo contro { $source }; lascia { $amount } danni non prevenuti
DamageShieldLife = ; { $player } guadagna punti vita pari al danno prevenuto
PreventionShare = { $part } – previeni { $count } su un massimo di { $max }
RedirectionShare = { $part } – ridireziona { $count } su un massimo di { $max }
DamageRule = Effetto delle regole
DamageUnpreventable = ; il danno non può essere prevenuto
AllocateDamageCounters =
    Distribuisci { $count } { $count ->
        [one] rimozione di segnalino
       *[other] rimozioni di segnalini
    } – ne restano { $remaining }. Seleziona una fonte e inserisci la sua quota.
DamageCounterShare =
    { $part } – applica { $count } { $count ->
        [one] rimozione di segnalino
       *[other] rimozioni di segnalini
    } (massimo { $max })
AllocatePrevention = Distribuisci { $count } prevenzione – ne restano { $remaining }. Seleziona una fonte e inserisci la sua quota.
AllocateRedirection = Ridireziona { $count } danni – ne restano { $remaining }. Seleziona una fonte e inserisci la sua quota.
OptionalPayment = Pagamento facoltativo
JustWaiting = In attesa
MulliganFree = Tieni questa mano? (il prossimo mulligan è gratuito)
MulliganTaken = Tieni questa mano? ({ $count } effettuati)
MulliganKeepBottom =
    { $count ->
        [0] Tieni questa mano? Mulligan: { $taken } · nessuna carta in fondo se tieni
        [one] Tieni questa mano? Mulligan: { $taken } · { $count } carta in fondo se tieni
       *[other] Tieni questa mano? Mulligan: { $taken } · { $count } carte in fondo se tieni
    }
MulliganNextFree = · prossimo mulligan gratuito
MulliganNextCosts = · prossimo mulligan +1 carta
PutOnBottom =
    { $count ->
        [one] Metti { $count } carta in fondo
       *[other] Metti { $count } carte in fondo
    }
DeclareAttackers = Dichiara gli attaccanti
DeclareBlockers = Dichiara i bloccanti
DiscardCards =
    { $count ->
        [one] Scarta { $count } carta
       *[other] Scarta { $count } carte
    }
LegendRule = Regola delle leggende: tienine una
InspectLibrary = Esamina le carte del grimorio, poi conferma senza selezionarne nessuna.
BeholdInstructions = Scegli un permanente corrispondente che controlli o rivela una carta corrispondente dalla tua mano.
BeholdOptionalInstructions = Scegli un permanente corrispondente che controlli o rivela una carta corrispondente dalla tua mano. Conferma senza selezionare per rifiutare.
BeholdOrPayInstructions = Scegli un permanente corrispondente che controlli o rivela una carta corrispondente dalla tua mano. Conferma senza selezionare per pagare invece { $mana } addizionale.
InspectHand = Guarda la mano, poi conferma quando hai finito
RiverLeftRow = Sinistra: { $cards }
RiverRightRow = Destra: { $cards }
TapToHelpPay = TAPpa permanenti per aiutare a pagare – ognuno paga per uno
DelveToHelpPay = Esilia carte dal tuo cimitero per aiutare a pagare – ognuna paga per uno
CrewWithPower = Manovrare { $power }: TAPpa un qualsiasi numero di altre creature STAPpate che controlli con forza totale pari o superiore a { $power }
SaddleWithPower = Sellare { $power }: TAPpa un qualsiasi numero di altre creature STAPpate che controlli con forza totale pari o superiore a { $power }
TapWithPower = TAPpa un qualsiasi numero di creature STAPpate che controlli con forza totale pari o superiore a { $power }
PowerTally = Forza totale scelta: { $have } su { $need }
CollectEvidenceWithManaValue = Raccogliere prove { $mv }: esilia dal tuo cimitero un qualsiasi numero di carte con valore di mana totale pari o superiore a { $mv }
ExileForSymbols = Esilia dal tuo cimitero carte con in totale { $need } o più simboli di mana { $color } (scelti: { $have } su { $need })
SymbolsTally = { $have } su { $need } simboli di mana { $color }
SymbolsMissing =
    { $missing ->
        [one] Manca ancora { $missing } simbolo
       *[other] Mancano ancora { $missing } simboli
    }
ManaValueTally = Valore di mana totale scelto: { $have } su { $need }
TotalMissing =
    { $missing ->
        [one] Manca ancora { $missing }
       *[other] Mancano ancora { $missing }
    }
RetargetContext = Bersaglio { $position } di { $total }: { $target }. { $question }
TargetForPlayer = { $question } (solo di { $player })
RetargetOriginal = Bersaglio precedente { $position } di { $total }: { $target }
PreviousTarget = bersaglio precedente
KeepCurrentTarget = Mantieni bersaglio attuale
ChangeTarget = Cambia bersaglio
RetargetKeepOrChange = Bersaglio { $position } di { $total }: mantienilo o scegline uno nuovo
RetargetMustChange = Bersaglio { $position } di { $total }: scegline uno nuovo
KeepRemainingTargets = Mantieni tutti i rimanenti ({ $count })
KeepTargetsForAllCopies = Mantieni per tutte le copie
NameChooserHint = Scrivi un nome, poi cliccalo o premi Enter.
NameChosenHint = «{ $name }» è selezionato: premi Enter o cliccalo per nominarlo.
DamageShare = Danni al bersaglio { $position } di { $total }, { $remaining } da distribuire ({ $min }–{ $max })
DividedShieldShare = Danno prevenuto al bersaglio { $position } di { $total }, { $remaining } da distribuire ({ $min }–{ $max })
ReplicateHowOften = Replicare { $cost }: quante volte paghi? ({ $min }–{ $max })
MultikickerHowOften = Multipotenziamento { $cost }: quante volte paghi? ({ $min }–{ $max })
SquadHowOften = Squadra { $price }: quante volte paghi? ({ $min }–{ $max })
BuybackAsk = Riscatto: { $price }? La magia torna nella tua mano mentre si risolve.
KickerOptionAsk = Paghi il costo di potenziamento { $price }?
BargainAsk = Contrattare: sacrifichi un artefatto, un incantesimo o una pedina?
OffspringAsk = Progenie: { $price }? Crea una copia pedina 1/1 quando entra.
CasualtyAsk = Perdite { $power }: sacrifichi una creatura con forza pari o superiore a { $power } per copiare questa magia?
ConspireAsk = Cospirare: TAPpi due creature STAPpate corrispondenti per copiare questa magia?
TributeAsk = Tributo { $count }: metti { $count } { $counter } su di esso mentre entra?
GiftAskCard = Dona una carta: prometti una carta a un avversario?
GiftAskFood = Dona un Cibo: prometti una pedina Cibo a un avversario?
GiftAskTappedFish = Dona un Pesce TAPpato: prometti a un avversario una pedina Pesce blu 1/1 TAPpata?
GiftAskTreasure = Dona un Tesoro: prometti una pedina Tesoro a un avversario?
GiftAskOctopus = Dona un Polpo: prometti a un avversario una pedina Polpo blu 8/8?
GiftAskExtraTurn = Dona un turno extra: prometti un turno extra a un avversario?
AssignDamageAsThoughUnblocked = Assegni il danno da combattimento come se non fosse bloccato? Se il difensore ha lasciato il combattimento, non viene assegnato danno.
EndureAsk =
    { $count ->
        [one] Resistere 1: metti un segnalino +1/+1 su di esso invece di creare una pedina Spirito bianca 1/1?
       *[other] Resistere { $count }: metti { $count } segnalini +1/+1 su di esso invece di creare una pedina Spirito bianca { $count }/{ $count }?
    }
