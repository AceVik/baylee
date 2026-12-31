RoomMcpTitle = Local MCP agents
RoomMcpCopy = Copy companion command
# Arguments: id
RoomMcpSetup = Configure your agent’s MCP server to run baylee-client --mcp-seat { $id }, then ask it to join.
# Arguments: request
RoomMcpApprove = Approve instance { $request }
RoomMcpPairFailed = Could not prepare this seat. Check that the local credential store is available and try pairing again.
RoomMcpRequestExpired = The pairing request expired. Ask the agent to join again.
RoomMcpOnlineFailed = The online MCP chair could not connect. Check the pairing, the gateway’s chair settings and the engine version.
RoomMcpOnlineReady = Confirming readiness with the gateway
RoomMcpOnlineRetiring = Returning this chair
RoomMcpOnlineWaiting = waiting for the MCP chair to be ready
RoomMcpOnlineStop = Revoke MCP access
RoomMcpOnlineTakingOver = Sending this chair back to the house

# A seat's menu: hand the room on.
RoomMakeHost = Make host

# A seat's menu: the next side.
RoomNextTeam = Next team

# A seat's menu: its own starting life.
RoomLifeOverride = Life override…

# A seat's menu: its starting board.
RoomStartingPosition = Starting position…

# A seat's menu: the house or a model out, a person's chair again.
RoomMakeOpen = Make it an open seat
# The host takes the chair back from the player in it.
RoomRemovePlayer = Remove from the table…

# Under the house AI's name.
RoomHouseAi = house AI

# A language model's chair, and the button that seats one.
RoomLanguageModel = Language model

# Under the host's name.
RoomHost = Host

# Under a delegated chair. `$player` whose.
# Arguments: player
RoomFor = for { $player }

# An open chair's AI menu button.
RoomAi = AI

# Before another player's deck.
RoomDeckWord = deck

# The seat's deck plays the host's format.
RoomFits = fits

# On a deck the table's list would turn away at its next ready.
RoomOffList = refused by the list

# At a seat's deck, beside the warning mark whose tooltip explains it.
RoomDeckWarnings = Deck warnings
# The same in one short word, where eight seats leave no room for more.
RoomDeckWarned = Warning
# One line for the whole table in the rules, where the card catalog is missing; its tooltip is `RoomDeckNoCatalog`.
RoomRulesPartly = Ban list and legality only partly checked
RoomDeckUnchecked = The format and ban list check is incomplete.
RoomDeckNoCatalog = This gateway has no card table for this format. Filling it is its operator's task. Until then bans and eligibility are only partly checked.
# Arguments: reasons
RoomDeckPrivate = { $reasons } · Card names are private
# Tooltip at a deck with warnings, last line, where the table holds decks to no ban list.
RoomDeckStillPlays = No ban list at this table: the deck may be played all the same.
ProblemTeamOverlap = Both teammates use a card that only one of their decks may contain.
RankedInvalidDeck = This deck cannot enter ranked play.
# The gateway a ranked match was to be played on refused a deck, before a game existed.
RankedHostRefused = The match's gateway did not accept the decks. The match will not be played and is not rated.
# Arguments: card
RankedIncompleteCard = The rules for { $card } are not fully implemented.

# The seat's deck plays another format. `$format` the host's.
# Arguments: format
RoomOtherFormat = { $format } table

# Over a seat's drawer.
RoomForTesting = For testing and puzzles

# The chair sheet's primary.
RoomSeat = Seat

# The room's Language model button, off: the install lacks its bridge.
RoomNoBridge = This install lacks the seat bridge (baylee-seat) beside the game; install the latest release again.

# The chair sheet's title. `$seat` the chair.
# Arguments: seat
RoomChairTitle = Chair { $seat } · language model

# Why Start waits: one chair nobody holds. `$count` the count.
# Arguments: count
RoomOpenSeats =
    { $count ->
        [one] Fill { $count } more seat before starting.
       *[other] Fill { $count } more seats before starting.
    }

# Play's table sort button. `$order` the order (German: the order alone,
# which says it).
# Arguments: order
PlaySortBy = Sort: { $order }

# Table status and device display switches.
SeatEliminated = You are out of the game · The table plays on
# Shown when your seat has been eliminated but the game continues.
SeatWatchHint = The game is still in progress. You can watch until it ends.
# Stay at the table after elimination.
SeatKeepWatching = Keep watching
# A room's rules line: `$list` the list it holds decks to.
# Arguments: list
RoomRulesList = Ban list: { $list }

# A room without a list.
RoomRulesNoList = No ban list: every deck may sit down

# A room's own list, to someone not at the table.
RoomRulesOwnList = Ban list: the host's own

# The list a running game keeps. `$version` its version.
# Arguments: version
RoomRulesFrozen = Fixed at version { $version } for this game

RoomRulesChoose = Ban list…
RoomRulesRead = Read the list
RoomListTitle = What this table holds a deck to

# A format the Decks screen filters by.
PlayFormatHighlander = Highlander
PlayFormatEuropeanHighlander = European Highlander
CheckEuropeanHighlander = 100+ cards · No sideboard · European Highlander ban list

## A friend invite from a link (docs/client/links.md §"Taking up an invite from a
## link")

# The question a friend invite's link asks.
# Arguments: player
InviteLinkTitle = { $player } wants to be friends with you

# Under the question.
InviteLinkBody = As friends you see when the other is around, and you can chat and play together. Accept only if you know who sent you the link.

# The caption over the inviter's greeting.
InviteLinkNote = The greeting with it

# The inviter's greeting, in the language's quotation marks.
# Arguments: text
InviteLinkGreeting = “{ $text }”

# Until when the invite holds.
# Arguments: date
InviteLinkValid = Valid until { $date }

# Takes the invite up.
InviteLinkAccept = Accept

# The invite was taken up.
# Arguments: player
InviteLinkFriends = You and { $player } are friends now.

# The invite was taken up already.
InviteLinkUsed = This invite has already been accepted.

# The invite ran out.
InviteLinkExpired = This invite has expired. Ask for a new link.

# The inviter withdrew the invite.
InviteLinkWithdrawn = This invite was withdrawn.

# The player opened their own invite.
InviteLinkOwn = That is your own invite: send it to a friend.

# Central does not know the invite, or refused it.
InviteLinkUnknown = This invite link does not work.

# Nobody signed in at Central (a guest, a gateway's own account, offline).
InviteLinkSignIn = Sign in with your Baylee account to accept a friend invite.

# The two are friends already: the invite stays unused.
# Arguments: player
InviteLinkAlready = You and { $player } are already friends.

# Central could not be reached, or refused for the moment.
InviteLinkFailed = The invite could not be accepted right now. Try again later.
RoomDeckEmperor = This deck contains cards barred at Emperor’s official range.
