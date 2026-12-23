RunDont = Ne pas le faire
RunDontAll = Aucune des { $count }
RunDontRest =
    { $count ->
        [one] Pas pour la dernière
       *[other] Pas pour les { $count } autres
    }
RunAllAt = Les { $count } sur { $target }
RunSend = Envoyer { $chosen } sur { $count }
RunSendAll = Envoyer les { $count }
RunCounter = { $chosen } sur { $count } choisies
RunHint = { $count } capacités identiques attendent. Choisissez une cible pour chacune ou une pour toutes.
RunClickSends = La cible choisie est envoyée aussitôt.
RunOwnSide = C'est votre propre camp. Confirmez si c'est voulu.
RunLoses =
    { $amount ->
        [one] Perd { $amount } point de vie
       *[other] Perd { $amount } points de vie
    }
RunNoAll = Non aux { $count }
RecallChip = Retenir
RecallChipHint = Le client donnera désormais cette réponse pour vous. Appuyez encore pour plus longtemps. Il demande dès que quelque chose a changé.
RecallTurn = Ce tour
RecallGame = Cette partie
RecallDeck = Ce deck
RecallAlways = Toujours
RecallYes = Oui
RecallNo = Non
RecallNoTarget = Aucune cible
RecallPass = Passer
RecallMyself = Vous
RecallOpponent = Votre adversaire
RecallMine = Votre { $name }
RecallTheirs = { $name } d'un adversaire
RecallSameTarget = Même cible
RecallOneDeck = Un deck
RecallTargetGone = Cible disparue
RecallAnswering = Réponse retenue : { $answer }
RecallAnswered = { $name } : { $answer }
RecallLearned = Retenu · { $span } · { $answer }
RecallAsBefore = Comme avant : { $answer }
RecallStop = Arrêter
RecallStopHint = Vous répondez à tout vous-même jusqu'à la fin de ce tour.
RecallResume = Les réutiliser
RecallPaused = Les réponses retenues sont arrêtées ce tour-ci.
RecallGone = La cible retenue n'est pas là.
RecallSeveral = Plusieurs cibles correspondent à ce qui est retenu.
RecallSpent = Une capacité précédente le détruit déjà.
RecallOwnSide = Cette fois, la cible est dans votre camp.
RecallOtherController = Quelqu'un d'autre contrôle la cible maintenant.
RecallKills = Cette fois, c'est mortel.
RecallKillsNoMore = Cette fois, ce n'est pas mortel.
RecallCostsYou = Cela vous coûterait la partie.
RecallUncounted = Le client ne peut pas calculer maintenant ce que cela ferait.
RecallResponse = Un adversaire a quelque chose sur la pile.
RecallResponded = Un adversaire a répondu.
RecallOtherChooser = Vous décidez pour quelqu'un d'autre.
RecallTitle = Réponses retenues
RecallEmpty = Rien encore. Appuyez sur « Retenir » à côté d'une réponse et elle apparaîtra ici.
RecallHow = Le client donne ces réponses pour vous et demande quand quelque chose a changé.
RecallForgetAll = Tout oublier
RecallForgetSure = Vraiment tout oublier ?
OftenSearchedWith = Souvent cherchées avec { $card }
ForgetDeckSearches = Oublier toutes les recherches de ce deck
