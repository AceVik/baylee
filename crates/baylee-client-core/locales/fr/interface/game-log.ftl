LogReturned = { $player } est revenu
LogLandPlayedYou = { $you_subject } avez joué { $land }{ $from }
LogLandPlayed = { $player } a joué { $land }{ $from }
LogCastYou = { $you_subject } avez lancé { $spell }{ $from }
LogCast = { $player } a lancé { $spell }{ $from }
LogAbilityYou = { $you_subject } avez mis une capacité de { $source } sur la pile
LogAbility = { $player } a mis une capacité de { $source } sur la pile
LogActivatedYou = { $you_subject } avez activé { $source }
LogActivated = { $player } a activé { $source }
LogTriggeredYou = { $source } s’est déclenché pour { $you_object }
LogTriggered = { $source } s’est déclenché pour { $player }
LogLifeNowPoints =
    { $count ->
        [one] maintenant à { $life } points de vie (contre { $before })
       *[other] maintenant à { $life } points de vie (contre { $before })
    }
LogCountered = { $spell } a été contrecarré
LogDidNotResolve = { $object } ne s’est pas résolu
LogAbilityDidNotResolve = Une capacité de { $object } ne s’est pas résolue
LogDrewYou = { $you_subject } avez pioché { $cards }
LogDrew = { $player } a pioché { $cards }
LogDrewCardsYou =
    { $count ->
        [one] { $you_subject } avez pioché { $count } carte
       *[other] { $you_subject } avez pioché { $count } cartes
    }
LogDrewCards =
    { $count ->
        [one] { $player } a pioché { $count } carte
       *[other] { $player } a pioché { $count } cartes
    }
LogDiscardedYou = { $you_subject } vous êtes défaussé de { $card }
LogDiscarded = { $player } s’est défaussé de { $card }
LogMovedShuffled = { $object } a été mélangé { $from } { $to }
LogOntoLibraryTopYou = au-dessus de votre bibliothèque
LogOntoLibraryTop = au-dessus de la bibliothèque de { $player }
LogOntoLibraryBottomYou = au-dessous de votre bibliothèque
LogOntoLibraryBottom = au-dessous de la bibliothèque de { $player }
LogIntoLibraryAtYou = à la position { $position } depuis le dessus de votre bibliothèque
LogIntoLibraryAt = à la position { $position } depuis le dessus de la bibliothèque de { $player }
LogFromOwnHand = depuis sa main
LogFromOwnLibrary = depuis sa bibliothèque
LogFromOwnGraveyard = depuis son cimetière
LogYouSubject = vous
LogYouObject = vous
LogYouIndirect = vous
LogLostEmptyDrawYou = { $you_subject } avez tenté de piocher dans une bibliothèque vide
LogLostPoisonYou = { $you_subject } aviez au moins dix marqueurs poison
LogLostCommanderDamageYou = { $you_subject } avez subi au moins 21 blessures de combat d’un même commander
LogLostConcededYou = { $you_subject } avez concédé
LogLostEffectYou = Un effet a fait perdre { $you_object }
LogMoved = { $object } s’est déplacé { $from } { $to }
LogFromLibraryYou = depuis votre bibliothèque
LogFromLibrary = depuis la bibliothèque de { $player }
LogFromHandYou = depuis votre main
LogFromHand = depuis la main de { $player }
LogFromGraveyardYou = depuis votre cimetière
LogFromGraveyard = depuis le cimetière de { $player }
LogFromBattlefield = depuis le champ de bataille
LogFromExile = depuis l’exil
LogFromCommand = depuis la zone de commandement
LogIntoLibraryYou = dans votre bibliothèque
LogIntoLibrary = dans la bibliothèque de { $player }
LogIntoHandYou = dans votre main
LogIntoHand = dans la main de { $player }
LogIntoGraveyardYou = dans votre cimetière
LogIntoGraveyard = dans le cimetière de { $player }
LogIntoBattlefield = sur le champ de bataille
LogIntoExile = en exil
LogIntoCommand = dans la zone de commandement
LogCreatedYou = { $you_subject } avez créé { $token }
LogCreated = { $player } a créé { $token }
LogCombatDamageYou = { $source } a infligé { $amount } blessures de combat à { $you_indirect }
LogDamageYou = { $source } a infligé { $amount } blessures à { $you_indirect }
LogCombatDamage = { $source } a infligé { $amount } blessures de combat à { $recipient }
LogDamage = { $source } a infligé { $amount } blessures à { $recipient }
LogDamageUnsourcedYou = { $you_subject } avez subi { $amount } blessures
LogDamageUnsourced = { $recipient } a subi { $amount } blessures
LogLifePointsYou =
    { $count ->
        [one] { $you_subject } êtes passé à { $life } points de vie (contre { $before })
       *[other] { $you_subject } êtes passé à { $life } points de vie (contre { $before })
    }
LogLifePoints =
    { $count ->
        [one] { $player } est passé à { $life } points de vie (contre { $before })
       *[other] { $player } est passé à { $life } points de vie (contre { $before })
    }
LogPlayerCountersYou = { $you_subject } êtes passé à { $count } { $counter } (contre { $before })
LogPlayerCounters = { $player } est passé à { $count } { $counter } (contre { $before })
LogCountersGot = { $object } a reçu { $count } { $counter }
LogCounters = { $object } est passé à { $count } { $counter } (contre { $before })
LogCountersPlus =
    { $count ->
        [one] marqueur +{ $power }/+{ $toughness }
       *[other] marqueurs +{ $power }/+{ $toughness }
    }
LogCountersMinus =
    { $count ->
        [one] marqueur -{ $power }/-{ $toughness }
       *[other] marqueurs -{ $power }/-{ $toughness }
    }
LogCountersLoyalty =
    { $count ->
        [one] marqueur loyauté
       *[other] marqueurs loyauté
    }
LogCountersBore =
    { $count ->
        [one] marqueur forage
       *[other] marqueurs forage
    }
LogCountersShield =
    { $count ->
        [one] marqueur « bouclier »
       *[other] marqueurs « bouclier »
    }
LogCountersDefense =
    { $count ->
        [one] marqueur défense
       *[other] marqueurs défense
    }
LogCountersLore =
    { $count ->
        [one] marqueur « sapience »
       *[other] marqueurs « sapience »
    }
LogCountersTime =
    { $count ->
        [one] marqueur temps
       *[other] marqueurs temps
    }
LogCountersAge =
    { $count ->
        [one] marqueur âge
       *[other] marqueurs âge
    }
LogCountersCharge =
    { $count ->
        [one] marqueur charge
       *[other] marqueurs charge
    }
LogCountersPoison =
    { $count ->
        [one] marqueur poison
       *[other] marqueurs poison
    }
LogCountersEnergy =
    { $count ->
        [one] marqueur énergie
       *[other] marqueurs énergie
    }
LogCountersRad =
    { $count ->
        [one] marqueur radiation
       *[other] marqueurs radiation
    }
LogCountersFlying =
    { $count ->
        [one] marqueur vol
       *[other] marqueurs vol
    }
LogCountersShadow =
    { $count ->
        [one] marqueur distorsion
       *[other] marqueurs distorsion
    }
LogCountersIndestructible =
    { $count ->
        [one] marqueur indestructible
       *[other] marqueurs indestructible
    }
LogCountersFirstStrike =
    { $count ->
        [one] marqueur initiative
       *[other] marqueurs initiative
    }
LogCountersDoubleStrike =
    { $count ->
        [one] marqueur double initiative
       *[other] marqueurs double initiative
    }
LogCountersHaste =
    { $count ->
        [one] marqueur célérité
       *[other] marqueurs célérité
    }
LogCountersHexproof =
    { $count ->
        [one] marqueur défense talismanique
       *[other] marqueurs défense talismanique
    }
LogCountersMenace =
    { $count ->
        [one] marqueur menace
       *[other] marqueurs menace
    }
LogCountersReach =
    { $count ->
        [one] marqueur portée
       *[other] marqueurs portée
    }
LogCountersTrample =
    { $count ->
        [one] marqueur piétinement
       *[other] marqueurs piétinement
    }
LogCountersVigilance =
    { $count ->
        [one] marqueur vigilance
       *[other] marqueurs vigilance
    }
LogCountersHone =
    { $count ->
        [one] marqueur affûtage
       *[other] marqueurs affûtage
    }
LogCountersLifelink =
    { $count ->
        [one] marqueur lien de vie
       *[other] marqueurs lien de vie
    }
LogCountersDeathtouch =
    { $count ->
        [one] marqueur contact mortel
       *[other] marqueurs contact mortel
    }
LogCountersLevel =
    { $count ->
        [one] marqueur niveau
       *[other] marqueurs niveau
    }
