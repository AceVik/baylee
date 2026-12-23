# card to put into your hand
# Arguments: count
NounCardsToHand =
    { $count ->
        [one] card to put into your hand
       *[other] cards to put into your hand
    }

# card to put into $player's hand: an opponent chooses what goes to the hand of
# the player who searched (Intuition)
# Arguments: player, count
NounCardsToHandOf =
    { $count ->
        [one] card to put into { $player }'s hand
       *[other] cards to put into { $player }'s hand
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

# Choose up to $count $noun
# Arguments: count, noun
ChooseUpTo = Choose up to { $count } { $noun }

# A resolving effect changes one target at a time.
ChooseNewTarget = Choose a new target

# Selecting nothing preserves the current target of the spell or copy.
ChooseNewTargetOrKeep = Choose a new target, or keep this target without selecting one

# An exact former target, without exposing its internal version number.
TargetBeforeZoneChange = before it changed zones

# A returned card must be chosen anew to replace its earlier identity.
TargetReturnedHint = To target a returned card, select it again below.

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

# Tick the modes, then cast
#
# The headline over a spell that chooses more than one mode (choose one or
# more, choose two, spree): one row per mode to tick, then one row casts.
ChooseModes = Tick the modes, then cast
ChooseCardAction = Choose what to do with this card
CastNormally = Cast

# Cast with no mode
#
# The row that casts what is ticked while nothing is, where a card lets a
# spell be cast with none of its modes ("choose up to one").
CastWithoutModes = Cast with no mode

# A row among the modes of an ability with "choose up to one": the choice of
# no mode at all.
NoneOfTheModes = None of these

# Choose a pile to put into your hand (Fact or Fiction)
ChoosePileForHand = Choose a pile for your hand; the other goes to your graveyard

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

# Harmonize (CR 702.180a), cast from the graveyard for its own cost
CastHarmonize = Harmonize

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
