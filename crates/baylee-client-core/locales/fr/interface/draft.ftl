DraftTitle = Booster Draft
DraftSets = Extensions complètes
DraftBaylee = Boosters Baylee
DraftCube = Cube
DraftOpen = Tables ouvertes
DraftAllSets = Toutes les extensions
DraftComplete = Complète
DraftMissing =
    { $count ->
        [one] { $count } manquante
       *[other] { $count } manquantes
    }
DraftPackPlay = booster de jeu
DraftPackDraft = booster de draft
DraftPackOther = booster
DraftPackBaylee = booster Baylee
DraftCards =
    { $count ->
        [one] { $count } carte
       *[other] { $count } cartes
    }
DraftPacksEach =
    { $count ->
        [one] Chacun ouvre { $count } booster
       *[other] Chacun ouvre { $count } boosters
    }
DraftPacksOf = { $packs } boosters de { $count } cartes
DraftHolds = { $size } cartes : { $parts }.
DraftSlotCommon =
    { $count ->
        [one] { $range } commune
       *[other] { $range } communes
    }
DraftSlotUncommon =
    { $count ->
        [one] { $range } peu commune
       *[other] { $range } peu communes
    }
DraftSlotRare =
    { $count ->
        [one] { $range } rare
       *[other] { $range } rares
    }
DraftSlotRareOrMythic =
    { $count ->
        [one] { $range } rare ou mythique
       *[other] { $range } rares ou mythiques
    }
DraftSlotAny = { $range } de n’importe quelle rareté
DraftSlotSpecial = { $range } à part
DraftSlotLand =
    { $count ->
        [one] { $range } terrain
       *[other] { $range } terrains
    }
DraftSlotOther = { $range } de plus
DraftReplaced = Injouable telle qu’imprimée, une autre carte la remplace : { $names }
DraftNotBuilt = { $missing } cartes sur { $all } ne sont pas encore prêtes et n’apparaissent jamais.
DraftSearch = Chercher extension ou code
DraftYear = Année : { $year }
DraftYearAll = toutes
DraftDecade = années { $year }
DraftNoMatch = Aucune extension ne correspond à « { $query } ».
DraftClearSearch = Effacer la recherche
DraftNoneComplete = Aucune extension complète dans cette version.
DraftSetsFailed = Impossible de charger les extensions.
DraftNoPod = Aucune table ouverte. Créez-en une.
# The gateway is older than the draft.
DraftNone = Ce serveur ne propose pas encore de drafts.
DraftChooseSet = Choisissez une extension.
DraftCubeHelp = Collez une liste ou choisissez un de vos decks.
DraftCubeCount = { $cards } cartes · il en faut { $need }
DraftCubeSmall =
    { $count ->
        [one] Il manque { $count } carte
       *[other] Il manque { $count } cartes
    }
DraftCreate = Créer la table
DraftJoin = Rejoindre
DraftSeats = Places
DraftRefresh = Actualiser
DraftBack = Retour
DraftError = Draft indisponible
DraftConfirm = Confirmer
DraftStart = Lancer le draft
DraftWaiting = En attente du lancement par l’hôte.
DraftHost = hôte
DraftChairOpen = libre
DraftHouseFills = La maison occupe les places libres.
DraftPodClosed = La table a été fermée.
# After eight wrong passwords. Said under the password box of a locked pod.
DraftAskInvite = Trop de mots de passe incorrects. Attendez cinq minutes ou demandez une invitation : elle ouvre la table aussitôt.
# A draft that had begun and is no longer there.
DraftGone = Ce draft n’existe plus. Le serveur a redémarré ou le temps est écoulé.
DraftLeavePod = Quitter cette table ?
DraftLeaveAsk = Quitter le draft ? La maison termine vos choix et vous perdez vos matchs par forfait.
DraftLeaveDone = Le draft est terminé. Une fois parti, vous ne pourrez plus ouvrir ses résultats ni ce deck.
DraftStay = Rester
DraftLeave = Quitter
DraftPackOf = Booster { $pack } sur { $packs }
DraftPickOf = Choix { $pick } sur { $picks }
DraftPackShort = B{ $pack } · { $pick }/{ $picks }
DraftPassLeft = passe à gauche à { $name }
DraftPassRight = passe à droite à { $name }
DraftChoose = Choisissez une carte
DraftPickCard = Prendre { $name }
DraftPick = Prendre
DraftSending = Envoi…
DraftPickedForYou = Choisie pour vous : { $name }
DraftNextPack = En attente du prochain booster
DraftStillPicking =
    { $count ->
        [one] { $count } choisit encore
       *[other] { $count } choisissent encore
    }
DraftLastPick = Dernier choix
DraftPool = Vos choix
DraftMoved = Ce booster était déjà passé. Choisissez à nouveau.
DraftCreatures =
    { $count ->
        [one] { $count } créature
       *[other] { $count } créatures
    }
DraftOthers =
    { $count ->
        [one] { $count } autre
       *[other] { $count } autres
    }
DraftLands =
    { $count ->
        [one] { $count } terrain
       *[other] { $count } terrains
    }
DraftPoolEmpty = Vos choix apparaissent ici.
DraftByColour = Couleur
DraftByCurve = Courbe
DraftByOrder = Ordre
DraftColourless = Incolore
DraftManaValue = Valeur de mana { $value }
DraftSideboard = Réserve · { $count }
DraftBuildTitle = Construisez votre deck
DraftAuto = Proposer
DraftSuggestLands = Proposer les terrains
DraftReady = Prêt
DraftDeckCount = { $spells } + { $lands } terrains = { $total } / { $least }
DraftAddMore =
    { $count ->
        [one] Encore { $count } carte
       *[other] Encore { $count } cartes
    }
DraftReadyAsk = Enregistrer ce deck ? Il ne pourra plus être modifié.
DraftKeepBuilding = Continuer
DraftAutoAsk = Remplacer votre deck par celui proposé ?
DraftReplace = Remplacer
DraftLocked =
    { $count ->
        [one] Deck enregistré. En attente de { $count } joueur.
       *[other] Deck enregistré. En attente de { $count } joueurs.
    }
DraftNotHandedIn = Votre deck n’a pas été remis : { $reason }
DraftTimeRanOut = Temps écoulé : le deck proposé a été enregistré.
DraftRoundOf = Ronde { $round } sur { $rounds }
DraftYourMatch = Votre match : { $name }
DraftPlay = Jouer
DraftMatchRunning = Votre match est en cours
DraftRejoin = Retourner à la partie
DraftWaitMatches = En attente des autres matchs ({ $count } en cours)
DraftDone = Draft terminé
DraftSaveDeck = Enregistrer dans mes decks
DraftRank = Rang
DraftPlayer = Joueur
DraftRecord = Bilan
DraftRoundShort = R{ $round }
DraftWon = V { $name }
DraftLost = D { $name }
# Lost because nobody was at the match for ten minutes.
# Arguments: name
DraftLostAway = D { $name } (absent)
DraftDrawn = N { $name }
DraftLegend = V gagné · D perdu · N nul · – non joué
DraftPlaying = joue contre { $name }
DraftVersus = contre { $name }
DraftLineLost = Connexion perdue. Nouvel essai…
DraftHousePicks = Quand le temps est écoulé, la maison choisit pour vous.
DraftNoConnection = Pas de connexion
DraftNowPick = Votre draft est en cours · Booster { $pack }, choix { $pick }
DraftNowBuild = Votre draft est en cours · Construisez votre deck
DraftNowRound = Votre draft est en cours · Ronde { $round }
DraftNowPod = Votre table de draft attend le départ
DraftAway = En votre absence, la maison a choisi : { $names }
DraftNewer = Ce draft demande une version plus récente de Baylee.
