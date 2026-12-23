RunDont = Non farlo
RunDontAll = Nessuna delle { $count }
RunDontRest =
    { $count ->
        [one] Non per l'ultima
       *[other] Non per le altre { $count }
    }
RunAllAt = Tutte e { $count } su { $target }
RunSend = Invia { $chosen } di { $count }
RunSendAll = Invia tutte e { $count }
RunCounter = { $chosen } di { $count } scelte
RunHint = { $count } abilità uguali in attesa. Scegli un bersaglio per ognuna o uno per tutte.
RunClickSends = Il bersaglio che scegli viene inviato subito.
RunOwnSide = È il tuo stesso lato. Conferma se lo vuoi davvero.
RunLoses =
    { $amount ->
        [one] Perde { $amount } punto vita
       *[other] Perde { $amount } punti vita
    }
RunNoAll = No a tutte e { $count }
RecallChip = Ricorda
RecallChipHint = D'ora in poi il client dà questa risposta per te. Premi ancora per più tempo. Chiede appena qualcosa è cambiato.
RecallTurn = Questo turno
RecallGame = Questa partita
RecallDeck = Questo mazzo
RecallAlways = Sempre
RecallYes = Sì
RecallNo = No
RecallNoTarget = Nessun bersaglio
RecallPass = Passa
RecallMyself = Tu
RecallOpponent = Il tuo avversario
RecallMine = Tuo: { $name }
RecallTheirs = { $name } di un avversario
RecallSameTarget = Stesso bersaglio
RecallOneDeck = Un mazzo
RecallTargetGone = Bersaglio assente
RecallAnswering = Risposta ricordata: { $answer }
RecallAnswered = { $name }: { $answer }
RecallLearned = Ricordato · { $span } · { $answer }
RecallAsBefore = Come prima: { $answer }
RecallStop = Ferma
RecallStopHint = Rispondi tu a tutto fino alla fine di questo turno.
RecallResume = Usale di nuovo
RecallPaused = Le risposte ricordate sono ferme in questo turno.
RecallGone = Il bersaglio ricordato non c'è.
RecallSeveral = Più di un bersaglio corrisponde a quanto ricordato.
RecallSpent = Un'abilità precedente lo distrugge già.
RecallOwnSide = Questa volta il bersaglio è dalla tua parte.
RecallOtherController = Ora un'altra persona controlla il bersaglio.
RecallKills = Questa volta è letale.
RecallKillsNoMore = Questa volta non è letale.
RecallCostsYou = Ti costerebbe la partita.
RecallUncounted = Ora il client non può calcolare che cosa farebbe.
RecallResponse = Un avversario ha qualcosa in pila.
RecallResponded = Un avversario ha risposto.
RecallOtherChooser = Stai decidendo per un'altra persona.
RecallTitle = Risposte ricordate
RecallEmpty = Ancora niente. Premi «Ricorda» accanto a una risposta e comparirà qui.
RecallHow = Il client dà queste risposte per te e chiede quando qualcosa è cambiato.
RecallForgetAll = Dimentica tutto
RecallForgetSure = Dimenticare davvero tutto?
OftenSearchedWith = Cercate spesso con { $card }
ForgetDeckSearches = Dimentica tutte le ricerche di questo mazzo
