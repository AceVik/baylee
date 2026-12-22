### One thing the interface says.
# Arguments: rank
CosmeticRankReward = Rank reward · { $rank }
# Where a sleeve or playmat came from: given to this one player.
CosmeticPersonalGift = A personal gift
# The pill under a two-faced card's preview: hold Shift to turn it over.
PreviewTurn = Turn over

# The same pill for a flip or an Aftermath card: hold Shift to rotate it to
# its other half.
PreviewRotate = Other half

# Restyle an existing row, preserving quantity.
ApplyPrinting = Apply to this row

# Explicit catalog insertion destinations.
AddMainShort = + Main

# Explicit catalog insertion destinations.
AddSideShort = + Side

# Account-only save history.
HistoryAccountHint = History is available for account decks after signing in.

# New deck without a persisted identity.
HistorySaveHint = Save this deck to start its history.

# Copies the export to the clipboard.
CopyToClipboard = Copy

# Saves the export as a file.
SaveToFile = Save file

# Baylee's own text format, as the format chooser names it.
FormatBaylee = Baylee text

# More entries than the list shows. `$count` how many more.
# Arguments: count
AndMore = {"  "}and { $count } more

# Arguments: name
DeleteDeckQuestion = Delete “{ $name }”?

# Destructive deck confirmation.
# Arguments: name
ClearDeckQuestion = Empty “{ $name }”?

# Destructive deck confirmation.
DestructiveHint = Please confirm. Clearing removes the main deck and sideboard; deleting removes the saved deck.

# Commander controls in the deck overview.
CommanderSection = Commanders

# Return from selecting a leader to normal card browsing.
DoneChoosing = Back to all cards

# Roles and deck cards are distinct.
CommanderHint = Choose a leader here. Removing the role keeps the card in your deck.

# A partner must match the selected commander's rules.
PartnerHint = Only compatible partners are shown. Some commanders cannot have a partner.

# Hub navigation.
HubPlay = Play

# Hub navigation.
HubDecks = My collection

# Hub navigation.
# The deck selected for the next game
SelectedDeck = Your next game

# Hub navigation.
CreateTable = Create table

# Concise button label for creating a table (paired with a + icon).
CreateTableShort = Table

# Hub navigation.
NoOwnDecks = Start with a house deck or build your own.

# Empty collection heading.
FirstDeck = Your first deck

# Empty table listing heading.
EmptyTablesTitle = A place for your next game

# A table search returned no rows.
NoMatches = No matching tables

# Clear a table search to see the unfiltered listing.
ClearTableSearch = Show all tables

# Hub navigation.
CollectionHint = Your decks, your ideas. Every saved change stays in your history.

# Gateway selection.
GatewayHint = Where your account, decks and tables live.

# Gateway selection.
GatewayAddress = GATEWAY ADDRESS

# Gateway selection.
SaveGateway = Add

# Gateway selection.
GatewayUrlInvalid = Enter an http:// or https:// address without credentials, query parameters or a fragment.

# The front door's gear menu: the way to the whole settings screen.
AllSettings = All settings

# A saved gateway's bin, pointed at.
ForgetGateway = Remove from this list

# Asked before a saved gateway leaves the list.
# Arguments: name
ForgetGatewayQuestion = Remove “{ $name }” from this list?

# Under that question: what removing it does, and what it does not.
ForgetGatewayHint = Only this device forgets it. Your account and decks stay on the gateway.

# A saved gateway's dot, pointed at, when it answered.
GatewayAnswering = answering

# Under the Fan Content notice: where the source is, the AGPL's §13
# offer (#270). `$url` is the address, drawn as it came.
# Arguments: url
SourceCode = Source code (AGPL-3.0): { $url }

# Compact settings action; its destination host is shown alongside.
ImpressumAction = Legal notice

# The gateway's legal notice (`/info` `impressum`) as a link, on the
# front door's About and the terms sheet. `$host` is
# the host it opens, so the player sees where it goes.
# Arguments: host
ImpressumLink = Legal notice (Impressum) · { $host }

# The front door's source tile (Wide and Vast): its label, over the
# address it opens.
TileSource = Source code (AGPL-3.0)

# The front door's Discord tile (Wide and Vast): its label, over the
# invitation it opens.
TileDiscord = Community on Discord

# The front door's `WhatsApp` tile and button: its label, over the
# invitation it opens.
TileWhatsApp = Community on WhatsApp
WhatsAppCommunity = WhatsApp Community
DiscordCommunity = Discord Community

# Scryfall's attribution, which its terms ask of every client that
# shows its data or images (`docs/legal.md` §3, #325). Under the Fan
# Content notice, and under the version in the game menu, which a
# client seated straight into a game shows instead of the front door.
ScryfallCredit = Card data and images provided by Scryfall.

# Gateway selection: an address is asked about itself before it is saved.
# Arguments: url
GatewayChecking = Checking { $url }…

# Gateway selection: the address answered and is saved.
# Arguments: url
GatewaySaved = Saved { $url }.

# Gateway selection: nothing at the address answered as a gateway.
# Arguments: url
GatewayNotFound = No Baylee gateway answered at { $url }. Check the address, or try again once it is up.

# A `baylee:` link proposes a gateway (`docs/client.md` §"Links from the
# website"): the question over the lobby. `$url` is the address in full, as
# it would be saved.
# Arguments: url
LinkGatewayQuestion = Add { $url } to your gateways?

# Under that question: what a gateway is, and what it is never given.
LinkGatewayHint = A link asks for it. Gateways are run by other people: add one only if you know who runs it. Your Baylee Central password never goes to a gateway; a gateway that asks for a password asks for its own.

# Under the hint, signed in at Baylee Central: which list it joins.
LinkGatewayJoinsAccount = It joins your account's gateways.

# Under the hint, not signed in at Baylee Central: which list it joins.
LinkGatewayJoinsDevice = It joins this device's gateways.

# The question's yes.
LinkGatewayAdd = Add gateway

# The question's no, which is also what Esc does.
LinkNotNow = Not now

# A gateway link found nobody signed in: under Baylee Central's sign-in,
# why it is up, and what going back does instead.
# Arguments: url
LinkGatewaySignInFirst = Sign in, and Baylee asks whether to add { $url } to your account. Or go back to add it to this device.

# A link proposed a gateway the list already has.
# Arguments: url
LinkGatewayKnown = { $url } is already in your gateways.

# A link proposed a gateway, and the account's list is full.
LinkGatewayListFull = Your account holds as many gateways as it can. Remove one before you add another.

# A `baylee://pair` link (`docs/client.md` §"Signing in from the website"):
# the panel's title while Baylee asks Baylee Central, and after the
# player's yes.
PairTitle = Signing in from baylee.app

# Under that title, while the link's sign-in is claimed at Baylee Central.
PairClaiming = Asking Baylee Central…

# Under that title, after the player's yes, while the account is restored.
PairFinishing = Signing in…

# The panel while baylee.app is asked whether the player approved there.
PairWaitingTitle = Continue on baylee.app

# Under that title, above the code this client shows: the same code stands
# on baylee.app beside its button to approve.
PairWaitingHint = baylee.app shows a code beside its button to approve. Approve only if it is the code below; if it is another, cancel there and here.

# The question after baylee.app approved: whom this computer signs in as.
# `$who` is the account's display name and tag with its username in
# brackets, or the username alone.
# Arguments: who
PairQuestion = Sign in as { $who }?

# Under that question.
PairQuestionHint = baylee.app approved this sign-in. Sign in only if this is your own account.

# On the sign-in form: the player cancelled the sign-in from baylee.app, or
# said no to its account.
PairCancelled = The sign-in from baylee.app was cancelled.

# On the sign-in form: nobody approved in five minutes, or the question
# stood that long.
PairExpired = The sign-in from baylee.app ran out of time. Start it again on baylee.app.

# On the sign-in form: another program claimed the link's sign-in first,
# so baylee.app must not approve it.
PairClaimedElsewhere = Another program on this computer took the sign-in link before Baylee did. Do not approve it on baylee.app: cancel it there and start again.

# On the sign-in form: the sign-in ended at Baylee Central (cancelled on
# baylee.app, used, or out of time).
PairEnded = The sign-in from baylee.app has ended: it was cancelled there, used, or ran out of time. Start it again on baylee.app.

# On the sign-in form: Baylee Central refused to finish the sign-in.
PairRefused = Baylee Central refused the sign-in from baylee.app. Start it again on baylee.app.

# On the sign-in form: Baylee Central could not be reached.
PairUnavailable = Baylee Central cannot be reached, so the sign-in from baylee.app stopped. Try again in a moment.

# A sign-in link from baylee.app arrived while someone is signed in here.
PairSignedIn = Baylee is signed in already. Sign out first to sign in from baylee.app.

# Gateway row, beside its address, while it is being asked.
GatewayCheckingShort = checking…

# Gateway row: a gateway from before version checks.
GatewayVersionUnknown = version unknown

# Gateway row: a saved gateway that is down.
GatewayNotAnswering = not answering

# Gateway warning. `$gateway_version` is the gateway's protocol version, `$client_version` this client's.
# Arguments: gateway_version, client_version
GatewayProtocolMismatch = This gateway speaks protocol { $gateway_version } and this client speaks { $client_version }, so its games will not open here.

# Gateway warning. `$gateway_version` is the gateway's view version, `$client_version` this client's.
# Arguments: gateway_version, client_version
GatewayViewMismatch = This gateway's games send view version { $gateway_version } and this client reads { $client_version }, so they will not open here.

# Gateway warning: a gateway from before version checks.
GatewayOlder = This gateway is older than version checks. Whether its games open here shows only when one starts.

# Gateway warning: a saved gateway that is down.
GatewaySilent = This gateway is not answering right now.

GatewayDeckSubmissionUnavailable = This gateway cannot accept account decks. Choose another gateway or ask its operator to update it.
# Library and front-door interface.
WelcomeTitle = Your next game starts here.

# Library and front-door interface.
WelcomeNote = Build a deck. Find your table. Make it yours.

# Library and front-door interface.
OfflineBenefit = Try a game without an account. Offline decks stay on this device.

# Library and front-door interface.
HistoryHint = Every save is kept. Restoring creates a new version; later saves remain available.

# Library and front-door interface.
WorkingDiff = Changes from the latest saved version

# Special actions currently granted to this player.
GrantedActions = Granted actions

# Explicit life payment for one temporary action.
# Arguments: amount
GrantedLifeCost = Pay { $amount } life

# Bound recipient of an already granted prevention action.
# Arguments: recipient
GrantedRecipient = Recipient: { $recipient }

# One specific delayed life-loss obligation and its payment deadline.
# Arguments: amount
GrantedCancelLifeLoss = Cancel this pending { $amount } life loss before your next draw step

# Confirms one explicitly selected temporary action.
GrantedConfirm = Perform action

# Library and front-door interface.
RestoreVersion = Restore this version

# Library and front-door interface.
ConfirmRestore = Confirm restore

# Library and front-door interface.
RestoreWarning = This replaces your working deck, including unsaved edits. Saved versions remain available.

# Library and front-door interface.
CurrentVersion = Current

# Timestamp of the current save.
VersionSavedAt = Saved

# Historical timestamps describe when the next save replaced a version.
VersionSupersededAt = Replaced by next save

# Library and front-door interface.
# Arguments: version
VersionLabel = Version { $version }

# Library and front-door interface.
NoPastVersions = Your next save will appear here.
