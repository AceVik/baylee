# Creating a table

[Documentation](../README.md) › [Lobby](../client-lobby.md)

**What this is.** What the host can choose and the other players will see. **Normative.** **For** players and lobby developers.

**In short.** Choose a game, the decks it admits and any extras. Check the picture and the sentence before opening the table. The gateway must support the combination.

## Tables and teams

The room's rules, by kind of game.
For each constructed row read **every format** as Standard, Pioneer, Modern,
Commander and Highlander. Each must still admit the submitted deck. The
five named formats are the ones checked by the [server matrix](../dev/commands.md#playing-the-table-matrix).

| Kind | Chairs |
| --- | --- |
| Duel | 2 |
| Free for all | 3–8 |
| Assigned teams or Hidden Teams | 2–8 |
| Two-Headed Giant | 4 |
| Star | 5 |
| Traitor | 4–8 |
| Emperor, wide or official range | 6 |
| Archenemy | 3 or 4 |
| Booster Draft | 2, 4, 6 or 8 |
| Sealed | 2–8 |

For constructed games all five formats in the matrix apply. With wide
range or a game other than Emperor, choose any subset of Planechase, five extra basic
lands and one deck for all, including none or all three. One deck for all
copies the host's list into separate libraries. Official range excludes Planechase and requires
the rules draw policy for loops and checks the cards in play against its
supported inventory. Hidden team sizes must fill the table. Assigned
teams need at least two sides. Draft and Sealed count people in the pod.
They play Limited in two-seat games from those pools, with no room switches.

The limits come from `GameType::rules`, `validate_room` and
`validate_seats` in [game_type.rs](../../crates/baylee-core/src/preset/game_type.rs)
and the [table switches](../../crates/baylee-core/src/preset/modes.rs).

### Creating a table

The [Create-table page](../../crates/baylee-client/src/lobby/play/create.rs) asks four questions, each with
answers of its own, and draws the table they come to beside them.

1. **What are we playing?** One type. A line under the tiles says what the
   type under the pointer or the focus is. What a type alone asks for follows
   directly under it, with a line that says what the answer means: into how many
   teams, a Traitor table's Baron's life and rounds of truce, how hidden teams
   are cut and how deep a team card lies, how far an Emperor's spells reach,
   who is the archenemy and their life. Draft, Sealed and Chaos Draft open the
   draft's own page with that product chosen and the password kept. They stand
   as links at the end of the question's line, and on a phone, where that line
   has no room, as tiles behind the types. The arrow keys choose along the types
   but only walk along these three, and Enter follows the one it stands on.
2. **With which decks?** A format, or decks of any. Several at once are chosen on
   the sheet of formats and ban lists. The format sets the starting life.
3. **What is added?** The table modes, any number of them: Planechase, five
   basic lands and Same deck. Without one to offer the question is not asked.
4. **Details**: life, mulligans, clock, repetitions, spectators and bans, folded
   to one line until it is pressed. Unfolded, that line goes.

## What the host can offer

The page offers the types and the modes that the gateway in use names in
`GET /info` (`game_types`, `table_modes`, [protocol](../protocol/rooms.md)
§"Table modes"), and offline what this build plays (`Hosts` in
`client_core::lobby::gateway_info`). A gateway that names no types hosts the
ordinary ones. What is not named is not shown. Which packs a gateway opens is
in its list of sets, so the page asks for that list as it opens (`Desk::opens`):
Sealed and Chaos Draft stand there once the answer names them.

How many seats a type takes, how it divides them, which modes go with it and
whether a host opens it is core's table (`GameType`). The page's rows in
`client_core::lobby::play::kinds` add the order, the words and the picture. A
new type is one entry in that list and its two phrases: the entry makes the
`Kind`, and tile, picture, filter, marks and what the room is asked for follow
from it. A type with settings of its own names them in its entry as well
(`KindRow::own`), and `client_core::lobby::play::own` says for each what it is
called, how it is asked, what its answers are and what the room is sent. The
page draws them all by one function (`create/questions.rs::own_settings`), and
the waiting room and the list read the same words (`own_words`). More than four
types stand in two rows of lower tiles.
`every_table_the_rows_offer_is_one_core_accepts` plays every combination the
rows offer through `RoomSetup::validate`.

Hidden teams are cut in every way the chairs allow, the even ones first. Another
number of chairs keeps the depth and takes a fitting cut. An Emperor table's
official range plays no plane and ends a loop in a draw, so the page shuts both
choices and says why. With the wide range they come back as they were.
An Archenemy table seats three or four. The host gives the crown to a chair, his
own at first, and the picture of the table moves it there. The life of the page
is each ally's, and the archenemy has twice that until the host sets another
number. It is played without schemes and goes with every mode.

Changing the type keeps everything that still fits. A number of seats or a
starting life that does not is said once beside its place and comes back with a
type that takes it (`TableDraft::wished`).

**Same as last time** in the page's head brings back the type, the seats, the
decks, the modes and the details of the table this device opened last, less
what the gateway in use does not have. The settings file keeps it
(`last_table`), without the table's name and password.

From 1280 pixels the page has two columns. The table on the left
(`create/seats.rs`) is UI nodes only: a disc for every seat in its team's
colour, an arc from the player to each opponent, a band between a pair that
shares its turns, and under them the plane while Planechase is on. A seat walks
to a new place in 220 ms, and at once with reduced motion. The questions scroll
on their own when the details are unfolded. A narrower window stands the same
parts under each other. The foot says the table in one sentence
(`TableDraft::sentence`).

A phone held sideways has no foot. The table, its name, the sentence and the
button that opens it stay at the left, and the questions scroll at the right,
types and modes in rows that move sideways (`create/strip.rs`). Name and
password open by a tap on the name, at the top, where the phone's keyboard does
not reach. While they are folded no field holds the caret.

The same words and pictures follow the table. Its waiting room says the
sentence under its name (`play::table_sentence`) with a picture for each mode,
and its line in the list has a small table of its type and the modes' pictures
(`create/marks.rs`). The filters name a type or a mode while one of the listed
tables has it (`Chip::offered`).

Teams are no field of a room's setup: the page deals them seat by seat once its
room is open (`Lobby::take_pending_setup`), as the waiting room would. A type
with a name of its own (Star, Traitor, Hidden Teams, Emperor, Archenemy) is only
taken while no chair is on a team, so a room that has teams gives them up first.

## Spectators and the preview

For new online tables an
eye switch in the details allows spectators by default. A password turns it off
and taking the password out turns it on again, until the host has set the switch
on this page (`TableDraft::watchable`). Offline there is no switch or password.

The waiting room tracks deck choice and readiness by seat. Its
grid centres incomplete rows and keeps the seats the same size. A change
of team, occupancy, deck availability or readiness briefly lights the
edge. The room clock survives a listing refresh, so changing one slot
does not animate the whole room again. Reduced motion skips the entry
and pulse.

Waiting-room player tiles and the player plates on the loading screen
share the [rank engravings](../../art/baylee/ranks/README.md) with the
table. Their corner ornaments, metal, centre gem and light follow the
player's league, division and Champion podium place. An unplaced or guest
seat keeps its ordinary rim. Casual games show the strongest published
player standing across formats. Ranked games use the match's format.
Deck selection never changes the player's frame. Changes to a public
profile update its tile in place. The frame uses no extra hit region.

On the loading cover the same material enlarges the engraved corners and
sets a pair of facets per earned division step into a double rail. The
player clasp sits above the name and the deck clasp below the record.
Each plate supplies its own clearance, so a four-row table can keep its
text height. The Champion deck fan is shared across podium positions.
Its frame takes the exact position directly from the confirmed rating.

The selected deck has its own frame in the room, picker, ranked desk
and loading lineup. Only a recorded rating of this exact deck revision
earns the corresponding league metal and division clasp. Placement,
unknown and estimated decks use a plain card mount. The best deck in a
public profile is a separate historical statistic. A public deck title
and format alone cannot identify a revision or earn a frame.

On an ordinary table the client's private rating is bound to the local
seat and a confirmed account deck revision. Reuse a rating of the same
cards and format from the same account session when available. Opening the picker sends no
card information. The owner can request a preview there after reading
the disclosure about card identities and copy counts.

## Entering numbers

The three direct-entry fields select their contents on focus. Life takes
1–999, free mulligans 0–7. The clock accepts seconds, minutes with an
`m` or `min` suffix (including decimal minutes that give whole seconds),
and minutes with seconds (`1:17`, `1m17s`). Zero means untimed. Any whole
duration from 10 to 3600 seconds is valid. Matching presets use their wire
names. Other values go directly into `decision_timeout_secs` without rounding.
From any duration the step buttons select the next shorter or longer preset,
with untimed last. Invalid entries keep the form
open. Enter in a number field confirms that field. The primary button
checks all three values before opening or applying.

The [clock row](../../crates/baylee-client/src/lobby/play/create/inputs.rs)
also offers shortcuts to 30 s, 60 s, 180 s, 600 s and untimed, in that
order. Show the row of shortcuts when at least two are available.
Look up their indices in this gateway’s list so a missing or reordered
preset cannot select the wrong clock. For an unfamiliar preset use the
wire name and the gateway’s help text.
