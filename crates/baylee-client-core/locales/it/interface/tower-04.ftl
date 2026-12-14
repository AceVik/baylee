EchoesCradleTier = Puoi pagare { $mana } mana di qualsiasi tipo per creare una Pianta verde 1/1.
EchoesCradleTwoTier = Puoi pagare { $mana } mana di qualsiasi tipo per creare due Piante verdi 1/1.
EchoesBannerTier = Le pedine creatura che controlli prendono +{ $power }/+{ $toughness }.
EchoesBannerTrample = Hanno anche travolgere.
EchoesHarvestEvent = Ogni pedina creatura che controlli che muore conserva qui una carica. Altre morti e l’esilio non contano.
EchoesRootsEvent = Ogni pedina creatura che entra sotto il tuo controllo conserva qui una carica. Le creature non pedina non contano.
EchoesStoredManaTier =
    { $count ->
        [one] TAPpa e spendi una carica: aggiungi { $mana } mana { $color }.
       *[other] TAPpa e spendi { $count } cariche: aggiungi { $mana } mana { $color }.
    }
EchoesStoredManaFreeTier =
    { $count ->
        [one] Spendi una carica: aggiungi { $mana } mana { $color }. Senza TAPpare.
       *[other] Spendi { $count } cariche: aggiungi { $mana } mana { $color }. Senza TAPpare.
    }
EchoesColorlessMana = incolore
EchoesGreenMana = verde
EchoesSatchel = Borsa dello studioso
EchoesCompass = Bussola del viandante
EchoesGrove = Bosco vivente
EchoesHealing = Pozione curativa
EchoesMana = Pozione di mana
EchoesMythic = Pozione mitica
EchoesUnknownCard = Carta non disponibile in questo client
EchoesCardEffect = Aggiunge una copia alla tua collezione. Modifica il deck per includerla.
EchoesHealingEffect = Un uso: guadagni 5 punti vita tramite un’abilità attivata.
EchoesManaEffect = Un uso: aggiungi un mana di un qualsiasi colore tramite un’abilità di mana.
EchoesMythicEffect = Materiale di fabbricazione: combina con una reliquia rara per crearne la forma rara mitica. Non si può usare al tavolo.
EchoesLifeEffect = +{ $life } punti vita iniziali se equipaggiato.
EchoesCardsEffect = +{ $cards } carte iniziali · +{ $maximum } dimensione massima della mano se equipaggiato.
EchoesMulliganEffect = +{ $number } mulligan gratuiti se equipaggiato.
EchoesGroveEffect =
    { $count ->
        [one] Inizia con un artefatto rimovibile che crea una Pianta verde 1/1 all’inizio di ogni tuo mantenimento.
       *[other] Inizia con un artefatto rimovibile che crea { $count } Piante verdi 1/1 all’inizio di ogni tuo mantenimento.
    }
EchoesDeckCount = Il tuo deck · { $number } / 40–60 carte
EchoesDeckRules = Le terre base sono gratuite. Usa le carte possedute, fino a quattro copie ciascuna. Le modifiche alla bozza restano locali fino al salvataggio.
EchoesSaveDeck = Salva deck
EchoesResetDeck = Scarta modifiche
EchoesAdd = Aggiungi
EchoesRemove = Rimuovi
EchoesConfirmBuy = Acquisti { $goods } per { $price } oro? Destinazione: { $destination }. L’offerta viene consumata solo dopo la conferma del server.
EchoesConfirmSell = Vendi { $goods } per { $price } oro? Questa istanza posseduta viene consumata.
EchoesConfirmMove = Sposti { $goods } in { $destination }? Un eventuale occupante viene scambiato con lo spazio precedente.
EchoesConfirmFuse = Consuma questi ingredienti: { $ingredients }. La reliquia più forte va in { $destination }. Gli ingredienti consumati non possono essere recuperati.
EchoesConfirmDeck = Salvi questo deck da { $number } carte per il prossimo duello?
EchoesConfirmPin = { $action }: { $goods }?
EchoesFreezeConfirm = Congeli lo scaffale? Gli oggetti invenduti restano per la prossima visita. Gli spazi vuoti si riempiono.
EchoesThawConfirm = Scongeli lo scaffale? Tutti gli oggetti cambieranno al prossimo aggiornamento o visita.
EchoesRewardReady = Scegli il bottino
EchoesConfirmReward = Prendi queste { $count } carte? Le carte già possedute danno invece l’oro indicato.
EchoesRewardCount = { $selected } di { $required } selezionate
EchoesRewardLead = Una parte della configurazione avversaria, conquistata in battaglia. Scegli carte per questa spedizione; aggiungile al deck nel negozio. Le carte già nella collezione danno invece l’oro indicato.
EchoesRewardDuplicate = Già posseduta · +{ $gold } oro
EchoesRewardInspect = Leggi carta
EchoesRewardSelected = Selezionata
EchoesRewardSelect = Scegli
EchoesRewardEmpty = Questo avversario non aveva carte non base idonee. Ricevi comunque l’oro del duello.
EchoesRewardClaim = Riscatta bottino e continua
EchoesFreezeShelf = Congela scaffale
EchoesShelfFrozen = Scaffale congelato
EchoesConfirmRefresh = Spendi { $price } oro per sostituire tutte le offerte non fissate? Quelle fissate restano.
EchoesConfirmMythic = Sostituisci l’offerta di utilità { $number } con una Pozione mitica da 24 oro? Un eventuale blocco su quell’offerta verrà rimosso. Questo non acquista la pozione.
EchoesSellCardBtn = Vendi +{ $gold } oro
EchoesSellCardTip = Vendi carta inutilizzata per { $gold } oro
EchoesSellSaveFirstTip = Salva prima le modifiche al deck per vendere le carte rimosse
EchoesCardSold = { $card } venduta per +{ $gold } oro
EchoesRunSortNewestTip = Ordina per più recenti
EchoesRunSortNameTip = Ordina per nome (A–Z)
EchoesRunSortValueTip = Ordina per valore in oro
EchoesRunSortFamilyTip = Ordina per famiglia oggetto
EchoesRunSortRarityTip = Ordina per rarità
EchoesRunGroupsTip = Raggruppa oggetti
EchoesFreezeShelfTip = Congela scaffale – conserva gli oggetti invenduti per la prossima visita
EchoesThawShelfTip = Scaffale congelato – clicca per scongelare
EchoesDeckButtonTip = Modifica deck ({ $count } carte)
EchoesRetireTip = Abbandona – termina questa spedizione
EchoesNotEnoughGold = Oro insufficiente
EchoesSpareCardsToggle = Carte in più ({ $count })
EchoesSpareCardsTitle = Vendi carte in più
EchoesSpareCardsLead = Le carte non base possedute fuori dal deck attivo e dal sideboard possono essere vendute per oro.
EchoesSpareCardsNoneTip = Nessuna carta non base inutilizzata fuori dal deck
EchoesConfirmSellCard = Vendi { $card } per { $price } oro? Una copia inutilizzata viene rimossa dalla collezione della spedizione.
EchoesRewardClaimProgress = Riscatta bottino ({ $selected } / { $required })
EchoesRewardNeedMore =
    { $count ->
        [one] Scegli ancora 1 carta per continuare
       *[other] Scegli ancora { $count } carte per continuare
    }
EchoesRewardMaxSelected = Selezione piena – clicca prima una carta selezionata per deselezionarla
EchoesRewardEarnedGold = +{ $gold } oro
EchoesRewardGoldBreakdownTip = Mostra dettaglio oro
EchoesRewardSourceDuel = Completamento duello
EchoesRewardSourceRelics = Reliquie equipaggiate
EchoesRewardSourceDuplicates = Conversione duplicati (al riscatto)
EchoesRewardDuplicateShort = Posseduta · +{ $gold } oro
EchoesRewardViewDeck = Vedi deck ({ $count })
EchoesRewardCurveLabel = Curva di mana
AdventCalendar = Taverna d’inverno · Calendario dell’Avvento
AdventTavern = Taverna d’inverno
AdventName = Calendario dell’Avvento
AdventGallery = La mia collezione
AdventDoors = Calendario
AdventUnavailable = Central non ha completato la richiesta.
AdventRetry = Riprova
AdventLoading = Caricamento da Central…
AdventImageLoading = Caricamento delle tue illustrazioni private…
AdventImageFailed = Impossibile caricare l’illustrazione.
AdventApplyDeck = Applica a un deck
AdventEmpty = Le ricompense dell’Avvento raccolte appariranno qui.
AdventDoor = Casella { $door }
AdventLocked = Non ancora aperta
AdventAvailable = Enigma disponibile
AdventSolved = Risolto
