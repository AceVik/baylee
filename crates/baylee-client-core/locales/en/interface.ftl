### One thing the interface says.
DeckAppearance = Deck appearance
DeckAppearanceOffline = Sign in to Central to choose a sleeve and playmat.
DeckAppearancePrivate = Save a deck in your Central library to choose its appearance.
DeckAppearanceSleeve = Card sleeve
DeckAppearanceMat = Playmat
# Arguments: rank
CosmeticRankReward = Rank reward · { $rank }
DeckAppearanceDefault = Standard design
DeckAppearanceNoItems = You have not collected a design for this slot yet.
DeckAppearanceApply = Apply to this deck
DeckAppearanceSaved = Saved for this deck
DeckAppearanceCurrent = Equipped on this deck
DeckAppearanceUnavailable = The selected design is unavailable.
DeckAppearanceRetry = Try again
DeckAppearanceChanged = The selection changed on another device. Reload the deck to continue.
DeckAppearanceFailed = Central could not load or save this selection.
DeckAppearancePrevious = Previous page
DeckAppearanceNext = Next page
DeckAppearanceNoDecks = Your private deck library is empty.
DeckAppearanceChooseDeck = Choose a deck

# Permanent Tower cosmetics, independently confirmed by Central.
EchoesRanking = Leaderboard
EchoesRankingLead = More victories, then fewer defeats or draws. Equal results share a rank. Only completed expeditions played under the same rules are compared.
# Arguments: date
EchoesRankingCohort = Rules published { $date }
EchoesRankingEchoes = Player echoes only
EchoesRankingHouse = With house opponents
EchoesRankingBest = Your personal best
EchoesRankingNoBest = Finish an expedition with eight victories or five defeats/draws to record a best in this board. Abandoned runs do not count.
EchoesRankingPublish = Publish my bests
EchoesRankingHide = Hide my bests
EchoesRankingPublic = Your public name and personal bests appear on the leaderboards.
EchoesRankingPrivate = Your bests are private. Publishing is optional.
EchoesRankingConsent = Publish your Central display name, public tag and best completed scores on the Tower leaderboards? You can hide them again at any time. This does not change echo participation or gameplay rewards.
EchoesRankingTop = Top 25 · shared ranks
EchoesRankingEmpty = No published completed expeditions in this board yet. Your next run could leave its first mark.
EchoesRankingYou = You · private
# Arguments: wins, defeats
EchoesRankingScore = Wins: { $wins } · Defeats/draws: { $defeats }
EchoesCollection = Tower medals
EchoesCollectionLead = Your victories leave a mark. These permanent medals grow from Bronze to Obsidian across expeditions. They never expire and give no gameplay advantage.
EchoesCollectionUnavailable = Your collection could not be refreshed. Previously confirmed progress stays visible; try again shortly.
EchoesBadgeVictories = Duel master
EchoesBadgeAscents = Crown conqueror
EchoesBadgeUnbroken = Immaculate
EchoesEarnVictories = Win verified duels in Tower Echoes. Every victory counts, even when the expedition later ends in defeat.
EchoesEarnAscents = Complete expeditions with eight victories. Each conquered crown counts once.
EchoesEarnUnbroken = Reach eight victories without a defeat or a draw in the same expedition.

# Army selected without targeting for amass.
# Arguments: count
NounArmiesToAmass =
    { $count ->
        [one] Army to amass
       *[other] Armies to amass
    }

# Optional replacement for entering, before any enters-the-battlefield triggers.
# Arguments: count, counter
EnterTappedForCounters = Enter tapped and get { $count } { $counter }?

# Order for interacting simultaneous entry replacements.
ChooseEntryOrder = Which permanent’s entry replacements will you apply first?

# Choice among applicable replacements of the same battlefield arrival.
ChooseEntryReplacement = Which entry replacement will you apply next?

# Dredge (CR 702.52a), asked at each card draw it could replace: the cards in the graveyard are the menu, naming none draws. The German is the keyword as the German printings name it ("Ausgraben").
ChooseDredge = Dredge a card instead of drawing? Choose one from your graveyard, or confirm without a selection to draw.

# Choice among the replacements that could modify one card draw (CR 616.1): dredge cards, Chains of Mephistopheles, Aladdin's Lamp, Ring of Ma'rûf.
ChooseDrawReplacement = Which replacement will you apply to this draw next?

# Choice between complete replacements of one life gain (CR 616.1).
ChooseLifeGainReplacement = Which replacement will you apply to this life gain?

# A vote (CR 701.38a): the menu is what this player may vote for, and the one chosen is their ballot. Every earlier ballot is told beside it (`VotesSoFar`).
CastYourVote = Cast your vote: choose one.

# The ballots cast so far in the vote in progress, after the question or the wait. `$ballots` is the list of `BallotFor` lines, joined by commas.
# Arguments: ballots
VotesSoFar = Votes so far: { $ballots }

# One ballot in `VotesSoFar`: `$voter` (a seat's name, or You) voted for `$choice`.
# Arguments: voter, choice
BallotFor = { $voter } for { $choice }

# Earlier APNAP choices held for a simultaneous action (CR 101.4b, CR 101.4d), shown beside the prompt or wait.
# Arguments: choices
ChoicesSoFar = Choices so far: { $choices }

# One held choice in `ChoicesSoFar`: `$player` chose `$object` to sacrifice.
# Arguments: player, object
ChoiceToSacrifice = { $player } to sacrifice { $object }

# One held choice in `ChoicesSoFar`: `$player` chose `$object` to discard.
# Arguments: player, object
ChoiceToDiscard = { $player } to discard { $object }

# One held choice in `ChoicesSoFar`: `$player` chose `$object` to destroy.
# Arguments: player, object
ChoiceToDestroy = { $player } to destroy { $object }

# One held choice in `ChoicesSoFar`: `$player` chose `$object` to return to hand.
# Arguments: player, object
ChoiceToReturn = { $player } to return { $object }

# Full sacrifice needed before the announced card can enter the battlefield.
# Arguments: count
SacrificeToEnter =
    { $count ->
        [one] Sacrifice { $count } eligible permanent so this card can enter?
       *[other] Sacrifice { $count } eligible permanents so this card can enter?
    }

# Number of permanents to sacrifice as an object enters.
# Arguments: min, max
ChooseSacrificeCount = How many permanents will you sacrifice? ({ $min }–{ $max })

# Number of energy counters to pay; choosing zero declines.
# Arguments: min, max, count
ChooseEnergyPayment =
    Pay energy ({ $min }–{ $max }); up to { $count } { $count ->
        [one] tapped permanent
       *[other] tapped permanents
    } can receive counters

# One of the permanents actually tapped by this instruction.
# Arguments: count
NounTappedForCounters =
    { $count ->
        [one] tapped permanent to receive a counter
       *[other] tapped permanents to receive a counter
    }

# A resolving effect asks which kind of counter to move.
ChooseCounterKind = Choose a counter kind

# One stun counter.
# Arguments: count
LogCountersStun =
    { $count ->
        [one] stun counter
       *[other] stun counters
    }

# One finality counter.
# Arguments: count
LogCountersFinality =
    { $count ->
        [one] finality counter
       *[other] finality counters
    }

# The pill under a two-faced card's preview: hold Shift to turn it over.
PreviewTurn = Turn over

# The same pill for a flip or an Aftermath card: hold Shift to rotate it to
# its other half.
PreviewRotate = Other half

# Deck-construction choice for this physical copy.
SpiresCircles = Circle two colors for this copy

# A missing required deck choice.
SpiresNeedsCircles = Cryptic Spires needs two circled colors. Choose them in the printing picker.

# A circled pair outside the commanders' identity.
SpiresOutsideIdentity = Cryptic Spires’ circled colors exceed the commander’s color identity.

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

# The builder's and the deck list's button that opens the import dialog.
ImportDeck = Import

# The builder's button that opens the export dialog.
ExportDeck = Export

# Heading of the import dialog.
ImportTitle = Import a deck

# Heading of the export dialog.
ExportTitle = Export this deck

# Puts the clipboard's text into the import box.
PasteFromClipboard = Paste

# Empties the import box.
ImportClear = Clear

# Takes the read deck into the builder.
ImportTake = Import deck

# Closes the import or export dialog.
TransferClose = Close

# Copies the export to the clipboard.
CopyToClipboard = Copy

# Saves the export as a file.
SaveToFile = Save file

# What the import box shows while empty.
ImportBoxEmpty = Nothing pasted yet

# Baylee's own text format, as the format chooser names it.
FormatBaylee = Baylee text

# The name an imported deck gets when its file names none.
ImportedDeckName = Imported deck

# The import dialog's instructions before anything is pasted.
ImportHowTo = Copy a deck list, a Baylee, JSON or YAML export, or a Moxfield export (More → Export → Copy for Moxfield), then paste it here with Paste or Ctrl/Cmd+V. The format is recognised by itself.

# A paste read as a deck. `$format` the format, `$count` rows, `$copies` cards.
# Arguments: format, count, copies
ImportReadAs = Read as { $format }. Rows: { $count } · Cards: { $copies }

# Warns that importing replaces what is in the builder.
ImportReplaces = Importing replaces the deck in the builder with a new, unsaved deck. The saved deck stays as it is.

# A pasted Moxfield deck link. `$site` is the site's name.
# Arguments: site
ImportMoxfieldLink = That is a link to a deck on { $site }, which Baylee cannot read directly. Open the deck on { $site } → More → Export → Copy for Moxfield, then paste it here.

# A link to a site with an API this build does not fetch yet. `$site` the site.
# Arguments: site
ImportNotFetched = Decks linked from { $site } cannot be fetched by this version yet. Export the deck there as text and paste it here.

# A link to a site no source knows. `$host` the host.
# Arguments: host
ImportUnknownLink = Baylee cannot read decks from { $host }. Export the deck there as a text list and paste the list here.

# A deck taken. `$count` rows, `$copies` cards, `$format` the format.
# Arguments: count, copies, format
ImportTook = Imported from { $format }. Rows: { $count } · Cards: { $copies }

# The pool has not arrived, so names are not resolved yet.
ImportWaitingForPool = Waiting for the card pool to check the names…

# Cards the pool does not have. `$count` how many.
# Arguments: count
ImportUnknownCards = Not in this gateway's card pool: { $count }. Remove them before saving:

# Lines that were not rows. `$count` how many.
# Arguments: count
ImportSkipped = Lines that are not deck rows: { $count }

# One such line. `$line` its number, `$text` its text.
# Arguments: line, text
ImportSkippedLine = {"  "}line { $line }: { $text }

# Maybeboard rows, not kept. `$count` how many.
# Arguments: count
ImportMaybeNotKept = Maybeboard rows not kept, as Baylee stores no maybeboard: { $count }

# A commander the rules will not seat. `$card` its name.
# Arguments: card
ImportNotALeader = { $card } cannot lead a deck, so it is not marked as commander.

# The file named no deck. `$deck` the name given.
# Arguments: deck
ImportNamedForYou = The file names no deck, so it is called “{ $deck }”.

# Rows with no printing. `$count` how many.
# Arguments: count
ImportDefaultPrinting = Rows without a printing play the default printing: { $count }

# Rows with no language. `$count` how many.
# Arguments: count
ImportDefaultLanguage = Rows without a language are English: { $count }

# A hundred-card main deck without a commander.
ImportNoCommander = The file names no commander. For a Commander deck, set one in the deck list's card menu.

# More entries than the list shows. `$count` how many more.
# Arguments: count
AndMore = {"  "}and { $count } more

# A paste over the document limit.
ImportTooLarge = That text is too large for a deck: at most 256 KiB.

# A document with too many rows. `$count` how many.
# Arguments: count
ImportTooManyRows = A deck file holds at most 1000 rows; this one holds { $count }.

# Nothing but blank lines and comments.
ImportNothing = No recognized deck list format.

# Not one line was a row. `$line` the first line's number, `$text` its text.
# Arguments: line, text
ImportUnreadable = No deck rows found. Line { $line } reads: { $text }

# JSON or YAML that did not parse. `$error` the parser's words.
# Arguments: error
ImportSyntax = The file could not be read: { $error }

# A document version this build does not read. `$version` the version.
# Arguments: version
ImportVersion = This is a deck document of version { $version }; this build reads version 1. Update Baylee to import it.

# A deck name that is too long or holds a line break.
ImportDeckName = The deck's name is too long or holds a line break.

# One card refused. `$position` its position, `$reason` why.
# Arguments: position, reason
ImportCardRefused = Card { $position } cannot be imported: { $reason }

# Why: no name.
ImportCardName = it has no name.

# Why: a bad count.
ImportCardCount = its count must be from 1 to 1000000.

# Why: a long note.
ImportCardNote = its note is longer than 500 characters.

# Why: a field a stored row could not say back.
ImportCardUnstorable = its name or printing cannot be stored as written.

# The export says everything.
ExportComplete = This format keeps everything about the deck.

# The export leaves things out. `$format` the format.
# Arguments: format
ExportLeavesOut = { $format } cannot say everything; left out:

# Loss: the deck's name.
LossName = the deck's name

# Loss: languages. `$count` rows.
# Arguments: count
LossLang = languages, rows: { $count }

# Loss: printing ids. `$count` rows.
# Arguments: count
LossScryfallId = exact printing ids, rows: { $count }

# Loss: notes. `$count` rows.
# Arguments: count
LossNote = notes, rows: { $count }

# Loss: a finish written as non-foil. `$count` rows.
# Arguments: count
LossFinish = holographic, glitter and galaxy finishes, written as non-foil, rows: { $count }

# Loss: collector numbers without a set. `$count` rows.
# Arguments: count
LossCollectorNumber = collector numbers without a set, rows: { $count }

# Loss: the maybeboard. `$count` rows.
# Arguments: count
LossMaybeboard = the maybeboard, rows: { $count }

# The export is on the clipboard.
ExportCopied = Copied to the clipboard.

# The clipboard refused.
ExportCopyFailed = The clipboard could not be written. Save it as a file instead.

# Saved. `$path` the path.
# Arguments: path
ExportSavedTo = Saved as { $path }

# Handed to the browser. `$file` the file name.
# Arguments: file
ExportDownloaded = Downloading { $file }

# Not saved. `$error` the system's words.
# Arguments: error
ExportSaveFailed = Could not save the file: { $error }

# The import dialog's keys.
ImportKeys = Ctrl/Cmd+V pastes · Enter imports · Esc closes

# The import dialog's keys while its search has the caret.
ImportSearchKeys = Enter takes the first card · Esc back to the list

# The rows of an import were added to the deck in the builder. `$count` rows,
# `$copies` cards, `$deck` that deck's name.
# Arguments: count, copies, deck
ImportAdded = Added to “{ $deck }”. Rows: { $count } · Cards: { $copies }

# Names the player chose to leave out of an imported deck. `$count` how many.
# Arguments: count
ImportLeftOut = Left out, not in this gateway's card pool: { $count }

# Heading of the import dialog once the deck is in the builder.
ImportDone = Deck imported

# Starts the import dialog over, for another deck.
ImportAnother = Import another

# Shows or hides the text as it was pasted.
ImportRawText = Pasted text

# Tooltip of that button.
ImportRawTextTip = Show the text exactly as it was pasted

# Label of the deck-name box in the import dialog.
ImportDeckNameLabel = DECK NAME

# The import's row filter: every row. `$count` how many.
# Arguments: count
ImportShowAll = All { $count }

# The import's row filter: names the pool does not know. `$count` how many.
# Arguments: count
ImportShowUnknown = Unknown { $count }

# The import's row filter: cards the engine does not play yet. `$count` how many.
# Arguments: count
ImportShowStubs = Placeholders { $count }

# Tooltip of the placeholder filter.
ImportShowStubsTip = Cards Baylee cannot play as printed yet

# Placeholder of the import's card search.
ImportSearchHint = Add a card: name, type, text…

# Placeholder of the import's card search while a name is replaced.
ImportReplaceHint = Search for the card that was meant…

# Above the search results while a name is replaced. `$name` the name as written.
# Arguments: name
ImportReplacing = Replacing “{ $name }”: pick the card that was meant.

# Above the search results while a card is added.
ImportAdding = Pick a card to add it to the list.

# Leaves the import's search and shows the list again.
ImportBackToList = Back to the list

# The import's lists, as headings. `$count` cards in the list.
# Arguments: count
ImportZoneCommander = COMMANDER · { $count }

# Arguments: count
ImportZoneMain = MAIN DECK · { $count }

# Arguments: count
ImportZoneSide = SIDEBOARD · { $count }

# Arguments: count
ImportZoneMaybe = MAYBEBOARD · { $count } · not imported

# Under an import row whose name the pool does not know.
ImportUnknownCard = Not in the card pool

# Offers the near spelling of an unknown name. `$name` the card.
# Arguments: name
ImportDidYouMean = Did you mean { $name }?

# Tooltip: answers an unknown name with the offered card.
ImportTakeGuess = Use this card

# Opens the search to replace an unknown name.
ImportReplace = Replace with another card

# Tooltips of an import row's buttons.
ImportRowRemove = Remove from the import

ImportRowToSide = Move to the sideboard

ImportRowToMain = Move to the main deck

ImportRowLead = Make commander

ImportRowUnlead = No longer commander

# Tooltips of a search result's buttons in the import dialog.
ImportAddMain = Add to the main deck

ImportAddSide = Add to the sideboard

# Copies of a found card the import list already holds. `$count` how many.
# Arguments: count
ImportInList = { $count } in the list

# The import's search found nothing.
ImportNoResults = No card matches.

# No pool card is spelled like the unknown name.
ImportNoNear = No similar name found. Type to search.

# The import's filter shows no row.
ImportNoneUnknown = Every name is in the card pool.

ImportNoneStubs = Every card here is playable.

# Every row of the import was removed.
ImportListEmpty = The list is empty. Add a card with the search, or paste a deck.

# The import button. `$count` cards it takes.
# Arguments: count
ImportTakeCount =
    { $count ->
        [one] Import { $count } card
       *[other] Import { $count } cards
    }

# Undoes every change to the import list.
ImportReset = Reset

# Tooltip of that button.
ImportResetTip = Undo every change to this list

# The import's two ways to take a deck.
ImportAsNew = As a new deck

ImportIntoDeck = Add to this deck

# Tooltip of the second.
ImportIntoDeckTip = The cards are added to the deck in the builder. Its name, format and commander stay.

# What the import dialog reads, in its empty state.
ImportFormats = Text list · Baylee · JSON · YAML · Moxfield

# A deck file can be dropped onto the import dialog.
ImportDropHint = Or drop a deck file onto the window.

# A file dropped onto the import dialog that is no text (a picture, an archive).
ImportNotText = That file is not text. Baylee reads a deck from a text list or a JSON or YAML export.

# The question before an import that loses something.
ImportAskTitle = Import this deck?

# Arguments: count
ImportAskUnknown =
    { $count ->
        [one] { $count } name is not in the card pool and is left out of the deck.
       *[other] { $count } names are not in the card pool and are left out of the deck.
    }

ImportAskUnsaved = The deck in the builder has unsaved changes. They are lost when the new deck replaces it.

# Why the import's Reset is off.
ImportResetNothing = Nothing has been changed yet.

# Why the import button is off: no row of the list would be taken.
ImportNothingToTake = No card of this list can be imported.

# Stands in the deck-name box's place while the rows are added to the deck in
# the builder. `$deck` that deck's name.
# Arguments: deck
ImportAddingTo = Adding to “{ $deck }”

# Tooltip of the import's Paste button while a list is open: it is replaced.
ImportPasteOver = Read the clipboard again; it replaces this list.

# Tooltip of the import's Clear button.
ImportClearTip = Empty the dialog and start over.

# The export dialog's keys.
ExportKeys = ← → format · Ctrl/Cmd+C copies · Ctrl/Cmd+S saves · Esc closes

# Arguments: name
DeleteDeckQuestion = Delete “{ $name }”?

# Destructive deck confirmation.
# Arguments: name
ClearDeckQuestion = Empty “{ $name }”?

# Destructive deck confirmation.
DestructiveHint = Please confirm. Clearing removes the main deck and sideboard; deleting removes the saved deck.

# Commander controls in the deck overview.
CommanderSection = Commanders

# Commander selection.
ChooseCommander = Choose / replace

# Partner selection.
ChoosePartner = + Partner

# Return from selecting a leader to normal card browsing.
DoneChoosing = Back to all cards

# Roles and deck cards are distinct.
CommanderHint = Choose a leader here. Removing the role keeps the card in your deck.

# A partner must match the selected commander's rules.
PartnerHint = Only compatible partners are shown. Some commanders cannot have a partner.

# Show or hide detailed deck statistics.
DeckStatistics = Statistics

# Hub navigation.
HubPlay = Play

# Hub navigation.
HubDecks = My collection

# Hub navigation.
# The deck selected for the next game
SelectedDeck = Your next game

# Choose a deck
ChooseDeck = Choose a deck

# Hub navigation.
CreateTable = Create table

# Concise button label for creating a table (paired with a + icon).
CreateTableShort = Table

# Hub navigation.
# Arguments: count
PlayerCount = { $count } players

# Hub navigation.
NoOwnDecks = Start with a house deck or build your own.

# Empty collection heading.
FirstDeck = Your first deck

# Empty table listing heading.
EmptyTablesTitle = A place for your next game

# A new player needs a deck before hosting a game.
ChooseDeckToBegin = Open a table and choose your deck in the room. Friends can join through the table search.

# A table search returned no rows.
NoMatches = No matching tables

# Clear a table search to see the unfiltered listing.
ClearTableSearch = Show all tables

# Hub navigation.
CollectionHint = Your decks, your ideas. Every saved change stays in your history.

# Gateway selection.
ChooseGateway = Choose your gateway

# Gateway selection.
GatewayHint = Where your account, decks and tables live.

# Gateway selection.
ChooseGatewayFirst = Select a gateway to sign in or register.

# Gateway selection.
GatewayAddress = GATEWAY ADDRESS

# Gateway selection.
SaveGateway = Add

# Gateway selection.
GatewayUrlInvalid = Enter an http:// or https:// address without credentials, query parameters or a fragment.

# The front door's gear, pointed at: what is behind it.
LanguageAndSettings = Language and settings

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

# Server display-name rules, displayed before a registration is
# submitted, and what the display name is for: the username is private.
AccountNameHint = Others see it as Name#tag. 3–16 characters: A–Z, 0–9, _ or -, a letter or number at each end.

# Password registration guidance.
AccountPasswordHint = At least 8 characters, not a common password, and neither of your names.

# A rejected password during registration.
AccountPasswordInvalid = Choose a password with 8–256 characters, different from your username and display name, and not a common password.

# A library reply was not a valid response.
LibraryReadFailed = The library response could not be read. Please try again.
GatewayDeckSubmissionUnavailable = This gateway cannot accept account decks. Choose another gateway or ask its operator to update it.
DeckMigrateOpen = Import saved decks
DeckMigrateDevice = From this device
DeckMigrateGateway = From the selected gateway
DeckMigrateHelp = Copied to Central. The originals remain available.
# Arguments: scanned, imported
DeckMigrateProgress = Checked { $scanned } · Imported { $imported }
DeckMigrateFailed = Import paused. Check the source and connection, then retry. Saved decks stay in your collection.
DeckMigrateDone = Import complete

# Library and front-door interface.
WelcomeTitle = Your next game starts here.

# Library and front-door interface.
WelcomeNote = Build a deck. Find your table. Make it yours.

# Library and front-door interface.
OfflineBenefit = Try a game without an account. Offline decks stay on this device.

# Library and front-door interface.
LobbyGuide = Choose your deck, then join or open a table.

# Library and front-door interface.
DeckHistory = History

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

# Compact printing-picker control.
ChoosePrintShort = Art

# Timestamp of the current save.
VersionSavedAt = Saved

# Historical timestamps describe when the next save replaced a version.
VersionSupersededAt = Replaced by next save

# Library and front-door interface.
# Arguments: version
VersionLabel = Version { $version }

# Library and front-door interface.
LibraryEmpty = No decks published yet. You can still build your own.

# Library and front-door interface.
NoPastVersions = Your next save will appear here.

# Library and front-door interface.
LibraryLoading = Loading your library…

# Library and front-door interface.
LibraryRetry = Try again

# Library and front-door interface.
LibraryBack = Back

# Library and front-door interface.
LibraryMain = Main deck

# Library and front-door interface.
LibrarySide = Sideboard

# Library and front-door interface.
LibraryCommanders = Commanders

# Library and front-door interface.
NoChanges = No changes in this section.

# Library and front-door interface.
# Arguments: count, sideboard
LibraryCounts =
    { $count ->
        [one] { $count } card · { $sideboard } sideboard
       *[other] { $count } cards · { $sideboard } sideboard
    }

# Library and front-door interface.
# Arguments: count, tables
LobbyCounts =
    { $count } { $count ->
        [one] deck
       *[other] decks
    } · { $tables } { $tables ->
        [one] matching table
       *[other] matching tables
    }

# Library and front-door interface.
Composition = Deck overview

# Library and front-door interface.
UniqueCards = Unique cards

# Library and front-door interface.
AverageMana = Avg. mana · nonlands

# Library and front-door interface.
LandShare = Land share

# Library and front-door interface.
OpeningLand = Land in opening seven

# Library and front-door interface.
ConfirmDeleteDeck = Delete permanently?

# The product's name. Not translated, and here so that the one place it
# is written stays one place.
AppName = Baylee

# Caption over the username field.
Username = USERNAME

# Caption over the name field, when registering.
DisplayName = DISPLAY NAME

# Caption over the password field.
Password = PASSWORD

# Caption of the second password box, when an account is created.
PasswordAgain = REPEAT PASSWORD

# The account form's submit, in both of its modes: the tab above it
# already says which.
Continue = Continue

# The button that signs in.
SignIn = Sign in

# The button that registers.
CreateAccount = Create account

# Swaps the form to registering.
WantAnAccount = Create an account

# Swaps the form back to signing in.
HaveAnAccount = I already have an account

# Opens the lobby with no account and no gateway.
PlayOffline = Play offline

# The status line while offline play is on.
PlayingOffline = Offline: your decks and a table of house AI

# Opens the settings screen.
Settings = Settings

# The music's switch while the music plays (#296); pressed, it stops.
MusicPlaying = Music

# The music's switch while the music is silent; pressed, it plays.
MusicSilent = Music off

# The button that changes the interface language.
Language = Language

# The heading over the graphics knobs.
Graphics = Graphics

# The preset row: one name for every knob below it.
GraphicsPreset = Quality

# A preset, and the lowest ambient-effects level.
QualityLow = Low

# A preset, and the middle ambient-effects level.
QualityMedium = Medium

# A preset, and the highest ambient-effects level.
QualityHigh = High

# The highest preset.
QualityUltra = Ultra

# The preset once a knob was moved by hand.
QualityCustom = Custom

# Edge smoothing on the table.
AntiAliasing = Edge smoothing

# Whether frames wait for the display.
VSync = VSync

# Vertical sync that lets a late frame through.
VSyncAdaptive = adaptive

# The most frames per second with the window in front.
FrameLimit = Frame limit

# No frame limit.
Unlimited = unlimited

# The most frames per second behind other windows and on an idle
# front door.
BackgroundFrames = In the background

# Graphics: how many frames a table at rest draws.
RowRestLimit = Frame rate at rest

# How much the ambient surfaces (the front door's world, the cloth,
# the sky) move and how finely.
AmbientEffects = Ambient effects

# The heading over the volume knobs.
Audio = Volume

# Every sound and the music together.
MasterVolume = Overall

# The game's sounds, not the music.
EffectsVolume = Game sounds

# Silence while another window has the focus.
MuteInBackground = Silent in the background
MuteAllAudio = Mute all audio
HelpMuteAllAudio = Silence music and sound effects while keeping their volume levels

# A newer release is downloaded, verified and waiting. `$version` its version.
# Arguments: version
UpdateReady = Update { $version } ready – installs when you quit

# A newer release exists and will not install itself. `$version` its version.
# Arguments: version
UpdateAvailable = Update { $version } available – download it here

# Shown once, at the first start after an update. `$version` the version.
# Arguments: version
UpdatedTo = Updated to { $version }

# Why an update is only a link: the player switched installing off.
UpdateWhyOff = Automatic updates are off in the settings.

# Why: a development build.
UpdateWhyDev = This is a development build: it checks, and never installs by itself.

# Why: the folder it runs from cannot be written by this user.
UpdateWhyFolder = Baylee cannot write to its own folder, so it cannot replace itself.

# Why: macOS runs the app from a read-only copy (App Translocation)
# and would not say where the original is.
UpdateWhyMoveApp = macOS runs Baylee from a read-only copy. Move it to Applications and it can update itself.

# Why, exactly: the folder of the installation cannot be written by
# this user. `$folder` the folder, `$error` what the system answered.
# Arguments: folder, error
UpdateWhyReadOnly = Baylee installs no updates here: it may not write to { $folder } ({ $error }). Move it to your Applications folder and it can.

# Settings: macOS runs the app from a read-only copy, and updates
# install anyway.
UpdateTranslocated = macOS runs Baylee from a read-only copy, because it still lies where it was unpacked. Updates install anyway; moved to Applications, it starts without the detour.

# The button: copy the app into `~/Applications` and start it there.
UpdateMoveHome = Move to my Applications folder

# The button: copy the app into `/Applications`, for every user.
UpdateMoveSystem = Move to Applications for all users

# Under the buttons: what moving does.
UpdateMoveWhat = Copies Baylee there, starts the copy and closes this one. The old copy is deleted only if you say so.

# Moving failed. `$error` why.
# Arguments: error
UpdateMoveFailed = Baylee could not be moved: { $error }

# The first start after a move. `$path` where it runs now.
# Arguments: path
UpdateMoved = Baylee now runs from { $path }.

# Under it. `$path` the old copy.
# Arguments: path
UpdateOldCopy = The old copy is still at { $path }.

# Moves the old copy to the Trash.
UpdateTrashOld = Move old copy to Trash

# Keeps the old copy, and stops asking.
UpdateKeepOld = Keep it

# The Trash refused. `$error` why.
# Arguments: error
UpdateTrashFailed = It could not be moved to the Trash ({ $error }); drag it there yourself if you like.

# Why: the download's signature or checksum did not verify.
UpdateWhyNotVerified = The download could not be verified as ours, so it was not installed.

# Why: the player cancelled the download.
UpdateWhyCancelled = You cancelled this download.

# Why: anything else (no archive for this system, no signature, a
# failed download or install).
UpdateWhyOther = This update cannot be installed automatically.

# Opens the release page.
ReleaseNotes = Release notes

# The ready update's offer, under its title (beta.6): a restart
# installs it and comes back to where the player is; else it installs
# when the player quits.
UpdateRestartOffer = Restart now and carry on right where you are – or later: it installs when you quit.

# The ready update's button: restart into it now.
UpdateRestartNow = Restart to update

# The ready update's other button: hide for this session, install when quitting.
UpdateLater = Install on quit

# The ready update's third button: keep staged, skip installing on this exit.
UpdateRemindLater = Remind me later

# The restart could not be started. `$error` what the system said.
# Arguments: error
UpdateRestartFailed = Could not restart: { $error }

# After a restart, the place could not be taken up again.
ResumeFailed = Could not continue where you left off – started fresh.

# After a restart, the house game rebuilt from its record is not the
# game that was left (its hash differs), so it is not played on.
ResumeGameDiffers = The game could not be rebuilt exactly as it was, so it was not resumed.

# After a restart, back in a hosted game whose chair the house played
# meanwhile (the reconnect window had run out).
ResumeHousePlayed = Back at your table – the house played for you while you restarted.

# After a restart, back in a hosted game whose chair the house held.
ResumeSeatHeld = Back at your table – your seat was held while you restarted.

# Settings: the per-device switch for asking GitHub.
UpdateAutoCheck = Check for updates automatically

# Under it: what that costs in privacy (`docs/privacy.md`).
UpdateAutoCheckWhy = Asks GitHub at start and every six hours. GitHub sees your IP address and this version. Off: no request at all.

# Settings: the per-device switch for installing.
UpdateAutoInstall = Update automatically

# Under it.
UpdateAutoInstallWhy = Downloads a signed update and installs it when you quit.

# Settings: asks now.
UpdateCheckNow = Check for updates

# While a check runs.
UpdateChecking = Checking…

# A check found nothing newer.
UpdateUpToDate = Baylee is up to date.

# A check that could not ask (offline, rate limited).
UpdateCheckFailed = Could not check for updates.

# The update card's title while an update downloads, verifies or
# unpacks, or after its download failed. `$version` its version.
# Arguments: version
UpdateCardTitle = Update { $version }

# The update card's title once the update is downloaded, verified and
# waiting to be installed.
# Arguments: version
UpdateCardReady = Update { $version } is ready

# The update card's title for an update that does not install itself.
# Arguments: version
UpdateCardAvailable = Update { $version } available

# Above the card's bar: the update's archive is arriving.
UpdateDownloading = Downloading…

# Above the full bar: its checksum and signature are being checked.
UpdateVerifying = Verifying…

# Above the full bar: it is being unpacked beside the installation.
UpdateUnpacking = Unpacking…

# Under the bar: how much has arrived of how much. `$received` a number,
# `$total` a number and its unit ("150 MB").
# Arguments: received, total
UpdateBytesOf = { $received } of { $total }

# Beside the stage, above the bar: how much has arrived, `$percent`
# whole percent.
# Arguments: percent
UpdatePercent = { $percent }%

# Under the bar: the time left, under a minute. `$count` seconds, in
# steps of five; "s" is the unit, so it has no plural.
# Arguments: count
UpdateLeftSeconds = about { $count } s left

# Under the bar: the time left, in whole minutes ("min", no plural).
# Arguments: count
UpdateLeftMinutes = about { $count } min left

# Under the bar: hardly any time left.
UpdateLeftMoment = a few seconds left

# Under the bar: an hour or more left.
UpdateLeftHours = more than an hour left

# Under the full bar while it verifies. `$size` a number and its unit.
# Arguments: size
UpdateDownloaded = { $size } downloaded

# Under the full bar while it unpacks.
UpdateSignatureVerified = Signature verified

# The table menu's line and the settings' status while the update
# downloads. `$version` its version.
# Arguments: version
UpdateDownloadingLine = Downloading update { $version }

# The same while it verifies.
# Arguments: version
UpdateVerifyingLine = Verifying update { $version }…

# The same while it unpacks.
# Arguments: version
UpdateUnpackingLine = Unpacking update { $version }…

# The table menu's line and the settings' status after the download
# failed. `$version` its version.
# Arguments: version
UpdateFailedLine = Update { $version } did not download – tried again at the next check

# The update card's line after the download failed. `$error` what went
# wrong, as the system said it.
# Arguments: error
UpdateFailedWhy = The download stopped ({ $error }). Baylee tries again at the next check.

# The failed card's button: check, and download, again now.
UpdateTryAgain = Try again

# Settings: the per-device switch for parallel connections while updating.
UpdateParallel = Parallel downloads

# Under it.
UpdateParallelWhy = Splits large updates across multiple connections for faster downloads. Off: single connection.

# Step indicator: downloading the archive.
UpdateStepDownload = Download

# Step indicator: verifying checksum and signature.
UpdateStepVerify = Verify

# Step indicator: unpacking the archive.
UpdateStepUnpack = Unpack

# Step indicator: staged and ready to install.
UpdateStepReady = Ready

# Above the bar while paused.
UpdatePaused = Paused

# Table menu and settings status while paused. `$version` its version.
# Arguments: version
UpdatePausedLine = Update { $version } paused

# Downloading card: pause the download, keeping what arrived.
UpdatePause = Pause

# Paused card: continue where the download stopped.
UpdateResume = Resume

# Downloading or paused card: stop and discard partial download.
UpdateCancel = Cancel

# Cancelled card: start downloading again.
UpdateDownloadAgain = Download

# Fold header: release notes.
UpdateWhatsNew = What's new

# Fold header: technical details.
UpdateDetails = Details

# Failed card: copy diagnostic details to clipboard.
UpdateCopyDetails = Copy details

# Failed card: confirmation once copied.
UpdateCopied = Copied

# Failed card: disk space pre-flight check refused.
# Arguments: need, free
UpdateNoSpace = Not enough free space to install this update ({ $need } needed, { $free } free).

# Failed card hint: network issue.
UpdateHintNetwork = Check your connection; Baylee resumes where it stopped.

# Failed card hint: server error.
UpdateHintServer = The download server returned an error; trying again shortly usually helps.

# Under the speed graph: average rate.
# Arguments: rate
UpdateStatAverage = avg { $rate }

# Under the speed graph: peak rate.
# Arguments: rate
UpdateStatPeak = peak { $rate }

# Under the speed graph: parallel connections count.
# Arguments: count
UpdateStatStreams =
    { $count ->
        [one] { $count } connection
       *[other] { $count } connections
    }

# Under the speed graph: resumed bytes already on disk.
# Arguments: size
UpdateStatResumed = resumed at { $size }

# Beside the speed graph while retrying a failed connection.
# Arguments: why, secs, attempt, of
UpdateRetrying = Connection trouble ({ $why }) – retrying in { $secs } s, attempt { $attempt } of { $of }

# Duration under a minute.
# Arguments: secs
UpdateTookSeconds = { $secs } s

# Duration of a minute or more.
# Arguments: mins, secs
UpdateTookMinutes = { $mins } min { $secs } s

# Relative time under a minute.
UpdateAgoNow = just now

# Relative time in minutes.
# Arguments: count
UpdateAgoMinutes = { $count } min ago

# Relative time in hours.
# Arguments: count
UpdateAgoHours = { $count } h ago

# Relative time in days.
# Arguments: count
UpdateAgoDays =
    { $count ->
        [one] { $count } day ago
       *[other] { $count } days ago
    }

# Settings status: when the last update check finished.
# Arguments: when
UpdateLastChecked = Last checked { $when }

# Details fold: version transition.
# Arguments: from, to
UpdateDetailVersion = Version: { $from } → { $to }

# Details fold: target triple.
# Arguments: target
UpdateDetailTarget = Target: { $target }

# Details fold: archive size.
# Arguments: size
UpdateDetailSize = Size: { $size }

# Details fold: release publication date.
# Arguments: date
UpdateDetailPublished = Published: { $date }

# Details fold: signature verified badge.
UpdateDetailVerified = Signature verified (Ed25519 + SHA-256)

# Details fold: transfer timing and speed summary.
# Arguments: elapsed, avg, peak
UpdateDetailTook = Transfer: { $elapsed } · avg { $avg } · peak { $peak }

# Details fold: connection retry count.
# Arguments: count
UpdateDetailRetries =
    { $count ->
        [one] { $count } retry
       *[other] { $count } retries
    }

# Leaves the account.
SignOut = Sign out

# Opens the confirmation that deletes the account (#292), on the
# settings screen.
DeleteAccount = Delete account

# Asked before an account is deleted. `$account` is its name.
# Arguments: account
DeleteAccountQuestion = Delete the account { $account }?

# Under that question, for an account with a password.
DeleteAccountHint = The account, its decks and its settings leave this gateway for good, and every device signed in to it is signed out. Type your password to confirm.

# The same, for a guest, which has no password to type.
DeleteGuestHint = The guest, its decks and its settings leave this gateway for good.

# The confirmation's button that deletes.
DeleteAccountConfirm = Delete for good

# The confirmation was sent with no password typed.
DeleteAccountNeedsPassword = your password, please

# The account is gone.
AccountDeleted = account deleted

# Heading over the account's decks.
YourDecks = Your decks

# Opens the builder on a new deck.
NewDeck = New deck

# Concise button label for creating a new deck (paired with a + icon).
NewDeckShort = Deck

# Saves the acceptance file's starter deck.
AddStarterDeck = Add the starter deck

# Shown in place of an empty deck list.
NoDecksYet = no decks yet — add the starter deck

# Opens a saved deck in the builder.
Edit = Edit

# Throws a saved deck away.
Delete = Delete

# Heading over the tables.
Tables = Tables

# Caption over the table search box.
Search = SEARCH

# Inside the lobby's table search box while it is empty.
SearchTables = Table or host…

# Inside the deck builder's search box while it is empty.
#
# Three words and not a syntax lesson: the box takes the whole query
# language, and the gear beside it is where that is taught. What a
# placeholder can honestly say is where a bare word looks — which here
# is one field wider than the zone browser's, because a pool row has
# the card's rules text and a projected object does not.
SearchCards = Name, type, text…

# Runs the search.
DoSearch = Search

# Re-reads decks and tables.
Refresh = Refresh

# The one-tap game against the house AI.
PlayTheHouse = Play the house

# Localized name for an unnamed house-controlled chair. Named AI seats
# retain their roster name so the HUD, prompts and stack agree.
SeatHouse = House AI

# Caption over the room password box.
RoomPassword = ROOM PASSWORD

# Before the row of table sizes.
OpenATableFor = Open a table for

# Shown in place of an empty table list.
NoTablesOpen = The tables are quiet for now. Open yours and invite someone to play.

# Empty offline play area: only the local house AI is available.
OfflineReadyToPlay = Your deck is ready. Play the house AI now, or create a table to choose its seats and teams.

# The gateway stopped answering: the feed closed or a request found
# nobody there. Stays until it answers again.
GatewayUnreachable = The gateway is not answering. Trying again…

# The gateway answered again after [`Phrase::GatewayUnreachable`].
GatewayBack = The gateway is back.

# The listing said no agent is there: no room can open or start.
NoNewGames = No new games can start right now — the server may be updating. Games already running go on.

# Shown when a search matched nothing. `$query` is what was searched for.
# Arguments: query
NoTableMatches = No table matches “{ $query }”

# Shown when active filter chips hide every table.
NoTableMatchesFilters = No table matches these filters

# Clears the table list's active filter chips from its empty state.
PlayClearFilters = Clear filters

# Sits down at a table.
Join = Join

# Says this player is ready.
Ready = Ready

# Takes that back.
NotReady = Not ready

# The host's go.
Start = Start

# Gives up a chair.
Leave = Leave

# Puts the selected deck in a chair.
UseMyDeck = use my deck

# Hands the room to the player in a chair.
MakeHost = make host

# Takes a named chair.
SitHere = sit here

# Turns a chair over to the AI.
SeatToAi = → AI

# Turns it back into a chair for a person.
SeatToOpen = → open

# Seats a language model in an open chair (`docs/llm-seat.md`).
SeatToLlm = → language model

# What a language-model chair plays. `$model` the model's label and id, `$effort` the effort.
# Arguments: model, effort
RoomLlmPlays = Language model: { $model }, effort { $effort }

# The effort a model picks itself.
RoomLlmEffortOwn = the model's own

# Under a model that takes no named effort.
RoomLlmNoEfforts = This model takes no effort this build can name.

# Takes the language model out of the chair.
RoomLlmRemove = Remove the model

# Before the chair's bridge has said anything.
RoomLlmStarting = Its bridge takes the chair once the room lists it open.

# An open chair's entry for a model the gateway runs.
HostedEntry = Hosted model

# The hosted-model sheet's title.
# Arguments: seat
HostedTitle = Hosted model for chair { $seat }

# Over the hosted-model list.
HostedIntro = A model the gateway runs plays this chair. Pick one:

# While the list is asked for.
HostedAsking = Asking the gateway…

# No profile at all.
HostedNone = This gateway offers no hosted model now.

# Under an unavailable profile with a known return.
# Arguments: time
HostedBackAt = back from { $time }

# Under an unavailable profile with no known return.
HostedNotNow = not available now

# Under the chair while its bridge starts.
HostedStarting = Starting…

# Under the chair once its bridge said ready.
HostedReady = Ready

# Under a chair whose order failed.
# Arguments: reason
HostedFailed = The hosted model failed: { $reason }

# A failure without a reason.
HostedNoReason = no reason given

# Where the game's data goes.
# Arguments: vendor
HostedDataGoesTo = Game data goes to { $vendor }

# Takes a hosted chair back.
HostedTakeBack = Take back

# The in-game panel's title (a debug build only).
GameLlmTitle = Language-model chairs (debug: from the next decision)

# Hands a language-model chair to the house during the game.
GameLlmHouse = House AI

# The gentlest house AI.
AiNovice = Novice

# The relaxed house AI.
AiCasual = Casual

# The middle one.
AiSteady = Steady

# The one that plays to win.
AiSharp = Sharp

# The deepest house AI combat search.
AiExpert = Expert

# The one house AI that is unfair on purpose: it sees hidden cards (opponents'
# hands and decklists, the next cards of every library). The label says so
# wherever levels are listed.
AiSeer = Seer (unfair)

# One page back through the table list.
PageBack = ‹ Back

# One page on.
PageMore = More ›

# Which rows are shown. `$first`–`$last` of `$total`.
# Arguments: first, last, total
PageOf = { $first }–{ $last } of { $total }

# A chair nobody is in. `$seat` is the seat number.
# Arguments: seat
SeatOpen = seat { $seat } · open

# A chair the AI plays. `$seat` is the seat, `$difficulty` the difficulty.
# Arguments: seat, difficulty
SeatAi = seat { $seat } · AI ({ $difficulty })

# Somebody else's chair. `$seat` is the seat, `$player` their name.
# Arguments: seat, player
SeatTaken = seat { $seat } · { $player }

# This player's own chair. `$seat` is the seat, `$player` their name.
# Arguments: seat, player
SeatYours = seat { $seat } · { $player } (you)

# How full a table is. `$count` seated of `$total` chairs.
# Arguments: count, total
Seated = { $count }/{ $total } seated

# How big a table that is already playing is. `$count` chairs.
# Arguments: count
SeatCount = { $count } seats

# The line under the stack's title: whose answer the table is waiting for. `$player` is that player's name.
# Arguments: player
WaitingFor = waiting for { $player }

# The same, when the seat being waited for is the one reading it.
#
# A phrase of its own rather than [`Phrase::WaitingFor`] filled with a
# pronoun, because a name and a pronoun do not decline alike: German
# wants the accusative after "auf", so this slot would have to be handed
# "dich" while every other line that names the local seat wants "Du". A
# slot that needs a different word in different sentences is a slot that
# gets filled wrongly, and the sentence is what to split.
WaitingForYou = waiting for you

# A room whose chairs are all ready.
AllReady = all ready

# A room that is locked.
Locked = locked

# A table's state, as the listing gives it.
StateWaiting = waiting

# The same, for one being played.
StatePlaying = playing

# The same, for one that is over.
StateOver = over

# The banner over a table of ours nobody has joined yet. `$table` is its id.
# Arguments: table
TableOpenWaiting = your table { $table } is open — waiting for an opponent

# The same banner offline, where the table carries no id worth reading
# and nobody is on their way to it.
TableOpenHouseWaiting = your table is open — arrange the chairs and start

# The veil over the moment between a granted seat and the duel.
TakingYourSeat = taking your seat…

# Back to the lobby from a finished game.
BackToLobby = Back to the lobby

# The other button over a finished game, and the one on a rematch room
# in the list — the same press either way, from the two screens the two
# players are looking at.
PlayAgain = Play again

# Signed in, nothing happening.
SignedIn = signed in

# Signed out.
SignedOut = signed out

# The form was submitted with something missing.
NeedUsernameAndPassword = a username and a password, please

# Registering, and the username has an invisible or direction-turning
# character in it (`names::UsernameFault::Invisible`).
UsernameInvisible = that username holds a character that cannot be seen

# Registering, and the username has a character the rule does not allow.
UsernameCharacters = a username is letters A–Z, digits and _ - . only

# Registering, and the username is too short or too long.
UsernameLength = a username has 3 to 24 characters

# Registering, and the username begins or ends with a separator.
UsernameEdge = a username starts and ends with a letter or a digit

# Registering, and the username has two separators in a row.
UsernameDoubled = a username has no two of _ - . in a row

# Signed in with an address: the name to sign in with from now on.
# `$username` is the username.
# Arguments: username
YourUsernameIs = signed in — your username is { $username }; the address works until the end of 2026

# The button that plays as a new guest (#269).
PlayAsGuest = Play as guest

# The same button, for the guest this device already holds here. `$handle`
# is its handle.
# Arguments: handle
ContinueAsGuest = Continue as { $handle }

# Caption of the box for a guest's name.
GuestName = GUEST NAME

# What that box says while empty: the name the gateway gives a guest
# that chose none. The gateway's word, in every language, because it is
# the name the other players will read.
GuestDefaultName = Guest

# While the gateway makes the guest.
JoiningAsGuest = joining as a guest…

# Just in, as a guest.
PlayingAsGuest = playing as a guest

# On the tables screen for the whole of a guest's visit: what a guest is.
GuestNotice = You are playing as a guest. This account and its decks are deleted about 30 days after your last visit.

# The guest this device held has ended on the gateway.
GuestEnded = that guest has ended — play as a new one, or sign in

# The gateway takes no guests (its `/auth/config` said so).
NoGuests = this gateway takes no guests

# Asked before a guest signs out. `$name` is its handle.
# Arguments: name
GuestSignOutQuestion = Sign out { $name }?

# Under that question: what signing out does to a guest.
GuestSignOutHint = A guest cannot sign in again. Signing out deletes this guest and its decks now.

# Asked before a guest switches gateway, which ends it as signing out does.
GuestSwitchGatewayQuestion = Switch gateway?

# Under that question: what switching gateway does to a guest.
GuestSwitchGatewayHint = This guest exists on this gateway alone and cannot sign in again. Switching deletes it and its decks now.

# The same, registering.
NeedDisplayName = a display name, please

# Registering, and the password was typed differently the second time.
PasswordsDiffer = the two passwords differ

# A sign-in refused for a ban with an end (beta.8): `$until` the end,
# `$reason` the admin's reason.
# Arguments: until, reason
BannedUntil = This account is banned until { $until }. Reason: { $reason }

# A sign-in refused for a ban for good: `$reason` the admin's reason.
# Arguments: reason
BannedForGood = This account is banned. Reason: { $reason }

# The face that asks for a new password after an admin reset it.
ChooseNewPassword = Choose a new password

# What that face says, under its title.
PasswordWasReset = An admin reset your password. Choose a new one to sign in.

# The new password's caption, in capitals as every caption is.
NewPassword = NEW PASSWORD

# That face's button.
SetNewPassword = Set password and sign in

# The new password is the one the admin gave.
NewPasswordIsTheOld = choose a password other than the one you were given

# Sending the new password.
SettingPassword = setting your password…

# This gateway does not take sign-ups.
NoSignUps = this gateway is not taking new accounts

# Registering.
CreatingAccount = creating the account…

# Signing in.
SigningIn = signing in…

# Registered, and signing in with the same credentials.
AccountCreated = account created — signing in…

# Fetching the card pool.
LoadingPool = loading the card pool…

# Saving a deck.
SavingDeck = saving the deck…

# Saved.
DeckSaved = deck saved

# Opening a deck in the builder.
OpeningDeck = opening the deck…

# Deleting a deck.
DeletingDeck = deleting the deck…

# Deleted.
DeckDeleted = deck deleted

# Opening a table.
OpeningTable = opening a table…

# Sitting down at one.
SittingDown = sitting down…

# Asking for a chair at the next table.
PlayingAgain = playing again…

# Saying ready.
SayingReady = ready…

# Taking it back.
SayingNotReady = not ready…

# The host's start.
Starting = starting…

# Handing the room on.
HandingOver = handing the room over…

# Arranging a chair.
ArrangingTable = arranging the table…

# Standing up.
LeavingTable = leaving the table…

# A deck is needed first.
PickADeckFirst = pick a deck first

# Our own table is open and waiting.
TableOpen = table open — waiting for an opponent

# The same offline, where the rest of the chairs are the house.
TableOpenHouse = table open — arrange the chairs and start

# Somebody joined it.
OpponentSatDown = an opponent sat down

# A chair at somebody else's room, which does not start on sitting down.
#
# A room takes two statements by two people — this seat's own `ready`
# and the host's `start` — so the seat is held and the game is not
# running yet. Said in the second person because the next move is the
# player's.
YouAreSeated = you are seated — say you are ready, then the host starts

# The seat was granted and the duel is opening.
TakingTheSeat = taking the seat…

# The game we were in ended and the lobby is back.
GameEnded = the game ended

# A body arrived that made no sense. `$what` names what was being read.
# Arguments: what
Unreadable = could not read { $what } the gateway sent

# What `{0}` is, in that message: the table list.
TheGameList = the game list

# …the deck list.
TheDeckList = the deck list

# …the sign-in.
TheSignIn = the sign-in

# …a seat.
TheSeat = the seat

# …the card pool.
ThePool = the card pool

# …a card's printings.
ThePrintings = the printings

# …one deck.
TheDeck = the deck

# Settings
SettingsTitle = Settings

# Back
Back = Back

# Saved to your account — these travel with you to any table.
SettingsOnAccount = Saved to your account — these travel with you to any table.

# Saved on this computer. Sign in and they follow your account.
SettingsOnDevice = Saved on this computer. Sign in and they follow your account.

# Keys
Keys = Keys

# Automation
Automation = Automation

# Where to stop
WhereToStop = Where to stop

# press a key…
PressAKey = press a key…

# unbound
Unbound = unbound

# Reset all
ResetAll = Reset all

# reset
Reset = reset

# on
SwitchOn = on

# off
SwitchOff = off

# A lit step is one the table stops at; the client passes the others.
RailExplain = At a lit step the table stops and asks you; the client passes the others for you. A red step stops even while you skip to the next phase or turn or pass through opponents' turns. Each press moves a step on: off, lit, red. A preset is a place to start: every step is yours to change.

# The button that writes a preset into the rail.
UsePreset = use

# Stop everywhere
RailPresetEveryStep = Stop everywhere

# Ask me in every step of both turns.
RailPresetEveryStepDetail = Ask me in every step of both turns.

# Skip the quiet steps
RailPresetQuietSteps = Skip the quiet steps

# Not untap, upkeep, draw, damage or cleanup — nothing is decided there.
RailPresetQuietStepsDetail = Not untap, upkeep, draw, damage or cleanup — nothing is decided there.

# Standard stops
RailPresetStandard = Standard stops

# Your main phases and every attack and block, and on their turns their main phases and end step; your main phases and their end step are red.
RailPresetStandardDetail = Your main phases and every attack and block, and on their turns their main phases and end step. Your main phases and their end step are red: they stop even while you skip ahead.

# Competitive stops
RailPresetCompetitive = Competitive stops

# Both your main phases, both combat declarations, and their end step.
RailPresetCompetitiveDetail = Both your main phases, both combat declarations, and their end step.

# The half of the rail that is your own turns.
YourTurns = Your turns

# The other half.
TheirTurns = Opponents' turns

# Hold the table still
HoldTheTableStill = Hold the table still

# Cards and the camera go straight there instead of moving.
HoldTheTableStillWhy = Cards and the camera go straight there instead of moving.

# Heading over the day/night picker.
Sky = Sky

# What the sky is for, in one line.
SkyWhy = Weather behind the table. It changes nothing in the game.

# Follow the player's own clock.
SkyAuto = Auto

# Always a clouded blue sky.
SkyDay = Day

# Always stars and a crescent moon.
SkyNight = Night

# Heading over the weather picker.
Atmosphere = Atmosphere

# What the weather is for, in one line.
AtmosphereWhy = Aurora and drifting stars in the night sky.

# No weather at all.
AtmosphereOff = Off

# Half the budget: visible when looked for, invisible when played under.
AtmosphereSoft = Soft

# The whole budget.
AtmosphereFull = Full

# Heading over the loudness picker.
Sound = Sound

# What the table says out loud, in one line.
SoundWhy = Short tones for life, your turn, and the end of a game.

# Everything, at the levels the sink was balanced at.
SoundFull = On

# The same balance, half the amplitude.
SoundHalf = Quieter

# Nothing at all.
SoundOff = Off

# Do the obvious thing
ActPrimary = Do the obvious thing

# Explicit shortcut for the current repeated targeting series.
ActConfirmTargetBatch = Confirm targets for this series

# Ordinary confirmation or priority pass.
ActConfirm = Confirm / pass priority

# Cancel
ActCancel = Cancel

# Play or choose the card
ActActivateCard = Play or choose the card

# Choose every card in the group
ActActivateGroup = Choose every card in the group

# Cursor left
ActCursorLeft = Cursor left

# Cursor right
ActCursorRight = Cursor right

# Cursor up
ActCursorUp = Cursor up

# Cursor down
ActCursorDown = Cursor down

# Aim at the next defender
ActCombatFocusNext = Aim at the next defender

# Aim at the previous defender
ActCombatFocusPrev = Aim at the previous defender

# Declare nothing
ActCombatNone = Declare nothing

# Skip to the next phase
ActNextPhase = Skip to the next phase

# Skip to the next turn
ActNextTurn = Skip to the next turn

# Hide the board overlay
# Read card text instead of art
ActToggleTextView = Read card text instead of art

# Open the zone browser. The clause is the settings row's help: a tap on
# a pile whose top card is lit arms that card's cast rather than opening
# the pile (#242), and this key is the way in that is left.
ActToggleBrowser = Open the zone browser, also when a graveyard's top card is lit

# Open the game log (#262).
ActToggleLog = Open the game log
ActToggleTowerItems = Inspect Tower equipment

# Let the stack resolve
ActHoldForStack = Let the stack resolve

# Nothing more this turn
ActHoldForTurn = Nothing more this turn

# Keep this hand
ActMulliganKeep = Keep this hand

# Mulligan
ActMulliganTake = Mulligan

# Yes
ActAnswerYes = Yes

# Finite batch of already stacked identical may decisions.
# Arguments: count
AnswerYesBatch = Yes to all { $count } identical abilities

# Public continuing effect on a player's hand limit.
NoMaxHandSize = No maximum hand size

# Finish only the current creature's remaining damage division.
AutoCombatDamage = Assign the rest automatically
CombatShareTitle = Assign combat damage
CombatShareRecipient = Creature receiving damage
CombatShareConfirm = Assign this damage
# Arguments: current, total
CombatShareProgress = Recipient { $current } of { $total }
# Arguments: amount
CombatSharePool = { $amount } damage available
# Arguments: amount
CombatShareRemaining = { $amount } damage left after this
# Arguments: amount
CombatShareMinimum = Minimum · { $amount }
# Arguments: amount
CombatShareLethal = Lethal · { $amount }
# Arguments: amount
CombatShareAll = All · { $amount }
# Arguments: target
CombatShareTrampleTarget = Trample → { $target }
# Arguments: amount
CombatShareTrampleExact = { $amount } damage reaches this target
CombatShareTramplePending = Excess goes through after all blockers have lethal damage
CombatShareTrampleBlocked = This assignment prevents damage from trampling through

# No
ActAnswerNo = No

# Number up
ActNumberUp = Number up

# Number down
ActNumberDown = Number down

# Scroll a stack entry's long text back a page
ActTextPageUp = Scroll a stack entry's text up

# Scroll it on a page
ActTextPageDown = Scroll a stack entry's text down

# Rail selection up
ActRailUp = Rail selection up

# Rail selection down
ActRailDown = Rail selection down

# The table-angle row (DESIGN-v7 D20)
RowTableLean = Table angle

# What the table angle does
HelpTableLean = How steeply the camera looks at a table of three seats or more. Steep draws your own board about a third larger and the far seats a little smaller; flat draws every seat's board the same size.

# The steep lean
LeanSteep = Steep

# The gentle lean
LeanGentle = Flat

# The visit-camera row (DESIGN-v7 D21)
RowVisitCamera = Looking at a seat

# What the visit camera does
HelpVisitCamera = Where the camera stands when you look at another seat (its button, F). Automatic: behind a teammate, as if sitting beside them, and across from an opponent, whose board you then read as in a duel. Or always behind it with your own lane or the dial in view, behind it with the dial always in view, or across from it.

# The automatic visit: behind a teammate, across from an opponent
VisitAuto = Automatic

# Behind, with the rule
VisitBehind = Behind

# Behind, the dial always
VisitBehindDial = Behind, dial

# Across
VisitAcross = Across

# The game menu's priority-sound switch, on
PriorityCueOn = Priority sound: on

# …and off
PriorityCueOff = Priority sound: off

# The game menu's switch for the table following the turn, on
FollowTurnOn = Table follows the turn: on

# …and off
FollowTurnOff = Table follows the turn: off

# The priority-sound row (DESIGN-v7 D22)
RowPriorityCue = Priority sound

# What the priority sound does
HelpPriorityCue = A soft strike when the table starts waiting for you — only on your own device, never for the others. It has its own switch; the music's switch never silences it.

# Visit the next seat (TABLE-KEYBOARD §9)
ActFocusNextSeat = Visit the next seat

# Visit the previous seat
ActFocusPrevSeat = Visit the previous seat

# Back to my own seat
ActFocusHome = Back to my seat

# Open the arrangement menu (DESIGN-v8 §2.3)
ActArrangementMenu = Choose the arrangement

# Cycle to the next offered arrangement
ActNextArrangement = Next arrangement

# Open or shut the hand's drawer on a phone (DESIGN-v8 WA11)
ActHandDrawer = Open or shut the hand (phone)

# The creature-type chooser's quick list: the types the deck plays most.
TypesInDeck = Most in your deck

# The creature-type chooser's full list.
TypesAll = All types

# A cast made before its mana, asking its own question first: the
# spell, the question, and that the payment comes after (CR 601.2g).
# Arguments: spell, question
CastFirstQuestion = Cast { $spell }: { $question } — paid after

# The answer that takes back a spell being cast (CR 734), in its
# questions and its payment window.
CancelCast = Cancel cast

# Fold the question's sheet to its pill, or open it again.
ActFoldDecision = Fold or open the question's sheet

# The ring (DESIGN-v8 arrangement 1)
ArrRing = Ring

# What the ring does
ArrRingBlurb = Every seat on the ring; the camera visits.

# The upright ring (arrangement 2)
ArrUprightRing = Upright ring

# Compact arrangement segment; the letter is added by the control.
ArrUprightRingShort = Upright ring

# What it does
ArrUprightRingBlurb = The ring with every board upright to you; a visit zooms in.

# The turntable (arrangement 3)
ArrTurntable = Turntable

# What it does
ArrTurntableBlurb = You and one opponent as in a duel, the others small at the sides; choosing a seat turns the table.

# The arc rail (arrangement 4)
ArrArcRail = Arc rail

# What it does
ArrArcRailBlurb = The opponents on an arc above you; the camera slides along the rail.

# The pods (arrangement 5)
ArrPods = Pods

# What they do
ArrPodsBlurb = Every opponent upright in a grid, seen from above; a visit zooms in.

# The spotlight (arrangement 6)
ArrSpotlight = Spotlight

# What it does
ArrSpotlightBlurb = A duel against one seat, the others as chips in the strip; turn on “Table follows the turn” to follow play.

# The turntable with rows (arrangement 7)
ArrTurntableRows = Turntable+

# What it does, and what it is here
ArrTurntableRowsBlurb = Turntable up to four seats, Spotlight from five or on a phone.

# What the turntable with rows resolved to at this table
# Arguments: arrangement
ArrResolvedTo = Here: { $arrangement }

# The focus ring (arrangement 8)
ArrFocusRing = Focus ring

# What it does
ArrFocusRingBlurb = A duel in the middle, the other seats as peeks at the edges.

# A greyed row: a duel has one arrangement
ArrNotInADuel = A duel has only one arrangement

# A greyed row: not built yet
# Arguments: package
ArrComing = Coming ({ $package })

# A greyed row: not at this many seats on this window
ArrNotHereSeats = Not at this many seats on a window this size

# A greyed row: not on a window this small
ArrNotHereWindow = Not on a window this small

# A greyed row: not on a phone
ArrNotOnAPhone = Not on a phone

# The tag on a row whose measurement is outstanding
ArrExperimental = experimental

# The menu's last row: keep this choice for the seat count
# Arguments: count
ArrRememberForSeats = Remember for { $count } seats

# The placeholder note under the menu
ArrLettersNote = The letters stand in for pictograms still to be drawn.

# The game menu's row
# Arguments: arrangement
ArrGameMenuRow = Arrangement › { $arrangement }

# The arrangement settings row
RowArrangement = Table arrangement

# What it does
HelpArrangement = How the seats of a table of three or more are placed. P chooses one at the table, Shift+P the next; this is the default.

# The follow switch's row
RowFollowTurn = Table follows the turn

# What it does
HelpFollowTurn = As another player's turn begins the table shows that player's seat — a camera arrangement visits it, the others bring it across — and on your turn it comes back to yours. It waits while you are answering a question; a seat you look at by hand stays until the next turn begins.

# The per-seat-count row
RowArrangementBySeats = Per seat count

# What it does
HelpArrangementBySeats = An arrangement remembered for one seat count wins over the default at a table of that size.

# A seat count's label in the per-count rows
# Arguments: count
ArrSeats = { $count } seats

# The per-count choice that takes the default
ArrAsDefault = Default

# The `?` overlay's line for the two keys
ArrKeysHint = P chooses the arrangement · Shift+P the next

# Answering
GroupAnswering = Answering

# Moving around
GroupMovingAround = Moving around

# Combat
GroupCombat = Combat

# Phases
GroupPhases = Phases

# Questions
GroupQuestions = Questions

# Display
GroupDisplay = Display

# The chat's keys in Settings → Keys
GroupChat = Chat

# Open the chat with a command
ActChatCommand = Chat: type a command (/)

# Answer the last whisper
ActChatReply = Chat: answer the last whisper

# Open the chat's box
ActChatOpen = Chat: open the box

# Open the friends list
ActFriends = Friends list

# Pass when there is nothing to do
AutoPassLabel = Pass when there is nothing to do

# No land, no spell, no ability, nothing to suspend: pass without asking.
AutoPassDetail = No land, no spell, no ability, nothing to suspend: pass without asking.

# Pass through opponents' turns
AutoSkipTurnsLabel = Pass through opponents' turns

# Priority only. It never declines a block for you.
AutoSkipTurnsDetail = Priority only. It never declines a block for you.

# Skip an empty attack step
AutoSkipAttacksLabel = Skip an empty attack step

# Only when nothing you control can attack.
AutoSkipAttacksDetail = Only when nothing you control can attack.

# Skip an empty block step
AutoSkipBlocksLabel = Skip an empty block step

# Only when nothing you control can block.
AutoSkipBlocksDetail = Only when nothing you control can block.

# Untap
RailUntap = Untap

# Upkeep
RailUpkeep = Upkeep

# Draw
RailDraw = Draw

# Main 1
RailMain1 = Main 1

# Begin Combat
RailCombatBegin = Begin Combat

# Attackers
RailAttackers = Attackers

# Blockers
RailBlockers = Blockers

# Damage
RailDamage = Damage

# End of Combat
RailCombatEnd = End of Combat

# Main 2
RailMain2 = Main 2

# End Step
RailEndStep = End Step

# Cleanup
RailCleanup = Cleanup

# Resolution choice: `MutateOnTop`.
MutateOnTop = Put on top

# Resolution choice: `MutateUnderneath`.
MutateUnderneath = Put underneath

# Resolution choice: `ChooseMutatePosition`.
ChooseMutatePosition = Choose how to merge

# Resolution choice: `ChooseSpellEnding`. A resolved spell, and more than one
# effect wanting it instead of the graveyard (CR 616.1e).
ChooseSpellEnding = Where does the spell go?

# Resolution choice: `SpellEndingHand`.
SpellEndingHand = Back to your hand (buyback)

# Resolution choice: `SpellEndingRebound`.
SpellEndingRebound = Exile it, cast it free next upkeep (rebound)

# Resolution choice: `SpellEndingAdventure`.
SpellEndingAdventure = Exile it, on an adventure

# Resolution choice: `SpellEndingOmen`.
SpellEndingOmen = Shuffle it into its owner's library (omen)

# Resolution choice: `SpellEndingExile`.
SpellEndingExile = Exile it

# Resolution choice: `ChooseDungeon`.
ChooseDungeon = Choose a dungeon

# Resolution choice: `ChooseDungeonRoom`.
ChooseDungeonRoom = Choose the next room

# White
ColorWhite = White

# Blue
ColorBlue = Blue

# Black
ColorBlack = Black

# Red
ColorRed = Red

# Green
ColorGreen = Green

# Colourless
ColorColourless = Colourless

# Creature
KindCreature = Creature

# Instant
KindInstant = Instant

# Sorcery
KindSorcery = Sorcery

# Artifact
KindArtifact = Artifact

# Kindred
KindKindred = Kindred

# Enchantment
KindEnchantment = Enchantment

# Planeswalker
KindPlaneswalker = Planeswalker

# Battle
KindBattle = Battle

# Land
KindLand = Land

# Other
KindOther = Other

# Creatures
GroupCreatures = Creatures

# Planeswalkers
GroupPlaneswalkers = Planeswalkers

# Instants
GroupInstants = Instants

# Sorceries
GroupSorceries = Sorceries

# Artifacts
GroupArtifacts = Artifacts

# Enchantments
GroupEnchantments = Enchantments

# Battles
GroupBattles = Battles

# Lands
GroupLands = Lands

# Other
GroupOther = Other

# A–Z
SortName = A–Z

# Cost
SortCost = Cost

# Type
SortType = Type

# Sort: $order
# Arguments: order
SortBy = Sort: { $order }

# Cards ($count)
# Arguments: count
PaneCards = Cards ({ $count })

# Unapplied host edits.
RoomDraft = Unsaved settings · apply your changes before starting.

# Room configuration title.
RoomTitle = Your table

# Public name input.
RoomName = Room name

# Shared configuration heading.
RoomRules = Rules & starting position

# Host authority explanation.
RoomHostHelp = You arrange the table. Players choose their own decks and confirm they are ready.

# Offline room guidance: the local player controls every seat.
RoomOfflineHelp = Choose decks and AI strength. Adjust the starting rules if you like, then start the game.

# Visitor authority explanation.
RoomGuestHelp = The host arranges the table. Choose your deck below, then mark yourself ready.

# Seats heading.
RoomPlayers = Players & seats

# Global starting life.
RoomLife = Starting life

# Permanent input label.
RoomBoard = Find starting permanents

# Expandable starting-position editor; $count counts configured permanents.
# Arguments: count
RoomStartingCards = Starting cards · { $count }

# Draft submit.
RoomApply = Apply settings

# Optional password help.
RoomLockHelp = Leave blank to keep the current password. Changes take effect with Apply settings.

# Remove lock.
RoomUnlock = Remove password

# Preset picker heading.
RoomTemplate = Starting template

# Starting-position card editor.
RoomCardAppearance = Edition & finish

# Starting-position card editor.
RoomCardCounters = Starting counters

# Starting-position card editor.
RoomCounterKind = Counter type

# Starting-position card editor.
RoomCounterHint = +1/+1, -1/-1, loyalty, lore, time, charge, poison, energy, rad, lifelink, level, flying, shadow, indestructible, hone; any +X/+Y or -X/-Y pair; custom:ID

# Starting-position card editor.
RoomAddCounter = Add counter

# Starting-position card editor.
RoomRemoveCard = Remove card

# Starting-position card editor.
RoomNoCardMatches = No matching permanent.

# Accelerated original house-rule scenario.
RoomFast = Five-land start

# Planechase honesty.
RoomPlanechase = Planechase · unavailable: planar cards and planar die are not implemented yet.

# Host handover guarantee.
RoomSuccession = If the host leaves, the longest-standing player takes over.

# Deck selector heading.
RoomPickDeck = Choose a deck

# Shared default for per-seat life.
RoomDefault = Use default

# Empty deck notice in room.
RoomNoDeck = No deck selected

# Deck ($count / $sideboard)
# Arguments: count, sideboard
PaneDeck = Deck ({ $count } / { $sideboard })

# Leave without saving
LeaveWithoutSaving = Leave without saving

# ‹ Decks
BackToDecks = ‹ Decks

# Editing a deck
EditingADeck = Editing a deck

# A new deck
ANewDeck = A new deck

# Save deck
SaveDeck = Save deck

# Saved
DeckIsSaved = Saved

# Hide filters
HideFilters = Hide filters

# Filters
ShowFilters = Filters

# Clear
ClearFilters = Clear

# Playable only
PlayableOnly = Playable only

# $count of $total cards$suffix
# Arguments: count, total, suffix
PoolTally = { $count } of { $total } cards{ $suffix }

# — showing $count, keep typing to narrow it
# Arguments: count
PoolNarrow = {" "}— showing { $count }, keep typing to narrow it

# nothing matches — try fewer filters
NothingMatches = nothing matches — try fewer filters

# no printings
NoPrintings = no printings

# looking for other printings…
LookingForPrintings = looking for other printings…

# $position of $total
# Arguments: position, total
PrintingAt = { $position } of { $total }

# Other printings could not be loaded. Showing the reference printing.
NoCatalogOnlyThis = Other printings could not be loaded. Showing the reference printing.

# The printing the build itself carries, where no other is known.
ReferencePrinting = Reference printing

# All
AllSets = All

# Plain
FinishPlain = Plain

# Foil
FinishFoil = Foil

# Etched
FinishEtched = Etched

# Add
AddPrinting = Add

# $count in the $zone
# Arguments: count, zone
CountInZone = { $count } in the { $zone }

# deck
ZoneDeck = deck

# sideboard
ZoneSideboard = sideboard

# no art for this printing
NoArtForPrinting = no art for this printing

# no rules text — this gateway has no card catalog
NoRulesText = no rules text — this gateway has no card catalog

# $coverage — this card will not play as printed
# Arguments: coverage
NotAsPrinted = { $coverage } — this card will not play as printed

# + deck
AddToDeck = + deck

# + sideboard
AddToSideboard = + sideboard

# → sideboard
MoveToSideboard = → sideboard

# → deck
MoveToDeck = → deck

# remove
RemoveCard = remove

# commander ✓
IsCommander = commander ✓

# set as commander
SetCommander = set as commander

# $count in the deck
# Arguments: count
HeldInDeck = { $count } in the deck

# $count in the sideboard
# Arguments: count
HeldInSideboard = { $count } in the sideboard

# $count in the deck, $sideboard in the sideboard
# Arguments: count, sideboard
HeldInBoth = { $count } in the deck, { $sideboard } in the sideboard

# untested
CoverageGenerated = untested

# partial
CoveragePartial = partial

# stub
CoverageStub = stub

# DECK NAME
DeckNameLabel = DECK NAME

# Main $count
# Arguments: count
TabMain = Main { $count }

# Sideboard $count
# Arguments: count
TabSide = Sideboard { $count }

# $lands lands · $creatures creatures · $spells other spells
# Arguments: lands, creatures, spells
DeckMakeup =
    { $lands } { $lands ->
        [one] land
       *[other] lands
    } · { $creatures } { $creatures ->
        [one] creature
       *[other] creatures
    } · { $spells } { $spells ->
        [one] other spell
       *[other] other spells
    }

# empty — tap a card on the left to add it
DeckEmptyHint = empty — tap a card on the left to add it

# Empty the deck
EmptyTheDeck = Empty the deck

# dropped: $card
# Arguments: card
DroppedCards = dropped: { $card }

# The deck needs a name.
DeckNeedsName = The deck needs a name.

# That name is too long (64 characters at most).
DeckNameTooLong = That name is too long (64 characters at most).

# The deck is empty.
DeckIsEmpty = The deck is empty.

# At most $count different cards per list.
# Arguments: count
TooManyLines = At most { $count } different cards per list.

# At most $count cards in each list.
# Arguments: count
TooManyCards = At most { $count } cards in each list.

# $card is no longer in the card pool.
# Arguments: card
CardGoneFromPool = { $card } is no longer in the card pool.

# $card can no longer be a commander — this deck will save without one.
# Arguments: card
CommanderNoLongerEligible = { $card } can no longer be a commander — this deck will save without one.

# $count cards — a constructed deck wants at least $min.
# Arguments: count, min
DeckTooSmall =
    { $count ->
        [one] { $count } card — a constructed deck wants at least { $min }.
       *[other] { $count } cards — a constructed deck wants at least { $min }.
    }

# A sideboard is usually at most $count cards.
# Arguments: count
SideboardTooBig = A sideboard is usually at most { $count } cards.

# $count lands in $total cards is thin for this curve.
# Arguments: count, total
ThinOnLands =
    { $count ->
        [one] { $count } land in { $total } cards is thin for this curve.
       *[other] { $count } lands in { $total } cards is thin for this curve.
    }

# $count card is not fully implemented yet and will not play as printed,
# and which they are: $names, the deck's own names for them.
# Arguments: names, count
ShakyCards =
    { $count ->
        [one] { $count } card is not fully implemented yet and will not play as printed: { $names }.
       *[other] { $count } cards are not fully implemented yet and will not play as printed: { $names }.
    }

# The import's filter for placeholders is empty, but some of the cards play
# with a gap or untested: the same cards the deck check names.
# Arguments: names, count
ImportNoneStubsShaky =
    { $count ->
        [one] No placeholders. { $count } card is not fully implemented yet: { $names }.
       *[other] No placeholders. { $count } cards are not fully implemented yet: { $names }.
    }

# Caption over the small card beside a copy's preview.
#
# The preview draws what the permanent *is* — a copy is a Llanowar
# Elves, mark and all — and the little card beside it is the cardboard
# actually lying there. One word, because the picture says the rest and
# the caption is no wider than the card it labels.
CardUnderneath = UNDERNEATH

# Caption over the small cards beside a permanent's preview that are
# attached to it (CR 701.3; #305): on the table they lie under it and
# may be folded out of sight, which its attachment mark says.
CardAttached = ATTACHED

# Waiting for $player
#
# `$player` is a seat's *name* and falls back to [`Phrase::SeatNumbered`],
# so the old wording ("Waiting for seat 1") is what a table with no
# roster still says — and a table that has one says who.
#
# Not [`Phrase::WaitingFor`], which is the same fact reported *about*
# somebody ("wartet auf …") inside a stack entry or a lobby row. This
# is the prompt bar speaking in its own voice, and German conjugates
# the two differently.
# Arguments: player
WaitingForPlayer = Waiting for { $player }

# Waiting for $count players
#
# The bar's line to a seat that has kept while several others still
# decide their opening hands (#257); one other is named, with
# [`Phrase::WaitingForPlayer`]. `$count` is always two or more, so there
# is no singular to write (German "Spieler" is both anyway).
# Arguments: count
WaitingForPlayers = Waiting for { $count } players

# Waiting for the house — $player is away
#
# The same fact as [`Phrase::WaitingForPlayer`] about a chair the house
# is holding. Since #81 the client *draws* a held chair — a dashed rim
# on its mat — and had no word for one anywhere, so the one place a
# player asks the question ("why is nobody answering?") was answered
# with a name and nothing else.
#
# The indicative is right here and is not the tense
# [`Phrase::LinkStandIn`] uses, which is the distinction worth keeping:
# `SeatIdentity::away` is `SeatKind::StandIn`, so the roster is telling
# this client that the house **is** answering. The banner guesses about
# its own seat and may not say so; this reports another seat and may.
# Arguments: player
WaitingForHeldSeat = Waiting for the house — { $player } is away

# You owe mana. Activate mana abilities to pay, or pass.
#
# The sentence a payment window had none of. A CR 605.3a window is an
# ordinary priority round offering mana abilities and nothing else, so
# without this it reads "Your move" over a board with nothing to play —
# which is the same thing the house agent saw before `PlayerView::owed`
# existed, and it passed and lost its spell.
#
# It says what the window *is* and not what is owed: the amount is drawn
# as pips beside the mana pool, where the mana that answers it is also
# drawn, and a number said twice in two registers is a number two things
# have to keep in step. It also stops short of what declining costs —
# countered, or a tax unpaid — because that is the engine's sentence and
# this client does not know which it is.
PayOrPass = You owe mana. Click a land to swap it in or out; nothing taps until you pay.

# The pay row's primary: sends the draft's taps, the chosen ones and the
# suggestion's, and pays in one action.
PayGo = Pay

# Pass a payment window without paying it.
DeclinePayment = Don't pay

# Pass a cast's payment window: the cast is taken back (CR 601.2h).
DeclinePaymentCast = Don't pay — the spell goes back

# Pass a pact's payment window: "If you don't, you lose the game."
DeclinePact = Don't pay — you lose the game

# The pay row's capsule, as its tooltip: what its symbols are, and how the
# draft is corrected (the shelf shows no sentence for it beside the row).
PayCostHint = Filled symbols are paid, rings are still open. Click a source on the table to swap it in or out; nothing taps until you pay.

# The pay row's way out while a deed is armed: nothing has been sent.
PayCancelHint = Cancel

# The pay row's spare count, as its tooltip: taps chosen beyond the cost.
# Arguments: spare
PaySpareHint = { $spare } more than needed: their mana floats

# The pay row's reset, as its tooltip: chosen taps taken back, struck
# sources forgotten.
PayResetHint = Restore the suggestion

# A payment the client could not complete: it leaves the window open
# rather than pass it short, which would refuse the payment (#01).
PaymentShort = Not enough mana: no source is left for the open symbols.

# The AI log's heading line for one entry: whose mind it is.
# Arguments: player
AiSaidHead = { $player } thinks

# What the model thought before it answered.
# Arguments: thought
AiSaidThinking = Reasoning: { $thought }

# The answer the model chose.
# Arguments: choice
AiSaidChose = Chose: { $choice }

# What the answer cost.
# Arguments: count, seconds
AiSaidCost =
    { $count ->
        [one] { $count } token, { $seconds } s
       *[other] { $count } tokens, { $seconds } s
    }

# Private optional creature cast from a resolving Mask ability.
# Arguments: x
MaskChoose = Choose a creature to cast face down (X = { $x }), or decline

# Actual receipt with fixed costs shown separately; no invented partition.
# Arguments: mana, fixed_cost
MaskReceipt = Actual mana payment: { $mana }; fixed activation costs: { $fixed_cost }

# The controlled player's mandatory playable-card choice.
CommandChoose = Choose the card this player must play if able

# An optional face-down cast's explicit confirmation.
ConfirmFaceDown = Cast face down

# Explicitly decline an optional resolving cast.
DeclineCast = Decline casting

# A text change asks two separate words.
ChooseTextReplacement = Choose the old word and its replacement

# Current explicit text-change draft, without rewriting Oracle.
# Arguments: from, to
TextReplacementSummary = Word change: { $from } → { $to }

# First vocabulary column.
TextOldWord = Old word

# Second vocabulary column.
TextNewWord = New word

# Mandatory mana activation during a resolving instruction.
ChooseRequiredMana = Choose a land mana ability

# Mandatory instruction progress, separate from the compact headline.
# Arguments: count
RequiredManaProgress =
    { $count ->
        [one] Required — { $count } activation completed
       *[other] Required — { $count } activations completed
    }

# Decision controller differs from the resource owner.
# Arguments: player
DecidingFor = You decide for { $player }

# A question asked of a player this seat controls (CR 724.5), on the shelf
# and the decision sheet: whose it is, then the question.
# Arguments: player, question
ForPlayer = For { $player }: { $question }

# The banner on the controlled player's own table during their turn
# (Mindslaver, CR 724.1). `$player` is the player in control.
# Arguments: player
ControlTakesYourTurn = { $player } controls your turn

# The same outside their own turn: a control limited to an instruction
# (Word of Command, CR 724.2).
# Arguments: player
ControlDecidesForYou = { $player } decides for you

# The banner on every other seat's table: control of a player is public.
# Arguments: controller, player
ControlDecidesForOther = { $controller } decides for { $player }

# The badge on the chip of a player this seat controls.
ControlUnderYours = Controlled

# The same badge on the chip whose chair the table is shown from.
ControlUnderYoursShown = Shown

# The badge on a controlled player's chip, for everybody.
# Arguments: player
ControlledBy = Controlled by { $player }

# The label over the hand while the table is shown from a controlled
# player's chair.
# Arguments: player
ControlHandOf = { $player }'s hand · under your control

# The hint on a controlled player's chip: what a press on it does.
# Arguments: player
ControlChipHint = Press to play from { $player }'s chair: their hand, mana and questions

# The hint on this seat's own chip while another chair is shown.
ControlChipHintBack = Press to go back to your own hand

# The hint on a turn whose player is controlled.
# Arguments: player, controller
ControlTurnOf = { $player }'s turn — controlled by { $controller }

# Settings: whether the table follows the player this seat decides for.
RowFollowControl = Follow the player you decide for

# Its help line.
HelpFollowControl = While you control another player (Mindslaver), the table shows that player's hand, mana and questions as one of their decisions arrives, and yours again as one of your own does. A chair you pick on its chip stays until the next decision. Off, the table stays where you put it.

# The keymap: show the table from the next player you control.
ActCyclePerspective = Play from the next chair you control

# A replacement effect turns the affected face-down creature face up.
DamageTurnFaceUp = Turn face up before damage

# Compact fixed-payment guidance when temporary actions share the answer row.
GrantedPaymentHint = Produce mana or pass.

# Mana may be generated before choosing an optional amount to prevent damage.
# Arguments: amount
PrepareManaPayment = You may generate mana to prevent up to { $amount } damage. Pass to choose the amount.

# A variable payment can exceed the damage it could prevent.
# Arguments: min, max, amount
ChooseManaPayment = How much mana will you pay? ({ $min }–{ $max }; prevent up to { $amount } damage)
# Arguments: min, max
PrepareVariableMana = You may generate mana. Pass to choose how much to pay ({ $min }–{ $max }).
# Arguments: min, max
ChooseVariableMana = How much mana will you pay? ({ $min }–{ $max })
# Arguments: min, max
ChooseVariableEnergy = How much energy will you pay? ({ $min }–{ $max })
# Arguments: min, max
ChooseVariableLife = How much life will you pay? ({ $min }–{ $max })

# One non-targeted, exact source selection.
ChooseDamageSource = Choose a damage source

# Movement from the stack in the event log.
LogFromStack = from the stack

# Movement onto the stack in the event log.
LogIntoStack = onto the stack

# The hand zone in a source description.
SourceHand = hand

# The library zone in a source description.
SourceLibrary = library

# Incarnation still present in the game.
SourceCurrent = current

# Remembered incarnation that has left its zone.
SourceHistorical = earlier incarnation

# Secondary exact-incarnation label for otherwise similar rows.
# Arguments: version
SourceVersion = incarnation { $version }

# Publicly visible spell/ability reference count.
# Arguments: count
SourceReferences = { $count } on the stack

# Generic public label for a face-down source.
SourceFaceDown = Face-down source

# No entitled identity is available for the offered source.
SourceUnknown = Unknown source

# Damage decision: `DamageCombat`.
DamageCombat = combat damage

# Damage decision: `DamageNoncombat`.
DamageNoncombat = noncombat damage

# Damage decision: `DamagePart`.
# Arguments: source, recipient, amount, kind
DamagePart = { $source } → { $recipient }: { $amount } ({ $kind })

# Damage decision: `DamageShield`.
# Arguments: remaining
DamageShield = Prevent the next damage; shield remaining: { $remaining }

# Damage replacement changes each indicated amount without prevention.
# Arguments: amount
DamageReplaceAmount = Set each indicated source's damage to each recipient to { $amount }; this is not prevention

# Damage replacement multiplies each indicated positive amount without prevention.
# Arguments: factor
DamageMultiplyAmount = Multiply each indicated damage amount by { $factor }; this is not prevention

# Damage replacement increases each indicated source's positive damage to each recipient without prevention.
# Arguments: extra
DamageAddAmount = Add { $extra } to each indicated source's damage to each recipient; this is not prevention

# Reflection adds damage from an exact source to a named player.
# Arguments: player
DamageReflect = This effect's source also deals the indicated damage to { $player }

# A shield counter is spent to prevent this event's damage.
DamageShieldCounter = Remove one shield counter and prevent this event's damage

# Damage decision: `DamageEventShield`.
# Arguments: remaining
DamageEventShield = Prevent this event’s damage; remaining: { $remaining }; excess expires

# Damage decision: `DamagePreventAll`.
DamagePreventAll = Prevent all indicated damage

# Damage decision: `DamagePreventCombat`.
DamagePreventCombat = Prevent all indicated combat damage

# Damage decision: `DamageProtection`.
DamageProtection = Protection prevents the indicated damage

# Damage decision: `DamageRedirect`.
# Arguments: recipient
DamageRedirect = Redirect the damage to { $recipient }

# Finite redirection names its recipient and remaining capacity.
# Arguments: recipient, remaining
DamageRedirectNext = Redirect damage to { $recipient }; remaining: { $remaining }

# Damage decision: `DamageCounter`.
# Arguments: counter, remaining
DamageCounter = Remove one { $counter } counter and try to prevent 1 damage; counters remaining: { $remaining }

# Damage decision: `DamageSourceShield`.
# Arguments: source, amount
DamageSourceShield = Use the shield against { $source }; leave { $amount } damage unprevented

# Damage decision: `DamageShieldLife`.
# Arguments: player
DamageShieldLife = ; { $player } gains life equal to the damage prevented

# Prevention assigned to one damage part.
# Arguments: part, count, max
PreventionShare = { $part } — prevent { $count } of at most { $max }

# Damage assigned to redirection rather than prevention.
# Arguments: part, count, max
RedirectionShare = { $part } — redirect { $count } of at most { $max }

# Damage decision: `DamageRule`.
DamageRule = Rule effect

# Explicitly unpreventable damage in a replacement decision.
DamageUnpreventable = ; damage cannot be prevented

# Counter removal allocation can still consume counters without preventing damage.
# Arguments: count, remaining
AllocateDamageCounters =
    Distribute { $count } { $count ->
        [one] counter removal
       *[other] counter removals
    } — { $remaining } remaining. Select a source and enter its share.

# A counter-removal share, distinct from guaranteed prevention.
# Arguments: part, count, max
DamageCounterShare =
    { $part } — apply { $count } { $count ->
        [one] counter removal
       *[other] counter removals
    } (maximum { $max })

# Choosing between damage replacement and prevention effects.
ChooseDamageEffect = Choose which effect modifies the damage next

# Exact prevention budget and its still unassigned portion.
# Arguments: count, remaining
AllocatePrevention = Distribute { $count } prevention — { $remaining } remaining. Select a source and enter its share.

# Exact redirection budget and its still unassigned portion.
# Arguments: count, remaining
AllocateRedirection = Redirect { $count } damage — { $remaining } remaining. Select a source and enter its share.

# A payment window with no fixed amount owed.
OptionalPayment = Optional payment

# $player is the player who must sacrifice the chosen permanents.
# Arguments: player, selection
SacrificeForPlayer = { $player } sacrifices the chosen permanents. { $selection }

# Waiting
JustWaiting = Waiting

# Keep this hand? (the next mulligan is free)
MulliganFree = Keep this hand? (the next mulligan is free)

# Keep this hand? ($count taken)
# Arguments: count
MulliganTaken = Keep this hand? ({ $count } taken)

# Keep or mulligan, with what keeping costs (CR 103.5): the mulligans this
# seat has taken, and the cards keeping this hand puts on the bottom.
# Arguments: taken, count
MulliganKeepBottom =
    { $count ->
        [0] Keep this hand? Mulligans: { $taken } · keep: no card to the bottom
        [one] Keep this hand? Mulligans: { $taken } · keep: { $count } card to the bottom
       *[other] Keep this hand? Mulligans: { $taken } · keep: { $count } cards to the bottom
    }

# After the keep line, when the next mulligan costs nothing.
MulliganNextFree = · next mulligan free

# After the keep line, when the next mulligan puts one more card on the bottom.
MulliganNextCosts = · next mulligan +1 card

# Put $count card on the bottom
# Arguments: count
PutOnBottom =
    { $count ->
        [one] Put { $count } card on the bottom
       *[other] Put { $count } cards on the bottom
    }

# Declare attackers
DeclareAttackers = Declare attackers

# Current attack aim and the number already assigned there.
# Arguments: defender, count
AttackAim = Aim: { $defender } · { $count } assigned

# Adds undeclared creatures only; other assignments are preserved.
# Arguments: defender
AttackRemaining = Attack with all remaining → { $defender }

# Clears the draft without submitting it.
AttackWithdrawAll = Withdraw all attackers

# The attack chooser's fold row while its rows show (report 25).
AttackListHide = Hide the list ▾

# The fold row while folded. `$count` is how many rows it holds.
# Arguments: count
AttackListShow = Show the list ({ $count }) ▸

# A single unassigned creature.
# Arguments: card, defender
AttackSend = Attack: { $card } → { $defender }

# A single assigned creature, naming its existing defender.
# Arguments: card, defender
AttackWithdraw = Withdraw: { $card } → { $defender }

# Instructions for the reversible draft.
AttackDraftHint = Choose a defender, then creatures. Withdraw an attacker here to reassign it. Confirm when ready.

# Shared page of the defender and creature lists.
# Arguments: page, total
AttackPage = Page { $page } of { $total }

# Declare blockers
DeclareBlockers = Declare blockers

# Instructions over the block list (report 31).
BlockDraftHint = Choose an attacker, then the creatures that block it. Choose a blocker again to take it back. Confirm when ready.

# An attacker in the block list, and how many creatures block it so far.
# Arguments: attacker, count
BlockAim = Attacker: { $attacker } · { $count } blocking

# A creature that may block the attacker in aim.
# Arguments: blocker, attacker
BlockSend = Block: { $blocker } → { $attacker }

# A creature already blocking, naming the attacker it blocks.
# Arguments: blocker, attacker
BlockWithdraw = Take back: { $blocker } → { $attacker }

# Discard $count card
# Arguments: count
DiscardCards =
    { $count ->
        [one] Discard { $count } card
       *[other] Discard { $count } cards
    }

# Legend rule: keep one
LegendRule = Legend rule: keep one

# card
# Arguments: count
NounCards =
    { $count ->
        [one] card
       *[other] cards
    }

# target
# Arguments: count
NounTargets =
    { $count ->
        [one] target
       *[other] targets
    }

# card from your library
# Arguments: count
NounCardsFromLibrary =
    { $count ->
        [one] card from your library
       *[other] cards from your library
    }

# Arguments: count
NounCardsFromLibraryOrGraveyard =
    { $count ->
        [one] card from your library or graveyard
       *[other] cards from your library or graveyard
    }

# Kodama's Reach / Cultivate: first chosen card enters the battlefield tapped,
# second goes into your hand
# Arguments: count
NounCardsFromLibraryTappedAndHand =
    { $count ->
        [one] card from your library (enters tapped)
       *[other] cards from your library (1st onto the battlefield tapped, 2nd into your hand)
    }

# card to put on top of your library
# Arguments: count
NounCardsToTop =
    { $count ->
        [one] card to put on top of your library
       *[other] cards to put on top of your library
    }

# card to put into your hand
# Arguments: count
NounCardsToHand =
    { $count ->
        [one] card to put into your hand
       *[other] cards to put into your hand
    }

# card to put on the bottom of your library
# Arguments: count
NounCardsToBottom =
    { $count ->
        [one] card to put on the bottom of your library
       *[other] cards to put on the bottom of your library
    }

# card from $player's library: a search through another player's library
# (Bribery), whose owner is named
# Arguments: player, count
NounCardsFromLibraryOf =
    { $count ->
        [one] card from { $player }'s library
       *[other] cards from { $player }'s library
    }

# Arguments: player, count
NounCardsFromLibraryOrGraveyardOf =
    { $count ->
        [one] card from { $player }'s library or graveyard
       *[other] cards from { $player }'s library or graveyard
    }

# card to put on top of $player's library, another player's
# Arguments: player, count
NounCardsToTopOf =
    { $count ->
        [one] card to put on top of { $player }'s library
       *[other] cards to put on top of { $player }'s library
    }

# card to put on the bottom of $player's library, another player's
# Arguments: player, count
NounCardsToBottomOf =
    { $count ->
        [one] card to put on the bottom of { $player }'s library
       *[other] cards to put on the bottom of { $player }'s library
    }

# card you may play this turn
# Arguments: count
NounCardsToPlay =
    { $count ->
        [one] card you may play this turn
       *[other] cards you may play this turn
    }

# card to put onto the battlefield
# Arguments: count
NounCardsToBattlefield =
    { $count ->
        [one] card to put onto the battlefield
       *[other] cards to put onto the battlefield
    }

# card to put into its owner's graveyard
# Arguments: count
NounCardsToGraveyard =
    { $count ->
        [one] card to put into its owner's graveyard
       *[other] cards to put into their owner's graveyard
    }

# A private library inspection is acknowledged without choosing a card.
InspectLibrary = Inspect the library cards, then confirm without selecting any.

# Instructions for the optional reveal-or-choose action.
BeholdInstructions = Choose a matching permanent you control or reveal a matching card from your hand.
BeholdOptionalInstructions = Choose a matching permanent you control or reveal a matching card from your hand. Confirm without a selection to decline.
# Arguments: mana
BeholdOrPayInstructions = Choose a matching permanent you control or reveal a matching card from your hand. Confirm without a selection to pay an additional { $mana } instead.

# Private hand inspection.
InspectHand = Look at the hand, then confirm when finished

# card for the first pile — the rest are the second
# Arguments: count
NounCardsForFirstPile =
    { $count ->
        [one] card for the first pile (the rest are the second)
       *[other] cards for the first pile (the rest are the second)
    }

# card from your graveyard — none searches the library instead
# Arguments: count
NounCardsFromGraveyard =
    { $count ->
        [one] card from your graveyard, or none to search your library
       *[other] cards from your graveyard, or none to search your library
    }

# card from outside the game
# Arguments: count
NounCardsOutside =
    { $count ->
        [one] card from outside the game
       *[other] cards from outside the game
    }

# permanent to sacrifice
# Arguments: count
NounPermanentsToSacrifice =
    { $count ->
        [one] permanent to sacrifice
       *[other] permanents to sacrifice
    }

# land from which to remove counters
# Arguments: count
NounLandsToRemoveCounters =
    { $count ->
        [one] land to remove counters from
       *[other] lands to remove counters from
    }

# land to keep
# Arguments: count
NounLandsToKeep =
    { $count ->
        [one] land to keep
       *[other] lands to keep
    }

# creature to keep
# Arguments: count
NounCreaturesToKeep =
    { $count ->
        [one] creature to keep
       *[other] creatures to keep
    }

# permanent to keep
# Arguments: count
NounPermanentsToKeep =
    { $count ->
        [one] permanent to keep
       *[other] permanents to keep
    }

# hand card to keep
# Arguments: count
NounCardsToKeep =
    { $count ->
        [one] hand card to keep
       *[other] hand cards to keep
    }

# card to discard
# Arguments: count
NounCardsToDiscard =
    { $count ->
        [one] card to discard
       *[other] cards to discard
    }

# untapped permanent to tap
# Arguments: count
NounPermanentsToTap =
    { $count ->
        [one] untapped permanent to tap
       *[other] untapped permanents to tap
    }

# permanent to return to its owner's hand
# Arguments: count
NounPermanentsToReturn =
    { $count ->
        [one] permanent to return to its owner's hand
       *[other] permanents to return to their owners' hands
    }

# card to exile from your graveyard
# Arguments: count
NounCardsToExile =
    { $count ->
        [one] card to exile from your graveyard
       *[other] cards to exile from your graveyard
    }

# permanent to remove a counter from
# Arguments: count
NounPermanentsToRemoveCounter =
    { $count ->
        [one] permanent to remove a counter from
       *[other] permanents to remove counters from
    }

# permanent to leave tapped
# Arguments: count
NounPermanentsToLeaveTapped =
    { $count ->
        [one] permanent to leave tapped
       *[other] permanents to leave tapped
    }

# object for $aura to enchant: card or token, not a target
# Arguments: aura, count
NounNewHostsFor =
    { $count ->
        [one] object for { $aura } to enchant
       *[other] objects for { $aura } to enchant
    }

# The Aura of a new-host question, where it cannot be named.
NounTheAura = the Aura

# permanent to copy (enter as a copy): a choice, not a target
# Arguments: count
NounPermanentsToCopy =
    { $count ->
        [one] permanent to copy
       *[other] permanents to copy
    }

# permanent to untap
# Arguments: count
NounPermanentsToUntap =
    { $count ->
        [one] permanent to untap
       *[other] permanents to untap
    }

# Optional disclosure of one already selected discard.
# Arguments: count
NounDiscardsToReveal =
    { $count ->
        [one] discard to reveal with Nephalia Academy (others stay hidden)
       *[other] discards to reveal with Nephalia Academy (others stay hidden)
    }

# Card to reveal.
# Arguments: count
NounCardsToReveal =
    { $count ->
        [one] card to reveal
       *[other] cards to reveal
    }

# Card in hand to reveal for amplify (CR 702.38a).
# Arguments: count
NounCardsToAmplify =
    { $count ->
        [one] card to reveal for amplify
       *[other] cards to reveal for amplify
    }

# Creature to sacrifice for devour (CR 702.82a).
# Arguments: count
NounCreaturesToDevour =
    { $count ->
        [one] creature to devour
       *[other] creatures to devour
    }

# Card to manifest for manifest dread (CR 701.62a).
# Arguments: count
NounCardsToManifest =
    { $count ->
        [one] card to manifest
       *[other] cards to manifest
    }

# Creature to become your Ring-bearer (CR 701.54a).
# Arguments: count
NounCreaturesForRingBearer =
    { $count ->
        [one] creature as your Ring-bearer
       *[other] creatures as your Ring-bearer
    }

# Card in hand to reveal for splice (CR 702.47a).
# Arguments: count
NounCardsToSplice =
    { $count ->
        [one] card to splice
       *[other] cards to splice
    }

# Creature to encode a cipher card onto (CR 702.99a).
# Arguments: count
NounCreatureForCipher =
    { $count ->
        [one] creature to encode onto
       *[other] creatures to encode onto
    }

# Permanent to exile for champion (CR 702.72a).
# Arguments: count
NounPermanentToChampion =
    { $count ->
        [one] permanent to champion
       *[other] permanents to champion
    }

# attacker to join the band (banding, CR 702.22c)
# Arguments: count
NounAttackersToBand =
    { $count ->
        [one] attacker to join the band
       *[other] attackers to join the band
    }

# creature for a pile (Camouflage, the pile unnamed)
# Arguments: count
NounCreaturesForPile =
    { $count ->
        [one] creature for this pile
       *[other] creatures for this pile
    }

# creature for pile $pile of $total (Camouflage: piles go to attackers at random)
# Arguments: pile, total, count
NounCreaturesForPileOf =
    { $count ->
        [one] creature for pile { $pile } of { $total } (each pile blocks an attacker chosen at random)
       *[other] creatures for pile { $pile } of { $total } (each pile blocks an attacker chosen at random)
    }

# creature for the "left" pile (Raging River; the rest go right)
# Arguments: count
NounCreaturesForLeft =
    { $count ->
        [one] creature for the "left" pile (the rest go right)
       *[other] creatures for the "left" pile (the rest go right)
    }

# Raging River: a label for an attacker, the pile that may block it
ChooseRiverLabel = Choose "left" (first) or "right": only that pile and fliers may block it

# Raging River: the label for the attacker named $attacker
# Arguments: attacker
ChooseRiverLabelFor = { $attacker }: choose "left" or "right"; only that pile and fliers may block it

# Left: $cards — the "left" pile's row of a Raging River label
# Arguments: cards
RiverLeftRow = Left: { $cards }

# Right: $cards — the "right" pile's row of a Raging River label
# Arguments: cards
RiverRightRow = Right: { $cards }

# attacker to block (False Orders' re-block, its blocker unnamed)
# Arguments: count
NounAttackersToBlock =
    { $count ->
        [one] attacker to block
       *[other] attackers to block
    }

# attacker for $blocker to block
# Arguments: blocker, count
NounAttackersForBlocker =
    { $count ->
        [one] attacker for { $blocker } to block
       *[other] attackers for { $blocker } to block
    }

# attacker to band with $leader (banding, CR 702.22c): the leader named
# Arguments: leader, count
NounAttackersToBandWith =
    { $count ->
        [one] attacker to band with { $leader }
       *[other] attackers to band with { $leader }
    }

# Convoke or waterbend: tap permanents to help pay.
#
# Neutral, because the question does not say which keyword asked it:
# both arrive as `TargetPrompt::Convoke`, and they tap different things
# (CR 702.51a creatures, CR 701.67a artifacts and creatures). The
# permanents it may tap are the lit ones, and naming a type here was
# wrong for one of the two.
TapToHelpPay = Tap permanents to help pay — each pays for one

# Delve: exile cards from your graveyard to help pay
DelveToHelpPay = Exile cards from your graveyard to help pay — each pays for one

# Crew N: tap creatures with total power $power or more
# Arguments: power
CrewWithPower = Crew { $power }: tap any number of your other untapped creatures with total power { $power } or more

# Saddle N: pay by tapping creatures with enough effective power.
# Arguments: power
SaddleWithPower = Saddle { $power }: tap any number of your other untapped creatures with total power { $power } or more

# Collect evidence N (CR 701.59a): exile cards from your graveyard with total mana value $mv or greater.
# Arguments: mv
CollectEvidenceWithManaValue = Collect evidence { $mv }: exile any number of cards with total mana value { $mv } or greater from your graveyard

# Choose up to $count $noun
# Arguments: count, noun
ChooseUpTo = Choose up to { $count } { $noun }

# A resolving effect changes one target at a time.
ChooseNewTarget = Choose a new target

# Selecting nothing preserves the current target of the spell or copy.
ChooseNewTargetOrKeep = Choose a new target, or keep this target without selecting one

# Identifies the current target before asking whether to change it.
# Arguments: position, total, target, question
RetargetContext = Target { $position } of { $total }: { $target }. { $question }

# An exact former target, without exposing its internal version number.
TargetBeforeZoneChange = before it changed zones

# A returned card must be chosen anew to replace its earlier identity.
TargetReturnedHint = To target a returned card, select it again below.

# Identifies the original target without repeating selection instructions.
# Arguments: position, total, target
RetargetOriginal = Previous target { $position } of { $total }: { $target }

# A former object target may no longer be visible in the current view.
PreviousTarget = previous target

# Confirm an optional retarget with no selected replacement.
KeepCurrentTarget = Keep current target

# Confirm a selected replacement target.
ChangeTarget = Change target

# The shelf's question while a copy's targets are asked one by one and
# this one may be kept. `$position` of `$total`.
# Arguments: position, total
RetargetKeepOrChange = Target { $position } of { $total }: keep it, or choose a new one

# The same, for a target that may not be kept (another target of the
# copy already holds it, or the engine asks for a new one).
# Arguments: position, total
RetargetMustChange = Target { $position } of { $total }: choose a new one

# Keep this target and every later one of the copy that may be kept;
# `$count` is how many that is at most, this one included.
# Arguments: count
KeepRemainingTargets = Keep all remaining ({ $count })

# Keep the current targets of this copy and of every later copy the same
# trigger makes (storm, replicate): one press for the whole batch of copies.
KeepTargetsForAllCopies = Keep for all copies

# Optional payment permits only zero or the entire tap group.
# Arguments: count
ChooseExactlyOrNoTaps =
    { $count ->
        [one] Choose exactly { $count } permanent to tap, or choose none
       *[other] Choose exactly { $count } permanents to tap, or choose none
    }

# Choose $count $noun
# Arguments: count, noun
ChooseExactly = Choose { $count } { $noun }

# Choose $min–$max $noun
# Arguments: min, max, noun
ChooseBetween = Choose { $min }–{ $max } { $noun }

# Choose a creature type
ChooseCreatureType = Choose a creature type

# Choose a basic land type (Phantasmal Terrain)
ChooseBasicLandType = Choose a basic land type

# Choose a land type, including nonbasic land subtypes
ChooseLandType = Choose a land type

# Choose a card type (Serra's Emissary)
ChooseCardType = Choose a card type

# Choose a card name (Pithing Needle)
ChooseCardName = Choose a card name

# Under the name chooser's box while no name is chosen.
NameChooserHint = Type a name, then click it or press Enter.

# Under the name chooser's box: which name is chosen, and how it is sent.
# Arguments: name
NameChosenHint = “{ $name }” is chosen: press Enter, or click it, to name it.

# Choose a colour
ChooseColour = Choose a colour

# One or several colours selected during resolution.
ChooseColours = Choose the colour or colours

# Counter amount chosen while an effect resolves.
# Arguments: counter, min, max
ChooseCounters = How many { $counter }? ({ $min }–{ $max })

# Counter amount with the recipient named.
# Arguments: counter, target, min, max
ChooseCountersNamed = How many { $counter } on { $target }? ({ $min }–{ $max })

# Starting chapter chosen as a Saga with read ahead enters (CR 702.155b).
# Arguments: min, max
ChooseReadAheadChapter = Read ahead: choose starting chapter ({ $min }–{ $max })

# Starting chapter with the Saga named.
# Arguments: target, min, max
ChooseReadAheadChapterNamed = Read ahead for { $target }: choose starting chapter ({ $min }–{ $max })

# Choose a number ($min–$max)
# Arguments: min, max
ChooseNumberIn = Choose a number ({ $min }–{ $max })

# A number with no upper bound anybody could use: the engine left it open
# and the table could not work out what the seat can pay.
# Arguments: min
ChooseNumberFrom = Choose a number ({ $min } or more)

# One target's share of damage divided as the player chooses (Fury).
# Arguments: position, total, remaining, min, max
DamageShare = Damage to target { $position } of { $total }, { $remaining } left to divide ({ $min }–{ $max })

# One target's share of counters distributed as the player chooses (CR 601.2d).
# Arguments: counter, position, total, remaining, min, max
CounterShare = { $counter } to target { $position } of { $total }, { $remaining } left to distribute ({ $min }–{ $max })

# The same share when the target object can be named.
# Arguments: counter, target, position, total, remaining, min, max
CounterShareNamed = { $counter } on { $target } ({ $position } of { $total }), { $remaining } left to distribute ({ $min }–{ $max })

# One creature's share of combat damage this player divides
# (CR 510.1c–d, 702.22j–k), when the creatures cannot be named.
# Arguments: position, total, remaining, min, max
CombatDamageShare = Combat damage to creature { $position } of { $total }, { $remaining } left to divide ({ $min }–{ $max })

# The same share, naming the creature dealing the damage and the one
# the share goes to.
# Arguments: source, recipient, position, total, remaining, min, max
CombatDamageShareNamed = Combat damage from { $source } to { $recipient } ({ $position } of { $total }), { $remaining } left to divide ({ $min }–{ $max })

# What follows either share while the attacker's trample can still reach past
# its blockers (CR 702.19b): what is lethal to this creature, and what happens
# to the rest. It starts with its own dash because it is added after the share.
# Arguments: lethal
CombatDamageTrample = – { $lethal } is lethal here. Once every blocker has lethal, the rest tramples over to what it attacks.

# Replicate $cost: pay it how many times? ($min–$max)
# Arguments: cost, min, max
ReplicateHowOften = Replicate { $cost }: pay it how many times? ({ $min }–{ $max })

# Multikicker $cost: pay it how many times? ($min–$max)
# Arguments: cost, min, max
MultikickerHowOften = Multikicker { $cost }: pay it how many times? ({ $min }–{ $max })

# Squad $price: pay it how many times? ($min–$max)
# Arguments: price, min, max
SquadHowOften = Squad { $price }: pay it how many times? ({ $min }–{ $max })

# The buyback question. $price is the whole cost, one or more of the
# price phrases below joined by commas.
EchoesRunWorkshop = The Wayfarer's Workshop
# Arguments: library, sideboard
EchoesRunDeckCount = Library { $library } / 39 · Commander 1 · Sideboard { $sideboard } / 5
EchoesRunDeckRules = 40 cards including your commander. One of each nonbasic across all zones, in your commander's colours. Your run's cards only; basic lands are unlimited.
EchoesRunDeckInvalid = Complete the 39-card library and remove cards outside your commander's colour identity before saving.
EchoesRunCommander = Commander
EchoesRunLibrary = Library
EchoesRunSideboard = Sideboard
EchoesRunTableItems = Run items
EchoesRunTableHint = Hover for details. Click an available item to choose its ability. Only your own potion stock is visible.
EchoesRunOpponent = Opponent
EchoesRunNoEquipment = No equipment
TowerRuleUpkeepLife = At the beginning of your upkeep, you gain 1 life.
TowerRuleCreatureLife = Whenever a creature you control enters, you gain 1 life.
TowerRuleLifeDrain = Whenever you gain life, each opponent loses 1 life.
TowerRuleUpkeepScry = At the beginning of your upkeep, scry 1.
TowerRuleLoot = { "{2}" }: Draw a card, then discard a card. Activate only once each turn from the command zone.
TowerRuleDrawLife = Whenever you draw a card, you gain 1 life.
TowerRuleFilter = { "{1}" }: Add one mana of any color. Activate only once each turn from the command zone.
TowerRuleFirstSpellDraw = Whenever you cast your first noncreature spell each turn, draw a card.
TowerRuleTokenLife = Whenever a creature token you control enters, you gain 1 life.
TowerRuleTokensPlusOne = Creature tokens you control get +1/+1.
TowerRuleTokensTrample = Creature tokens you control have trample.
TowerRulePaidDraw = { "{2}" }, Pay 2 life: Draw a card. Activate only once each turn from the command zone.
TowerRuleUpkeepDraw = At the beginning of your upkeep, draw a card.
TowerRuleUpkeepPlant = At the beginning of your upkeep, create a 1/1 green Plant creature token.
TowerRuleTokensToughness = Creature tokens you control get +0/+1.
TowerRuleUpkeepCharge = At the beginning of your upkeep, put a charge counter on this item.
TowerRuleUpkeepTwoLife = At the beginning of your upkeep, you gain 2 life.
TowerRuleDrawDrain = Whenever you draw a card, each opponent loses 1 life.
TowerRuleTokensHaste = Creature tokens you control have haste.
TowerRuleTokensVigilance = Creature tokens you control have vigilance.
TowerRuleTokensLifelink = Creature tokens you control have lifelink.
TowerRuleDeathLife = Whenever a creature you control dies, you gain 1 life.
TowerRuleSpellLife = Whenever you cast a noncreature spell, you gain 1 life.
TowerRuleSpellPlant = Whenever you cast a noncreature spell, create a 1/1 green Plant creature token.
TowerRuleDeathDraw = Whenever a nontoken creature you control dies, draw a card.
TowerRuleVigilance = Creatures you control have vigilance.
TowerRuleLifelink = Creatures you control have lifelink.
TowerRuleHexproof = Creatures you control have hexproof.
# Arguments: count
TowerRulePlants = At the beginning of your upkeep, create { $count } 1/1 green Plant creature tokens.
# Arguments: life
TowerRuleGainUpkeep = At the beginning of your upkeep, you gain { $life } life.
# Arguments: life
TowerRuleGainCreature = Whenever a creature you control enters, you gain { $life } life.
TowerRuleLifeCharge = Whenever you gain life, put a charge counter on this item.
# Arguments: damage
TowerRuleDamage = Remove two charge counters: This item deals { $damage } damage to any target.
# Arguments: mana
TowerRuleDrawCost = { $mana }, Pay 2 life: Draw a card.
# Arguments: mana, count
TowerRuleCradle = Whenever you gain life, you may pay { $mana }. If you do, create { $count } 1/1 green Plant creature tokens.
# Arguments: power, toughness
TowerRuleBanner = Creature tokens you control get +{ $power }/+{ $toughness }.
TowerRuleDeathCharge = Whenever a creature token you control dies, put a charge counter on this item.
# Arguments: count, mana
TowerRuleStoredMana = Remove { $count } charge counters: Add { $mana }.
TowerRuleTokenCharge = Whenever a creature token you control enters, put a charge counter on this item.
# Arguments: life
TowerRuleSpellDrain = Whenever you cast a noncreature spell, each opponent loses { $life } life.
TowerRuleDrawCharge = Whenever you draw a card, put a charge counter on this item.
# Arguments: count
TowerRuleScry = Remove three charge counters: Scry { $count }. Activate from the command zone.
# Arguments: life
TowerRuleDeathDrain = Whenever a nontoken creature you control dies, each opponent loses { $life } life.
TowerRuleSpellCharge = Whenever you cast a noncreature spell, put a charge counter on this item.
# Arguments: count
TowerRuleStoredAny = Remove { $count } charge counters: Add one mana of any color.
# Arguments: toughness
TowerRuleAegis = Creatures you control get +0/+{ $toughness }.
TowerRuleActivate = Activate from the command zone.
TowerRuleOnce = Activate only once each turn from the command zone.

# The quiet line at the foot of a Tower item's overlay, beside a Shift key:
# holding Shift shows the item at every level.
TowerLevelsHint = Compare levels

# The tag on the item's own level in that comparison.
TowerLevelCurrent = current

# Under a later level in that comparison, after what it changes and adds:
# how many of the level before's lines it keeps unchanged.
# Arguments: count
TowerLevelsKept =
    { $count ->
        [one] and one line as before
       *[other] and { $count } lines as before
    }

TowerRuleHealing = Remove a charge: You gain 5 life. Activate from the command zone.
TowerRuleMana = Remove a charge: Add one mana of any color. Activate from the command zone.
EchoesRunFinished = This expedition is complete. Your achievements remain; the next run starts with a fresh deck, empty inventory and starting gold.
EchoesRunStarterFormat = 39 cards + commander · empty inventory · first shop
EchoesRunChoose = Choose deck
EchoesRunEmmara = Build a token army
EchoesRunElas = Sacrifice, drain and recover
EchoesRunTalrand = Spells become flying allies
EchoesRunSlimefoot = Grow, sacrifice, regrow
EchoesRunPia = Artifacts fuel your assault
EchoesPlanLands = Turn lands and mana into your advantage
EchoesPlanEquipment = Equip your hero and draw new options
EchoesPlanCounters = Small counters, powerful chain reactions
EchoesPlanAngels = Build a mighty army above the clouds
EchoesPlanElves = Help your elves grow stronger together
EchoesPlanGoblins = Many small goblins, one explosive plan
EchoesPlanEnchantments = Weave enchantments into powerful synergies
EchoesPlanGraveyard = Make your graveyard a second hand
EchoesPlanReturns = Let your allies make their entrance again
EchoesPlanCombat = Bring strong creatures and decisive attacks
EchoesPlanControl = Find answers and win through endurance
EchoesPlanLife = Gain life and outlast your opponent
EchoesPlanStorm = Chain spells and use every spark of mana
EchoesPlanLegends = Unite legendary allies beneath one banner
EchoesRunEquipmentHint = Right-click to equip or store. Drag onto a slot to swap.
EchoesRunBagEmpty = Your inventory is empty. Purchased items appear here.
EchoesRunNewest = Newest
EchoesRunFamily = Item family
EchoesRunRarity = Rarity
EchoesRunGroups = Group items
EchoesRunPrevious = Previous
EchoesRunNext = Next
# Arguments: page, pages
EchoesRunPage = Page { $page } / { $pages }
EchoesRunPotions = Supplies
EchoesRunPotionsHint = Potions can be used during a duel. They last only for this run.
EchoesRunEquip = Equip / store
EchoesRunUpgrade = Ascend to Mythic Rare
EchoesRunSold = Sold
EchoesRunFull = All six equipment slots are occupied. Drag onto a slot to swap, or store an equipped item first.
EchoesRunShelfHint = Three identical items combine automatically. Freeze the shelf to keep unsold offers for the next visit.

# Arguments: price
BuybackAsk = Buyback: { $price }? The spell comes back to your hand as it resolves.

# Pay one specific kicker cost of a spell with more than one kicker cost.
# Arguments: price
KickerOptionAsk = Pay kicker cost { $price }?

BargainAsk = Bargain: sacrifice an artifact, enchantment, or token?

# Offspring question (CR 702.175a).
# Arguments: price
OffspringAsk = Offspring: { $price }? Create a 1/1 token copy when it enters.

# Casualty question (CR 702.153a).
# Arguments: power
CasualtyAsk = Casualty { $power }: sacrifice a creature with power { $power } or greater to copy this spell?

# Conspire question (CR 702.78a).
ConspireAsk = Conspire: tap two matching untapped creatures to copy this spell?

# Tribute question (CR 702.104a).
# Arguments: count, counter
TributeAsk = Tribute { $count }: put { $count } { $counter } on it as it enters?

# Gift a card question (CR 702.174a).
GiftAskCard = Gift a card: promise an opponent a card?

# Gift a Food question (CR 702.174a).
GiftAskFood = Gift a Food: promise an opponent a Food token?

# Gift a tapped Fish question (CR 702.174a).
GiftAskTappedFish = Gift a tapped Fish: promise an opponent a tapped 1/1 blue Fish token?

# Gift a Treasure question (CR 702.174a).
GiftAskTreasure = Gift a Treasure: promise an opponent a Treasure token?

# Gift an Octopus question (CR 702.174a).
GiftAskOctopus = Gift an Octopus: promise an opponent an 8/8 blue Octopus token?

# Gift an extra turn question (CR 702.174a).
GiftAskExtraTurn = Gift an extra turn: promise an opponent an extra turn?

# Combat damage as though unblocked question (CR 510.1c).
AssignDamageAsThoughUnblocked = Assign combat damage as though unblocked? If the defender left combat, this assigns no damage.

# Endure N question (CR 701.63a).
# Arguments: count
EndureAsk =
    { $count ->
        [one] Endure 1: put a +1/+1 counter on it instead of creating a 1/1 white Spirit token?
       *[other] Endure { $count }: put { $count } +1/+1 counters on it instead of creating a { $count }/{ $count } white Spirit token?
    }

# Part of a buyback price: life.
# Arguments: amount
BuybackPriceLife = pay { $amount } life

# Part of a buyback price: permanents to sacrifice.
# Arguments: count
BuybackPriceSacrifice =
    { $count ->
        [one] sacrifice a permanent
       *[other] sacrifice { $count } permanents
    }

# Part of a buyback price: cards the player chooses.
# Arguments: count
BuybackPriceDiscard =
    { $count ->
        [one] discard a card
       *[other] discard { $count } cards
    }

# Part of a buyback price: cards discarded at random.
# Arguments: count
BuybackPriceDiscardRandom =
    { $count ->
        [one] discard a card at random
       *[other] discard { $count } cards at random
    }

# Beside a spell on the stack: its buyback cost was paid.
StackBoughtBack = Buyback paid: returns to hand as it resolves

# Beside a spell on the stack: how many times it was kicked.
# Arguments: count
StackKicked =
    { $count ->
        [one] Kicked
       *[other] Kicked { $count } times
    }

# Choose a player
ChoosePlayer = Choose a player

# Choose how to cast
ChooseHowToCast = Choose how to cast

# A "choose one" whose rows are modes and nothing else: a modal spell's, or
# a triggered or activated ability's, where nothing is being cast.
ChooseMode = Choose a mode
ChooseCardAction = Choose what to do with this card
CastNormally = Cast
SuspendCard = Suspend

# Choose a pile to put into your hand (Fact or Fiction)
ChoosePileForHand = Choose a pile for your hand; the other goes to your graveyard

# Pile $pile: $cards — one row of a pile choice
# Arguments: pile, cards
PileRow = Pile { $pile }: { $cards }

# no cards — an empty pile's row
EmptyPile = no cards

# Mode $number
#
# Only where a mode has no printed sentence: a modal trigger that states
# its choice inside one sentence, or a mode that declines.
# Arguments: number
CastModeNumber = Mode { $number }

# Back face
CastBackFace = Back face

# Play as a land
CastLandFace = Play as a land

# Miracle
CastMiracle = Miracle

# Madness
CastMadness = Madness

# Flashback
CastFlashback = Flashback

# Foretell, both the special action and the later alternative cast
CastForetell = Foretell

# Plot alternative cast from exile (CR 702.170d)
CastPlot = Plot

# Impending alternative cast (CR 702.176a)
CastImpending = Impending

# Awaken alternative cast (CR 702.113a)
CastAwaken = Awaken

# Beam me up's casting option.
CastBeamMeUp = Beam me up

# Mayhem's graveyard casting option (CR 702.187a).
CastMayhem = Mayhem

# Agadeem's Awakening target constraint.
DifferentManaValues = Choose targets with different mana values

# Dash (CR 702.109a), the keyword as the German printing names it
CastDash = Dash

# Blitz (CR 702.152a), the keyword as the German printing names it
CastBlitz = Blitz

# Warp (CR 702.185a), cast from hand for its warp cost
CastWarp = Warp

# Sneak (CR 702.190a), cast during declare blockers by returning an unblocked attacker
CastSneak = Sneak

# Emerge (CR 702.119a), the keyword as the German printing names it
CastEmerge = Emerge

# Fuse (CR 702.102a), cast both halves of a split card from hand
CastFused = Fuse

# Mutate (CR 702.140a), the keyword as the German printing names it
CastMutate = Mutate

# Bestow (CR 702.103), the keyword as the German printing names it
CastBestow = Bestow

# Jump-start (CR 702.133a), the keyword as the German printing names it
CastJumpStart = Jump-start

# Retrace (CR 702.81a), cast from graveyard by discarding a land card
CastRetrace = Retrace

# Riot as-enters choice (CR 702.136a), unnamed permanent fallback
RiotAsk = Riot: enter with a +1/+1 counter? (No gives haste instead)

# Riot as-enters choice (CR 702.136a), naming the entering permanent
# Arguments: permanent
RiotAskNamed = Riot ({ $permanent }): enter with a +1/+1 counter? (No gives haste instead)

# Unleash as-enters choice (CR 702.98a), unnamed permanent fallback
UnleashAsk = Unleash: enter with a +1/+1 counter? (Can't block with a +1/+1 counter)

# Unleash as-enters choice (CR 702.98a), naming the entering permanent
# Arguments: permanent
UnleashAskNamed = Unleash ({ $permanent }): enter with a +1/+1 counter? (Can't block with a +1/+1 counter)

# Suspected battlefield designation label (CR 701.60)
HudSuspected = Suspected

# A permanent an effect keeps from untapping during its controller's next
# untap step (CR 502.3), such as after Ojutai, Soul of Winter's trigger
HudDoesNotUntap = Doesn't untap

# Alternative additional cost branch choice (CR 118.8)
ChooseFirstCostBranchAsk = Pay the first cost option? ("No" pays the second option instead.)

# Pre-game opening-hand battlefield action (CR 103.6a)
OpeningHandBattlefieldAsk = Opening hand: begin the game with this card on the battlefield?

# Pre-game opening-hand reveal action (CR 103.6b)
OpeningHandRevealAsk = Opening hand: reveal this card from your opening hand?

# Escape (CR 702.138a), the keyword as the German printing names it
CastEscape = Escape

# Cast the visible library top, paying its mana value in life instead of mana.
# Arguments: life
CastLibraryTopLife = Library top: pay { $life } life instead of its mana cost

# Choose the source of a casting permission.
CastPermission = Use this casting permission

# A casting permission without a limited allowance.
CastPermissionUnlimited = Use an unrestricted casting permission

# Click a card in your hand
HintClickHand = Click a card in your hand

# Click what you are choosing
HintClickBoard = Click what you are choosing

# Type to narrow the list
HintTypeToFilter = Type to narrow the list

# A permanent's label: it has lost all its abilities (report 21).
NoAbilities = No abilities

# A leveler's label, short (report 30). `$level` is its level.
# Arguments: level
LevelShort = LV { $level }

# A generic level, in full.
# Arguments: level
LevelLong = Level { $level }

# A permanent's Class designation (CR 717).
# Arguments: level
ClassLevel = Class level { $level }

# The permanent reached a different Class level.
# Arguments: object, level
LogClassLevel = { $object } reached Class level { $level }

# Optional additional vote (`Modifier::AdditionalVotes { optional: true }`, CR 701.38c).
AdditionalVoteAsk = Vote an additional time?
SearchLibraryAsk = Search your library and shuffle it afterward? Choose No to search only your graveyard.

# What an empty search box in the question's sheet says (report 16).
FilterPlaceholder = type to search…

# Put these in order
PutInOrder = Put these in order

# The first card in a graveyard ordering will be on top of the others.
OrderGraveyard = Order graveyard cards: first card on top

# Put these back on top: the first is the new top card
OrderOnTop = Put these back on top: the first is the new top card

# Put these on the bottom: the last is the bottom card
OrderOnBottom = Put these on the bottom: the last is the bottom card

# Put these back on top of another player's library (Architects of Will
# aimed at them): the first is the new top card. `$player` is whose
# library it is, named as every other seat is named.
# Arguments: player
OrderOnTopOf = Put these back on top of { $player }'s library: the first is the new top card

# Put these on the bottom of another player's library: the last is the
# bottom card. `$player` is whose library it is.
# Arguments: player
OrderOnBottomOf = Put these on the bottom of { $player }'s library: the last is the bottom card

# CR 603.3b: several triggered abilities go on the stack at once, and their
# controller chooses the order. The first in the row resolves first.
TriggerOrderPrompt = Order your triggers: the first resolves first

# A scry (CR 701.22a): the looked-at cards go back on top or under the
# library, each pile in an order.
ScryPrompt = Scry: keep cards on top or put them on the bottom

# The top of another player's library, asked the way a scry is asked
# (Jace, the Mind Sculptor's +2) but no scry, which is of one's own
# library (CR 701.22a): the cards stay on top of it or go under it.
# `$player` is whose library it is.
# Arguments: player
LookAtTopOf = { $player }'s library: keep cards on top or put them on the bottom

# The shared surveil/explore choice: keep cards on top or put them into
# the graveyard, without labeling either operation as the other mechanic.
SurveilPrompt = Keep cards on top or put them into your graveyard

# Library of Leng: cards an effect makes you discard go into the
# graveyard, or on top of your library in an order.
DiscardToLibraryPrompt = Discard: into your graveyard, or on top of your library instead

# The game is over
TheGameIsOver = The game is over

# Pay $amount life? Otherwise it enters tapped
# Arguments: amount
PayLifeOrTapped = Pay { $amount } life? Otherwise it enters tapped

# One-spell spending permission, restricted to the printed mana cost.
UseManaAnyType = Use North Star to pay this spell’s mana cost with mana of any type? Additional costs still apply normally.

# Pay the additional cost?
PayAdditionalCost = Pay the additional cost?

# Optional life payment for a resolving ability.
# Arguments: amount
PayLife = Pay { $amount } life?

# Optional life payment for the one permanent named $permanent (Cleansing:
# "destroy that land unless any player pays 1 life", asked land by land).
# Arguments: amount, permanent
PayLifeFor = Pay { $amount } life for { $permanent }?

# The same life payment for another player's permanent, named with whose it is
# ($player, the seat's name): Cleansing asks every player for every land.
# Arguments: amount, permanent, player
PayLifeForTheirs = Pay { $amount } life for { $player }'s { $permanent }?

# Pay {$mana}?
# Arguments: mana
PayTax = Pay {"{"}{ $mana }{"}"}?

# Pay a price with colour in it; the cost renders its own braces.
# Arguments: cost
PayMana = Pay { $cost }?

# Pay both parts of one optional price.
# Arguments: cost, life
PayManaAndLife = Pay { $cost } and { $life } life?

# Choose one replacement; declining does not permit untapping.
# Arguments: count, counters
RemoveCountersInsteadOfUntapping = Remove { $count } { $counters } instead of untapping? No chooses another replacement.

# The player may activate mana abilities before paying a pact.
# Arguments: cost
PayPact = Pact: pay { $cost }. Make mana now? If you decline or finish without enough mana, you lose the game.

# Cast it for its miracle cost?
CastForMiracle = Cast it for its miracle cost?

# A revealed miracle card's trigger on the stack, whether the card prints the keyword or was granted it.
MiracleStackAbility = Miracle. You may cast the revealed card for its miracle cost.

# The first card drawn this turn may be revealed as it is drawn; the cast is a later, separate question.
RevealForMiracle = Reveal the drawn card for miracle? You choose whether to cast it later.

# Arguments: card
RevealNamedForMiracle = Reveal { $card } for miracle? You choose whether to cast it later.

# Cast it for its madness cost, or put it into your graveyard?
CastForMadness = Cast it for its madness cost, or put it into your graveyard?

# Cast it without paying its mana cost? (cascade)
CastWithoutPaying = Cast it without paying its mana cost?

# Cast it now, paying its mana cost? (Conduit of Worlds)
CastPaying = Cast it now, paying its mana cost? You make the mana first.

# $player offers a draw. Accept?
#
# Named rather than passive, and the name is the whole of the repair:
# at a duel "a draw was offered" is obvious, and at a table of four it
# is a question nobody can answer.
# Arguments: player
DrawOfferedBy = { $player } offers a draw. Accept?

# Put your commander into the command zone?
CommanderToCommandZone = Put your commander into the command zone?

# Command zone instead of your hand? (CR 903.9b)
CommanderInsteadOfHand = Your commander would go to your hand. Command zone instead?

# Command zone instead of your library? (CR 903.9b)
CommanderInsteadOfLibrary = Your commander would go into your library. Command zone instead?

# Choose a one-shot regeneration shield instead of the permanent's own regeneration.
UseRegenerationShield = Use up a regeneration shield? No uses the permanent's own regeneration and keeps the shield.

# Choose a shield counter instead of an applicable regeneration replacement.
UseShieldCounter = Use a shield counter instead of regeneration?

# Choose damage clearing instead of another destruction replacement.
UseDamageClearingReplacement = Replace destruction by removing all marked damage? No uses another applicable replacement.

# Order an additive counter replacement; declining applies another replacement first.
# Arguments: count
ApplyAdditionalCountersNext =
    Apply { $count } { $count ->
        [one] additional counter
       *[other] additional counters
    } of each kind next? No applies another replacement first.

# Apply an entry replacement that adds a specified counter kind.
# Arguments: count, kind
ApplyAdditionalCountersOfKindNext = Apply { $count } additional { $kind } next? No applies another replacement first.

# Continue removing counters of another kind, or stop the instruction.
# Arguments: count
ContinueRemovingCounters =
    Remove up to { $count ->
        [one] one more counter
       *[other] { $count } more counters
    }? No stops the removal.

# Use the optional part of this ability? ("you may …")
UseTheOptionalAbility = This ability is optional. Use it?

# Your card goes into your library: the top, or the bottom? (Subtlety)
TopOfLibraryOrBottom = Your card goes into your library. On top? (No puts it on the bottom.)
ClashPutOnBottom = Put the revealed card on the bottom of your library? (No leaves it on top.)

# One card of a named card type into the hand, or none (Atraxa).
# Arguments: card_type
TakeOneOfType = Put up to one { $card_type } card into your hand

# Cast the discovered card for free, or take it into the hand?
CastDiscovered = You discovered this card. Cast it without paying its mana cost? (No puts it into your hand.)

# A turn replacement with an explicit turn cost, not a free optional effect.
SkipTurnToUntap = Skip this turn to untap this permanent?

# Liar's Pendulum: the guess whether the player has a card with the name
# just chosen in hand. Yes guesses it is there.
# Arguments: player
GuessNamedCardInHand = Guess: does { $player } have a card with the chosen name in hand?

# Liar's Pendulum: reveal your hand after $player guessed you have the chosen
# card in hand; if that guess was wrong, you draw a card.
# Arguments: player
RevealHandForGuessInHand = { $player } guessed you have the named card in hand. Reveal your hand? (If wrong, you draw a card.)

# Liar's Pendulum: reveal your hand after $player guessed you do not have the
# chosen card in hand; if that guess was wrong, you draw a card.
# Arguments: player
RevealHandForGuessNotInHand = { $player } guessed you do not have the named card in hand. Reveal your hand? (If wrong, you draw a card.)

# Yes or no?
YesOrNo = Yes or no?

# Offer a draw
OfferADraw = Offer a draw

# Concede
Concede = Concede

# A lobby row's button: watch a running table (`docs/protocol.md`
# §"Spectators").
Watch = Watch

# The game menu's way out for a spectator.
StopWatching = Stop watching

# How many watch a table. `$count` the count.
# Arguments: count
SpectatorCount = { $count } watching

# A new room's option: whether players without a chair may watch.
TableWatchOn = Spectators allowed
# Spectator toggle, disabled.
TableWatchOff = Spectators not allowed

# The lobby's line after a spectator leaves a table.
StoppedWatching = You stopped watching

# The table's badge for a spectator: nothing here is theirs to play.
YouAreWatching = You are watching

# Concede, armed and waiting for the second press.
ConcedeConfirm = Concede? Press again

# Concede while this seat makes another player's decisions (CR 724.5):
# it concedes only this seat's own game, never the controlled player's
# (CR 724.6), and says so.
ConcedeYourself = Concede yourself

# The same, armed and waiting for the second press.
ConcedeYourselfConfirm = Concede yourself? Press again

# The game menu's way up from a running table without conceding
# (report 33).
LeaveTable = Leave the table

# The lobby's note after a player left a running table from its menu.
LeftTheTable = You left the table

# Leaving the table, armed: the second press leaves. As short as
# `ConcedeConfirm`; what leaving does stands under it.
LeaveTableConfirm = Leave? Press again

# Under it at a networked table: the house plays the chair on.
LeaveTableCost = The house plays on for you.

# Under it in a game this client hosts offline: it ends with it.
LeaveTableCostOffline = This game ends.

# Under it in a Tower Mode duel: leaving pauses the table without conceding.
LeaveTableCostTower = The duel pauses. You can return anytime.

# The lobby’s note after a player stepped away from an active Tower duel.
LeftTowerTable = Tower duel paused — you can return to the table anytime.

# The game log panel's title (#262). Not a `Log…` phrase: those are the
# book's own sentences, which `gamelog` writes; these are the panel's.
GameLogTitle = Game log

# The game log panel before its first line has arrived.
GameLogEmpty = Nothing has happened yet

# The game log panel has been scrolled up, and lines arrived under it.
GameLogNewBelow = New lines below

# The same pill on a list scrolled well up with nothing new under it:
# pressing it goes back to the newest line.
GameLogLatest = Back to the latest

# A folded turn's heading in the game log says how many lines the turn
# holds (feedback of 24.10.2026); a press on it opens the turn.
# Arguments: count
GameLogTurnLines = { $count ->
        [one] { $count } line
       *[other] { $count } lines
    }

# The head of the sheet that holds up cards another seat revealed.
# `$player` is the seat's name. Present tense, unlike the log's line: the
# sheet stands while the cards are being shown (CR 701.20a).
# Arguments: player
RevealedBy = { $player } reveals

# Under that head: how many more reveals wait behind this one.
# Arguments: count
RevealedWaiting = { $count } more to come

# Under that head, while nothing waits: how to see a card larger.
RevealedHint = Point at a card to enlarge it

# The reveal sheet's answer while more reveals wait behind it: puts
# this one away and stands the next one up.
RevealNext = Next

# The reveal sheet's answer for the last reveal standing: puts it away.
RevealDone = Done

# The indicator that says this seat is not being asked right now.
HoldingPriority = Not asking you

# The button that cancels a running hold.
HoldRelease = Ask me again

# The armed button for a spell or a land: pressing it sends the card.
ArmedPlay = Play this card

# Explicit confirmation of the ability shown in the retained dialog.
ArmedActivate = Activate ability

# The armed button for suspending a card whose cost still has to be tapped.
#
# `$cost` is the suspend cost, drawn as pips — and it is the *suspend* cost, which is a different number from the
# card's own: Ancestral Vision prints no mana cost and suspends for
# `{U}`.
# Arguments: cost
ArmedSuspend = Pay { $cost } and suspend

# The zone dialog's badge on a suspended card in exile, in the zone's
# place: how many time counters it still has. As long as the longest zone
# name at most, the badge is that wide.
# Arguments: count
TraySuspended = Suspended { $count }

# Confirm a suspend action with no outstanding mana payment.
ArmedSuspendNow = Suspend this card

# Confirm foretell's {2} special action, with or without automatic taps.
# Arguments: cost
ArmedForetell = Pay { $cost } and foretell
ArmedForetellNow = Foretell this card

# The button that puts an armed deed back, with nothing sent.
ArmedCancel = Not yet

# Aim next
AimNext = Aim next

# Attack
Attack = Attack

# Block
Block = Block

# None
DeclareNone = None

# Keep
KeepHand = Keep

# Mulligan
TakeMulligan = Mulligan

# Target selection explanation or explicit shortcut.
# Arguments: source
TargetingFor = Targets for { $source }

# Target selection explanation or explicit shortcut.
TargetingSecond = Second target clause

# Target selection explanation or explicit shortcut.
# Exact target count, available choices and current selection.
# Arguments: min, max, count, selected
TargetingExactly =
    Selected: { $selected }/{ $min } • { $count } { $count ->
        [one] available target
       *[other] available targets
    }

# Permitted target range and current selection.
# Arguments: min, max, count, selected
TargetingChoices =
    Choose { $min }–{ $max } • { $count } { $count ->
        [one] legal choice
       *[other] legal choices
    } • { $selected } selected

# Target selection explanation or explicit shortcut.
# Arguments: count
TargetingBatch = Confirm for all { $count }

# Target selection explanation or explicit shortcut.
# Arguments: count
TargetingBatchHint = { $count } identical triggers waiting. Confirm once, or use this selection for all { $count }.

# Target selection explanation or explicit shortcut.
# Arguments: targets
TargetingSelected = Selected: { $targets }

# Clear the target list's controller filter.
TargetingAllSeats = All players

# Caption over the target list's controller filter, where it is shown.
TargetingShowFrom = Show the targets of

# Caption over the target list itself, under the controller filter.
TargetingTargets = Targets

# What tells two targets of the same name apart in the target list, beside
# their power and toughness: "Optimistic Scavenger (3/2, attacking) — You".
TargetAttacking = attacking
TargetBlocking = blocking
TargetTapped = tapped

# Current page and total legal choices in the filtered list.
# Arguments: first, last, total
TargetingPage = Choices { $first }–{ $last } of { $total }. You can also select on the table.

# Cast with its optional additional kicker cost paid.
CastKicked = With kicker

# Cast with its optional additional cost paid (CR 118.8b).
CastOptionalCost = With additional cost

# Cast with the optional additional cost that grants flash (CR 702.8a).
CastOptionalFlash = With flash

# Cast face down using disguise.
CastDisguise = Disguise — 2/2, ward {"{"}2{"}"}

# Cast face down using morph.
CastMorph = Morph — 2/2 face down

# Face-up special action.
TurnFaceUp = Turn face up

# Plot special action from hand (CR 702.170a).
PlotCard = Plot

# Unlock $door: a Room's special action, naming the door it opens.
# Arguments: door
UnlockDoor = Unlock { $door }

# Cast using prototype characteristics.
CastPrototype = Prototype

# Confirm the current selection.
ConfirmOk = OK

# Pass
PassPriority = Pass

# Skip the rest of the turn
SkipTheTurn = Skip turn

# Hold priority until the stack is empty — the ledge's own button.
#
# [`Phrase::ActHoldForStack`] is the same hold *described* in the
# keyboard menu, where a line has room to say what a key does. This is
# the label on a 28-pixel button, so it says what pressing it does and
# nothing else.
ResolveTheStack = Resolve the stack

# Day
DesignationDay = Day

# Night
DesignationNight = Night

# In order
SortByPlace = In order

# By name
SortByName = By name

# By cost
SortByCost = By cost

# By type
SortByType = By type

# Token
IsToken = Token

# Your move
YourMove = Your move

# You may respond
#
# The same priority window, on somebody else's turn. "Your move" there
# reads as "it is your turn", which it is not.
YouMayRespond = You may respond

# Resolve the stack while retaining manual choices.
StackRun = Resolve stack

# Stack automation control.
StackRunTo = Resolve up to selection

# Stack automation control.
StackStopHint = Stop before the marked ability. Click again to clear.

# Stack automation control.
StackSelectHint = Select an entry to stop before it.

# Stack automation control.
StackAbilityPolicy = For this card ability

# Stack automation control.
StackAlwaysPass = Always pass

# Stack automation control.
StackAsk = Always ask

# Stack automation control.
StackAlwaysYes = Always yes

# Stack automation control.
StackAlwaysNo = Always no

# Stack automation control.
StackResetRules = Reset ability automation

# Stack automation control.
StackNoPolicy = This entry has no reusable card ability.

# Stack automation control.
StackPolicyHint = Targets and payments still require your decision.

# Stack panel title.
# Arguments: card, number
StackRuleName = { $card } · Ability { $number }

# Holographic card finish.
FinishHolographic = Holographic

# Glitter card finish.
FinishGlitter = Glitter

# Galaxy card finish.
FinishGalaxy = Galaxy

# Stack panel title.
StackTitle = Stack

# Spell
StackSpell = Spell

# Ability
StackAbilityBare = Ability

# Ability · $source
# Arguments: source
StackAbility = Ability · { $source }

# +$count more
# Arguments: count
StackMore = +{ $count } more

# Seat $seat
# Arguments: seat
SeatNumbered = Seat { $seat }

# You ($player)
# Arguments: player
YouNamed = You ({ $player })

# You
You = You

# Aimed at $target ($position of $total)
# Arguments: target, position, total
AimedAt = Aimed at { $target } ({ $position } of { $total })

# $count declared
# Arguments: count
DeclaredCount = { $count } declared

# $defender: $count attacking, $unblocked damage unblocked (power, not creatures)
# Arguments: defender, count, unblocked
IncomingAt = { $defender }: { $count } attacking, { $unblocked } damage unblocked

# you
IncomingYou = you

# a seat
ASeat = a seat

# a permanent
APermanent = a permanent

# nothing
AimingAtNothing = nothing

# YOU
RailYou = YOU

# OPPONENT
RailOpponent = OPPONENT

# Connection lost — reconnecting…
#
# Said for the first [`crate::reconnect::Retry::PATIENCE`] seconds of a
# drop — or for the whole of it, at a table that hands no chair over and
# at one this client was never told the window of.
# [`crate::reconnect::Window`] is which, and it is the only sentence
# that is true at all three.
#
# The wording is deliberately not "the game is over": the table is still
# there and the seat is resumed from where it left off. What it used to
# give as the reason was that "the engine's decision clock does not run
# for a seat with no socket" — true, and the wrong clock. The
# **reconnect** clock is running the whole time this is on screen, and
# when it expires the house takes the chair. That is why this sentence
# is the short one now and does not stand alone for two minutes.
LinkLost = Connection lost — reconnecting…

# Still reconnecting — the house will answer for your seat until you are back.
#
# The second form, once a drop has outlived
# [`crate::reconnect::Retry::PATIENCE`]. It says the consequence the
# first one leaves out: `Session::stand_in` gives the chair to the
# house after `HouseRules::reconnect_window_secs`, and `hand_back`
# returns it the moment the player is attached again.
#
# **The tense is still the finding, and half its reason has gone.** "The
# house *is* playing your seat" is the sentence this obviously wants and
# is the one thing that cannot be written: a client is disconnected for
# exactly the span it would have to count, so the moment of the handover
# is not observable from here however much it knows. That part has not
# changed. What has is that the window itself **is** known now —
# `GameStatic::reconnect_secs` since `VIEW_VERSION` 26 — so this is no
# longer shown at a table where the handover is not coming at all, and
# no longer shown late at one whose window is shorter than the cap.
# "Will answer" is true whenever it is on screen, which is what
# [`crate::reconnect::Retry::brief`] is for.
#
# The German says it in the present, which is not a drift: German
# present carries the near future, and "wird … antworten" reads as a
# prediction where the English "will" reads as a rule.
#
# Since 10.10.2026 the house sits down only while another player is at
# the table, after the table's wait (`$wait`, m:ss, counted from the
# loss); alone with the house the game pauses instead
# ([`Phrase::LinkPaused`]).
# Arguments: wait
LinkStandIn = Still reconnecting — the table waits { $wait } for you, then the house plays your seat until you are back.

# Still reconnecting, at a table with no other player: nothing moves
# until this seat is back.
LinkPaused = Still reconnecting — the game is paused until you are back.

# The banner over the table while another player's connection is lost:
# `$player` the player, `$wait` what is left of the table's wait (m:ss),
# ticking once a second.
# Arguments: player, wait
LostWaiting = { $player } lost the connection – waiting { $wait }

# The banner while a lost player's game is paused (nobody else at the
# table but this seat's own view, e.g. a teammate's spectator).
# Arguments: player
LostPaused = { $player } lost the connection – the game is paused until they are back

# The banner once the wait is out: the house plays the chair until its
# player is back.
# Arguments: player
LostHousePlays = The house AI plays for { $player }

# The table cannot be reached. Rejoin from the lobby.
#
# After the retry schedule runs out. "That game no longer exists" reaches
# a client as a refusal string rather than as a state it can match on, so
# this is what a client says when it cannot tell the two apart.
LinkGaveUp = The table cannot be reached. Rejoin from the lobby.

# After the retry schedule runs out with the table refusing this seat's
# ticket on every dial: the sign-in behind the seat ended, or the chair was
# taken up on another device. Signing in again offers the chair back.
LinkSignInEnded = The table no longer takes this seat from here: your sign-in ended, or the seat was taken up on another device. Sign in again in the lobby to return.

# The table refused this client's protocol, and speaks a newer one
# (#271). No numbers: the log has both, and the player can act only on
# which side is behind.
ClientOutdated = Your client is out of date: update it to join.

# The table refused this client's protocol, and speaks an older one
# (#271).
TableOlder = This table runs an older version than your client.

# A card has no candidate satisfying its required targets (#112).
CardHasNoTarget = Nothing left for this card to target

# Timing prevents playing a card (#112).
CardWrongTime = This card cannot be played in this window

# A card pressed by a player whose decisions another player is making.
CardDecidedForYou = Someone else is making your decisions right now

# A "choose one" spell whose printed-price mode has no legal target,
# so only its mode with a price of its own (overload) can be cast, and
# the mana in reach does not pay that price (#00).
OnlyDearerModeLeft = No legal target for its normal mode, so only its costlier mode (such as overload) can be cast, and your mana does not pay for that

# The current resources do not cover the card's costs (#112).
CardCostsUnavailable = The resources to pay for this card are not available

# The engine no longer offers that.
#
# An armed deed re-checked against the current `LegalActions` and gone:
# the question moved on between the tap that armed it and the tap that
# would have sent it. Deliberately not an apology and not a diagnosis —
# the player's next action is to look at what is offered now.
DeedWithdrawn = The engine no longer offers that

# The engine no longer offers that way of casting it.
#
# The same, one level in: the card is still castable and the *mode*
# picked out of `ChooseCastMode` is not, which is a different sentence
# because the card is still worth looking at.
CastModeWithdrawn = The engine no longer offers that way of casting it

# A land the plan counted on can no longer be tapped.
#
# One of six a mana run gives up with. They are six sentences and not
# one, because each names a different thing to do next, which is the
# only justification a refusal has for existing: a land that went away
# means tap something else, a spell that is no longer castable means
# the mana is floating and the turn is not lost.
PlanLandGone = A land the plan counted on can no longer be tapped

# That source cannot make the colour the plan wanted.
PlanColourGone = That source cannot make the colour the plan wanted

# The mana is up but the spell is not castable.
PlanSpellRefused = The mana is up but the spell is not castable

# The mana is up but the card cannot be suspended.
PlanSuspendRefused = The mana is up but the card cannot be suspended

# The mana is up but foretell's special action is no longer legal.
PlanForetellRefused = The mana is up but the card cannot be foretold

# The run lost the card it was paying for.
PlanCardGone = The run lost the card it was paying for

# The game asked something else.
#
# A mana ability does not use the stack, so priority never leaves the
# seat in the middle of a plan (CR 605.3a); a different question means
# the game moved on without this client and the plan is void.
PlanQuestionChanged = The game asked something else

# Mana pool
ManaPool = Mana pool

# A seat's plate and chip, said in words (tooltip, accessible name).
# Arguments: amount
PlateLife = { $amount } life

# Cards in a seat's hand.
# Arguments: count
PlateHand = { $count } in hand

# Cards in a seat's library.
# Arguments: count
PlateLibrary = { $count } in library

# Cards in a seat's graveyard.
# Arguments: count
PlateGraveyard = { $count } in graveyard

# Cards in a seat's public exile.
# Arguments: count
PlateExile = { $count } in exile

# Poison counters on a seat.
# Arguments: count
PlatePoison = { $count } poison

# Public radiation counter total.
# Arguments: count
PlateRad = { $count } radiation

# Optional energy payment.
# Arguments: count
PayEnergy =
    { $count ->
        [one] Pay { $count } energy counter?
       *[other] Pay { $count } energy counters?
    }

# Proliferate adds every counter kind, including harmful ones.
# Arguments: player
ProliferatePlayer = Give { $player } one additional counter of each kind already present?

# Singular proliferate selection.
# Arguments: count
NounProliferatePermanents =
    { $count ->
        [one] permanent to give one more counter of each kind
       *[other] permanents to give one more counter of each kind
    }

# Public speed after starting engines.
# Arguments: speed
PlateSpeed = Speed { $speed }/4

# Four speed, enabling max-speed abilities.
PlateMaxSpeed = Max speed (4/4)

# Public energy counter total.
# Arguments: count
PlateEnergy = { $count } energy

# The most combat damage one commander has dealt a seat.
# Arguments: amount
PlateCommander = { $amount } commander damage

# The monarch designation (CR 726), beside the crown.
PlateMonarch = Monarch

# The initiative designation (CR 725), beside the compass.
PlateInitiative = Initiative

# A seat that is out of the game.
PlateLost = Out of the game

# The seat whose turn it is (the ☀ tag's words).
PlateTurn = Active player

# The seat the table waits for (the ⌛ tag's words).
PlateWaiting = Decision pending

# Badge on the player whose turn is in progress (not merely priority).
ActiveTurn = Turn

# The creature type publicly named for this permanent.
# Arguments: subtype
ChosenType = Chosen: { $subtype }

# The card name publicly chosen for this permanent (Pithing Needle).
# Arguments: card
ChosenName = Named: { $card }

# The bounded number publicly chosen for this permanent.
# Arguments: number
ChosenNumber = Chosen: { $number }

# A Room's doors still locked, by name.
# Arguments: doors
LockedDoors = Locked: { $doors }

# Tap for $mana, spendable only on some spells
#
# Cavern of Souls and its kin. The label has to say *both* halves: a
# button reading only "Tap for WUBRG" beside another reading "Tap for
# {C}" is two offers a player cannot tell apart, and the restricted one
# is usually the reason the land is in the deck.
# Arguments: mana
TapForRestricted = Tap for { $mana } (restricted)

# Tap for X mana ($mana)
#
# Harabaz Druid: *"add X mana of any one color, where X is the number of
# Allies you control"*. The `X` is the card's own letter and is left
# standing, because what it comes to is the engine's arithmetic and no
# client counts it — what the row can say honestly is that the amount is
# a count, and which colours it is a count of. Without it the ability
# fell back to its cost and drew a row reading "{T}" beside a cost
# column reading "{T}".
# Arguments: mana
TapForVariable = Tap for X mana ({ $mana })

# to confirm
#
# The footer while a row is armed, beside a keycap carrying that row's
# digit — the key that armed it is the key that sends it, and there is
# no second confirm key to learn. The digit used to be `{0}` inside this
# sentence; it is drawn as the key it is now, so the phrase is the word
# that goes with the cap and nothing else.
#
# It read "again", which is true of the gesture and silent about the
# consequence. This half of the footer is the only place the sheet says
# that the next press *sends* something, so it says that instead.
SheetPressAgain = to confirm

# A digit picks
#
# The same footer with nothing armed, and the one half that carries no
# cap: the sentence is about *any* digit, and a key drawn there would
# name the first row rather than the gesture. It names the gesture
# rather than a range, because how many rows there are is on the sheet
# already.
SheetDigitPicks = A digit picks

# close
#
# The other end of the footer, beside the cap for the key itself. The
# key's own name is never translated and never spelled here: it comes
# from `prefs::Chord::display`, the same reader the settings screen
# draws every binding with.
SheetCloses = close

# More — page $page of $total
#
# The tenth row, which exists only for a permanent with more than nine
# things to do: a land under a Chromatic Lantern is granted a mana
# ability on top of whatever it prints. It carries `0` rather than a
# digit, being the one key on that row of the keyboard that names no
# ability.
# Arguments: page, total
SheetMorePage = More — page { $page } of { $total }

# Tap for $mana
# Arguments: mana
TapFor = Tap for { $mana }

# any color
#
# What the *cards* say. Five discs in a row is not "any colour" — it is
# five claims a player has to add up — and a land that makes all five is
# making one offer, not five.
AnyColor = any color

# $list or $last
#
# The tail of a list of colours a source may choose between. Two or
# three symbols read at a glance where five do not, which is why this
# exists beside [`Phrase::AnyColor`] rather than instead of it.
# Arguments: list, last
OrLast = { $list } or { $last }

# Granted ability
#
# An ability another permanent handed this one. It has no position on
# the card to be numbered by, so "Ability 1" would be a lie about a
# printed ability that is also there.
GrantedAbility = Granted ability

# The head of the sheet under a permanent's preview that lists what
# other permanents have granted it, one grantor's sentence a paragraph.
GrantedAbilities = Granted abilities

# Rules text unavailable
NoRulesTextHere = Rules text unavailable

# Under what a token's text face can say: how many of its abilities have
# no sentence written down in this build (the rest is shown).
# Arguments: count
TokenAbilitiesUnwritten =
    { $count ->
        [one] { $count } more ability not written out here
       *[other] { $count } more abilities not written out here
    }

# Startup and game preparation use the same original portal scene.
ArrivalLogin = At the threshold

# The table is being prepared beneath the cover.
ArrivalTable = One table. A new story.

# Preparation failed; the player can leave the table.
ArrivalHeld = The journey is on hold

# The prepared destination is being revealed.
ArrivalPortal = The portal opens

# Counts human seats that have acknowledged render readiness.
# Arguments: count, total
ArrivalPlayers = Waiting for the table  ·  { $count } / { $total } ready

# Time until the synchronized portal departure.
# Arguments: seconds
ArrivalCountdown = Table ready · Entering in { $seconds } s

ArrivalPreparing = Preparing

ArrivalSeatReady = Ready

ArrivalSeatAi = AI player

# Public team number.
# Arguments: number
ArrivalTeam = Team { $number }

ArrivalPrivateDeck = Deck details private

ArrivalDeckUndisclosed = Deck details unavailable

ArrivalDeckRating = Deck rating estimate

ArrivalWaiting = At the table

# Second line of the card when a format has a confirmed player rating.
# Arguments: rank, elo
ArrivalStanding = { $rank } · { $elo } Elo

# Required fonts and local assets.
ArrivalWorld = Awakening the world

# All initial gateway probes, including failed replies.
ArrivalGateways = Checking gateways

# Opening snapshot and visible card textures.
ArrivalCards = Preparing cards and table

# The render thread is preparing the covered scene.
ArrivalGraphics = Setting the scene

# Local preparation has completed.
ArrivalReady = Everything is ready

# The three chapters of the game entrance.
ArrivalTableSteps = PREPARE    ·    GATHER    ·    ENTER

# The three chapters of startup.
ArrivalLoginSteps = WORLD    ·    CONNECTION    ·    ARRIVAL

# Cancel preparation, including a failed connection.
ArrivalLeave = Return to lobby  ·  Esc

# Direct seat launches have no lobby to return to.
ArrivalLeaveTable = Leave table  ·  Esc

# A recoverable preparation timeout.
ArrivalTimeout = Loading could not finish. Check the connection and try again.

# Required local files are missing; the default font keeps this readable.
ArrivalAssetsFailed = Required interface files could not load. Please restart or reinstall the client.

# A failed render pipeline cannot safely reveal the scene.
ArrivalGraphicsFailed = The graphics could not be prepared. Please restart the client.

# Taking your seat
VeilTakingSeat = Taking your seat

# Talking to the gateway
VeilTalking = Talking to the gateway

# The same veil offline, where there is nobody to talk to.
VeilWorking = One moment

# A chair that plays for nobody but itself.
SeatSideNone = no team

# A chair's team, by number.
# Arguments: team
SeatSide = team { $team }

# The game is over and this seat won it.
YouWon = You won

# The game is over and this seat did not.
YouLost = You lost

# The game is over and this seat's team won it.
# Arguments: team
YourTeamWon = Team { $team } wins — yours

# The game is over and another team won it.
# Arguments: team
TheirTeamWon = Team { $team } wins

# Nobody won.
TheGameIsADraw = The game is a draw

# The end screen's verdict for a game an admin ended (beta.8): nobody
# won or lost.
GameClosedVerdict = The game was ended

# The line under it: `$reason` the admin's reason.
# Arguments: reason
GameClosedReason = An admin ended it: { $reason }
# A local engine interruption is technical, with no winner or loser.
LocalGameInterruptedVerdict = Game interrupted
LocalGameInterrupted = The local game could not continue. No win or loss was recorded. You can return to the lobby.

# Why a game ended: one seat outlived every other
# (`EndReason::LastPlayerStanding`).
EndedLastPlayer = Only one player left in the game

# Why a game ended: one team outlived every other
# (`EndReason::LastTeamStanding`).
EndedLastTeam = Only one team left in the game

# Why a game ended: a card or an emblem declared a winner
# (`EndReason::EffectWin`).
EndedByEffect = An effect decided it

# Why the reading seat lost: its life total (`LossCause::Life`,
# CR 104.3b).
#
# Every loss line is in the past tense and says only what
# `SeatView::loss` records: the rule that took the seat out, never how
# it got there.
LostLifeYou = Your life fell to 0 or less

# Why another seat lost: its life total. `$player` is the seat's name.
# Arguments: player
LostLifeOther = { $player }'s life fell to 0 or less

# Why the reading seat lost: a draw from an empty library
# (`LossCause::EmptyDraw`, CR 104.3c).
LostEmptyDrawYou = You tried to draw from an empty library

# Why another seat lost: a draw from an empty library.
# Arguments: player
LostEmptyDrawOther = { $player } tried to draw from an empty library

# Why the reading seat lost: poison (`LossCause::Poison`, CR 104.3d).
LostPoisonYou = You had ten or more poison counters

# Why another seat lost: poison.
# Arguments: player
LostPoisonOther = { $player } had ten or more poison counters

# Why the reading seat lost: one commander's combat damage
# (`LossCause::CommanderDamage`, CR 903.10a).
LostCommanderDamageYou = You took 21 or more combat damage from one commander

# Why another seat lost: one commander's combat damage.
# Arguments: player
LostCommanderDamageOther = { $player } took 21 or more combat damage from one commander

# Why the reading seat lost: it conceded (`LossCause::Conceded`,
# CR 104.3a).
LostConcededYou = You conceded

# Why another seat lost: it conceded.
# Arguments: player
LostConcededOther = { $player } conceded

# Why the reading seat lost: an effect said so (`LossCause::Effect`,
# CR 104.3e), such as a pact left unpaid.
LostEffectYou = An effect made you lose

# Why another seat lost: an effect said so.
# Arguments: player
LostEffectOther = An effect made { $player } lose

# The reading seat's clock answered its last decision
# (`HouseAnswer::Clock`): the socket was there and the time ran out.
# Beside a loss, this is a game lost to the clock.
HouseClockYou = Your time ran out, and the house answered your last decision

# Another seat's clock answered its last decision.
# Arguments: player
HouseClockOther = { $player }'s time ran out, and the house answered their last decision

# The house answered the reading seat's last decision while it had no
# socket (`HouseAnswer::StandIn`).
HouseStandInYou = You were not connected, and the house answered your last decision

# The house answered another seat's last decision while it had no
# socket.
# Arguments: player
HouseStandInOther = { $player } was not connected, and the house answered their last decision

# The gateway did not answer at all. `$error` is the transport's word.
# Arguments: error
GatewayNoAnswer = the gateway did not answer: { $error }

# It answered, but with a bare status. `$status` is that status.
# Arguments: status
GatewayAnswered = the gateway answered { $status }

# The offline duel could not be opened.
NoOfflineDuel = could not start the offline duel

# Leaving the builder would drop an edit.
UnsavedChanges = unsaved changes — press again to leave

# The deck already holds as many of that card as it may.
NoRoomForCopy = no room for another copy of that

# The table could not be reached. `$error` is what went wrong.
# Arguments: error
CouldNotReachTable = could not reach the table: { $error }

# Cards the engine is showing this seat — a search, a scry, a reveal.
BrowseLooking = Shown

# The zone sheet's name for a card still in this seat's own hand.
BrowseHand = Hand

# Offered battlefield cards inside a mixed-zone question.
BrowseBattlefield = Battlefield

# A graveyard.
BrowseGraveyard = Graveyard

# A public exile pile.
BrowseExile = Exile

# A command zone.
BrowseCommand = Command

# The tab that shows every zone at once.
BrowseAll = All

# A zone with nothing in it, or a filter that matched nothing.
BrowseEmpty = nothing here

# The search box above the list.
#
# It said "by name" until the box learned the query language, which was
# a placeholder telling the player the box could do less than it can:
# a bare word reaches the type line too, and `t:creature pow>=4` works
# here. What it names is what a *bare* word looks at, because that is
# the reading a player gets without being taught anything.
BrowseFilter = Name, type…

# How much of the answer is assembled, when the question takes a range.
# `$count` is how many are chosen, `$max` the most it will take.
# Arguments: count, max
BrowseTallyUpTo = { $count } of up to { $max } chosen

# The same, for a question that names one number. `$count` of `$max`.
# Arguments: count, max
BrowseTallyExact = { $count } of { $max } chosen

# Sends the answer the dialog has assembled.
BrowseConfirm = Confirm

# The footer's word on its keys: `$tick` ticks the focused row, `$send`
# sends what is ticked; each the player's own key.
# Arguments: tick, send
BrowseKeysHint = { $tick } ticks a row · { $send } confirms

# The gear inside a search box, and the heading over what it opens.
FilterBuild = Set up the filter

# The row at the foot of the list that adds another condition.
FilterAdd = Add a condition…

# Closes the builder. The string is already in the box, so there is
# nothing for this to confirm.
FilterDone = Done

# Empties the builder, and with it the box.
FilterClear = Clear

# Beside a branch the controls cannot take apart.
FilterAsTyped = as typed

# One line under the rows when any of them asks something this list
# cannot answer. One line and not one per row: it is the same fact.
FilterUnanswerable = A condition cannot be checked here — the list stays empty while it stands.

# Chips are narrowing this list as well: $chips
# Arguments: chips
FilterAlsoChips = Chips are narrowing this list as well: { $chips }

# Arguments: types
NameOnlyTypes = This question takes only: { $types }

# Arguments: types
NameNoTypes = This question leaves out: { $types }

# Playable only
FilterChipPlayable = playable only

# mana value `$mana_value`
# Arguments: mana_value
FilterChipCmc = mana value { $mana_value }

# mana value `$mana_value` or more
# Arguments: mana_value
FilterChipCmcUp = mana value { $mana_value } or more

# The five kinds of condition, which are the five kinds of control.
FilterKindText = Text

# A condition about colours.
FilterKindColor = Colour

# A condition about a number.
FilterKindNumber = Number

# A condition about a yes-or-no property.
FilterKindFlag = Property

# A condition about a mana cost.
FilterKindCost = Cost

# A bare word, which looks at every line of the card.
FilterKeyLoose = Anywhere

# The card's name.
FilterKeyName = Name

# The whole name and nothing else.
FilterKeyExact = Exact name

# What the card says.
FilterKeyOracle = Rules text

# The type line.
FilterKeyType = Type

# The card's own colours.
FilterKeyColor = Colour

# Its colour identity (CR 903.4).
FilterKeyIdentity = Colour identity

# The symbols of its mana cost.
FilterKeyMana = Mana cost

# Its mana value.
FilterKeyManaValue = Mana value

# Printed power.
FilterKeyPower = Power

# Printed toughness.
FilterKeyToughness = Toughness

# Printed starting loyalty.
FilterKeyLoyalty = Loyalty

# A condition chosen from a list: a printing's rarity or set, or a format.
FilterKindPrinting = Printing, format and list

# A printing's rarity.
FilterKeyRarity = Rarity

# A printing's set.
FilterKeySet = Set

# The format lets the card be played. A restricted card counts.
FilterKeyFormat = Legal in

# The format bans the card.
FilterKeyBanned = Banned in

# The format allows one copy.
FilterKeyRestricted = Restricted in

# Under a row asking for rarity, set or format, and over an empty list, on a
# list without the gateway's table: offline, or at a gateway with no catalog.
FilterNoPoolFacts = Rarity, set and format need the gateway's card catalog, which is not available here. The list stays empty while such a condition stands.

# The six rarities, as a filter row offers them.
RarityCommon = Common
RarityUncommon = Uncommon
RarityRare = Rare
RaritySpecial = Special
RarityMythic = Mythic
RarityBonus = Bonus

# Formats a card can be legal in, as a filter row offers them. A format the
# gateway knows and this list does not is shown by its key.
PlayFormatAlchemy = Alchemy
PlayFormatBrawl = Brawl
PlayFormatCommander = Commander
PlayFormatCompetitiveBrawl = Competitive Brawl
PlayFormatDuel = Duel Commander
PlayFormatFuture = Future Standard
PlayFormatGladiator = Gladiator
PlayFormatHistoric = Historic
PlayFormatLegacy = Legacy
PlayFormatModern = Modern
PlayFormatOathbreaker = Oathbreaker
PlayFormatOldschool = Old School
PlayFormatPauper = Pauper
PlayFormatPauperCommander = Pauper Commander
PlayFormatPenny = Penny Dreadful
PlayFormatPioneer = Pioneer
PlayFormatPredh = PreDH
PlayFormatPremodern = Premodern
PlayFormatStandard = Standard
PlayFormatStandardBrawl = Standard Brawl
PlayFormatTimeless = Timeless
PlayFormatTlr = Tiny Leaders Reborn
PlayFormatVintage = Vintage

# A colour reading: the card has these and may have others.
FilterAtLeast = at least

# A colour reading: the card has these and no others.
FilterExactly = exactly

# A colour reading: the card has no colour outside these.
FilterAtMost = at most

# What a colon means on a mana cost.
FilterContains = contains

# Swaps the colour pips for a number of them.
FilterCount = Count

# More than one colour, whatever they are.
FilterMulticolor = multicoloured

# An even mana value.
FilterEven = even

# An odd one.
FilterOdd = odd

# A card this build can actually play.
FlagPlayable = playable

# A card that may lead a commander deck.
#
# Not `IsCommander`, which is the deck builder saying that *this* card
# is the one — it carries a tick for that reason and a filter label
# must not.
FlagCommander = commander

# A basic land.
FlagBasic = basic land

# A card with two faces.
FlagDfc = double-faced

# Sends the *empty* answer, which is the only way out a question whose
# minimum is zero has — there is no cancel action on the wire.
#
# It said `Cancel` / `Abbrechen` until somebody read it out loud. The
# word was a small lie and the code already knew it: the handler clears
# the selection and then **confirms**, so a player who believed they had
# backed out of the question had in fact answered it, and the game had
# moved on without them. Naming the answer instead of the gesture is the
# fix — a button on a question says what it sends.
BrowseNone = None

# How an ordering is answered.
BrowseOrderHint = tap a card, then the card it goes in front of or a pile's end

# An arrangement's pile that goes back on top of the library, its
# first card the new top card.
ArrangeLibraryTop = On top of the library

# An arrangement's pile of triggered abilities going on the stack, its first
# entry the one that resolves first.
ArrangeStack = Onto the stack

# An arrangement's pile that goes under the library, its last card the
# new bottom card.
ArrangeLibraryBottom = Under the library

# An arrangement's pile that goes into the graveyard.
ArrangeGraveyard = Into the graveyard

# An arrangement's pile that goes back on top of another player's library
# (Architects of Will aimed at them), its first card the new top card.
# `$player` is whose library it is.
# Arguments: player
ArrangeLibraryTopOf = On top of { $player }'s library

# An arrangement's pile that goes under another player's library, its last
# card the new bottom card. `$player` is whose library it is.
# Arguments: player
ArrangeLibraryBottomOf = Under { $player }'s library

# The cards of an arrangement not yet put in any pile.
ArrangeUnplaced = Not placed yet

# The end of a pile, while a card is held: a tap puts it there.
ArrangePutHere = Put it here

# A pile nothing has been put in yet, while no card is held.
ArrangeEmptyPile = Empty

# A zone belonging to a seat. `$zone` is the zone, `$player` the seat.
# Arguments: zone, player
BrowseZoneOf = { $zone } · { $player }

# A zone tab with how many cards are in it. `$label` is the zone's name,
# `$count` the count.
#
# Bracketed on purpose: the sheet's own typography greys what a sentence
# says in brackets, and a count is exactly that kind of aside — a fact
# the pile itself already shows, riding along beside the name rather
# than being part of it. It is also the one thing the deleted pile chips
# said that nothing else on the sheet did.
# Arguments: label, count
BrowseTabCount = { $label } ({ $count })

# A card a seat may not see.
LogACard = a card

# A face-down card a seat may not look at (CR 708.5).
LogAFaceDownCard = a face-down card

# A planeswalker attacked that the reading seat's view no longer shows.
LogAPlaneswalker = a planeswalker

# A battle attacked that the reading seat's view no longer shows.
LogABattle = a battle

# Public designation, independent of a battle's controller.
# Arguments: player
BattleProtectedBy = Protected by { $player }

# Current defense, including zero while its defeat trigger is pending.
# Arguments: defense
BattleDefense = Defense { $defense }

# A target's share of the damage a spell on the stack divides, announced as
# it was cast (CR 601.2d), drawn beside that target.
# Arguments: amount
StackDividedDamage = { $amount } damage

# The last two names of a list, joined.
# Arguments: list, last
LogAnd = { $list } and { $last }

# The reading seat inside a list of winners, never first.
LogYouInList = you

# A line that happened more than once in a row. `$line` is the line, `$count`
# how many times.
# Arguments: line, count
LogRepeated = { $line } (×{ $count })

# The heading of the reading seat's own turn. `$turn` is the turn number.
# Arguments: player, turn
LogTurnYou = Turn { $turn } · your turn

# The heading of another seat's turn.
# Arguments: player, turn
LogTurn = Turn { $turn } · { $player }

# The reading seat took a mulligan.
# Arguments: player, unused_1, unused_2, unused_3, unused_4, unused_5, unused_6, you_subject
LogMulliganYou = { $you_subject } took a mulligan

# Another seat took a mulligan.
# Arguments: player
LogMulligan = { $player } took a mulligan

# The reading seat kept one card. `$count` is the count.
# Arguments: player, count, unused_2, unused_3, unused_4, unused_5, unused_6, you_subject
LogKeptCardsYou =
    { $count ->
        [one] { $you_subject } kept { $count } card
       *[other] { $you_subject } kept { $count } cards
    }

# Another seat kept one card.
# Arguments: player, count
LogKeptCards =
    { $count ->
        [one] { $player } kept { $count } card
       *[other] { $player } kept { $count } cards
    }

# The decision clock passed priority for the reading seat.
# Arguments: player, unused_1, unused_2, unused_3, unused_4, unused_5, unused_6, you_subject
LogTimedPassedYou = { $you_subject } ran out of time and passed

# The decision clock passed priority for another seat.
# Arguments: player
LogTimedPassed = { $player } ran out of time and passed

# The decision clock kept the reading seat's opening hand.
# Arguments: player, unused_1, unused_2, unused_3, unused_4, unused_5, unused_6, you_subject
LogTimedKeptYou = { $you_subject } ran out of time and kept your hand

# The decision clock kept another seat's opening hand.
# Arguments: player
LogTimedKept = { $player } ran out of time and kept their hand

# The decision clock declared no attackers for the reading seat.
# Arguments: player, unused_1, unused_2, unused_3, unused_4, unused_5, unused_6, you_subject
LogTimedNoAttackersYou = { $you_subject } ran out of time and did not attack

# The decision clock declared no attackers for another seat.
# Arguments: player
LogTimedNoAttackers = { $player } ran out of time and did not attack

# The decision clock declared no blockers for the reading seat.
# Arguments: player, unused_1, unused_2, unused_3, unused_4, unused_5, unused_6, you_subject
LogTimedNoBlockersYou = { $you_subject } ran out of time and did not block

# The decision clock declared no blockers for another seat.
# Arguments: player
LogTimedNoBlockers = { $player } ran out of time and did not block

# The decision clock said no for the reading seat.
# Arguments: player, unused_1, unused_2, unused_3, unused_4, unused_5, unused_6, you_subject
LogTimedDeclinedYou = { $you_subject } ran out of time and declined

# The decision clock said no for another seat.
# Arguments: player
LogTimedDeclined = { $player } ran out of time and declined

# The house chose for the reading seat when its clock ran out.
# Arguments: player, unused_1, unused_2, unused_3, unused_4, unused_5, unused_6, you_subject, you_object
LogTimedChosenYou = { $you_subject } ran out of time and the house chose for { $you_object }

# The house chose for another seat when its clock ran out.
# Arguments: player
LogTimedChosen = { $player } ran out of time and the house chose for them

# The house sat down at the reading seat's chair.
# Arguments: player, unused_1, unused_2, unused_3, unused_4, unused_5, unused_6, you_subject
LogStandInYou = { $you_subject } went away and the house took over your seat

# The house sat down at another seat's chair.
# Arguments: player
LogStandIn = { $player } went away and the house took over their seat

# The reading seat lost its connection; `$wait` is how long the table
# waits (m:ss) before the house takes the chair.
# Arguments: player, wait, unused_2, unused_3, unused_4, unused_5, unused_6, you_subject
LogConnectionLostYou = { $you_subject } lost the connection – the table waited { $wait } before the house would take over

# Another seat lost its connection; `$wait` as above.
# Arguments: player, wait
LogConnectionLost = { $player } lost the connection – waiting { $wait } for them to reconnect

# The reading seat lost its connection, and nobody else is at the
# table: the game is paused.
# Arguments: player, unused_1, unused_2, unused_3, unused_4, unused_5, unused_6, you_subject
LogConnectionLostPausedYou = { $you_subject } lost the connection – the game was paused until the connection was back

# Another seat lost its connection with nobody else at the table.
# Arguments: player
LogConnectionLostPaused = { $player } lost the connection – the game is paused until they reconnect

# The reading seat is back at its chair.
# Arguments: player, unused_1, unused_2, unused_3, unused_4, unused_5, unused_6, you_subject
LogReturnedYou = { $you_subject } came back

# Another seat is back at its chair.
# Arguments: player
LogReturned = { $player } came back

# The reading seat played a land. `$land` is the land.
# Arguments: player, land, from, unused_3, unused_4, unused_5, unused_6, you_subject
LogLandPlayedYou = { $you_subject } played { $land }{ $from }

# Another seat played a land.
# Arguments: player, land, from
LogLandPlayed = { $player } played { $land }{ $from }

# The reading seat cast a spell. `$spell` is the spell.
# Arguments: player, spell, from, unused_3, unused_4, unused_5, unused_6, you_subject
LogCastYou = { $you_subject } cast { $spell }{ $from }

# Another seat cast a spell.
# Arguments: player, spell, from
LogCast = { $player } cast { $spell }{ $from }

# An ability the reading seat controls went on the stack. `$source` is its
# source. Activated or triggered, which the line cannot tell: its
# controller puts either on the stack (CR 602.2a, CR 603.3).
# Arguments: player, source, unused_2, unused_3, unused_4, unused_5, unused_6, you_subject
LogAbilityYou = { $you_subject } put an ability of { $source } on the stack

# An ability another seat controls went on the stack.
# Arguments: player, source
LogAbility = { $player } put an ability of { $source } on the stack

# The reading seat activated an ability (CR 602). `$source` is its source.
# Arguments: player, source, unused_2, unused_3, unused_4, unused_5, unused_6, you_subject
LogActivatedYou = { $you_subject } activated { $source }

# Another seat activated an ability.
# Arguments: player, source
LogActivated = { $player } activated { $source }

# An ability the reading seat controls triggered (CR 603). `$source` is its
# source.
# Arguments: player, source, unused_2, unused_3, unused_4, unused_5, unused_6, you_subject, you_object
LogTriggeredYou = { $source } triggered for { $you_object }

# An ability another seat controls triggered.
# Arguments: player, source
LogTriggered = { $source } triggered for { $player }

# Under a line dealing damage to a player: where it left their life,
# 1. `$life` is it, `$before` what it was.
# Arguments: unused_0, before, life, count
LogLifeNowPoints =
    { $count ->
        [one] now at { $life } life (from { $before })
       *[other] now at { $life } life (from { $before })
    }

# A spell was countered. `$spell` is the spell.
# Arguments: unused_0, spell
LogCountered = { $spell } was countered

# A spell left the stack without resolving. `$object` is it.
# Arguments: unused_0, object
LogDidNotResolve = { $object } did not resolve

# An ability on the stack left it without resolving. `$object` is its source.
# Arguments: unused_0, object
LogAbilityDidNotResolve = An ability of { $object } did not resolve

# The reading seat drew cards it may name. `$cards` is the list.
# Arguments: player, cards, unused_2, unused_3, unused_4, unused_5, unused_6, you_subject
LogDrewYou = { $you_subject } drew { $cards }

# Another seat drew cards the reading seat may name.
# Arguments: player, cards
LogDrew = { $player } drew { $cards }

# The reading seat drew one card it may not name. `$count` is the count.
# Arguments: player, count, unused_2, unused_3, unused_4, unused_5, unused_6, you_subject
LogDrewCardsYou =
    { $count ->
        [one] { $you_subject } drew { $count } card
       *[other] { $you_subject } drew { $count } cards
    }

# Another seat drew one card.
# Arguments: player, count
LogDrewCards =
    { $count ->
        [one] { $player } drew { $count } card
       *[other] { $player } drew { $count } cards
    }

# The reading seat discarded a card. `$card` is the card.
# Arguments: player, card, unused_2, unused_3, unused_4, unused_5, unused_6, you_subject
LogDiscardedYou = { $you_subject } discarded { $card }

# Another seat discarded a card.
# Arguments: player, card
LogDiscarded = { $player } discarded { $card }

# A card went into a library, and the library was shuffled in the
# same action (#300). `$object` is the card, `$from` where from, `$to` which
# library ([`Phrase::LogIntoLibrary`]).
# Arguments: unused_0, object, from, to
LogMovedShuffled = { $object } was shuffled { $from } { $to }

# A card went on top of the reading seat's library.
LogOntoLibraryTopYou = on top of your library

# A card went on top of another seat's library. `$player` is the seat.
# Arguments: player
LogOntoLibraryTop = on top of { $player }'s library

# A card went on the bottom of the reading seat's library.
LogOntoLibraryBottomYou = on the bottom of your library

# A card went on the bottom of another seat's library.
# Arguments: player
LogOntoLibraryBottom = on the bottom of { $player }'s library

# A card went into the reading seat's library at a place counted from
# the top. `$position` is the ordinal: "3rd" in English, "3" in German, whose
# sentence writes the full stop.
# Arguments: player, position
LogIntoLibraryAtYou = { $position } from the top of your library

# A card went into another seat's library at a place counted from the
# top.
# Arguments: player, position
LogIntoLibraryAt = { $position } from the top of { $player }'s library

# Where another seat played a land or cast a spell from, when the zone
# is its own (#300). The reading seat's own is [`Phrase::LogFromHandYou`].
LogFromOwnHand = from their hand

# The same, from its own library.
LogFromOwnLibrary = from their library

# The same, from its own graveyard.
LogFromOwnGraveyard = from their graveyard

# "You" as the subject of a log sentence (#300): `$you_subject` (`{7}`) in every one, so
# a panel can set the reading seat in bold like any other seat.
LogYouSubject = you

# "You" as a direct object: `$you_object` (`{8}`).
LogYouObject = you

# "You" as an indirect object: `$you_indirect` (`{9}`).
LogYouIndirect = you

# The reading seat lost by drawing from an empty library, as the log
# says it; [`Phrase::LostEmptyDrawYou`] is the end screen's.
# Arguments: player, unused_1, unused_2, unused_3, unused_4, unused_5, unused_6, you_subject
LogLostEmptyDrawYou = { $you_subject } tried to draw from an empty library

# The reading seat lost to poison.
# Arguments: player, unused_1, unused_2, unused_3, unused_4, unused_5, unused_6, you_subject
LogLostPoisonYou = { $you_subject } had ten or more poison counters

# The reading seat lost to a commander's damage.
# Arguments: player, unused_1, unused_2, unused_3, unused_4, unused_5, unused_6, you_subject
LogLostCommanderDamageYou = { $you_subject } took 21 or more combat damage from one commander

# The reading seat conceded.
# Arguments: player, unused_1, unused_2, unused_3, unused_4, unused_5, unused_6, you_subject
LogLostConcededYou = { $you_subject } conceded

# An effect made the reading seat lose.
# Arguments: player, unused_1, unused_2, unused_3, unused_4, unused_5, unused_6, you_subject, you_object
LogLostEffectYou = An effect made { $you_object } lose

# An object changed zones. `$object` is the object, `$from` where it came
# from and `$to` where it went, each one of the `LogFrom…`/`LogInto…`
# phrases.
# Arguments: unused_0, object, from, to
LogMoved = { $object } moved { $from } { $to }

# Out of the reading seat's library.
LogFromLibraryYou = from your library

# Out of another seat's library. `$player` is the seat.
# Arguments: player
LogFromLibrary = from { $player }'s library

# Out of the reading seat's hand.
LogFromHandYou = from your hand

# Out of another seat's hand.
# Arguments: player
LogFromHand = from { $player }'s hand

# Out of the reading seat's graveyard.
LogFromGraveyardYou = from your graveyard

# Out of another seat's graveyard.
# Arguments: player
LogFromGraveyard = from { $player }'s graveyard

# Off the battlefield.
LogFromBattlefield = from the battlefield

# Out of exile.
LogFromExile = from exile

# Out of the command zone.
LogFromCommand = from the command zone

# Into the reading seat's library.
LogIntoLibraryYou = into your library

# Into another seat's library.
# Arguments: player
LogIntoLibrary = into { $player }'s library

# Into the reading seat's hand.
LogIntoHandYou = into your hand

# Into another seat's hand.
# Arguments: player
LogIntoHand = into { $player }'s hand

# Into the reading seat's graveyard.
LogIntoGraveyardYou = into your graveyard

# Into another seat's graveyard.
# Arguments: player
LogIntoGraveyard = into { $player }'s graveyard

# Onto the battlefield.
LogIntoBattlefield = onto the battlefield

# Into exile.
LogIntoExile = into exile

# Into the command zone.
LogIntoCommand = into the command zone

# The reading seat created a token. `$token` is the token.
# Arguments: player, token, unused_2, unused_3, unused_4, unused_5, unused_6, you_subject
LogCreatedYou = { $you_subject } created { $token }

# Another seat created a token.
# Arguments: player, token
LogCreated = { $player } created { $token }

# Combat damage to the reading seat. `$amount` is the amount, `$source` the
# source.
# Arguments: recipient, amount, source, unused_3, unused_4, unused_5, unused_6, you_subject, you_object, you_indirect
LogCombatDamageYou = { $source } dealt { $amount } combat damage to { $you_indirect }

# Damage to the reading seat.
# Arguments: recipient, amount, source, unused_3, unused_4, unused_5, unused_6, you_subject, you_object, you_indirect
LogDamageYou = { $source } dealt { $amount } damage to { $you_indirect }

# Combat damage to another seat or a permanent, `$recipient`.
# Arguments: recipient, amount, source
LogCombatDamage = { $source } dealt { $amount } combat damage to { $recipient }

# Damage to another seat or a permanent, `$recipient`.
# Arguments: recipient, amount, source
LogDamage = { $source } dealt { $amount } damage to { $recipient }

# Damage to the reading seat from a source the line cannot name.
# Arguments: recipient, amount, unused_2, unused_3, unused_4, unused_5, unused_6, you_subject
LogDamageUnsourcedYou = { $you_subject } were dealt { $amount } damage

# Damage to another seat or a permanent from a source the line cannot
# name.
# Arguments: recipient, amount
LogDamageUnsourced = { $recipient } was dealt { $amount } damage

# The reading seat's life total is 1. `$life` is it, `$before` what it was.
# Arguments: player, before, life, unused_3, unused_4, unused_5, unused_6, you_subject, count
LogLifePointsYou =
    { $count ->
        [one] { $you_subject } went to { $life } life (from { $before })
       *[other] { $you_subject } went to { $life } life (from { $before })
    }

# Another seat's life total is 1.
# Arguments: player, before, life, count
LogLifePoints =
    { $count ->
        [one] { $player } went to { $life } life (from { $before })
       *[other] { $player } went to { $life } life (from { $before })
    }

# The reading player's public counter total changed.
# Arguments: player, count, counter, before, unused_4, unused_5, unused_6, you_subject
LogPlayerCountersYou = { $you_subject } went to { $count } { $counter } (from { $before })

# Another player's public counter total changed.
# Arguments: player, count, counter, before
LogPlayerCounters = { $player } went to { $count } { $counter } (from { $before })

# A permanent that had no counters of a kind got some: object, count,
# counter noun.
# Arguments: unused_0, object, count, counter
LogCountersGot = { $object } got { $count } { $counter }

# Counters on a permanent changed: object, new count, counter noun, old count.
# Arguments: unused_0, object, count, counter, before
LogCounters = { $object } went to { $count } { $counter } (from { $before })

# One +X/+Y counter. `$power` is X and `$toughness` is Y.
# Arguments: power, toughness, count
LogCountersPlus =
    { $count ->
        [one] +{ $power }/+{ $toughness } counter
       *[other] +{ $power }/+{ $toughness } counters
    }

# One -X/-Y counter.
# Arguments: power, toughness, count
LogCountersMinus =
    { $count ->
        [one] -{ $power }/-{ $toughness } counter
       *[other] -{ $power }/-{ $toughness } counters
    }

# One loyalty counter.
# Arguments: count
LogCountersLoyalty =
    { $count ->
        [one] loyalty counter
       *[other] loyalty counters
    }

# A bore counter.
# Arguments: count
LogCountersBore =
    { $count ->
        [one] bore counter
       *[other] bore counters
    }

# A shield counter.
# Arguments: count
LogCountersShield =
    { $count ->
        [one] shield counter
       *[other] shield counters
    }

# Defense counter, singular.
# Arguments: count
LogCountersDefense =
    { $count ->
        [one] defense counter
       *[other] defense counters
    }

# One lore counter (CR 715.3).
# Arguments: count
LogCountersLore =
    { $count ->
        [one] lore counter
       *[other] lore counters
    }

# One time counter.
# Arguments: count
LogCountersTime =
    { $count ->
        [one] time counter
       *[other] time counters
    }

# One age counter (CR 702.24a).
# Arguments: count
LogCountersAge =
    { $count ->
        [one] age counter
       *[other] age counters
    }

# One charge counter.
# Arguments: count
LogCountersCharge =
    { $count ->
        [one] charge counter
       *[other] charge counters
    }

# One poison counter.
# Arguments: count
LogCountersPoison =
    { $count ->
        [one] poison counter
       *[other] poison counters
    }

# One energy counter.
# Arguments: count
LogCountersEnergy =
    { $count ->
        [one] energy counter
       *[other] energy counters
    }

# One rad counter.
# Arguments: count
LogCountersRad =
    { $count ->
        [one] rad counter
       *[other] rad counters
    }

# One flying counter.
# Arguments: count
LogCountersFlying =
    { $count ->
        [one] flying counter
       *[other] flying counters
    }

# One shadow counter.
# Arguments: count
LogCountersShadow =
    { $count ->
        [one] shadow counter
       *[other] shadow counters
    }

# One indestructible counter.
# Arguments: count
LogCountersIndestructible =
    { $count ->
        [one] indestructible counter
       *[other] indestructible counters
    }

# One first strike counter.
# Arguments: count
LogCountersFirstStrike =
    { $count ->
        [one] first strike counter
       *[other] first strike counters
    }

# One double strike counter.
# Arguments: count
LogCountersDoubleStrike =
    { $count ->
        [one] double strike counter
       *[other] double strike counters
    }

# One haste counter.
# Arguments: count
LogCountersHaste =
    { $count ->
        [one] haste counter
       *[other] haste counters
    }

# One hexproof counter.
# Arguments: count
LogCountersHexproof =
    { $count ->
        [one] hexproof counter
       *[other] hexproof counters
    }

# One menace counter.
# Arguments: count
LogCountersMenace =
    { $count ->
        [one] menace counter
       *[other] menace counters
    }

# One reach counter.
# Arguments: count
LogCountersReach =
    { $count ->
        [one] reach counter
       *[other] reach counters
    }

# One trample counter.
# Arguments: count
LogCountersTrample =
    { $count ->
        [one] trample counter
       *[other] trample counters
    }

# One vigilance counter.
# Arguments: count
LogCountersVigilance =
    { $count ->
        [one] vigilance counter
       *[other] vigilance counters
    }

# One hone counter.
# Arguments: count
LogCountersHone =
    { $count ->
        [one] hone counter
       *[other] hone counters
    }

# One lifelink counter.
# Arguments: count
LogCountersLifelink =
    { $count ->
        [one] lifelink counter
       *[other] lifelink counters
    }

# One deathtouch counter.
# Arguments: count
LogCountersDeathtouch =
    { $count ->
        [one] deathtouch counter
       *[other] deathtouch counters
    }

# One level counter.
# Arguments: count
LogCountersLevel =
    { $count ->
        [one] level counter
       *[other] level counters
    }

# One counter of a kind this client has no name for.
# Arguments: count
LogCountersOther =
    { $count ->
        [one] counter
       *[other] counters
    }

# A creature attacks the reading seat. `$attacker` is the attacker.
# Arguments: defender, attacker, unused_2, unused_3, unused_4, unused_5, unused_6, you_subject, you_object
LogAttackedYou = { $attacker } attacked { $you_object }

# A creature attacks another seat or a planeswalker, `$defender`.
# Arguments: defender, attacker
LogAttacked = { $attacker } attacked { $defender }

# A creature blocks. `$blocker` is the blocker, `$attacker` the attacker.
# Arguments: unused_0, blocker, attacker
LogBlocked = { $blocker } blocked { $attacker }

# An attacker joined a band (banding). `$attacker` joined the band of `$leader`.
# Arguments: unused_0, attacker, leader
LogBanded = { $attacker } attacks in a band with { $leader }

# The reading seat gained control of a permanent. `$object` is it.
# Arguments: player, object, unused_2, unused_3, unused_4, unused_5, unused_6, you_subject
LogControlYou = { $you_subject } gained control of { $object }

# Another seat gained control of a permanent.
# Arguments: player, object
LogControl = { $player } gained control of { $object }

# A face-down permanent becomes public.
# Arguments: unused_0, object
LogTurnedFaceUp = { $object } turned face up

# A permanent transforms.
# Arguments: unused_0, object
LogTransformed = { $object } transformed

# The reading seat chose which permanents to keep. `$cards` is the list.
# Arguments: player, cards, unused_2, unused_3, unused_4, unused_5, unused_6, you_subject
LogCardsKeptYou = { $you_subject } chose to keep { $cards }

# Another seat chose which permanents to keep.
# Arguments: player, cards
LogCardsKept = { $player } chose to keep { $cards }

# The reading seat chose permanents to sacrifice for a simultaneous effect (CR 101.4b).
# Arguments: player, cards, unused_2, unused_3, unused_4, unused_5, unused_6, you_subject
LogCardsChosenSacrificeYou = { $you_subject } chose { $cards } to sacrifice

# Another seat chose permanents to sacrifice for a simultaneous effect.
# Arguments: player, cards
LogCardsChosenSacrifice = { $player } chose { $cards } to sacrifice

# The reading seat chose cards to discard for a simultaneous effect (CR 101.4d).
# Arguments: player, cards, unused_2, unused_3, unused_4, unused_5, unused_6, you_subject
LogCardsChosenDiscardYou = { $you_subject } chose { $cards } to discard

# Another seat chose cards to discard for a simultaneous effect (CR 101.4d).
# Arguments: player, cards
LogCardsChosenDiscard = { $player } chose { $cards } to discard

# The reading seat chose permanents to destroy for a simultaneous effect (CR 101.4b).
# Arguments: player, cards, unused_2, unused_3, unused_4, unused_5, unused_6, you_subject
LogCardsChosenDestroyYou = { $you_subject } chose { $cards } to destroy

# Another seat chose permanents to destroy for a simultaneous effect.
# Arguments: player, cards
LogCardsChosenDestroy = { $player } chose { $cards } to destroy

# The reading seat chose permanents to return to hand for a simultaneous effect (CR 101.4b).
# Arguments: player, cards, unused_2, unused_3, unused_4, unused_5, unused_6, you_subject
LogCardsChosenReturnYou = { $you_subject } chose { $cards } to return to hand

# Another seat chose permanents to return to hand for a simultaneous effect.
# Arguments: player, cards
LogCardsChosenReturn = { $player } chose { $cards } to return to hand

# The reading seat voted (CR 701.38a). `$object` is what it voted for.
# Arguments: player, object, unused_2, unused_3, unused_4, unused_5, unused_6, you_subject
LogVotedYou = { $you_subject } voted for { $object }

# Another seat voted.
# Arguments: player, object
LogVoted = { $player } voted for { $object }

# The reading seat revealed cards. `$cards` is the list.
# Arguments: player, cards, unused_2, unused_3, unused_4, unused_5, unused_6, you_subject
LogRevealedYou = { $you_subject } revealed { $cards }

# Another seat revealed cards.
# Arguments: player, cards
LogRevealed = { $player } revealed { $cards }

# The reading seat shuffled its library.
# Arguments: player, unused_1, unused_2, unused_3, unused_4, unused_5, unused_6, you_subject
LogShuffledYou = { $you_subject } shuffled your library

# Another seat shuffled its library.
# Arguments: player
LogShuffled = { $player } shuffled their library

# The reading seat rolled a die. `$sides` is its sides, `$result` the result.
# Arguments: player, sides, result, unused_3, unused_4, unused_5, unused_6, you_subject
LogRolledYou = { $you_subject } rolled a d{ $sides } and got { $result }

# Another seat rolled a die.
# Arguments: player, sides, result
LogRolled = { $player } rolled a d{ $sides } and got { $result }

# The reading seat flipped a coin and won the flip.
# Arguments: player, unused_1, unused_2, unused_3, unused_4, unused_5, unused_6, you_subject
LogFlipWonYou = { $you_subject } flipped a coin and won the flip

# The reading seat flipped a coin and lost the flip.
# Arguments: player, unused_1, unused_2, unused_3, unused_4, unused_5, unused_6, you_subject
LogFlipLostYou = { $you_subject } flipped a coin and lost the flip

# Another seat won a coin flip.
# Arguments: player
LogFlipWon = { $player } flipped a coin and won the flip

# Another seat lost a coin flip.
# Arguments: player
LogFlipLost = { $player } flipped a coin and lost the flip

# The reading seat won.
# Arguments: unused_0, unused_1, unused_2, unused_3, unused_4, unused_5, unused_6, you_subject
LogWonYou = { $you_subject } won the game

# One other seat won. `$player` is it.
# Arguments: player
LogWonOne = { $player } won the game

# A team won. `$players` is the list of its seats.
# Arguments: players
LogWonMany = { $players } won the game

# Nobody won.
LogDrawn = The game was a draw

# The host found a loop and broke it.
LogLoopBroken = A loop was found and broken

# The host found a loop.
LogLoop = A loop was found

# It became day (CR 732).
LogDay = It became day

# It became night (CR 732).
LogNight = It became night

# The reading seat became the monarch (CR 726.3).
# Arguments: player, unused_1, unused_2, unused_3, unused_4, unused_5, unused_6, you_subject
LogMonarchYou = { $you_subject } became the monarch

# Another seat became the monarch.
# Arguments: player
LogMonarch = { $player } became the monarch

# The reading seat took the initiative (CR 725).
# Arguments: player, unused_1, unused_2, unused_3, unused_4, unused_5, unused_6, you_subject
LogInitiativeYou = { $you_subject } took the initiative

# Another seat took the initiative.
# Arguments: player
LogInitiative = { $player } took the initiative

# The one mode chosen for a spell or an ability (CR 601.2b, 603.3c).
# `$modes` is it: the card's own words in quotes ([`Phrase::LogQuoted`]),
# or its number.
# Arguments: unused_0, modes
LogAimedMode = mode: { $modes }

# Several modes chosen at once. `$modes` is them, joined by " + ".
# Arguments: unused_0, modes
LogAimedModes = modes: { $modes }

# The one target of a spell or an ability (CR 601.2c). `$targets` is it.
# Arguments: unused_0, targets
LogAimedTarget = targeting { $targets }

# Several targets. `$targets` is the list.
# Arguments: unused_0, targets
LogAimedTargets = targeting { $targets }

# A spell's modes or targets, on a line of their own (changed while it
# was on the stack). `$source` is the spell, `$details` what it was announced
# with: [`Phrase::LogAimedMode`] and [`Phrase::LogAimedTarget`] parts.
# Arguments: unused_0, source, details
LogAimedSpell = { $source }: { $details }

# The same for an ability. `$source` is its source.
# Arguments: unused_0, source, details
LogAimedAbility = Ability of { $source }: { $details }

# A card's own words, quoted. `$text` is them.
# Arguments: text
LogQuoted = “{ $text }”

# A turn's phase, as the log groups a turn's lines under it.
LogPhaseBeginning = Beginning

# The precombat main phase.
LogPhaseFirstMain = Main phase

# The combat phase.
LogPhaseCombat = Combat

# The postcombat main phase.
LogPhaseSecondMain = Second main phase

# The ending phase.
LogPhaseEnding = End of turn

# The button, the form's title and the keymap row that opens it.
ReportButton = Report a problem

# A kind of report: something did the wrong thing.
ReportKindBug = Bug

# A kind of report: something could be better.
ReportKindImprovement = Suggestion

# A kind of report: anything said about the game.
ReportKindFeedback = Feedback

# A kind of report the client sends by itself.
ReportKindCrash = Crash

# A kind of report: none of the others.
ReportKindOther = Other

# The empty text box's prompt.
ReportTextHint = What happened, and what did you expect?

# Under the text box. `$count` characters written of `$max`.
# Arguments: count, max
ReportChars = { $count } / { $max } characters

# The text is too long to send. `$count` is the limit.
# Arguments: count
ReportTextTooLong = The text is longer than { $count } characters.

# Above the boxes.
ReportIncludeHeading = Also send (remembered on this device):

# What is always sent, whatever is ticked.
ReportAlways = Always sent: your text, this client's version and the game's id. The gateway adds its own record of the game, which names no one.

# The same, for a report written at no networked table: no game id,
# and no record but one the player ticks below.
ReportAlwaysLocal = Always sent: your text and this client's version.

# A box: system and hardware.
ReportCatSystem = System and hardware

# Under it.
ReportCatSystemHint = Platform, processor count, graphics adapter, window size, language.

# A box: the table.
ReportCatGame = The table as you see it

# Under it.
ReportCatGameHint = Your view of the board, the open question and what you had selected. Nothing that is hidden from you.

# A box: the seat's log.
ReportCatLog = Your game log

# Under it.
ReportCatLogHint = Other players' names are replaced by Player A, Player B, …

# A box: settings.
ReportCatSettings = Settings

# Under it.
ReportCatSettingsHint = Language, display settings, key bindings and standing answers. No names, addresses or tokens.

# A box: the picture.
ReportCatScreenshot = Picture of the Baylee window

# Under it.
ReportCatScreenshotHint = Only Baylee's own window, as it was when you opened this form: never your desktop, other programs or other windows. It can show other players' names.

# A box with nothing behind it.
ReportCatNothing = (nothing to send here)

# Beside the screenshot box in a browser, which takes no picture.
ReportCatNoShotOnWeb = (the browser version takes no picture)

# Under the screenshot box in a browser.
ReportCatScreenshotHintWeb = The browser version of the client cannot take a picture of its window, so a report from here never carries one. Ticked, the box applies when you report from the desktop client.

# The picture's size. `$width` × `$height` pixels, `$kilobytes` kilobytes.
# Arguments: width, height, kilobytes
ReportShotSize = { $width } × { $height }, { $kilobytes } KB

# The box for crash reports, which the client sends by itself.
ReportCrashesBox = Send crash reports automatically

# Opens the preview.
ReportPreviewShow = What is sent

# Closes it.
ReportPreviewHide = Hide preview

# Sends.
ReportSend = Send

# Closes the form.
ReportClose = Close

# While it goes.
ReportSending = Sending …

# While a local game's record is compressed in the background.
ReportPreparing = Preparing attachments …

# Received. `$id` is the report's id.
# Arguments: id
ReportSent = Thank you. Report { $id } was received.

# 503.
ReportsUnavailable = This gateway does not take reports right now.

# 401.
ReportSignInAgain = Your session has ended. Sign in again, then send the report.

# 413, or too large even without the picture.
ReportTooLarge = The report is too large. Leave out the window picture or the log and try again.

# 429.
ReportTooMany = Too many reports in a short time. Wait a little, then send again.

# No answer at all.
ReportUnreachable = The gateway could not be reached. Your report is still here.

# 502: the gateway took it and its feedback service did not.
ReportNotPassedOn = The gateway could not pass the report on. Your report is still here; try again later.

# Any other answer.
ReportFailed = The report could not be sent. Try again later.

# No session to send it with, and no address to send it to otherwise.
ReportNeedsSession = Sign in to a gateway to send a report. This client knows no other address to send it to.

# Signed in nowhere, the report goes straight to the address this build or
# the settings name for that (Baylee's own gateway in a release, else the
# feedback service). `$url` is its address.
# Arguments: url
ReportGoesDirect = You are not signed in, so this report goes straight to Baylee at { $url }, without an account.

# 503 from the report address itself.
ReportsDirectUnavailable = Reports straight from a client are not taken there right now. Sign in to a gateway to send it.

# No answer from the report address.
ReportDirectUnreachable = The report address could not be reached. Your report is still here.

# The box for a local game's record, ticked per report.
ReportRecordBox = Attach the whole record of this game

# Under it. `$kilobytes` is its size in kilobytes.
# Arguments: kilobytes
ReportRecordHint = Every move of the game this device hosted, from the shuffle on ({ $kilobytes } KB). It shows every seat's cards, the hidden ones too: hands, libraries, face-down cards. It names nobody. Asked again for each report.

# The standing "never" for records.
ReportRecordNever = Never offer to attach a game's record

# The confirmation's heading.
ReportConfirmTitle = Send this report?

# Where it goes. `$url` is the address.
# Arguments: url
ReportConfirmTo = To: { $url }

# The words. `$count` is how many characters.
# Arguments: count
ReportConfirmText =
    Your text ({ $count } { $count ->
        [one] character
       *[other] characters
    }) and this build's version

# A ticked box, before its label.
# Arguments: label
ReportConfirmPart = and: { $label }

# The record. `$kilobytes` is its size in kilobytes.
# Arguments: kilobytes
ReportConfirmRecord = and the whole record of the game this device hosted ({ $kilobytes } KB): every seat's cards, the hidden ones too

# The device id, on a direct report.
ReportConfirmDevice = and a random id this device made for reports, so that reports from one device can be told apart; never your name, account or address

# Sends after the confirmation.
ReportConfirmSend = Send now

# Back to the form.
ReportConfirmBack = Back

# The record was too large and stayed home.
ReportRecordLeftOut = The game's record was too large to attach and was left out.

# `seal` found a secret. `$secret` names which, never its value.
# Arguments: secret
ReportLeaked = Not sent: the report contains your { $secret }. Remove it and try again.

# The report was cut to fit.
ReportTrimmed = To fit the size limit, the window picture or older log lines were left out.

# Asked once, at the start after a crash.
CrashAskTitle = Baylee closed unexpectedly last time.

# Under it.
CrashAskBody = May the client send crash reports to the gateway you play on? A crash report holds the error, where in the program it happened (the backtrace) and this client's version, and system details if you allow them in the report form. Nothing about your games or your account. You can change this in the report form at any time.

# The yes.
CrashAskSend = Send crash reports

# The no.
CrashAskNever = Don't send

# The settings screen's panel for language-model seats (`docs/llm-seat.md`).
SeatPanelTitle = Language-model seats

# Under its title.
SeatPanelAbout = Which model the seat bridge (baylee-seat) plays at a table, and what it may spend. No key is ever in this file: each profile names the environment variable its key is read from, or keeps it in this machine's credential store.

# Where the file is. `$path` its path.
# Arguments: path
SeatFileAt = File: { $path }

# A browser or a phone runs no bridge.
SeatDesktopOnly = Language-model seats are set up on a desktop, where the seat bridge runs.

# No directory for the file.
SeatNoConfigDir = This system names no configuration directory, so there is no settings file for the seat bridge.

# No file yet.
SeatEmpty = No settings file yet: the seat bridge plays with its built-in defaults, and nothing caps its spend across games. Add a profile to make one.

# A file with no profiles.
SeatNoProfiles = No profiles: without --mind or --profile, the bridge plays the house AI.

# The file cannot be used. `$error` why, in the file's own words.
# Arguments: error
SeatFileRefused = The settings file cannot be used and is left as it is: { $error }. Mend it by hand; this panel reads it again when it changes.

# The file changed while there were edits here.
SeatChangedOnDisk = The file changed on disk since it was read. Saving writes over it; Discard changes shows it.

# The file held profiles that played an agent CLI, which no Baylee program starts any more (08.12.2026). `$names` the profiles, comma separated.
# Arguments: names
SeatCliRemoved = Removed because these profiles played an agent CLI, which Baylee no longer starts: { $names }. Your other profiles are untouched, and the file loses these when you save. To play an agent, pair it over MCP (Pair an MCP agent, on a chair).

# Adds a profile.
SeatAdd = Add a profile

# Adds a copy of the shown profile.
SeatDuplicate = Duplicate

# Removes the shown profile.
SeatRemove = Remove

# The switch that makes the shown profile the default.
SeatDefault = Default

# A profile's chip when it is the default. `$profile` its name.
# Arguments: profile
SeatChipDefault = { $profile } · default

# What the default is.
SeatDefaultAbout = The default profile plays when the bridge is given neither --mind nor --profile.

# No default.
SeatDefaultNone = No default profile: given neither --mind nor --profile, the bridge plays the house AI.

# A profile's name.
SeatName = Name

# A profile's provider.
SeatProvider = Protocol

# The Anthropic API.
SeatProviderAnthropic = Anthropic

# Any OpenAI-compatible endpoint.
SeatProviderOpenAi = OpenAI-compatible

# A profile's model.
SeatModel = Model

# A priced model offered for the model box. `$model` the model, `$input` input and `$output` output price.
# Arguments: model, input, output
SeatPriced = { $model }: { $input } in, { $output } out

# Under the suggestions.
SeatPricedAbout = Prices in US dollars per million tokens, as this build knows them.

# How hard the model thinks.
SeatEffort = Effort

# How the model answers.
SeatAnswer = Answers with

# Optional endpoint-managed game conversations.
SeatSessionApi = Managed game sessions

# Explicit opt-in; ordinary compatible endpoints need no extra API.
SeatSessionApiAbout = Enable only if this server supports the session extension. Keeps a game conversation and closes it when the seat leaves.

# Managed sessions are not part of other provider protocols.
SeatFaultSessionApi = Managed sessions require an OpenAI-compatible server with session support.

# Session lifecycle disabled.
SeatSessionOff = Off

# Session lifecycle enabled.
SeatSessionOn = On

# The build's way of answering.
SeatAnswerBuild = Default

# Answering by calling a tool.
SeatAnswerTools = Tools

# Answering with one JSON object.
SeatAnswerJson = JSON

# Answering with one JSON object held to a schema.
SeatAnswerJsonSchema = JSON schema

# The most one reply may take.
SeatMaxTokens = Max output tokens

# Input price over the build's.
SeatPriceIn = Price in ($ per million)

# Output price over the build's.
SeatPriceOut = Price out ($ per million)

# This build's price for the model. `$input` input, `$output` output.
# Arguments: input, output
SeatBuildPrice = This build's price: { $input } in, { $output } out per million tokens. A price given here replaces it.

# No price for the model.
SeatNoBuildPrice = This build has no price for this model: give one here, or limit its games in tokens.

# The most a game may spend in dollars.
SeatGameUsd = Per game ($)

# The most a game may spend in tokens.
SeatGameTokens = Per game (tokens)

# The longest one answer may take.
SeatThinkSecs = Think seconds

# The variable the key is read from.
SeatKeyEnv = Key variable

# The variable is set. `$variable` its name.
# Arguments: variable
SeatKeySet = { $variable } is set in this program's environment.

# The variable is not set. `$variable` its name.
# Arguments: variable
SeatKeyUnset = { $variable } is not set in this program's environment. The bridge reads it from its own.

# Over the ready-made adapters a profile can be added from.
SeatPresets = Add an adapter (a protocol and its address, both editable afterwards):

# The key box's caption.
SeatKeyBox = Key

# The empty key box, no key kept.
SeatKeyHint = paste the key here

# The empty key box, a key kept.
SeatKeyReplaceHint = paste a new key to replace it

# Hands the typed key to the credential store.
SeatKeyKeep = Keep

# Forgets the kept key.
SeatKeyForget = Forget

# The store is being asked.
SeatKeyAsking = Asking this machine's credential store…

# A key is kept. `$host` the host it goes to.
# Arguments: host
SeatKeyKept = A key is kept in this machine's credential store, for { $host } only. It is never shown; the variable wins where it is set.

# No key is kept. `$host` the host.
# Arguments: host
SeatKeyNoneKept = No key kept for { $host }. One pasted here goes to this machine's credential store, never to the file.

# No store to keep a key in. `$reason` why.
# Arguments: reason
SeatKeyStoreUnavailable = No credential store to keep a key in ({ $reason }): set the key's variable in the environment.

# The key's variable or address is not one yet.
SeatKeyNoEntry = A key can be kept once the key variable and the address read.

# Where the API is.
SeatBaseUrl = Base URL

# A box's value when left empty. `$value` the value.
# Arguments: value
SeatByDefault = { $value } by default

# The base URL when left empty. `$variable` the variable, `$url` the address.
# Arguments: variable, url
SeatBaseByDefault = { $variable }, else { $url }

# An effort left to an OpenAI-compatible endpoint.
SeatEffortEndpoint = the endpoint's own

# The most calls a game may make.
SeatGameCalls = Per game (calls)

# No call limit for an API's games.
SeatNoCallLimit = no limit

# The caps' heading.
SeatCaps = Caps across all games

# Under it.
SeatCapsAbout = Dollars count the games of models with a price, tokens the games of models without one. An empty box is no cap.

# Dollars a day.
SeatDayUsd = Per day ($)

# Dollars a month.
SeatMonthUsd = Per month ($)

# Tokens a day.
SeatDayTokens = Per day (tokens)

# Tokens a month.
SeatMonthTokens = Per month (tokens)

# A profile with no price under a daily dollar cap and no daily token cap.
SeatUnpricedDay = The caps count dollars per day, and this model has no price: the bridge refuses its games until it has a price or the caps a daily token limit.

# The same for a month.
SeatUnpricedMonth = The caps count dollars per month, and this model has no price: the bridge refuses its games until it has a price or the caps a monthly token limit.

# The spend's heading.
SeatSpent = Spent

# Periods on the local clock. `$offset` its offset, "UTC+02:00".
# Arguments: offset
SeatZoneLocal = Counted in local time, { $offset }.

# Periods on UTC.
SeatZoneUtc = Counted in UTC.

# Today's spend. `$period` the day, `$spent` what it counts.
# Arguments: period, spent
SeatSpentDay = Today, { $period }: { $spent }

# This month's spend. `$period` the month, `$spent` what it counts.
# Arguments: period, spent
SeatSpentMonth = This month, { $period }: { $spent }

# Spent against a cap. `$spent` spent, `$cap` the cap.
# Arguments: spent, cap
SeatOf = { $spent } of { $cap }

# One token.
# Arguments: tokens, count
SeatTokens =
    { $count ->
        [one] { $tokens } token
       *[other] { $tokens } tokens
    }

# How many games a sum is over. `$count` games, `$open` of them still open.
# Arguments: count, open
SeatGames = games: { $count }, still open: { $open }

# The book cannot be read. `$error` why.
# Arguments: error
SeatBookUnreadable = The spend book cannot be read: { $error }

# Writes the file.
SeatSave = Save

# Drops every edit.
SeatRevert = Discard changes

# There are edits.
SeatUnsaved = Unsaved changes.

# Save waits for the faults.
SeatFixFirst = Mend what is marked, then save.

# Written.
SeatSavedNote = Saved.

# Not written. `$error` why.
# Arguments: error
SeatNotSaved = Not saved: { $error }

# A box for a whole number holds something else.
SeatFaultWhole = A whole number, in digits.

# A box for dollars holds something else.
SeatFaultDollars = An amount of US dollars, not below zero, such as 2.5.

# Half a price.
SeatFaultHalfPrice = Give both prices, input and output, or neither.

# Two profiles of one name.
SeatFaultNameTaken = Another profile has this name.

# A field named like a key.
SeatFaultKeyNamed = Named like a key. A key never goes in the settings file: set it in the environment and name its variable under Key variable.

# A value shaped like a key.
SeatFaultKeyShaped = This looks like an API key. A key never goes in the settings file: set it in the environment and name its variable under Key variable.

# The default names no profile.
SeatFaultNoDefault = The default names no profile.

# Not a profile's name.
SeatFaultName = A name is up to 32 letters, digits, - and _, starting with a letter or digit.

# Not a model id.
SeatFaultModel = A model id is up to 100 letters, digits and - _ . : / @.

# No calls at all.
SeatFaultGameCalls = The most calls a game may make: at least 1.

# Not an effort.
SeatFaultEffort = An effort is one lowercase word, such as low, medium or high.

# JSON asked of Anthropic.
SeatFaultJson = JSON answers are for OpenAI-compatible endpoints and CLIs; Anthropic's models answer with tools.

# No reply at all.
SeatFaultMaxTokens = The most one reply may take: at least 1.

# No time at all.
SeatFaultThinkSecs = The longest one answer may take: at least 1 second.

# A dollar budget with no price.
SeatFaultUnpriced = This build has no price for this model, so a dollar limit cannot be held: give it a price, or make its tokens per game the limit.

# Not a variable's name. `$example` an example.
# Arguments: example
SeatFaultKeyEnv = The name of an environment variable, such as { $example }: capitals, digits and _. Never the key itself.

# An address a key may not go to.
SeatFaultAddress = An https:// address; http:// only on this machine.

# Settings that cannot be written at all.
SeatFaultFile = These settings cannot be written.

# Navigation: the play/lobby screen.
ShellPlay = Lobby

# Navigation: the decks screen.
ShellDecks = Decks

# A settings row kept on this device (`ClientSettings`).
ShellThisDevice = This device

# A settings row kept with the account, on every device (`Preferences`).
ShellYourAccount = Your account

# An error line's action.
ShellRetry = Retry

# A toast's action after a deletion.
ShellUndo = Undo

# The game menu's row that stands the settings over the table.
SettingsMenuRow = Settings

# The same row in a client seated straight into its game, which has no
# lobby to draw the settings.
SettingsMenuRowAway = Settings (in the lobby only)

# A toast's action that opens more.
ShellDetails = Details

# A deck tile's primary.
ShellUseForNextGame = Use for next game

# A deck tile's second action.
ShellEdit = Edit

# A house deck: copy it and make it the next game's deck.
ShellAddAndUse = Add and use

# The gold primary while the player holds a seat.
ShellReturnToGame = Return to game

# The gold primary while the player holds a chair at a waiting table.
ShellReturnToTable = Return to table

# Why a control is off while there is no gateway.
ShellNeedsGateway = Needs the gateway

# Why the starts are off while the player holds a seat. `$table` the table.
# Arguments: table
ShellSeatedAt = You are seated at { $table }

# An error line. `$gateway` the gateway's name.
# Arguments: gateway
ShellCouldNotReach = Couldn't reach { $gateway }

# Play's empty tables list.
ShellNoOneWaiting = No one is waiting

# Gateway context and table-discovery actions.
DiscoveryGateway = YOUR GATEWAY

# Localized table-discovery interface text.
DiscoveryOnline = Online

# Localized table-discovery interface text.
DiscoveryWaiting = Open tables

# Localized table-discovery interface text.
DiscoveryPlaying = In play

# Localized table-discovery interface text.
DiscoveryLive = Live updates connected

# Localized table-discovery interface text.
DiscoveryConnecting = Connecting live updates…

# Localized table-discovery interface text.
DiscoveryRefresh = Refresh tables

# Concise button label for refreshing tables (paired with a refresh icon).
DiscoveryRefreshShort = Refresh

# Localized table-discovery interface text.
DiscoveryDetails = Gateway details

# Localized table-discovery interface text.
DiscoveryChoose = Find your next table

# Localized table-discovery interface text.
DiscoveryHelp = Join a table, then choose your deck in the room. The host sets the format and pace.

# Localized table-discovery interface text.
DiscoveryLoading = Updating tables

# Localized table-discovery interface text.
# Arguments: count
DiscoveryResults =
    { $count ->
        [one] { $count } table shown
       *[other] { $count } tables shown
    }

# Localized table-discovery interface text.
DiscoveryProtected = Password protected

# Localized table-discovery interface text.
DiscoveryOpen = Open to join

# A list read a moment ago.
ShellUpdatedJustNow = updated just now

# A table filter.
ShellOpenSeats = Open seats

# A table filter.
ShellNoPassword = No password

# The decks screen's first tab.
ShellMyDecks = My decks

# The decks screen's second tab.
ShellHouseDecks = House decks

# A deck was deleted; the toast offers Undo.
ShellDeckDeleted = Deck deleted

# The account popover.
ShellCopyHandle = Copy my handle
ShellDeckRecord = Deck record
ShellProfileGames = Games
ShellProfileStreak = Best streak
ShellProfileNoGames = No games recorded yet
ShellProfileActions = Click your handle for account actions

# The text-size row (Display & Interface).
ShellTextSize = Text size

# The text-size row's help.
ShellTextSizeHelp = Ctrl/Cmd + and − change it anywhere outside a game.

# The master volume row.
ShellMasterVolume = Master volume

# An account row.
ShellHoldStill = Hold the table still

# A drawer of expert fields.
ShellAdvanced = Advanced

# The dev gallery's title.
ShellGallery = Shell components

# A shell key: focus the screen's search.
ShellKeySearch = Search

# A shell key: the shortcuts overlay.
ShellKeyOverlay = Keyboard shortcuts

# A shell key: the overlay in go-to mode.
ShellKeyQuickSwitch = Go to…

# A shell key: read this screen's data again.
ShellKeyRefresh = Refresh

# A shell key: text one step larger.
ShellKeyTextLarger = Larger text

# A shell key: text one step smaller.
ShellKeyTextSmaller = Smaller text

# A shell key: text back to the default size.
ShellKeyTextReset = Default text size

# A shell key: start the game (the room's host).
ShellKeyStart = Start the game

# A shell key: save the deck.
ShellKeySave = Save deck

# A shell key: export the deck.
ShellKeyExport = Export

# The shortcuts overlay's search field, while empty.
ShellOverlaySearch = Search shortcuts

# The shortcuts overlay's way to Settings › Controls.
ShellOverlayEditKeys = Edit keys…

# Closes a sheet.
ShellClose = Close

# The shortcuts overlay, when nothing matches the search.
ShellOverlayNoMatch = No shortcut matches

# The seated strip at a waiting table. `$table` the table, `$count` chairs
# taken, `$total` chairs, `$ready` ready.
# Arguments: table, count, total, ready
ShellSeatedStrip = Seated at “{ $table }” · { $count } of { $total } seated · { $ready } ready

# The seated strip while the game is played. `$table` the table.
# Arguments: table
ShellPlayingStrip = Playing at “{ $table }”

# The strip's way back to the table.
ShellReturn = Return

# The strip's way to give the chair up (waiting tables only).
ShellLeave = Leave

# The gateway pill's counts. `$count` tables waiting, `$online` players online.
# Arguments: count, online
ShellTablesOnline =
    { $count ->
        [one] { $count } table · { $online } online
       *[other] { $count } tables · { $online } online
    }

# The gateway pill's count before `/lobby/stats` has answered. `$count`
# tables waiting.
# Arguments: count
ShellTablesWaiting = { $count } waiting

# The lobby feed is down and being dialled again.
ShellReconnecting = Reconnecting…

# Dial the lobby feed again now.
ShellRetryNow = Retry now

# The front door after a `401`: the session ended, nothing typed is lost.
ShellSessionEnded = Signed out — your session ended · Sign in again

# The account pill's menu: sign out.
ShellSignOut = Sign out

# The account pill's menu: back to the gateway picker.
ShellSwitchGateway = Switch gateway

# The account pill's menu: the report form.
ShellReportProblem = Report a problem

# The shell key that opens the friends drawer
ShellKeyFriends = Friends

# The shell key that opens the chat
ShellKeyChat = Open the chat

# The header's chat button
ShellChat = Chat

# The settings row that opens the chat's privacy sheet
ShellChatPrivacy = Chat & privacy

# The bell, with nothing in it.
ShellBellEmpty = Nothing new

# A bell line: somebody sat down at the player's table. `$player` who.
# Arguments: player
ShellBellJoined = { $player } sat down at your table

# A bell line: somebody left the player's table. `$player` who.
# Arguments: player
ShellBellLeft = { $player } left your table

# A bell line: every chair at the player's table is taken.
ShellBellFilled = Your table is full

# The bell's list: its head.
ShellBellTitle = Notifications

# The bell's list: what stands while it is true (unread chat, requests, invitations).
ShellBellWaiting = Waiting for you

# The bell's list: what happened at the player's table.
ShellBellTable = At your table

# The bell's list with nothing in it: what will appear there.
ShellBellEmptyHint = Invitations, friend requests and what happens at your table show up here.

# When a bell line happened: under a minute ago.
ShellAgoNow = just now

# When a bell line happened, in whole minutes.
# Arguments: minutes
ShellAgoMinutes = { $minutes } min ago

# When a bell line happened, in whole hours.
# Arguments: hours
ShellAgoHours = { $hours } h ago

# When a bell line happened, in whole days.
# Arguments: days
ShellAgoDays = { $days } d ago

# The gateway pill while there is no gateway.
ShellOfflinePill = Offline · local decks

# The gateway popover: this client's version follows.
ShellThisClient = This client

# The gateway popover's counts. `$online` players online, `$waiting` tables
# waiting, `$playing` games running.
# Arguments: online, waiting, playing
ShellStatsLine = { $online } online · { $waiting } waiting · { $playing } playing

# The gateway now refuses this client's protocol: an update is needed.
ShellUpdateRequired = Update required — this gateway runs a newer version

# The gateway refuses this client's games because it is the older side:
# this client needs nothing, the gateway's update is coming. Never asks
# the player to update (04.12.2026).
ShellGatewayBehind = Your client is newer than this gateway — its games open here once the gateway is updated

# Why a server refused (docs/protocol.md "Refusals"), in the client's words.
# This client is too old. The updater needs no sign-in.
RefusalUpdateRequired = Update required — this client is too old. It updates itself, and needs no sign-in for that.

# The same, naming the lowest version that would be let in.
# Arguments: version
RefusalUpdateRequiredTo = Update required — this client is too old, version { $version } or newer is needed. It updates itself, and needs no sign-in for that.

# The server is closed for maintenance.
RefusalMaintenance = This server is closed for maintenance. Try again later.

# The account is banned here.
RefusalBanned = This account is banned here.

# Terms of use have to be accepted first.
RefusalTerms = Accept the terms of use in force to go on.

# The session ended: signed out elsewhere, or by the server.
RefusalSessionEnded = Your session has ended. Sign in again to go on.

# The server is too busy for now.
RefusalBusy = This server is busy just now. Try again in a moment.

# A reason this client does not know yet.
RefusalOther = This server refused. An update of this client may say more.

# What a server added, quoted as its words after the client's own sentence.
# Arguments: own, text
RefusalServerSaid = { $own } The server says: “{ $text }”

# The front door's version verdict when nothing is wrong.
FrontCompatible = compatible

# The front door's line naming this client's own version. `$version`.
# Arguments: version
FrontThisClient = this client { $version }

# Under the username when an account is made.
FrontUsernameHint = Signs you in; nobody else sees it

# Under a password while Caps Lock looks on.
FrontCapsLock = Caps Lock is on

# The gateway did not answer: the head of the sign-in face. `$gateway` the
# gateway.
# Arguments: gateway
FrontUnreachable = Can’t reach { $gateway }

# Asks the gateway again.
FrontRetry = Retry

# The guest's face's title and its button.
FrontGuestTitle = Play as guest

# The text row's door to the About sheet.
FrontAbout = About

# The one-line colophon's notice: the policy's words, shortened; the
# full notice is on the About sheet one press away (`docs/legal.md`).
ColophonNotice = Unofficial Fan Content

# The one-line colophon's Scryfall credit.
ColophonScryfall = Card data and images by Scryfall

# The one-line colophon's source link.
ColophonSource = Source (AGPL-3.0)

# The About sheet's title.
AboutTitle = About Baylee

# The About sheet's header subtitle.
AboutSubtitle = Unofficial, non-commercial open-source fan project

# The About sheet: section heading over the fan-content and card-data notices.
AboutSectionLegal = Fan Content & Card Data

# The About sheet: section heading over the software licence and source offer.
AboutSectionSource = Free Software & Source Code

# The About sheet: hyperlink label for the GNU AGPL v3.0 licence text.
AboutLicenceLink = GNU AGPL v3.0 Licence

# The About sheet: the licence of this program.
AboutLicence = Baylee is free software: you may run, study, share and change it under the GNU Affero General Public License, version 3. Whoever runs a changed gateway offers its players that version’s source. A changed version says so and does not pass itself off as the official Baylee (NOTICE).

# The About sheet: the heading over the third-party licences.
AboutThirdParty = Third-party licences

# The About sheet: subheading for typefaces.
AboutCatTypography = Typefaces

# The About sheet: the interface's and the card text's typefaces.
AboutFonts = Alegreya Sans (Juan Pablo del Peral, Huerta Tipográfica) and Faustina (Omnibus-Type): SIL Open Font License 1.1.

# The About sheet: subheading for icons and card symbols.
AboutCatIcons = Icons & Card Symbols

# The About sheet: the icon font.
AboutIcons = Font Awesome Free 6.7.2 (Fonticons, Inc.): the font files under the SIL Open Font License 1.1.

# The About sheet: the mana font.
AboutMana = Mana 1.18 (Andrew Gioia): SIL Open Font License 1.1. The symbols it draws are Wizards of the Coast’s.

# The About sheet: subheading for preconstructed deck lists.
AboutCatDecks = Preconstructed Decks

# The About sheet: the preconstructed deck lists.
AboutPrecons = Preconstructed deck lists from MTGJSON (Zach Halpern): MIT License.

# The About sheet: subheading for the engine, graphics and video libraries.
AboutCatEngine = Engine, Graphics & Video

# The About sheet: engine, WebGPU and AV1/AVIF decoding credits.
AboutEngine = Bevy 0.20 and wgpu / Naga (MIT or Apache-2.0) render the 3D table, shaders and interface; rav1d / dav1d via re_rav1d (VideoLAN, ISRG Prossimo & Rerun: BSD-2-Clause) decodes animated AV1 / AVIF backdrops and portraits.

# The About sheet: subheading for networking, server and persistence crates.
AboutCatNetwork = Networking, Server & Database

# The About sheet: networking, TLS and database credits.
AboutNetwork = Tokio, Axum and Hyper (MIT), Rustls (Apache-2.0, ISC or MIT), ureq / ehttp / ewebsock and SeaORM (MIT or Apache-2.0) power asynchronous networking, TLS transport and PostgreSQL persistence.

# The About sheet: subheading for cryptography and credential storage.
AboutCatCrypto = Cryptography & Account Security

# The About sheet: cryptography and OS keyring credits.
AboutCrypto = OPAQUE (opaque-ke), Argon2id, Ed25519 / X25519 (dalek), ChaCha20-Poly1305 and HKDF (RustCrypto: MIT, Apache-2.0 or BSD-3-Clause) secure sign-in, release signatures and end-to-end encrypted chat; GNOME libsecret (LGPL-2.1+) stores credentials on Linux via D-Bus.

# The About sheet: subheading for music, acoustic samples and scores.
AboutCatAudio = Music, Acoustic Samples & Scores

# The About sheet: procedural synthesis, CC0 acoustic sample banks and scores.
AboutAudio = Original procedural synthesis and physical string models, paired with CC0 1.0 public-domain recordings from VSCO 2 Community Edition & VCSL (Versilian Studios) and FreePats (Gilles Sadowski), plus public-domain classical editions from the Mutopia Project.

# The About sheet: subheading for localisation, QR generation and remaining Rust crates.
AboutCatEcosystem = Localisation, QR & Rust Ecosystem

# The About sheet: the engine and the libraries.
AboutCrates = Bevy and the other Rust crates this build links: each under its own licence (MIT, Apache-2.0 and the like), held to an allow-list by cargo-deny; NOTICE in the source names the rest.

# In-card sign-in progress title.
AuthProgressTitle = Signing in

# In-card registration progress title.
AuthProgressRegisterTitle = Creating account

# In-card guest session progress title.
AuthProgressGuestTitle = Entering as guest

# In-card queue status title.
AuthProgressQueueTitle = Waiting in Login Queue

# Step 1 pill in the sign-in progress view.
AuthStepConnect = Connection

# Step 2 pill in the sign-in progress view.
AuthStepVerify = Verification

# Step 3 pill in the sign-in progress view.
AuthStepSession = Session

# Description while connecting to Baylee Central.
AuthDescConnecting = Establishing encrypted connection to Baylee Central…

# Description while connecting to a direct gateway.
AuthDescConnectingGateway = Establishing connection to gateway…

# Description during OPAQUE password-authenticated key exchange.
AuthDescAuthenticating = Performing cryptographic key exchange (OPAQUE)…

# Description while restoring profile and opening session.
AuthDescOpeningSession = Synchronising profile, gateways and session…

# Queue position badge text. `$position` is the 1-based queue slot.
# Arguments: position
AuthQueueBanner = Queue position #{ $position } · Your place is reserved

# Estimated queue wait line. `$seconds` is the estimated wait in seconds.
# Arguments: seconds
AuthQueueEstimate = Estimated wait: ~{ $seconds } s

# Queue fallback text when exact position is not reported.
AuthQueueStandby = High server load · Holding your spot in the login queue…

# Closes a sheet.
SheetClose = Close

# The terms sheet's title. `$gateway` the gateway.
# Arguments: gateway
TermsTitle = Before you play at { $gateway }

# The terms sheet's caption. `$version` the version.
# Arguments: version
TermsVersion = Terms of this gateway · version { $version }

# After the version: when the operator last changed them. `$date`.
# Arguments: date
TermsUpdated = updated { $date }

# While the text is asked for.
TermsLoading = Loading the terms…

# The text could not be read; nothing is accepted.
TermsLoadFailed = Couldn’t load the terms

# Asks for the text again.
TermsRetry = Retry

# Signs out, nothing stored (a guest is asked first).
TermsNotNow = Not now

# Accepts the terms shown.
TermsAccept = Accept & continue

# Why Accept waits.
TermsScrollToAccept = Read to the end to accept

# While the acceptance is on its way.
TermsSending = Sending…

# What accepting stores, and where.
TermsStoredNote = Read to the end to accept. Your acceptance (version and time) is stored with your account on this gateway; this device remembers it too.

# A guest pressed Not now.
TermsGuestAsk = A guest that signs out loses its decks. Sign out anyway?

# The guest stays and reads on.
TermsStay = Stay

# The guest signs out after all.
TermsSignOut = Sign out

# Declines the terms and deletes the account (its own confirmation
# follows). The terms text names this button word for word.
TermsDecline = Decline and delete account

# Decides later: signs out of the gateway, nothing accepted.
TermsLater = Later (sign out)

# Decides later on a gateway's terms while signed in at Baylee Central:
# leaves this gateway, and the sign-in at Central stands.
TermsLaterGateway = Later (leave this gateway)

# For a Baylee account: deletes its data on this gateway (decks,
# settings, friends); the Baylee account itself stays.
TermsDeleteHere = Delete my data on this gateway

# Under the text, for a Baylee account: where the acceptance is kept.
TermsStoredCentral = Read to the end to accept. Your acceptance (version, text and time) is kept with your Baylee account at Baylee Central, so another device does not ask again.

# The heading of what the client itself says about chat, after a
# gateway's terms on the same sheet.
TermsChatTitle = Chat

# What the client itself says about chat: true of every gateway that
# offers chat, since the client does the encrypting, so no gateway's
# text can weaken it.
TermsChatNote = Where a gateway offers chat, messages to friends and to your table are end-to-end encrypted: your device encrypts them, only the recipients’ devices decrypt them, and the gateway passes them on without being able to read them. It sees only who writes to whom, when, and how much. If you report a message, your device sends its text to this gateway’s moderators. Computer opponents and spectators take no part in chat.

# The sheet's title for Baylee Central's own terms.
CentralTermsTitle = Terms of use of Baylee Central

# The caption for Baylee Central's own terms. `$version` version.
# Arguments: version
CentralTermsVersion = Your Baylee account · version { $version }

# The hint of the deletion's confirmation for a Baylee account on a
# gateway: only its data here goes.
DeleteGatewayDataHint = Your decks, settings and friends on this gateway go for good. Your Baylee account stays.

# A clock's span in minutes. `$count` minutes.
# Arguments: count
ClockMinutes = { $count } min

# How long a running table has gone, under an hour. `$count` minutes.
# Arguments: count
RunningMinutes = { $count } min

# How long a running table has gone. `$count` hours, `$minutes` minutes.
# Arguments: count, minutes
RunningHours = { $count } h { $minutes } min

# A clock's span in seconds. `$count` seconds.
# Arguments: count
ClockSeconds = { $count } s

# The `classic` clock's name: three minutes, the default.
ClockClassic = classic

# The `casual` clock's name.
ClockCasual = casual

# The `standard` clock's name.
ClockStandard = standard

# The `blitz` clock's name.
ClockBlitz = blitz

# The `untimed` clock's name.
ClockUntimed = untimed

# The `bullet` clock's name: fifteen seconds.
ClockBullet = bullet

# The `rapid` clock's name: forty-five seconds.
ClockRapid = rapid

# The `quick` clock's name: one minute.
ClockQuick = quick

# The `brisk` clock's name: ninety seconds.
ClockBrisk = brisk

# The `relaxed` clock's name: five minutes.
ClockRelaxed = relaxed

# The `leisurely` clock's name: fifteen minutes.
ClockLeisurely = leisurely

# The `patient` clock's name: twenty minutes.
ClockPatient = patient

# The `unhurried` clock's name: half an hour.
ClockUnhurried = unhurried

# The `marathon` clock's name: an hour.
ClockMarathon = marathon

# The `bullet` clock's help line.
ClockBulletHelp = Fifteen seconds a decision: no time to think twice.

# The `rapid` clock's help line.
ClockRapidHelp = Forty-five seconds a decision.

# The `quick` clock's help line.
ClockQuickHelp = One minute a decision.

# The `brisk` clock's help line.
ClockBriskHelp = Ninety seconds a decision.

# The `relaxed` clock's help line.
ClockRelaxedHelp = Five minutes a decision.

# The `leisurely` clock's help line.
ClockLeisurelyHelp = Fifteen minutes a decision.

# The `patient` clock's help line.
ClockPatientHelp = Twenty minutes a decision.

# The `unhurried` clock's help line.
ClockUnhurriedHelp = Half an hour a decision.

# The `marathon` clock's help line.
ClockMarathonHelp = An hour a decision, the longest there is.

# The `casual` clock's help line.
ClockCasualHelp = Ten minutes a decision.

# The `classic` clock's help line.
ClockClassicHelp = Three minutes a decision; the default.

# The `standard` clock's help line.
ClockStandardHelp = Two minutes a decision.

# The `blitz` clock's help line.
ClockBlitzHelp = Thirty seconds a decision.

# The `untimed` clock's help line.
ClockUntimedHelp = No decision clock; an absent player can still be stood in for.

# A table filter: leave out tables of house AIs only.
PlayHideAiOnly = Hide AI-only

# A table filter: two-chair tables.
PlayDuel = Duel

# The tables' sort: the gateway's order.
PlaySortNewest = newest

# The tables' sort: most open chairs first.
PlaySortOpenSeats = open seats

# The tables' sort: by name.
PlaySortName = name

# Before a Join: the next game's deck is of another format than the
# host's. `$format` mine, `$host_format` the host's.
# Arguments: format, host_format
PlayFormatWarning = Your next-game deck is { $format }; this table's host plays { $host_format }. You can pick another deck in the room.

# A template card: Commander.
TemplateCommander = Commander

# A template card: a twenty-life duel.
TemplateDuel = Duel 20

# A template card: every seat starts with five lands.
TemplateFiveLand = Five-land start

# A template card: decks of every format at one table.
TemplateMixed = Mixed

# The rules line: starting life. `$amount` life.
# Arguments: amount
RulesLife = { $amount } life

# The rules line: one free mulligan. `$count` the count.
# Arguments: count
RulesMulligans =
    { $count ->
        [one] { $count } free mulligan
       *[other] { $count } free mulligans
    }

# The rules line: the five-land start.
RulesFiveLands = five lands in play

# The rules line: a mixed table takes a deck of any format.
RulesMixed = decks of any format

# The footer hint: Enter on a table row.
PlayHintJoin = on a row to join

# Why the starts are off while the player's game runs. `$table` the table.
# Arguments: table
PlayPlayingAt = You are playing at { $table }

# Why the starts are off without a game host (`POST /lobby/games` 503).
PlayNoHost = This gateway has no game host right now

# The hero on first run, and why Play the house waits.
PlayPickToStart = Pick a deck to start

# The hero's caption.
PlayYourNextGame = Your next game

# The hero: choose another deck.
PlayChangeDeck = Change deck

# Recent games' caption.
PlayRecentGames = Recent games · this session

# A recent game against the house alone.
PlayVsHouse = vs the house

# A recent game's opponents. `$opponents` their names.
# Arguments: opponents
PlayVs = vs { $opponents }

# A recent game won.
PlayWon = won

# A recent game lost.
PlayLost = lost

# A recent game drawn.
PlayDrawn = draw

# A recent game again, one press.
PlayRematch = Rematch

# A recent game's settings in the Create-table sheet.
PlayEditAndRematch = Edit and rematch

# Over the tables while the player holds a chair. `$table` the table.
# Arguments: table
PlayJoinOff = Join is off while you are seated at { $table }

# A table being played.
PlayPlaying = playing

# A table's chairs. `$count` taken, `$total` chairs.
# Arguments: count, total
PlaySeats = { $count }/{ $total } seats

# A table's house chairs. `$count` the count.
# Arguments: count
PlayAiCount = AI ×{ $count }

# A locked table's inline password box, while empty.
PlayPassword = Password

# The sheet's name field.
SheetName = Name

# The sheet's players control.
SheetPlayers = Players

# The sheet's templates.
SheetTemplate = Template

# The sheet's empty password box.
SheetNoPassword = No password

# The sheet's clock control.
SheetClock = Clock

# The sheet's way out.
SheetCancel = Cancel

# The sheet's primary over a room.
SheetApply = Apply

# The sheet's primary.
SheetOpenTable = Open table

# The sheet's title over a room.
SheetEditRules = Edit rules

# A new table's name. `$player` the host's name.
# Arguments: player
SheetDefaultName = { $player }’s table

# The room's badge, and its rules line, for a locked room.
RoomPasswordSet = password set

# The room's Copy invite.
RoomCopyInvite = Copy invite

# Copy invite, once copied.
RoomInviteCopied = Invite copied

# The rules rail's first line. `$format` the format, `$count` the chairs.
# Arguments: format, count
RoomRulesPlayers = { $format } · { $count } players

# The rail: sides.
RoomTeamsOn = Teams: on

# The rail: no sides.
RoomTeamsOff = Teams: off

# The rail: sides for each chair.
RoomSetTeams = Set teams
RoomTeam = Team
RoomTeamCreate = Add to team
RoomTeamDrop = Drag a player here to form a new team.
RoomTeamFree = No team
RoomTeamDrag = Drag a tile onto a team or tap the tile. Empty teams disappear automatically.
RoomTeamSelect = Choose a team
RoomPlayerDetails = Seat details
RoomDetailsHint = Details and team selection
RoomSeatMap = Seating chart
RoomSeatMapHint = Gold marks your seat and a bright ring marks this seat. Matching colours indicate teammates.
RoomMoveSeat = Change seat
RoomTeamNew = New team
RoomTeamsDone = Done with teams
RoomBalance = Split seats
RoomEveryoneSolo = Free for all
RoomSolo = Solo
RoomTeamHint = Seats alternate between teams. You can reassign any seat below. Players who switch teams must ready up again.
RoomTeamInterrupted = The split was interrupted. Check the teams before starting.
RoomTeamConflict = Everyone is on the same team. Leave at least one opposing side.
RoomSaveAll = Save changes
RoomControls = Fill seat
RoomMcpGuide = Pair an external agent, copy its launch command and approve its request at the table.
RoomMatchFormat = Matching format
RoomClearFilters = Clear filters
RoomEmptyResults = No matching decks
HostAssistant = Table assistant
HostBadge = Host only
HostHint = Pick an example or describe one change. “Ask AI” shares your text and the seat count. Keep passwords and keys out of the request.
HostPrompt = e.g. Give P2 and P4 30 life and a Sol Ring each
HostTeamsExample = Split all seats into two balanced teams.
HostStartExample = Give P1 and P2 30 life and one Sol Ring each.
HostMoveExample = Swap the starting positions of P1 and P2
# Arguments: seat
HostPairExample = Prepare MCP pairing for P{ $seat }.
HostUnavailable = This action is unavailable here. Check the seat, name and occupant or ask for one change at a time.
HostPreview = Proposal · awaiting confirmation
HostConfirm = Apply now
HostExamples = Examples
HostRoomName = Table
StartOpen = Starting positions
StartClose = Close editor
StartTargets = Seats
StartAll = All
StartQuick = Shortcuts
StartReset = Table defaults
StartCopy = Copy starting position from
StartLands = + 5 basic lands
StartAssistant = AI assistant
StartValues = Starting rules
StartList = Card list
StartFind = Find cards
StartExample = e.g. 35 life and five basic lands
StartCardsExample = e.g. 2 Forest, 1 Sol Ring, 1 Llanowar Elves
StartFindExample = e.g. one-mana green creatures that make mana
StartAsk = Ask AI
StartLocal = Local preview
StartLocalHint = Enter 1–999 life, a list such as 2 Forest, 1 Sol Ring or a card filter in the matching tab. Nothing is sent to Central.
StartReview = Preview · Starting position after applying
StartTake = Add to draft
StartInvalid = Check the selection. Each seat can start with up to 32 permanents.
StartChanged = The room has changed. Preview the changes again.
StartAllOnly = Free mulligans affect the entire table. Select all seats to set them.
StartNoResult = No matching suggestion. Check your input and use only permanent cards from the pool for starting cards.

# A chair nobody holds.
RoomEmptySeat = Open seat
RoomOccupied = Seated
RoomResolveSeats = Decide what to do with the starting positions first.
PlaceOpen = Seating
PlaceClose = Close seating
PlacePick = Choose destination
PlaceAt = Current seat
PlaceTo = Destination
PlaceNote = Choose a destination. The host can also choose which player to move.
PlaceSource = Move
PlaceGo = Take seat
PlaceSwap = Request swap
PlaceHouse = Swap with AI
PlaceMove = Assign and lock
PlaceLock = Lock seat
PlaceUnlock = Unlock seat
PlaceSwapSetup = Swap starting positions only
PlaceChooseSetup = What happens to the starting positions?
PlaceKeep = Keep at seats
PlaceFollow = Follow players
PlaceCopy = Copy
PlaceWaiting = Awaiting reply
PlaceIncoming = Swap request
PlaceAccept = Accept
PlaceDecline = Decline
PlaceCancel = Withdraw
PlaceFixed = Locked by the host
PlaceBound = Bound to this seat
PlaceExplain = Deck and profile move with the player. Team and seat number stay at the seat.
PlaceSaveFirst = Save your table changes first.
PlaceChanged = The seating plan changed. Choose a seat again.
PlaceAvailable = Open
RoomDecks = Decks
# Arguments: games, wins
RoomRecord = { $games } games · { $wins }% wins
RoomMcpJson = Copy MCP JSON
# Arguments: life
RoomSeatLife = { $life } life
RoomWaiting = Waiting

# Why Start waits. `$players` who.
# Arguments: players
RoomWaitingFor = waiting for { $players } to be ready

# Why Start waits, said by the gateway's listing.
RoomNotStartable = not every chair is settled yet

# The seat number matches the numbered chairs in the offline room.
# Arguments: seat
RoomMcpSeat = MCP agent · seat { $seat }
RoomMcpPair = Pair an MCP agent
RoomMcpRevoke = Revoke MCP access and return this chair to the house
RoomMcpRevokeLive = Disconnect agent and revoke access
RoomMcpNotReady = Waiting for the MCP agent
RoomMcpAwaitApproval = Companion waiting for your approval
RoomMcpDisconnected = Approved agent disconnected
RoomMcpOpening = Preparing local pairing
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

# Under the chair sheet's title, for a chair no model plays yet.
ChairAbout = Choose in peace: nothing starts until you press Seat.

# Under the chair sheet's title, for a chair a model already plays.
ChairAboutSeated = A change takes effect once you press Apply.

# The chair sheet with no adapter in the settings file yet.
ChairEmpty = No language model is set up on this computer yet. Add an API adapter here, or pair an agent over MCP (Pair an MCP agent).

# The chair sheet when the settings file cannot be used. `$reason` why.
# Arguments: reason
ChairFileRefused = The settings file for language models cannot be used: { $reason }

# The chair sheet's first row: what the model is played through.
ChairAdapter = Adapter

# The adapter select with no adapter to choose.
ChairAdapterNone = No adapter yet

# Why a select of the chair sheet is off while there is no adapter.
ChairAdapterFirst = Add an adapter first.

# Opens the list of ready-made adapters to add.
ChairAdd = Add

# Why Add is off: nothing is left to add.
ChairAddAll = Every adapter this build knows is already set up.

# An adapter to add that plays through an API. `$name` the provider.
# Arguments: name
ChairAddApi = { $name } · API, needs a key

# The chair sheet's second row: how the adapter gets in.
ChairAccess = Access

# An adapter that plays through a server on this computer.
ChairLocalReady = A server on this computer, no key needed.

# What a local server lists. `$url` its address, `$count` how many models.
# Arguments: url, count
ChairServerListed =
    { $count ->
        [one] { $url } lists { $count } model.
       *[other] { $url } lists { $count } models.
    }

# A local server that does not answer. `$url` its address.
# Arguments: url
ChairServerSilent = Nothing answers at { $url }. Start the server, then check again.

# A local server asked and not answered yet. `$url` its address.
# Arguments: url
ChairServerAsking = Asking { $url } for its models…

# Under a key found in the environment. `$host` where the adapter plays.
# Arguments: host
ChairApiAt = Plays through { $host }.

# A key is kept for the adapter. `$host` the host it goes to.
# Arguments: host
ChairKeyKept = A key for { $host } is kept in this computer's credential store.

# No key is kept for the adapter. `$host` the host.
# Arguments: host
ChairKeyMissing = No key for { $host } yet. One pasted here goes to this computer's credential store, never into a file.

# Keeps the chosen model and effort as the adapter's own, in the settings file.
ChairKeep = Keep as this adapter's default

# Why that is off: nothing differs.
ChairKeepNothing = Model and effort are this adapter's default already.

# The chair sheet's deck row.
ChairDeck = Deck

# A deck every install brings. `$name` its name.
# Arguments: name
ChairDeckBuiltIn = { $name } · built in

# Why Seat is off: no adapter.
ChairSeatNoAdapter = Add an adapter first: a program found on this computer, or an API with its key.

# Why Apply is off: nothing was changed.
ChairNothingChanged = Nothing changed.

# The host's Leave, asked (DESIGN-v5 §5). `$name` the table's name.
# Arguments: name
LeaveHostingQuestion = Leave “{ $name }”?

# Under it: what leaving does to the table.
LeaveHostingHint = You host this table: it passes to the player seated longest, or closes if nobody else is seated.

# Why Start waits: one chair nobody holds. `$count` the count.
# Arguments: count
RoomOpenSeats =
    { $count ->
        [one] Fill { $count } more seat before starting.
       *[other] Fill { $count } more seats before starting.
    }

# The decks' sort: newest save first.
DecksSortSaved = last saved

# The decks' sort: by name.
DecksSortName = name

# The decks' sort: by format.
DecksSortFormat = format

# The decks' sort: by colour identity.
DecksSortColours = colours

# A deck's format: Commander.
FormatCommander = Commander

# A deck's format: anything without a commander.
FormatFreeform = Freeform

# A table's format: decks of every format welcome.
FormatMixed = Mixed

# A deck saved under a minute ago.
SavedJustNow = saved just now

# A deck saved minutes ago. `$count` minutes.
# Arguments: count
SavedMinutesAgo = saved { $count } min ago

# A deck saved hours ago. `$count` hours.
# Arguments: count
SavedHoursAgo = saved { $count } h ago

# A deck saved yesterday.
SavedYesterday = saved yesterday

# A deck saved days ago. `$count` days.
# Arguments: count
SavedDaysAgo = saved { $count } days ago

# A tile's meta line. `$count` cards, `$sideboard` sideboard cards.
# Arguments: count, sideboard
DeckMeta = { $count } · SB { $sideboard }

# A tile's badge: the deck the next game is played with.
DecksNextGame = next game

# A tile's badge: one card will not play. `$count` the count.
# Arguments: count
DecksUnplayable =
    { $count ->
        [one] { $count } card won’t play
       *[other] { $count } cards won’t play
    }

# A tile's badge: the deck holds a card blocked on this gateway.
# `$card` the card's name.
# Arguments: card
DecksBlockedOne = { $card } blocked here

# A tile's badge: the deck holds several cards blocked on this
# gateway. `$count` the count.
# Arguments: count
DecksBlockedMany = { $count } cards blocked here

# Why a deck cannot be played on this gateway, or a card is marked in
# the builder: a block without an end. `$card` the card, `$reason` the
# operator's reason.
# Arguments: card, reason
CardBlocked = { $card } is blocked on this server: { $reason }

# The same, for a block that ends. `$card` the card, `$reason` the reason,
# `$until` when it ends (`2026-10-20 18:00 UTC`).
# Arguments: card, reason, until
CardBlockedUntil = { $card } is blocked on this server until { $until }: { $reason }

# The deck builder's mark on a card blocked on this gateway.
BuildBlocked = blocked here

# The shelf's search box, while empty.
DecksSearchHint = Search decks…

# Play's table sort button. `$order` the order (German: the order alone,
# which says it).
# Arguments: order
PlaySortBy = Sort: { $order }

# The sort button. `$order` the sort.
# Arguments: order
DecksSortBy = Sort: { $order }

# The shelf, when the search matched nothing. `$query` the search.
# Arguments: query
DecksNoMatch = No deck matches “{ $query }”

# A tile's menu: a copy of the deck.
DecksDuplicate = Duplicate

# A tile's menu: the deck's saved versions.
DecksHistory = History…

# A tile's menu: star the deck.
DecksFavourite = Favourite

# A tile's menu: unstar it.
DecksUnfavourite = No longer a favourite

# The empty shelf.
DecksEmptyTitle = Your shelf is empty — start from a house deck, build one, or import a list.

# The New deck tile's line under a pointer, natively.
DecksNewTileHint = or import a list — Ctrl/Cmd+V or drop a file

# The New deck tile's line under a finger, or in a browser.
DecksNewTileTouch = or import a list ›

# A house deck: a copy to the shelf, staying here.
HouseAdd = Add

# A house deck: its cards, in a sheet.
HousePreview = Preview

# The artist's credit under a picture. `$artist` the artist.
# Arguments: artist
ArtCredit = Art · { $artist }

# The history sheet's title. `$deck` the deck.
# Arguments: deck
HistoryTitle = History · { $deck }

# A past version. `$version` the number.
# Arguments: version
HistoryRow = v{ $version }

# The current version. `$version` the number.
# Arguments: version
HistoryCurrentRow = v{ $version } · current

# Over the changes: what this version holds against the deck now.
HistoryAgainstCurrent = Against the current version

# Over the changes: this version is the deck as it is.
HistoryIsCurrent = This is the deck as it is now

# List every card of the version.
HistoryShowAll = Show all cards

# The history sheet's primary.
HistoryRestore = Restore version

# Why Restore is off: the version shown is the deck as it is.
HistoryRestoreCurrent = This is the current version

# The toast after a restore, with Undo.
HistoryRestored = Version restored

# The compare bar: the selected version against the one before it.
HistoryPrevious = Previous

# The compare bar: against the deck as it is now.
HistoryCurrent = Current

# The compare bar: against a second version picked from the list.
HistoryPick = Pick…

# Under the compare bar while the list waits for the pick.
HistoryPicking = Pick the other version in the list.

# The oldest version kept: its start is not known.
HistoryFirstSave = first save

# A version's day: today (its time follows).
HistoryToday = today

# A version's day: yesterday (its time follows).
HistoryYesterday = yesterday

# A version's change line: copies added and removed. `$added` `$removed`.
# Arguments: added, removed
HistoryDeltaCopies = +{ $added } −{ $removed }

# A version's change line: printings changed. `$count` how many.
# Arguments: count
HistoryDeltaPrinting = { $count }× printing

# A version's change line: finishes changed. `$count` how many.
# Arguments: count
HistoryDeltaFinish = { $count } foil

# A version's change line: languages changed. `$count` how many.
# Arguments: count
HistoryDeltaLanguage = { $count }× language

# A version's change line: notes changed. `$count` how many.
# Arguments: count
HistoryDeltaNote = { $count }× note

# A diff row's tag: only on the newer side.
HistoryTagAdded = added

# A diff row's tag: only on the older side.
HistoryTagRemoved = removed

# A diff row's tag: another count of the same printing.
HistoryTagCount = count

# A diff row's tag: another printing.
HistoryTagPrinting = printing

# A diff row's tag: another finish.
HistoryTagFinish = finish

# A diff row's tag: another language.
HistoryTagLanguage = language

# A diff row's tag: another note.
HistoryTagNote = note

# A diff row: the note changed. `$card` the card.
# Arguments: card
HistoryNoteChanged = { $card } · note changed

# The title's tag on a house deck's history.
HistoryHouseTag = House deck · read-only

# The history sheet's footer: the selected version in the export
# dialog.
HistoryExport = Export…

# The builder, offline, where History would be.
HistoryNeedsGateway = History needs the gateway

# The builder's title while the deck has no name yet.
BuildUntitled = New deck

# The header's save button.
BuildSave = Save

# Why Save is off: nothing has changed since the last save.
BuildNothingToSave = Nothing to save

# The save state: one edit not saved yet.
BuildUnsavedOne = Unsaved · 1 change

# The save state: `$count` edits not saved yet.
# Arguments: count
BuildUnsavedMany = Unsaved · { $count } changes

# The save state while the request is out.
BuildSaving = Saving…

# The save state a moment after a save.
BuildSavedNow = Saved · just now

# The save state `$count` minutes after a save.
# Arguments: count
BuildSavedAgo = Saved · { $count } min ago

# The save state of a deck opened and not changed.
BuildSaved = Saved

# The save state of a new deck nothing was done to yet.
BuildNotSaved = Not saved yet

# The save state after the gateway refused or did not answer.
BuildSaveFailed = Couldn't save

# The header menu: rename the deck.
BuildRename = Rename

# The header menu: empty the deck (it asks first).
BuildEmptyDeck = Empty the deck…

# The header menu: the settings screen.
BuildSettings = Builder settings

# Back with unsaved changes: the question.
BuildDiscardQuestion = Discard changes?

# Back with unsaved changes: what is at stake.
BuildDiscardBody = This deck has unsaved changes. A draft stays on this device until you save or discard it.

# Back with unsaved changes: stay.
BuildKeepEditing = Keep editing

# Back with unsaved changes: leave without saving.
BuildDiscard = Discard

# A kept draft came back when its deck was opened again.
BuildDraftRestored = Your unsaved draft is back

# The search box's syntax help, beside the box.
BuildSyntax = syntax

# The syntax help's title.
BuildSyntaxTitle = What the search understands

# Syntax help: `t:`.
BuildSyntaxType = type line contains

# Syntax help: `o:`.
BuildSyntaxText = rules text contains

# Syntax help: `c:`.
BuildSyntaxColour = at least these colours

# Syntax help: `id<=`.
BuildSyntaxIdentity = colour identity within

# Syntax help: `mv`.
BuildSyntaxMana = mana value

# Syntax help: `pow`.
BuildSyntaxPower = power (also tou, loy)

# Syntax help: `m:`.
BuildSyntaxCost = mana cost holds these symbols

# Syntax help: `is:commander`.
BuildSyntaxCommander = can lead a deck

# Syntax help: `is:partial`.
BuildSyntaxPartial = plays with a known gap

# Syntax help: a minus.
BuildSyntaxNot = not

# Syntax help: `!"…"`.
BuildSyntaxExact = exactly this name

# Syntax help: `or`.
BuildSyntaxOr = either

# Syntax help: `r:`.
BuildSyntaxRarity = a printing's rarity

# Syntax help: `s:`.
BuildSyntaxSet = printed in this set

# Syntax help: `f:`.
BuildSyntaxFormat = may be played in this format

# Syntax help: `banned:`.
BuildSyntaxBanned = banned in this format (also restricted:)

# The pool's filter disclosure. Chip budget 14.
BuildFilters = Filters

# The filter rail's type section.
BuildRailType = Card type

# The filter rail's mana value section.
BuildRailMana = Mana value

# The filter rail's switches.
BuildRailShow = Show

# The pool's count line, then what narrows it: `$chips`.
# Arguments: chips
BuildAlsoNarrowing = also narrowing: { $chips }

# A pool row's menu: choose a printing.
BuildChoosePrinting = Choose printing…

# A pool row's menu: open the card sheet.
BuildOpenCard = Open card

# The card window's primary through a row door (windows-b6 §A.3).
CardAddToDeck = Add to deck

# The card window's primary through a picture door on a deck row.
CardApplyPrinting = Apply printing

# The card window: set this card as the commander.
CardSetCommander = Set as commander

# The card window: this card is the commander.
CardIsCommander = Is commander

# The card window: turn a two-faced printing over.
CardFlip = Flip

# The card window: unlock the finishes this printing was not sold in.
CardAnyFinish = any finish

# The card window: the rules text shown is the compiled English Oracle.
CardEnglishText = English text

# The card window offline, or with no catalog: one printing only.
CardMorePrintings = More printings need the gateway

# The card window's printing section heading.
CardHeadPrinting = PRINTING

# The card window's count section heading.
CardHeadInDeck = IN THIS DECK

# The card window's main-deck stepper.
CardMain = Main

# The card window's sideboard stepper.
CardSide = Sideboard

# The card window's language chips' label.
CardLanguage = Language

# The card window's finish chips' label.
CardFinish = Finish

# A pool row's menu, or the card sheet: add to the main deck.
BuildAddToMain = Add to main

# A pool row's menu, or the card sheet: add to the sideboard.
BuildAddToSide = Add to sideboard

# A deck row's menu: move one copy to the sideboard.
BuildMoveToSide = Move to sideboard

# A deck row's menu: move one copy to the main deck.
BuildMoveToMain = Move to main

# A deck row's menu: take the whole row out.
BuildRemoveAll = Remove all

# The key-hint footer: arrows.
BuildHintMove = move

# The key-hint footer: Enter.
BuildHintAdd = add

# The key-hint footer: Shift+Enter.
BuildHintOther = other list

# The key-hint footer: `/`.
BuildHintSearch = search

# The key-hint footer: Space.
BuildHintPreview = card

# The commander slot's label.
BuildCommander = Commander

# The commander slot with nobody in it.
BuildNoCommander = none

# The commander slot's way to choose one.
BuildChoose = Choose

# The commander slot's way to add a partner.
BuildPartner = Partner

# Deck tab: the main deck. Tab budget 16.
BuildTabMain = Main

# Deck tab: the sideboard.
BuildTabSide = Sideboard

# Deck tab: the statistics.
BuildTabStats = Stats

# The deck's grouping: by card type.
BuildByType = By type

# The deck's grouping: by mana value.
BuildByManaValue = By mana value

# The deck's grouping: by colour.
BuildByColour = By colour

# Fold every section of the deck list.
BuildCollapseAll = Collapse all

# Open every section of the deck list.
BuildExpandAll = Expand all

# A mana-value section. `$mana_value` the value.
# Arguments: mana_value
BuildManaValue = Mana value { $mana_value }

# The last mana-value section. `$mana_value` the value.
# Arguments: mana_value
BuildManaValueUp = Mana value { $mana_value }+

# A colour section: two colours or more.
BuildMulticolour = Multicoloured

# The deck's footer: one card the engine does not fully play.
BuildShakyOne = 1 card is not fully implemented

# The deck's footer: `$count` cards the engine does not fully play.
# Arguments: count
BuildShakyMany = { $count } cards are not fully implemented

# Stats: the curve's heading.
BuildManaCurve = Mana curve

# Stats: what the curve counts.
BuildCurveNote = nonland cards by mana value

# Stats: which type the curve lights. `$card_type` the type.
# Arguments: card_type
BuildCurveLit = { $card_type } highlighted

# Stats: the colour pips' heading.
BuildColourPips = Colour pips

# Stats: the land share. `$count` lands, `$total` cards.
# Arguments: count, total
BuildLandShare = { $count } of { $total }

# Stats: draw a sample hand.
BuildDrawSeven = Draw seven

# Stats: what Draw seven does.
BuildDrawNote = a fresh shuffle each press · no card leaves the deck

# Stats: nothing to count yet.
BuildStatsEmpty = Add cards to see the deck's numbers

# The phone's deck rail: the newest additions.
BuildLastAdded = Last added

# The narrow builder's tab bar: the pool.
BuildPanePool = Pool

# The narrow builder's tab bar: the deck.
BuildPaneDeck = Deck

# The builder with no card search on its gateway.
BuildNoCatalog = This gateway has no card search — the pool shows the compiled cards only

# The settings section: graphics.
SectionGraphics = Graphics & performance
SectionGraphicsShort = Graphics
SettingsPersonalGroup = Play and appearance
SettingsServiceGroup = Account and services
SettingsWindowAndQuality = Window and image quality
SettingsFramePacing = Frame rates
SettingsTableCamera = Table and camera
SettingsGameAtmosphere = Atmosphere
SettingsOutput = Sound output
SettingsSoundtrack = Soundtrack
SettingsConnectionUnchecked = Not checked yet
SettingsConnectionChecking = Checking reachability…

# The settings section: sound.
SectionAudio = Audio

# The settings section: language, text, preview.
SectionDisplay = Display & Interface

# The settings section: keys.
SectionControls = Controls

# The settings section: automation.
SectionGameplay = Gameplay

# The settings section: the account.
SectionAccount = Account

# The settings section: the gateway.
SectionNetwork = Gateway & downloads

# The settings section: the language-model seat.
SectionLanguageModels = Language models

# The settings section: the updater.
SectionUpdates = Updates

# The settings section: what is kept and sent.
SectionPrivacy = Privacy & Data

# A row's storage tag: this device.
TagDevice = this device

# A row's storage tag: the account, on every device.
TagAccount = your account

# A row's storage tag: this machine's seat file.
TagMachine = this machine

# The settings search field's hint.
SettingsSearch = Search settings…

# The settings search found nothing.
SettingsNoMatch = Nothing matches

# Puts the shown section's rows back.
SettingsResetSection = Reset this section

# Confirming Reset this section. `$name` is the section's name.
# Arguments: name
SettingsResetSectionQuestion = Reset { $name }?

# Under it: what resetting a section does.
SettingsResetSectionHint = This puts every setting in this section back to its default.

# The confirmation button for Reset this section.
SettingsResetSectionConfirm = Reset

# Display & Interface, on a chip.
SectionDisplayShort = Display

# Network & Gateway, on a chip.
SectionNetworkShort = Network

# Language models, on a chip.
SectionModelsShort = Models

# Privacy & Data, on a chip.
SectionPrivacyShort = Privacy

# An account row before sign-in.
SettingsSignInToChange = Sign in to change

# The rule over Graphics' account rows.
SettingsAccountRule = Your account's rows hold on every device; a device row never raises them

# The save line under a section.
SettingsSaveLine = Saved at once · tagged rows go with your account

# The save line before sign-in.
SettingsSaveLineOffline = Saved on this device · sign in and the tagged rows follow your account

# Graphics: the preset.
RowPreset = Preset

# Graphics: what the preset does.
HelpPreset = Writes this device's rows below; Custom once one of them differs

# Graphics: the GPU the preset was picked for. $gpu its name.
# Arguments: gpu
HelpPresetAuto = Picked for { $gpu }

# Graphics: windowed, borderless or fullscreen.
RowDisplayMode = Display mode

# Graphics: the display mode's revert.
HelpDisplayMode = A change asks to be kept and reverts in 15 s

# A display mode.
DisplayWindowed = Windowed

# A display mode.
DisplayBorderless = Borderless

# A display mode.
DisplayFullscreen = Fullscreen

# The 15-s revert's question. $count seconds left.
# Arguments: count
KeepDisplayMode = Keep these settings? Reverts in { $count } s

# Keeps a changed display mode.
KeepIt = Keep

# Puts the display mode back at once.
RevertIt = Revert

# Graphics: which monitor.
RowMonitor = Monitor

# Graphics: the monitor row.
HelpMonitor = Which screen the window stands on

# Graphics: edge smoothing's cost.
HelpAntiAliasing = Smooths card edges and lettering · GPU ↑

# Graphics: anti-aliasing on a phone.
AntiAliasingLocked = Off on phones — tilers pay most for it

# Graphics: vsync's effect.
HelpVSync = Waits for the display: no tearing, one frame of delay · power ↓

# Graphics: the frame limit's effect.
HelpFrameLimit = Caps frames per second · lower is cooler and quieter

# Graphics: the rest limit's effect.
HelpRestLimit = Frames per second at a table where nothing has happened for two seconds · power ↓↓

# Graphics: the background limit's effect.
HelpBackgroundLimit = Frames per second while another window has the focus · power ↓↓

# Graphics: the frame-time counter.
RowShowFrameRate = Show frame rate

# Graphics: the counter.
HelpShowFrameRate = A small counter in a corner; a report carries it too

# Graphics: the painting behind the panels.
RowBackdrop = Backdrop

# Graphics: the backdrop's effect.
HelpBackdrop = The painting behind every screen; Plain is the easiest to read and the cheapest frame

# A backdrop.
BackdropPainting = Painting

# A backdrop.
BackdropDimmed = Dimmed

# A backdrop.
BackdropPlain = Plain

# Graphics: ambient detail's effect.
HelpAmbient = Drifting light and dust; never above your account's Atmosphere · GPU ↑

# Ambient detail: standing still.
AmbientStill = Still

# Ambient detail: the lighter one.
AmbientSoft = Soft

# Ambient detail: everything.
AmbientFull = Full

# Graphics: the account's atmosphere.
HelpAtmosphere = The ceiling for ambient detail on every device

# Graphics: the account's reduce-motion switch.
RowHoldStill = Hold the table still

# Graphics: holding the table still.
HelpHoldStill = Cards jump instead of gliding, everywhere; every rule stays

# Graphics: the sky.
HelpSky = The light behind the table: follows your clock, or stays at day or night

# Audio: the master volume.
HelpMaster = Every sound, the music included

# Audio: the music.
RowMusic = Music

# Audio: the music's theme.
RowMusicTheme = Music theme

# Audio: the recorded soundtrack (default), fifteen synthesised suites and automatic rotation.
HelpMusicTheme = The Baylee soundtrack is recorded music for sign-in, lobby, games, results and the Tower, and its title melody returns at a game’s great moments. The fifteen suites are synthesised for your games; Rotating chooses a different one each game.

# Audio: the recorded soundtrack, the default theme; selection hint.
MusicThemeSaga = Baylee soundtrack (recorded)

# Compact theme button; the full name remains in the selection hint.
MusicThemeSagaShort = Baylee soundtrack

# Audio: suite one.
MusicThemeEmber = Ember Path

# Audio: suite two.
MusicThemeGlass = Moon Glass

# Audio: suite three.
MusicThemeThorn = Thorn Crown

# Audio: suite four.
MusicThemeTide = Mist Harbour

# Additional suite: Velvet Night · Piano.
MusicThemeVelvet = Velvet Night · Piano

# Compact suite button; the full name and genre remain in the selection hint.
MusicThemeVelvetShort = Velvet Night

# Additional suite: Copperwork · Baroque.
MusicThemeCopper = Copperwork · Baroque

# Compact suite button; the full name and genre remain in the selection hint.
MusicThemeCopperShort = Copperwork

# Additional suite: Juniper · Folk.
MusicThemeJuniper = Juniper · Folk

# Compact suite button; the full name and genre remain in the selection hint.
MusicThemeJuniperShort = Juniper

# Additional suite: Lagoon Light · Bossa.
MusicThemeLagoon = Lagoon Light · Bossa

# Compact suite button; the full name and genre remain in the selection hint.
MusicThemeLagoonShort = Lagoon Light

# Additional suite: Lanterns · Jazz waltz.
MusicThemeLantern = Lanterns · Jazz waltz

# Compact suite button; the full name and genre remain in the selection hint.
MusicThemeLanternShort = Lanterns

# Additional suite: Neon Path · Synthwave.
MusicThemeNeon = Neon Path · Synthwave

# Compact suite button; the full name and genre remain in the selection hint.
MusicThemeNeonShort = Neon Path

# Additional suite: Pixelstorm · Chiptune.
MusicThemeCircuit = Pixelstorm · Chiptune

# Compact suite button; the full name and genre remain in the selection hint.
MusicThemeCircuitShort = Pixelstorm

# Additional suite: Mosaic · Marimba.
MusicThemeMosaic = Mosaic · Marimba

# Compact suite button; the full name and genre remain in the selection hint.
MusicThemeMosaicShort = Mosaic

# Additional suite: Orbit · Ambient.
MusicThemeOrbit = Orbit · Ambient

# Compact suite button; the full name and genre remain in the selection hint.
MusicThemeOrbitShort = Orbit

# Additional suite: Iron Pulse · Breakbeat.
MusicThemeIron = Iron Pulse · Breakbeat

# Compact suite button; the full name and genre remain in the selection hint.
MusicThemeIronShort = Iron Pulse

# Audio: suite five.
MusicThemeStar = Starfall

# Recorded instrument bank.
RowMusicSamples = Instrument sound

# Source and playback rates of the banks.
HelpMusicSamples = For game music, Studio prepares the CC0 recordings for 48 kHz; Original uses the 44.1 kHz bank. Baylee’s remembrance always uses its stereo piano and strings at 48 kHz.

# Prepared 48-kHz sound.
MusicSamplesStudio = Studio

# Original 44.1-kHz recordings.
MusicSamplesOriginal = Original

# Change suite between games.
MusicThemeRotating = Rotating

# Audio: the music's volume.
HelpMusic = Music throughout the title screen, lobby and game

# Audio: the table's sounds.
HelpEffects = The table's sounds, under your account's Table sounds

# Audio: silence behind other windows.
HelpMuteUnfocused = Silence while another window has the focus

# Audio: the account's table sounds.
RowTableSounds = Table sounds

# Audio: the account's ceiling.
HelpTableSounds = Off, half or full on every device; Off wins over every slider

# Display: the language.
HelpLanguage = The interface's language, and the card text's where the gateway has it

# Display: the five text steps.
RowTextSize = Text size

# Display: the text steps.
HelpTextSize = Five steps for every screen outside the table · Ctrl/Cmd + = − 0

# Display: the card preview's size.
RowPreviewSize = Card preview size

# Display: the preview.
HelpPreviewSize = How large a card shows when pointed at

# Display: the text face.
RowTextFace = Prefer the text face

# Display: the text face's effect.
HelpTextFace = Draw cards as text instead of their print; the modifier key swaps for as long as it is held

# Controls: the shell's shortcuts.
RowShellKeys = Shortcuts

# Controls: rebinding a shortcut.
HelpShellKeys = The keys of every screen outside the table; a key already in use is refused, a second press takes it

# Controls: the table's keys.
RowTableKeys = Table keys

# Controls: the table's keys.
HelpTableKeys = The keys while a game is open

# Gameplay: automation.
HelpAutomation = What the client answers for you; no rule changes

# Gameplay: kept ability answers.
RowAbilityAnswers = Ability answers

# Gameplay: kept ability answers.
HelpAbilityAnswers = Answers you asked the client to keep giving

# Account: the handle.
RowHandle = Handle

# Account: the handle.
HelpHandle = What other players see you as

# Account: copies the handle.
CopyHandle = Copy my handle

# Account: signing out.
RowSignOut = Sign out

# Account: what signing out does.
HelpSignOut = Ends this session here and on the gateway

# Account: what deleting does.
HelpDeleteAccount = The account, its decks and its settings, for good

# Network: the gateway.
RowGateway = Gateway

# Network: the gateway row.
HelpGateway = Where this client plays, and which version it runs

# Network: back to the list.
HelpSwitchGateway = Back to the list of gateways

# Network: the connection's state.
RowDiagnostics = Diagnostics

# Network: diagnostics.
HelpDiagnostics = The connection's state as text, to copy into a report

# Copies diagnostics.
CopyAsText = Copy as text

# Network: playing offline.
NetworkOffline = Offline · local decks, no gateway

# Language models: the profiles.
RowProfiles = Profiles

# Opens a profile's sheet.
ProfileOpen = Edit

# The report's attachments, a disclosure.
ReportAttachments = Attachments

# Beside it: how many are ticked of how many this report has.
# Arguments: count, total
ReportAttachmentsCount = { $count } of { $total }

# Under the report's text: `$count` characters of `$max`, and how to name
# a card or a player (window B).
# Arguments: count, max
ReportSmallLine = { $count } / { $max } characters · # a card · @ a player

# Why the report's Send is off when no gateway or service is known: the
# route line above it says the rest.
ReportNowhere = Nowhere to send it

# The report's footer: shows the body as it goes.
ReportWhatIsSent = What is sent

# A `#` suggestion's zone: the seat's own hand.
ReportRefHand = Hand

# A `#` suggestion's zone.
ReportRefBattlefield = Battlefield

# A `#` suggestion's zone.
ReportRefStack = Stack

# A `#` suggestion's zone.
ReportRefGraveyard = Graveyard

# A `#` suggestion's zone.
ReportRefExile = Exile

# A `#` suggestion's zone.
ReportRefCommand = Command

# A `#` suggestion's zone: shown for the question being answered.
ReportRefShown = Shown

# A `#` suggestion's zone: a revealed library top.
ReportRefLibraryTop = Library top

# A suggestion's place: a card seen earlier in the game, named by the
# game log and no longer in sight (#14).
ReportRefLogged = Seen this game

# Whose a `#` suggestion is, when it is the reader's.
ReportRefYours = yours

# The confirmation: how many cards the text names, one.
# Arguments: count
ReportConfirmCardRefs =
    { $count ->
        [one] { $count } card reference
       *[other] { $count } card references
    }

# The confirmation: how many players the text names, one.
# Arguments: count
ReportConfirmPlayerNames =
    { $count ->
        [one] { $count } player name
       *[other] { $count } player names
    }

# Where a report goes, signed in: the gateway, by name or address.
# Arguments: gateway
ReportGoesGateway = Goes to { $gateway } with your session

# Updates: checking on its own.
RowCheckUpdates = Check automatically

# Updates: what checking sends.
HelpCheckUpdates = Asks GitHub at start and every six hours; GitHub sees your IP address and this version. Off: no request at all

# Updates: installing on its own.
RowInstallUpdates = Install automatically

# Updates: installing.
HelpInstallUpdates = Downloads a signed update and installs it when you quit

# Updates: parallel connections while downloading.
RowParallelDownloads = Parallel downloads

# Updates: parallel downloads help.
HelpParallelDownloads = Splits large updates across multiple connections for faster downloads

# Updates: asking now.
RowCheckNow = Check now

# Updates: what was found, and why it does not install.
HelpCheckNow = What the last check found, and why an update does not install itself

# Privacy: what is kept and sent.
RowWhatIsKept = What is kept and sent

# Privacy: the true list.
HelpWhatIsKept = The gateway keeps your account, decks, settings and which terms you accepted. This client sends, on its own, only update checks to GitHub (desktop, while checking is on), crash reports once you agree, while an offline game runs an anonymous still-playing count (unless switched off below), and asks Scryfall for card images in a browser

# Privacy: what a report may carry.
RowReportConsent = What a report may carry

# Privacy: what a report carries, chosen on the form before it is sent
# (an opt-out, not a consent; crash reports are asked for apart).
HelpReportConsent = Ticked here, ticked on the report form; a report shows exactly what is sent

# Privacy: crash reports.
RowCrashReports = Crash reports

# Privacy: crash reports.
HelpCrashReports = After a crash: send a report, ask each time, or never

# Privacy: the anonymous offline count.
RowUsageCount = Send anonymous usage count

# Privacy: the anonymous offline count.
HelpUsageCount = While you play offline, says once a minute that a game is running: no account, no device id, nothing about the game

# Crash reports: always.
CrashSend = Send

# Crash reports: ask.
CrashAsk = Ask

# Crash reports: never.
CrashNever = Never

# Privacy: the report form.
HelpReportProblem = Opens the report form (F8)

# Help for the chat's privacy row
HelpChatPrivacy = Who may whisper you, friend requests, chat history, sounds and this account's chat devices

# Opens the report form.
ReportOpen = Report a problem

# Language models on a browser or phone build.
LanguageModelsElsewhere = Language models are set up on a desktop client

# Controls: a key no shortcut may take.
KeyFixed = This key is fixed and cannot be bound

# Controls: a key another shortcut holds. `$shortcut` the holder.
# Arguments: shortcut
KeyHeldBy = Already { $shortcut } — press the key again, or take it

# Controls: takes the refused key.
KeyTake = Take it

# Gameplay: no ability answers kept.
NoAbilityAnswers = None kept yet

# A volume at nothing.
SliderOff = off

# Replays: the keymap's group (the rest of a replay's words are
# `replay::words::ReplayPhrase`).
GroupReplay = Replays

# Replays: a turn back.
ActReplayTurnBack = Replay: a turn back

# Replays: a turn on.
ActReplayTurnForward = Replay: a turn on

# Replays: to the start.
ActReplayStart = Replay: to the start

# Replays: to the end.
ActReplayEnd = Replay: to the end

# Replays: slower.
ActReplaySlower = Replay: slower

# Replays: faster.
ActReplayFaster = Replay: faster

# Replays: the next perspective.
ActReplayPerspective = Replay: switch perspective

# Notification title: general information.
ToastTitleInfo = Notice

# Notification title: error or warning.
ToastTitleAlert = Alert

# Notification title: table event.
ToastTitleTable = Table

# Notification title: social / chat event.
ToastTitleSocial = Social

# Gateway popover: players online.
GatewayOnlinePlayers = Players online

# Gateway popover: players in lobby.
GatewayInLobby = In lobby

# Gateway popover: players in games.
GatewayInGames = Playing

# Gateway popover: waiting tables.
GatewayWaitingTables = Tables

# Gateway popover: running games.
GatewayRunningGames = Games

# Gateway popover: server version.
GatewayServerVersion = Server version

# Gateway pill compact inline stats: `$online` online, `$lobby` in lobby, `$playing` playing, `$tables` tables.
# Arguments: online, lobby, playing, tables
ShellGatewayInlineStats =
    { $online } online ({ $lobby } lobby · { $playing } playing) · { $tables } { $tables ->
        [one] table
       *[other] tables
    }

# Quick settings dropdown heading.
SettingsQuickTitle = Quick settings

# Quick settings audio section.
SettingsAudioSection = Audio

# Quick settings display section.
SettingsDisplaySection = Display & Motion

# Quick settings text size label.
SettingsTextSize = Text size

# The hand toolbar's order button: as drawn.
HandOrderDraw = Draw order

# The hand toolbar's order button: by card type.
HandOrderType = Type

# The hand toolbar's order button: by colour.
HandOrderColor = Color

# The Central sign-in form's link to the website, where a Baylee account is
# made (registration is not in the client yet).
CentralRegister = Register

# Central sign-in or a restored Central session failed.
CentralSignInFailed = Sign-in or restore failed. Please check your credentials and connection.

# A gateway, or Central for it, refused to admit the signed-in account: a ban
# there, a gateway that takes no Central accounts, or a refused ticket. The
# gateway's refusal is a bare status, so the sentence cannot say which.
CentralAdmissionRefused = This gateway did not let your account in. Try again, or choose another gateway.

# Central or the gateway could not be reached to admit the signed-in account.
CentralAdmissionUnavailable = Baylee Central or this gateway is not answering. Try again in a moment.

# Syncing the Central account's data failed; local changes stay.
CentralSyncFailed = Account synchronization failed. Your local changes are retained; please sign in again.

# The front door's button that signs out of the Baylee (Central) account.
CentralSignOut = Sign out

# The gateway list's hint while signed in to Central.
GatewayHintCentral = Choose a gateway for your games. Your account is managed centrally.

# The header menu's entry that quits the app.
ShellQuit = Quit

# The print picker's chip for printings in every language.
PickerAllLanguages = All languages

# The print picker's chip that keeps only foil or etched printings.
PickerForceFinish = Enforce foil / etched

# The print picker's key hint.
PickerHint = Hold Shift: reverse side · ← → change artwork

# The print picker's set search field.
PickerSetSearch = Set · search code or name

# Table status and device display switches.
SeatEliminated = You are out of the game · The table plays on
CardViewText = Card view: Text
CardViewArt = Card view: Art

# Baylee's local memorial and photo album.
MemorialOpen = Open Baylee’s memories
MemorialInvitation = Baylee · Forever loved
MemorialDedication = This world is dedicated to a little cat who was loved so very much. Rest peacefully in the sunshine, Baylee. · 26 October 2026
MemorialPrevious = Previous
MemorialNext = Next

# Baylee’s story, approved by her family on 27 October 2026.
MemorialStoryTitle = For Baylee. Forever in the sunlight.
MemorialTogether = With us · 17 November 2025 – 26 October 2026
MemorialChapters = Her story
MemorialChapterPrevious = Previous chapter
MemorialChapterNext = Next chapter
MemorialPhotos = Our memories
MemorialRead = Scroll to read

MemorialChapter1Title = A home for Baylee
MemorialChapter1Body =
    Baylee came home to us on 17 November 2025.

    My wife and I had adopted her from the animal shelter in Krefeld. She was estimated to be about thirteen years old. She had malignant mammary tumours, and the cancer had already spread to her liver. Baylee was a palliative-care cat. We knew our time together would be limited. With us, she was to have a home where she was loved.

    She soon showed us just how quickly she would claim that home as her own.

    On her very first day, she slipped onto my lap while I was working. And on her first night, she tore a hole in a bag of cat food I had ordered for my parents’ cats and helped herself. Of course she had been given her own food and had eaten well that evening. But Baylee had apparently decided that this supply still deserved a closer investigation.

    Our little mouse had an astonishing appetite – and an incredible amount of energy.

MemorialChapter2Title = Growing trust
MemorialChapter2Body =
    When we noticed that she was drinking a lot of water, we took her to the vet. A blood test revealed a thyroid condition, which also explained her great hunger and lively nature. She was given thyroid medication and a temporary course of antibiotics because her inflammation markers were elevated.

    When she suddenly began rubbing herself against everything, meowing a lot and becoming unusually cuddly and attached to us, we initially worried that she was reacting badly to one of her new medicines. Another examination revealed the explanation: our little darling was in heat. She had not been spayed.

    We got through that time together, too. Baylee trusted us more and more, and we grew ever closer to one another.

MemorialChapter3Title = Our little princess
MemorialChapter3Body =
    I still remember exactly how happy she was when she got her cat tree. She immediately sat on the very top perch and looked contentedly around the flat. Strangely enough, she never used that particular spot again. Why remained her secret.

    Other places were rarely left unoccupied: my lap, my legs and our bed. There she usually slept on me or on my wife. Best of all was managing to lie on both of us at once.

    She strutted through the flat with her tail held high, as though she knew perfectly well that she was the princess here. She had spirit and knew how to make her boundaries clear. With us, she could be entirely herself. Her quirks, her demands and her little stubborn streak were all loved, too.

    I had never formed such a deep bond with an animal before. Baylee found a place very deep in both my wife’s heart and mine.

MemorialChapter4Title = Hours in the sunshine
MemorialChapter4Body =
    When the weather grew warmer, she discovered the balcony. She loved feeling the day’s first rays of sunshine in her fur. Before long, she was spending almost the entire day out there.

    The pigeons and garden birds were a particular fascination. She watched them intently, lay in wait and repeatedly tried to startle them. Between sunbathing and birdwatching, our little princess had a very full daily schedule.

MemorialChapter5Title = Her own little mind
MemorialChapter5Body =
    Meanwhile, her illness continued to progress.

    The tumour became inflamed, and Baylee kept licking the affected area open. At the vet’s she was given her first recovery suit, a red one. From then on, she had to wear one every day to keep her from injuring the wound further.

    She quickly got used to wearing it. Having it put on, however, was something she disliked right up to her last day. Even a bowl of food could only do so much to coax her out then. Big as her appetite was, her opinion of the suit was unmistakable.

    The wound grew worse. It discharged pus, eventually began to bleed and developed an unpleasant smell. At the same time, Baylee kept showing us how much joy she still found in her everyday life. She played, ate, explored her surroundings and climbed her scratching board and the cupboards.

    Sometimes she lay for hours on the edge of the bed beside us, waiting for us to finally wake up and make her breakfast. If that took too long, she simply climbed over us. Our faces were no obstacle.

    She had very definite ideas about food. Her taste was rather in the “frozen pizza” camp: after a while, high-quality cat food could no longer excite her, and variety was essential. The same food twice in a row was out of the question. Chicken with liver, anything with cheese, tuna or salmon – those were things that made her happy.

MemorialChapter6Title = With her tail held high
MemorialChapter6Body =
    The tumour grew larger and wept increasingly. Baylee was visibly in pain. When the pain eased, she was once again our little cat, moving through the rooms with her tail held high and claiming her people for herself.

    We could see her strength slowly fading. But her appetite, her curiosity, her affectionate nature and her loud purr were still there.

MemorialChapter7Title = Saying goodbye
MemorialChapter7Body =
    On Friday evening, 23 October 2026, she developed symptoms that at first seemed like a cold. Her nose was running, and her breathing was deep and laboured, as though she were struggling for air.

    On Saturday she seemed livelier again. The unusual breathing and runny nose remained, but she once more showed the energy and love of life we knew so well.

    Sunday morning was difficult. Her eyes were watering, she was struggling to breathe and she was in pain. I gave her pain medication. After about an hour she felt better again, but her breathing remained different. We knew we needed to take her to the vet.

    On Monday morning her condition worsened again. Fortunately, my wife had the day off. We called the practice, made an appointment and took Baylee there.

    The X-ray showed how far the cancer had spread. We were told that only about a third of her lungs remained available for breathing. Letting her continue to live would have meant that she would get less and less air.

    We had to say goodbye.

    On Monday, 26 October 2026, at around noon, our dearest Baylee was put to sleep.

MemorialChapter8Title = Forever in the sunlight
MemorialChapter8Body =
    She was with us for just under a year. In that time, she had become part of our family and a very close friend. She belonged to our working days, our nights and our waking up in the morning. To sunny hours on the balcony and to the little habits that make up a life together.

    Now she is missing from all those moments.

    The emptiness is still fresh and deep. We miss her purr, her weight on our legs, her upright tail and her unquestioning expectation that we would finally see to her breakfast.

    If there is something after this life, whatever it may be, then I wish to meet that soul again one day.

    Until then, we will carry our little mouse in our hearts forever.

    That is why this hobby project is dedicated to Baylee. To her spirit, her closeness, her joy in the sun and the birds. And to the love that grew during our time together.

    Here she may sleep peacefully on her cloud, in the warm sunshine, surrounded by flowers, pigeons and garden birds.

    Rest in peace, my dearest Baylee.

MemorialFirstChapter = You are at the beginning of her story.
MemorialLastChapter = You are at the end of her story.

MemorialPhotoOpen = View full photograph
MemorialZoomIn = Zoom in
MemorialZoomOut = Zoom out
MemorialFit = Fit
MemorialZoomMinimum = The entire photograph is visible.
MemorialZoomMaximum = Maximum zoom reached.

# Settings › Network: the background download of the card cache.
RowCardFill = Card pictures in the background

# Under it: what it does and what it costs.
HelpCardFill = Downloads the pictures of every card straight from Scryfall, the playable ones first, so the deck builder and the table show them at once. Scryfall sees this device's address, as for any picture. Rests during a game. Off keeps what is already here.

# Settings › Network: how fast it goes.
RowCardFillPace = Download pace

# Under it: the three paces in numbers.
HelpCardFillPace = How many pictures come down at once: Gentle 1, Steady 2, Brisk 3. A picture you are looking at always goes first.

# The slowest pace.
CardFillPaceGentle = Gentle

# The middle pace.
CardFillPaceSteady = Steady

# The fastest pace.
CardFillPaceBrisk = Brisk

# Settings › Network: which pictures are kept.
RowCardFillReach = Pictures to keep

# Under it: what each choice costs and gives.
HelpCardFillReach = Thumbnails are about 370 MB for the whole pool and make the lists quick. Large pictures add about 2.6 GB and make the previews quick; a 2 GB limit holds them for the playable cards.

# Only the small pictures.
CardFillReachThumbnails = Thumbnails

# The small pictures, then the large ones.
CardFillReachEverything = Large ones too

# Settings › Network: how large the cache may grow.
RowCardFillBudget = Cache size limit

# Under it: what the limit stops, and what it does not.
HelpCardFillBudget = The background download stops at this size, and whenever less than 2 GB is free on the disk. Pictures you open are kept all the same.

# A size limit on its control: `$size` whole gigabytes.
# Arguments: size
CardFillBudget = { $size } GB

# The button that rests the download.
CardFillPause = Pause

# The button that lets it go on.
CardFillResume = Resume

# The button that starts it again after it stopped.
CardFillTryAgain = Try again

# The button that deletes the cached pictures.
CardFillEmpty = Empty the cache

# The question before that: what it deletes.
CardFillEmptyAsk = This deletes every card picture on this device. They are downloaded again when they are needed.

# The second press that does it.
CardFillEmptySure = Yes, delete them

# It is switched off.
CardFillStatusOff = Off

# The player pressed Pause.
CardFillStatusPaused = Paused

# A game is on.
CardFillStatusMatch = Resting while a game is on

# It works out what is missing.
CardFillStatusChecking = Checking what is already here

# It is downloading.
CardFillStatusRunning = Downloading

# It stays away for `$time` ("45 s", "2 min").
# Arguments: time
CardFillStatusCooling = The server wants a break, going on in { $time }

# Everything is on disk.
CardFillStatusFinished = All pictures are here

# No cache directory.
CardFillStopNoCache = Stopped: this device has no cache folder

# A picture could not be written.
CardFillStopCannotWrite = Stopped: the cache folder cannot be written

# The size limit.
CardFillStopBudget = Stopped: the size limit is reached

# The disk.
CardFillStopDisk = Stopped: less than 2 GB free on the disk

# Failure after failure, with no answer.
CardFillStopUnreachable = Stopped: the picture server cannot be reached

# Failure after failure, too busy.
CardFillStopBusy = Stopped: the picture server stayed too busy

# Failure after failure, a server error `$code`.
# Arguments: code
CardFillStopServer = Stopped: the picture server keeps failing ({ $code })

# Refused outright, by status `$code`.
# Arguments: code
CardFillStopRefused = Stopped: the picture server refused ({ $code })

# How far this round is, in cards.
# Arguments: done, total
CardFillCards = { $done } of { $total } cards

# The round of small pictures.
# Arguments: round, rounds
CardFillRoundThumbnails = thumbnails, round { $round } of { $rounds }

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

# The deck's size against a format that takes exactly this many.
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

# A deck tile's word for a deck its gateway calls illegal.
DeckTileIllegal = Not legal

# Offline: a list is a gateway's.
ListNeedsGateway = Ban lists live on a gateway; sign in to one.

# A ban list names the card.
FilterKeyList = On ban list

# Under a row naming a ban list, and over an empty list, where this client holds none.
FilterNoLists = Ban lists come from the gateway, and none are here. The list stays empty while such a condition stands.

# Syntax help: `list:`.
BuildSyntaxList = on this ban list

# Central login and gateway list controls.
CentralSigningIn = Signing in to Baylee Central …
GatewayConnecting = Connecting to gateway …
CentralWebsite = baylee.app
CentralWebsiteHint = Open baylee.app in your browser
CentralRegisterDirect = Create account
CentralRegisterHint = Create your Baylee account at baylee.app/register
CentralWithoutAccount = Continue without an account
CentralWithoutAccountHint = Shows the gateways saved on this device. Some take guests, some have accounts of their own.
CentralSignInInstead = Sign in with an account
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

# A deck's achievement frame, lowest tier: no games recorded.
DeckTierUnranked = Untested

# A deck's achievement frame, tier 1.
DeckTierInitiate = Copper Initiate

# A deck's achievement frame, tier 2.
DeckTierApprentice = Iron Apprentice

# A deck's achievement frame, tier 3.
DeckTierAdept = Bronze Adept

# A deck's achievement frame, tier 4.
DeckTierVanguard = Silver Vanguard

# A deck's achievement frame, tier 5.
DeckTierTactician = Emerald Tactician

# A deck's achievement frame, tier 6.
DeckTierChampion = Sapphire Champion

# A deck's achievement frame, tier 7.
DeckTierMaster = Golden Master

# A deck's achievement frame, tier 8.
DeckTierGrandmaster = Ruby Grandmaster

# A deck's achievement frame, tier 9.
DeckTierArchmage = Amethyst Archmage

# A deck's achievement frame, tier 10.
DeckTierMythic = Mythic Spark

# A deck's achievement frame, the top tier.
DeckTierTranscendent = Aether Eternal

# A deck tile's tooltip: its tier, its record and what the next frame asks for. Three lines.
# Arguments: level, title, games, wins, rate, next, next_games, next_wins
DeckTierTooltipNext = Deck Rank Tier { $level }/11: { $title }{"\u000A"}{ $games } games · { $wins } wins ({ $rate }% win rate){"\u000A"}Next frame ({ $next }): at { $next_games } games & { $next_wins } wins

# A deck tile's tooltip at the top tier: its tier and its record. Two lines.
# Arguments: level, title, games, wins, rate
DeckTierTooltipMax = Deck Rank Tier { $level }/11: { $title } (Max Tier!){"\u000A"}{ $games } games · { $wins } wins ({ $rate }% win rate)

# The card sheet's chip that marks a card as this deck's favourite.
BuildCardFavDeckChip = ★ Deck favourite

# The card sheet's chip that marks a card as a general favourite.
BuildCardFavGlobalChip = ★ General favourite

# A card menu's item that marks a card as this deck's favourite.
BuildCardFavDeckItem = Favourite (this deck)

# A card menu's item that marks a card as a general favourite.
BuildCardFavGlobalItem = Favourite (general)

# The short mark on a pool card that is a general favourite.
BuildFavGlobalShort = Gen.

# The header bell's tooltip.
HeaderNotifications = Notifications

# The header friends button's tooltip.
HeaderContacts = Contacts

# The pool's chip tooltip: show only this deck's favourites.
BuildFavDeckTip = Show only favourites for this deck

# The pool's chip: general favourites.
BuildFavGlobalChip = ★ General

# The pool's chip tooltip: show only general favourites.
BuildFavGlobalTip = Show only general card favourites

# The pool's chip that groups the list by card type.
BuildGroupByType = By type

# The pool's view switch: one card a row.
BuildViewList = List view

# The pool's view switch: a grid of cards.
BuildViewGrid = Grid view

# The pool's view switch: a compact list.
BuildViewCompact = Compact view

# The tooltip of the pool's sort menu button.
BuildSortCriterionTip = Choose sort criterion

# The tooltip of the pool's sort direction button, ascending.
BuildSortDirAscTip = Sort direction: Ascending (click for Descending)

# The tooltip of the pool's sort direction button, descending.
BuildSortDirDescTip = Sort direction: Descending (click to unset)

# The tooltip of the pool's sort direction button, in the default order.
BuildSortDirUnsetTip = Sort direction: Default order (click for Ascending)

# The heading of the deck's saved format variants.
BuildVariantsTitle = Format variants of this deck

# The button that saves the deck's state as a variant of the chosen format.
# Arguments: format
BuildVariantSave = + Save state as { $format } variant

# What format variants are.
BuildVariantsNote = Store tailored card lists of this deck for multiple formats at once. Each variant is validated against its format and banlist.

# A saved variant is legal in its format.
BuildVariantLegal = Legal

# A saved variant has problems in its format.
# Arguments: count
BuildVariantIssues =
    { $count } { $count ->
        [one] issue
       *[other] issues
    }

# A saved variant has not been checked.
BuildVariantUnchecked = Unchecked

# The button that makes a saved variant the deck in hand.
BuildVariantActivate = Activate

# The statistics tile: the deck's average mana value.
BuildStatAvgMana = AVG MANA VALUE

# Under the average mana value: the total and the number of spells.
# Arguments: total, spells
BuildStatManaSub =
    Σ { $total } mana · { $spells } { $spells ->
        [one] spell
       *[other] spells
    }

# The statistics tile: the lands' share of the deck.
BuildStatLandShare = LAND SHARE

# The statistics tile: the instant-speed cards.
BuildStatInstantSpeed = INSTANT SPEED

# Under the instant-speed tile: the legendary cards.
# Arguments: count
BuildStatLegendary =
    { $count } { $count ->
        [one] legendary card
       *[other] legendary cards
    }

# The statistics tile: the deck's record and rank.
BuildStatRecord = RECORD & RANK

# The record tile before any game was played.
BuildStatNoGames = 0 games

# The record tile: wins of games, with the share won in per cent.
# Arguments: wins, games, percent
BuildStatRecordLine = { $wins }W / { $games }G ({ $percent }%)

# The record tile's second line: the frame's level of eleven and its title.
# Arguments: level, title
BuildStatTierLine = Tier { $level }/11 · { $title }

# The note on the colour pips card.
BuildPipsVsSources = Cost pips vs. mana sources

# One colour's detail on the colour pips card.
# Arguments: pips, sources
BuildPipsDetail =
    { $pips } { $pips ->
        [one] pip
       *[other] pips
    } · { $sources } { $sources ->
        [one] source
       *[other] sources
    }

# The statistics heading over the rarity pills.
BuildRarityDistribution = Rarity distribution

# The statistics heading over the opening hand odds.
BuildOddsHead = Opening hand odds (7 cards) & simulator

# The opening hand odds.
# Arguments: two_plus, two_to_four, early
BuildOddsText = ≥ 2 lands: { $two_plus }% · 2–4 lands: { $two_to_four }% · MV ≤ 2 play: { $early }%

# The simulated hand's summary.
# Arguments: lands, spells
BuildHandSummary =
    Drawn hand: { $lands } { $lands ->
        [one] land
       *[other] lands
    } · { $spells } { $spells ->
        [one] non-land
       *[other] non-lands
    }

# The card download popover: the number of cards downloaded.
CardFillTileCards = Pictures cached

# The card download popover: the download speed.
CardFillTileSpeed = Speed

# The card download popover: the size downloaded.
CardFillTileDownloaded = Downloaded this run

# The card download popover: the estimated total size.
CardFillTileActive = Active time
CardFillTileMissing = Unavailable pictures
CardFillPanelTitle = Card pictures
CardFillSpeedChart = Download speed over the last 24 seconds
# Arguments: value
CardFillChartPeak = Peak { $value }
CardFillChartNow = Now
CardFillPanelActions = Click the download icon for controls

# The card download popover: the estimated time left.
CardFillTileRemaining = Remaining (est.)

# A format the Decks screen filters by.
PlayFormatHighlander = Highlander

# The Decks screen's format filter: every format.
DecksAllFormats = All formats

# The Decks screen's view switch: tiles.
DecksViewGallery = Gallery view

# A list view of cards or decks.
DecksViewList = List view

# The Decks screen's view switch: a compact grid.
DecksViewCompactGrid = Compact grid

# A deck preview's view switch: a grid of cards.
DecksViewCardGrid = Card grid

# A compact view of cards, decks or replays.
DecksViewCompact = Compact view

# The Decks screen's filter: favourite decks only.
DecksFavouritesFilter = Favourites

# The Decks screen's filter: fully playable decks only.
DecksPlayableFilter = 100% playable

# The Decks screen's button that clears its filters.
DecksResetFilters = Reset filters

# The Decks screen's count while filtering.
# Arguments: shown, total
DecksShownOfMine = { $shown } of { $total } decks

# The Decks screen's count of templates.
# Arguments: total
DecksTemplatesTotal = { $total } templates

# The Decks screen's count of templates while filtering.
# Arguments: shown, total
DecksShownOfTemplates = { $shown } of { $total } templates

# A deck tile's badge for the formats it has saved variants in.
# Arguments: count
DecksVariantsBadge = +{ $count } formats

# A deck tile's rank step.
# Arguments: level
DecksRankStep = Tier { $level }/11

# A deck tile's best win streak.
# Arguments: count
DecksStreak = Streak { $count }

# A deck tile's record: wins, games, win rate and the streak (with its own separator, or nothing).
# Arguments: wins, games, rate, streak
DecksStatsLine = { $wins }W / { $games }G ({ $rate }%){ $streak }

# A deck tile's record before any game.
DecksNoGamesYet = No games played yet

# The Decks screen when the filters leave no deck.
DecksNoneMatchFilters = No decks match the active filters.

# The Decks screen when the filters leave no template.
DecksNoTemplatesMatchFilters = No templates match the active filters.

# The Decks screen when there is no deck yet.
DecksEmptySubtitle = Create your first deck in the deckbuilder, import an existing list, or start right away from a template.

# The tooltip of a tile's or row's menu button.
MoreActions = More actions

# A deck preview's section of creatures.
DecksSectionCreatures = Creatures

# A deck preview's section of instants and sorceries.
DecksSectionSpells = Spells

# A deck preview's section of artifacts.
DecksSectionArtifacts = Artifacts

# A deck preview's section of enchantments and battles.
DecksSectionEnchantments = Enchantments

# A deck preview's section of lands.
DecksSectionLands = Lands

# A deck preview's section of the remaining cards.
DecksSectionOther = Other cards

# A deck preview's switch that groups its cards by type.
DecksGroupByType = Group by type

# The title of the Baylee Central sign-in card.
FrontAuthTitle = Baylee Authentication

# The tooltip of the front door's version line.
FrontChangelogHint = Open release notes (changelog)

# The community card for the chat group: its text.
CommunityWhatsAppAbout = Join the WhatsApp community group to find fellow players, coordinate matches, and chat.

# The community card for the chat group: its button.
CommunityWhatsAppOpen = Open in WhatsApp / browser

# The Discord community card's text.
CommunityDiscordAbout = Our Discord server for tournaments, deckbuilding, voice channels, bug reports, and developer updates.

# The Discord community card's button.
CommunityDiscordOpen = Open Discord in browser

# The source code card's text.
CommunitySourceAbout = The complete source code of this client and gateway (AGPL-3.0-or-later) on GitHub.

# The source code card's button.
CommunitySourceOpen = Open repository in browser

# The website card's text.
CommunityWebsiteAbout = The central website for your Baylee account, downloads, release notes, and community gateways.

# The website card's button.
CommunityWebsiteOpen = Open baylee.app in browser

# The front door's donation button, top left (docs/legal.md "Donations").
DonateButton = Support Baylee
# The donation button's line under its bar: the month covered.
# Arguments: have, goal
DonateCovered = { $have } of { $goal } a month
# The donation sheet's title.
DonateTitle = Keep Baylee in development
DonateNav = Support Baylee
# The donation sheet's lead.
DonateLead = Baylee is free and stays free: no paywall, no paid features, no ads. It is built in spare time, and it still costs money every month. If you like it, you can help carry that.
# The monthly goal's caption.
DonateGoalTitle = The monthly goal
# The goal, in words.
# Arguments: amount
DonateGoalAmount = about { $amount } a month
# How much of the goal is covered.
# Arguments: percent
DonatePercent = { $percent } % covered
# How many support Baylee regularly.
# Arguments: count
DonateSupporters = Supporters: { $count }.
# Platforms without a figure yet.
# Arguments: platforms
DonateMissing = Not counted yet: { $platforms }.
# No recurring donation yet.
DonateFirst = No recurring donation yet. Yours would be the first.
# No figure from any platform (or Central unreachable).
DonateNoFigures = The platforms have not told us a figure yet.
# The costs' caption.
DonateCostsTitle = What it pays for
# A month's cost: AI assistants.
DonateCostAi = AI assistants
# A month's cost: servers.
DonateCostServers = Servers
# A month's cost: fees.
DonateCostFees = Fees
# A month's cost: pictures, video and music.
DonateCostArt = Pictures, video and music
# A month's cost: development tools.
DonateCostTools = Development tools
# The ways' caption.
DonateWaysTitle = Three ways to give
# The ways' lead.
DonateWaysLead = All three lead to the developer of Baylee, AceVik, who pays these costs. Pick the one you like.
# GitHub Sponsors, in one line.
DonateGitHubLead = Monthly or once, with your GitHub account.
# Liberapay, in one line.
DonateLiberapayLead = A recurring donation, by card or PayPal. Liberapay is run by a non-profit.
# Ko-fi, in one line.
DonateKofiLead = A one-time tip, without an account, by card or PayPal.
# A way's button.
# Arguments: platform
DonateOpen = Open { $platform }
# What a donation buys, and that it is no tax-deductible gift.
DonateNothing = A donation buys nothing, on purpose: no feature, no advantage in a game, no earlier access, no badge and no name on a list. It is a gift to a private person and not tax-deductible.
# Where the money goes through.
DonatePrivacy = Payment happens on the platform you choose. Baylee takes no payment and learns nothing about who gave.
# The unified corner donation card's subtitle before figures arrive.
# Arguments: goal
DonateCornerTagline = 100% free · { $goal }/mo goal
# Caption for the transparent cost-coverage milestones in the donation sheet.
DonateMilestonesTitle = Cost coverage milestones
# First cost milestone (100 EUR): servers and hosting.
DonateMilestoneServers = Servers & hosting
# Second cost milestone (280 EUR): servers, fees, media and tools.
DonateMilestoneOps = Infrastructure & tools
# Third cost milestone (800 EUR): full monthly goal.
DonateMilestoneFull = Full monthly goal
# Status tag when a cost milestone is already covered.
DonateMilestoneReached = Covered
# Status tag showing how much remains to reach a cost milestone.
# Arguments: amount
DonateMilestoneLeft = { $amount } left
# Button to copy a donation platform's link to the clipboard.
DonateCopyLink = Copy link
# Confirmation label after copying a donation platform's link.
DonateCopied = Copied
# Label for refreshing live funding figures from Central.
DonateRefresh = Refresh figures
# Per-month badge on a donation platform card that reports a figure.
# Arguments: amount
DonatePlatformMonth = { $amount }/mo

# The gateway list when no community gateway is saved.
GatewayNoneSaved = No community gateways saved yet

# Under the empty gateway list.
GatewayNoneSavedHint = Add a gateway address below to connect and play online.

# The create-table sheet: what the commander template is, under the
# numbers it starts with.
CreateTemplateCommander = Legendary commander

# The create-table sheet: what the duel template is.
CreateTemplateDuel = Classic 1v1 duel

# The create-table sheet: what the five-lands template is.
CreateTemplateFiveLand = 5 basic lands in play

# The create-table sheet: what the mixed-formats template is.
CreateTemplateMixed = Any deck format welcome

# The create-table sheet's password row.
CreateAccess = Access

# The starting life on the create-table sheet.
CreateLife = Starting life

# The free mulligans on the create-table sheet.
CreateMulligans = Free mulligans

# The caption of the three loop rules.
CreateLoops = Loops

# Validation in the starting life field.
TableLifeRange = Enter 1 to 999 life points.

# Validation in the free mulligans field.
TableMulliganRange = Enter 0 to 7 free mulligans.

# Decision time input examples.
TableTimeFormat = 77 s, 1:17 or 1 min 17 s · 0 for an untimed game
# Timing unit under the clock caption.
TablePerDecision = per decision

# Gateway limits for a custom decision time.
TableTimeRange = Enter 10 seconds to 60 minutes, e.g. 1:17. Enter 0 for an untimed game.

# Automatic repetition handling in the create-table rules.
TableLoopsOff = Off
TableLoopsBreak = Break the loop
TableLoopsDraw = Draw
TableLoopsOffHint = No automatic loop detection. You can still agree to a draw.
TableLoopsBreakHint = House rule: a detected endless loop runs once, then is interrupted.
TableLoopsDrawHint = A detected mandatory endless loop ends the game in a draw.

# The replay list's sort: newest first.
ReplaysSortNewest = Newest

# The replay list's sort: longest first.
ReplaysSortLongest = Longest duration

# The replay list's sort: most turns first.
ReplaysSortMostTurns = Most turns

# The replay list's table filter: all tables.
ReplaysFilterAll = All tables

# The replay list's table filter: two players. Also a row's table size.
ReplaysFilterDuel = 1v1 Duel

# The replay list's table filter: three players or more.
ReplaysFilterMultiplayer = Multiplayer (3+)

# The replay list's summary tile: the number of recorded matches.
ReplaysKpiRecorded = Recorded Matches

# Under the recorded matches tile.
# Arguments: local, online
ReplaysKpiRecordedSub = { $local } local · { $online } online

# The replay list's summary tile: wins and losses.
ReplaysKpiRecord = Win Record & Rate

# The wins and losses tile's value.
# Arguments: wins, losses, rate
ReplaysKpiRecordValue = { $wins }W – { $losses }L ({ $rate }%)

# Under the wins and losses tile.
# Arguments: best, current
ReplaysKpiStreaks = Best streak: { $best } · Current: { $current }

# The replay list's summary tile: duration and turns.
ReplaysKpiPace = Avg Duration & Tempo

# The duration tile's value.
# Arguments: minutes, turns
ReplaysKpiPaceValue = Avg { $minutes }m · Avg { $turns } turns

# Under the duration tile.
# Arguments: turns, minutes
ReplaysKpiRecordTurns = Record: { $turns } turns ({ $minutes }m)

# The replay list's summary tile: verification by the engine.
ReplaysKpiVerification = Engine Verification

# The verification tile's value.
# Arguments: verified, total
ReplaysKpiVerified = { $verified }/{ $total } Verified

# Under the verification tile.
# Arguments: count
ReplaysKpiAllHands = { $count }× All hands open

# The empty replay list's headline.
ReplaysNoneYet = No recorded matches yet

# The empty replay list's first perk.
ReplaysPerkTimeline = Turn-by-turn timeline

# The empty replay list's second perk.
ReplaysPerkPerspectives = All perspectives & hands

# The empty replay list's third perk.
ReplaysPerkDeterministic = Deterministic engine check

# The empty replay list's button.
ReplaysPlayNow = Play now

# The replay list's count badge.
# Arguments: shown, total
ReplaysCount = { $shown } / { $total } matches

# The replay list's view switch: detailed cards.
ReplaysViewDetailed = Detailed view

# A replay row's table size for three or more.
# Arguments: count
ReplaysPlayers = { $count } players

# A replay row's badge for a replay the engine reproduced exactly.
ReplaysExact = Exact
TriggerOrderWins = This order wins: your opponent falls first.
TriggerOrderSurvives = This order keeps you from losing.
TriggerOrderRemembered = As you sorted these before.
TriggerOrderCountedLater = What gets counted comes into being first.
TriggerOrderShuffleFirst = Shuffle first, then look at the top of the library.
TriggerOrderLookFirst = Look at the top first, then draw.
TriggerOrderInformFirst = See more first, then decide.
TriggerOrderSourceStays = The card stays until its other triggers are done.
TriggerOrderRemovalFirst = Remove first, then boost.
TriggerOrderOpponentFirst = Your opponent is hit before you are.
TriggerOrderGainFirst = Gain life first, then lose it.
TriggerOrderNoOpinion = No order stands out here.
RowTriggerOrder = Sorting triggers
HelpTriggerOrder = When several of your triggers happen at once, the client suggests an order and remembers the pairs you turn around.
TriggerOrderAccept = Go on without asking
TriggerOrderAcceptDetail = Uses your remembered order by itself when every pair in it is known.
TriggerOrderNothingKept = Nothing remembered yet
# Arguments: count
TriggerOrderKept = Pairs remembered: { $count }
TriggerOrderHow = Top resolves first. Drag a row, or take it up with Space and move it with the arrows.
TriggerOrderChooseTarget = Target chosen after this
TriggerOrderChooseMode = Mode chosen after this
TriggerOrderOptional = Optional
TriggerOrderMark = Remembered
# Arguments: about
TriggerOrderAbout = About { $about }
TriggerOrderMoveUp = Resolve earlier
TriggerOrderMoveDown = Resolve later
TriggerOrderResolvesFirst = Resolves first
TriggerOrderResolvesLast = Resolves last
TriggerOrderSplit = Sort one by one
TriggerOrderJoin = Keep together
# Arguments: count
DecksTotal = { $count ->
        [one] { $count } deck
       *[other] { $count } decks
    }
# Arguments: version
HistoryBackToVersion = Back to version { $version }

# Share this seat's hand continuously with a teammate for the rest of the game.
# Arguments: player
HandShareWithTeammate = Share hand with { $player } (whole game)

# Show a one-time snapshot of this seat's current hand to a teammate.
# Arguments: player
HandShareOnceWithTeammate = Show current hand to { $player } (once)

# Revoke continuous hand sharing with a teammate.
# Arguments: player
HandStopSharingWithTeammate = Stop sharing hand with { $player }

# Ask a teammate to share or show their hand.
# Arguments: player
HandRequestFromTeammate = Ask to see { $player }’s hand

# Decline a teammate's pending request to see this seat's hand.
# Arguments: player
HandDeclineRequestFromTeammate = Decline { $player }’s hand request

# Notice shown when a teammate asks to see this seat's hand.
# Arguments: player
HandRequestedByTeammate = { $player } asks to see your hand

# Status badge when this seat is continuously sharing its hand with a teammate.
# Arguments: player
HandSharingActiveWithTeammate = Sharing hand with { $player }

# Share this seat's hand continuously with every living teammate.
HandShareAllContinuous = Share hand with all teammates (whole game)

# Show a one-time snapshot of this seat's current hand to every living teammate.
HandShareAllOnce = Show current hand to all teammates (once)

## Global Daily and Weekly challenges

# Global challenge interface.
ChallengeNav = Challenges

# Global challenge interface.
ChallengeIntro = The same Daily and Weekly for everyone, on every gate. Your progress belongs to your Central account.

# Global challenge interface.
ChallengeSignIn = Sign in to Baylee Central to play global challenges and keep your badges.

# Global challenge interface.
ChallengeLoading = Reading challenges…

# Global challenge interface.
ChallengeFailed = The operation could not be confirmed. Refresh, or retry Play to recover the same attempt.

# Play was refused because an open attempt at another task of the same
# cadence (a Daily, a Weekly) holds the account's slot. `$task` its title.
# Arguments: task
ChallengeHeldBy = Your open attempt at “{ $task }” holds this slot. Open it to play it on or to give it up.

# The same, when the calendar no longer lists the task that holds it.
ChallengeHeldUnnamed = An open attempt at another task holds this slot. Open it to play it on or to give it up.

# The button that goes to the task whose open attempt holds the slot.
ChallengeHeldOpen = Open that attempt

# Global challenge interface.
ChallengeEmpty = No certified challenge is available yet. Please check again later.

# Global challenge interface.
ChallengeDaily = Daily

# Global challenge interface.
ChallengeWeekly = Weekly

# Global challenge interface.
ChallengeLive = Live · competitive scores

# Global challenge interface.
ChallengeArchive = Archive · completion and tactician badges still count

# Global challenge interface.
ChallengeWithdrawn = Withdrawn · this task cannot be started; earned completion remains

# Global challenge interface.
# Arguments: start, end
ChallengeSchedule = { $start } — { $end } UTC

# Readable UTC date; the enclosing calendar labels the timezone.
# Arguments: day, month, year, clock
ChallengeCalendarDate = { $day } { $month } { $year } · { $clock }
CalendarJanuary = Jan
CalendarFebruary = Feb
CalendarMarch = Mar
CalendarApril = Apr
CalendarMay = May
CalendarJune = Jun
CalendarJuly = Jul
CalendarAugust = Aug
CalendarSeptember = Sep
CalendarOctober = Oct
CalendarNovember = Nov
CalendarDecember = Dec

# Calendar boundary labels.
ChallengeOpens = Opens
ChallengeCloses = Closes
# How long a task stays open, minutes rounded up.
# Arguments: minutes
ChallengeLeftMinutes = { $minutes } min left
# Arguments: hours
ChallengeLeftHoursOnly = { $hours } h left
# Arguments: hours, minutes
ChallengeLeftHours = { $hours } h { $minutes } min left
# Arguments: days
ChallengeLeftDaysOnly = { $days } d left
# Arguments: days, hours
ChallengeLeftDays = { $days } d { $hours } h left
# Score labels; values are shown separately.
ChallengeStatStarts = Attempts
ChallengeStatTurns = Turns
ChallengeStatFailures = Failures
ChallengeStatBest = Best turn
ChallengeStatTime = Active time
ChallengeStatFloors = Floors
ChallengeStatDefeats = Defeats
ChallengeStatRank = Rank

# Global challenge interface.
# Arguments: turn, minutes
ChallengeTarget = Tactician target: win by game turn { $turn }. Allow about { $minutes } active minutes.

# Global challenge interface.
ChallengeRules = Three independent rankings: failures before your first win, fewest game turns, and fastest active decision time. Hints exclude this task from competitive rankings. Interruptions exclude only the time ranking. Badges never expire and require no daily streak.

# Global challenge interface.
ChallengePlay = Play challenge

# Global challenge interface.
ChallengeResume = Resume attempt

# Global challenge interface.
ChallengeActive = Your ongoing attempts

# Global challenge interface.
ChallengeLeaveTable = Leave your waiting table before starting a challenge.

# Global challenge interface.
ChallengeListed = Public ranking: on

# Global challenge interface.
ChallengePrivate = Public ranking: off

# Global challenge interface.
ChallengeConsent = Only opt in if you want your public name and scores shown in this task's rankings. You can hide them again at any time.

# Global challenge interface.
ChallengeHint = Hint…

# Global challenge interface.
ChallengeHintConfirm = Reveal a hint? This permanently marks this task as assisted for your account, including later attempts. Completion and tactician badges remain available.

# Global challenge interface.
ChallengeAbandon = Abandon attempt…

# Global challenge interface.
ChallengeAbandonConfirm = Abandon this attempt? If the game has started, this counts as a failed attempt. A disconnection alone does not abandon it.

# Global challenge interface.
ChallengeConfirm = Confirm

# Global challenge interface.
ChallengeCancel = Cancel

# Global challenge interface.
ChallengeDeck = Supplied deck

# Global challenge interface.
# Arguments: starts, failures, best
ChallengePersonal = Starts: { $starts } · Failures: { $failures } · Best game turn: { $best }

# Global challenge interface.
ChallengeCompleted = Completed · permanent progress earned

# Global challenge interface.
ChallengeAssisted = Assisted · completion still counts

# Global challenge interface.
ChallengeBoards = Global rankings

# Global challenge interface.
ChallengeFirst = First win

# Global challenge interface.
ChallengeTurns = Fewest turns

# Global challenge interface.
ChallengeTime = Fastest time

# Global challenge interface.
ChallengeNoScores = No eligible public scores on this page yet.

# Global challenge interface.
# Arguments: rank, name, turn, failures, seconds
ChallengeStanding = { $rank }. { $name } · Turn { $turn } · Failures { $failures } · { $seconds } s

# Global challenge interface.
# Arguments: name
ChallengeYou = { $name } (you)

# Global challenge interface.
ChallengeOlder = Older tasks

# Global challenge interface.
ChallengeNext = Next page

# Global challenge interface.
ChallengePrevious = Previous page

# Global challenge interface.
ChallengeBadges = Your permanent badges

# Global challenge interface.
ChallengeBadgeDaily = Daily explorer

# Global challenge interface.
ChallengeBadgeWeekly = Weekly adventurer

# Global challenge interface.
ChallengeBadgeTactician = Tactician

# Global challenge interface.
ChallengeBadgeFirst = First try

# Global challenge interface.
ChallengeBadgeRegular = Regular visitor

# Global challenge interface.
ChallengeBadgeRules = One completion per task advances a badge. Regular visitor: three Daily wins or one Weekly win in a UTC week; weeks need not be consecutive. First try requires an unassisted live win without a previous failure.

# Global challenge interface.
# Arguments: count, next
ChallengeBadgeProgress = { $count } earned · next tier at { $next }

# Global challenge interface.
# Arguments: count
ChallengeBadgeMax = { $count } earned · highest tier

# Global challenge interface.
ChallengeBronze = Bronze

# Global challenge interface.
ChallengeSilver = Silver

# Global challenge interface.
ChallengeGold = Gold

# Global challenge interface.
ChallengePlatinum = Platinum

# Global challenge interface.
ChallengeObsidian = Obsidian

ChallengeHome = Your next challenge
TowerNav = The Verdant Tower
TowerLead = Five duels. Three lives. A deck shaped by your decisions.
TowerOpen = Explore the ascent
TowerBegin = Begin expedition
TowerNext = Enter next floor
TowerResume = Resume duel
TowerChoose = Forge this upgrade
TowerRemove = Leaves your deck
TowerAdd = Joins your deck
TowerChooseLead = Victory earned. Choose how your deck evolves.
TowerChoiceNotice = This choice lasts for this expedition. Inspect all three paths before confirming.
TowerAssault = Assault
TowerPrecision = Precision
TowerResolve = Resolve
TowerLives = Lives remaining
TowerRoute = Your ascent
TowerReady = Ready for the next duel
TowerPlaying = A duel awaits your return
TowerChoosing = Choose your next improvement
TowerConquered = The crown is yours
TowerExhausted = This expedition has ended
TowerAbandoned = Expedition retired
TowerRestart = Try a new expedition
TowerRetire = Retire expedition
TowerRetireConfirm = Retire this expedition? Its route ends here. Earned badges remain yours.
TowerRules = You play every duel yourself. After each of the first four victories, replace two cards with an upgrade. Three defeats end the expedition. Reconnecting preserves the encounter. Technical voids cost no life. The same weekly tower is shared across every gateway.
TowerPractice = Practice ascent · permanent badges still progress
TowerRanked = This week's ascent · eligible for rankings
TowerBoardAscent = Ascent
TowerBoardSprint = Flawless sprint
TowerRankingRules = Ascent: floors cleared, then fewer defeats, then fewer winning turns. Sprint: active thinking time for a flawless summit, with no interrupted victory. Only your best eligible run appears; equal scores share a rank.
TowerRewards = Relics of the ascent
TowerPathfinder = Pathfinder
TowerSummit = Crown keeper
TowerUnbroken = Unbroken
TowerEarnPathfinder = Win distinct floors across weekly towers. Repeating the same floor in the same week never adds progress.
TowerEarnSummit = Reach the summit in distinct weekly towers. Your achievements never expire.
TowerEarnUnbroken = Reach the summit without losing a life in distinct weekly towers.
TowerNoSeason = A new expedition is being prepared. Your earned relics are safe.
# Arguments: number, total
TowerFloor = Floor { $number } of { $total }
# Arguments: copies, remove, add
TowerReplacement = Replace { $copies } × { $remove } with { $copies } × { $add }
# Arguments: floors, losses, turns
TowerScore = { $floors } / 5 floors · { $losses } defeats · { $turns } turns
# Arguments: count
TowerLifeCount = { $count } / 3 lives
ChallengeHomeLead = One world. The same challenge for everyone. Find your own way to win.
ChallengeExplore = Explore challenge
# Arguments: minutes
ChallengeMinutes = About { $minutes } min
# Arguments: turn
ChallengeTargetCompact = Tactician goal · win by turn { $turn }
ChallengeTogether = Looking for a match with other players?
ChallengeMultiplayer = Multiplayer
ChallengeConnection = Connection
ChallengeRulesToggle = Scoring & rewards
ChallengeEarnDaily = Win different daily challenges. Archive victories count, too.
ChallengeEarnWeekly = Complete different weekly challenges. Every victory stays with you.
ChallengeEarnTactician = Win different challenges within their target turn.
ChallengeEarnFirst = Win a current challenge on your first attempt, without hints or a previous failure.
ChallengeEarnRegular = Earn one active week with a weekly victory or three different daily victories. Weeks need not be consecutive.
ChallengeTierPreview = Tier preview · these rewards stay yours permanently. Take breaks without losing progress.
# Arguments: count
ChallengeTierEarned = Earned · { $count }
# Arguments: count
ChallengeTierGoal = Goal · { $count }

# Arguments: count, next
ChallengeBadgeCompact = { $count } / { $next } to next tier

# Global challenge interface.
ChallengeNotEarned = Not earned yet

# Global challenge interface.
ChallengePendingResult = Your last result is being checked. Refresh to see the confirmed score and badge progress.

# The Daily and Weekly pages' section captions and the ranking table's head.
ChallengeSectionProgress = Your progress
ChallengeArchiveTitle = Archive
ChallengeStatPlayer = Player
# A task's facts as three tiles: the turn its Tactician goal asks for, the
# play time to plan, and what is left of its time.
ChallengeFactGoal = Tactician goal
# Arguments: turn
ChallengeFactTurn = Turn { $turn }
ChallengeFactTime = Active play time
ChallengeFactLeft = Until it closes
# Under a task's own numbers, where a completed task says when it was won.
ChallengeNotCompleted = Not completed yet
# The places a ranking's page shows, between its two page buttons.
# Arguments: first, last
ChallengePlaces = Places { $first }–{ $last }

# Tower Echoes: authority-owned expeditions played at gateways.
EchoesTitle = Tower Echoes
TowerRunTitle = Tower run
TowerRunEntry = Your deck. Your treasures. Your path to the crown.
EchoesDeck = Your deck
EchoesEditConflict = This run changed while you were editing. Your changes are still here; return to the shop and reopen the deck to use the latest collection.
EchoesDeckCheck = Check deck
EchoesPlay = Next duel
EchoesWithdraw = Withdraw future echo use
EchoesWithdrawConfirm = Withdraw future use of your builds and public identity as opponents? Already reserved duels and private verification evidence remain. Starting a new expedition asks for fresh consent.
EchoesWithdrawn = Future echo use has been withdrawn.
EchoesLead = Eight victories to the crown. Build your deck, forge relics and face echoes of earlier expeditions.
EchoesShop = Shop
EchoesReturnShop = Return to the shop
EchoesEquipment = Equipment & fusion
EchoesRuns = Your expeditions
EchoesNoRuns = Your first expedition awaits. Choose a starting deck below.
EchoesNoEnrollment = No new expedition is available right now. You can continue your saved expeditions.
EchoesStarterLead = Choose your commander and a playstyle. Every expedition starts fresh; your choice opens the first shop.
# Arguments: number
EchoesStarter = Starting deck { $number }
# Arguments: starter
EchoesConsent = Begin with { $starter }? Confirm echo sharing: your verified pre-duel builds may face other players at the same stage, played by Expert AI. Your public player identity may accompany them. You can withdraw future echo use at any time on this page; private rules evidence is retained. This creates a new expedition, not a table.
EchoesStartSharing = Choose a deck to begin a fresh run. Your verified builds and public player name may appear as Expert-AI opponents for players at the same stage. You can withdraw future echo sharing below; private rules evidence is retained.
EchoesShopReady = Prepare your next duel
EchoesVerifying = Your duel is being verified. Gold and the next shop appear after confirmation.
EchoesQuarantined = This duel is paused for technical recovery. No defeat or income has been assigned.
EchoesQuarantinedChoice = You may wait for the recovery, or retire the expedition: it then ends here, without a result.
EchoesReturnToTable = Return to table
EchoesDuelPausedTitle = Active Tower duel paused
EchoesDuelPausedBody = Your Tower table is still running and waiting for you. Return to the table to continue playing, or concede from the in-duel menu. The merchant reopens once the duel ends.
EchoesVerifyingTitle = Verifying duel result
EchoesQuarantinedTitle = Recovering Tower duel
EchoesPhasePlayingShort = Duel paused
EchoesPhaseVerifyingShort = Verifying result
EchoesPhaseQuarantinedShort = Recovering duel
EchoesShopLockedInDuel = Locked while a Tower duel is active — return to the table to continue.
EchoesRetireInDuelTip = Duel in progress — return to the table and concede from the in-duel menu.
EchoesInterrupted = This expedition was closed after a technical interruption. No duel outcome was invented.
EchoesWon = Victory
EchoesLost = Defeat
EchoesDraw = Draw
EchoesVictories = Victories
EchoesGold = Gold
# Arguments: number
EchoesStage = Stage { $number }
# Arguments: number
EchoesTurns = { $number } turns
EchoesNoHost = No compatible table is available yet. Your build and shop are saved. Refresh to check again.
EchoesMoreHosts = More available tables
# Arguments: name
EchoesPlayAt = Play at { $name }
EchoesUncertain = Your last choice has not been confirmed. Retry the same choice before making another purchase or starting a duel.
EchoesRetry = Resolve last choice
EchoesRejected = The request could not be confirmed. Refresh your connection, then retry any pending choice.
EchoesConflict = Your expedition changed elsewhere. Refresh to see its current state.
EchoesTerms = Accept the current account terms before continuing.
EchoesUpdate = Update Baylee before continuing this expedition.
EchoesUnavailable = This choice is not currently available.
# A Tower request found the service busy or out of reach.
EchoesUnreachable = Tower Echoes did not answer just now. Try again in a moment.
EchoesUnsaved = Your deck has unsaved changes. Save or discard them before entering a duel.
EchoesInspect = Select
EchoesTiersShow = Compare upgrade tiers
EchoesTiersHide = Close tier comparison
EchoesTiersLead = Upgrade preview: 3 matching Common → Uncommon; 3 matching Uncommon → Rare; 1 Rare + 1 Mythic Potion → Mythic Rare.
# Arguments: life
EchoesChaliceTier = Your upkeep: gain { $life } life.
# Arguments: life
EchoesHearthTier = Each creature you control entering: gain { $life } life.
# Arguments: damage
EchoesAmberTier = Tap + 2 charges → { $damage } damage to any target.
# Arguments: damage
EchoesAmberMythicTier = 2 charges → { $damage } damage to any target. No tapping.
# Arguments: mana
EchoesCoilTier = { $mana } mana + tap + 2 life → draw 1 card.
# Arguments: mana
EchoesCoilMythicTier = { $mana } mana + 2 life → draw 1 card. No tapping.
# Arguments: count
EchoesGroveTier = { $count ->
    [one] Your upkeep: create a green 1/1 Plant.
   *[other] Your upkeep: create { $count } green 1/1 Plants.
    }
EchoesBuy = Review purchase
# Arguments: price
EchoesBuyPrice = Review purchase · { $price } gold
EchoesActiveSlots = Equipped · active in your next duel
EchoesReserveSlots = Reserve · storage and fusion ingredients
EchoesEquipped = Equipped
EchoesReserve = Reserve
EchoesSlotEmpty = Empty slot
EchoesCardRulesLanguage = Card rules · English original
EchoesOpen = Enter your expedition
EchoesNewRun = Begin a new expedition
# Arguments: date
EchoesPublished = Starting decks published { $date }
EchoesOrdinal = Stage
# Arguments: destination
EchoesDestination = Destination: { $destination }
# Arguments: destination
EchoesFusionDestination = Fusion → { $destination }
# Arguments: number
EchoesHandLimitEffect = While equipped: +{ $number } maximum hand size.
EchoesEmptyEquipment = Your equipment starts here. Buy relics at the shop, equip up to three, and keep six in reserve for later combinations.
EchoesSelectEquipment = Select a relic to move, sell or combine it. Only equipped relics affect your next duel.
EchoesSold = Sold
# Arguments: price
EchoesPrice = { $price } gold
EchoesPin = Pin offer
EchoesUnpin = Release pin
EchoesShopRules = Eight saved offers. Pin up to two to keep them through refreshes and future shops. Each verified duel earns 12 gold, whatever its result.
EchoesRefreshSpent = All three refreshes used
# Arguments: price
EchoesRefreshPrice = Reroll · { $price } gold
EchoesMythicOffer = Stage seven: choose a utility offer to replace with a Mythic Potion at its full price. Your first shop transaction closes this choice.
# Arguments: number
EchoesReplaceOffer = Replace offer { $number }
EchoesStartingLife = Starting life
EchoesOpeningCards = Opening cards
EchoesHandLimit = Hand limit
EchoesMulligans = Free mulligans
# Arguments: healing, mana
EchoesCharges = Table potions: { $healing } healing · { $mana } mana. Two charges combined; use them at the table.
EchoesSlotRules = Three active slots affect your next duel. Six reserve slots hold future combinations. Moving to an occupied slot swaps the two relics.
# Arguments: number
EchoesActiveSlot = Active { $number }
# Arguments: number
EchoesReserveSlot = Reserve { $number }
EchoesMove = Review move
# Arguments: price
EchoesSellPrice = Review sale · { $price } gold
EchoesFuse = Review fusion
EchoesFusionRules = Select the exact ingredients and destination. Three identical Common relics become Uncommon; three Uncommon become Rare. One Rare + one Mythic Potion becomes Mythic Rare. A selected shop relic can supply the final ingredient in the same purchase.
EchoesInventory = Your inventory
EchoesHeartwood = Heartwood talisman
EchoesChalice = Spring Chalice
EchoesHearth = Hearthstone
EchoesAmber = Blood Amber
EchoesCoil = Life Coil
# Arguments: life
EchoesChaliceEffect = At the beginning of your upkeep, you gain { $life } life.
# Arguments: life
EchoesHearthEffect = Whenever a creature you control enters, you gain { $life } life. Includes tokens.
# Arguments: damage
EchoesAmberEffect = Whenever you gain life, store one charge. Tap and spend 2 charges: deal { $damage } damage to any target.
# Arguments: damage
EchoesAmberMythicEffect = Whenever you gain life, store one charge. Spend 2 charges: deal { $damage } damage to any target. No tapping required.
# Arguments: mana
EchoesCoilEffect = Pay { $mana } mana of any type, tap and pay 2 life: draw a card.
# Arguments: mana
EchoesCoilMythicEffect = Pay { $mana } mana of any type and 2 life: draw a card. No tapping required.
EchoesRemovableArtifact = Starts each duel as a removable artifact. Only equipped items contribute.
EchoesCradle = Seed cradle
EchoesBanner = Swarm banner
EchoesHarvest = Harvest wheel
EchoesRoots = Root reservoir
EchoesLantern = Ember lantern
EchoesLens = Tideglass lens
EchoesBell = Grave bell
EchoesSpindle = Storm spindle
EchoesAegis = Dawn aegis
EchoesAcorn = Gilded acorn
# Arguments: gold
EchoesAcornEffect = After each verified duel: +{ $gold } gold while equipped.
EchoesAcornMythic = Legendary — a victory grants another 3 gold.
EchoesCradleEvent = Each time you gain life, this artifact offers an optional payment. Counts events, not life points.
# Arguments: mana
EchoesCradleTier = You may pay { $mana } mana of any type to create one green 1/1 Plant.
# Arguments: mana
EchoesCradleTwoTier = You may pay { $mana } mana of any type to create two green 1/1 Plants.
# Arguments: power, toughness
EchoesBannerTier = Creature tokens you control get +{ $power }/+{ $toughness }.
EchoesBannerTrample = They also have trample.
EchoesHarvestEvent = Each creature token you control that dies stores one charge here. Other deaths and exile do not count.
EchoesRootsEvent = Each creature token entering under your control stores one charge here. Nontoken creatures do not count.
# Arguments: mana, color, count
EchoesStoredManaTier = { $count ->
    [one] Tap and spend one charge: add { $mana } { $color } mana.
   *[other] Tap and spend { $count } charges: add { $mana } { $color } mana.
    }
# Arguments: mana, color, count
EchoesStoredManaFreeTier = { $count ->
    [one] Spend one charge: add { $mana } { $color } mana. No tapping.
   *[other] Spend { $count } charges: add { $mana } { $color } mana. No tapping.
    }
EchoesColorlessMana = colorless
EchoesGreenMana = green
EchoesSatchel = Scholar's satchel
EchoesCompass = Wayfinder's compass
EchoesGrove = Living grove
EchoesHealing = Healing potion
EchoesMana = Mana potion
EchoesMythic = Mythic Potion
EchoesUnknownCard = Card unavailable in this client
EchoesCardEffect = Adds one copy to your collection. Edit your deck to include it.
EchoesHealingEffect = One use: gain 5 life through an activated ability.
EchoesManaEffect = One use: add one mana of any color through a mana ability.
EchoesMythicEffect = Crafting material: combine with one Rare relic to create its Mythic Rare form. Cannot be used at the table.
# Arguments: life
EchoesLifeEffect = +{ $life } starting life while equipped.
# Arguments: cards, maximum
EchoesCardsEffect = +{ $cards } opening cards · +{ $maximum } maximum hand size while equipped.
# Arguments: number
EchoesMulliganEffect = +{ $number } free mulligans while equipped.
# Arguments: count
EchoesGroveEffect = { $count ->
    [one] Begin with a removable artifact that creates one green 1/1 Plant at the beginning of each of your upkeeps.
   *[other] Begin with a removable artifact that creates { $count } green 1/1 Plants at the beginning of each of your upkeeps.
    }
# Arguments: number
EchoesDeckCount = Your deck · { $number } / 40–60 cards
EchoesDeckRules = Basic lands are free. Use your owned cards, up to four copies each. Draft changes remain local until you save.
EchoesSaveDeck = Save deck
EchoesResetDeck = Discard changes
EchoesAdd = Add
EchoesRemove = Remove
# Arguments: goods, price, destination
EchoesConfirmBuy = Buy { $goods } for { $price } gold? Destination: { $destination }. The offer is consumed only after the server confirms the purchase.
# Arguments: goods, price
EchoesConfirmSell = Sell { $goods } for { $price } gold? This consumes that owned instance.
# Arguments: goods, destination
EchoesConfirmMove = Move { $goods } to { $destination }? An occupant swaps to the previous slot.
# Arguments: ingredients, destination
EchoesConfirmFuse = Consume these ingredients: { $ingredients }. The stronger relic goes to { $destination }. Consumed ingredients cannot be recovered.
# Arguments: number
EchoesConfirmDeck = Save this { $number }-card deck for your next duel?
# Arguments: goods, action
EchoesConfirmPin = { $action }: { $goods }?
EchoesFreezeConfirm = Freeze the shelf? Unsold items stay for your next visit. Empty slots refill.
EchoesThawConfirm = Unfreeze the shelf? All items will roll again on your next refresh or visit.
EchoesRewardReady = Choose your spoils
# Arguments: count
EchoesConfirmReward = Take these { $count } cards? Already owned cards give the displayed gold instead.
# Arguments: selected, required
EchoesRewardCount = { $selected } of { $required } selected
EchoesRewardLead = A piece of your opponent's build, earned in battle. Choose cards for this run; add them to your deck in the shop. Cards already in your collection give the displayed gold instead.
# Arguments: gold
EchoesRewardDuplicate = Already owned · +{ $gold } gold
EchoesRewardInspect = Read card
EchoesRewardSelected = Selected
## Runic equipment: closed native recipes, translated once for every item surface.
# Arguments: vessel, sigil
RunicName = { $sigil } { $vessel }
RunicChalice = Chalice
RunicScepter = Scepter
RunicPrism = Prism
RunicSeed = Seed
RunicTome = Tome
RunicHorn = Horn
RunicFlask = Flask
RunicBulwark = Bulwark
RunicBanner = Banner
RunicLens = Lens
RunicDawn = Dawn
RunicDusk = Dusk
RunicRoot = Rootbound
RunicHearth = Hearth
RunicBloom = Bloom
RunicAsh = Ashen
RunicEmber = Ember
RunicLore = Lore
RunicPulse = Lifeblood
RunicForge = Forge
RunicVeil = Veil
RunicValor = Valor
RunicFang = Fang
RunicEcho = Echo
RunicWraith = Wraith
RunicStar = Starfall
RunicEventDawn = At the beginning of your upkeep
RunicEventDusk = At the beginning of your end step
RunicEventRoot = Whenever a land you control enters
RunicEventHearth = Whenever a nontoken creature you control enters
RunicEventBloom = Whenever a creature token you control enters
RunicEventAsh = Whenever a creature you control dies
RunicEventEmber = Whenever you cast a noncreature spell
RunicEventLore = Whenever you draw a card except the first one in each of your draw steps
RunicEventPulse = Whenever you gain life
RunicEventForge = Whenever an artifact you control enters
RunicEventVeil = Whenever you cast an enchantment spell
RunicEventValor = Whenever one or more creatures you control attack
RunicEventFang = Whenever a creature you control deals combat damage to an opponent
RunicEventEcho = Whenever you discard a card
RunicEventWraith = Whenever a creature an opponent controls dies
RunicEventStar = Whenever you cast or copy an instant or sorcery spell
# Arguments: event, count
RunicCharge =
    { $count ->
        [one] { $event }, put { $count } charge counter on this item.
       *[other] { $event }, put { $count } charge counters on this item.
    }
# Arguments: mana, charges, reward
RunicActivate =
    { $charges ->
        [one] { $mana }Remove { $charges } charge counter from this item: { $reward }. Activate from the command zone.
       *[other] { $mana }Remove { $charges } charge counters from this item: { $reward }. Activate from the command zone.
    }
RunicOnce = Activate only once each turn.
# Arguments: count
RunicLimit = Activate only { $count } times each turn.
# Arguments: reward
RunicLegend = At the beginning of your upkeep: { $reward }.
# Arguments: count
RunicRewardLife = You gain { $count } life
# Arguments: count
RunicRewardDrain = Each opponent loses { $count } life
# Arguments: count
RunicRewardScry = Scry { $count }
# Arguments: count
RunicRewardPlant =
    { $count ->
        [one] Create { $count } 1/1 green Plant creature token
       *[other] Create { $count } 1/1 green Plant creature tokens
    }
RunicRewardDraw = Draw a card
# Arguments: count
RunicRewardSoldier =
    { $count ->
        [one] Create { $count } 1/1 white Soldier creature token
       *[other] Create { $count } 1/1 white Soldier creature tokens
    }
RunicRewardMana = Add one mana of any color
# Arguments: count
RunicRewardGuard = Creatures you control get +0/+{ $count } until end of turn
# Arguments: count
RunicRewardPower = Creatures you control get +{ $count }/+0 until end of turn
RunicRewardLoot = Draw a card, then discard a card
RunicAttackDrain = Whenever one or more creatures you control attack, each opponent loses 1 life.
RunicDiscardLife = Whenever you discard a card, you gain 1 life.
EchoesRewardSelect = Choose
EchoesRewardEmpty = This opponent had no eligible nonbasic cards. You still receive your duel gold.
EchoesRewardClaim = Claim spoils & continue
EchoesFreezeShelf = Freeze shelf
EchoesShelfFrozen = Shelf frozen
# Arguments: price
EchoesConfirmRefresh = Spend { $price } gold to replace every unpinned offer? Your pins remain in place.
# Arguments: number
EchoesConfirmMythic = Replace utility offer { $number } with a Mythic Potion priced at 24 gold? An existing pin on that offer will be released. This does not buy the potion.

## Deckbuilder filter overlay & Tower unused-card selling.
BuildHideInDeckChip = Not in deck
BuildHideInSideChip = Not in side
BuildHideInDeck = Hide cards in deck
BuildHideInSide = Hide cards in sideboard
BuildHideInDeckTip = Hide cards already in your main deck
BuildHideInSideTip = Hide cards already in your sideboard
FilterChipHideInDeck = not in deck
FilterChipHideInSide = not in sideboard
FilterResetAll = Reset filters
FilterSectionSort = Sort
FilterSectionQuery = Advanced search query
# Arguments: gold
EchoesSellCardBtn = Sell +{ $gold }g
# Arguments: gold
EchoesSellCardTip = Sell unused card for { $gold } gold
EchoesSellSaveFirstTip = Save deck changes first to sell removed cards
# Arguments: card, gold
EchoesCardSold = Sold { $card } for +{ $gold } gold

## Tower Run v2 UI polish: icon controls, spare cards & spoils breakdown.
EchoesRunSortNewestTip = Sort by newest
EchoesRunSortNameTip = Sort by name (A–Z)
EchoesRunSortValueTip = Sort by gold value
EchoesRunSortFamilyTip = Sort by item family
EchoesRunSortRarityTip = Sort by rarity
EchoesRunGroupsTip = Group items
EchoesFreezeShelfTip = Freeze shelf — keep unsold items for your next visit
EchoesThawShelfTip = Shelf frozen — click to unfreeze
# Arguments: count
EchoesDeckButtonTip = Edit deck ({ $count } cards)
EchoesRetireTip = Retire — abandon this expedition
EchoesNotEnoughGold = Not enough gold
# Arguments: count
EchoesSpareCardsToggle = Spare cards ({ $count })
EchoesSpareCardsTitle = Sell spare cards
EchoesSpareCardsLead = Owned nonbasic cards outside your active deck and sideboard can be sold for gold.
EchoesSpareCardsNoneTip = No unused nonbasic cards outside your deck
# Arguments: card, price
EchoesConfirmSellCard = Sell { $card } for { $price } gold? One unused copy is removed from your run collection.
# Arguments: selected, required
EchoesRewardClaimProgress = Claim spoils ({ $selected } / { $required })
# Arguments: count
EchoesRewardNeedMore = { $count ->
    [one] Choose 1 more card to continue
   *[other] Choose { $count } more cards to continue
    }
EchoesRewardMaxSelected = Selection full — click a selected card to deselect it first
# Arguments: gold
EchoesRewardEarnedGold = +{ $gold } gold
EchoesRewardGoldBreakdownTip = Show gold breakdown
EchoesRewardSourceDuel = Duel completion
EchoesRewardSourceRelics = Equipped relics
EchoesRewardSourceDuplicates = Duplicate conversion (on claim)
# Arguments: gold
EchoesRewardDuplicateShort = Owned · +{ $gold }g
# Arguments: count
EchoesRewardViewDeck = View deck ({ $count })
EchoesRewardCurveLabel = Mana curve

RankPromotionDivision = Division promotion
RankPromotionLeague = League promotion
RankPromotionElite = Elite rank earned
RankedPlayerProfile = Player profile
ProfileReadAgain = Refresh profile
ProfileReadFailed = Central could not refresh this profile.
ProfileRankedAwards = Ranked honours
ProfileNoAwards = No honours earned yet.
ProfilePeak = Rank earned
ProfileSeasonFinish = Season finish
ProfileDeck = Best deck
ProfilePlayer = Player
ProfileSeason = Season
ProfileCareer = Career
# Arguments: period, games, wins, losses, draws, rate
ProfileResults = { $period } · { $games } games · { $wins } W / { $losses } L / { $draws } D · { $rate } wins
# Arguments: rank
ProfileNext = Next rank · { $rank }
ProfileTrophies = My Tower and challenge medals
ProfileAwardsFailed = Some medals could not be refreshed.


# Central's competitive one-on-one ladders.
RankedTitle = Ranked play
RankedModeEntry = Play a 1v1 match for player and deck Elo.
RankedBoard = Leaderboards
RankedStandings = Standings
RankedStandingOpenProfile = Click to open the full profile
RankedBoardLoading = Updating…
# Arguments: league
RankedLeagueSelection = League: { $league }
RankedQueue = Find a ranked opponent
RankedPlayers = Players
PlatePlayerRank = Player
PlateDeckRank = Deck
PlateBestDeck = Best deck
PlateTopAward = Top badge
PlateEstimated = Deck (estimate)
RankedDecks = Decks
RankedAllDivisions = All divisions
RankedChosenDeck = Your deck
RankedStart = Find opponent
RankedCancel = Leave queue
RankedDeclineMatch = Decline this match
RankedRestore = Restore deck
RankedSignIn = Sign in with Baylee Central to enter the ranked queue.
RankedBoardEmpty = No standings in this group yet.
RankedBoardFailed = Central could not refresh this leaderboard. Try Refresh.
RankedNoPage = No further page available
RankedUnnamed = Unnamed player
RankedNoDeck = Save a legal deck in this format in your deck library.
RankedJoining = Confirming your deck with Central…
RankedRecover = Select the deck you originally queued with to reclaim your seat.
RankedServiceError = Could not reach the ranked service. Retry when the connection returns.
RankedBusy = The ranked service is busy. Try again shortly.
RankedRejected = Central could not accept this request. Check your deck and try again.
RankedDeckChanged = Your deck or queue entry changed. Refresh and select your deck again.
RankedTerms = Accept the current Central terms to play ranked.
RankedUpdate = Update your client to play ranked.
RankedWon = Victory
RankedLost = Defeat
RankedDrawn = Draw
RankedPlacementHelp = Complete 10 placement games to earn your first league. Each format tracks you and each deck separately.
RankedUnranked = Unranked
RankedPaper = Paper
RankedWood = Wood
RankedIron = Iron
RankedBronze = Bronze
RankedSilver = Silver
RankedGold = Gold
RankedPlatinum = Platinum
RankedDiamond = Diamond
RankedMaster = Master
RankedGrandmaster = Grandmaster
RankedChampion = Champion
# Arguments: elapsed
RankedElapsed = Waiting { $elapsed }
# Arguments: format
RankedSearching = Searching for a { $format } opponent
# Arguments: format
RankedSearchTitle = Searching · { $format }
RankedSearchNear = Similar skill rating
RankedSearchWidening = Wider skill range
RankedSearchOpen = Open matchmaking
RankedFillAny = All AIs
# Arguments: format
RankedAssigned = { $format } opponent found. Connecting to the match…
RankedOpponentWaiting = Your ranked opponent is ready. Return to the lobby to play.
RankedHostHold = Connecting to the verified match host. Play and decision clocks are paused.
RankedReviewHold = The match hosts disagree on the last move. Central has paused play for verification.
RankedVerifierHold = Central is restoring verified hosting. The match is paused at the last confirmed move.
RankedSeatsHold = Waiting for both players to reach the table. Decision clocks start together.
RankedSeatReleased = Central has released this ranked seat. Your home lobby is open.
RankedCommandHold = Confirming your move with the match hosts…
RankedNewHostTerms = The match has moved to another verified host. Review its terms to resume your seat.
RankedHostsTitle = Hosts for this ranked match
RankedHostsPurpose = Both players choose whether to share their playable deck and private moves with the operators below. Central relays your connection to the game host. A verifier, when listed, independently checks each move and may take over. Your home lobby stays connected. Declining releases the match without an Elo change.
RankedHostPlayerFacing = Game host
RankedHostVerifier = Verifier and backup host
RankedSingleHost = One verified host is available for this match. Independent verification and host failover are unavailable.
RankedHostsApprove = Allow these hosts for this match
RankedHostsWaiting = Waiting for the other player to approve the match hosts.
RankedClockExpired = The reconnect window has ended. Waiting for Central to resolve the match.
PrivateDeckChanged = This deck changed on another device. Load its current version before saving.
PrivateDraftRecoveredCopy = This deck changed on another device. Your unsaved edits opened as a separate copy.
# Arguments: format, result, delta, elo
RankedReceipt = { $format } · { $result } · { $delta } Elo ({ $elo })
# Arguments: wins, losses, draws
RankedRecord = { $wins } W · { $losses } L · { $draws } D

# The ranked desk's figures: the season's share of games won.
RankedStatWinRate = Win rate

# The ranked desk's figures: games played this season.
RankedStatSeason = Season games

# The ranked desk's figures: games played over every season.
RankedStatCareer = All games
# Arguments: elo
RankedElo = { $elo } Elo
# Arguments: number
RankedPage = Page { $number }
# Arguments: number
RankedPlacements = { $number }/10 placements
# Arguments: format
RankedPublicHelp = In { $format }, your player and deck standings are public. Other players and spectators cannot inspect the submitted deck list.
# Arguments: delta, elo, rank
RankedDeckResult = Deck · { $delta } Elo ({ $elo }) · { $rank }
RankedResume = Return to ranked match
RankedSeasons = Seasons
RankedCurrentSeason = Current season
RankedPreview = Preview deck Elo
RankedPreviewRefresh = Refresh deck Elo
RankedPreviewDisclosure = To calculate the preview, Central receives hashed card identifiers and copy counts from this deck and sideboard.
RankedPreviewFailed = The preview could not be loaded. Try again.
RankedPreviewNew = This deck starts with a new rating.
RankedPreviewRecorded = This exact deck version keeps its recorded rating.
# Arguments: changed, compared, loss
RankedPreviewInherited = { $changed } of { $compared } copies changed · edit deduction { $loss } Elo

# The ranked desk's choice of whom a search accepts (docs/proposals/ai-players.md).
RankedOpponents = Opponents
# The choice that keeps AI players out of a search.
RankedOpponentsPeople = Humans only
# The choice that lets the house AI and Baylee AI fill a search.
RankedOpponentsLocal = Local AIs
# The choice that also lets language models fill a search.
RankedOpponentsAny = Humans and all AIs
RankedOpponentsPeopleHelp = You wait for a person, however long it takes.
RankedOpponentsLocalHelp = If nobody comes, the house AI or Baylee AI plays you. Your moves stay on Baylee's servers.
RankedOpponentsAnyHelp = If nobody comes, AIs and language models may play you too. A language model's provider receives this game's moves.
# Under the choice before a person has made it.
RankedOpponentsUnset = Choose who may play you. Nothing is chosen until you do.
# The sheet the first search opens.
RankedOpponentsQuestion = Who may play you?
RankedOpponentsIntro = When no person is found for a while, an AI player can take the other seat. AI players are always marked as AI. You can change this beside the search at any time, even while searching.
# The sheet's answer: remember the choice and search.
RankedOpponentsSearch = Search
# Why Leave queue is grey while Central answers it.
RankedLeaving = Leaving the queue…
# The fill-in countdown on a waiting search.
# Arguments: time
RankedFillIn = AI opponent in { $time }
# Before the badge of the opponent a match found.
RankedOpponent = Opponent
# Before the badge of the opponent on a result card.
RankedAgainst = Against
# The ladder's groups: people and AI players together.
RankedBoardEveryone = Everyone
# The ladder's groups: people only.
RankedBoardPeople = People
# The ladder's groups: AI players only.
RankedBoardAi = AIs
RankedBoardEmptyAi = No AI player stands in this group yet.
# Switch label on the Ranked desk: only match against human players.
RankedHumanOnly = Human players only
# Compact current page out of total or discovered pages on the Ranked ladder.
# Arguments: page, total
RankedPageOf = Page { $page } / { $total }
# Quick-jump button on the Ranked ladder to locate the signed-in player.
RankedJumpToSelf = To me
# Tooltip for the quick-jump button on the Ranked ladder.
# Arguments: rank
RankedJumpToSelfHint = Jump to your rank ({ $rank })
# Pagination tooltip: jump to the first page of standings.
RankedFirstPage = First page
# Pagination tooltip: go to the previous page of standings.
RankedPrevPage = Previous page
# Pagination tooltip: go to the next page of standings.
RankedNextPage = Next page
# Pagination tooltip: jump to the last page of standings.
RankedLastPage = Last page
# What kind of mind an AI player is, inside its badge's spoken words.
AiKindHouse = house AI
AiKindModel = language model
AiKindNet = Baylee AI
AiKindOther = AI
# An AI player's badge read aloud and in its hint.
# Arguments: label, kind
AiBadgeSpoken = AI player: { $label } ({ $kind })
AiPlaysFair = It plays from its own view, as you do.
AiModelProvider = Its provider receives the moves of the games it plays.
# The line under an AI player's name on its profile.
ProfileAiIntro = An AI player. It plays from its own view, as you do, and is always marked as AI.
# The own profile's section of games against AI players.
ProfileAgainstAi = Against AIs
# Under it: Central sends no history, so this device counts.
ProfileAgainstAiNote = Counted on this device, from the games played here.
# Before the labels of the AIs this player has beaten.
ProfileConqueror = Conqueror of
# On a result card, a first win against that AI.
RankedFirstWin = First win against this AI

AdventCalendar = Winter Tavern · Advent calendar
AdventTavern = Winter Tavern
AdventName = Advent calendar
AdventGallery = My collection
AdventDoors = Calendar
AdventUnavailable = Central couldn’t complete the request.
AdventRetry = Try again
AdventLoading = Loading from Central…
AdventImageLoading = Loading your private artwork…
AdventImageFailed = The artwork could not be loaded.
AdventApplyDeck = Apply to a deck
AdventEmpty = The Advent rewards you collect will appear here.
# Arguments: door
AdventDoor = Door { $door }
AdventLocked = Not open yet
AdventAvailable = Puzzle available
AdventSolved = Solved
AdventClaimed = Collected
AdventExpired = Closed
AdventWon = Puzzle solved. Your reward is ready.
AdventUnguarded = Attack · no enemy blockers
AdventReveal = View reward
AdventMight = Might
AdventSpark = Spark
AdventBolt = Bolt
AdventFrost = Frost
AdventWings = Wings
AdventEdge = Edge
AdventRally = Rally
AdventMend = Mend
AdventMightRule = One friendly creature gets +2/+2 this turn.
AdventSparkRule = Deal 1 damage to a creature or player.
AdventBoltRule = Deal 3 damage to a creature or player.
AdventFrostRule = Tap a creature.
AdventWingsRule = One friendly creature gains flying this turn.
AdventEdgeRule = One friendly creature gains first strike this turn.
AdventRallyRule = Your creatures get +1/+1 this turn.
AdventMendRule = Gain 3 life.
AdventFlying = Flying
AdventReach = Reach
AdventFirstStrike = First strike
AdventDeathtouch = Deathtouch
AdventTrample = Trample
AdventLifelink = Lifelink
AdventVigilance = Vigilance
AdventYou = You
AdventOpponent = Opponent
AdventPass = Pass
AdventNoAttack = No attackers
AdventNoBlocks = No blocks
# Arguments: units
AdventAttackWith = Attack with { $units }
AdventCast = Cast or pass
# Arguments: pairs
AdventGuards = Attack · enemy blockers → your attackers { $pairs }
# Arguments: units
AdventAttackers = Block · opposing attackers { $units }
AdventSurvive = Survive the encounter or defeat your opponent first.
AdventDefeat = Defeat your opponent and survive.
# Arguments: side, life
AdventLife = { $side } · { $life } life
AdventTapped = Tapped
# Arguments: amount
AdventDamage = { $amount } damage
AdventMana = mana
# Arguments: card
AdventDraw = Fixed draw · { $card }
AdventLost = This line missed the goal. You can try again.
AdventSubmit = Check my solution
# Arguments: mana
AdventChoose = Your decision · { $mana } mana
# Arguments: number
AdventHint = Free hint { $number }
AdventReset = Restart puzzle
# Arguments: door
AdventStartDoor = Start door { $door }
AdventPlayAgain = Play again
AdventRestartTable = Restart
AdventBackCalendar = Calendar
# Arguments: shown, total
AdventHintToggle = Hint { $shown } / { $total }
AdventHintShort = Hint
AdventHideHints = Hide hints
# Arguments: door
AdventDoorTitle = Door { $door }
# Arguments: turns
AdventTurnLimit = Turn limit: { $turns }
AdventDifficultyBeginner = Beginner
AdventDifficultyKeywords = Keywords
AdventDifficultySynergy = Synergy
AdventDifficultyMaster = Master
# Arguments: door
AdventVictoryTitle = Door { $door } solved!
AdventDefeatTitle = Not quite yet!
AdventDefeatBody = Try a different line — you can restart the puzzle right away or reveal a hint.
AdventSubmittingReward = The gateway is checking your moves…
AdventRewardUnlocked = New reward unlocked!
AdventRewardAlreadyClaimed = This door is already collected — thanks for replaying!
# A won Advent puzzle on a host that does not credit doors (no session at the official gateway, or another gateway).
AdventRewardOfficialOnly = Only the official gateway credits doors. Choose it in the lobby and play this door there again.
# The gateway or Central could not be reached; the win is kept and can be sent again.
AdventRewardUnavailable = The gateway couldn’t credit this door just now. Your solution is kept: send it again in a moment.
# Central refused the win: the door is not open yet or has closed.
AdventRewardClosed = This door isn’t open right now, so it wasn’t credited.
# Button: send the kept winning moves to the gateway again.
AdventResend = Send again
AdventRewardVerifyFailed = The gateway couldn’t verify this solution. Feel free to try again.
AdventOpenCollection = View in My collection
AdventLaunchFailed = The local puzzle couldn’t be started.

## A friend invite from a link (docs/client.md §"Taking up an invite from a link")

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

# ---- The assistant (docs/client.md §"The assistant"): words to a filter or a table

# Its name: the popover's head and the wand's tooltip.
AssistName = Assistant

# The prompt's placeholder in the deck builder's search.
AssistSearchHint = Describe what you're looking for …

# The prompt's placeholder at the top of the Create-table form.
AssistTableHint = Describe your table …

# Under the prompt, while the search box already holds a filter.
AssistRefines = Refines your current filter.

# The tiers, quickest first.
AssistTierLow = Fast
AssistTierMedium = Balanced
AssistTierHigh = Thorough

# Who answers, and how many requests are left today.
# Arguments: provider, left, daily
AssistVia = via { $provider } · { $left } of { $daily } today

# Said once per provider, before the first request: where the words go.
# Arguments: provider
AssistPrivacy = Your text is sent to { $provider }, an outside provider, to be processed.

# The search popover's button.
AssistCreateFilter = Create filter

# The table prompt's send button (a tooltip).
AssistFillTable = Fill in table

# Calls a running request off.
AssistCancel = Cancel

# A running request: seconds so far, and the tier's limit.
# Arguments: secs, limit
AssistProgress = { $secs } s of at most { $limit } s

# The prompt's length, shown near its limit.
# Arguments: count, limit
AssistCount = { $count } / { $limit }

# A filter landed and the model said nothing about it.
AssistFilterSet = Filter set.

# A table was filled in and the model said nothing about it.
AssistTableFilled = Table filled in. Check the marked fields.

# Puts back what was there before the answer.
AssistUndo = Undo

# A field the assistant set (a tooltip).
AssistMarked = Set by the assistant

# A request came to nothing: one sentence each.
AssistTimeout = That took too long. Try fewer words or "Fast".
AssistUnreadable = The answer wasn't usable. Try other words.
AssistUnavailable = The assistant isn't available right now.
# Why the assistant's controls are drawn off: their tooltip.
AssistNeedsCentral = The assistant needs a Baylee Central account. Sign in to use it.
AssistNotOffered = Baylee Central doesn't offer the assistant right now.
AssistRunning = A request is still running. One moment.
AssistExhausted = Used up for today. More tomorrow.
AssistBusy = It's busy right now. Try again in a moment.
AssistFailed = That didn't work. Please try again.

# ---- The assistant in the import dialog: pasted text no format read whole

# Offered under the report when no format read the text, or one skipped lines.
AssistDeckOffer = Ask AI to identify cards and printings. Review the list before taking it.
# Arguments: site
ImportPublicFile = Request this public file directly from { $site }. Only the file is downloaded. Sending its text to AI is a separate choice.
ImportFetch = Load file
ImportUndoAssistant = Discard AI reading
ImportFetching = Loading public file…
ImportFetchFailed = File unavailable. Use a public UTF-8 deck file up to 256 KiB or paste its text.
ImportFileHint = Paste a list, a description or a public GitHub file link (e.g. .txt).
# Arguments: prints, foils, etched
ImportPrintSummary = Printing specified · { $prints }    Foil · { $foils }    Etched · { $etched }

# The button that sends the pasted text.
AssistReadDeck = Read with the assistant

# The pasted text is longer than the assistant reads (`central_api::assistant::MAX_TEXT_CHARS`).
AssistDeckTooLong = The assistant reads at most 60,000 characters. Paste less.

# A paste the assistant read. `$count` rows, `$copies` cards.
# Arguments: count, copies
AssistDeckRead = Read by the assistant. Rows: { $count } · Cards: { $copies }. It can misread: check the list before you take it.

# A deck the assistant read was taken. `$count` rows, `$copies` cards.
# Arguments: count, copies
AssistDeckTook = Imported with the assistant. Rows: { $count } · Cards: { $copies }

# The assistant found no deck list in the text.
AssistNoDeck = The assistant found no deck list in this text.
