ControlledBy = Contrôlé par { $player }
ControlHandOf = Main de { $player } · sous votre contrôle
ControlChipHint = Appuyez pour jouer depuis la place de { $player } : sa main, son mana et ses questions
ControlChipHintBack = Appuyez pour revenir à votre main
ControlTurnOf = Tour de { $player } – contrôlé par { $controller }
RowFollowControl = Suivre le joueur pour qui vous décidez
HelpFollowControl = Quand vous contrôlez un autre joueur (Mindslaver), la table affiche sa main, son mana et ses questions lorsqu’une de ses décisions arrive, puis les vôtres quand c’est votre tour de décider. Une place choisie par sa pastille reste affichée jusqu’à la décision suivante. Désactivé, la table reste où vous l’avez placée.
RowOneTapLands = Jouer les terrains d’une seule touche
HelpOneTapLands = Sur écran tactile, toucher un terrain de votre main le sélectionne seulement et un second toucher le joue. Activé, le premier suffit.
ActCyclePerspective = Jouer depuis la place suivante sous votre contrôle
DamageTurnFaceUp = Retourner face visible avant les blessures
GrantedPaymentHint = Produisez du mana ou passez.
PrepareManaPayment = Vous pouvez produire du mana pour prévenir jusqu’à { $amount } blessures. Passez pour choisir le nombre.
PrepareVariableMana = Vous pouvez produire du mana. Passez pour choisir combien payer ({ $min }–{ $max }).
SourceHand = main
SourceLibrary = bibliothèque
SourceCurrent = actuelle
SourceHistorical = incarnation précédente
SourceVersion = incarnation { $version }
SourceReferences = { $count } sur la pile
SourceFaceDown = Source face cachée
CardFaceDown = Face cachée
SourceUnknown = Source inconnue
DamageCombat = blessures de combat
DamageNoncombat = blessures non-combat
DamagePart = { $source } → { $recipient } : { $amount } ({ $kind })
DamageShield = Prévenir les prochaines blessures ; bouclier restant : { $remaining }
DamageReplaceAmount = Fixer les blessures de chaque source indiquée à chaque destinataire à { $amount } ; ce n’est pas une prévention
DamageMultiplyAmount = Multiplier chaque quantité de blessures indiquée par { $factor } ; ce n’est pas une prévention
DamageAddAmount = Ajouter { $extra } aux blessures de chaque source indiquée à chaque destinataire ; ce n’est pas une prévention
DamageReflect = La source de cet effet inflige aussi les blessures indiquées à { $player }
DamageShieldCounter = Retirer un marqueur « bouclier » et prévenir les blessures de cet événement
DamageEventShield = Prévenir les blessures de cet événement ; reste : { $remaining } ; l’excédent expire
DamagePreventAll = Prévenir toutes les blessures indiquées
DamagePreventCombat = Prévenir toutes les blessures de combat indiquées
DamageProtection = La protection prévient les blessures indiquées
DamageRedirect = Rediriger les blessures vers { $recipient }
DamageRedirectNext = Rediriger les blessures vers { $recipient } ; reste : { $remaining }
DamageCounter = Retirer un marqueur { $counter } et tenter de prévenir 1 blessure ; marqueurs restants : { $remaining }
DamageSourceShield = Utiliser le bouclier contre { $source } ; laisser { $amount } blessures non prévenues
DamageShieldLife = ; { $player } gagne autant de points de vie que de blessures prévenues
PreventionShare = { $part } – prévenir { $count } sur { $max } maximum
RedirectionShare = { $part } – rediriger { $count } sur { $max } maximum
DamageRule = Effet de règle
DamageUnpreventable = ; les blessures ne peuvent pas être prévenues
AllocateDamageCounters =
    Répartissez { $count } { $count ->
        [one] retrait de marqueur
       *[other] retraits de marqueur
    } – { $remaining } restants. Sélectionnez une source et saisissez sa part.
DamageCounterShare =
    { $part } – appliquer { $count } { $count ->
        [one] retrait de marqueur
       *[other] retraits de marqueur
    } (maximum { $max })
AllocatePrevention = Répartissez { $count } de prévention – { $remaining } restants. Sélectionnez une source et saisissez sa part.
AllocateRedirection = Redirigez { $count } blessures – { $remaining } restantes. Sélectionnez une source et saisissez sa part.
OptionalPayment = Paiement facultatif
JustWaiting = En attente
MulliganFree = Garder cette main ? (le prochain mulligan est gratuit)
MulliganTaken = Garder cette main ? ({ $count } effectués)
MulliganKeepBottom =
    { $count ->
        [0] Garder cette main ? Mulligans : { $taken } · garder : aucune carte en dessous
        [one] Garder cette main ? Mulligans : { $taken } · garder : { $count } carte en dessous
       *[other] Garder cette main ? Mulligans : { $taken } · garder : { $count } cartes en dessous
    }
MulliganNextFree = · prochain mulligan gratuit
MulliganNextCosts = · prochain mulligan : +1 carte
PutOnBottom =
    { $count ->
        [one] Mettez { $count } carte en dessous
       *[other] Mettez { $count } cartes en dessous
    }
DeclareAttackers = Déclarer les attaquants
DeclareBlockers = Déclarer les bloqueurs
DiscardCards =
    { $count ->
        [one] Défaussez-vous de { $count } carte
       *[other] Défaussez-vous de { $count } cartes
    }
LegendRule = Règle des légendes : gardez-en une
InspectLibrary = Examinez les cartes de la bibliothèque, puis confirmez sans en sélectionner.
BeholdInstructions = Choisissez un permanent correspondant que vous contrôlez ou révélez une carte correspondante de votre main.
BeholdOptionalInstructions = Choisissez un permanent correspondant que vous contrôlez ou révélez une carte correspondante de votre main. Confirmez sans sélection pour refuser.
BeholdOrPayInstructions = Choisissez un permanent correspondant que vous contrôlez ou révélez une carte correspondante de votre main. Confirmez sans sélection pour payer { $mana } supplémentaires à la place.
InspectHand = Regardez la main, puis confirmez quand vous avez terminé
RiverLeftRow = Gauche : { $cards }
RiverRightRow = Droite : { $cards }
TapToHelpPay = Engagez des permanents pour aider à payer – chacun paie pour un
DelveToHelpPay = Exilez des cartes de votre cimetière pour aider à payer – chacune paie pour un
CrewWithPower = Pilotage { $power } : engagez n’importe quel nombre de vos autres créatures dégagées de force totale supérieure ou égale à { $power }
SaddleWithPower = Seller { $power } : engagez n’importe quel nombre de vos autres créatures dégagées de force totale supérieure ou égale à { $power }
TapWithPower = Engagez n’importe quel nombre de vos créatures dégagées de force totale supérieure ou égale à { $power }
PowerTally = Force totale choisie : { $have } sur { $need }
CollectEvidenceWithManaValue = Collecter des preuves { $mv } : exilez de votre cimetière n’importe quel nombre de cartes de valeur de mana totale supérieure ou égale à { $mv }
ExileForSymbols = Exilez de votre cimetière des cartes totalisant au moins { $need } symboles de mana { $color } (choisis : { $have } sur { $need })
SymbolsTally = { $have } sur { $need } symboles de mana { $color }
SymbolsMissing =
    { $missing ->
        [one] Encore { $missing } symbole
       *[other] Encore { $missing } symboles
    }
ManaValueTally = Valeur de mana totale choisie : { $have } sur { $need }
TotalMissing = Il manque encore { $missing }
RetargetContext = Cible { $position } sur { $total } : { $target }. { $question }
TargetForPlayer = { $question } (uniquement chez { $player })
RetargetOriginal = Cible précédente { $position } sur { $total } : { $target }
PreviousTarget = cible précédente
KeepCurrentTarget = Garder la cible actuelle
ChangeTarget = Changer de cible
RetargetKeepOrChange = Cible { $position } sur { $total } : gardez-la ou choisissez-en une nouvelle
RetargetMustChange = Cible { $position } sur { $total } : choisissez-en une nouvelle
KeepRemainingTargets = Garder toutes les restantes ({ $count })
KeepTargetsForAllCopies = Garder pour toutes les copies
NameChooserHint = Saisissez un nom, puis cliquez dessus ou appuyez sur Entrée.
NameChosenHint = « { $name } » est sélectionné : appuyez sur Entrée ou cliquez dessus pour le nommer.
DamageShare = Blessures à la cible { $position } sur { $total }, { $remaining } restent à répartir ({ $min }–{ $max })
DividedShieldShare = Blessures prévenues pour la cible { $position } sur { $total }, { $remaining } restent à répartir ({ $min }–{ $max })
ReplicateHowOften = Duplication { $cost } : combien de fois payer ? ({ $min }–{ $max })
MultikickerHowOften = Multikick { $cost } : combien de fois payer ? ({ $min }–{ $max })
SquadHowOften = Escouade { $price } : combien de fois payer ? ({ $min }–{ $max })
BuybackAsk = Rappel : { $price } ? Le sort revient dans votre main quand il se résout.
KickerOptionAsk = Payer le coût de kick { $price } ?
BargainAsk = Négociation : sacrifier un artefact, un enchantement ou un jeton ?
OffspringAsk = Descendance : { $price } ? Créez une copie-jeton 1/1 quand il arrive.
CasualtyAsk = Victime { $power } : sacrifier une créature de force supérieure ou égale à { $power } pour copier ce sort ?
ConspireAsk = Conspiration : engager deux créatures dégagées correspondantes pour copier ce sort ?
TributeAsk = Tribut { $count } : mettre { $count } { $counter } sur lui à son arrivée ?
GiftAskCard = Don d’une carte : promettre une carte à un adversaire ?
GiftAskFood = Don d’une nourriture : promettre un jeton Nourriture à un adversaire ?
GiftAskTappedFish = Don d’un poisson engagé : promettre un jeton de créature 1/1 bleue Poisson engagé à un adversaire ?
GiftAskTreasure = Don d’un trésor : promettre un jeton Trésor à un adversaire ?
GiftAskOctopus = Don d’une pieuvre : promettre un jeton de créature 8/8 bleue Pieuvre à un adversaire ?
GiftAskExtraTurn = Don d’un tour supplémentaire : promettre un tour supplémentaire à un adversaire ?
AssignDamageAsThoughUnblocked = Assigner les blessures de combat comme si la créature n’était pas bloquée ? Si le défenseur a quitté le combat, aucune blessure n’est assignée.
EndureAsk =
    { $count ->
        [one] Endurer 1 : mettre un marqueur +1/+1 sur lui au lieu de créer un jeton de créature 1/1 blanche Esprit ?
       *[other] Endurer { $count } : mettre { $count } marqueurs +1/+1 sur lui au lieu de créer un jeton de créature { $count }/{ $count } blanche Esprit ?
    }
