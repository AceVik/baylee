# The things on the home table

[Documentation](../README.md) › [Lobby](../client-lobby.md)

**What this is.** Entering Play and opening a book from the lobby. **Normative.** **For** players and lobby developers.

**In short.** Choose an object or move the focus to it to find out what it opens. The visible object and the place you can press must move together.

## The home

In a window from 4:3 to 21:9 and at least 1180 x 680 large, the lobby opens on
its home: a painted round table in the tavern whose six objects are the ways
into the game (release 0.5.0). Smaller windows and phones keep the lobby of
panels, which the sections below describe; `home::Fit::of` decides and is the
only place that does.

| Object | Destination |
| --- | --- |
| The deck box | **Play** — Play's step (below) |
| The shield | **Ranked** — the Ranked page |
| The map | **Adventure** — the world, or asks a silent one again |
| The book | **Profile** — the player's profile, opened (`profile.md` §"The profile as a book") |
| The tower | **Tower Echoes** — the Tower |
| The hourglass | **Challenges** — Daily and Weekly |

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

## Play

Behind Play one steps up to the same table and sees it from
close (`Hub::Tables` with `StepPage::Step`, `View::Close`). Three things stand
on it: the deck box is a table of one's own (the form that opens one, or the
way back to a table one sits at), the packs are a draft, the bell is a game
against the house with today's choice of deck and strength (`StepPage::House`).
Under them lies a sheet of paper with the open tables: friends' tables first,
then the fullest. Each line names the table, its format, how many sit there,
and at most one more thing (a friend, a password), and the whole line is the
press. It is there whenever this player may join a table now. Its last line
unfolds the sheet where it lies (`PlayUi::unfolded`; one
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
player's profile with their decks and their games, `profile.md` §"The profile
as a book". The header's words Decks and Replays open it at those chapters. A
page of the lobby that comes up over the open book leads back to it, at the
chapter and the leaf that were left. Smaller windows have no table to open it
on: there the book itself fills the window, one page at a time.

## Seasonal decorations

From 1 December a decorated tree stands in the lower left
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
  own crossfade of five seconds ([the soundtrack](../client/sound.md#one-soundtrack-follows-the-player)).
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

## Layout, sound and availability

`baylee_client_core::lobby::home` decides what lies where, which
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
book's to the book, and from there to the home, and the focus stands again on
the thing the page was opened from.

No page is gone between two frames. What was seen last is laid over the page
that comes and fades there within a quarter of a second (`shell/parting.rs`):
one step smaller on a way back, towards the object it came out of, while the
camera draws back from it; one step larger on a way on. A sheet over a page
comes and goes the same way and moves nothing. The top line stands still. The
picture is the frame the graphics card has anyway, so it costs one copy, and
it covers the long frame that builds the next page. A page that has been built
is not built again before it stands: what its lists answer meanwhile waits,
and only what the player presses is shown at once. Where motion is reduced
there is none, and the way from the home into a page is the camera's own.

A table is a page as well, all of the window. Its last picture lies over the
lobby one comes back to until the painting there can be shown, a second and a
half at the most, and the lobby's passes into the arrival of the table it
leads to (`shell/parting/entry.rs`). The way home from a verdict has its own
cover (`arrival/return_trip.rs`), and nothing lies under that.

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
