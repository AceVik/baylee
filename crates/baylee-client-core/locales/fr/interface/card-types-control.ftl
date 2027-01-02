KindSorcery = Rituel
KindArtifact = Artefact
KindKindred = Tribal
KindEnchantment = Enchantement
KindPlaneswalker = Planeswalker
KindBattle = Bataille
KindLand = Terrain
KindOther = Autre
GroupCreatures = Créatures
GroupPlaneswalkers = Planeswalkers
GroupInstants = Éphémères
GroupSorceries = Rituels
GroupArtifacts = Artefacts
GroupEnchantments = Enchantements
GroupBattles = Batailles
GroupLands = Terrains
GroupOther = Autres
SortName = A–Z
SortCost = Coût
SortType = Type
SortBy = Tri : { $order }
PaneCards = Cartes ({ $count })
PaneDeck = Deck ({ $count } / { $sideboard })
LeaveWithoutSaving = Quitter sans enregistrer
BackToDecks = ‹ Decks
EditingADeck = Modification d’un deck
ANewDeck = Nouveau deck
SaveDeck = Enregistrer le deck
HideFilters = Masquer les filtres
ShowFilters = Filtres
ClearFilters = Effacer
PoolTally = { $count } cartes sur { $total }{ $suffix }
PoolNarrow = { " " }– { $count } affichées, continuez à saisir pour affiner
NothingMatches = aucun résultat – essayez moins de filtres
NoPrintings = aucune édition
LookingForPrintings = recherche d’autres éditions…
NoCatalogOnlyThis = Impossible de charger les autres éditions. L’édition de référence est affichée.
ReferencePrinting = Édition de référence
AllSets = Tout
FinishPlain = Normale
FinishFoil = Premium
FinishEtched = Gravée
AddPrinting = Ajouter
CountInZone = { $count } dans { $zone }
ZoneDeck = deck
ZoneSideboard = sideboard
NoArtForPrinting = aucune illustration pour cette édition
NoRulesText = aucun texte de règles – ce gateway n’a pas de catalogue de cartes
AddToDeck = + deck
AddToSideboard = + sideboard
MoveToSideboard = → sideboard
MoveToDeck = → deck
RemoveCard = retirer
IsCommander = commander ✓
SetCommander = définir comme commander
HeldInDeck = { $count } dans le deck
HeldInSideboard = { $count } dans le sideboard
HeldInBoth = { $count } dans le deck, { $sideboard } dans le sideboard
CoverageGenerated = non testée
CoveragePartial = partielle
CoverageStub = pas encore écrite
TabMain = Principal { $count }
TabSide = Sideboard { $count }
EmptyTheDeck = Vider le deck
DroppedCards = retirée : { $card }
TooManyLines = Au maximum { $count } cartes différentes par liste.
TooManyCards = Au maximum { $count } cartes dans chaque liste.
CardGoneFromPool = { $card } n’est plus dans le pool de cartes.
CommanderNoLongerEligible = { $card } ne peut plus être un commander – ce deck sera enregistré sans commander.
ThinOnLands =
    { $count ->
        [one] { $count } terrain sur { $total } cartes, c’est peu pour cette courbe.
       *[other] { $count } terrains sur { $total } cartes, c’est peu pour cette courbe.
    }
ShakyCards =
    { $count ->
        [one] { $count } carte n’est pas encore jouable : { $names }. Le deck est conservé, mais aucune partie ne l’accepte tant qu’elle n’est pas remplacée.
       *[other] { $count } cartes ne sont pas encore jouables : { $names }. Le deck est conservé, mais aucune partie ne l’accepte tant qu’elles ne sont pas remplacées.
    }
CardUnderneath = EN DESSOUS
CardAttached = ATTACHÉ
WaitingForPlayer = En attente de { $player }
WaitingForPlayers = En attente de { $count } joueurs
WaitingForHeldSeat = En attente de la maison – { $player } est absent
DeclinePayment = Ne pas payer
DeclinePaymentCast = Ne pas payer – le sort revient
DeclinePact = Ne pas payer – vous perdez la partie
AiSaidHead = { $player } réfléchit
AiSaidThinking = Raisonnement : { $thought }
AiSaidChose = Choix : { $choice }
AiSaidCost =
    { $count ->
        [one] { $count } token, { $seconds } s
       *[other] { $count } tokens, { $seconds } s
    }
MaskChoose = Choisissez une créature à lancer face cachée (X = { $x }), ou refusez
MaskReceipt = Mana réellement payé : { $mana } ; coûts d’activation fixes : { $fixed_cost }
CommandChoose = Choisissez la carte que ce joueur doit jouer si possible
ConfirmFaceDown = Lancer face cachée
DeclineCast = Refuser de lancer
TextReplacementSummary = Changement de mot : { $from } → { $to }
TextOldWord = Ancien mot
TextNewWord = Nouveau mot
RequiredManaProgress =
    { $count ->
        [one] Obligatoire – { $count } activation effectuée
       *[other] Obligatoire – { $count } activations effectuées
    }
DecidingFor = Vous décidez pour { $player }
ForPlayer = Pour { $player } : { $question }
ControlTakesYourTurn = { $player } contrôle votre tour
ControlDecidesForYou = { $player } décide pour vous
ControlDecidesForOther = { $controller } décide pour { $player }
ControlUnderYours = Contrôlé
ControlUnderYoursShown = Révélé
