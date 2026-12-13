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
DecksVariantsBadge = Variants · { $count }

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

# Arguments: count
DecksTotal = { $count ->
        [one] { $count } deck
       *[other] { $count } decks
    }
## Deckbuilder filter overlay & Tower unused-card selling.
BuildHideInDeckChip = Not in deck
BuildHideInSideChip = Not in side
BuildHideInDeck = Hide cards in deck
BuildHideInSide = Hide cards in sideboard
BuildHideInDeckTip = Hide cards already in your main deck
BuildHideInSideTip = Hide cards already in your sideboard
