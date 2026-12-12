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

# Hide filters
HideFilters = Hide filters

# Filters
ShowFilters = Filters

# Clear
ClearFilters = Clear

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

# Main $count
# Arguments: count
TabMain = Main { $count }

# Sideboard $count
# Arguments: count
TabSide = Sideboard { $count }

# Empty the deck
EmptyTheDeck = Empty the deck

# dropped: $card
# Arguments: card
DroppedCards = dropped: { $card }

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

# Pass a payment window without paying it.
DeclinePayment = Don't pay

# Pass a cast's payment window: the cast is taken back (CR 601.2h).
DeclinePaymentCast = Don't pay — the spell goes back

# Pass a pact's payment window: "If you don't, you lose the game."
DeclinePact = Don't pay — you lose the game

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

# Current explicit text-change draft, without rewriting Oracle.
# Arguments: from, to
TextReplacementSummary = Word change: { $from } → { $to }

# First vocabulary column.
TextOldWord = Old word

# Second vocabulary column.
TextNewWord = New word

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

