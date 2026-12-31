# Account entry, collection and deck history

## Device sign-in

After the first password sign-in on a supported device, the lobby
offers to turn on Touch ID on a Mac, Windows Hello on Windows or
Fingerprint or face on Android.
Not now puts the offer away for good. The switch is always under
Settings → Account when the device and Central support it. The list
there shows the system name at enrolment and when each device was
added or last used. Identical names and unnamed devices are numbered.
Central accepts a name at enrolment only. Remove one there,
or remove all. The switch controls only this device.

The sign-in form keeps the password box. A saved name adds a button
beside Sign in. With several names, the button by the name cycles
through them and clears the old password. The system checks the finger
or face only after a press. It handles retries. Cancel returns quietly.
After a lockout the password box takes focus. When the system's set of
fingers or faces changes, sign in with the password and turn the switch
on again. Signing out alone leaves the switch on.

Near the twelve-hour limit, the same control can renew the session at a
table. An action that needs the account password asks for it in place.
See [device sign-in](central-login/device.md) and the
[keyboard map](keyboard-map.md#sign-in-with-a-device).

## The home

In a window from 4:3 to 21:9 and at least 1180 x 680 large, the lobby opens on
its home: a painted round table in the tavern whose six objects are the ways
into the game (release 0.5.0). Smaller windows and phones keep the lobby of
panels, which the sections below describe; `home::Fit::of` decides and is the
only place that does.

| Object | Place | Press leads to |
| --- | --- | --- |
| The deck box | Play | Play's step (below) |
| The shield | Ranked | the Ranked page |
| The map | Adventure | the world, or asks a silent one again |
| The book | Profile | the player's profile, opened (§"The profile as a book") |
| The tower | Tower Echoes | the Tower |
| The hourglass | Challenges | Daily and Weekly |

**What it says.** The names stand on the painted plates and labels. Beyond
them the table says only what is new or needs the player: the folded card
counts the open tables, the hourglass's label says how the tasks stand, and
the book names the player, their rank and one line of news, in red when it
asks for something (a game to go back to, a table that waits, a draft, a new
version, signing in, connecting). Why a place cannot be entered now is said by
a slip of paper beside it while the pointer or the keys are on it. A place
this gateway does not have (the Tower without a delegation, the Adventure
without a world) is not named, not lit and cannot be pressed.

**How the things move.** Each of the six is a layer of its own, cut out of the
painting. At rest the painting alone is drawn; a thing that is touched rises,
leans towards the pointer, throws a second shadow and catches the light on its
metal, and pressed it sinks into the table. All of it comes from one state per
thing (`home::Stir` in the core): springs for the attention it has, the press
and the lean, integrated exactly for any length of frame and never restarted,
only given another goal. The place's light is that same attention, so light
and movement cannot part. `Stir::look` says once a frame how each layer lies,
`home/table.rs` and `table.wesl` draw that over the painting, and `carry`
moves the words on the plates along.

- *No seam.* `table.wesl` takes every colour from the painting itself, at the
  place where the thing lies in it, with the same light, dust and letters
  (`painting.wesl`, which `scene.wesl` uses too). The cut-outs give only their
  shapes (`things.webp`) and how far a point is from an edge
  (`things-soft.webp`); the bare table under them is `table-plate.webp`. A
  layer that lies still is therefore the painting:
  `/hide {"what":"rest"}` draws all of them at rest to compare. The node is
  hidden while nothing moves, except for its first thirty frames, which warm
  the pipeline before the first touch.
- *The lantern's flame* is part of the painting and leans away from a hand that
  goes by (`home::Flame`, `bent` in `scene.wesl`), swings back twice and sways
  a little by itself; its light grows while anything on the table is touched.
- *States.* What asks a question first is lit at 0.6, what cannot be entered
  at 0.25, greyed, and it shakes its head when pressed. What is new breathes
  in its own light and gleams once every six seconds; the cards peek out of
  their box for open tables. The keys lift a thing less, without lean or
  gleam, and draw a brass line round its outline; when the pointer is on
  another thing it has the light and the slip, and the keys keep their line.
- *Quieter.* With reduced motion nothing rises, leans, gleams or breathes: a
  light fades, a press lowers a thing by a pixel, and what is new has a steady
  light. With the ambient effects at Low what is new has that steady light
  too, but a touch still moves the thing.

**What the pointer meets.** One node takes the pointer for the whole table
(`home/hand.rs`), and the core says what lies there by the outline of the
layers (`home::place_at`, from `things.cells`: a bit per thing for every four
pixels, front before back, twelve pixels wide of the mark allowed), then by
the label or the lantern that belongs to a thing. A press belongs to the thing
it went down on: it counts when it comes up on the same thing, wherever the
pointer went in between. The keys' stops are nodes of their own that stand
once and are changed in place; nothing of the table is spawned again because
of a hover, a press or news. `cargo tools art lobby-table` writes the three
files from the cut-outs in `art/baylee/lobby/table/`, and `--check` (a test
does it as well) says whether they are current.

**What the lying book wears** (`home/face.rs`, `face.wesl`): the player's
picture in the painted oval, moving if it is a moving one, in a ring of their
league's metal with its stone; the rank in an ink tinted by that metal; the
ribbon dyed in it (`painting.wesl`, `dyed`; duller and darker without a
connection, but never another league's metal); and the seal of their best award
(`client-core::awards::best`, the first its overview shows) in its metal's wax,
with that award's sign pressed into it (`emblem.wesl`, the signs of the medals).
Without a league the ring is plain brass and the ribbon
the painted red, an account that has not played says that its first game
waits, a guest's oval stays empty, and without a connection the last known
name, picture and league are shown paler.

**Play's step.** Behind Play one steps up to the same table and sees it from
close (`Hub::Tables` with `StepPage::Step`, `View::Close`). Three things stand
on it: the deck box is a table of one's own (the form that opens one, or the
way back to a table one sits at), the packs are a draft, the bell is a game
against the house with today's choice of deck and strength (`StepPage::House`).
Under them lies a sheet of paper with the open tables: friends' tables first,
then the fullest. Each line names the table, its format, how many sit there,
and at most one more thing (a friend, a password), and the whole line is the
press. It is there whenever this player may join a table now. Its last line
unfolds the sheet where it lies (`PlayUi::unfolded`; owner, 23.12.2026: one
list of tables, not a note and a page) to every table, those one can only
watch included: the search, the order (a press takes the next one), the filter
chips, a line for each table with its chairs, format, life, clock and host,
the lock, and the way in, or back, or to watch. Its title stands beside the
search and what lies below beside the way back, so it stays under the signs of
the three things (`step::UNFOLDED`) and scrolls past that. The same line and
`Esc` fold it again, which also empties the search, since the folded sheet
says who waits. With every table on the folded sheet already the line says
"Search and filter", and with no table at all there is none.
`lobby::home::step` in the core says what lies where and what the folded lines
are, `home/sheet.rs` draws the sheet and `home/sheet/unfolded.rs` what
unfolding adds. What is listed, said and pressed for a table is
`play::tables`' own (`listed`, `Summary`, `way_in`), which the list of panels
draws too: smaller windows have no step, there `Hub::Tables` is that list.

Offline there are no open tables, and an invitation to a LAN party lies in their
place (`home/lan.rs`): a worn sheet, a little turned, with a wax seal, both
painted once from numbers by `home/invitation.rs`. Its anchor takes the press
and keeps still; the paper in it rises and is pressed down on the same springs
as the things of the home (`Stir`), and the keys draw a line of ink inside its
edge.

**The waiting room** is at the same table, whichever way one came to it. One
sits down at it (`Heat::stands`): the picture grows about the middle of its
lowest row until the things along the table's far edge, whose brass plates have
no words there, are out of the window, and the seats lie on its wood. Reduced
motion has no way there, only the place.

**The book.** It opens on the table (`LobbyState::book`, `View::Book`): the
same book from straight above, with bare pages. What stands on them is the
player's profile with their decks and their games, §"The profile as a book".
The header's words Decks and Replays open it at those chapters. A page of the
lobby that comes up over the open book leads back to it, at the chapter and the
leaf that were left. Smaller windows have no table to open it on: there the
book itself fills the window, one page at a time.

**The holidays.** From 1 December a decorated tree stands in the lower left
corner of the tavern, and the music is that of the season. The tree of December
glimmers: its candles flicker one by one and light the needles near them,
its fairy lights twinkle, a gleam wanders over glass, ribbon and star, and every
five seconds one highlight flashes. Frost grows from the corners of the window,
through which one looks in, and flakes fall before it, few of them past the middle
of the room; what is warm there, the hearth, the tree and the lit table, melts
both. At the sign-in, which is outdoors, snow falls with the wind, and lies along
the lower edge and on the panels. No flake is before a face, before the cards in a
hand or behind a word. Snow and frost stay as long as a tree does, until 6 January,
and the window is clear while the wish for the new year is there. On 31 December a small countdown
hangs on the chimney breast from 06:00; at 23:50 it grows, and it counts the last
minute in seconds. On the stroke of twelve it shows the new year, the fireworks
begin under the rafters behind the guests (four minutes: a salvo, a calmer middle
with golden rain in it, and a finale in the last twenty seconds), a light writes
the wish in gold over the bar in the player's language, the tree changes to gold,
silver and lanterns, and the music with it. A small window shows the tavern's film
alone: there branches of the tree reach into the same corner from before the
picture, the countdown hangs at the right, and the wish has the year with it.
Whoever comes later, up to 6 January, gets 14 seconds of fireworks with a finale of
their own and the wish, once a day on each device
(`ClientSettings::new_year_greeted`). Over another page the wish goes after six
seconds, because it covers that page's controls. On 7 January everything is as
before.

- The time is the player's own clock and zone (`baylee-client-table`'s
  `wallclock`). What it means is a pure function of that date and time,
  `baylee_client_core::season`: the look (`calendar`, one table of dates, where
  a further holiday is one more row), what is on the screen (`shown`), the
  fireworks' programme from a seed (`show`), who is wished a happy new year
  (`greeting`), where everything lies in every window (`place`), and the tree's
  lights (`lights`).
- Nothing changes with a cut while somebody watches. A change of look is a
  dissolve of eight seconds, also after sleep or when the clock is set, and
  waits for the pictures of the coming look, which are read 15 minutes before.
  Behind a game or another page the change is made unseen. The music has its
  own crossfade of five seconds ([the soundtrack](client.md#one-soundtrack-follows-the-player)).
- `lobby/season/` in the client draws it: `tree.rs` hangs one quad into every
  drawing of the tavern (the stage, the passages from page to page, the clear
  view), `snow.rs` the pane before each and the snow at the sign-in, `sky.rs` lights the fireworks in two quads that exist only while a show
  runs, `words.rs` counts down and `wish.rs` says the wish. The tree's shader reads a
  table of light points (`art/baylee/lobby/holiday/*.json`), sorted into cells,
  so that a pixel looks at sixteen of them at most. Masks of the painting keep the
  chair, the guests and the table before the tree and the guests before the
  fireworks.
- *The glimmer lies on what is painted.* The flames, the balls, the star and the
  highlights that flash are in the table, measured in the painting. The 98 fairy
  lights and 154 smaller highlights, and how glossy each part is, are in a second
  picture of the tree's size (`christmas-glimmer.webp`), found in the painting by
  `prepare.rs`. The candles' light on the needles multiplies the tree's own
  colour, so that it looks lit and not veiled. A test reads both pictures and
  checks that every light of the table lies on what it names. The tree of January
  has its lanterns and none of this.
- *The snow is under every page and off every word.* One material (`snow.wesl`)
  draws both kinds, each flake found by the cell of a grid a pixel lies in, one a
  depth however many fall. In the tavern it lies among what is painted, over the
  tree and under the words on the table; `Room::warm` says which parts of the
  window are free of it, and a test holds every painted label in every window
  against that. The beam lies over the upper frost; where no beam is, the frost
  ends before the top line. At the sign-in it lies right over the painting and
  under the page. The page's panels carry `snow::Glass`: no snow is drawn behind
  one, since it would shine through the glass and take from the words, and on the
  upper edge of the larger ones it lies as a cap.
- *Less of it.* `High` has five depths of flakes, `Medium` three. With reduced
  motion the snow is the still picture of one moment, and on the tree nothing
  flickers or flashes; its lights glow slowly. `Low` has that tree, with its
  highlights as they are painted, and neither snow nor frost: the layer over the
  whole window costs a small graphics chip too much, however little is in it. The
  same holds where a phone's or browser's automatic quality finds the lobby
  struggling.
- The fireworks light the room: a first quad of `sky.wesl` multiplies
  what is drawn there, from dark to twice as bright, by the colour of each burst,
  so that film, painting and tree answer alike; the second draws the sparks and
  the smoke, which is lit too. A burst has 92 to 136 sparks, a little over half of
  that where the effects are not `High`, and about a quarter without the smoke
  where a phone's or browser's automatic quality finds the lobby struggling. Each is
  found by the slice of the circle a pixel lies in, and none is asked for behind
  the people or below the table.
- The wish is laid out as a text and not drawn: its glyphs are copied from the
  font's atlas into a mask (`gilding`), which a shader gilds. So it has every
  language and face the interface has. It keeps off the heads of those who dance
  and stand at the bar (`Room::wish`, with a test for every window).
- Shells burst on beats, alone or two or three together, and no two beats are
  within 0.36 seconds of each other, so nothing flashes more than three times a
  second; a test counts the flashes of the light on the room. With reduced motion
  or low effects the tree glows slowly, the countdown stands still, and there are
  no fireworks, only the wish.
- A `dev-control` client stands at any moment: `BAYLEE_DEV_NOW` and
  `POST /season` (`docs/dev/environment.md`). Such a clock is never kept, and a
  shipped client has none.

**Its parts.** `baylee_client_core::lobby::home` decides what lies where, which
windows are covered, what the words are and how the light moves, and is tested
without a renderer; `lobby/home/` in the client draws it. The picture, its lit
copy and the two wings for wide windows are drawn by one material
(`scene.wesl`), the tavern's film lies in the rectangle the still has inside
the picture with a feathered rim, and both take the same place from
`home::Fit`, so they cannot part. The places are given in per cent of the
picture in `places.rs`, the same numbers as `art/baylee/lobby/places.json`
(a test compares them). Another test keeps every rectangle and plate off the
figures (`figure-mask.svg`), a third measures every name in all eleven
languages on its plate at six window sizes. Words are set again only when they
or the window change; what moves by itself (the flame, the breath over the
cards, the sand, the dust) is the shader's, and reduced motion holds it still.

**The beam.** In these windows the header is a carved beam of 5.2 % of the
picture's height: the wordmark, Lobby, Decks, Replays, the season's calendar,
the server, chat, friends, bell, settings and quit. The server's menu also
holds what the account menu holds elsewhere. When a game, a table or a
reconnection waits, one brass tab between Replays and the calendar says so and
leads there; no strip covers the painting. A module that has a chip of its own
fills the place kept for it (`home::beam::SeasonPlace`, the calendar does), so
the beam needs no platform test.

**Pages.** A page comes up over the home, which stays behind it, moved in
towards the object that was pressed and without its words. Escape leads back
one step at a time, from a page of Play's to the step, from a page of the
book's to the book, and from there to the home, and the focus stands again on the thing the page was opened from.

**Sounds.** A thing sounds as it is pressed (`home/sounds.rs`,
`sound::bank::thing`), from what is recorded already: cards for Play, brass for
Ranked, paper for the book and the map, the clock for Challenges, the tap of
"your move" for the bell. The Tower's page brings its own. What cannot be
entered now refuses. Hovering is silent, and going from page to page sounds as
it does everywhere (`music::navigation`).

**Without a connection** Play stays, and the book offers to connect; places
that need the gateway or Baylee Central say so on their slips. The beam names
no count and says "not connected".

The harness lays the home in any state without a server
(`/seed {"home": {…}}`, `devctl/seed.rs`). A script presses `Hub(Tab(Tables))`
to come from the home to the tables; `Client::open_the_tables` in
`baylee-client-e2e` does so where the window has a home.

## Ranked play

In the lobby of panels the illustrated Ranked activity sits beside the table
list, with Tower, Daily and Weekly (two rows of two equal tiles). Its tile unfolds nothing in place: it
opens the Ranked page, and its line under the title says how the queue stands
(searching, a host found, the last result) or, idle, the account's rank and Elo
in the queue's format. The page stands a Central account's desk beside the
public ladder on a wide window (above it on a narrow one, the whole page
scrolling; a guest reading the ladder from the front door sees the ladder
alone): the standing (rank badge, Elo, the season's record, a bar of the ten
placement games while unranked), once a game is played its figures in three
equal cells (the season's win rate, its games, the games of every season:
`queue::figures_row`, `parts::stat`, the cell the Daily and Weekly detail uses
too), the deck selector, the search and its result card. A Central account can queue for a duel, check its status and
cancel there; the desk keeps one width whatever it says, so the ladder beside
it never moves. Opening or leaving the page never enters or leaves the queue.
Without a legal deck in the format, the desk shows an empty state that leads to
the deck library.

The deck button opens the common selection sheet with Ranked's format locked.
It initially hides decks with known violations, blocked cards or missing scripts.
Central may supply only counts for a saved revision. The queue worker checks
the exact frozen registration against the catalog and compiled rules before
sending any join request. An absent catalog, a missing verdict or incomplete
rules coverage prevents entry. The player sees the reason and can retry the
catalog lookup. The assigned gateway checks again.
The sheet has search, colour and eligibility filters,
sorting and a paged grid. Closing it returns to the desk without disturbing
the public standings or the library's separate search. Play uses the same
sheet with house decks, and room and reward selection reuse its deck cards.
The library and the picker use the same six Mana font buttons. Each has a
localised tooltip and a check on selection. A coloured deck must contain
all selected colours. Choosing colourless clears them and a colour in turn
clears colourless. A recorded colourless identity can be empty or `C`.
The picker and library keep their filters separate.

The ladder is the same public seasonal ladder the front door opens; its first
three places wear gold, silver and bronze medals, an empty group shows the
shell kit's empty state, and the pager offers its arrows only when there is a
second page. Guests can read it immediately. One format choice, in the page's head,
serves the ladder and the desk (the queue keeps its own while an entry waits
or is seated). Standard, Highlander and Commander each
have separate player and deck standings. The league badges share one size,
and the selected league and its available divisions have their own line.
The season button also lists past seasons. Everyone, People or AIs selects
whose standings appear (Central's `players`, protocol 3).
The current list and its scroll position stay visible while a new selection
loads. The replacement starts at the top, and a refresh of the same selection
keeps its scroll position. An empty AI group has its own message.
Opening Ranked revalidates the signed-in player's cached profile. The
page opens on the player's row across all divisions of their league.
Jumping to that row also shows the full league. A division pill narrows
the list until the player selects all divisions or a league tab. Until
the player chooses a league, division or page, a corrected standing can
move the list to the player's current row. The visible current-season
page refreshes 15 seconds after the last result. An unchanged page keeps
its rows. A failed background read keeps the last result and retries
after 30 seconds. Changing a filter takes priority over an outstanding
read. A changed page boundary invalidates later cursors and the page count.
Each row opens its player's public profile. Hovering over a row shows the
player card with the standing for that track. A position includes the total
only when the last page establishes it.
An unnamed account stays anonymous in the profile.

### AI players

AI players (`docs/proposals/ai-players.md`) are full players with their own
names (an administrator names each account; since 0.5.0 the name says nothing
of an AI), profiles and ratings, and they are always labelled. So an AI is
named exactly as a person is, but every disc of its handle wears its kind's
figure and neither letters nor a picture (`Portraits::wear_figure`, from the
profile), and one badge component (`aibadge`) stands beside the name on the same line, never in its place: the
kind's mark (the robot for a house level, our own spark for a language model
(`art/baylee/ai-mark`), linked circles for Baylee AI, a chip for a kind this
build does not know) and the label Central relays, cleaned of hidden
characters and capped at 40 characters (`client_core::aiplayers::label`), in
a compact chip of the kind's ink, read aloud as "AI player: label (kind)" with
a hint that says it plays from its own view and, for a language model, that
its provider receives the moves. Where the line is narrow the name keeps its
room and the chip gives way, down to the kind's mark (`aibadge::named`). A
ladder row reads name and chip; a match found says "Opponent" and a result
card "Against" with the opponent's handle from Central's list of participants
(asked once per match, before the seat is taken) and the chip beside it (the
assignment's or the result's `opponent_ai` until the list answers); an AI's
profile wears the chip under its name in the book and says on its first page
that it plays from its own view. At the table the plate and the players'
strip name the seat by its handle and draw the kind's mark where a house chair
wears the robot, the badge read out in their hint (`docs/client.md` §"Who is
answering for a chair").

A person's own profile carries "Against AIs" on its first page: the games
against AI players with the share won, the AIs beaten by name, newest first,
and the line that this device counted them. Central
sends no such history, only each settled game's `opponent_ai`, so the client
counts the games it entered and saw settle (`receipt::against_ai`, once per
game however often its receipt is read; `client_core::aiplayers::Records`,
kept per Central account in `ranked_against_ai`). The game that was the first
win against an AI says so on its result card, under "Against".

Whom a search accepts is the person's own choice, never preselected:
People only, Local AIs (the house levels and Baylee AI, whose play stays on
the operator's servers) or All AIs (also language models, whose provider
receives the game's moves; the choice says so in one plain line). An
account's first search opens a sheet with the three choices and what each
means, none picked; Search stays grey until one is, and only Search keeps it
and searches (`ranked::choice`). The choice is kept per Central account in the
device's settings (`ranked_opponents`) and sent in the replica `Join` as
`ai`; without one the join says people only. After that the desk shows it as
a segmented control under the search, with its meaning under it; every
meaning stands in the same grid cell, the others hidden, so the room is as
tall as the longest in that language and text step and nothing moves when the
choice does. Changing it while a search waits moves the search: Central
keeps a ticket's choice for its key, so the worker cancels it and joins again
with the same deck under a new key (`native::switch`), while the desk keeps
showing the search and its clock from the original start. A match that comes
in the poll already under way is played when the new choice takes that
opponent (a person always); an AI the person has just turned away is
cancelled with the ticket, and the search joins again.

While a search waits and accepts an AI, Central names the earliest second an AI
may be seated (`ai_fill_in_at`). The search card reserves the countdown's room
from its first second; for the last fifteen seconds before that time a calm
"AI opponent in 0:12" fades in there, with tabular figures, the kind the search
accepts and a one-click People only, and fades out before it would say zero,
when the search simply goes on until Central seats someone. A person found
first simply goes. The countdown counts on Central's clock, learnt from the
`queued_at` of the join that minted the ticket, and the worker polls on the
second near the time, since fill-in happens inside the account's own status
poll. Leave stays in its place, greyed while its answer comes.

Central refuses the search of a player whom one of its administrators keeps out of
ranked matches (`central:docs/administration.md` §"Kept out of ranked matches").
The worker then asks why (`ranked::Request::Barred`, after a refused join alone), and
the desk says until when and the reason in the place of a refusal, without *Retry*,
until the next search. A Central that does not know the question leaves the refusal
as it was.

The signed-in Ranked desk automatically requests the selected deck's Elo,
sending Central hashed card identities and copy counts from the main deck
and sideboard. Filtering and paging never request other decks. The returned projection
names its source, edit deduction and placement progress. The worker binds
the result to the account, format, deck and saved revision. Looking at a
projection does not reserve a seat or change either rating.

After a game, the worker replaces the pre-game preview with Central's
settled deck Elo, rank and placement count before releasing the frozen
deck. This requires the same account session, ticket, match, seat, format and
deck commitment, and for the desk also the saved revision. If any binding
is missing, the desk requests a new preview. The player and deck scores can move independently.
Central considers both players and both decks when rating the deck. A win
as a heavy favourite can earn less than half a deck point. The result card
explains why this rounds to zero.

The selected deck is frozen before a queue entry is sent. The waiting card
keeps that version's illustration, artist, identity, counts and rating even
if its owner subsequently edits the shelf copy. Central selects the
verified game host and the client opens a separate seat connection to it. The
home gateway and chat session continue on their original connections. The
queue card displays elapsed time, cancellation while waiting, deck recovery
and the option to resume a previously opened game. Once Central settles that
game, the receipt shows each rating change. A league or division change in
either direction, or a new Champion podium place, plays once per track of a
locally entered match. The player sees their rank on the result screen and
the deck's in the lobby. If the receipt arrives after the return, both play
in sequence there. Both badges and rank names remain visible while a moving
line of light reveals the new crest over the previous one. It sweeps upwards
on a rise and falls on a demotion. The new league sets the timing.
Reduced motion shows the new face immediately and keeps the ring still.
Placement counters always
belong to the selected format and track.

The result sheet reserves two fixed cells for the signed player and deck
Elo changes. The worker asks for settlement when the game ends. If Central
answers first, the client leaves up to one poll period for the engine's
final frame to arrive before releasing that socket. Only the matching
game, match, seat and format can populate the cells. Replays, spectators
and other games never inherit a previous receipt. When Central released
the match without a rating, the sheet says so. When no rating has come
after 20 seconds, it says that the rating is not confirmed yet, and a later
receipt still takes the cells. Missing results fall
back to the lobby when the player leaves. The hover cards keep the deck
titles and ratings that were confirmed during the game until the table
closes, although the game's socket is released with the result.

The loading cover and table hover use the same deck summary. Once a client
has the assigned socket, it asks Central for the match's `TableDecks` on its
authenticated account worker, without a title. Only a Central that has
answered this in the current session receives the frozen deck's title
(`Account::ranked_table_decks`). The two participants may read those titles
and the season record for each host-confirmed deck pool.
The title is display text, never an identity for a rating. The response
includes no deck ID, card list or shelf data. Central shows the other seat's
title and record once the game has started, so the worker repeats an
incomplete read six times, over about two and a half minutes. What is known
stays shown meanwhile, and the cover waits for the first answer only. A
title Central refuses, for instance because its terms are out of date, is not
sent again in that match, and the player is told nothing. A Central that is
older, or has this switched off, refuses the question. The captions then stay
empty, the game is unaffected and the player is told nothing. Old clients cannot supply a title.
For casual games the room already publishes deck names and formats. Only
verified ratings decorate a deck, independently of its owner's best deck.

The assigned host receives a game-scoped admission. When it requires new
terms, the client shows the verified origin and the version published at
Central. Accept continues that assignment. Decline releases the reservation.
Long games renew their own admission while the original seat remains open.

On macOS the passive window tests selected by `cargo dev e2e ranked_`
exercise the public board against loopback data and drive the queue on the
Ranked page, opened from the native lobby's tile. The latter uses a synthetic account and queue replies
through an explicit development fixture, which also answers the AI players'
pieces: AI rows and the ladder's filter, the first search's sheet, the
countdown and People only, and a result against the house. The gateway integration test covers
the separate network path through Central and the assigned game host.

A match with two hosts goes on with one when the other stays away
(`central:docs/gateways/ranked.md` §"When one host stays away"). Its status is
`Playing` either way, so the worker asks Central who hosts whenever play begins
or goes on after a pause, and every 30 seconds while there is one
(`replication::Hosting`). With one, a notice at the table says what the sheet of
a single-host match says (`RankedSingleHost`). It is said once, and goes when
two hosts are back.

While Central has the match paused, both players read the same sentence whatever
the reason (`RankedVerifierHold`), and another one when the hosts disagree
(`RankedReviewHold`). Each says that the match ends unrated after five minutes:
the pause has that end in every case, and nobody's return moves it.

A choice that Central refuses with `Conflict` waits for the next status
(`net/replica.rs`). If only the generation was out of date and the match is
still at the head the choice answers, the same command is sent again under the
new one. Otherwise the choice is dropped and a fresh snapshot asks what there is
to ask.

It cannot be carried out twice. Central first checks the command's generation and
refuses an old one. Then, before anything else, it looks for the command's ID among
all commands of the match, whatever their generation: the same player, parent and
body get the receipt of the first attempt, certified or not, and anything else
under that ID is a conflict. So a certificate that comes between the
refusal and the next attempt changes nothing but the head. Nor can it answer
another question: it names the head the player saw it at, position and chain,
which is every input of the match up to there. The engines ask the same there,
whoever hosts, and Central takes a new command at its present head only.

## LAN party

People on one network play together without an account (`docs/lan-party.md` is
the contract; `crates/baylee-client/src/lobby/lan/` is the screen). It belongs
to offline play and ends with it: the party is a field of `Offline`, and
dropping it leaves or ends it. There is one party and, today, one table a host
opens by themselves; a guest sees every table of the party they came to.

**The sheet** (`lan/draw.rs`) is the only new surface. The paper on Play's step
opens it while offline (`home/lan.rs`), the account's menu does at every window
size, and in the waiting room the button in the head does. Without a party it
asks for a name and then either opens a party (its name, two to eight seats) or
connects to an address; the six digits are asked for once somebody answered.
Inside, the host reads the address and the code there, chooses the network,
lets nobody else in, makes a new code and sends people away; a guest takes a
seat. Every state of `baylee_party_client::Page` has its sentence in
`lan/words.rs`. There is no search for parties and no password of one's own.
Where Windows lets nobody in yet, the same sheet says before the press what Windows
will ask and why; *Allow* lets it ask, and the switch "Let others on my private networks
join my parties" on the settings' network page (`Row::LanGuests`, on Windows only) takes that
back. `POST /shell {"lan": "firewall, first time"}` shows any page of
`baylee_party_client::samples` on the sheet of an offline lobby.
Where a build opens none (`Lan::hosting`), the sheet says so instead of offering it.

**The room** is the waiting room every table has. `Offline::perform` hands the
room's requests to the party first (`lan/party.rs`), which turns them into its
`Ask`s and `Order`s and answers at once; what came of them is in its next page,
and `Party::advance` tells the lobby. The host's client opens the table, sits
down and opens it again after a game without being asked; everybody brings the
deck that is chosen in the lobby. A guest's client does so once, and only
where it asked for the chair itself. The room gives its host no word but
*Start*, so the host's client says they are ready once their deck is chosen. What was only true alone on this computer
(every other chair is the house's) asks `lan::alone` and no longer
`Lobby::offline`.

**While they play** the host is called to the sheet over the table
(`lan/at_table.rs`) when somebody has been away for six seconds, because no
clock runs at a LAN table, and when a newcomer may be somebody from before. It
stands there as the settings do (`LobbyState::sheet_over_table`), offers to let
the house play the chair to the end of the game, and goes by itself once
everybody is back. An update never restarts a client that is at a party.

`cargo dev e2e lan_party` walks a host and a guest on one machine.

## Booster draft

On a complete set with full-size packs the host can choose Sealed or
Chaos Draft when the gateway offers them. In Sealed each player opens six
boosters and goes straight to the deck builder. Two to eight can play.
With an odd number each player sits out once. In Chaos Draft, add three
different sets in order or leave the choice to the server. Everyone opens
one pack of the same set each round.

Booster draft on the Play page opens the door: the sets on the left, the
chosen set and the open pods on the right. On a narrow window or a phone a
set opens in a sheet. There, and in a window under 800 pixels high, the open
pods have a tab of their own.

*Complete sets* lists what the gateway's build deals with the boosters it was
sold in, newest first. *Baylee packs* deals from every card there is, or from
an unfinished set, which says how many cards are missing. *Cube* takes pasted
deck rows or a saved deck. Search by name or code, or narrow the list to a
decade. The newest set is chosen when the page opens. The chosen set shows up
to five of its cards, which a pointer, a press or Enter shows large, and says
what a pack holds, how many each player opens, which cards were replaced and
which are not built yet. A gateway built before the list offers its two sets,
Baylee packs and cubes, without the cards. One without
drafts (every release up to 0.4.4) is said to have none, and is asked again
when the page is opened again.

Choose two, four, six or eight seats and create the pod. A password typed
under the seats locks it: the list shows a lock beside its name, and Join asks
for the password. A wrong one is said in the question, which stays open. After
eight wrong ones in five minutes only an invite opens the pod.

The waiting pod shows its chairs; the host starts it whenever they like, and
the house fills the open ones. While a chair is open, everybody in the pod can
invite friends: *Invite a friend…* opens the list of friends, where *Invite to
my table* means the draft. The invite comes as one to a table does, as a notice
and in the list of friends, and opens a locked pod without its password if the
inviter set or typed that password in this run; otherwise it is asked for. A
gateway that does not say `doors` in `GET /lobby/draft` has neither passwords
nor invites, and the page shows neither.

Every card of the pack is on the page at once; a phone shows them in one row
that moves sideways. The head says which pack and pick it is, who gets the
pack next and how long there is. Choose a card, then take it with the button,
Enter, a double click or a second tap. Dragging a card onto the pool or the
compact Pool button chooses and takes it in one gesture. The picture goes
once to the last pick or the button, even if the answer is late. A pack that has
already moved on cancels the gesture. The own pool stands beside the pack,
or behind the Pool button where there is no room; a tap or Enter shows a card
of it large. The large picture of a card of the pack stands over the pool and
leaves the whole pack free. While a pick is on its way the button says so and the other
cards step back. When the time runs out the house picks, and the page says
which card it took. If the pack had moved on before a pick arrived, the page
says so and nothing is sent again by itself.

After the last pack the deck builder opens with the suggested deck. What is
not in the deck is the sideboard; the basic lands stand first and never run
out. Drag a pool card into the main deck or a deck card back to the pool
or Sideboard to move one copy. *Suggest lands* fills the deck up to 40 and can be undone for five
seconds. *Suggest* brings the suggested deck back and asks first if you
changed it. *Ready* asks once and is final. Changes stay while you look into
the library, close the page or start the client again. If the time runs out, a changed deck of at
least 40 cards is registered as it stands five seconds before, and the lobby
says so. This also happens with the page closed or in another game, as long as
the client runs and you stay signed in; the table of that game says nothing.
Otherwise the suggested deck is played. A deck the gateway refuses is named
with its reason, in the builder or in the lobby.

The rounds show the standings with every match, and one button for what comes
next: play, return to the running game, or wait. Equal results
share a place. A match nobody has been at for ten minutes is lost for
everybody missing, and the table says so. After a game the client comes back
here. At the end the drafted deck can be saved to your decks.

Leaving the page keeps the chair and the clock running: the lobby says that a
draft is running and leads back to it, and on the return it names what the
house picked meanwhile. While the connection is lost the pack stays on the
page, the clock runs on and nothing can be picked; after three failed tries a
button asks at once. Confirming Leave gives up the seat to a house drafter;
once the draft is over it only closes the table. A
gateway restart ends every draft, and the page says that it is gone. See
[draft lifetime and privacy](privacy.md) and [commands and
timeouts](protocol.md#booster-drafts).

## Tables and teams

The room's rules, by kind of game.
For each constructed row read **every format** as Standard, Pioneer, Modern,
Commander and Highlander. Each must still admit the submitted deck. The
five named formats are the ones checked by the [server matrix](dev/commands.md#playing-the-table-matrix).

| Kind | Chairs | Formats | Switch combinations |
| --- | --- | --- | --- |
| Duel | 2 | Every format | All eight |
| Free for all | 3–8 | Every format | All eight |
| Assigned teams | 2–8 | Every format | All eight |
| Two-Headed Giant | 4 | Every format | All eight |
| Star | 5 | Every format | All eight |
| Traitor | 4–8 | Every format | All eight |
| Hidden Teams | 2–8 | Every format | All eight |
| Emperor, wide range | 6 | Every format | All eight |
| Emperor, official range | 6 | Every format | Four without Planechase |
| Archenemy | 3 or 4 | Every format | All eight |
| Booster Draft | 2, 4, 6 or 8 | Limited | None on |
| Sealed | 2–8 | Limited | None on |

With **all eight**, choose any subset of Planechase, five extra basic
lands and one deck for all, including none or all three. One deck for all
copies the host's list into separate libraries. Official range requires
the rules draw policy for loops and checks the cards in play against its
supported inventory. Hidden team sizes must fill the table. Assigned
teams need at least two sides. Draft and Sealed count people in the pod.
They make their own two-seat games from the pools, with no room switches.

The limits come from `GameType::rules`, `validate_room` and
`validate_seats` in [game_type.rs](../crates/baylee-core/src/preset/game_type.rs)
and the [table switches](../crates/baylee-core/src/preset/modes.rs).

### Creating a table

The Create-table page (`lobby/play/create.rs`) asks four questions, each with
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

The page offers the types and the modes that the gateway in use names in
`GET /info` (`game_types`, `table_modes`, [protocol](protocol.md) §"Table
modes"), and offline what this build plays (`Hosts` in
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

### Teams

Two-Headed Giant seats two pairs, initially seats 1 and 2 against 3 and 4.
The host can reassign chairs in the waiting room. Start waits for two
teams of two. It starts at 30 shared life, or at 60 for Commander,
and keeps individual starting boards editable. Leaving 2HG restores solo
chairs. Assigning teams at any other table keeps individual turns and life.

Table discovery keeps its filters and exposes full rooms separately.
Scrolling a long list retains the viewport, scrollbar and any rows still
in view. Only the rows entering and leaving the 24-row window and its
spacers change. A different page, sort order or set of table IDs refreshes
the list before any join action can use the previous indices.

In the waiting room the host drags a portrait to a team, another member's
tile, the new team button or the solo button. A floating label names the
seat and destination. The source tile flashes in its new colour only once
the listing confirms the move. A tap on the portrait opens the same
assignment choices. A background refresh preserves the drag across a redraw.
A release during the refresh waits for the response and is cancelled if
the room, host, source seat or team assignments changed.

Before play the host can also drag an occupied place on the seat map or in
the seating list onto another place. The portrait comes along with the
player's name and the seat number. This uses the same assignment and lock
as the seating controls, including a swap when both places are occupied.
A changed seating revision cancels the move. The create form only sets up
the chairs. Players take places in the waiting room.

The gateway-agent picker appears on open seats only after the gateway
lists profiles available to this host, including temporarily unavailable
ones. Its header counts ready agents. Each row names the model and provider.
Unavailable rows show a lock, the reason and any expected return time in
local time. Their keyboard and pointer tooltip repeats the same explanation.
Refresh asks the gateway again and suspends orders until its answer.

On touch the room header explains the portrait and seat-map gestures. The
info symbol opens seat details and the host's grip also starts a team drag.
Tapping a team instead opens its roster, so the host can assign or remove
players without dragging. The details of a new table show spectator access,
numeric ranges and clock examples inline.
Table buttons use at least 60 canvas units and the close target uses 72,
giving 32.5 and 39 logical points respectively at 844 × 390 in landscape.
With five to eight seats the wide touch layout tightens vertical spacing.
On desktop touch the local AI's MCP pairing action remains in its seat
menu without taking up a separate row under the deck.

At an online casual table, a registered participant can select **MCP / API**
on an unoccupied chair to offer an agent from their own desktop. The host sees
the proposer's numbered seat and adapter on the target chair. Selecting that
badge opens **Accept** and **Decline**. The proposer can withdraw an offer.
Once accepted, the proposer selects the approved adapter from the same
badge and connects it locally. A paired MCP companion needs separate approval
of its local instance. Only the offering desktop uses its key or pairing
credential. The gateway issues a separate capability for the delegated seat.
The proposer supplies its deck. The host can reopen the seat to remove it.

The central team strip shows members to all participants. The host can
select a team's pencil, name it and press Enter or Save. Reset restores
the localised number. The same names appear in the seat map, player
details and starting board choices. An offline room owns its names in
memory. If an older gateway omits the team name book, the host sees a
local-only notice. Those names stay in the host's session while they own
that table. No rename request goes to the older gateway. The server
contract and revision checks are in [the protocol](protocol.md).

## Several decks for an AI

At a Same deck table the host chooses one list for all chairs. Everyone
at the table can read the cards in the rules panel before getting ready.
A changed list takes back everyone's ready. Each player keeps their own
sleeves and playmat and shuffles a separate copy.

Every chair of a room opens the same deck picker (`lobby/deck_picker`,
filled by `lobby/room/seat/picker.rs`). For the player's own chair a click
takes a deck of theirs. For a chair no person plays (the house AI, a
language model of this client, an MCP companion, a model the gateway runs,
or an open chair before it is given away) the host has two ways, one switch
at the top of the sheet:

- **One fixed deck**: a click gives the chair that deck.
- **Random from several**: a click takes a deck or puts it back, up to the
  number the server allows (12). The button at the foot gives the chair the
  set. "3 of 12 chosen" beside it lists only those.

The sheet closes once the table has the decks. If it refuses them, the sheet
stays open with the choice and says why.

The sheet offers the player's own decks, the house decks and the
preconstructed decks (`GET /decks/shared`), as tabs with counts. Search,
colours, sort, *Legal* and *Matching format* narrow all of them. A page has
twelve decks, because the server offers several hundred. A deck the table
does not take is shown off and says why: a blocked card, another format than
the table's, not legal in it, or the set is full. A mixed table, a freeform
one and a duel take any format. **Default deck** gives the chair back what
its AI plays by itself.

A chair with a set says "One of 4 decks" with up to three of their pictures.
A picture stands only where its painter fits beside it, else a plain card in
the deck's colours takes its place. Four chairs on a small desktop have room
for neither and say "4 decks" in words (`seat/deck.rs::SetFace`, chosen by the
laid-out width). The hint always lists the names. The button beside it is always
the other way: a pin for one fixed deck, or the dice for several. The dice
give the chair the decks this AI drew from last time at once, or open the
picker where there are none.

**The draw** is made by whoever starts the game: the gateway, or this
process for a local table (`offline/sets.rs`). It is even and never uses the
game's seed. Until the start everybody at the table, the host included,
knows the set and nothing more. The gateway's rematch draws again from the
same set (`docs/protocol.md` §"Several decks for an AI's chair").

**Remembered.** The client keeps each AI's last choice on this device
(`ai-decks.json`: deck ids only, by server and account; nothing before the
server has said whose session it is). A file that
does not read whole is put aside before the next choice writes it again, and
what reads of it is kept. The AIs are the six
house levels, each adapter of the language models, each model a gateway
runs, and MCP companions together. When one of them comes to a new table of
this player's, its chair gets those decks once (`aidecks::tend`). The chair
shows a bookmark and "Same decks as last time". It never happens to a chair
whose decks the host chose at this table, or that already has some. A deck
that is gone or that the table does not take is left out, and so is one of
the server's own that is illegal in its format. A sideboard the format has
none of does not count: the main deck plays as it stands, and the tile says
"Without sideboard". *Remember for this AI* in the
sheet switches it off and forgets that AI's decks. Only decks a table has
taken are kept. Remembered ones that a table's list refuses leave the chair
as it is, without a message, because nobody pressed for them.

**An older server** does not know the question and answers 404. The sheet
then says that this server takes one deck per AI and offers the player's own
decks only, without *Default deck*. If several are chosen, the client draws
one at once and the chair names it. The same happens when a server turns out
not to know sets only once one is sent. One deck is sent once: if the server
refuses it, the sheet says so. If the choice has decks of the server's own,
which such a server gives no AI, nothing is sent: the sheet says so and keeps
the player's own decks chosen.

The one-tap game against the house and ranked AIs have no such choice. An
administrator gives ranked AIs their decks on Central's website.

## Adventure

On desktop, Play offers [Adventure](adventure.md) after a gateway confirms
an online realm and a compatible protocol in `GET /world/status`. Guests and
account holders use their current session. Offline play, a pending table
seat and a ranked search keep the entry out of the way. A late discovery
reply belongs only to its original gateway and login. Where Play carries the
Daily and Weekly tasks, the Adventure tile stands below them (owner,
15.12.2026); `orders::PLAY` follows.

The Adventure button and its gateway shortcut carry a **Pre-alpha** badge.
When the realm is available, the caption describes the early prototype
and its party size. Connection checks and retries retain their own messages.

When launched by a local `--world` stack, the desktop debug client's
gateway picker offers the matching loopback address above the list.
Adding it uses the usual probe, and entering it is a separate choice.
On that gateway, Play shows when the world check is in progress. A
failed check offers a retry. Checks start at least two seconds apart,
and only a compatible online reply enables entry.
At a different gateway without confirmed Adventure support, a Central
player can use the illustrated **Switch gateway** shortcut to reopen the
picker. It cannot start a world session.

The client uses the gateway's bearer header for both discovery and
`/world/ws`. It keeps the world connection during a duel or while watching.
`NetworkHost` takes a private seat when playing. To watch, it uses the
current login to buy a single-use ticket for the read-only gallery. Stop
watching or closing a finished table returns to the latest world projection.
If the hero receives a seat while watching, the gallery closes and their own
table opens. The realm sends any changes to the character after playing.

On interruption the client discards queued actions and waits for a new
projection before accepting further input. Retries start after one second
and back off to sixteen seconds. If an encounter was assigned but its seat
never arrived, returning to the lobby asks the gateway for resumable seats.
Signing out or changing gateway drops the connection and clears the visit.

The connection screen distinguishes a rejected session, denied access,
incompatible versions, too many connections and an unavailable world.
For registered Central players an HTTP 401 on the socket upgrade requests
an early bearer renewal at most once every fifteen seconds. Guests keep
the normal retry schedule. Server error bodies are never shown.

Adventure chat follows the [world protocol](protocol.md#adventure-relay).
The gateway enforces local blocks. For Central, the client waits for the
contact list and checks public tags against blocks and ignores. Guest
sessions can chat on a gateway with social features enabled. The personal
log is derived from snapshots and notices, without a separate chat socket.

For diagnosis, the desktop log records local connection failure categories
and retry delays. A development client with `dev-control` also exposes its
current phase and visible interaction targets under `/state.adventure`.

## The Advent calendar

Signed-in players enter the calendar from the Play tab. Central selects the
campaign and supplies its clock. Its 24 doors stay in the same positions on
the tavern illustration. Every day opens another puzzle. Released doors
stay playable through 6 January. The button glows while a released door
still needs attention. Reduced motion keeps the light still. Each available
door has a keyboard stop and an accessible label with its number and state.
The button stands in the lobby from the first frame and never redraws a
frame late (owner, 02.12.2026: no flicker, no jump): the client keeps the
season Central last named (two Unix times in the cache's `advent-season`)
and, while it runs, shows the button on that until Central answers; a
click in that moment opens the calendar as soon as the answer is in. An
ended season or Central's "no calendar" forgets it.

A door opens its puzzle on the festive 3D table (`advent_duel.rs`): a real
engine match from the door's preset in `baylee-advent` (the catalogue as
data; the renderer never links the game host for it), played on the local
host so a restart takes under a second. The player can reveal two hints and
restart. At victory the client takes the player's accepted inputs from
the completed local record for the exact puzzle preset. This leaves out
refused clicks and the house's answers. It keeps priority holds and ability
yields because these can make the engine pass for the seat. A host without
a complete record uses the in-memory event trace. The client never credits
a door itself. A win sends
that trace to the selected gateway (`POST /v1/advent/complete`), which
replays it on the same engine; only the official gateway then has Central
record the door and write its reward to the account inventory in one
transaction. The finish sheet says which link answered: the reward; already
collected; "only the official gateway credits doors" (no gateway session, a
third-party host, 403/404); "couldn't credit it just now" (network, 401,
429, 5xx), with a Send again button that sends the kept trace once more;
"this door isn't open" (Central's 409); or no win in the replay (400 or
`verified: false`). The puzzles' boards and hints ship with the client; no
solution does (the witnesses live in the crate's tests). Earned artwork
stays in the collection after the event closes. The client fetches the
campaign illustration and earned designs through authorized Central
requests and keeps decoded images in memory only.

On native clients, signed-in accounts reuse the encoded artwork of earned
sleeves and playmats and the event designs visible at their tables. The
[cosmetics cache](../crates/baylee-client/src/lobby/advent_table/way/cache.rs)
seals these bytes per account under `cosmetics/` in the user's cache. The
files survive restarts and client upgrades without an expiry date. Guests,
a page and the seasonal campaign illustration use memory only.

On a new load the image worker checks the file's authentication, length,
SHA-256 digest and image dimensions. Central still checks the requested
inventory item or ranked match slot. At an ordinary table the home gateway
checks the current seat and equipped slot. Each home gateway has its own
cache namespace. A confirmed digest saves the image transfer. An absent
or damaged entry triggers a normal authorized download, and a denied or
failed check reveals no image. A failed disk write leaves the current
preview usable. Leaving a table still releases its textures.

A sleeve or playmat may carry one AVIF (`BAV1`) or HEVC (`BHVC`) loop
after its static WebP picture. The same authorization and digest cover
the complete file. [The download choice](client.md#animated-event-sleeves-and-playmats)
uses a local hardware test before requesting any image data. A second
format stays on Central. On desktop, deck banners, gallery thumbnails,
reward sheets, shader previews, card backs and playmats share one animated
texture for identical verified artwork. All six tiles on the open collection
page request their own authorized images and hold them across redraws.
Leaving the collection restores the ordinary four-item inventory cache.
The calendar backdrop supports the same loop in its own seasonal scope.
The [player](../crates/baylee-client/src/lobby/advent/assets/motion.rs)
prioritizes the largest visible previews and equipped table surfaces.
Up to sixteen streams share a budget of 17 million source pixels, 5.2 million
uploaded pixels per render and 64 MiB for retained encoded files. The first
upload slot rotates each frame. When the visible
designs exceed that budget, one priority slot rotates every two seconds
so small previews also get a turn. Each stream has
one frame ready ahead of the display. The client never decodes an entire
loop into memory or makes a second request for the animation.

The [desktop helper](../crates/baylee-client/src/cosmetic_frames.rs)
isolates media decoding in a child process. An invalid sequence or a failed
helper leaves the poster on screen. The poster also stands when the
window is hidden, the application suspends, the image leaves view,
or the player chooses reduced motion. Automatic quality settings and low
ambient effects leave these loops running. Mobile uses the poster.

The collection and calendar use the same reward sheet. A
`reward::ShowReward` event names an inventory item and works independently
of a season. The sheet reserves space while the preview loads. Applying
a sleeve or playmat opens the shared deck picker and asks for confirmation
on the selected private deck. Browsing the collection changes no deck.

Baylee's paw appears in relief beside the reward title. The metal and
stone reflect the item's recorded finish, which the sheet also names in
text. The `reward::crest::Crest` component draws into a square of its own.
Copies of the same item share one turn and glint even if the sheet is
rebuilt as artwork arrives. Once the crest settles, its material stays
unchanged.

The Advent result keeps its own reward sheet. At ordinary tables a
personal or team win reveals a crown, a loss a split shield. A brief
light rises or falls behind the verdict and fades away. Spectators,
draws and interrupted games skip this cue. Both the crest and the result
follow the player's animation speed. Reduced motion or low effects show
the finished ornament immediately and omit the moving light.

### Personal gifts

A sleeve or playmat Central grants one account (`Source::Personal`) opens by
itself in the reward viewer after sign-in, one gift at a time
(`lobby/advent/personal.rs`), and is labelled as a personal gift wherever its
origin is shown. Like the whole collection it exists in the native client
only. Access comes from the session's inventory alone, and the picture is
fetched through that account like any owned item.

The picture is fetched first, and the viewer opens on it once the lobby is
idle: a hub screen (Play, Decks, Replays) with no sheet, menu, caret in a
field, chat, report form, sign-in flight or cover. This reads the shell's own
stack (`shortcuts::write_stack`), so whatever holds the shell's keys also holds
a gift back. The next gift waits until the viewer is closed. A picture that
cannot be fetched never opens an empty viewer; it is asked for again when a
newer media catalog arrives and at the next sign-in.

A gift counts as shown once it stood in the viewer with its picture, also when
the player opened it from the collection. This device then keeps one line for
the pair of account and gift in `seen-gifts.json` beside the settings
(`settings::store`): a SHA-256 digest that names neither of them and grants
nothing. Another account on the same device sees its own gifts, even one with
the same artwork. A record that cannot be read or written shows a gift again
rather than hiding it.

## Tower Echoes run client

`baylee-client-core::echoes` is the new renderer-free state machine for the
separate global Tower service. It permits one account-worker operation at a time,
keeps an ambiguous mutation's exact request identity and applies no optimistic
gold, offers or progression. Read/navigation never opens a game. Only explicit
Reserve/Play/Retry can request a seat. A confirmed reservation whose subsequent
gateway admission fails resumes without another opponent reservation.

Historical retry receipts resolve uncertainty without replacing a newer displayed
revision. A read alone cannot identify which uncertain mutation committed. Old
worker responses are ignored; the native adapter must additionally discard the
account-scoped mailbox and connection on sign-out. Quarantine cannot become a
defeat or open the shop. The account SDK provides the confirmed gateway handover.
The selected run's immutable catalog can be read separately after enrollment
closes; fetching that catalog does not make the cohort available for a new run.
The native `lobby::echoes` adapter uses the existing serial account worker and a
private cached Tower connection, renewed before its five-minute expiry. Account
changes discard both the mailbox and the connection. A committed reservation's
response remains acknowledged even if seat admission subsequently fails. Only
the separate approved gateway handover reaches the table; opening a panel or
refreshing never reserves an opponent. Returning from a Tower duel rereads the
run and waits for the verifier; it never invents an outcome or awards gold.
The ordinary authenticated seat-recovery route also carries a separate `tower`
expedition marker. The client restores it after its gateway epoch check, so a
restarted client does not offer a multiplayer rematch or return to a Central task.
If technical recovery has replaced the game identity, the old game's seat cannot
be reclaimed; the saved expedition's explicit Resume follows its fresh authority
location instead.

After gateway selection, the authenticated Lobby of panels places Ranked, Tower, Daily
and Weekly beside the table list as two rows of two equal tiles (Ranked beside
the Tower, the Daily beside the Weekly; one column on a phone), the Tower
only where the account's Central delegates one: the client asks once per
account, on the account worker, for a Tower grant (`echoes::native::reach`),
and a Central without a Tower answers `Unavailable` (owner, 27.11.2026: Tower
Echoes is not live for the open beta; a tile that opened onto an error must not
stand). Until it is known there is no tile, no Tower collection in the account
menu and Ranked takes its row alone; a yes keeps its connection for the first
visit. The lane reads the same for a guest and an account, who only has more in
it: finding or opening a table first, then a season's plaque, Ranked (beside it
the Tower), the Daily and the Weekly, the Adventure, and last Booster draft as
a small entry (`play/activities/tests.rs`). [Planechase](planechase.md) has no
entry: it is a mode of a table (owner, 23.12.2026). In a window too narrow for the tables beside the lane they stand over it, and the
row that finds and opens a table is the head of their list. Tab walks the page
as it is read in either case (`orders::PLAY`, `orders::PLAY_TABLES_FIRST`,
`lobby/tests/play_lane.rs`). Offline the start of a game takes the first
place. The Daily and
the Weekly counting down what is left of their task under its name. There is no
Tasks navigation tab. Each new Echoes run chooses one of five 39+1 Commander
starters and enters its own shop. The current shop displays six equipment
slots, private supplies, a duplicate-capable icon shelf and paginated reserves.
A purchase automatically combines three identical items across equipment and
reserves, preserving the first equipped slot. The shelf can be frozen across
rerolls and round transitions; purchased positions refill. Run-owned card
claims precede each return to the shop.

Purchases, equipment changes, rerolls and ordinary automatic fusion execute
their explicit control directly; enrollment, Mythic upgrades, retirement and
echo withdrawal retain confirmation. Confirmation is bound to the displayed run
revision; the pure domain validators determine which choices are available. Deck edits
stay local until saved, and an unsaved deck cannot enter a duel. A read of the
same revision retains that draft; a different confirmed revision invalidates old
choices. German/English phrases, icons, UTC creation timestamps and semantic
keyboard focus accompany these controls. Catalogs and owned inventory are bounded
and validated before the renderer receives them.
The retained header follows the visible body's keyboard order: Play for the
activity tiles, Challenges for Daily/Weekly, Echoes for Tower. Tower opens with
Back focused; its confirmations start on Cancel and trap Tab until dismissed.
The brand remains the last stop in the Tower page rather than selecting a second
competing page order.

The duel drawer reuses the shop's item art, rarity frames and localized rules.
Shift+I opens its modal keyboard focus order. It shows both players' public
equipment but only the local player's potion stock. Activating an item opens the
ordinary ability chooser; auxiliary run sources anchor that chooser without
pretending to be battlefield cards. Account-scoped permanent medals are read
directly from Central, independently of Tower service availability. Only confirmed
counts establish earned tiers; unavailable counts stay unknown, and refresh
failures preserve the last confirmed projection. A departed session loses its
collection and mailbox. Three original medal motifs share the bounded procedural
cache and offer explicitly labelled previews of all five tiers.

The overview's Leaderboard opens the exact selected run/publication cohort,
with separate all-player-echo and house-opponent tabs. It presents a bounded
top 25, shared ranks, and the owner's best even outside that podium. Personal
bests default to private. Publishing requires an explicit explanation and
confirmation; hiding is immediate after the authority acknowledges it. The
client retains the same privacy revision across ambiguous retries and never
predicts scores, rank or publication success. Cohort/lane switches reset scroll
and have distinct keyboard stops. Display names are confirmed Central public
identities, not names supplied by the player client. See the operator guide for
retention and cross-service deletion limits.

Native rendered passes and real shop/duel/reward interactions are recorded in
`docs/proposals/tower-run-redesign.md`; headless tests alone do not establish
visual acceptance or gameplay balance.

## Global Daily and Weekly challenges

The native Lobby is the home directly after Central sign-in. After gateway
selection, equal Daily/Weekly tiles lead to task details, with the permanent
collection and archive accessible within that view. Both read the
shared calendar, archive, task rules, personal
progress, three independent rankings and permanent badges from the account's
existing worker. No gateway owns this state. Public leaderboard listing defaults
to off; revealing either hint requires confirmation before Central permanently
marks the task assisted. Abandonment also requires confirmation. Escape cancels
the confirmation. All controls use the shell kit and English/German Fluent words.
Its registered Tab order reaches task/ranking composites with arrow keys and
activates controls with Enter/Space. Confirmation traps Tab on Cancel/Confirm.

Both pages stand on the shell kit's panels (`challenges/draw/layout.rs`: a
section is `surfaces::panel`, a block inside it an inset on the control ground,
a group has a small-capitals caption, body copy is body size, a number stands
in a stat cell). The calendar reads, in order: the page's head with Refresh; an
attempt left open on a task that is no current card; the Daily and the Weekly
as two equal cards (landscape, kind, name, tactician goal, closing time and
what is left of it, one primary, gold when an attempt of it is open); the two
expeditions as two equal cards behind them (secondary, gold only for a run
begun); the permanent badges; the archive as one list. A narrow window stacks
each pair. State lines (first read, failure, pending result, no task) stand on
mist plates, never bare on the painting, and a minute's re-read shows none.

A task's page leads with Back. Its card reads as a player decides: landscape,
kind and state, name, instructions, what it asks as three equal tiles (the
tactician's turn, the active minutes, and what is left of its time, rewritten
once a minute and never by a rebuild) over the opening and closing times,
"Your progress" as three stat cells, each behind its glyph, with the
completion under them, then Play (or gold Resume) with Hint beside it and
Abandon at the row's far end, the confirmation or a seen hint directly under
them, the listing as one line with its switch and the consent under it, and
the supplied deck and the scoring rules as two equal folds at the foot. The
rankings stand beside it, each half the width (under it below the Wide frame),
as one table: the three boards as one segmented control, then rank (the first
three behind gold, silver and bronze medals, as on the ranked ladder), player,
turns, failures, active time, the numbers right-aligned under their column's
name, a long name cut at its cell, the player's own row tinted. Beside the
card the table scrolls in a room of its own (`List::Standings`: seven rows at
the least, as tall as the card beside it) with a slim bar, and its foot always
holds the pager: Previous on the left, "Places 1–30" in the middle, Next on
the right. Thirty rows, nine or none therefore leave the page as tall. With no
score yet the shell kit's empty state stands in its middle. The Tab order
follows that reading order. Choosing a badge shows its five tiers, exact
requirements and earned status. Five
original procedural motifs gain bezels, laurels, gems and crowns through Bronze
→ Obsidian. Together with three retained Tower motifs and three current Echoes
motifs, sixty-six shared material slots bound the cache. Motion reads the GPU
clock, respects reduced motion and ambient-effects settings, and does not
rebuild the UI or upload uniforms on idle frames. Motion reduction remains
adjustable before gateway admission, stored locally by the existing preferences
store. Opaque reading surfaces and scrolling over both controls and empty space
support the minimum desktop and enlarged text.

The pages hold still (owner, 04.12.2026: no flicker, no jump), and each of
these is a rule for a change to them:

- **The page keeps its width and its place.** The scrolling body holds the
  bar's room on both sides (`band_stable`, the same gutter as padding on the
  left), so the page is centred and as wide whether it runs over or not, and
  it starts at the top instead of in the window's middle. `Scrolled::bar`
  remembers per list whether the bar stood (`scrollbars::remember_bars`), and
  the bar of the tree a rebuild draws starts that way (`BarWasUp`): started
  hidden, it went out at every press and came back a frame later.
- **A task's page stands at once.** `State::select` takes the task from the
  calendar's copy, so its page is drawn whole on the press; while the answer
  is out the three progress cells hold a dash (`State::awaiting_personal`),
  the status line holds its height and the rankings show a skeleton. The
  answer fills in and moves nothing. Only a task the calendar never listed (a
  link) waits for Central behind the loading line.
- **Another board or page keeps the rows that stand** (`State::stale`), dimmed
  under the tab already chosen, until its own arrive; an answer that never
  comes leaves the table empty instead of under another board's scores.
- **A wait refuses the press and leaves the look.** While a blocking request
  is out every control of the page carries `controls::Disabled` and is drawn
  as it was (`draw::Held::Quietly`); only after `native::SLOW_SECS` (0.6 s,
  `State::slow`) are they drawn off with the reason as their tooltip. Greyed
  at once, every button went out and came back at every press.
- **The listing switch answers its press at once** and returns when Central
  never confirmed it (`Work::listing`). It slides for a press only: another
  task's page and the answer that first says how a task is listed stand at
  their place (`challenges::stand_the_switch`).
- **The minute's re-read of a standing task page is taken in unseen**
  (`native::tick` through `bypass_change_detection`), and the page is drawn
  again only if what it shows has changed (`State::sight`).

Before gateway selection, Connection opens the picker. Once connected, the
header shows the gateway's name, players online, waiting tables and running
games. Narrow screens retain the player count. The live listing and the
signed-in stats fallback update the numbers in place. A dash means no answer
yet. The popover begins with the gateway's small card
(§"The choice of the gateway") and separates those gateway totals from public
seats, open tables and games the player can watch on the current list page. It
also shows the gateway address and both version numbers (the whole builds are
their tooltip), and the account's other gateways as small cards. A disconnected
gateway offers Retry; while the open popover says so, no toast repeats it.
The native client keeps the feed alive across lobby screens, including the
deck editor. Without an initial snapshot it requests statistics after two
seconds, then at ten-second intervals while the feed is unavailable. A live
snapshot supersedes outstanding HTTP requests. Losing the connection or
returning from a duel invalidates the old totals. On native builds a silent
socket is dropped after 45 seconds. The browser does not expose ping frames.
After a quiet period the gateway sends the first change immediately and
coalesces further changes for at most a second before transmission. Network
latency and detection of a dropped connection still affect what is shown.
Multiplayer leads to the existing table browser and asks for gateway selection
when one is needed.

Play reserves with a retained UUIDv7, then re-reads the owned attempt and admits
the player at the official host Central names. An ambiguous reply retries that
identity; a known active attempt resumes without another reservation. The game
uses the ordinary network seat and existing choice interface. Its end screen
returns to Challenges and offers no unaccounted rematch. While the durable result
is pending, the view explains that progress is awaiting confirmation.
Ordinary authenticated seat grants also carry an optional public task identity.
The native client accepts it only with the current gateway response epoch and
binds it to that exact game, so update restarts and normal seat recovery retain
the challenge end screen and result refresh. Unmarked ordinary grants clear the
old context; old gateways may omit the field. It confers no scoring authority.

The catalogue refreshes on a visit and every minute while shown, or every ten
seconds with an active attempt. Responses are scoped to the exact Central worker:
sign-out or another account discards private state and the old response mailbox.
Idle frames retain the UI tree. A `baylee://challenge/<32 lowercase UUIDv7 hex>`
link opens details only; it never begins a game or reveals a hint.
Links wait while a challenge request or confirmation is outstanding.

For a look at the pages without a Central, the passive rendering harness's
fixture session (`BAYLEE_E2E_RANKED_FIXTURE=1`, `POST /shell
{"ranked_lobby":true}`) also answers these pages' own requests
(`challenges/visual_fixture.rs`: a calendar with an archive, rankings of
forty-two, nine and no rows, the account's progress, its badges, a hint and
the listing switch) after `BAYLEE_E2E_CHALLENGES_LATENCY_MS` (150 ms unless
set): what a page does between a press and its answer is what it is for. It
seats nobody. `POST /shell {"hosted_room":true}` after it does: the
fixture's account then hosts a waiting room with one guest and two open
chairs (`ranked/visual_fixture.rs`, `host_room`), which is the room page and
a chair's sheet (`Room(OpenChair(0, 2))`) with no gateway behind them.
`{"hosted_room":"eight"}` instead gives eight long names, long deck titles
and two teams. `{"hosted_room":"filling"}` is a Two-Headed Giant table with
Planechase and five lands, three of its four chairs taken. Without a local Central endpoint these rooms show synthetic
public ranks to exercise the avatar frames, podium and division art.

The isolated native check is `cargo dev central client --monitor 1 --challenges`.
Build the dev-control client and the `challenge` publisher first. It runs the real
publisher twice against its owned PostgreSQL/Central fixture, checking that retry
publishes nothing twice. `--hold-seconds 3600` keeps that signed-in client available
for blind play; the printed `finish` marker ends the hold early. The Rust owner
always stops its client and backend and verifies the listeners closed. Private
proof files remain in the run's restricted evidence directory and must not be
read during a blind difficulty check. Monitor selection follows the current
workstation's dedicated-display requirement.

## Administration

The gateway pill in the header is the same for everybody. For somebody who
administers this gateway a press opens a page over the lobby instead of the
popover (`lobby/manage/`, owner, 22.12.2026). Whether they do is Central's
answer: once per sign-in and gateway the account's worker asks for an `admin`
gateway token (`Account::administers`), and only then is there a page. What it
asks and what the gateway allows is `docs/protocol.md` §"Administration from the
client"; the page hides and shows, the gateway decides.

- **The head** says which gateway it is about, as what one looks (as an
  administrator of Baylee Central, or of this gateway) and how old the oldest
  answer on the page is.
- **The list at the side** holds the sections, first the gateway's, then Baylee
  Central's, and of both only what the account may see. A gateway older than a
  section (`404`) has no such section; where only a part of one is missing, that
  part stays away. Nothing is ever a zero that was not counted.
- **The gateway's**: overview, tables, finished games, players, cards (blocks
  and how complete the sets are), cards in play, statistics, balance, play
  times, connections, AI, notices, server, services and updates, database and
  backups, log and errors, limits and switches, audit log.
  **Central's**: overview, ladder,
  matches, accounts, AI players, bug reports, Daily, Weekly and Tower, chat,
  gateways, history.
- **Six groups lie over the sections**, the same six places for a gateway and for
  Central (`section::Group`): today, play, people, cards (Central: AI players),
  the server (Central: network) and history. The list draws three small headings of
  them on either side (`Group::heading`): play with the cards, people, and the
  server with what was ordered there; the page one comes to first stands over them.
  In a window lower than 500 points the list is its icons alone, with a line where
  a heading would be and the name in a tooltip, and the page says its own name.
- **One period for the page**: 7, 30 or 90 days, or a year; for what the machine
  measures the last hour, six or twenty-four, and 7 or 90 days at a gateway that
  says it keeps them. It stays when the section changes.
- **The front page** answers three questions before it shows a number: whether the
  gateway is well (one light, one sentence), what wants somebody (each with since
  when and the one press that leads there), and what happened since the reader was
  last here. Then the day in six figures, each against the same hour yesterday,
  and two charts. When they were here last is this device's own note
  (`ClientSettings::manage_visits`); whoever looks again within the hour is on the
  same visit. A gateway from before `GET /manage/today` has the page of 0.5.4.
- **The log's page** has two parts: what went wrong, added up by its kind, and the
  log itself, which the gateway searches. A kind of error leads to its lines. New
  lines come by themselves every ten seconds, except while somebody reads further
  back or looks at one line.
- **The server's page** begins with the machine right now (cores, and what is full
  against its limit), then what the gateway carries, then the charts, each with
  the day and the week before as thin lines, then the engines with their games. A
  gateway from before `GET /manage/machine` has the page of 0.5.4.

What the page says is `baylee_client_core::manage::desk`, without a pixel: each
section is a `Sheet` of tiles, charts, tables, facts and notes in words, and,
for how a server is, a status, what wants somebody, a timeline, gauges with their
limit and the cores of a machine; a press is an `Act`. A chart may hold the
period before (`Plot::before`) and a limit (`Plot::limit`). The client draws the sheet and knows none of the sections.

- **Tiles** have one height and one grid. Each says the change against the
  period before; with nothing to compare there is no arrow, and a tile that
  only grew is not green: only what is better or worse has a colour, beside its
  arrow.
- **Charts** are one component (`lobby/manage/plot.rs`) for lines and bars. A
  chart has one measure and one axis; its series keep their colour when others
  go; a pointer or the arrow keys show the time and every value there; labels
  that would touch are left out by whole steps, and a day of several places is
  named once. The time before stands behind as thinner and fainter lines of the
  same colours, and what a notice comes from as a broken line, where that lies
  within what is measured. Every chart is also a table.
- **Tables** sort by a press on the head, search, turn pages and are copied as
  text, tab separated (`manage::sums::tab_separated`). A narrow page drops the
  columns that say least and shows them in the row's own page. A list longer
  than the gateway sends says how many there are in all. A code a server sends
  is said in words; pointing at them shows the code.
- **Orders**: everything that ends or changes something asks once, in a
  question that names what it does and to whom; what is typed there (a reason,
  a notice, a line to the table) goes to players and says so. The answer stands
  at the foot of the page. An order whose answer never came is not sent again:
  the page says that it does not know and reads the list anew. *Watch unseen*
  follows a game; where the gateway's operator switched that off
  (`BAYLEE_ADMIN_WATCH=off`) no row offers it and the page says so. A game that
  cannot be followed or ended says why.
- **Limits and switches** (`pages/settings.rs`) shows what is set at the gateway,
  the usual value beside it, who set it and when, and changes one thing at a time:
  a number is typed and is taken only within its bounds. What the operator's
  variable decides says so and cannot be pressed. A maintenance is planned here:
  its question says how many games go on or are ended before it is ordered, and
  games going on is what is chosen until somebody chooses the other. The questions
  of all orders about the gateway itself are in `desk/own.rs`.
- **Services and updates** (`pages/services.rs`) shows the version that runs, what
  becomes of a newer one (and which one it passes over, where one is held back), the
  version before, the gateway's parts, the card table and the builds of the engines.
  A part that is missing says in plain words what that means, then the setting that
  mends it, where one is right for everybody, with a button that copies it (`set` in
  `GET /manage/server`). A version is looked for,
  installed, held back or left for the one before, and the gateway or its agent is
  restarted; only what is possible as things are has a button, and what waits for
  games is said and can be called off where it is a way back. Before anybody goes
  back the question says from which version to which, that the database stays, that
  updates pass over the newer one until an administrator installs it or a newer
  one is out, and how many games it waits for. A version that is held back is a
  notice on the front page for as long as it is (`update_held`). Why the last such
  order was refused stands on the page for a day, in the reader's language. Where
  nobody takes these orders (`hands` in `GET /manage/server`) the buttons are not
  there and one sentence says why. A backup is started on the page of the database,
  which also says that one is being made, how one is set up where there is none, and
  that nothing is known yet while the server's helper has not looked. How long the
  database usually takes and how long at worst are two charts, each on its own scale.
- **What Central's administrators order there** (`desk/central_orders.rs`,
  0.5.5) stands where its subject does: an account's page signs it out everywhere,
  excludes it from ranked matches for 1 day to a year with a reason its player
  reads, and lets it in again; an AI player's page sets its games a day; the list
  of gateways takes ranked matches away from one and says beforehand how many run
  there and how many of them end without a rating. Its *Seasons* (`pages/seasons.rs`)
  are read only: the ladder's seasons, the calendar of the tasks and the Tower, and
  until when there is a Daily and a Weekly without a gap, amber under seven days and
  red without one for today. A Central from before them does not say whether an
  account is excluded, nor how many games it would allow: the buttons stay and say
  that this Baylee Central cannot do it yet, and the seasons leave the list.
- **The audit log of a gateway** (`pages/audit.rs`) lists what was ordered there,
  from the client and at the console, in words; a word a newer gateway sends is
  shown as it came. An order about a player leads to their page.
- **What the operator leaves out** (`BAYLEE_ADMIN_ORDERS`) stands there and cannot
  be pressed, and says why; one place does that for every page
  (`pages::keep_within`). An order about the gateway itself is Central's own word
  for it (`Order::Own`) with its value, and nothing goes beside its token. For one
  that changes which programs run there, a limit or a switch, or that ends games,
  Central may want the password first: the question then says so and stays. So it
  may for signing out or keeping out of ranked another administrator.
- **Not from the client**: giving or taking an administrator's right, resetting
  a sign-in, tokens and keys, deleting for good, registration, tags. Central's
  website does these.
- **States**: loading, empty, refused and old are drawn. Without a new answer
  the page keeps what it had and says what went wrong and how old that is: the
  gateway did not answer, it could not count, or it still counts and the page
  asks again by itself. Only
  a refused session (`401`) is a right that ended: then everything read under
  it is gone from the page.

A page names what it wants to know while it is said (`desk/wanted.rs`), so
nothing is asked that nobody looks at. Tables, people and the machine are read
every five seconds, the counts every thirty, sums every five minutes, each a
question of the worker's own threads, never of a frame, and none while the page
is closed. The worker has five queues (`lobby/manage/worker.rs`): orders and
tickets, what is of this moment (tables, people, the machine), what else the
gateway answers at once, sums over a period, and Central. So a sum over a year
holds up neither a table nor an order, and a Central that does not answer holds
up nothing of the gateway's. All of them use one session, which is renewed once,
whoever finds it old. A question that a server from before it does not know is
asked again after ten minutes, whichever way the server says so; the decks of a
game that is still played after one. A part that says the same stays the entity it was: nothing flickers,
the wheel keeps its place and a button keeps its focus. The page is measured in
the lobby's canvas (`hud::scale::desktop_space`), not in the window; on a small
window its words are the largest step, because the canvas is drawn smaller.

`/seed {"manage":40,"manage_tab":"statistics"}` stands the page over made-up
answers (`lobby/manage/seed.rs`): the section's key, and after it `part1` to
`part3`, `open`, `found`, `ask`, `loading`, `refused`, `old`, `older`, `gateway`,
`unwatched` or `ended`. The layout tests draw every section, part, detail and
question of it in four sizes and hold them against overlaps and cut words.

Following a game hands the table a ticket the page has bought already, so a
refusal is said on the page; every later dial asks for a new one, and with it
for the right (`manage::followed`). The table joins no table chat and tells
Central no table. Leaving it returns to the page.

**What the followed table shows** (owner, 25.12.2026) is a spectator's table and,
over it, what only an administrator is sent (`docs/protocol.md` §"What the
administrator sees"):

- **Every hand, face up**, in the room under the shelf where a player's own hand
  stands and a spectator's table keeps folded (`hud/administrator.rs`): a place
  for each seat, in one row or two (`administrator::Dock`), from two seats to
  eight. Over each stand the seat's colour and name, how long the game has been
  waiting for it, and a button for its library and its sideboard. On a phone the
  tab on the shelf opens them.
- **A library** opens in the zone dialog in its order from the top, with the
  browser's search and each card's place (`#12`), from that button, from the pile
  on the table and from the browser's tabs. *All* lists no library: it is a
  hundred cards nobody asked for.
- **What lies face down** shows its face in the preview, marked "Face-down". On
  the table it stays the blank everybody sees.
- **The mark** at the top says "Administrator's view", with the switch *As a
  spectator sees it* (`I`). It is this client's own and nobody is told; with it
  thrown, nothing hidden is drawn anywhere.
- **Who plays, and what they wear** (owner, 28.12.2026), as the players see it:
  names, both ratings with their ranks and frames, portraits and avatars, sleeves
  and playmats, and a ranked match's own backdrop. In a ranked game the two names,
  ratings and decks come from Central, asked once for the followed game
  (`lobby/manage/watched.rs`); at any other table the names are the table's own
  and the ratings those of the public profiles, so a player whose profile is
  private has none there. Sleeves and playmats are read with the administrator's
  session (`advent_table::HomeSeat::followed`), those of a ranked match from
  Central. The switch takes all of it away with the hidden cards
  (`Duel::sees_as_administrator`).
- Where the gateway's operator has not switched the hidden cards on
  (`BAYLEE_ADMIN_WATCH_EVERYTHING`), and for a game that cannot send them (it
  began before the update), none are shown, and a line beside the mark says which
  of the two it is. Names, ranks and looks stand there all the same, and there is
  no switch.

The hidden cards never enter `Duel::view`; what draws one asks
`Duel::hidden_card`. A picture of one is fetched when it is looked at and not
ahead of time. A bug report written while they stand there takes no picture of
the window.

Whoever sat at a table an administrator closed is back in the lobby with a
passing line: which table, and the reason (`Lobby::hear_of_the_closed`,
`docs/protocol.md` §"A table an administrator closed").

The page is not in the browser yet: the gateway refuses anything a web page
sends there. The browser shows the popover.

### Names, decks and what stays out

Everything the page shows carries `Name#Tag` (owner, 28.12.2026):

- **Ranked chairs** are named by Central. The page asks for the ranked games it
  shows (`desk/seated.rs`, `AtCentral::Seated`), once each, where the account is
  an administrator of Central, and puts the name, the rating and the rank in: on
  the tables, on a table's page with each player's deck, among the players here,
  in the finished games and on a person's page. A Central from before the
  question leaves the pseudonym "Ranked player" and no error. Below the list
  stands why there are no names (`Cx::why_nameless`): to who administers the
  gateway alone, and where Central's operator has not switched them on
  (`switched_off`, Central's `admin_ranked_players`, off by default). Such a
  Central is asked for no other ranked game in the next ten minutes, neither by
  the page (`desk/wanted.rs`) nor by a table that is followed
  (`lobby/manage/watched.rs`), and never for the looks of a match: the client
  knows a match by the id that comes with the names. Each refusal would count
  against the address the administrator plays from.
- **AI chairs** say which level of the house AI or which model sat there, once
  the game's record is added up.
- **A finished game** opens (`Detail::Game`): how it ended, who sat there with
  which colours and commander, and every deck, card by card. A game whose record
  is gone, and a gateway from before 0.5.5, show it without the decks.
- **A player's page** lists the decks they keep at the gateway, and each opens.
  Their ranked games are read at Central by the name and tag, which both have
  the same.
- **Cards only where the operator let them be seen**
  (`BAYLEE_ADMIN_WATCH_EVERYTHING`, as at a followed table): elsewhere both pages
  say so in the place of the decks.
- **Left out** is what people write to each other in the chat, and the page says
  so.

### What the administration says to players

What the gateway's listing carries (`docs/protocol.md` §"What the administration
tells players") is a card in the lane of notices, once per `id`, in the lobby
and at a table (`notices.rs`). A note waits while the player is asked something;
a warning, a maintenance and a line to the player's own table do not, and they
sound. A card whose announcement was taken back goes with it. A table has room
for one card: the others wait their whole time and come up in turn. The text is
drawn as it is: no markup, no link. What the gateway says itself with a
maintenance is drawn in the reader's language (`Announcement::said`).

A maintenance also has a small plate at the top (`notices/countdown.rs`) that
counts down to its start, says when it has come and goes when the gateway no
longer lists it. It takes no press.

The lobby's socket is therefore held at a table too (`lobby/feed.rs`), with the
shortest listing there is. Nothing but these two lists is read from it there.
`/seed {"maintenance":600}` shows all of it.

## Player profiles and ranked portrait frames

The player card, a person's menu, a seat, a contacts row and a named
leaderboard entry open the same book through `ranked_profile::Page::open`.

### The player card

A seat, a contact, a chat author and a leaderboard row share the card
with the table's plates and chips. Rest the pointer there to read it.
Follow the pointer onto the card to press its book button. A right click
on the player also opens the book. Hold a name on a touch screen, or hold
a plate to pin the card and use its book button.

The public profile supplies the player's standing, medals and winning
streak. The selected deck's own record supplies its frame. The card
matches a published cover by public deck version. Where the room has
only a title and format, exactly one cover must match both. Away from
a game the card can show the most recently played published cover.

The table knows the commander's printing independently of Central.
The card uses a credited Scryfall art crop for each commander, or the
cover printing if there is no commander. The artists' names sit at
the lower edge. The deck colours stay visible until the art arrives.
The client never extracts an illustration from a full card image.

Without a deck the social card is 280 units wide. A private profile
still shows the portrait, name, known presence and available actions.
The comparison uses finished duels on this device matched by full handle.
At the table the live figures take the place of the social controls.

### The profile as a book

A profile is an open book (`lobby/profilebook`). Its bookmarks are the
chapters: Overview, Ranked, Decks, Awards and Games, and in the reader's own
book Look, which lays its sheet over it (`ranked_profile::draw`: the private
banner, favourite deck and up to three pins). A guest and somebody without a
connection have Overview, Decks and Games. A visitor of a profile that
is not public has the Overview alone, with one sentence that says so.
The open bookmark, the ribbon's end, the headings and the first letter of the
name have the colour of the player's league.

- **Bookmarks.** Tongues of leather sewn to leaves, at most three over each
  page (`client-core`'s `profilebook::tab`). They come out from behind the
  pages: `tongue.wesl` draws a tongue with its grain, seam, thickness and its
  shadow on the leather behind, and `leaf.wesl` (`edge`) then draws the pages'
  own painted upper edge over their ends, with the shade the paper throws.
  The edge bows, so each tongue starts from where the page ends above its
  middle (`page_top`) but follows the bow by a third only (`TAB_LEVEL`), so
  the heads stand nearly in a line under the beam (`TAB_TOP`); each has a
  slight tilt and length of its own (`TAB_SEWN`). A word too long for its
  tongue is set smaller before it is cut. The open chapter's is cloth in the league's metal, upright
  and furthest out. Under the pointer or the keys a tongue is drawn out a
  little further and keeps its tilt (`rise`). On a small page they stand in
  their row on a band of leather and end behind the paper's straight edge.
- **The ribbon** lies between later leaves; only its end shows, under the
  right page's foot (`RIBBON_END`, a cut of `book-ribbon.webp`). Nothing lies
  on the paper but what is written, so a row has its page's whole width.
- **Type.** Three weights of the book's face tell what matters
  (`pen::Hand`): `Name` for a name or a key figure, `Strong` for what a line
  is about, `Serif` for plain matter; second lines are the sans, asides
  slanted. A heading is in the league's ink over a double rule. A result is
  a shape with the language's letter in it (`Pen::outcome`: a filled disc
  won, a ring lost, a half-filled disc drawn), and a lost game's Elo is
  lighter as well as red, so neither is told by colour alone. What matters
  less is written smaller and lighter in weight, never paler: every ink
  (`INK`, `FADED`, `RED`, `league_ink`) stands 4.5 : 1 on the paper at its
  darkest, the shade beside the fold (`DARKEST_PAPER`). Only heavy letters
  of 24 units and more (the name's initial, a rank's name) and ornaments
  take the league's metal in more light (`Pen::bright`, 3 : 1, the measure
  for large type), so the league's colour is still seen on the page.
- **Air.** What a column has left under its last row is shared out between
  its groups, at most 30 units each (`breathe`); no group changes its leaf,
  column or order.
- **The story.** Beside the portrait the book tells in one or two whole
  sentences when it was begun and how many games were played and won
  (`overview::story`, `BookStoryBegan`, `BookStoryGames`). Each sentence
  stands by itself and is left out when its fact is not known; the month and
  the numbers stand where no language has to bend them, and the count picks
  each language's plural form. Where a small page has no room for it, the
  short "with us since" line stands there. The story and the figures count
  the same games (`overview::played`): this device's own count, or the
  ranked record where that holds more (a new computer, a visitor), and then
  the sentence says that they are ranked games (`BookStoryRanked`).
- **The name** has its line but for the short tag; it is written smaller
  where it is long (`Pen::fitting`, never under 24 units) and ends in its
  three dots where even that is not enough. What an artificial player is
  stands in a line of its own under the rank.
- **Where it lies.** In the home's picture (`Kind::Home`), over any other page
  of the lobby (`Kind::Over`, with a plate of its own), or as one page in
  leather that fills a small window (`Kind::Page`), with the bookmarks in a row
  that scrolls sideways and a foot that leads back, says which leaf it is and
  names what is on the next. The first page of a guest and of somebody without
  a connection says what the book would hold and leads to signing in or to a
  gateway.
  The reader's own book is one of the lobby's pages (`LobbyState::read_book`,
  `reads`): in the home's picture the top line stays over it, and a small window
  shows the book alone. It belongs to the page it was opened on, and one rule
  says whether it still lies there (`LobbyState::book_open`, `home/book.rs`): it
  closes the moment another page comes up or something else takes the screen,
  whoever brought that up, and does not come back when that goes. The editor and
  a replay lead back to the same leaf, and a sheet lies over it. Every entry of
  `over::OVER` says which of the two it is, so code that leads to a page never
  has to think of the book. While it is open nothing under it answers a key or a
  press (`tests/book_pages.rs` walks every page). Another player's book lies
  over whatever is open. At the table a strip gives the active player,
  the clock, whether an answer is due from the reader and a way back.
  The hand, keyboard and automatic passes wait. With ten seconds or less
  for the reader's answer the book closes and leaves the question open.
  It opens once its paper has loaded (`art.rs`), so its ink is never read
  against the dark.
- **What it says.** `profilebook::facts` gathers it as plain values, each an
  `Option`: a number that is not known is left out and never shown as 0. What
  only a native account knows is told by `ranked_profile::tell` (`Told`), and
  the book asks that module for a format, a season or a sheet (`Ask`). Records
  over games, the Elo curve and the games against AIs are this device's own and
  say so. A visitor reads public results from Central and the signed-in
  gateway. The two-player record appears only after the last page of
  public games has arrived. It counts duels with the reader named in the
  other seat and stays out of the reader's own book and its preview.
  A session remembers up to thirty visits
  and asks again on opening after five minutes. A failed section can be
  read again in place.
- **Rankings.** Each played season has its own spread. The index gives
  the months the season covers. A curve shows the confirmed games available
  for that format in the current season. Its dates and highest point belong
  to those games. The season totals below come from the full standings.
  A deck can appear among the best only with a published cover and an
  exact match on its public board key and format.
- **How it is laid out.** A chapter is a list of groups of rows with fixed
  heights (`pen::Group`). `client-core`'s `lobby::profilebook::flow` puts them
  on the pages, and starts another leaf where a group no longer fits; the same
  groups run in one or two columns on a small page. Every place of the design
  is a constant there, in per cent of the picture.
- **Decks** (`profilebook/shelf.rs`). The left page is the shelf, the right
  one the deck that is pointed at, with its picture, its record, what is wrong
  with it and everything that can be done with it. What matters most comes
  first and larger (play it next, edit), then a grid of the others (rename,
  duplicate, history, favourite, folder and tags, sleeve and playmat), and
  delete alone at the end, with an Undo for six seconds. Leaving the Decks screen, closing the client or
  leaving a phone's screen ends that time and sends the deletion. While it stands
  no other deck can be deleted: a second press where the first one was takes
  nothing more away. Over the list stand the search, the formats
  the shelf has, the colours, favourites, "all cards playable" and the order;
  Collections shows the folders and tags in the list's place, and Templates
  shows the house's decks, which are read, taken and taken to play. The first
  press on a row points at the deck and the second one opens it; the pencil at
  the row's end opens it at once. A house deck's row ends in a plus sign, which
  adds the deck to the player's own, and an eye, which reads it; the right page
  also takes it to play next. A row with a picture names its artist
  at the end of its second line, cut where it is long; a name nobody knows yet
  takes no room, and where there is none for a known one the row goes without
  the picture. There is one form of the list, and no switch between tiles and
  lines. In a single column a row leads to the deck's
  own page behind the list. What cuts the list down is the lobby's
  (`DecksPress`), so it holds while the editor is open.
- **Games** (`profilebook/games.rs`). The reader's games, the newest first
  under their months: this device's records, the gateway's hosted games
  (`GET /replays`) and the ranked games Central has kept
  (`ranked_profile/games.rs`). Central gives a
  game no id. This device's journal names the replay of a ranked game it saw,
  and otherwise the opponent's handle, the day and the result make a hosted
  game and one of Central's one row (`client-core`'s
  `profilebook::story::rows`). Where Central does not name the opponent they
  stay two: a casual game must not show an Elo it never earned. The right page
  tells the pointed game: who played with what, turns, minutes and Elo, whether
  it is known to play the same (exact, checked, unverified), the ways to
  watch it from every seat it offers, archiving, the consent for one's hand,
  and the opponent's own book. Below that stand the figures over all of them
  and the way to the seasons. A page that a
  gateway serves has no session at Central and shows the gateway's games only.
- **A visitor's rankings** open on the current played season. The edge index
  leads to the others, newest first. Central supplies each standing and
  any known position and field size. Only games confirmed for the current
  season supply its curves. An unplayed season has no leaf.
- **A visitor's decks** are covers. A printing opens large. The public
  board key and format join a cover to its current record. The owner's
  Decks page holds the switch beside each deck and opens a public preview.
  The release switch for publishing is described in `docs/privacy.md`.
- **A visitor's games** come from `player_replays` at the signed-in gateway.
  The reader turns back through the months, newest first. A short or empty
  answer can have a cursor. After five follow-ups without another game,
  the next read waits for a press. Only a public opponent name opens a book.
  Watch asks for the public tape and the viewer returns to the same leaf.
- **What is not public.** Central answers `Rejected` alike for a private, an
  unknown and a deleted account and for a question it does not know, so the
  book never says which. A refused profile leaves the Overview with *This
  profile is not public*; a refused list of games, and awards that are refused
  or empty, are one sentence on their page (`Phrase::BookClosed`,
  `BookGamesClosed`, `BookAwardsClosed`). None of it is an error, and nothing
  goes on waiting; only a read that failed says so, and is made again.
- **A list and its leaves** (`profilebook/leaves.rs`). A list runs over as many
  leaves of its page as it needs; the wheel, Page Up and Page Down and the
  small arrows under it turn them, and what is pointed at follows. The keys
  walk the rows with the arrows and go on at a leaf's end; `/` goes to the
  search, `Enter` or `↓` from there to the first row found. On a small page
  the filters are folded away behind the word *Filters*, so that the list
  begins on the first leaf. The lobby's top line lies under such a page, so its
  foot also has the way back to a table the reader sits at.
- **What a press means** (`profilebook/meant.rs`). A press carries a place in
  the library, and the library may be read anew before it is pressed. The book
  notes which deck or game each place stood for when the page was written; a
  press goes to that one, and nowhere once it is gone. A sheet over the book
  wrote its own presses, and they stay as they are.
- **When it is read** (`profilebook/follow.rs`). Only when something changed that
  the book is read from, and once a minute for the day it names. Of the two
  long lists the open one is read at once, and the other when it has been quiet
  for a moment or somebody turns to it.
- **Awards.** Central's own order and grouping (`own_awards`, `player_awards`;
  `client-core::awards`); names and sentences are the website's, kept alike in
  `locales/*/interface/profile-book.ftl` and Central's `badges.ftl`. A locked
  medal stands there quietly with its first step. "Next up" are the three
  that are closest to their next metal. A Central that does not know the
  question answers `Rejected`: there are no awards to show then, and the
  session is untouched. A read that failed keeps what stood before.
- **Pointing.** What the pointer or the keys rest on gets small brackets in
  ink and is explained at the foot of its page, never in a box over it. On a
  small page a tap opens the note on a slip of paper over the foot, and the
  next tap puts it away.
- **Turning.** `lobby::profilebook::Turner` says what is seen at a time and
  `leaf.wesl` draws it: up to five leaves fly for a far bookmark, a press
  during the turn sends it on or back from where it is, and the ink of the new
  pages comes in line by line. The paper is the picture itself, sampled as the
  home samples it, so that it cannot be told from what it covers. A small page
  slides; with reduced motion the ink only fades. Each turn sounds once.
- **By hand.** `/seed {"profile":"own"}` (`many` for a shelf of eighty decks and
  two hundred games, `house` for the house's decks, `filed` for the shelf's
  collections, `visitor` for six seasons, `visitor-one`, `visitor-none`,
  `visitor-de`, `visitor-ru`, `visitor-ja`, `visitor-loading`, `visitor-failed`,
  `unshown` and `refused` for one who shows little or
  nothing, `new`, `guest`, `offline`, `clear`) lays a sample book out for a
  picture and opens it.

A column of the Elo history selects the matching result with the player's and
deck's Elo changes. The chart and personal records cover only confirmed games
observed here, dated by arrival in UTC. The desktop Watch action appears only
for an exact game and seat in the active gateway's accessible replay library.
Only honours still present in Central's confirmed list can be pinned. A deck
uses the shelf's credited illustration.

The season totals come directly from Central, including older seasons. For
the selected format the client looks up the player's and best deck's league
positions in the all-players board, across divisions. The lookup is limited
to twelve pages per track. Only a verified match on account and published
deck version yields a position. Owned Ranked items earned during the season
open the shared reward dialog from the summary. Opening a reward grants
nothing new.

Avatar discs and social hover cards share a bounded memory cache keyed by full
Central handle. The highest confirmed player standing across formats supplies
the portrait frame. The account hover card adds the player's recorded deck
games, win rate and best streak. Clicking the handle opens account actions,
including copying the full handle and opening the profile or Tower medals
when they are available. Each public reply must match the complete name and tag.
Only one background public read runs at a time, and a confirmed match receipt
refreshes the owner's record. Account changes detach the previous mailboxes.
An unavailable read preserves the last confirmed record, while a rejected
identity removes its cached frame. Replacing the body of an open sheet
preserves its scroll container, header and focus targets.

## Accounts and decks

A save derives a portrait from the resolved deck. A commander takes
precedence over a signature card. The same assessment estimates a game
plan from main-deck spells and leaves ambiguous lists unlabelled. Format
legality is separate. The private cache is tied to the deck revision,
algorithm and rules data. A cosmetic edit can reuse an unchanged list.
The shelf and the pickers read the cached portrait and keep space for the
image and credit while loading. Search covers artist, signature card and
the localized strategy as well as the deck name.

The book's shelf and the Play, room and Ranked pickers share a
deck medal and matching division border. They use the signed-in account's
recorded rating for the format and the cards of the listed revision, which is
how Central tells ratings apart. A new sleeve, mat or name keeps it, a changed
card loses it. A rating confirmed in this session (up to 128) stays for the
session. After 15 minutes the lobby asks again in the background, one read at
a time, with the card pool it already sent, and the old value stays until the
answer. A confirmed match result replaces only the rating of the played cards.
A receipt that cannot be tied to a deck of this client (a match of another
device) has every rating of the format asked again. A revision saved on
another device shows no rating until the client has read its cards. Browsing
the collection never sends a deck that was not asked for.
The local trophy still measures games with that deck. Estimates in Ranked
carry an ≈ and leave the league decoration empty, as do unplaced decks.

On touch, tapping a card's name or picture in the deck editor opens the
card window. In the import review, tapping a known card or a search result
opens its print and Oracle text. Back, the cross and Escape return to the
same list or search, including any pending name replacement. Only the
explicit add and replacement controls take a result by touch. Scrolling
through cards does not open a floating preview under the finger.

The host can also inspect a permanent in the starting-position search.
Done on a touch keyboard dismisses it without choosing the first hit.
Tapping a result opens the same reader and keeps the query. The two
plus buttons add a copy, with the second opening the edition and finish
chooser for that copy. The reader does not alter the seat or an open deck.

Every container wears one glass, the walnut and brass of the painted tavern
(owner, 26.11.2026 and 23.12.2026; the advent calendar and what lies over the
game table keep the blue hour, the front door does not (24.12.2026);
`shellkit::glass` and
`shellkit::look`, docs/client.md §"One glass for every container"). The leather the account screens once borrowed from the hand HUD
(`lobby/dock.rs`, seven material slots) is gone with it. Decorative children
ignore picking. Native/browser text editing, selection, paste and IME continue
through the existing text-buffer and soft-keyboard paths.

A native client starts at Baylee Central's sign-in, and its *Continue without an
account* opens the locally stored gateway list, which *Sign in with an account*
leaves again (`docs/central-login.md`). Adding an HTTP(S) address does
not select it; selecting one enables sign-in and probes its registration policy.
No account request can be submitted before selection, including by keyboard.
Gateway changes discard the previous account state and art-mirror configuration.
HTTP replies carry a session generation so responses from a departed gateway or
account cannot populate the new screen. Addresses are device settings, never
account preferences; tokens and passwords are not stored with them.

### The choice of the gateway

One card a gateway (`lobby/gateway/card.rs`), all of one size, two beside each
other and three rows in sight before the list scrolls. A window too narrow for
two (`Frame::Compact`) has one column, and so has a phone whose cards would be
narrower than their words, which is a small one or the largest text
(`gateway/grid.rs::columns`). On a phone the title and the search stay, the
cards scroll in the room between them and the legal line, and the way to
another gateway scrolls with them. The panel is 800 wide where a form is 720
(`front::Widths`); the stage goes from one to the other with the panels.

- **The crest** is Baylee's mark for the official gateway and drawn from the
  address for every other one: shield, field, charge and colours are a hash of
  it (`client_core::lobby::gateway_crest`), so the same gateway has the same
  crest everywhere and no picture is ever fetched. `gateway/crest.wesl` draws
  it; one that does not answer is grey.
- **What a card says:** the name in a line of its own, with the seal of the
  official gateway or the mark of one in the player's own network (read off
  the address alone, `gateway_list::is_local`); under it players, tables and
  games with their meaning in tooltips, *Ranked* where `/info` says it lets
  Baylee Central's accounts in (a cup, in words in its tooltip and in the
  card's menu), and four bars for the connection. Why a card stands in front
  (*Default*, *Last used*) is a tab on its upper edge. The bars come from
  the time the `/info` answer took anyway: nothing is asked for them. Their
  tooltip has the milliseconds, the crest's the address.
- **What stands in the way** takes the numbers' place in two short lines, how
  it is and what to do about it: newer than this client (and where its update
  is), older, silent. A phone's card has one line and says what to do. A
  warning stands on the crest. The version, both lines and the counts in words
  are in the card's menu, because a finger has no tooltips.
- **The order** (`gateway_list::arrange`): the default, the one used last, the
  official one, then by players and connection; one whose version does not fit
  behind those, one that does not answer at the end. The list keeps its order
  while someone points at a card, stands on one with the keyboard or has its
  menu open (`state::settle`): no card moves away under a press.
- **A card's menu** (three dots, right click, a resting finger, the context
  key): copy the address, make it the default or no longer, remove it, which
  asks once. The default is a setting of this device
  (`ClientSettings::default_gateway`); nothing goes there by itself. The ring
  goes back to the card, wherever that stands then. What the menu says over its
  items can be long: where the window is too low for it, it scrolls
  (`menus::draw_headed`).
- **Adding** is the last card, or a button under the list where the row is
  full. It opens a panel with the field (on a phone in the list's place),
  which stands open by itself where nothing is saved. Its button is grey while
  the field is empty. The search is there from `gateway_list::SEARCH_FROM`
  gateways on. Saving one ends it, so what was just saved is seen.
- **Keyboard and controller:** the cards are one stop of the front door's tab
  order. Left and right go card by card, up and down row by row
  (`gateway/keys.rs`), Enter goes in, the next Tab is the dots of that card.
  A controller goes by what lies where. A browser's keyboard on a touch screen
  has Enter's meaning on its action key (`keyboard::submit_gateway`); on Android
  and iOS that key puts the keyboard away, as in every field of the client.
- **Motion** (`gateway/motion.rs`): the cards come in one after the other in
  under 0.3 s, a card glides to a new place, the bars grow when the answer is
  there. Nothing repeats, and with reduced motion nothing of it runs. A list
  at rest is not gone over until a card comes, goes or changes places.
- **The header's menu** shows the chosen gateway and the next few of the
  account's other ones (five, three on a phone) as small cards of the same make
  (`card::small`); a press on one goes there, *Switch gateway* to all of them.
  A guest is asked first, because it ends there (#269), and a yes goes on to
  the gateway that was pressed.
  What else it does stands side by side at its foot. It shows the two version
  numbers, and the whole builds in their tooltip. While it says that the
  gateway does not answer, no toast says it too (`menu_says_it`).

Every state by hand, in the harness and with nothing asked of any address:
`/seed {"gateways":[{"url":"official","players":12,"ranked":true,"millis":40},
{"name":"Mondhain","last":true},{"says":"silent"}],"gateways_open":"menu"}`
(`gateway/staged.rs`; `says` is `asking`, `silent`, `old`, `new` or `ancient`,
`gateways_open` is `menu`, `add` or, in the lobby, `header`). It answers with an
error where somebody is signed in, whose list and session are not a fixture's,
and nothing of it is written to the settings file.

### The signed-in home

The signed-in home separates **Lobby**, **Multiplayer** and **Collection**.
Multiplayer (and offline Play) presents the selected deck,
table search and explicit table creation with a seat-count control. Collection
offers personal decks and house decks. The builder gives the working deck the
larger desktop pane, with the searchable card catalog beside it; narrow screens
use tabs. Quantity-weighted mana value, distinct cards, land share and opening
seven land probability complement the mana curve, colored pips and legality
feedback. Every one of these numbers excludes the sideboard and the commanders
in the command zone, and the page says so. The turn selector estimates the
probability of drawing at least as many lands as the chosen turn number. It
starts with seven cards and draws one per subsequent turn. The same
assumptions apply to saved variants. The estimate omits mulligans, extra
draws, ramp and play legality. Unresolved cards or too few cards for the
requested draw suppress the estimate. Source counts are estimates based on
printed production text.
Conditional sources and fetches can be missed.

The sample hand has a private copy of the shuffled library. A London mulligan
deals up to seven and increases the number to put on the bottom by one.
Select those cards in order, keep the hand and draw from the remaining
library. The histogram uses the same 1,000 seeds before mulligans, so a
change in the list can be compared on the same samples. Editing the library
invalidates the experiment. No action in this view edits a saved deck.

For a complete library of 10 to 250 cards the same button also runs a
four-turn goldfish on the play. Each trial keeps a seven with two to four
lands, reshuffles up to twice and keeps the third draw regardless. A London
mulligan puts excess lands above three on the bottom first, then the most
expensive spells. The three keep rates are the final hand sizes. Each turn
allows one land drop and payment of one spell's printed cost, favouring the
highest payable cost. The first draw is on turn two. Each simple land tap
can supply one mana. Hybrid pips can use either colour. A land that may
enter tapped waits a turn. Conditional mana, other sources, spell effects,
targets, extra costs and opponent actions are outside this model.

The colour warning counts checks of cards in hand on turns where the
number of available sources would suffice. An unplayed card can contribute
on several turns. Slow or unmodelled lands, missing named partners and
suggested card pairs open the card inspector. Named links and role matches
are inspection hints. They do not prove a combo or determine legality.

Saved decks also show results for up to 48 completed games in the current
session, grouped by deck ID across versions. Ambiguous deck names, gaps or
rewrites in the log, spectators, replays and Tower are excluded. Plays count
named spells cast and lands played by the owner, including folded repeats.
The average is the game turn in the log. The last hand counts copies held
when play ended, including returned cards. Duel records group opponents by
an estimate from visible, owned spell casts, capped at four per identity.
The estimate requires four distinct identities and at least twelve usable
spell observations under the shelf's evidence rules. Other duels appear
under the unknown label. See [retention](privacy.md).

The replay list groups completed two-player games with a single identifiable
commander on either side by the pair of commanders. Only loaded results enter
these counts. Different builds of the same commander therefore share a record.

Personal collections follow a signed-in Central account across gateways.
The account worker reads and writes encrypted deck snapshots, checks the
revision the editor opened and preserves a newer remote save on a conflict.
The first save of a visit can archive the previous head. Later autosaves
replace the working version. House decks come from the selected host or the
bundled catalog when playing without a gateway. Local gateway accounts,
guests and offline players use their existing collection.

A room says what it holds a deck to in one line of its rules rail
(`lobby/room/rules.rs`): the formats admitted, whose bans hold and whether they must
be kept or only warn (`lobby::tablerules`); a running game adds the version it froze.
The host's *Formats & ban list…* opens the sheet that sets them
(`lobby/room/table_rules.rs`), and the Create-table sheet opens the same one: chips
for the formats, chips for the ban list, one switch between *Only a warning* and
*Must be kept*, and a row of its own for each format's list once several are
admitted. Over a room it holds a draft until *Apply* (`POST …/list` with `rules`);
over the Create-table sheet it writes into that sheet's draft, which goes out once the
room is open. At a gateway before 0.5.0 a choice it cannot hold is said and not sent.
Those at the table read a list's cards through *Read the list*, one button a list. To
anyone not at the table an own list has no name, because a list is its owner's
until a table uses it. A deck a table's list turns away is told why in a sheet over
whatever screen it came from (`confirm::draw_refusal`, `Lobby::refusal_lines`), a
sentence a reason, in the same words the deck builder uses, and what to do about it.
Own lists live on a gateway: an offline room (`lobby/offline/rules.rs`) has the same
formats and the same switch, with the bans compiled into the client or none. The
rules are `docs/banlists-and-formats.md`.

In casual rooms, a deck with format warnings carries a gold tab with the warning
triangle on the leading edge of its field (`seat/reasons.rs`), and the deck list
marks an unfit deck with the same plate. The triangle in the room breathes (2.4 s, still
with reduced motion). Its tooltip names the deck, the checked
format and every reported problem in the reader's language, a line each; at a
table that only warns it adds that the deck may still play. It
stands under its own seat and ends with it at the window's right edge. A missing
card catalog alone raises no tab, because it is missing for every deck of the
format: the rules panel says it once for the table, and a tooltip names it
beside a deck's own reasons. The pointer or the keyboard's focus opens it, a
press or a tap keeps it open, `Esc`, a second press or a press elsewhere closes
it. These warnings leave Ready and Start available; a deck the table's list
turned away does not, and the Start button names its seat. Seated players see
the affected cards for the deck's own format or a format confirmed by its owner.
After a host changes formats, everyone sees the reasons and the owner sees card
details. Choosing a deck again or marking it ready confirms that format.
Host-defined list conflicts keep card names private. Teammates sharing a
prohibited card trigger a team warning without revealing its name. The room
distinguishes a missing format catalog from a partial check. Offline rooms check
construction and compiled bans but lack current catalog verdicts.

For a signed-in Central account, creating or joining a casual table and assigning a
deck to a chair resolve the revision shown in the shelf on the account worker.
An edit on another device during this read cannot change the submission. The client sends
the playable rows, commander names, deck name and format to the selected gateway.
A sleeve or playmat travels only to the gateway that owns it. Row notes, edit
messages, source links and library identities stay private. Gateway selection and
account session are checked again after the read. A gateway announces frozen deck
support with `submitted_decks` in `GET /auth/config`. A client selecting an account
deck at an older gateway can choose a compatible host.

Under **My decks → Import saved decks**, a Central user can copy the device's
saved decks or the selected gateway's private collection. The gateway source
requires an active session at that exact origin. Each Central worker job reads
one gateway page or publishes one deck. Cancel stops subsequent jobs. Repeating
an import reuses the per-source markers of already copied decks. The device
import keeps row notes, print choices, legacy commander names and original save
times. A damaged or unsupported source produces a visible failure and leaves
the original file untouched. Device-only cosmetics remain in the encrypted
collection and carry no online gateway authority.

House decks are read-only server publications. Copying one refreshes the account
deck list and opens its private copy. Only a persisted deck belonging to the
signed-in account offers history. Central history works before selecting a
gateway. The first list change in each editing visit saves the previous version.
Subsequent autosaves update the working copy. Opening a version leaves the
working deck alone. Diffs group additions, cuts and changed rows by zone and
show before and after pictures for changes of printing or finish. Restoring
creates another version and offers Undo. The editor asks before discarding
unsaved edits. Historical dates identify when a version was superseded.

On **My decks**, the star marks a favourite and the copy button creates a
separate deck. The folder button edits a private folder and up to eight tags.
Drag a deck by its row to file it while keeping its tags. Its cover follows
the pointer. Folders off the page appear at the page number or in place of
the bookmarks. A deck already in a folder can also go to Unfiled.
Search accepts folder names and tags, including an exact `#tag` query.
Collections combine a folder, a tag or a live condition with the current
filters. The winning collection requires at least three games and a win
rate above half. A variant stays with its parent deck. Saving the same list
again is a no-op, while a different list in the same format gets its own
number. The format sheet previews the added and removed copies.

Gallery and compact tiles sample the lead illustration for their accent
colours. The illustration itself stays intact. The same appearance picker
edits a Central deck's sleeve, playmat and private banner. A banner uses
owned cosmetic artwork with a movable focus and optional zoom. Its framing
never changes the underlying cosmetic or the images shown at a table.

Implementation and regression coverage: #184, #185, #186 and #187. Core tests
cover gateway submission guards, library ownership, late responses, copy/load
sequencing, nonmutating previews, restore confirmation and zone diffs. Bevy tests
exercise controls at phone/tablet/desktop widths and retained idle frames. The
dev-control `/state` endpoint exposes `lobby_controls` with action names and hit
rectangles, without input values, for live UI verification. Live review uses a
separate client configuration and PostgreSQL schema, including a house-deck copy,
a sideboard edit and restoration in both directions.

The follow-up in #188–#193 keeps the editor's catalog and deck panes independent:
search edits replace the catalog pane, quantity edits replace the deck pane, and
printing changes replace only the dialog. Identical lobby listings and account
transport bookkeeping do not invalidate the UI. Settled hover colors are not
written each frame. Small card images load only inside a scroller's visible clip,
with four new requests per frame and a bounded 256-image reuse cache.

Catalog rows expose explicit main-deck and sideboard additions. Deck rows keep
quantity, printing and zone-transfer actions together. Drag a search result
to Main, Sideboard or Commander. The tabs and the open list light up in
place. The header offers any destination out of sight. Drag a deck row to
move one copy, or return it to the catalog to remove it. Dropping a
commander on Main removes the role and keeps the card. The counts change
on release. A printing edit preserves
all copies and notes in that row and records the exact image identity. If a gateway
has no catalog, the client can retrieve printing and finish metadata from Scryfall;
unavailable finishes are disabled. Deck name and search share the account fields'
text buffer, including selection, navigation and native clipboard shortcuts.

House decks are also available offline as copies of the bundled decks. Account
history is reachable from both the collection and the editor; offline/unsaved
editors explain why history is unavailable. Deleting a saved deck and emptying
both editor zones require a named confirmation dialog with Cancel/Escape.

Commander management (#194) has its own always-visible section: choose/replace,
remove a role without removing the card, and add a rules-compatible partner.
The gateway's pool exports partner compatibility computed by the existing deck
legality rules; older gateways safely default to no advertised partners.
Each commander is drawn as a deck row draws its card (#255): the picture of
the printing the deck holds, at the row's full height, with the same hover
preview. A click on the picture opens the printing picker on the commander's
own row in the deck (`DeckBuilder::commander_row`), even while the sideboard
is on screen; a click on the rest of the line opens the card's window
(`InspectCommander`; the line is the `Tab` stop "leader"), and on a touch
screen the picture does too, since that window has the printings. This is the
only place the commander stands in: the list below it leaves out the copy
that leads (`docs/client.md` §"The deck builder", "A commander stands once"),
so the line also wears what a deck row would, the check's word and the cost.
A commander moved out of the deck keeps its line with the pool's picture and
no picker.

The blue-hour ambient field is procedural. The gateway and sign-in faces
stand in a geode's cavity with a world in the same key beyond it (#295,
`vista.rs`, `docs/client.md` §"The front door stands in a scene"), and
choosing a gateway walks through it. Shared HUD buttons use the same
borders, bevels and interaction treatment as the table's draw/concede controls.
Statistics expand on demand. Card list row geometry stays mounted, while only
visible controls plus a small overscan are mounted; scrolling does not rebuild
the editor. Hover previews are larger, shadowed, and expire with their source row.
History opened from the collection compares against that deck's latest saved
snapshot, independently of any unrelated working draft.

September 2026 follow-up validation: repeated native debug runs at 1600×938,
scale 2 on M1 Max measured about 44 FPS before the follow-up and 58 FPS with
viewport row mounting (24 state samples, 250 ms apart; not a release benchmark).
Control identities stayed unchanged during idle measurement. Live checks covered
scrolling, primary commander selection/removal, printing/finish changes, offline
house copies, and signed-in house copy → sideboard save → historical restore →
restore a later version. The temporary account deck was deleted after testing;
existing account decks were not edited. Native tests cover retained pane identity,
virtual-row unmount/remount, confirmation cancellation, text-buffer edits,
printing preservation, and partner role save/load. Clippy and a wasm compile check
cover both client targets and the gateway's extended pool wire record.

The #195–#197 refinement adds compact quantity controls with separate main/side
counts, thumbnail-click printing selection, and a confirmed empty-deck action
inside the deck heading's overflow menu. Every row shows its type/subtypes and
larger mana symbols. Full-height thumbnails preserve the card aspect ratio.
Search offers six keyboard-selectable completions (arrows, Enter, Escape); choosing
a suggestion changes the query without adding a card. New action icons use the
existing Font Awesome asset. Muted primary buttons share one animated material
and respect reduced motion.

The entire catalog is scrollable, with native draggable scrollbar thumbs. Its
content is a single height placeholder with only visible rows plus overscan
mounted. Virtualization accounts for pending scroll offsets before layout;
returning rows receive cached image handles immediately, avoiding blank frames.
A live 1600×938 debug measurement after this refinement recorded about 75 FPS
and no idle control-identity changes. Large jumps reached the final catalog rows.

Changing language refreshes the pool while preserving the draft. Visible cards
can retrieve cached, rate-limited Scryfall translations when a gateway has no
localized catalog; responses are batched and stale-language replies discarded.
The existing type-name vocabulary supplies translated types/subtypes even when
an individual printing only supplies a translated name. Missing official card
translations retain the English name; saved card identities stay unchanged.

The printing picker now includes a five-image comparison strip, set-name filters,
language filters, left/right keyboard navigation, and a refresh action. Refresh
invalidates the selected card's metadata cache and requests current Scryfall
printings directly (including multilingual and variant editions), even when the
gateway catalog is stale. Existing metadata is retained on failure and an
unchanged selection survives successful refresh. Scryfall's default search had
omitted multilingual editions, explaining the sparse German choices.

An explicit **Enforce foil / etched** checkbox makes either cosmetic finish
available on any printing. The finish travels in the existing deck-row marker
and remains selected when the row is reopened. Animated artwork-aware materials
now render finished deck thumbnails as well as the picker and hover previews;
URL/finish material caching is bounded to 256 entries. Plain thumbnails retain
the inexpensive image path.
