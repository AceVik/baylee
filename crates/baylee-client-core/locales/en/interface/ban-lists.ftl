## The page of ban lists (docs/client/search.md §"The ban lists' page")

# The page of ban lists, and the button that opens it.
BansTitle = Ban lists

# A day on it.
# Arguments: day, month, year
BansDay = { $day } { $month } { $year }

# Cards a format allows for now: a heading, and the mark on a card.
BansOnTrial = On trial

# The day a trial ends.
# Arguments: day
BansUntil = until { $day }

# The day the source itself names.
# Arguments: day
BansSince = since { $day }

# No source names the day: the day the change was first read here.
# Arguments: day
BansSeen = seen on { $day }

# Over the newest changes of a format.
BansRecent = Latest changes

# Instead of changes, where there was none.
# Arguments: day
BansQuiet = No change since { $day }

# A change of one card.
# Arguments: card
BansNowBanned = { $card } is banned

# Arguments: card
BansNowRestricted = { $card } is restricted to one copy

# Arguments: card
BansNowCommander = { $card } is banned as a commander

# A card no longer banned, restricted or on trial.
# Arguments: card
BansNowLegal = { $card } is allowed without limits

# Arguments: card, day
BansNowTrial = { $card } is allowed on trial until { $day }

# Who a list was read from.
# Arguments: source
BansSource = Source: { $source }

# When it was read last.
# Arguments: day
BansRead = read on { $day }

# Behind a change whose page the assistant read.
BansAssistant = read by the assistant

# Why a card is banned: three groups of the European Highlander council.
BansDexterity = Dexterity and subgames

BansPolicy = Removed from every format

BansCategory = Ante, Conspiracy, stickers and Attractions

# A search on the page that finds nothing.
BansNoMatch = No card on this list has that name.

BansLoading = Loading the ban lists…

BansMissing = The ban lists could not be loaded.

