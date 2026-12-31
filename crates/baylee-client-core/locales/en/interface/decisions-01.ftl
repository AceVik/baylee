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

# A reveal land's question (Necroblossom Snarl, Secluded Glen): one of the lit cards in hand is shown and the land enters untapped.
RevealToEnterUntapped = Reveal one of these cards from your hand so that the land enters untapped?

# Its other answer: no card is shown. Some of these lands enter untapped all the same, so the button says only what the player does.
RevealNothing = Reveal nothing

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

# Time travel (CR 701.56a): permanents and suspended cards that get a time counter.
# Arguments: count
NounForTimeCounter =
    { $count ->
        [one] permanent or card to get one more time counter
       *[other] permanents or cards to get one more time counter each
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

# Commander selection.
ChooseCommander = Choose / replace

# Partner selection.
ChoosePartner = + Partner

# Choose a deck
ChooseDeck = Choose a deck

# A new player needs a deck before hosting a game.
ChooseDeckToBegin = Open a table and choose your deck in the room. Friends can join through the table search.

# Gateway selection.
ChooseGateway = Choose your gateway

# Gateway selection.
ChooseGatewayFirst = Select a gateway to sign in or register.

# A library reply was not a valid response.
LibraryReadFailed = The library response could not be read. Please try again.
# Compact printing-picker control.
ChoosePrintShort = Art

# Library and front-door interface.
LibraryEmpty = No decks published yet. You can still build your own.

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
# Arguments: count, sideboard
LibraryCounts =
    { $count ->
        [one] { $count } card · { $sideboard } sideboard
       *[other] { $count } cards · { $sideboard } sideboard
    }

# The face that asks for a new password after an admin reset it.
ChooseNewPassword = Choose a new password

# Handing the room on.
HandingOver = handing the room over…
# A removed player's chair becomes free.
RemovingPlayer = freeing the seat…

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

# A cast made before its mana, asking its own question first: the
# spell, the question, and that the payment comes after (CR 601.2g).
# Arguments: spell, question
CastFirstQuestion = Cast { $spell }: { $question } — paid after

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
PayOrPass = You owe mana. Choose a land to swap it in or out; nothing taps until you pay.

# The pay row's primary: sends the draft's taps, the chosen ones and the
# suggestion's, and pays in one action.
PayGo = Pay

# The pay row's capsule, as its tooltip: what its symbols are, and how the
# draft is corrected (the shelf shows no sentence for it beside the row).
PayCostHint = Filled symbols are paid, rings are still open. Choose a source on the table to swap it in or out; nothing taps until you pay.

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

# A text change asks two separate words.
ChooseTextReplacement = Choose the old word and its replacement

# Mandatory mana activation during a resolving instruction.
ChooseRequiredMana = Choose a land mana ability

# A variable payment can exceed the damage it could prevent.
# Arguments: min, max, amount
ChooseManaPayment = How much mana will you pay? ({ $min }–{ $max }; prevent up to { $amount } damage)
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

# Choosing between damage replacement and prevention effects.
ChooseDamageEffect = Choose which effect modifies the damage next

# $player is the player who must sacrifice the chosen permanents.
# Arguments: player, selection
SacrificeForPlayer = { $player } sacrifices the chosen permanents. { $selection }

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

# The permanent chosen to change controllers after everyone chooses.
# Arguments: player, object
ChoiceToGiveControl = { $player } to give up control of { $object }
