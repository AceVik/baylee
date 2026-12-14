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
# Arguments: version
HistoryBackToVersion = Back to version { $version }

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
