OptionTogether = { $first }, { $second }
OptionLoses = perde: { $ability }
AbilityBanding = branco
AbilityFlying = volare
AbilityFirstStrike = attacco improvviso
AbilityDoubleStrike = doppio attacco
AbilityTrample = travolgere
AbilityHaste = rapidità
AbilityVigilance = cautela
AbilityLifelink = legame vitale
AbilityDeathtouch = tocco letale
AbilityMenace = minacciare
AbilityReach = raggiungere
AbilityHexproof = anti-malocchio
AbilityIndestructible = indistruttibile
AbilityShadow = ombra
AbilitySwampwalk = passa-paludi
AbilityDefender = difensore
AbilityRampage = furia { $amount }
AbilityProtectionWhite = protezione dal bianco
AbilityProtectionBlue = protezione dal blu
AbilityProtectionBlack = protezione dal nero
AbilityProtectionRed = protezione dal rosso
AbilityProtectionGreen = protezione dal verde
AbilityProtectionArtifacts = protezione dagli artefatti
AbilityProtectionColorless = protezione da incolore
AbilityProtectionChosen = protezione da un colore a tua scelta
OptionBaseSize = forza e costituzione base { $power }/{ $toughness }
OptionBasePower = forza base { $power }
OptionBaseToughness = costituzione base { $toughness }
OptionTap = TAPpare
OptionUntap = STAPpare
OptionPutCounters = mettere { $count } { $counter } sul bersaglio
OptionPutCountersHere = mettere { $count } { $counter } su questo permanente
OptionRemoveCounters = rimuovere { $count } { $counter } da questo permanente
OptionDestroyEnchantments = distruggere tutti gli incantesimi
OptionDestroyNonwhiteEnchantments = distruggere tutti gli incantesimi non bianchi
OptionDestroyLands = distruggere tutte le terre
OptionDestroyCreatures = distruggere tutte le creature
OptionDestroyGreenCreatures = distruggere tutte le creature verdi
OptionDestroyWhiteCreatures = distruggere tutte le creature bianche
OptionDestroyOddCreatures = distruggere tutte le creature con valore di mana dispari
OptionDestroyEvenCreatures = distruggere tutte le creature con valore di mana pari
OptionDestroyOtherOddCreatures = distruggere tutte le altre creature con valore di mana dispari
OptionDestroyOtherEvenCreatures = distruggere tutte le altre creature con valore di mana pari
OptionExileOddCreatures = esiliare tutte le creature con valore di mana dispari
OptionExileEvenCreatures = esiliare tutte le creature con valore di mana pari
ReselectCreature = Quale creatura deve attaccare qualcos’altro? Scegline una, o nessuna per lasciare le altre come sono.
ReselectAttacked = Che cosa deve attaccare invece? Scegli uno di questi, o nessuno perché attacchi il giocatore.
OptionDamageAttackers =
    { $count ->
        [one] { $count } danno a ogni creatura attaccante
       *[other] { $count } danni a ogni creatura attaccante
    }
OptionDamageBlockers =
    { $count ->
        [one] { $count } danno a ogni creatura bloccante
       *[other] { $count } danni a ogni creatura bloccante
    }
OptionColorWord = cambiare una parola di colore
OptionLandTypeWord = cambiare un tipo di terra base
OptionToBattlefield = rimetterla sul campo di battaglia
OptionToHand = farla riprendere in mano al suo proprietario
OptionToLibraryTop = metterla in cima al grimorio del suo proprietario
OptionToLibraryBottom = metterla in fondo al grimorio del suo proprietario
OptionCreateToken = creare una pedina { $token }
OptionScry = profetizzare { $amount }
OptionEnergy =
    { $count ->
        [one] ottenere { $count } segnalino energia
       *[other] ottenere { $count } segnalini energia
    }
OptionPlayExiled = poter giocare la carta esiliata in questo turno
OptionRevealLand = rivelare carte fino a rivelare una carta terra
OptionRevealNonland = rivelare carte fino a rivelare una carta non terra
OptionSacrificeLand = Sacrificare una terra
OptionSacrificeFood = Sacrificare un Cibo
OptionSacrificeNonland = Sacrificare un permanente non terra
OptionSacrificeOtherNonland = Sacrificare un altro permanente non terra
OptionDiscardCreature = Scartare una carta creatura
OptionDiscardNonland = Scartare una carta non terra
OptionSacrificePermanent = sacrificare un permanente
OptionDiscard =
    { $count ->
        [one] scartare una carta
       *[other] scartare { $count } carte
    }
OptionDiscardRandom =
    { $count ->
        [one] scartare una carta a caso
       *[other] scartare { $count } carte a caso
    }
OptionPayLife =
    { $count ->
        [one] pagare { $count } punto vita
       *[other] pagare { $count } punti vita
    }
OptionLoseLife =
    { $count ->
        [one] perdere { $count } punto vita
       *[other] perdere { $count } punti vita
    }
OptionTakeDamage =
    { $count ->
        [one] subire { $count } danno
       *[other] subire { $count } danni
    }
OptionControllerDraws =
    { $count ->
        [one] non pagare nulla: il suo controllore pesca una carta
       *[other] non pagare nulla: il suo controllore pesca { $count } carte
    }
OptionErupt = sacrificarla: 1 danno per { $counter } a ogni giocatore e a ogni creatura senza volare
OptionSacrificeSelf = sacrificare
OptionPayUpkeep = pagare il mantenimento cumulativo
OptionHandToTop =
    { $count ->
        [one] mettere una carta dalla tua mano in cima al tuo grimorio
       *[other] mettere { $count } carte dalla tua mano in cima al tuo grimorio
    }
OptionHandToBottom =
    { $count ->
        [one] mettere una carta dalla tua mano in fondo al tuo grimorio
       *[other] mettere { $count } carte dalla tua mano in fondo al tuo grimorio
    }
OptionWithCounters = { $count } { $counter }
OptionNothing = non fare nulla
OptionExileHand = esiliare la tua mano
OptionDiscardHand = scartare la tua mano
OptionShuffleHandGraveyard = rimescolare la tua mano e il tuo cimitero nel tuo grimorio
OptionDraw =
    { $count ->
        [one] pescare una carta
       *[other] pescare { $count } carte
    }
OptionDrawPerEnergy = pescare una carta per ogni energia pagata
OptionDrawCommander = pescare carte pari al valore di mana più alto del tuo comandante
SideKhans = Khan
SideDragons = Draghi
SideAbzan = Abzan
SideJeskai = Jeskai
SideMardu = Mardu
SideSultai = Sultai
SideTemur = Temur
SideWar = Guerra
SidePeace = Pace
SideMoney = Denaro
SideFriends = Amici
SideSecrets = Segreti
SideFame = Fama
SideFortune = Fortuna
SideSilence = Silenzio
SideSnitch = Spia
SideBelieve = Credere
SideDoubt = Dubitare
SideNcr = RNC
SideLegion = Legione
OptionPayUpkeepEach = pagare il mantenimento cumulativo: { $price } per { $counter }
OptionRemoveCountersTarget = rimuovere { $count } { $counter } dal bersaglio
OptionTurnFaceUp = girarla a faccia in su
OptionPutCountersOnIt = mettere { $count } { $counter } su di essa
SideColoredCreature = { $creature } ({ $color })
OptionDestroyArtifacts = distruggere tutti gli artefatti
OptionSacrificeNontokenCreature = sacrificare una creatura non pedina
FacedControllerDraws =
    { $count ->
        [one] il suo controllore pesca una carta
       *[other] il suo controllore pesca { $count } carte
    }
FacedControllerSurveils =
    { $count ->
        [one] il suo controllore guarda la prima carta del suo grimorio e può metterla nel cimitero
       *[other] il suo controllore guarda le prime { $count } carte del suo grimorio e può metterne nel cimitero
    }
FacedMillDamage =
    { $count ->
        [one] il suo controllore macina una carta: danni a te pari al suo valore di mana
       *[other] il suo controllore macina { $count } carte: danni a te pari al loro valore di mana totale
    }
FacedMillLoseLife = il suo controllore macina una carta per { $counter }: perdere punti vita pari al loro valore di mana
FacedExileFreeCast = esiliare carte dal tuo grimorio fino a una non terra, che il suo controllore può lanciare gratis
FacedExileDamage =
    { $count ->
        [one] esiliare la prima carta del tuo grimorio: danni a te pari al suo valore di mana
       *[other] esiliare le prime { $count } carte del tuo grimorio: danni a te pari al loro valore di mana totale
    }
FacedControllerCastsFree = il suo controllore può lanciare una magia dalla mano senza pagarne il costo di mana
FacedControllerPutsFromHand = il suo controllore può mettere sul campo di battaglia una carta dalla mano ({ $kinds })
FacedControllerToken = il suo controllore crea una pedina { $token }
FacedControllerTokens = il suo controllore crea { $count } pedine { $token }
SideBrotherhood = Confraternita
SideEnclave = Enclave
SideMirran = Mirran
SidePhyrexian = Phyrexiano
SideNonAuraEnchantment = Incantesimo non Aura
NounCardsForFaceDownPile =
    { $count ->
        [one] carta per la pila a faccia in giù (le altre sono la pila a faccia in su)
       *[other] carte per la pila a faccia in giù (le altre sono la pila a faccia in su)
    }
ChoosePileForHandOf = Scegli una pila per la mano di { $player }; l’altra va nel suo cimitero
FaceDownPileRow =
    { $count ->
        [one] Pila a faccia in giù: { $count } carta
       *[other] Pila a faccia in giù: { $count } carte
    }
FaceUpPileRow = Pila a faccia in su: { $cards }
ChoosePileDestroyed = Scegli la pila che verrà distrutta
ChoosePileSacrificed = Scegli la pila che verrà sacrificata
ChoosePileExiled = Scegli la pila che verrà esiliata; l’altra va sul campo di battaglia
ChooseOnePile = Scegli una delle due pile
RestToYourGraveyard = { $selection }; ciò che non scegli va nel tuo cimitero
