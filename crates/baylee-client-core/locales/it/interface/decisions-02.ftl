NounCardsToHand =
    { $count ->
        [one] carta da mettere nella tua mano
       *[other] carte da mettere nella tua mano
    }
NounCardsToHandOf =
    { $count ->
        [one] carta da mettere nella mano di { $player }
       *[other] carte da mettere nella mano di { $player }
    }
NounCardsToBottom =
    { $count ->
        [one] carta da mettere in fondo al tuo grimorio
       *[other] carte da mettere in fondo al tuo grimorio
    }
NounCardsFromLibraryOf =
    { $count ->
        [one] carta dal grimorio di { $player }
       *[other] carte dal grimorio di { $player }
    }
NounCardsFromLibraryOrGraveyardOf =
    { $count ->
        [one] carta dal grimorio o cimitero di { $player }
       *[other] carte dal grimorio o cimitero di { $player }
    }
NounCardsToTopOf =
    { $count ->
        [one] carta da mettere in cima al grimorio di { $player }
       *[other] carte da mettere in cima al grimorio di { $player }
    }
NounCardsToBottomOf =
    { $count ->
        [one] carta da mettere in fondo al grimorio di { $player }
       *[other] carte da mettere in fondo al grimorio di { $player }
    }
NounCardsToPlay =
    { $count ->
        [one] carta che puoi giocare questo turno
       *[other] carte che puoi giocare questo turno
    }
NounCardsToBattlefield =
    { $count ->
        [one] carta da mettere sul campo di battaglia
       *[other] carte da mettere sul campo di battaglia
    }
NounCardsToGraveyard =
    { $count ->
        [one] carta da mettere nel cimitero del proprietario
       *[other] carte da mettere nei cimiteri dei rispettivi proprietari
    }
NounCardsForFirstPile =
    { $count ->
        [one] carta per la prima pila (le altre sono la seconda)
       *[other] carte per la prima pila (le altre sono la seconda)
    }
NounCardsFromGraveyard =
    { $count ->
        [one] carta dal tuo cimitero, oppure nessuna per cercare nel grimorio
       *[other] carte dal tuo cimitero, oppure nessuna per cercare nel grimorio
    }
NounCardsOutside =
    { $count ->
        [one] carta da fuori la partita
       *[other] carte da fuori la partita
    }
NounPermanentsToSacrifice =
    { $count ->
        [one] permanente da sacrificare
       *[other] permanenti da sacrificare
    }
NounLandsToRemoveCounters =
    { $count ->
        [one] terra da cui rimuovere segnalini
       *[other] terre da cui rimuovere segnalini
    }
NounLandsToKeep =
    { $count ->
        [one] terra da tenere
       *[other] terre da tenere
    }
NounCreaturesToKeep =
    { $count ->
        [one] creatura da tenere
       *[other] creature da tenere
    }
NounPermanentsToKeep =
    { $count ->
        [one] permanente da tenere
       *[other] permanenti da tenere
    }
NounCardsToKeep =
    { $count ->
        [one] carta in mano da tenere
       *[other] carte in mano da tenere
    }
NounCardsToDiscard =
    { $count ->
        [one] carta da scartare
       *[other] carte da scartare
    }
NounPermanentsToTap =
    { $count ->
        [one] permanente STAPpato da TAPpare
       *[other] permanenti STAPpati da TAPpare
    }
NounPermanentsToReturn =
    { $count ->
        [one] permanente da riprendere nella mano del proprietario
       *[other] permanenti da riprendere nelle mani dei rispettivi proprietari
    }
NounCardsToExile =
    { $count ->
        [one] carta da esiliare dal tuo cimitero
       *[other] carte da esiliare dal tuo cimitero
    }
NounPermanentsToRemoveCounter =
    { $count ->
        [one] permanente da cui rimuovere un segnalino
       *[other] permanenti da cui rimuovere segnalini
    }
NounPermanentsToLeaveTapped =
    { $count ->
        [one] permanente da lasciare TAPpato
       *[other] permanenti da lasciare TAPpati
    }
NounNewHostsFor =
    { $count ->
        [one] oggetto da incantare con { $aura }
       *[other] oggetti da incantare con { $aura }
    }
NounTheAura = l’Aura
NounPermanentsToCopy =
    { $count ->
        [one] permanente da copiare
       *[other] permanenti da copiare
    }
NounPermanentsToUntap =
    { $count ->
        [one] permanente da STAPpare
       *[other] permanenti da STAPpare
    }
NounDiscardsToReveal =
    { $count ->
        [one] carta scartata da rivelare con Nephalia Academy (le altre restano nascoste)
       *[other] carte scartate da rivelare con Nephalia Academy (le altre restano nascoste)
    }
NounCardsToReveal =
    { $count ->
        [one] carta da rivelare
       *[other] carte da rivelare
    }
NounCardsToAmplify =
    { $count ->
        [one] carta da rivelare per amplificare
       *[other] carte da rivelare per amplificare
    }
NounCreaturesToDevour =
    { $count ->
        [one] creatura da divorare
       *[other] creature da divorare
    }
NounCardsToManifest =
    { $count ->
        [one] carta da manifestare
       *[other] carte da manifestare
    }
NounCreaturesForRingBearer =
    { $count ->
        [one] creatura come tuo Portatore dell’Anello
       *[other] creature come tuo Portatore dell’Anello
    }
NounCardsToSplice =
    { $count ->
        [one] carta da unire
       *[other] carte da unire
    }
NounCreatureForCipher =
    { $count ->
        [one] creatura su cui codificare
       *[other] creature su cui codificare
    }
NounPermanentToChampion =
    { $count ->
        [one] permanente da patrocinare
       *[other] permanenti da patrocinare
    }
NounAttackersToBand =
    { $count ->
        [one] attaccante da aggiungere al branco
       *[other] attaccanti da aggiungere al branco
    }
NounCreaturesForPile =
    { $count ->
        [one] creatura per questa pila
       *[other] creature per questa pila
    }
NounCreaturesForPileOf =
    { $count ->
        [one] creatura per la pila { $pile } di { $total } (ogni pila blocca un attaccante scelto a caso)
       *[other] creature per la pila { $pile } di { $total } (ogni pila blocca un attaccante scelto a caso)
    }
NounCreaturesForLeft =
    { $count ->
        [one] creatura per la pila «sinistra» (le altre vanno a destra)
       *[other] creature per la pila «sinistra» (le altre vanno a destra)
    }
ChooseRiverLabel = Scegli «sinistra» (prima) o «destra»: solo quella pila e le creature volanti possono bloccarla
ChooseRiverLabelFor = { $attacker }: scegli «sinistra» o «destra»; solo quella pila e le creature volanti possono bloccarlo
NounAttackersToBlock =
    { $count ->
        [one] attaccante da bloccare
       *[other] attaccanti da bloccare
    }
NounAttackersForBlocker =
    { $count ->
        [one] attaccante da far bloccare a { $blocker }
       *[other] attaccanti da far bloccare a { $blocker }
    }
NounAttackersToBandWith =
    { $count ->
        [one] attaccante da unire in branco con { $leader }
       *[other] attaccanti da unire in branco con { $leader }
    }
ChooseUpTo = Scegli fino a { $count } { $noun }
ChooseNewTarget = Scegli un nuovo bersaglio
ChooseNewTargetOrKeep = Scegli un nuovo bersaglio o mantieni questo senza selezionarne uno
TargetBeforeZoneChange = prima che cambiasse zona
TargetReturnedHint = Per bersagliare una carta tornata, selezionala di nuovo sotto.
ChooseExactlyOrNoTaps =
    { $count ->
        [one] Scegli esattamente { $count } permanente da TAPpare, oppure nessuno
       *[other] Scegli esattamente { $count } permanenti da TAPpare, oppure nessuno
    }
ChooseExactly = Scegli { $count } { $noun }
ChooseBetween = Scegli { $min }–{ $max } { $noun }
ChooseCreatureType = Scegli un tipo di creatura
ChooseBasicLandType = Scegli un tipo di terra base
ChooseLandType = Scegli un tipo di terra
ChooseCardType = Scegli un tipo di carta
ChooseCardName = Scegli il nome di una carta
ChooseColour = Scegli un colore
ChooseColours = Scegli il colore o i colori
ChooseCounters = Quanti { $counter }? ({ $min }–{ $max })
ChooseCountersNamed = Quanti { $counter } su { $target }? ({ $min }–{ $max })
ChooseReadAheadChapter = Leggere in anticipo: scegli il capitolo iniziale ({ $min }–{ $max })
ChooseReadAheadChapterNamed = Leggere in anticipo per { $target }: scegli il capitolo iniziale ({ $min }–{ $max })
ChooseNumberIn = Scegli un numero ({ $min }–{ $max })
ChooseNumberFrom = Scegli un numero ({ $min } o più)
CounterShare = { $counter } al bersaglio { $position } di { $total }, { $remaining } da distribuire ({ $min }–{ $max })
CounterShareNamed = { $counter } su { $target } ({ $position } di { $total }), { $remaining } da distribuire ({ $min }–{ $max })
CombatDamageShare = Danno da combattimento alla creatura { $position } di { $total }, { $remaining } da distribuire ({ $min }–{ $max })
CombatDamageShareNamed = Danno da combattimento da { $source } a { $recipient } ({ $position } di { $total }), { $remaining } da distribuire ({ $min }–{ $max })
CombatDamageTrample = – { $lethal } è letale qui. Quando ogni bloccante ha danni letali, il resto travolge ciò che viene attaccato.
StackBoughtBack = Riscatto pagato: torna in mano mentre si risolve
StackKicked =
    { $count ->
        [one] Potenziata
       *[other] Potenziata { $count } volte
    }
ChoosePlayer = Scegli un giocatore
ChooseHowToCast = Scegli come lanciare
ChooseMode = Scegli una modalità
ChooseModes = Spunta le modalità, poi lancia
ChooseCardAction = Scegli cosa fare con questa carta
CastNormally = Lancia
ChoosePileForHand = Scegli una pila per la tua mano; l’altra va nel tuo cimitero
CastModeNumber = Modalità { $number }
CastBackFace = Faccia posteriore
CastLandFace = Gioca come terra
CastMiracle = Miracolo
CastMadness = Follia
CastFlashback = Flashback
CastForetell = Predire
CastPlot = Trama
CastImpending = Imminente
CastAwaken = Risveglio
CastBeamMeUp = Teletrasporto
CastMayhem = Caos
CastDash = Scatto
CastBlitz = Blitz
CastWarp = Distorsione
CastSneak = Furtività
CastEmerge = Emergere
CastFused = Fusione
CastMutate = Mutazione
CastBestow = Conferire

ChosenManaValueOfMost = (valore di mana totale: { $chosen } su un massimo di { $most })
ChosenPowerOfMost = (forza totale: { $chosen } su un massimo di { $most })
ChosenToughnessOfMost = (costituzione totale: { $chosen } su un massimo di { $most })
