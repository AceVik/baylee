VaultTitle = Coffre local chiffré
VaultExplain = Votre mot de passe de compte déverrouille les clés locales du chat. Après une réinitialisation du mot de passe, utilisez votre ancien mot de passe de coffre. Un nouveau mot de passe protège les mêmes clés. Répétez-le dans le dernier champ. Créer un coffre ajoute un nouvel appareil de chat. Les invités et les onglets du navigateur ne conservent les clés qu’en mémoire.
VaultOpen = Déverrouiller le chat
VaultPassword = Mot de passe du coffre
VaultPasswordAgain = Répéter le nouveau mot de passe du coffre
VaultPasswordMismatch = Les deux nouveaux mots de passe du coffre diffèrent.
VaultNewPassword = Nouveau mot de passe du coffre (facultatif)
VaultUnlock = Déverrouiller / changer le mot de passe du coffre
VaultCreate = Créer un nouveau coffre chiffré
VaultConfirmCreate = Confirmer : créer un nouvel appareil de chat
VaultLater = Continuer sans chat · Échap
VaultWorking = Déverrouillage… Vous pouvez continuer à jouer pendant cette opération.
VaultWrongPassword = Déverrouillage impossible : mot de passe d’origine incorrect ou coffre endommagé. Rien n’a été remplacé.
VaultMissing = Aucun coffre chiffré trouvé. Vous pouvez en créer un nouveau.
VaultBusy = Une autre opération ou un autre processus Baylee utilise encore le coffre.
VaultExists = Un coffre ou des données de chat existent déjà. Le déverrouillage conserve les clés existantes.
VaultFailed = Le coffre n’a pas pu être lu ou enregistré en toute sécurité. Les données existantes ont été conservées.
MessageDropped = Un message a échoué à la vérification et a été écarté
UnknownDevice = Un message de { $player } provenait d’un appareil non vérifiable et a été écarté
MisaddressedDropped = Un message qui n’appartenait pas à cette conversation a été écarté
DeviceAdded = { $player } a ajouté un appareil ({ $device } · { $date })
DeviceRemoved = { $player } a retiré un appareil
VerifyAgain = Les appareils de { $player } ont changé · Vérifiez à nouveau
VerifyToSend = Votre message attend que vous vérifiiez les appareils de { $player } · ouvrez le cadenas
VerifyToRead = { $player } a écrit depuis des appareils que vous n’avez pas encore vérifiés · ouvrez le cadenas pour lire
OwnDeviceAdded = Un nouvel appareil a été ajouté à votre compte : { $device } · { $date }. Ce n’est pas vous ? Retirez-le dans Paramètres → Chat et confidentialité → Vos appareils ; l’administrateur du gateway peut réinitialiser votre mot de passe.
RosterMismatch = Le serveur a indiqué une personne absente de cette table ; votre message ne lui a pas été envoyé
NoChatHere = { $player } n’a pas de chat sur ce serveur et ne verra pas vos messages de table
NoChatYet = { $player } n’a pas encore configuré le chat · votre message attendra
SendFailed = Non envoyé
SendNotAllowed = Vous ne pouvez pas écrire dans cette conversation
SendTooLarge = Ce message est trop long
SendRecipientFull = Trop de messages sont en attente pour cette personne ; réessayez plus tard
SendStale = L’horloge de votre ordinateur est incorrecte ; le message a été refusé
ChatOff = Ce serveur n’a pas de chat
SendRefused = Le serveur a refusé le message
UnknownCommand = Commande /{ $command } inconnue – /help les répertorie
MissingName = /{ $command } nécessite un nom
MissingText = /{ $command } nécessite un message
NoTable = Vous n’êtes pas assis à une table
NoTeam = Cette table n’a pas d’équipes
NoGroup = Aucun groupe auquel écrire
NoGroupNumber = Vous n’avez pas de groupe numéro { $number }
NoReply = Personne ne vous a encore envoyé de message privé
NoSuchPlayer = Aucune personne nommée « { $name } » parmi vos amis, messages privés récents ou à cette table
AmbiguousName = « { $name } » pourrait être : { $candidates }
GuestsCannot = Les invités n’ont ni liste d’amis ni groupes
PrivateCard = L’identité de cette carte ne vous appartient pas à partager
OwnCardHint = Vous nommez une carte que vous seul pouvez voir
MemberJoined = { $player } a rejoint le groupe (avis du serveur)
MemberLeft = { $player } a quitté le groupe (avis du serveur)
GroupRenamed = Le groupe s’appelle maintenant { $group } (avis du serveur)
OwnerNow = { $player } est maintenant propriétaire du groupe (avis du serveur)
Invited = { $player } invité
InviteDeclined = { $player } a refusé
WhoLine =
    { $count ->
        [one] { $player } · { $count } appareil
       *[other] { $player } · { $count } appareils
    }
WhoNobody = Personne d’autre dans cette conversation
Cleared = Historique effacé sur cet appareil
Muted = Notifications de cette conversation désactivées
Unmuted = Notifications de cette conversation réactivées
Ignoring = Lignes de { $player } masquées sur cet appareil
NotIgnoring = Lignes de { $player } à nouveau affichées
NickSet = { $player } apparaît maintenant comme { $nick } sur cet appareil
NickCleared = { $player } apparaît à nouveau sous son propre nom
HiddenLines = { $count } messages masqués
HiddenLine = 1 message masqué
EncryptedTo =
    Chiffré pour { $count } { $count ->
        [one] joueur
       *[other] joueurs
    } ({ $devices } { $devices ->
        [one] appareil
       *[other] appareils
    })
NoteOneDevice = 1 appareil
NoteDevices = { $count } appareils
NoteOnePerson = 1 personne
NotePeople = { $count } personnes
EncryptedWith =
    Chiffré de bout en bout · { $player } ({ $count } { $count ->
        [one] appareil
       *[other] appareils
    })
NoticeBody =
    Les messages sont chiffrés de bout en bout pour les appareils destinataires indiqués. Comparez les numéros de sécurité par un canal fiable : le gateway fournit les clés du premier contact et les membres des groupes ou tables ; un opérateur malveillant peut donc présenter de faux destinataires. Les clés vérifiées des correspondants ne vérifient pas à elles seules l’appartenance au groupe. Le serveur conserve les messages chiffrés jusqu’à { $count } { $count ->
        [one] jour
       *[other] jours
    } avant livraison et voit qui écrit à qui, les noms de groupes et les statuts en ligne. Un signalement envoie ce message aux modérateurs. Toute personne pouvant utiliser votre appareil déverrouillé peut lire son historique de chat.
KeysInPasswordVault = Vos clés sont chiffrées localement. Votre mot de passe de compte déverrouille le coffre ; une réinitialisation ne peut pas le récupérer. Conservez votre mot de passe d’origine jusqu’à avoir aussi changé celui du coffre.
KeysInCentralVault = Vos clés de chat sont chiffrées dans votre compte Baylee. Une session de compte utilise l’identité de chat partagée ; la connexion restaure son archive chiffrée et les livraisons en attente.
CentralDeviceSignOut = Utilisez la déconnexion du compte pour déconnecter cette installation. L’identité de chat partagée restera disponible sur votre prochain appareil.
ArchivePending = Sauvegarde du chat en attente · gardez cet appareil en ligne
ArchiveFailed = Échec de la sauvegarde du chat · les derniers changements peuvent n’exister que sur cet appareil
ArchiveSaved = Le chat de cet appareil est sauvegardé
KeysInMemory = Vos clés ne sont conservées qu’en mémoire et sont perdues à la fermeture de Baylee.
SafetyCompare = Comparez ces numéros avec { $player }, en personne ou de vive voix. S’ils correspondent, marquez-les comme vérifiés.
SafetyVerified = Vérifié
SafetyNotVerified = Non vérifié
ToastFriendRequest = { $player } souhaite être votre ami
ToastFriendAccepted = { $player } a accepté votre demande d’ami
ToastJoinInvite = { $player } vous invite à { $table }
ToastWatchInvite = { $player } vous invite à observer { $table }

# An invite to a booster draft that waits for players.
# Arguments: player, table
ToastDraftInvite = { $player } vous invite à un booster draft : { $table }
ToastGroupInvite = { $player } vous invite dans le groupe { $group }
ToastGroupInvited = Vous êtes invité dans le groupe { $group }
ToastReported = Signalé. Merci.
ToastWhisper = { $player } vous écrit en privé : { $message }
ToastWhisperQuiet = { $player } vous a écrit en privé
ToastMention = { $player } vous a mentionné
ToastGroupLine = { $player } a écrit dans { $group }
ToastOnline = { $player } est en ligne
ToastTooManyDevices = Ce compte a déjà le nombre maximal d’appareils de chat ; retirez-en un dans Paramètres → Chat et confidentialité
ToastRegisterFailed = Le chat n’a pas pu démarrer sur cet appareil
ToastDeviceRemoved = Cet appareil a été retiré de votre chat ; son historique a été supprimé
ToastRefused = Le serveur a refusé
ToastNoSuchPlayer = Aucun joueur { $handle }
