RunicRewardDrain = Chaque adversaire perd { $count } points de vie
RunicRewardScry = Regard { $count }
RunicRewardPlant =
    { $count ->
        [one] Créez { $count } jeton de créature 1/1 verte Plante
       *[other] Créez { $count } jetons de créature 1/1 verte Plante
    }
RunicRewardDraw = Piochez une carte
RunicRewardSoldier =
    { $count ->
        [one] Créez { $count } jeton de créature 1/1 blanche Soldat
       *[other] Créez { $count } jetons de créature 1/1 blanche Soldat
    }
RunicRewardMana = Ajoutez un mana de la couleur de votre choix
RunicRewardGuard = Les créatures que vous contrôlez gagnent +0/+{ $count } jusqu’à la fin du tour
RunicRewardPower = Les créatures que vous contrôlez gagnent +{ $count }/+0 jusqu’à la fin du tour
RunicRewardLoot = Piochez une carte, puis défaussez-vous d’une carte
RunicAttackDrain = À chaque fois qu’au moins une créature que vous contrôlez attaque, chaque adversaire perd 1 point de vie.
RunicDiscardLife = À chaque fois que vous vous défaussez d’une carte, vous gagnez 1 point de vie.
FilterChipHideInDeck = hors du deck
FilterChipHideInSide = hors du sideboard
FilterResetAll = Réinitialiser les filtres
FilterSectionSort = Trier
FilterSectionQuery = Recherche avancée
PlatePlayerRank = Joueur
PlateDeckRank = Deck
PlateTopAward = Meilleur badge
PlateEstimated = Deck (estimation)
PrivateDeckChanged = Ce deck a changé sur un autre appareil. Chargez sa version actuelle avant d’enregistrer.
PrivateDraftRecoveredCopy = Ce deck a changé sur un autre appareil. Vos modifications non enregistrées ont été ouvertes comme copie distincte.
AiKindHouse = IA de la maison
AiKindModel = modèle de langage
AiKindNet = Baylee AI
AiKindOther = IA
AiBadgeSpoken = Joueur IA : { $label } ({ $kind })
# An AI account's name in a sentence.
# Arguments: name
AiNamed = { $name } (IA)
AiPlaysFair = Il joue selon sa propre vue, comme vous.
AiModelProvider = Son fournisseur reçoit les coups des parties auxquelles il joue.
AssistName = Assistant
AssistSearchHint = Décrivez ce que vous cherchez…
AssistTableHint = Décrivez votre table…
AssistRefines = Affine votre filtre actuel.
AssistTierLow = Rapide
AssistTierMedium = Équilibré
AssistTierHigh = Approfondi
AssistVia = via { $provider } · { $left } sur { $daily } aujourd’hui
AssistPrivacy = Votre texte est envoyé à { $provider }, un fournisseur externe, pour traitement.
AssistCreateFilter = Créer un filtre
AssistFillTable = Remplir la table
AssistCancel = Annuler
AssistProgress = { $secs } s sur { $limit } s maximum
AssistCount = { $count } / { $limit }
AssistFilterSet = Filtre défini.
AssistTableFilled = Table remplie. Vérifiez les champs signalés.
AssistUndo = Annuler
AssistMarked = Défini par l’assistant
AssistTimeout = Cela a pris trop de temps. Essayez moins de mots ou « Rapide ».
AssistUnreadable = La réponse n’était pas utilisable. Essayez d’autres mots.
AssistUnavailable = L’assistant est indisponible pour le moment.
AssistNeedsCentral = L’assistant nécessite un compte Baylee Central. Connectez-vous pour l’utiliser.
AssistNotOffered = Baylee Central ne propose pas l’assistant pour le moment.
AssistRunning = Une demande est encore en cours. Un instant.
AssistExhausted = Limite du jour atteinte. Vous pourrez réessayer demain.
AssistBusy = Occupé pour le moment. Réessayez dans un instant.
AssistFailed = Cela n’a pas fonctionné. Réessayez.
AssistDeckOffer = Demandez à l’IA d’identifier les cartes et leurs éditions. Vérifiez la liste avant de l’utiliser.
AssistReadDeck = Lire avec l’assistant
AssistDeckTooLong = L’assistant lit au maximum 60 000 caractères. Collez moins de texte.
AssistDeckRead = Lu par l’assistant. Lignes : { $count } · Cartes : { $copies }. Il peut se tromper : vérifiez la liste avant de l’utiliser.
AssistDeckTook = Importé avec l’assistant. Lignes : { $count } · Cartes : { $copies }
AssistNoDeck = L’assistant n’a trouvé aucune liste de deck dans ce texte.
