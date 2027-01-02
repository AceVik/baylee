DeckAppearance = Apparence du deck
DeckAppearanceOffline = Connectez-vous à Central pour choisir des protège-cartes et un tapis.
DeckAppearancePrivate = Enregistrez un deck dans votre bibliothèque Central pour choisir son apparence.
DeckAppearanceSleeve = Protège-cartes
DeckAppearanceMat = Tapis de jeu
DeckAppearanceDefault = Modèle standard
DeckAppearanceNoItems = Vous n’avez pas encore obtenu de modèle pour cet emplacement.
DeckAppearanceApply = Appliquer à ce deck
DeckAppearanceSaved = Enregistré pour ce deck
DeckAppearanceCurrent = Équipé sur ce deck
DeckAppearanceUnavailable = Le modèle sélectionné est indisponible.
DeckAppearanceRetry = Réessayer
DeckAppearanceChanged = La sélection a changé sur un autre appareil. Rechargez le deck pour continuer.
DeckAppearanceFailed = Central n’a pas pu charger ou enregistrer cette sélection.
DeckAppearancePrevious = Page précédente
DeckAppearanceNext = Page suivante
DeckAppearanceNoDecks = Votre bibliothèque privée de decks est vide.
DeckAppearanceChooseDeck = Choisissez un deck
SpiresCircles = Entourez deux couleurs pour cet exemplaire
SpiresNeedsCircles = Cryptic Spires nécessite deux couleurs entourées. Choisissez-les dans le sélecteur d’édition.
SpiresOutsideIdentity = Les couleurs entourées de Cryptic Spires dépassent l’identité couleur du commander.
DeckStatistics = Statistiques
DeckMigrateOpen = Importer les decks enregistrés
DeckMigrateDevice = Depuis cet appareil
DeckMigrateGateway = Depuis le gateway sélectionné
DeckMigrateHelp = Copié vers Central. Les originaux restent disponibles.
DeckMigrateProgress = Vérifiés : { $scanned } · Importés : { $imported }
DeckMigrateFailed = Importation en pause. Vérifiez la source et la connexion, puis réessayez. Les decks enregistrés restent dans votre collection.
DeckMigrateDone = Importation terminée
DeckHistory = Historique
DeckSaved = deck enregistré
DeckDeleted = deck supprimé
DeckIsSaved = Enregistré
PrintingAt = { $position } sur { $total }
DeckNameLabel = NOM DU DECK
DeckMakeup =
    { $lands } { $lands ->
        [one] terrain
       *[other] terrains
    } · { $creatures } { $creatures ->
        [one] créature
       *[other] créatures
    } · { $spells } { $spells ->
        [one] autre sort
       *[other] autres sorts
    }
DeckEmptyHint = vide – sélectionnez une carte à gauche pour l’ajouter
DeckNeedsName = Le deck a besoin d’un nom.
DeckNameTooLong = Ce nom est trop long (64 caractères maximum).
DeckIsEmpty = Le deck est vide.
DeckTooSmall =
    { $count ->
        [one] { $count } carte – un deck construit en demande au moins { $min }.
       *[other] { $count } cartes – un deck construit en demande au moins { $min }.
    }
SideboardTooBig = Un sideboard contient généralement au maximum { $count } cartes.
DecksSortSaved = dernier enregistrement
DecksSortName = nom
DecksSortFormat = format
DecksSortColours = couleurs
DeckMeta = { $count } · SB { $sideboard }
DecksNextGame = prochaine partie
DecksUnplayable =
    { $count ->
        [one] { $count } carte pas encore jouable
       *[other] { $count } cartes pas encore jouables
    }
DecksBlockedOne = { $card } bloquée ici
DecksBlockedMany = { $count } cartes bloquées ici
BuildBlocked = bloquée ici
DecksSearchHint = Chercher des decks…
DecksSortBy = Tri : { $order }
DecksNoMatch = Aucun deck ne correspond à « { $query } »
DecksDuplicate = Dupliquer
DecksHistory = Historique…
DecksFavourite = Favori
DecksUnfavourite = Retirer des favoris
DecksEmptyTitle = Votre collection est vide – partez d’un deck de la maison, construisez-en un ou importez une liste.
DecksNewTileHint = ou importez une liste – Ctrl/Cmd+V ou déposez un fichier
DecksNewTileTouch = ou importez une liste ›
BuildUntitled = Nouveau deck
BuildSave = Enregistrer
BuildNothingToSave = Rien à enregistrer
BuildUnsavedOne = Non enregistré · 1 modification
BuildUnsavedMany = Non enregistré · { $count } modifications
BuildSaving = Enregistrement…
BuildSavedNow = Enregistré · à l’instant
BuildSavedAgo = Enregistré · il y a { $count } min
BuildSaved = Enregistré
BuildNotSaved = Pas encore enregistré
BuildSaveFailed = Échec de l’enregistrement
BuildRename = Renommer
BuildEmptyDeck = Vider le deck…
BuildSettings = Paramètres du constructeur
BuildDiscardQuestion = Abandonner les modifications ?
BuildDiscardBody = Ce deck contient des modifications non enregistrées. Un brouillon reste sur cet appareil jusqu’à son enregistrement ou son abandon.
BuildKeepEditing = Continuer à modifier
BuildDiscard = Abandonner
BuildDraftRestored = Votre brouillon non enregistré a été restauré
BuildSyntax = syntaxe
BuildSyntaxTitle = Ce que comprend la recherche
BuildSyntaxType = la ligne de type contient
BuildSyntaxText = le texte de règles contient
BuildSyntaxColour = au moins ces couleurs
BuildSyntaxIdentity = identité couleur comprise dans
BuildSyntaxMana = valeur de mana
BuildSyntaxPower = force (aussi tou, loy)
BuildSyntaxCost = le coût de mana contient ces symboles
BuildSyntaxCommander = peut diriger un deck
BuildSyntaxPartial = joue avec une limite connue
BuildSyntaxNot = non
BuildSyntaxExact = exactement ce nom
BuildSyntaxOr = l’un ou l’autre
BuildSyntaxRarity = rareté d’une édition
BuildSyntaxSet = imprimée dans cette édition
BuildSyntaxFormat = peut être jouée dans ce format
BuildSyntaxBanned = interdite dans ce format (aussi restricted:)
BuildFilters = Filtres
