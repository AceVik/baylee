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

# A deck tile's word for a deck its gateway calls illegal.
DeckTileIllegal = Not legal

# Syntax help: `list:`.
BuildSyntaxList = on this ban list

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

# The Decks screen's format filter: every format.
DecksAllFormats = All formats

# How many cards a deck with a commander has: the cards beside the
# commander, then the commander or the two that lead together, as in
# "99 + 1 commander". On a deck's tile, in the deck picker and where the
# builder counts the deck.
# Arguments: cards, commanders
DeckWithCommander =
    { $cards } + { $commanders } { $commanders ->
        [one] commander
       *[other] commanders
    }

# Stats: after the count of lands, creatures and other spells of a deck with
# a commander, which no number on that page counts.
BuildStatsBesideCommander = without commander
