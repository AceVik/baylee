DraftTitle = Booster Draft
# The parts of the draft's door: sets with their real boosters.
DraftSets = Complete sets
# The parts of the draft's door: packs dealt from the cards Baylee has.
DraftBaylee = Baylee packs
DraftCube = Cube
DraftOpen = Open pods
DraftAllSets = All sets
# On a set's tile: every card of its boosters can be played.
DraftComplete = Complete
# On a set's tile: cards that are not built yet.
# Arguments: count
DraftMissing = { $count } missing
# Kinds of booster, after the number of cards.
DraftPackPlay = play booster
DraftPackDraft = draft booster
DraftPackOther = booster
DraftPackBaylee = Baylee pack
# Arguments: count
DraftCards =
    { $count ->
        [one] { $count } card
       *[other] { $count } cards
    }
# Arguments: count
DraftPacksEach =
    { $count ->
        [one] Everyone opens { $count } pack
       *[other] Everyone opens { $count } packs
    }
# Packs for each player and the cards in one.
# Arguments: packs, count
DraftPacksOf = { $packs } packs of { $count }
# What one booster holds. `$parts` is a list of the slots below.
# Arguments: size, parts
DraftHolds = { $size } cards: { $parts }.
# A booster's slot. `$range` is a number or "6–7", `$count` its upper end.
# Arguments: range, count
DraftSlotCommon =
    { $count ->
        [one] { $range } common
       *[other] { $range } commons
    }
# Arguments: range, count
DraftSlotUncommon =
    { $count ->
        [one] { $range } uncommon
       *[other] { $range } uncommons
    }
# Arguments: range, count
DraftSlotRare =
    { $count ->
        [one] { $range } rare
       *[other] { $range } rares
    }
# Arguments: range, count
DraftSlotRareOrMythic =
    { $count ->
        [one] { $range } rare or mythic rare
       *[other] { $range } rares or mythic rares
    }
# Wildcards and foils.
# Arguments: range, count
DraftSlotAny = { $range } of any rarity
# Reprints of another set, partners and the like.
# Arguments: range, count
DraftSlotSpecial = { $range } special
# Arguments: range, count
DraftSlotLand =
    { $count ->
        [one] { $range } land
       *[other] { $range } lands
    }
# Arguments: range, count
DraftSlotOther = { $range } more
# Arguments: names
DraftReplaced = Cannot be played as printed, so another card takes its place: { $names }
# Arguments: missing, all
DraftNotBuilt = { $missing } of { $all } cards are not built yet and never appear.
DraftSearch = Search set or code
# Arguments: year
DraftYear = Year: { $year }
DraftYearAll = All
# Arguments: year
DraftDecade = { $year }s
# Arguments: query
DraftNoMatch = No set matches “{ $query }”.
DraftClearSearch = Clear search
DraftNoneComplete = No complete set in this version yet.
DraftSetsFailed = Could not load the sets.
DraftNoPod = No open pod. Create one.
# The gateway is older than the draft.
DraftNone = This server has no drafts yet.
DraftChooseSet = Choose a set.
DraftCubeHelp = Paste a list or choose one of your decks.
# Arguments: cards, need
DraftCubeCount = { $cards } cards · needs { $need }
# Arguments: count
DraftCubeSmall =
    { $count ->
        [one] Needs { $count } more card
       *[other] Needs { $count } more cards
    }
DraftCreate = Create pod
DraftJoin = Join
DraftSeats = Seats
DraftRefresh = Refresh
DraftBack = Back
DraftError = Draft unavailable
DraftConfirm = Confirm
DraftStart = Start draft
DraftWaiting = Waiting for the host to start.
# Beside the name of the player who opened the pod.
DraftHost = host
# A chair nobody has taken.
DraftChairOpen = open
DraftHouseFills = Open seats are filled by the house.
DraftPodClosed = The pod was closed.
# After eight wrong passwords. Said under the password box of a locked pod.
DraftAskInvite = Too many wrong passwords. Wait five minutes or ask to be invited: an invite opens the table at once.
# A draft that had begun and is no longer there.
DraftGone = This draft is over. The server was restarted or its time ran out.
DraftLeavePod = Leave this pod?
DraftLeaveAsk = Leave the draft? The house finishes your picks and you forfeit your matches.
# The same question once every match is played.
DraftLeaveDone = The draft is over. Once you leave, its results and this deck cannot be opened again.
DraftStay = Stay
DraftLeave = Leave
# Arguments: pack, packs
DraftPackOf = Pack { $pack } of { $packs }
# Arguments: pick, picks
DraftPickOf = Pick { $pick } of { $picks }
# The same on a phone.
# Arguments: pack, pick, picks
DraftPackShort = P{ $pack } · { $pick }/{ $picks }
# Arguments: name
DraftPassLeft = passing left to { $name }
# Arguments: name
DraftPassRight = passing right to { $name }
DraftChoose = Choose a card
# Arguments: name
DraftPickCard = Pick { $name }
# The button on a phone, beside the card's name: take it.
DraftPick = Pick
# A button's words while what it asked for is on its way.
DraftSending = Sending…
# Arguments: name
DraftPickedForYou = Picked for you: { $name }
DraftNextPack = Waiting for the next pack
# Arguments: count
DraftStillPicking = { $count } still picking
DraftLastPick = Last pick
DraftPool = Pool
DraftMoved = That pack had moved on. Choose again.
# Arguments: count
DraftCreatures =
    { $count ->
        [one] { $count } creature
       *[other] { $count } creatures
    }
# Neither creatures nor lands.
# Arguments: count
DraftOthers = { $count } other
# Arguments: count
DraftLands =
    { $count ->
        [one] { $count } land
       *[other] { $count } lands
    }
DraftPoolEmpty = Your picks appear here.
# How the picks are put in order.
DraftByColour = Colour
DraftByCurve = Curve
DraftByOrder = Order
DraftColourless = Colourless
# Arguments: value
DraftManaValue = Mana value { $value }
# Arguments: count
DraftSideboard = Sideboard · { $count }
DraftBuildTitle = Build your deck
DraftAuto = Suggest
DraftSuggestLands = Suggest lands
DraftReady = Ready
# Arguments: spells, lands, total, least
DraftDeckCount = { $spells } + { $lands } lands = { $total } / { $least }
# Arguments: count
DraftAddMore =
    { $count ->
        [one] Add { $count } more card
       *[other] Add { $count } more cards
    }
DraftReadyAsk = Register this deck? It cannot be changed afterwards.
DraftKeepBuilding = Keep building
DraftAutoAsk = Replace your deck with the suggested one?
DraftReplace = Replace
# Arguments: count
DraftLocked =
    { $count ->
        [one] Deck locked in. Waiting for { $count } player.
       *[other] Deck locked in. Waiting for { $count } players.
    }
# The gateway would not take the deck; the reason is its own.
# Arguments: reason
DraftNotHandedIn = Your deck was not handed in: { $reason }
DraftTimeRanOut = Time ran out: the suggested deck was registered.
# Arguments: round, rounds
DraftRoundOf = Round { $round } of { $rounds }
# Arguments: name
DraftYourMatch = Your match: { $name }
DraftPlay = Play
DraftMatchRunning = Your match is running
DraftRejoin = Return to the game
# Arguments: count
DraftWaitMatches = Waiting for the other matches ({ $count } running)
DraftDone = Draft finished
DraftSaveDeck = Save deck to my decks
# The columns of the standings.
DraftRank = Rank
DraftPlayer = Player
DraftRecord = Record
# A round's column.
# Arguments: round
DraftRoundShort = R{ $round }
# A match in the standings, against `$name`: won, lost, drawn.
# Arguments: name
DraftWon = W { $name }
# Arguments: name
DraftLost = L { $name }
# Lost because nobody was at the match for ten minutes.
# Arguments: name
DraftLostAway = L { $name } (away)
# Arguments: name
DraftDrawn = D { $name }
# What the letters before the names mean, under the table.
DraftLegend = W won · L lost · D drawn · – not played
# Arguments: name
DraftPlaying = playing { $name }
# Arguments: name
DraftVersus = vs { $name }
DraftLineLost = Connection lost. Retrying…
DraftHousePicks = When time runs out, the house picks for you.
DraftNoConnection = No connection
# The lobby's strip while a draft goes on.
# Arguments: pack, pick
DraftNowPick = Your draft is running · Pack { $pack }, pick { $pick }
DraftNowBuild = Your draft is running · Build your deck
# Arguments: round
DraftNowRound = Your draft is running · Round { $round }
DraftNowPod = Your draft pod is waiting to start
# Arguments: names
DraftAway = While you were away the house picked: { $names }
DraftNewer = This draft needs a newer version of Baylee.
