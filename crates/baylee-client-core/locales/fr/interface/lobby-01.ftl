PlayerCount = { $count } joueurs
LobbyGuide = Choisissez votre deck, puis rejoignez ou ouvrez une table.
LobbyCounts =
    { $count } { $count ->
        [one] deck
       *[other] decks
    } · { $tables } { $tables ->
        [one] table correspondante
       *[other] tables correspondantes
    }
PlayOffline = Jouer hors ligne
PlayingOffline = Hors ligne : vos decks et une table d’IA de la maison
PlayTheHouse = Jouer contre la maison
SeatHouse = IA de la maison
RoomPassword = MOT DE PASSE DU SALON
PlayClearFilters = Effacer les filtres
Join = Rejoindre
SeatToAi = → IA
SeatToOpen = → libre
SeatToLlm = → modèle de langage
RoomLlmPlays = Modèle de langage : { $model }, effort { $effort }
RoomLlmEffortOwn = celui du modèle
RoomLlmNoEfforts = Ce modèle n’accepte aucun effort nommé par cette version.
RoomLlmRemove = Retirer le modèle
RoomLlmStarting = Son bridge prend la place une fois que le salon l’indique libre.
HostedEntry = Agent de la passerelle
HostedTitle = Agent de la passerelle pour la place { $seat }
HostedIntro = Choisissez un agent. La passerelle envoie les données de jeu de cette place au fournisseur choisi.
HostedAsking = Interrogation du gateway…
HostedNone = Ce gateway ne propose actuellement aucun modèle hébergé.
HostedBackAt = retour à partir de { $time }
HostedNotNow = indisponible pour le moment
HostedStarting = Démarrage…
HostedReady = Prêt
HostedFailed = Échec du modèle hébergé : { $reason }
HostedNoReason = aucune raison indiquée
HostedDataGoesTo = Les données de la partie vont à { $vendor }
HostedTakeBack = Reprendre
GameLlmTitle = Places de modèle de langage (débogage : dès la prochaine décision)
GameLlmHouse = IA de la maison
SeatOpen = place { $seat } · libre
SeatAi = place { $seat } · IA ({ $difficulty })
SeatTaken = place { $seat } · { $player }
SeatYours = place { $seat } · { $player } (vous)
Seated = { $count }/{ $total } assis
SeatCount = { $count } places
PlayAgain = Rejouer
PlayAsGuest = Jouer en invité
JoiningAsGuest = entrée en invité…
PlayingAsGuest = partie en invité
PlayingAgain = nouvelle partie…
OpponentSatDown = un adversaire s’est assis
GameEnded = la partie est terminée
RoomDraft = Paramètres non enregistrés · appliquez vos modifications avant de commencer.
RoomTitle = Votre table
RoomName = Nom du salon
RoomRules = Règles et position de départ
RoomHostHelp = Vous organisez la table. Les joueurs choisissent leur deck et confirment qu’ils sont prêts.
RoomOfflineHelp = Choisissez les decks et la force de l’IA. Ajustez les règles de départ si vous le souhaitez, puis lancez la partie.
RoomGuestHelp = L’hôte organise la table. Choisissez votre deck ci-dessous, puis indiquez que vous êtes prêt.
RoomPlayers = Joueurs et places
RoomLife = Points de vie de départ
RoomBoard = Trouver des permanents de départ
RoomStartingCards = Cartes de départ · { $count }
RoomApply = Appliquer les paramètres
RoomLockHelp = Laissez vide pour conserver le mot de passe actuel. Les modifications prennent effet avec Appliquer les paramètres.
RoomUnlock = Retirer le mot de passe
RoomTemplate = Modèle de départ
RoomCardAppearance = Édition et finition
RoomCardCounters = Marqueurs de départ
RoomCounterKind = Type de marqueur
RoomCounterHint = +1/+1, -1/-1, loyalty, lore, time, charge, poison, energy, rad, lifelink, level, flying, shadow, indestructible, hone ; toute paire +X/+Y ou -X/-Y ; custom:ID
RoomAddCounter = Ajouter un marqueur
RoomRemoveCard = Retirer la carte
RoomNoCardMatches = Aucun permanent correspondant.
RoomFast = Départ à cinq terrains
RoomPlanechase = Planechase · indisponible : les cartes planaires et le dé planaire ne sont pas encore implémentés.
RoomSuccession = Si l’hôte part, le joueur présent depuis le plus longtemps prend le relais.
RoomPickDeck = Choisir un deck
RoomDefault = Utiliser le deck par défaut
RoomNoDeck = Aucun deck sélectionné
PlayableOnly = Jouables uniquement
GameLogTitle = Journal de partie
GameLogEmpty = Rien ne s’est encore passé
GameLogNewBelow = Nouvelles lignes ci-dessous
GameLogLatest = Retour aux dernières lignes
GameLogTurnLines =
    { $count ->
        [one] { $count } ligne
       *[other] { $count } lignes
    }
SeatNumbered = Place { $seat }
SeatSideNone = sans équipe
SeatSide = équipe { $team }
GameClosedVerdict = La partie a été arrêtée
GameClosedReason = Un administrateur l’a arrêtée : { $reason }
PlayFormatAlchemy = Alchemy
PlayFormatBrawl = Brawl
PlayFormatCommander = Commander
PlayFormatCompetitiveBrawl = Competitive Brawl
PlayFormatDuel = Duel Commander
PlayFormatFuture = Future Standard
PlayFormatGladiator = Gladiator
PlayFormatHistoric = Historic
PlayFormatLegacy = Legacy
PlayFormatModern = Modern
PlayFormatOathbreaker = Oathbreaker
PlayFormatOldschool = Old School
PlayFormatPauper = Pauper
PlayFormatPauperCommander = Pauper Commander
PlayFormatPenny = Penny Dreadful
HostedBusy = Toutes les places sont prises
HostedLimit = Quota atteint
HostedChecking = Vérification de la connexion
HostedOff = Désactivé par la passerelle
HostedAuth = Authentification de la passerelle requise
HostedCheckFailed = Échec du test de connexion
