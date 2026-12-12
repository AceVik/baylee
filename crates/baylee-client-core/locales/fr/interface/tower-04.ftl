EchoesCradleTier = Vous pouvez payer { $mana } manas de n’importe quel type pour créer une Plante 1/1 verte.
EchoesCradleTwoTier = Vous pouvez payer { $mana } manas de n’importe quel type pour créer deux Plantes 1/1 vertes.
EchoesBannerTier = Les jetons de créature que vous contrôlez gagnent +{ $power }/+{ $toughness }.
EchoesBannerTrample = Ils ont aussi le piétinement.
EchoesHarvestEvent = Chaque jeton de créature que vous contrôlez qui meurt stocke une charge ici. Les autres morts et l’exil ne comptent pas.
EchoesRootsEvent = Chaque jeton de créature arrivant sous votre contrôle stocke une charge ici. Les créatures non-jeton ne comptent pas.
EchoesStoredManaTier =
    { $count ->
        [one] Engagez et dépensez une charge : ajoutez { $mana } manas { $color }.
       *[other] Engagez et dépensez { $count } charges : ajoutez { $mana } manas { $color }.
    }
EchoesStoredManaFreeTier =
    { $count ->
        [one] Dépensez une charge : ajoutez { $mana } manas { $color }. Sans engager.
       *[other] Dépensez { $count } charges : ajoutez { $mana } manas { $color }. Sans engager.
    }
EchoesColorlessMana = incolores
EchoesGreenMana = verts
EchoesSatchel = Sacoche d’érudit
EchoesCompass = Boussole du voyageur
EchoesGrove = Bosquet vivant
EchoesHealing = Potion de soin
EchoesMana = Potion de mana
EchoesMythic = Potion mythique
EchoesUnknownCard = Carte indisponible dans ce client
EchoesCardEffect = Ajoute un exemplaire à votre collection. Modifiez votre deck pour l’y inclure.
EchoesHealingEffect = Une utilisation : gagnez 5 points de vie par une capacité activée.
EchoesManaEffect = Une utilisation : ajoutez un mana de la couleur de votre choix par une capacité de mana.
EchoesMythicEffect = Matériau de fabrication : combinez-le avec une relique rare pour créer sa forme rare mythique. Inutilisable à la table.
EchoesLifeEffect = +{ $life } points de vie de départ tant qu’il est équipé.
EchoesCardsEffect = +{ $cards } cartes de départ · +{ $maximum } à la taille maximale de main tant qu’il est équipé.
EchoesMulliganEffect = +{ $number } mulligans gratuits tant qu’il est équipé.
EchoesGroveEffect =
    { $count ->
        [one] Commencez avec un artefact amovible qui crée une Plante 1/1 verte au début de chacun de vos entretiens.
       *[other] Commencez avec un artefact amovible qui crée { $count } Plantes 1/1 vertes au début de chacun de vos entretiens.
    }
EchoesDeckCount = Votre deck · { $number } / 40–60 cartes
EchoesDeckRules = Les terrains de base sont gratuits. Utilisez vos cartes possédées, jusqu’à quatre exemplaires chacune. Les modifications du brouillon restent locales jusqu’à l’enregistrement.
EchoesSaveDeck = Enregistrer le deck
EchoesResetDeck = Abandonner les modifications
EchoesAdd = Ajouter
EchoesRemove = Retirer
EchoesConfirmBuy = Acheter { $goods } pour { $price } pièces d’or ? Destination : { $destination }. L’offre n’est consommée qu’après confirmation de l’achat par le serveur.
EchoesConfirmSell = Vendre { $goods } pour { $price } pièces d’or ? Cet exemplaire possédé sera consommé.
EchoesConfirmMove = Déplacer { $goods } vers { $destination } ? L’occupant prend l’emplacement précédent.
EchoesConfirmFuse = Consommer ces ingrédients : { $ingredients }. La relique renforcée va vers { $destination }. Les ingrédients consommés ne peuvent pas être récupérés.
EchoesConfirmDeck = Enregistrer ce deck de { $number } cartes pour votre prochain duel ?
EchoesConfirmPin = { $action } : { $goods } ?
EchoesFreezeConfirm = Figer l’étal ? Les objets invendus restent pour votre prochaine visite. Les emplacements vides sont remplis.
EchoesThawConfirm = Libérer l’étal ? Tous les objets seront renouvelés à votre prochaine actualisation ou visite.
EchoesRewardReady = Choisissez votre butin
EchoesConfirmReward = Prendre ces { $count } cartes ? Les cartes déjà possédées donnent l’or indiqué à la place.
EchoesRewardCount = { $selected } sur { $required } sélectionnées
EchoesRewardLead = Une partie de la composition de votre adversaire, gagnée au combat. Choisissez des cartes pour cette expédition ; ajoutez-les à votre deck dans la boutique. Les cartes déjà dans votre collection donnent l’or indiqué à la place.
EchoesRewardDuplicate = Déjà possédée · +{ $gold } or
EchoesRewardInspect = Lire la carte
EchoesRewardSelected = Sélectionnée
EchoesRewardSelect = Choisir
EchoesRewardEmpty = Cet adversaire n’avait aucune carte non-base éligible. Vous recevez quand même l’or du duel.
EchoesRewardClaim = Récupérer le butin et continuer
EchoesFreezeShelf = Figer l’étal
EchoesShelfFrozen = Étal figé
EchoesConfirmRefresh = Dépenser { $price } pièces d’or pour remplacer toutes les offres non épinglées ? Vos épingles restent en place.
EchoesConfirmMythic = Remplacer l’offre utilitaire { $number } par une potion mythique à 24 pièces d’or ? Toute épingle sur cette offre sera retirée. Ceci n’achète pas la potion.
EchoesSellCardBtn = Vendre +{ $gold } or
EchoesSellCardTip = Vendre une carte inutilisée pour { $gold } pièces d’or
EchoesSellSaveFirstTip = Enregistrez d’abord les changements du deck pour vendre les cartes retirées
EchoesCardSold = { $card } vendue pour +{ $gold } or
EchoesRunSortNewestTip = Trier par date décroissante
EchoesRunSortNameTip = Trier par nom (A–Z)
EchoesRunSortValueTip = Trier par valeur en or
EchoesRunSortFamilyTip = Trier par famille d’objet
EchoesRunSortRarityTip = Trier par rareté
EchoesRunGroupsTip = Grouper les objets
EchoesFreezeShelfTip = Figer l’étal – conserver les invendus pour la prochaine visite
EchoesThawShelfTip = Étal figé – cliquez pour le libérer
EchoesDeckButtonTip = Modifier le deck ({ $count } cartes)
EchoesRetireTip = Abandonner cette expédition
EchoesNotEnoughGold = Pas assez d’or
EchoesSpareCardsToggle = Cartes en trop ({ $count })
EchoesSpareCardsTitle = Vendre les cartes en trop
EchoesSpareCardsLead = Les cartes non-base possédées hors de votre deck actif et de votre sideboard peuvent être vendues contre de l’or.
EchoesSpareCardsNoneTip = Aucune carte non-base inutilisée hors de votre deck
EchoesConfirmSellCard = Vendre { $card } pour { $price } pièces d’or ? Un exemplaire inutilisé est retiré de votre collection d’expédition.
EchoesRewardClaimProgress = Récupérer le butin ({ $selected } / { $required })
EchoesRewardNeedMore =
    { $count ->
        [one] Choisissez encore 1 carte pour continuer
       *[other] Choisissez encore { $count } cartes pour continuer
    }
EchoesRewardMaxSelected = Sélection complète – cliquez d’abord sur une carte sélectionnée pour la désélectionner
EchoesRewardEarnedGold = +{ $gold } or
EchoesRewardGoldBreakdownTip = Afficher le détail de l’or
EchoesRewardSourceDuel = Fin du duel
EchoesRewardSourceRelics = Reliques équipées
EchoesRewardSourceDuplicates = Conversion des doublons (à la récupération)
EchoesRewardDuplicateShort = Possédée · +{ $gold } or
EchoesRewardViewDeck = Voir le deck ({ $count })
EchoesRewardCurveLabel = Courbe de mana
AdventCalendar = Taverne d’hiver · Calendrier de l’Avent
AdventTavern = Taverne d’hiver
AdventName = Calendrier de l’Avent
AdventGallery = Ma collection
AdventDoors = Calendrier
AdventUnavailable = Central n’a pas pu terminer la demande.
AdventRetry = Réessayer
AdventLoading = Chargement depuis Central…
AdventImageLoading = Chargement de vos illustrations privées…
AdventImageFailed = L’illustration n’a pas pu être chargée.
AdventApplyDeck = Appliquer à un deck
AdventEmpty = Les récompenses de l’Avent que vous obtenez apparaîtront ici.
AdventDoor = Porte { $door }
AdventLocked = Pas encore ouverte
AdventAvailable = Puzzle disponible
AdventSolved = Résolu
