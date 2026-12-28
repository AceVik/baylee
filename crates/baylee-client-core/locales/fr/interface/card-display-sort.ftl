CardFillRoundLarge = grandes images, tour { $round } sur { $rounds }
CardFillMissing =
    { $count ->
        [one] une image absente du serveur
       *[other] { $count } images absentes du serveur
    }
CardFillDownloaded = { $size } téléchargés
CardFillHours = { $hours } h { $minutes } min
CardFillMinutes = { $minutes } min
CardFillSeconds = { $seconds } s
CardFillElapsed = { $time } écoulé
CardFillLeft = environ { $time } restantes
CardFillCache = Cache : { $used } sur { $budget }
CardFillIndicator = Images des cartes : { $status } · { $detail }
CheckFormat = Format
CheckNoFormat = Aucun format
CheckList = Liste d’interdictions
CheckNoList = Celle du format
CheckFree = Aucun format choisi : rien n’est vérifié.
CheckLegal = Autorisé en { $name }
CheckIllegal =
    { $count ->
        [one] Non autorisé en { $name } : un problème
       *[other] Non autorisé en { $name } : { $count } problèmes
    }
CheckUnknown = Impossible de déterminer si ce deck est autorisé en { $name }
CheckCountAtLeast =
    { $have } { $have ->
        [one] carte
       *[other] cartes
    }, au moins { $need }
CheckCountExactly =
    { $have } sur { $need } { $need ->
        [one] carte
       *[other] cartes
    }
CheckCount =
    { $have } { $have ->
        [one] carte
       *[other] cartes
    }
CheckWaitsForPool = La vérification attend le pool de cartes.
CheckNoStatuses = Les interdictions, restrictions et cartes du format n’ont pas pu être vérifiées : cela nécessite le catalogue de cartes du gateway.
CheckGatewayNoTable = Les interdictions, restrictions et cartes du format n’ont pas pu être vérifiées : ce gateway n’a pas encore de catalogue de cartes. C’est à son opérateur de le remplir. Tu peux quand même jouer en classé : le gateway de la partie vérifie le deck.
CheckNoShape = La taille du deck, les exemplaires et les commandants de ce format ne sont pas vérifiés ici.
CheckCardsUnknown =
    { $count ->
        [one] Une carte n’a pas pu être vérifiée : le catalogue ne dit rien à son sujet dans ce format.
       *[other] { $count } cartes n’ont pas pu être vérifiées : le catalogue ne dit rien à leur sujet dans ce format.
    }
CheckUnscripted =
    { $count ->
        [one] Une carte n’a pas de script : elle est autorisée mais ne fait rien en partie.
       *[other] { $count } cartes n’ont pas de script : elles sont autorisées mais ne font rien en partie.
    }
ProblemUnknownCard = { $card } est inconnue de cette version.
ProblemTooFew = { $have } cartes dans le deck ; il en faut au moins { $need }.
ProblemWrongSize = { $have } cartes dans le deck ; il en faut exactement { $need }.
ProblemTooManyCopies = { $card } : { $have } exemplaires, { $limit } autorisés au maximum.
ProblemSideboardTooBig = { $have } cartes dans le sideboard ; { $limit } autorisées au maximum.
ProblemNoSideboard = { $have } cartes dans le sideboard ; ce format n’en prévoit pas.
ProblemNoLeader = Le deck n’a pas de commander.
ProblemLeaders = { $have } commanders ; un deck en a un seul, ou deux pouvant le diriger ensemble.
ProblemNotALeader = { $card } ne peut pas être un commander.
ProblemCannotLeadTogether = { $card } et { $other } ne peuvent pas diriger un même deck.
ProblemOutsideIdentity = { $card } est hors de l’identité couleur du commander.
ProblemLeadersNotTaken = Ce format n’a pas de commander.
ProblemBanned = { $card } est interdite en { $format }.
ProblemRestricted = { $card } est restreinte en { $format } : un exemplaire, pas { $have }.
ProblemNotLegal = { $card } n’est pas autorisée en { $format }.
ProblemListBanned = { $card } est interdite par { $list }.
ProblemListRestricted = { $card } est restreinte par { $list } : un exemplaire, pas { $have }.
ProblemListBannedAsCommander = { $card } ne peut pas diriger un deck selon { $list }.
BadgeBanned = Interdite
BadgeRestricted = Restreinte
BadgeNotLegal = Non autorisée
BadgeTooMany = Trop d’exemplaires
BadgeOffColour = Hors couleur
BadgeNoLeader = Ne peut pas diriger
CheckOpen = Format et liste
CheckTitle = Règles appliquées à ce deck
CheckMore =
    { $count ->
        [one] et une autre
       *[other] et { $count } autres
    }
RefusedNote = La liste { $list } a refusé ce deck.
RefusedTitle = Ce deck ne respecte pas { $list }
ListNone = Aucune
ListNew = Nouvelle liste
ListCopy = Copier
ListEdit = Modifier
ListRead = Lire
ListDelete = Supprimer la liste
ListSave = Enregistrer la liste
ListNameLabel = Nom
ListSearchLabel = Trouver une carte
ListOfficial = Officielle
ListEmpty = Aucune carte sur cette liste.
ListStatusBanned = Interdite
ListStatusRestricted = Restreinte : un exemplaire
ListStatusBannedAsCommander = Interdite comme commander
ListTitle = Liste d’interdictions
ListTitleOfficial = Liste officielle
ListCopyName = Copie de { $name }
ListNewName = Ma liste
ListNeedsGateway = Les listes d’interdictions résident sur un gateway ; connectez-vous à l’un d’eux.
FilterKeyList = Sur la liste d’interdictions
FilterNoLists = Les listes d’interdictions viennent du gateway et aucune n’est disponible. La liste reste vide tant qu’une telle condition est active.
GatewayConnecting = Connexion au gateway…
GatewaySearchPlaceholder = Chercher des gateways par nom, adresse ou version…
GatewayGroupCompatible = En ligne · Compatible
GatewayGroupIncompatible = En ligne · Version incompatible
GatewayGroupOffline = Hors ligne
GatewayFilterAll = Tous
GatewayFilterCompatible = Compatibles
GatewayFilterIncompatible = Incompatibles
GatewayFilterOffline = Hors ligne
GatewaySortLastUsed = Trier : Dernière utilisation
GatewaySortName = Trier : Nom
GatewaySortAddress = Trier : Adresse
GatewaySortVersion = Trier : Version
GatewayRefresh = Actualiser les gateways
GatewayOfficialBadge = Officiel
GatewayLastUsedBadge = Dernière utilisation
GatewayCompatibleShort = Compatible
GatewayIncompatibleShort = Incompatible
GatewayEmptyGroup = Aucun gateway dans ce groupe.
GatewayNoMatches = Aucun gateway ne correspond à votre recherche ou filtre.
GatewayClearSearch = Afficher tous les gateways
SortDirAscHint = Ordre : croissant (Asc)
SortDirDescHint = Ordre : décroissant (Desc)
SortDirUnsetHint = Ordre : par défaut (Unset)
