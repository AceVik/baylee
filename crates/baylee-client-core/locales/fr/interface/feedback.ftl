ReportButton = Signaler un problème
ReportKindBug = Bug
ReportKindImprovement = Suggestion
ReportKindFeedback = Feedback
ReportKindCrash = Plantage
ReportKindOther = Autre
ReportTextHint = Que s’est-il passé et à quoi vous attendiez-vous ?
ReportChars = { $count } / { $max } caractères
ReportTextTooLong = Le texte dépasse { $count } caractères.
ReportIncludeHeading = Envoyer aussi (mémorisé sur cet appareil) :
ReportAlways = Toujours envoyés : votre texte, la version de ce client et l’identifiant de la partie. Le gateway ajoute son propre enregistrement de la partie, qui ne nomme personne.
ReportAlwaysLocal = Toujours envoyés : votre texte et la version de ce client.
ReportCatSystem = Système et matériel
ReportCatSystemHint = Plateforme, nombre de processeurs, GPU, fenêtre et marges, langue, durée des images, FPS et cache des cartes.
ReportCatGame = La table telle que vous la voyez
ReportCatGameHint = Votre vue du terrain, la question ouverte et votre sélection. Rien de ce qui vous est caché.
ReportCatLog = Votre journal de partie
ReportCatLogHint = Les noms des autres joueurs sont remplacés par Joueur A, Joueur B, …
ReportCatSettings = Paramètres
ReportCatSettingsHint = Langue, affichage, touches et réponses mémorisées. Aucun nom, adresse ou token.
ReportCatScreenshot = Image de la fenêtre Baylee
ReportCatScreenshotHint = Uniquement la fenêtre de Baylee telle qu’elle était à l’ouverture du formulaire : jamais votre bureau, d’autres programmes ou fenêtres. Elle peut montrer les noms d’autres joueurs.
ReportCatNothing = (rien à envoyer ici)
ReportCatNoShotOnWeb = (la version navigateur ne prend pas d’image)
ReportCatScreenshotHintWeb = Le client navigateur ne peut pas capturer sa fenêtre ; les rapports envoyés ici ne contiennent donc jamais de screenshot. Ce réglage s’applique aux rapports envoyés depuis le client de bureau.
ReportShotSize = { $width } × { $height }, { $kilobytes } Ko
ReportCrashesBox = Envoyer automatiquement les rapports de plantage
ReportPreviewShow = Ce qui est envoyé
ReportPreviewHide = Masquer l’aperçu
ReportSend = Envoyer
ReportClose = Fermer
ReportSending = Envoi…
ReportPreparing = Préparation des pièces jointes…
ReportSent = Merci. Le rapport { $id } a été reçu.
ReportsUnavailable = Ce gateway n’accepte pas les rapports pour le moment.
ReportSignInAgain = Votre session est terminée. Reconnectez-vous puis envoyez le rapport.
ReportTooLarge = Le rapport est trop volumineux. Retirez l’image de la fenêtre ou le journal et réessayez.
ReportTooMany = Trop de rapports en peu de temps. Patientez avant de réessayer.
ReportUnreachable = Le gateway est inaccessible. Votre rapport est toujours ici.
ReportNotPassedOn = Le gateway n’a pas pu transmettre le rapport. Votre rapport est toujours ici ; réessayez plus tard.
ReportFailed = Le rapport n’a pas pu être envoyé. Réessayez plus tard.
ReportNeedsSession = Connectez-vous à un gateway pour envoyer un rapport. Ce client ne connaît aucune autre adresse.
ReportGoesDirect = Vous n’êtes pas connecté : ce rapport sera envoyé directement à Baylee à { $url }, sans compte.
ReportsDirectUnavailable = Les rapports provenant directement d’un client ne sont pas acceptés à cette adresse pour le moment. Connectez-vous à un gateway pour l’envoyer.
ReportDirectUnreachable = L’adresse de rapport est inaccessible. Votre rapport est toujours ici.
ReportRecordBox = Joindre l’enregistrement complet de cette partie
ReportRecordHint = Chaque action de la partie hébergée par cet appareil, depuis le mélange ({ $kilobytes } Ko). Il montre les cartes de toutes les places, y compris les mains cachées, bibliothèques et cartes face cachée. Il ne nomme personne. La question vous sera reposée pour chaque rapport.
ReportRecordNever = Ne jamais proposer de joindre l’enregistrement d’une partie
ReportConfirmTitle = Envoyer ce rapport ?
ReportConfirmTo = À : { $url }
ReportConfirmText =
    Votre texte ({ $count } { $count ->
        [one] caractère
       *[other] caractères
    }) et la version de cette compilation
ReportConfirmPart = et : { $label }
ReportConfirmRecord = et l’enregistrement complet de la partie hébergée par cet appareil ({ $kilobytes } Ko) : les cartes de toutes les places, y compris celles cachées
ReportConfirmDevice = et un identifiant aléatoire créé par cet appareil pour les rapports, permettant de relier les rapports d’un même appareil ; jamais votre nom, compte ou adresse
ReportConfirmSend = Envoyer maintenant
ReportConfirmBack = Retour
ReportRecordLeftOut = L’enregistrement de la partie était trop volumineux et n’a pas été joint.
ReportLeaked = Non envoyé : le rapport contient votre { $secret }. Retirez-le et réessayez.
ReportTrimmed = Pour respecter la limite de taille, l’image de la fenêtre ou les anciennes lignes du journal ont été omises.
ReportAttachments = Pièces jointes
ReportAttachmentsCount = { $count } sur { $total }
ReportSmallLine = { $count } / { $max } caractères · # une carte · @ un joueur
ReportNowhere = Aucune destination disponible
ReportWhatIsSent = Ce qui est envoyé
ReportRefHand = Main
ReportRefBattlefield = Champ de bataille
ReportRefStack = Pile
ReportRefGraveyard = Cimetière
ReportRefExile = Exil
ReportRefCommand = Commandement
ReportRefShown = Révélé
ReportRefLibraryTop = Dessus de la bibliothèque
ReportRefLogged = Vu dans cette partie
ReportRefYours = à vous
ReportConfirmCardRefs =
    { $count ->
        [one] { $count } référence de carte
       *[other] { $count } références de carte
    }
ReportConfirmPlayerNames =
    { $count ->
        [one] { $count } nom de joueur
       *[other] { $count } noms de joueurs
    }
ReportGoesGateway = Envoyé à { $gateway } avec votre session
ReportAccountBug = Baylee associe ce signalement de bug à votre compte. À partir du 1er janvier 2027 à 00 h 00 (heure de Berlin), chaque nouveau signalement compte une seule fois.
ReportAiAsk = Vérifier avec l’IA
ReportAiConsent = Sur demande, Central envoie la description et un extrait du journal à { $provider }. Évite les données personnelles. L’avis est joint sauf retrait.
ReportAiDraftConsent = Central envoie seulement ta description à { $provider }. Évite les données personnelles. L’avis est joint sauf retrait.
ReportAiPending = Analyse en cours… Envoi possible sans résultat.
ReportAiFailed = IA indisponible. Envoi toujours possible.
ReportAiWarning = Règle peut-être mal comprise · Avis IA non vérifié joint. Envoi toujours possible.
ReportAiAttached = Avis IA joint · Non vérifié
ReportAiRemove = Retirer l’avis
ReportOpen = Signaler un problème
ReportTopic = Catégorie
ReportDescription = Description
ReportReview = Vérifier
ReportRetry = Réessayer
ReportDelivered = Rapport envoyé
ReportCopyId = Copier l’ID du rapport
ReportCopyFailed = Impossible de copier dans le presse-papiers.
ReportDeliveryFailed = Rapport non envoyé
ReportSavedDraft = Votre brouillon est conservé pendant cette session.
