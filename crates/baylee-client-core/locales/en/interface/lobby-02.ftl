PlayFormatPioneer = Pioneer
PlayFormatPredh = PreDH
PlayFormatPremodern = Premodern
PlayFormatStandard = Standard
PlayFormatStandardBrawl = Standard Brawl
PlayFormatTimeless = Timeless
PlayFormatTlr = Tiny Leaders Reborn
PlayFormatVintage = Vintage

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

