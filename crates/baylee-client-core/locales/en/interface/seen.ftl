SeenBook = Seen
SeenSure = Certain
SeenMaybe = Possibly still in hand
SeenOwn = What others know about my hand
# Arguments: count
SeenShows =
    { $count ->
        [one] reveals { $count } card
       *[other] reveals { $count } cards
    }
SeenFirst = First sighting
# Arguments: count, ready, mana
SeenLands =
    { $count ->
        [one] { $count } land · { $ready } untapped  ·  Cost { $mana } mana
       *[other] { $ready } of { $count } lands untapped  ·  Cost { $mana } mana
    }
SeenPin = Pin
SeenUnpin = Unpin
SeenFinish = Done with all
SeenLarge = Show large
SeenSmall = Show small
SeenOnly = Notebook only
SeenTeam = Team
SeenList = List
SeenCards = Cards
# Arguments: at, total
SeenOf = { $at } of { $total }
# Arguments: at, total
SeenKnown = { $at } of { $total } seen
SeenSum = Mana values
