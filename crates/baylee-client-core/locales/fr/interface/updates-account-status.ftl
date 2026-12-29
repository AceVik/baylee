UpdateCopied = Copié
UpdateNoSpace = Espace libre insuffisant pour installer cette mise à jour ({ $need } nécessaires, { $free } libres).
UpdateHintNetwork = Vérifiez votre connexion ; Baylee reprend là où il s’est arrêté.
UpdateHintServer = Le serveur de téléchargement a renvoyé une erreur ; réessayer bientôt aide généralement.
UpdateStatAverage = moy. { $rate }
UpdateStatPeak = pic { $rate }
UpdateStatStreams =
    { $count ->
        [one] { $count } connexion
       *[other] { $count } connexions
    }
UpdateStatResumed = repris à { $size }
UpdateRetrying = Problème de connexion ({ $why }) – nouvel essai dans { $secs } s, tentative { $attempt } sur { $of }
UpdateConnecting = Connexion…
UpdateRetryNow = Reconnexion (tentative { $attempt } sur { $of })…
UpdateTransferSpeed = Débit
UpdateTookSeconds = { $secs } s
UpdateTookMinutes = { $mins } min { $secs } s
UpdateAgoNow = à l’instant
UpdateAgoMinutes = il y a { $count } min
UpdateAgoHours = il y a { $count } h
UpdateAgoDays =
    { $count ->
        [one] il y a { $count } jour
       *[other] il y a { $count } jours
    }
UpdateLastChecked = Dernière vérification { $when }
UpdateDetailVersion = Version : { $from } → { $to }
UpdateDetailTarget = Cible : { $target }
UpdateDetailSize = Taille : { $size }
UpdateDetailPublished = Publié : { $date }
UpdateDetailVerified = Signature vérifiée (Ed25519 + SHA-256)
UpdateDetailTook = Transfert : { $elapsed } · moy. { $avg } · pic { $peak }
UpdateDetailRetries =
    { $count ->
        [one] { $count } nouvelle tentative
       *[other] { $count } nouvelles tentatives
    }
SignOut = Se déconnecter
DeleteAccount = Supprimer le compte
DeleteAccountQuestion = Supprimer le compte { $account } ?
DeleteAccountHint = Le compte, ses decks et ses paramètres seront définitivement supprimés de ce gateway et tous les appareils connectés seront déconnectés. Saisissez votre mot de passe pour confirmer.
DeleteGuestHint = L’invité, ses decks et ses paramètres seront définitivement supprimés de ce gateway.
DeleteAccountConfirm = Supprimer définitivement
DeleteAccountNeedsPassword = votre mot de passe
YourDecks = Vos decks
NewDeck = Nouveau deck
NewDeckShort = Deck
AddStarterDeck = Ajouter le deck de départ
NoDecksYet = aucun deck – ajoutez le deck de départ
Edit = Modifier
Delete = Supprimer
Tables = Tables
Search = RECHERCHER
SearchTables = Table ou hôte…
SearchCards = Nom, type, texte…
DoSearch = Rechercher
Refresh = Actualiser
OpenATableFor = Ouvrir une table pour
NoTablesOpen = Les tables sont calmes pour le moment. Ouvrez la vôtre et invitez quelqu’un à jouer.
OfflineReadyToPlay = Jouez maintenant contre l’IA de la maison ou créez une table pour choisir ses places et équipes.
GatewayUnreachable = Le gateway ne répond pas. Nouvelle tentative…
GatewayBack = Le gateway est de retour.
NoNewGames = Aucune nouvelle partie ne peut commencer pour le moment – le serveur est peut-être en cours de mise à jour. Les parties en cours continuent.
NoTableMatches = Aucune table ne correspond à « { $query } »
NoTableMatchesFilters = Aucune table ne correspond à ces filtres
Ready = Prêt
NotReady = Pas prêt
Start = Commencer
Leave = Quitter
UseMyDeck = utiliser mon deck
MakeHost = désigner comme hôte
SitHere = s’asseoir ici
AiNovice = Novice
AiCasual = Décontracté
AiSteady = Confirmé
AiSharp = Affûté
AiExpert = Expert
AiSeer = Devin (déloyal)
PageBack = ‹ Retour
PageMore = Plus ›
PageOf = { $first }–{ $last } sur { $total }
WaitingFor = en attente de { $player }
WaitingForYou = vous attend
AllReady = tous prêts
Locked = verrouillée
StateWaiting = en attente
StatePlaying = en partie
StateOver = terminée
TableOpenWaiting = votre table { $table } est ouverte – en attente d’un adversaire
TableOpenHouseWaiting = votre table est ouverte – organisez les places et commencez
TakingYourSeat = installation à votre place…
BackToLobby = Retour au lobby
SignedIn = connecté
SignedOut = déconnecté
NeedUsernameAndPassword = un nom d’utilisateur et un mot de passe
UsernameInvisible = ce nom d’utilisateur contient un caractère invisible
UsernameCharacters = un nom d’utilisateur ne contient que des lettres A–Z, chiffres et _ - .
UsernameLength = un nom d’utilisateur contient de 3 à 24 caractères
UsernameEdge = un nom d’utilisateur commence et se termine par une lettre ou un chiffre
UsernameDoubled = un nom d’utilisateur ne contient pas deux caractères _ - . consécutifs
YourUsernameIs = connecté – votre nom d’utilisateur est { $username } ; l’adresse fonctionne jusqu’à fin 2026
ContinueAsGuest = Continuer en tant que { $handle }
GuestName = NOM D’INVITÉ
GuestDefaultName = Invité
GuestNotice = Vous jouez en invité. Ce compte et ses decks sont supprimés environ 30 jours après votre dernière visite.
GuestEnded = cet invité a expiré – jouez comme nouvel invité ou connectez-vous
NoGuests = ce gateway n’accepte pas les invités
GuestSignOutQuestion = Déconnecter { $name } ?
GuestSignOutHint = Un invité ne peut pas se reconnecter. La déconnexion supprime cet invité et ses decks immédiatement.
GuestSwitchGatewayQuestion = Changer de gateway ?
GuestSwitchGatewayHint = Cet invité n’existe que sur ce gateway et ne peut pas se reconnecter. Changer le supprime ainsi que ses decks immédiatement.
NeedDisplayName = un nom affiché
BannedUntil = Ce compte est banni jusqu’au { $until }. Motif : { $reason }
BannedForGood = Ce compte est banni. Motif : { $reason }

HomeUpdateComing = Mise à jour en route
HomeUpdateReady = Redémarrer pour mettre à jour
NewerGatewayAwaited = Ce gateway utilise une version plus récente. La vôtre est en préparation et arrivera toute seule.
NewerGatewayArriving = Ce gateway utilise une version plus récente. La vôtre est en cours de téléchargement.
NewerGatewayReady = Ce gateway utilise une version plus récente. La vôtre est prête : redémarrez Baylee.
UpdateExpecting = La version { $version } est en préparation et arrivera toute seule
PageReload = Recharger
UpdateReadyAfterGame = Mise à jour { $version } prête – installation à la fermeture après votre partie
UpdateWaitsForGame = Votre mise à jour est prête. Elle attend votre partie en cours et s’installera quand vous quitterez après celle-ci.
UpdatePreparing = La version { $version } est en préparation
NewerGatewayPreparing = Ce gateway utilise une version plus récente. La vôtre est en préparation.
