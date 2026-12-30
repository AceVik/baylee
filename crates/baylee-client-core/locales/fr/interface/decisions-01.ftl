NounArmiesToAmass =
    { $count ->
        [one] armée à amasser
       *[other] armées à amasser
    }
EnterTappedForCounters = Arriver engagé et recevoir { $count } { $counter } ?
RevealToEnterUntapped = Révéler une de ces cartes de votre main pour que le terrain arrive dégagé ?
RevealNothing = Ne rien révéler
ChooseEntryOrder = Les remplacements d’arrivée de quel permanent appliquerez-vous d’abord ?
ChooseEntryReplacement = Quel remplacement d’arrivée appliquerez-vous ensuite ?
ChooseDredge = Draguer une carte au lieu de piocher ? Choisissez-en une dans votre cimetière ou confirmez sans sélection pour piocher.
ChooseDrawReplacement = Quel remplacement appliquerez-vous ensuite à cette pioche ?
ChooseLifeGainReplacement = Quel remplacement appliquerez-vous à ce gain de points de vie ?
CastYourVote = Votez : choisissez une option.
VotesSoFar = Votes jusqu’ici : { $ballots }
BallotFor = { $voter } pour { $choice }
ChoicesSoFar = Choix jusqu’ici : { $choices }
ChoiceToSacrifice = { $player } doit sacrifier { $object }
ChoiceToDiscard = { $player } doit se défausser de { $object }
ChoiceToDestroy = { $player } doit détruire { $object }
ChoiceToReturn = { $player } doit renvoyer { $object }
SacrificeToEnter =
    { $count ->
        [one] Sacrifier { $count } permanent éligible pour que cette carte puisse arriver ?
       *[other] Sacrifier { $count } permanents éligibles pour que cette carte puisse arriver ?
    }
ChooseSacrificeCount = Combien de permanents sacrifierez-vous ? ({ $min }–{ $max })
ChooseEnergyPayment =
    Payez de l’énergie ({ $min }–{ $max }) ; jusqu’à { $count } { $count ->
        [one] permanent engagé
       *[other] permanents engagés
    } peuvent recevoir des marqueurs
NounTappedForCounters =
    { $count ->
        [one] permanent engagé devant recevoir un marqueur
       *[other] permanents engagés devant recevoir un marqueur
    }
NounForTimeCounter =
    { $count ->
        [one] permanent ou carte devant recevoir un marqueur « temps » de plus
       *[other] permanents ou cartes devant recevoir un marqueur « temps » de plus
    }
ChooseCounterKind = Choisissez un type de marqueur
LogCountersStun =
    { $count ->
        [one] marqueur étourdissement
       *[other] marqueurs étourdissement
    }
LogCountersFinality =
    { $count ->
        [one] marqueur finalité
       *[other] marqueurs finalité
    }
ChooseCommander = Choisir / remplacer
ChoosePartner = + Partenaire
ChooseDeck = Choisir un deck
ChooseDeckToBegin = Ouvrez une table et choisissez votre deck dans le salon. Vos amis peuvent vous rejoindre en cherchant la table.
ChooseGateway = Choisissez votre gateway
ChooseGatewayFirst = Sélectionnez un gateway pour vous connecter ou vous inscrire.
LibraryReadFailed = La réponse de la bibliothèque n’a pas pu être lue. Réessayez.
ChoosePrintShort = Illustration
LibraryEmpty = Aucun deck publié pour le moment. Vous pouvez toujours créer le vôtre.
LibraryLoading = Chargement de votre bibliothèque…
LibraryRetry = Réessayer
LibraryBack = Retour
LibraryMain = Deck principal
LibrarySide = Sideboard
LibraryCommanders = Commanders
LibraryCounts =
    { $count ->
        [one] { $count } carte · { $sideboard } sideboard
       *[other] { $count } cartes · { $sideboard } sideboard
    }
ChooseNewPassword = Choisir un nouveau mot de passe
HandingOver = transfert du salon…
RemovingPlayer = libération de la place…
CombatShareTitle = Assigner les blessures de combat
CombatShareRecipient = Créature recevant les blessures
CombatShareConfirm = Assigner ces blessures
CombatShareProgress = Destinataire { $current } sur { $total }
CombatSharePool = { $amount } blessures disponibles
CombatShareRemaining = { $amount } blessures restantes après ceci
CombatShareMinimum = Minimum · { $amount }
CombatShareLethal = Mortelles · { $amount }
CombatShareAll = Toutes · { $amount }
CombatShareTrampleTarget = Piétinement → { $target }
CombatShareTrampleExact = { $amount } blessures atteignent cette cible
CombatShareTramplePending = L’excédent passe après l’assignation de blessures mortelles à tous les bloqueurs
CombatShareTrampleBlocked = Cette assignation empêche le piétinement de passer
CastFirstQuestion = Lancer { $spell } : { $question } – payé ensuite
ChooseMutatePosition = Choisissez comment fusionner
ChooseSpellEnding = Où va le sort ?
SpellEndingHand = Dans votre main (rappel)
SpellEndingRebound = En exil, à lancer gratuitement au prochain entretien (rebond)
SpellEndingAdventure = En exil, en aventure
SpellEndingOmen = Mélangé dans la bibliothèque de son propriétaire (présage)
SpellEndingExile = L’exiler
ChooseDungeon = Choisissez un donjon
ChooseDungeonRoom = Choisissez la prochaine salle
PayOrPass = Vous devez du mana. Choisissez un terrain pour l’inclure ou l’exclure ; rien ne s’engage avant le paiement.
PayGo = Payer
PayCostHint = Les symboles pleins sont payés, les anneaux restent à payer. Choisissez une source de la table pour l’inclure ou l’exclure ; rien ne s’engage avant le paiement.
PayCancelHint = Annuler
PaySpareHint = { $spare } de trop : leur mana reste en réserve
PayResetHint = Restaurer la suggestion
PaymentShort = Mana insuffisant : aucune source ne reste pour les symboles non payés.
ChooseTextReplacement = Choisissez l’ancien mot et son remplacement
ChooseRequiredMana = Choisissez une capacité de mana de terrain
ChooseManaPayment = Combien de mana paierez-vous ? ({ $min }–{ $max } ; prévient jusqu’à { $amount } blessures)
ChooseVariableMana = Combien de mana paierez-vous ? ({ $min }–{ $max })
ChooseVariableEnergy = Combien d’énergie paierez-vous ? ({ $min }–{ $max })
ChooseVariableLife = Combien de points de vie paierez-vous ? ({ $min }–{ $max })
ChooseDamageSource = Choisissez une source de blessures
LogFromStack = depuis la pile
LogIntoStack = sur la pile
ChooseDamageEffect = Choisissez le prochain effet qui modifie les blessures
SacrificeForPlayer = { $player } sacrifie les permanents choisis. { $selection }
AttackAim = Cible : { $defender } · { $count } assignés
AttackRemaining = Attaquer avec tous les restants → { $defender }
AttackWithdrawAll = Retirer tous les attaquants
AttackListHide = Masquer la liste ▾
AttackListShow = Afficher la liste ({ $count }) ▸
AttackSend = Attaquer : { $card } → { $defender }
AttackWithdraw = Retirer : { $card } → { $defender }
AttackDraftHint = Choisissez un défenseur, puis des créatures. Retirez ici un attaquant pour le réassigner. Confirmez quand vous êtes prêt.
AttackPage = Page { $page } sur { $total }
BlockDraftHint = Choisissez un attaquant, puis les créatures qui le bloquent. Choisissez à nouveau un bloqueur pour le retirer. Confirmez quand vous êtes prêt.
BlockAim = Attaquant : { $attacker } · { $count } bloqueurs
BlockSend = Bloquer : { $blocker } → { $attacker }
BlockWithdraw = Retirer : { $blocker } → { $attacker }
NounCards =
    { $count ->
        [one] carte
       *[other] cartes
    }
NounTargets =
    { $count ->
        [one] cible
       *[other] cibles
    }
NounCardsFromLibrary =
    { $count ->
        [one] carte de votre bibliothèque
       *[other] cartes de votre bibliothèque
    }
NounCardsFromLibraryOrGraveyard =
    { $count ->
        [one] carte de votre bibliothèque ou de votre cimetière
       *[other] cartes de votre bibliothèque ou de votre cimetière
    }
NounCardsFromLibraryTappedAndHand =
    { $count ->
        [one] carte de votre bibliothèque (arrive engagée)
       *[other] cartes de votre bibliothèque (la première sur le champ de bataille engagée, la deuxième dans votre main)
    }
NounCardsToTop =
    { $count ->
        [one] carte à mettre au-dessus de votre bibliothèque
       *[other] cartes à mettre au-dessus de votre bibliothèque
    }

ChoiceToGiveControl = { $player } cède le contrôle de { $object }
