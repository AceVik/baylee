# The round of large pictures.
# Arguments: round, rounds
CardFillRoundLarge = large pictures, round { $round } of { $rounds }

# Pictures the server does not have.
# Arguments: count
CardFillMissing = { $count ->
        [one] one picture the server does not have
       *[other] { $count } pictures the server does not have
    }

# What has come down so far: `$size` with its unit.
# Arguments: size
CardFillDownloaded = { $size } downloaded

# A span of hours and minutes.
# Arguments: hours, minutes
CardFillHours = { $hours } h { $minutes } min

# A span of whole minutes.
# Arguments: minutes
CardFillMinutes = { $minutes } min

# A span of seconds.
# Arguments: seconds
CardFillSeconds = { $seconds } s

# How long it has been at work: `$time` a span.
# Arguments: time
CardFillElapsed = { $time } so far

# How much longer: `$time` a span.
# Arguments: time
CardFillLeft = about { $time } left

# How large the cache is, of what it may be: sizes with their units.
# Arguments: used, budget
CardFillCache = Cache: { $used } of { $budget }

# The indicator's hint: `$status` what it is doing, `$detail` how far.
# Arguments: status, detail
CardFillIndicator = Card pictures: { $status } · { $detail }

# What the deck builder's format picker is called.
CheckFormat = Format

# The picker's entry for a deck that keeps to no format, and what a table
# with no check says.
CheckNoFormat = No format

# What the deck builder's list picker is called.
CheckList = Ban list

# The picker's entry for no list: the format's own bans stand.
CheckNoList = The format's own

# The overview for a deck with no format and no list: nothing to check.
CheckFree = No format chosen, so nothing is checked.

# The overview's headline. `$name` a format or a list.
# Arguments: name
CheckLegal = Legal for { $name }

# The overview's headline over the problems. `$name` a format or a list.
# Arguments: name, count
CheckIllegal =
    { $count ->
        [one] Not legal for { $name }: one problem
       *[other] Not legal for { $name }: { $count } problems
    }

# The overview's headline when nothing wrong was found and not everything could
# be asked. Never read as legal. `$name` a format or a list.
# Arguments: name
CheckUnknown = Can't say whether this is legal for { $name }

# The deck's size against a format that takes this many or more.
# Arguments: have, need
CheckCountAtLeast =
    { $have } { $have ->
        [one] card
       *[other] cards
    }, at least { $need }

# The deck's size against a format that takes exactly this many. A deck with
# a commander says both numbers for the first, "99 + 1 of 100 cards".
# Arguments: have, need
CheckCountExactly =
    { $have } of { $need } { $need ->
        [one] card
       *[other] cards
    }

# The deck's size where no size is known.
# Arguments: have
CheckCount =
    { $have } { $have ->
        [one] card
       *[other] cards
    }

# Rows read from a stored deck are waiting for the pool.
CheckWaitsForPool = The check waits for the card pool.

# Offline, or a gateway with no catalog: what could not be asked.
CheckNoStatuses = Bans, restrictions and which cards the format has could not be checked: that needs the gateway's card table.
# The gateway answered, and its card table has no card in it.
CheckGatewayNoTable = Bans, restrictions and which cards the format has could not be checked: this gateway has no card table yet. Filling it is its operator's task. You can still queue for ranked play: the match's gateway checks the deck.

# A format whose deck shape this build does not know.
CheckNoShape = This format's deck size, copies and leaders are not checked here.

# Cards the gateway's table has no word on in this format.
# Arguments: count
CheckCardsUnknown =
    { $count ->
        [one] One card could not be checked: the table says nothing about it in this format.
       *[other] { $count } cards could not be checked: the table says nothing about them in this format.
    }

# A notice, not a fault: the card does nothing in a game.
# Arguments: count
CheckUnscripted =
    { $count ->
        [one] One card has no script: it is allowed, and it does nothing in a game.
       *[other] { $count } cards have no script: they are allowed, and they do nothing in a game.
    }

# A card this build has no definition for.
# Arguments: card
ProblemUnknownCard = { $card } is not a card this build knows.

# Arguments: have, need
ProblemTooFew = { $have } cards in the deck; it needs at least { $need }.

# Arguments: have, need
ProblemWrongSize = { $have } cards in the deck; it needs exactly { $need }.

# Copies in the deck and its sideboard together.
# Arguments: card, have, limit
ProblemTooManyCopies = { $card }: { $have } copies, at most { $limit } allowed.

# Arguments: have, limit
ProblemSideboardTooBig = { $have } cards in the sideboard; at most { $limit } allowed.

# Commander games do not use sideboards.
# Arguments: have
ProblemNoSideboard = { $have } cards in the sideboard; this format has none.

ProblemNoLeader = The deck has no commander.

# More than two commanders.
# Arguments: have
ProblemLeaders = { $have } commanders; a deck has one, or two that may lead together.

# Arguments: card
ProblemNotALeader = { $card } cannot be a commander.

# Arguments: card, other
ProblemCannotLeadTogether = { $card } and { $other } cannot lead one deck.

# Arguments: card
ProblemOutsideIdentity = { $card } is outside the commander's colour identity.

ProblemLeadersNotTaken = This format has no commanders.

# Arguments: card, format
ProblemBanned = { $card } is banned in { $format }.

# Arguments: card, format, have
ProblemRestricted = { $card } is restricted in { $format }: one copy, not { $have }.

# Arguments: card, format
ProblemNotLegal = { $card } is not legal in { $format }.

# Arguments: card, list
ProblemListBanned = { $card } is banned by { $list }.

# Arguments: card, list, have
ProblemListRestricted = { $card } is restricted by { $list }: one copy, not { $have }.

# Arguments: card, list
ProblemListBannedAsCommander = { $card } may not lead a deck under { $list }.

# A deck row's badge, read at a glance.
BadgeBanned = Banned
BadgeRestricted = Restricted
BadgeNotLegal = Not legal
BadgeTooMany = Too many
BadgeOffColour = Off colour
BadgeNoLeader = Can't lead

# The way from the overview to the sheet.
CheckOpen = Format and list

# The sheet's title.
CheckTitle = What this deck is held to

# Problems the foot has no room for, a press from the sheet.
# Arguments: count
CheckMore =
    { $count ->
        [one] and one more
       *[other] and { $count } more
    }

# The status line when a table's list turned a deck away.
# Arguments: list
RefusedNote = The list { $list } turned this deck away.

# The sheet that says why. `$list` the list.
# Arguments: list
RefusedTitle = This deck does not keep to { $list }

# The list picker in a room and in the check.
ListNone = None
ListNew = New list
ListCopy = Copy
ListEdit = Edit
ListRead = Read
ListDelete = Delete list
ListSave = Save list
ListNameLabel = Name
ListSearchLabel = Find a card
ListOfficial = Official
ListEmpty = No cards on this list.
ListStatusBanned = Banned
ListStatusRestricted = Restricted: one copy
ListStatusBannedAsCommander = Banned as commander
ListTitle = Ban list
ListTitleOfficial = Official list

# The default name of a copy. `$name` the list it was made from.
# Arguments: name
ListCopyName = Copy of { $name }

# The default name of a new list.
ListNewName = My list

# Offline: a list is a gateway's.
ListNeedsGateway = Ban lists live on a gateway; sign in to one.

# A ban list names the card.
FilterKeyList = On ban list

# Under a row naming a ban list, and over an empty list, where this client holds none.
FilterNoLists = Ban lists come from the gateway, and none are here. The list stays empty while such a condition stands.

GatewayConnecting = Connecting to gateway …
GatewaySearchPlaceholder = Search gateways by name, address or version…
GatewayGroupCompatible = Online · Compatible
GatewayGroupIncompatible = Online · Version incompatible
GatewayGroupOffline = Offline
GatewayFilterAll = All
GatewayFilterCompatible = Compatible
GatewayFilterIncompatible = Incompatible
GatewayFilterOffline = Offline
GatewaySortLastUsed = Sort: Last used
GatewaySortName = Sort: Name
GatewaySortAddress = Sort: Address
GatewaySortVersion = Sort: Version
GatewayRefresh = Refresh gateways
GatewayOfficialBadge = Official
GatewayLastUsedBadge = Last used
GatewayCompatibleShort = Compatible
GatewayIncompatibleShort = Incompatible
GatewayEmptyGroup = No gateways in this group.
GatewayNoMatches = No gateways match your search or filter.
GatewayClearSearch = Show all gateways

# The deck builder's sort direction, as a tooltip: ascending.
SortDirAscHint = Order: Ascending (Asc)

# The deck builder's sort direction, as a tooltip: descending.
SortDirDescHint = Order: Descending (Desc)

# The deck builder's sort direction, as a tooltip: the default order.
SortDirUnsetHint = Order: Default (Unset)
