GuardAnswerFirst = Répondez d’abord à la question : elle vous attend.
GuardPutAside = La question est mise de côté. Rouvrez-la pour répondre.
GuardNotOffered = Le jeu ne propose pas cela pour le moment.
GuardBack = Retour au choix
GuardBy = par { $card }
GuardAsideTip = Mettre de côté pour regarder la table. Votre choix est gardé.
GuardNoneSure = Vraiment aucune ?
BrowseKnown = Connues
BrowseGrow = Agrandir
BrowseShrink = Taille précédente
BrowseTakenNone = Rien de choisi
BrowsePutBack = Remettre
BrowseTakeAll = Prendre les { $count }
BrowseStillMissing = Encore { $count }
BrowsePeek = À regarder seulement

BrowseOffered = Choix possibles

BrowseOthers = Choix impossibles

BrowseNothingHere = Il n’y a rien à choisir ici.

ArrangeTop = Dessus

ArrangeBottom = Dessous

BrowseOneMore = Une de plus

BrowseOneFewer = Une de moins

FlagNew = nouvelle

FlagCastable = jouable maintenant

FlagTaken = choisie

ChipNonbasic = Non de base

ChipAtMost = Valeur de mana { $value } ou moins

ChipsMore = Plus de filtres

RowCame = Tour { $turn } · { $from }

RowExiledWith = exilée avec { $card }

RowPlayable = jouable d’ici

FiguresCosts = Valeurs de mana { $values }

FiguresCreatures =
    { $count ->
        [one] Une créature de force { $power } : { $size } { $card }
       *[other] { $count } créatures, { $power } de force au total, la plus grande { $size } { $card }
    }

FiguresPrinted = Valeurs imprimées

GaugeCards = { $name } : { $have } cartes sur { $need }

GaugeTypes = { $name } : { $have } types de carte sur { $need }

GaugePermanents = { $name } : { $have } cartes de permanent sur { $need }

GaugeSpells = { $name } : { $have } éphémères et rituels sur { $need }

GaugeFuel = { $name }, { $card } : jusqu’à { $have } cartes peuvent payer

GaugeOthers = { $name }, { $card } : { $need } autres nécessaires, { $have } présentes

OddsLibrary = Votre bibliothèque

OddsLands =
    { $count ->
        [one] Il reste { $count } terrain parmi { $cards } cartes
       *[other] Il reste { $count } terrains parmi { $cards } cartes
    }

OddsUnseen =
    { $count ->
        [one] Il reste { $count } terrain parmi vos { $cards } cartes jamais vues
       *[other] Il reste { $count } terrains parmi vos { $cards } cartes jamais vues
    }

OddsCard = { $card } : { $count } restantes

OddsLand = Chance d’un terrain

OddsOneCard = Chance de { $card }

OddsNext = Carte suivante

OddsNextThree = Trois cartes suivantes

OddsByTurn = D’ici au tour { $turn }

OddsPlain = Une carte par étape de pioche, sans pioches supplémentaires.

OddsKnown = Vous connaissez la carte suivante : { $card }.

OddsNone = Il n’en reste aucune dans votre bibliothèque.

OddsForeign = Il y a ici des cartes absentes de votre liste. Les chances seraient devinées.
