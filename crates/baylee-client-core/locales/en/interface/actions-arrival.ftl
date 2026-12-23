# Plot special action from hand (CR 702.170a).
PlotCard = Plot

# Unlock $door: a Room's special action, naming the door it opens.
# Arguments: door
UnlockDoor = Unlock { $door }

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

# Holographic card finish.
FinishHolographic = Holographic

# Glitter card finish.
FinishGlitter = Glitter

# Galaxy card finish.
FinishGalaxy = Galaxy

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

# Public experience counter total.
# Arguments: count
PlateExperience = { $count } experience

# Proliferate adds every counter kind, including harmful ones.
# Arguments: player
ProliferatePlayer = Give { $player } one additional counter of each kind already present?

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

# A digit ticks
#
# The same footer on a sheet of modes to tick: a digit turns the box on its
# row over and casts nothing; the row with the confirm key casts.
SheetDigitTicks = A digit ticks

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

ArrivalDeckUndisclosed = Deck details unavailable

ArrivalDeckRating = Deck rating estimate

# Wins on the player and deck plates.
ArrivalWinsShort = W

# Losses on the player and deck plates.
ArrivalLossesShort = L

# Draws on the player and deck plates.
ArrivalDrawsShort = D
