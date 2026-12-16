ConfirmBlockBody = { $name } ne peut plus vous écrire, vous inviter ou demander à être votre ami, et vous ne voyez plus rien de cette personne. Vous pouvez lever le blocage dans Chat et confidentialité.
ConfirmLeaveGroupTitle = Quitter « { $name } » ?
ConfirmLeaveGroupBody = Vous ne lisez et n’écrivez plus dans « { $name } ». Seule une nouvelle invitation permet d’y revenir.
ConfirmDeleteGroupTitle = Supprimer « { $name } » ?
ConfirmDeleteGroupBody = « { $name } » disparaît pour tous les membres, avec son historique. Cette action est irréversible.
ConfirmRemove = Retirer
ConfirmLeave = Quitter
ConfirmDelete = Supprimer
FilterTitle = { $tab } · contenu de cet onglet
KindGlobal = Chat du lobby
KindLog = Journal de partie
KindTable = Chat de table
KindTeam = Chat d’équipe
KindWhispers = Messages privés
KindGroups = Groupes
KindNotices = Avis
KindPresence = Amis en ligne/hors ligne
KindTimestamps = Horodatages
FilterNote = Une ligne apparaît dans chaque onglet où son type est coché. Le nom de l’onglet et l’endroit où vous écrivez restent inchangés.
EmptyGlobal = Saluez toutes les personnes en ligne dans le lobby ! Le chat du lobby est public et non chiffré.
EmptyGlobalGuest = Rien ici pour le moment. Le chat du lobby est public et non chiffré.
EmptyTable = Rien n’a encore été dit. Ce que vous écrivez ici va aux joueurs de cette table, chiffré.
EmptyRoom = Dites bonjour – les joueurs qui s’assiéront ici le liront.
EmptyTeam = Pas encore de discussion d’équipe. Seule votre équipe lit cet onglet.
EmptyPrivate = Aucun message privé. Tapez /w Nom#tag ou cliquez sur un nom dans le chat.
EmptyGroupNone = Vous n’êtes encore dans aucun groupe.
EmptyGroup = Personne n’a encore écrit dans { $group }.
EmptyAll = Rien pour le moment.
EmptyFiltered = Cet onglet n’affiche rien. ⚙ permet de choisir son contenu.
WriteWhisper = Message privé à { $player }…
TypeWhisper = Tapez /w Nom#tag…
CopyButton = Copier
ReplyButton = Répondre
AddFriendButton = Ajouter comme ami
GuestTag = Invité
GuestNamed = { $name } (invité)
GuestNoLobbyChat = Les invités peuvent lire le chat du lobby mais pas y écrire
GuestNoContact = Les invités ne peuvent pas être ajoutés ni contactés
IgnoreButton = Ignorer
ReportMessage = Signaler le message
RetryButton = Réessayer
RemoveButton = Retirer
GotIt = Compris
MarkVerified = Marquer comme vérifié
ClearVerified = Effacer la vérification
EncryptionTitle = Chiffré de bout en bout
SafetyWith = Numéro de sécurité avec { $player }
DevicesOf = Appareils de { $player } : { $devices }
NoKeysYet = Ses clés ne sont pas encore connues : écrivez-lui une fois.
PrivacyTitle = Chat et confidentialité
WhoMayWhisper = Qui peut m’envoyer des messages privés
WhispersFriends = Amis uniquement
WhispersTables = Amis, ma table et mon monde d’aventure
AcceptRequests = Accepter les demandes d’amis
ShareTable = Montrer à mes amis à quelle table je suis
KeepHistory = Conserver l’historique du chat sur cet appareil
HistoryOff = Désactivé
HistoryDays =
    { $count ->
        [one] { $count } jour
       *[other] { $count } jours
    }
SoundsLabel = Sons
SoundMention = Mentions
SoundFriendOnline = Un ami se connecte
ToastTextLabel = Afficher le texte des messages dans les notifications
YourDevices = Vos appareils
ThisDevice = Cet appareil
ForgetDevice = Oublier cet appareil
ForgetConfirm = Supprime les clés et l’historique de chat de cet appareil ici et sur le serveur. Appuyez à nouveau pour confirmer.
BlockedPlayers = Joueurs bloqués
OnLabel = Activé
OffLabel = Désactivé
Members = Membres
YouMark = (vous)
InvitedMark = (invité)
OwnerMark = propriétaire
InviteToWatch = Inviter à observer
NotAtTable = Asseyez-vous à une table pour inviter des amis
ChatOffline = Reconnexion du chat…
RecentPlayers = Joueurs récents
StatusLabel = Statut : { $status }
GroupInviteFrom = { $group } · de { $player }
SectionPlaying = En partie
SectionAtTable = À une table
SectionInLobby = Dans le lobby
UnreadMarker = Nouveau
PrivacyButton = Chat et confidentialité…
NoticeUnread =
    { $count ->
        [one] { $count } message de chat non lu
       *[other] { $count } messages de chat non lus
    }
NoticeFriendRequest = Demande d’ami de { $player }
CardYou = C’est vous
CardFriend = Amis
CardFriendToday = Amis depuis aujourd’hui
CardFriendDays =
    { $count ->
        [one] Amis depuis { $count } jour
       *[other] Amis depuis { $count } jours
    }
CardFriendMonths =
    { $count ->
        [one] Amis depuis { $count } mois
       *[other] Amis depuis { $count } mois
    }
CardFriendYears =
    { $count ->
        [one] Amis depuis { $count } an
       *[other] Amis depuis { $count } ans
    }
CardAskedYou = Souhaite être votre ami
CardAsked = Demande d’ami envoyée
CardBlocked = Bloqué
CardGuest = Invité · ne peut pas être ajouté
CardPlayedToday = Vous avez joué ensemble aujourd’hui
CardPlayedDays =
    { $count ->
        [one] Vous avez joué ensemble il y a { $count } jour
       *[other] Vous avez joué ensemble il y a { $count } jours
    }
CardOwnGames =
    { $count ->
        [one] { $count } partie · { $wins } gagnée
       *[other] { $count } parties · { $wins } gagnées
    }
CardNoGames = Aucune partie jouée
