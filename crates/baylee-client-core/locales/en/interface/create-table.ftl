# The first question of the Create-table page: the game type.
AskKind = What are we playing?

# The second question: the format.
AskDecks = With which decks?

# The third question: the table modes.
AskModes = What is added?

# Heads the folded line of life, mulligans, clock and the rest.
AskDetails = Details

# A game type.
KindFreeForAll = Free for all

# What it is, for somebody who never played it.
KindFreeForAllAbout = Everyone for themselves. The last one standing wins.

# A game type.
KindTeams = Teams

# What it is, for somebody who never played it.
KindTeamsAbout = Side by side. You win together.

# A game type; the product's own name.
KindGiant = Two-Headed Giant

# What Two-Headed Giant is, for somebody who never played it. The two of a pair take one turn together and have one life total together, not a single life.
KindGiantAbout = Two pairs. Each pair shares its turn and its life total.

# A game type.
KindStar = Star

# What it is, for somebody who never played it.
KindStarAbout = Five in a ring. Beat the two across from you.

# A game type.
KindTraitor = Traitor

# What it is, for somebody who never played it.
KindTraitorAbout = Everyone against the Baron, but one is secretly on his side.

# What Hidden Teams are, for somebody who never played them.
KindHiddenAbout = A card in your deck shows your team once you draw it. Until then everyone fights everyone.

# What Emperor is, for somebody who never played it.
KindEmperorAbout = Three against three. Protect the emperor in your middle.

# Stands before the names of the ways to play with newly opened packs: "Draft", "Sealed", "Chaos Draft".
FromBoosters = From boosters:

# What it is, for somebody who never played it.
KindSealedAbout = Open six packs and build a deck from them.

# The ban list must be kept, inside a line of details.
SaidStrict = must be kept

# The ban list only warns, inside a line of details.
SaidLenient = only a warning

# The format's own ban list, inside a line of details.
SaidOfficial = official

# No ban list at all, inside a line of details.
SaidNoBans = no ban list

# What it is, for somebody who never played it.
KindDraftAbout = Pick cards, then build your deck.

# What it is, for somebody who never played it.
KindChaosAbout = A draft from three different sets, one after another.

# A Traitor table's own setting: the starting life of the player everybody knows as the Baron.
BaronLife = The Baron’s life

# A Traitor table's own setting: for how many rounds nobody may attack the Baron's side.
TruceSetting = Rounds of truce

# What Archenemy is, for somebody who never played it; those who did miss the schemes.
KindArchenemyAbout = One against all the others together. Played without schemes.

# A Hidden Teams table's own setting, a sentence round its number: among how many of the top cards of a library the card lies that carries its player's team. The control stands where the number is, so there are words before it.
# Arguments: depth
TeamCardDepth = Team card in the top { $depth } cards

# A type's own setting with its value, in a line of other things: "Range: Official".
# Arguments: name, value
OwnSaid = { $name }: { $value }

# In the head of the Create-table page: brings back everything the last table had, but its name.
CreateAgain = Same as last time

# Why another number of seats cannot be chosen: `$seats` a number, or two with a dash.
# Arguments: kind, seats
SeatsTaken = { $kind } takes { $seats } seats.

# Beside the number of seats when the type changed it: `$wished` seats were chosen and come back with a type that takes them. One short line.
# Arguments: wished, count
SeatsForced = Was { $wished }, this type takes { $count }

# The type starts at another life total than the one chosen; that one comes back with a type that takes it.
# Arguments: kind, life, wished
LifeForced = { $kind }: { $life } life instead of { $wished }

# Heads the number of seats.
SeatsCaption = Seats

# On the player's own seat in the picture of the table, a disc: two or three letters.
SeatYou = You

# Under the life total in the picture of the table, where a team shares it.
LifePerTeam = per team

# What Planechase is, for somebody who never played it. Two short lines.
ModePlanechaseAbout = Changing planes set new rules for everyone.

# What Planechase is played with, on its card while it is on. Two short lines.
ModePlanesHelp = Planes of 2009. The planar die takes you on.

# What the five lands are, for somebody who never played with them. Two short lines.
ModeFiveLandsAbout = Everyone starts with five basic lands in play.

# The five lands in the table's sentence, after "with".
ModeFiveLandsSaid = five lands

# A table mode: every chair plays a copy of one list. A short name.
ModeSameDeck = Same deck

# What it is, for somebody who never played it. Two short lines.
ModeSameDeckAbout = The host picks one deck. Everyone plays a copy.

# It in the table's sentence, after "with".
ModeSameDeckSaid = the same deck for everyone

# Why a mode cannot be switched on: the game type does not take it.
# Arguments: kind
ModeNotWith = Does not go with { $kind }.

# On a mode's card in place of what it does: the setting it needs, as `OwnSaid` says it ("Range: Wide").
# Arguments: setting
ModeOnlyWith = Only with { $setting }.

# Opens the sheet where a table admits several formats.
DecksMore = Several formats…

# A format in one line, for somebody who never built such a deck.
DecksCommander = 100 cards, each only once, led by a legend.

# A format in one line.
DecksStandard = 60 cards from the newest sets.

# A format in one line.
DecksPioneer = 60 cards from sets since 2012.

# A format in one line.
DecksModern = 60 cards from sets since 2003.

# A format in one line.
DecksLegacy = 60 cards from every year; the strongest are banned.

# A format in one line.
DecksPauper = 60 cards, common ones only.

# European Highlander on its short button; the format's full name stands in the table's sentence.
DecksHighlanderName = Highlander

# A format in one line.
DecksHighlander = 100 cards, each only once.

# Decks of any format, in one line.
DecksMixed = Everyone brings the deck they have.

# The table goes by the host's deck, in one line.
DecksHost = The host’s deck decides the format.

# The table in one sentence: `$decks` a format, `$players` a number, `$who` who plays whom, `$life` the life.
# Arguments: decks, players, who, life
SaidTable = { $decks } for { $players }, { $who }, { $life }.

# The same with what is added.
# Arguments: decks, players, who, life, modes
SaidTableWith = { $decks } for { $players }, { $who }, { $life }, with { $modes }.

# A player's starting life, as players say it.
# Arguments: amount
SaidLife = { $amount } life

# A team's starting life, which its players share.
# Arguments: amount
SaidLifeShared = { $amount } life per team

# Who plays whom, in the sentence: two players.
SaidDuel = a duel

# Who plays whom, in the sentence.
SaidFreeForAll = everyone for themselves

# Decks of any format, at the start of the sentence.
SaidMixed = Mixed decks

# The host's format, at the start of the sentence.
SaidHost = The host’s format

# Two sides by their size; `$one` may itself be "2 against 2".
# Arguments: one, two
SaidAgainst = { $one } against { $two }

# Two things in the sentence, joined.
# Arguments: one, two
SaidAnd = { $one } and { $two }

# Two things of a longer list in the sentence; the last one is joined by `SaidAnd`.
# Arguments: one, two
SaidList = { $one }, { $two }

# Heads the switch for spectators.
WatchCaption = Spectators

# The clock in the details' one line: `$time` a time such as "3 min" for each decision.
# Arguments: time
SaidClock = { $time } to decide

# Spectators may watch, in the folded line of details.
WatchOpen = watching allowed

# Nobody may watch, in the folded line of details.
WatchShut = no spectators
SeatsOccupied = Occupied seats must stay at the table.
