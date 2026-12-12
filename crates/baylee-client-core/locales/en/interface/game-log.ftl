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

