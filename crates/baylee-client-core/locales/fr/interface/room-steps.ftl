RoomStepsHint = Dites ce qui doit changer à la table. Vous voyez chaque changement avant et vous décidez. L’IA reçoit vos mots et les places en chiffres, et des noms seulement si vous les écrivez.
RoomStepsPrompt = p. ex. Place les deux équipes en alternance
RoomStepsMore = Que faut-il changer ?
RoomStepsTitle = Proposition
RoomStepsGroupLeaves = Retirer de la table
RoomStepsGroupSeats = Places et équipes
RoomStepsGroupPlayers = IA et decks
RoomStepsGroupRules = Règles et départ
RoomStepsGroupRoom = Salon
RoomStepsGroupHost = Nouvel hôte
RoomStepsNow = Avant
RoomStepsThen = Après
# Arguments: what, from, to
RoomStepsChange = { $what } : { $from } → { $to }
# Arguments: seat
RoomStepsSeat = Place { $seat }
# Arguments: seat
RoomStepsAiAt = IA à la place { $seat }
RoomStepsSeating = Nouveau plan de table
RoomStepsSpread = Placer les équipes en alternance
# Arguments: player
RoomStepsFix = { $player } garde cette place
# Arguments: player
RoomStepsUnfix = { $player } peut de nouveau changer de place
# Arguments: player, what
RoomStepsStart = { $player } commence avec { $what }
# Arguments: player, what
RoomStepsStartMore = { $player } commence aussi avec { $what }
RoomStepsCardUnknown = une carte inconnue
# Arguments: player
RoomStepsStartPlain = { $player } commence selon les règles, sans supplément
# Arguments: player, other
RoomStepsStartLike = { $player } commence comme { $other }
# Arguments: player, decks
RoomStepsDeck = Deck pour { $player } : { $decks }
# Arguments: count, player, decks
RoomStepsDecks =
    { $count ->
        [one] Deck pour { $player } : { $decks }
       *[other] { $count } decks pour { $player }, un seul est tiré : { $decks }
    }
# Arguments: player
RoomStepsDeckOwn = { $player } joue son deck par défaut
# Arguments: player
RoomStepsRemove = Retirer { $player } de la table
# Arguments: player
RoomStepsRemoveNote = { $player } saura que cela vient de vous et pourra se rasseoir.
# Arguments: player
RoomStepsHost = { $player } devient l’hôte
# Arguments: player
RoomStepsHostNote = Ensuite, seul { $player } pourra organiser ce salon et vous le rendre.
RoomStepsReady = Vous êtes prêt
RoomStepsNotReady = Vous n’êtes pas prêt
RoomStepsBegin = Lancer la partie
RoomStepsModel = Modèle d’IA
RoomStepsAlready = Déjà le cas
RoomStepsForGood = Définitif
RoomStepsNews = Revérifié
RoomStepsNoRemove = Pour retirer quelqu’un, dites-le clairement et nommez la personne.
RoomStepsNoPlayerDeck = Chaque joueur choisit son deck.
RoomStepsNoPlayerName = Chaque joueur choisit son nom.
RoomStepsNoPlayerReady = Chaque joueur indique lui-même qu’il est prêt.
# Arguments: control
RoomStepsNoPassword = Vous seul définissez le mot de passe, sous « { $control } ».
RoomStepsNoClock = L’horloge ne peut pas être modifiée dans un salon ouvert.
RoomStepsNoSpectators = Les spectateurs ne peuvent pas être modifiés dans un salon ouvert.
RoomStepsNoCardDetails = Vous réglez à la main les marqueurs et les illustrations des cartes de départ.
RoomStepsNoOwnModel = Vous connectez et déconnectez votre propre IA à la main.
RoomStepsNoLeave = Vous quittez le salon vous-même.
RoomStepsNoUnclear = Une partie n’était pas claire. Dites-le autrement.
RoomStepsNoStart = La partie ne démarre que si vous le dites clairement.
RoomStepsNoOther = Le salon n’a pas de réglage pour cela.
RoomStepsNoSeat = Cette place n’existe pas.
RoomStepsNoGone = Quelqu’un d’autre a pris cette place entre-temps.
RoomStepsNoTaken = Un joueur occupe cette place.
RoomStepsNoNobody = Personne n’occupe cette place.
RoomStepsNoModelMove = Un modèle d’IA reste à sa place.
RoomStepsNoMoves = Personne ne peut être déplacé dans ce salon.
RoomStepsNoTeams = Il n’y a pas encore deux équipes.
RoomStepsNoPersonStays = Un joueur perdrait sa place.
RoomStepsNoGiantSeats = Troll à deux têtes se joue à quatre places.
RoomStepsNoGiantLife = Troll à deux têtes commence à 30 ou 60 points de vie, les mêmes pour tous.
RoomStepsNoCard = Le client ne connaît pas l’une de ces cartes.
RoomStepsNoManyCards = Trop de cartes de départ pour une place.
RoomStepsNoDeck = Aucun deck adapté trouvé.
# Arguments: deck
RoomStepsNoDeckFits = « { $deck } » ne convient pas à ce salon.
RoomStepsNoOneDeck = Vous jouez un seul deck.
RoomStepsNoManyDecks = Trop de decks pour une IA.
RoomStepsNoOldServer = Ce serveur ne sait pas encore le faire.
RoomStepsNoWhichModel = Précisez le modèle d’IA voulu.
RoomStepsNoModel = Aucun modèle d’IA n’est disponible ici.
RoomStepsNoName = Ce nom n’est pas autorisé.
RoomStepsNoTeam = Cette équipe n’existe pas.
RoomStepsNoPerson = Seul un joueur peut être l’hôte.
RoomStepsNoLocal = Cela ne fonctionne que dans un salon sur un serveur.
RoomStepsNoReady = Tout le monde n’est pas prêt.
RoomStepsNoHostReady = Avec un deck, vous êtes toujours prêt. La partie attend que vous la lanciez.
RoomStepsNoFreeSeats = Une place est encore libre.
RoomStepsNoOneSide = Tout le monde serait dans la même équipe.
RoomStepsNoWay = Le salon ne le permet pas.
# Arguments: count
RoomStepsAccept =
    { $count ->
        [one] Accepter { $count } changement
        [many] Accepter { $count } changements
       *[other] Accepter { $count } changements
    }
RoomStepsRefuse = Refuser
RoomStepsRefused = Refusé, rien n’a changé. Dites ce qui doit être différent.
RoomStepsChanged = Le salon a changé. Les lignes marquées ont été revérifiées.
# Arguments: piece
RoomStepsUnsure = Je n’ai pas pris « { $piece } » pour le nom d’un joueur, car c’est ambigu ici. Indiquez plutôt la place.
RoomStepsNothing = L’assistant n’a rien trouvé à changer.
RoomStepsDraft = Enregistrez ou annulez d’abord vos propres modifications.
RoomStepsAsking = L’assistant réfléchit encore.
RoomStepsNoLine = Aucun changement possible n’est sélectionné.
RoomStepsNoEffect = Ensemble, ces changements laissent le salon tel qu’il est.
# Arguments: done, count
RoomStepsRunning = Étape { $done } sur { $count }
RoomStepsStopping = Arrêt après ce changement
RoomStepsStop = Arrêter
# Arguments: count
RoomStepsDone =
    { $count ->
        [one] { $count } changement effectué
        [many] { $count } changements effectués
       *[other] { $count } changements effectués
    }
RoomStepsUndone = Annulé. Le salon est comme avant.
RoomStepsUndonePart = Annulé, sauf ceci :
RoomStepsStayPlayer = Un joueur parti ne revient pas de lui-même.
RoomStepsStayModel = Un modèle d’IA parti ne revient pas de lui-même.
RoomStepsStayDecks = Cet appareil ne connaît pas les decks précédents de l’IA.
RoomStepsStayOwnDeck = Votre propre deck reste tel qu’il est.
RoomStepsStayList = Cet appareil ne connaît pas la liste d’interdictions précédente.
RoomStepsStayReady = Les joueurs doivent de nouveau indiquer qu’ils sont prêts.
# Arguments: done, count
RoomStepsStopped = Arrêté. Étapes effectuées : { $done } sur { $count }.
# Arguments: change
RoomStepsStoppedAt = Non effectué : { $change }
# Arguments: change
RoomStepsOpen = Non confirmé : { $change }
RoomStepsStopRefused = Le salon ne l’a pas accepté.
RoomStepsStopLost = Le serveur est resté injoignable. Le changement a peut-être été effectué.
RoomStepsStopUnseen = Le salon ne montre pas encore ce changement. Il a peut-être été effectué.
RoomStepsStopChanged = Quelqu’un d’autre a modifié le salon entre-temps.
RoomStepsStopHost = Vous avez arrêté.
# Arguments: control
RoomStepsPassword = Les mots de passe ne vont jamais à l’IA. Le vôtre se règle sous « { $control } ».
RoomStepsTurns = Alterner les équipes
RoomStepsTurnsWords = Place les équipes en alternance
RoomStepsTeams = Deux équipes
RoomStepsTeamsWords = Forme deux équipes, placées en alternance
RoomStepsFill = Compléter avec des IA
RoomStepsFillWords = Donne les places libres à des IA avec des decks adaptés
RoomStepsQuick = Partie plus courte
RoomStepsQuickWords = Commencez à 30 points de vie avec un mulligan gratuit
