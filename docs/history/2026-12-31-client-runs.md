# Client checks and measurements

Collected 31 December 2026. These samples describe individual builds.
For the current contracts see [the client](../client.md).

## Browser size and startup, December
  163 MB of wasm (29.12.2026: 88 MB of code, 55 MB of the cards' tables, the rest
  fonts, card text, samples and sounds), 45 MB as gzip. It was 260 MB while every
  face of a card held a place for each part only a few cards print
  (`docs/card-dsl.md`, `FaceRare`). `baylee_ops::webclient` holds both numbers to a
  budget and then has `zstd -19` and `brotli` pack the file beside itself, where
  the machine has them: 32 and 34 MB, which Caddy hands out as they are
  (`precompressed`) instead of packing 45 anew for each visitor. The first
  picture also waits for a painting and the logo, 3.4 MB, and the lobby for its
  own painting, 0.9. On 20.12.2026, on an M-series Mac with an empty cache and
  the file beside it, the first picture took 5.3 s in Chrome, 2.1 of them the
  download, and 1.7 s from the cache; a frame took 2.5 ms of the main thread.
  `opt-level = "s"` made it 39 MB instead of 44 as gzip and a frame 2.7 ms, which
  was not worth a profile of its own.
- **Memory.** On 29.12.2026 the page held 890 MB at the login, 860 in the lobby and
  900 at a table for two (Chrome on Linux with a graphics card, 1280 × 720, an
  offline Commander game at its first question). Two runs differ by up to 70 MB.
  A build from before the smaller card tables, the browser-decoded paintings and
  the dropping of unused letter sheets held 1,070, 1,060 and 1,150. In the lobby
  the largest parts are the wasm memory, about 300 to 330 MB, the module's own
  bytes, 163, which Chrome keeps, and the code it compiled from them, 90. The wasm
  memory never shrinks: it stays as large as the start once needed it, 76 MB of
  tables and constants, about 90 for a moment while Bevy orders its systems, and
  the rest for the first screens and their pictures. So a large picture is better
  not decoded there. The two paintings end in `.browser.webp`:
  `vista/loops/still.rs` has the browser decode them and copies its picture
  straight into the texture; a copy the device refuses leaves the painting dark
  and a warning. Decoding one in the client took 58 MB for a moment.

## Fonts in a local browser build, September
**Every font failed to load, so the browser client drew no text at all.**
Bevy's asset server asks for an `<asset>.meta` sibling before the asset
itself, and this repo ships none — natively that is a 404 and the default
meta is used. A static host for a single-page application answers an unknown
path with `index.html` and a **200**, so bevy read a page of HTML as a RON
`AssetMetaMinimal`, failed, and failed the *asset* with it. Measured against
`trunk serve`: `GET /assets/fonts/AlegreyaSans-Regular.ttf` is 200 and
263 804 bytes, the same path plus `.meta` is 200 and `text/html`, and all
eight fonts error. What that looks like from the outside is the part worth
keeping: the felt, the mats, the cards and their Scryfall art all draw
perfectly — those come over HTTP and never through the asset server — and
every glyph the client renders itself is simply not there, life totals,
button labels and prompt bar included. `AssetPlugin::meta_check` is
`AssetMetaCheck::Never` now, set for every platform rather than behind a
`cfg`: it is what a repo with no `.meta` file means everywhere, and a browser
is only where it was noticed.

## Update download, December
Run on 29.12.2026 at a table a local gateway hosted, with the update and the
game on one line of 4 MB/s that became one of 600 kB/s for a minute
(`baylee-client-e2e/tests/crowded_line.rs`). On the wide line the update took
859 kB/s and nothing of the game was on the line for more than 133 ms. On the
narrow one the game's frames took up to 874 ms, in 13 of the 60 seconds more
than 250 ms and in none of the last 24, while the download came down from 600
to about 130 kB/s. On the wide line again it had 147, 254, 396,
518, 602 and 787 kB/s at the end of half a minute and of each minute after it.
The line was narrow towards the client only and had no delay of its own. A
ranked table was not run: a unit test holds the ping to its socket
(`net/replica/tests.rs`).

Measured on 28.12.2026 at a house duel, so without a game's connection to
yield to (Radeon 780M, 2560×1440, 60 Hz). One client fetched a 150 MB package
from a source on the same machine, which was frozen and let go again every ten
seconds: 13 windows of ten seconds with the download running, 12 with it
standing still. The medians of the windows are 60.0 and 59.9 frames a second,
22.2 and 23.0 ms for the 99th percentile of the frame time, and 7.2 ms of
update work in both. For about 80 seconds both kinds of window fell to 34 to
48 frames a second, for a reason not established: the machine was shared.
Another run fetched and unpacked the whole package at 60. The source is the
ignored test `serves_a_release_of_real_size_to_a_client`
(`baylee-update/tests/download.rs`).


## Updating a quarantined application, October
Live check, 06.10.2026, a packaged release build unpacked into a fresh
folder (a temporary one, and one in `~/Downloads`) with
`com.apple.quarantine` on every file: `open` ran it from
`AppTranslocation/<id>/d/Baylee.app`; the session named the original,
`translocated: true`, `writable: true`, and the state directory was
`sha256(original path)`. A staged update was installed on ⌘Q, and the next
start (a new mount id) ran the new generation from the same state directory
without a prompt. Files the translocated client wrote carried no quarantine,
and no privacy prompt for Downloads was logged. The copy made from the mount
had no quarantine left, passed `codesign --verify --deep --strict`, and
`open -n` ran it in place, not translocated, without a Gatekeeper prompt
(`spctl -a` still says "rejected" for an ad hoc signature; macOS only
assesses a quarantined app at launch).

## Restarting at the same table

Live check, 09.10.2026, own
gateway, agent and database, dev-control (`/shell {"update_ready":…}`
fakes a ready update in a `dev-control` build, whose restart starts the
same build again): a hosted game against the house, the offer held through
the player's question and shown after the answer, Restart now, and the new
process back at the same table, seat, `seq` and hand, the zone dialog
open as it was, with the held-seat note; an offline game at turn 5 back at
the same `seq`, hand and visit, and played on.


## The seat rim under magnification and at eight seats
Taken through `dev-control` against an offline duel, with a throwaway probe
holding the far chair — once idle, once forced on turn **and** being asked so
the rim saturates. Read as the **periodic component at the dash's own
frequency** and not as a row's peak-to-peak, which is the trap here: the felt
under a mat carries lava veins that swing any row's min and max by more than
the mark does, so a naive contrast number measures the table rather than the
rim. Six dash periods fall across the sampled span of the far mat's edge.

- an **unheld** rim is flat at *every* frequency — amplitude 0.00, which is a
  zero that could have been otherwise and is what makes the rest a comparison;
- **held and idle**: k=6, amplitude 19.6 levels on a mean of 89, 3.2× the next
  strongest component;
- **held, on turn and asked**: the same k=6, amplitude 7.0 on a mean of 148,
  2.2× the next.

Two things the picture settled that the arithmetic only predicted. The first
is that it survives the size it is for, and that was **rendered rather than
resampled** — the first answer here was a Lanczos downsample of the duel, and
a filter over finished pixels is the one thing that cannot answer "does a
high-frequency pattern survive being made small", because the GPU's own
minification is what is being asked about. So: an offline table for eight,
every shelf reporting `Density::Mark` at 160–178 logical pixels, photographed
twice at the same seat with one variable changed —

| seat 4's rim, 380 px | mean | strongest period | ratio to background |
|---|---|---|---|
| shipped code, no chair held | 72.3 | k=4 at **0.67** | 1.07 |
| the same seat, chair held | 71.0 | k=7 at **16.50** | **4.13** |

which says three things at once. The dash survives real minification with a
quarter of its brightness as modulation. An unheld rim of the *same* mat at
the *same* brightness has no periodic structure at all — 0.67 against a
background of 0.62 is nothing, and that is the counter-test the duel could not
give, because there the only unheld mat was the local seat's and its rim is
clipped at its ceiling, which would read flat whatever was done to it. And the
**mean survives**: 72.3 against 71.0, 1.8% apart, which is the mean-of-one
property holding in the shader at the density it is for rather than only in
the generator a test can measure.

And the mark is
**weakest at the rim's outer contour** — 33 levels across the outermost bright
row against about 62 two rows in — so where the rim saturates it reads as a
scalloping of the glow rather than as breaks in the silhouette, and the
silhouette is what is read from across the table.

The cause of that is the **clamp and not `MAT_RIM_FALL`**, which was the wrong
diagnosis offered before the photograph: at the outer edge the crest is cut
off at 1 while the trough is not, so only half the gain survives there.

It is left as it is, and that is a deferral rather than a settlement — **#95**
holds it. Seven levels of modulation is under the twenty a still mark on this
table already swings from its own ink, so in the saturated case the contour is
at or below the noise floor and only the coherence of the pattern carries it.
Whether that is good enough is a thing to be *looked at* by whoever is sitting
at an eight-seat table, not decided from a duel's screenshot. Deepening the gain would clip the *base* rim too and cost the
mean-one property, which is the thing keeping the mark out of the brightness
ladder; dashing `running` harder than `border` is the change that would buy
the contour back, and it is a second constant nobody has needed yet. The
saturated case is also the rarer one for a held chair, because the house
answers the moment it is asked.

Measured on a 512 × 196 mat: along a straight run of rim an ordinary mat is
flat to the last bit, and a held one swings 0.141 to 0.475 about the 0.310 the
plain one holds. Over the whole mat the net comes to 1.3% of the light the
gain moves about rather than 0%, and that is geometry — `turn` is an angle
normalised by the mat's aspect, not an arc length, so the corners weigh a
little differently from the sides.

## The former mana strip and menu measurements

**The mana pool is the same strip on the other side.** *"Der Manavorrat soll
auch ein repositioneng bekommen. Es soll symetrisch zum Tray aussehen nur auf
der linken Seite"*, so `ledge::strip_node` is now one function
and both attachments spawn it — the four numbers that decide a strip's shape
(height, the pixel of overlap with the lip, the corner and the inset) live one
level up from either, and the whole of the difference is which side is
`EDGE` and which is `Val::Auto`. A copy in the second file would have been
symmetric on the day it was typed and only then; a strip one pixel taller than
its twin is visible at a glance, which is exactly the kind of drift a shared
constant is cheap insurance against.

What moved is *which* sweep it has to survive, and that is the half worth
writing down. The pool has always been retained — a mana that arrives is drawn
arriving, and the shelf's own children are despawned on every sentence, so an
entry that came and went with the question could never be seen to pop. It was
a retained child **of the shelf**, exempted from `sync_ledge`'s rebuild by
marker; it is now a child of `HudRoot`, exempted from `sync_overlay`'s sweep
by marker, which is the bargain the drawer and the tray already had. The
argument did not change and the node it hangs from did.

It stands at `Z_TRAY` with the tray rather than at `Z_LEDGE` with the drawer.
That is a judgment by symmetry with an argument of its own: a maximised sheet
reaches across the whole band, and the mana a player is holding is most worth
reading exactly while they are spending it — which is when a zone dialog may
well be open in front of them.

**It grows out of the shelf and folds back into it**, rather than being put
on the screen and taken off it. `StripZoom` is the tray's own pair one level
down — a `t` and which way it is going — and `grow_the_pool` is the only
thing that touches the strip's `Visibility`: it shows it on the first frame of
an arrival and hides it on the *last* frame of a fold, so the strip is never
taken away around a movement of its own that has not finished. The anchor is
the one number that is not the drawer's: `motion::from_bottom_left`, because
a node pinned at the left margin that shrinks toward its own middle slides
right as it grows, and the pool would arrive sliding out from under the
sorting buttons instead of out of the shelf.

Photographed with the clock stopped (`/pause`, then `/step` a counted few
frames at a time), the arrival is 52 physical pixels tall on its first frame
against 60 at rest, and 210 wide against 239 — 0.867 and 0.879 against the
0.88 `ZOOM_FROM` asks for. The two numbers that do **not** move are the point:
the left edge is at 24 and the bottom at 1701 in every frame of both
movements, where the drawer's `from_bottom` would have started the strip 14 px
to the right of where it ends.

That movement is also where the harness's still clock stopped being free.
`bar_of` runs with no time in it, which is right for everything that is a
layout and wrong for anything with two movements in series: the strip cannot
start folding until the last pip has finished fading, and a pip fades on
`delta`. Written without advancing `Time` the fold test read as a test,
passed, and asserted nothing — it survived a `grow_the_pool` that hid the
strip the instant the pool emptied, which is the exact fault it was written
for. It walks the two movements through in order now, each with the clock
pushed past its own span.

**The hand's sorting buttons took the shelf's left column, and got smaller.**
*"Dafür verschiebe die Hand Sorting Buttons in der Actions-Bar ganz nach links
und mache sie etwas kleiner"*, which is the other half of the same request:
the pool's 365 px of reservation left the shelf with it, and the tools moved to
`EDGE`, quieter and lower than a row of answers. They had words then, and
`arrange` was fed what the wider language took: 312 px at a window wide enough
for all five and 128 at one that cycles through them, against 675 and 510
before.

A reservation is not a refusal. §2.3 will not centre the question between its
neighbours, so that it does not move when one of them changes *inside* a
question. How many sort buttons stand is the window's width and the hand
playing it, and neither moves while a question stands.

### The menu

Photographed with the clock stopped, three frames into the arrival the panel
is **552 physical pixels wide and 239 tall**, against **544 by 236** at rest —
and its right edge is at 3431 and its bottom at 1700 in both. So the corner
its button is in holds still to the pixel while the panel comes out of it, and
544 is exactly `2 · MENU_W`, which is what says the thing measured is the
panel. The 1.0147 it is drawn at there is the **overshoot**, not an
unfinished arrival: `opening(3/60 / 0.16)` is 1.0142, and `ZOOM_BACK`'s whole
point is that the curve passes 1 and comes back.

Two things about measuring it are worth more than the numbers. The first
attempt matched on the panel's ground colour over a loose window and got 871
wide with its right edge at 3395 — the hand's shelf has that same ground, so
what came back was the shelf, and it was committed before anyone held it
against `2 · MENU_W` or against `2 · (1728 − EDGE)`. Either check would have
refused it in one line, and one of them was already contradicted out loud: the
same reading said 0.986 while the narration beside it said the overshoot was
visible. And a **whole-window** diff cannot stand in for the tight crop:
`/pause` stops `Time<Virtual>`, which every movement here reads, but a
shader's `globals.time` runs off the render clock — measured, the felt away
from the panel differs by up to 52 levels between two frames separated by a
`/step` — so a diff of the window answers "everything moved", and a threshold
under that floor quietly reads the noise as the thing.

**Writing it found that the sweep's exemptions were held by nothing.**
`sync_overlay` spares six markers under `HudRoot`, and taking the tray's, the
pool's or the menu's condition out left all 27 tests in `hud::overlay`
passing. The reason is that the sweep leaves no hole behind it: a strip
despawned there is spawned again by the branch that rebuilds the root, on the
same frame, so the count is one either way and the picture is right on the
next frame. What is actually lost is the `StripZoom` or `MenuZoom` that was on
the **old entity** — a movement stopping dead mid-flight, not a node
disappearing, which is the one symptom a count can never see. The test that
reads as though it covered this checked the shelf and the drawer by identity
and the three strips not at all; it is
`the_shelf_and_its_attachments_outlive_a_rebuild_and_nothing_else_does` now,
checks all five, and fails for each of the three exemptions taken out.

## Passive input on Windows

At 150% scaling the client opened maximised and at 1280 × 800 logical
pixels on the selected display. Resizing kept the window on that display.
Three virtual moves, resizes and a click on Play offline left the system
pointer and foreground window unchanged. Monitor index 999 was refused
before any window appeared.

## The dial at six seats

Measured at six seats at rest (30
frames), the two shaders swapped in one process (`dev-reload`), interleaved:
1708 × 938, GPU 275–279 ms/s with v7's, 271–275 with dial-v2's (the stones
found by bearing pay for the rest); 844 × 390, 92–97 against 96–97 (+2 %).
Process CPU at rest is unchanged (19.6–21.6 % against 19.8–24.8 %, two
binaries interleaved). Under reduced motion two screenshots of a table at
rest 2 s apart are byte-identical; an ungated clock injected into the tip's
breathing changes 1 948 pixels of the face.

## Card text at four preview widths

  **Interface fit**, laid out by bevy over the whole pool
  (`how_much_of_the_pool_runs_over_at_the_floor`, run by name; it asserts
  that every face fits or shows its scrollbar): English, 3287 cards, runs
  over at 231/308/384/480 px on 4.1/0.1/0.0/0.1 %, at 308 px on 0.0 % at
  step 1 and 0.8 % at step 5; German, 2920 cards, 10.7/0.2/0.0/0.3 %, and
  0.0/2.5 % at steps 1/5. Before WP6 (rules from 15 px, a text box 26 % of
  the face) the same runs at 231/384/480 px gave English 34.2/2.6/0.0 % and
  German 48.3/7.1/0.4 %. The model misses by a line on one
  German card (Voice of Resurgence, whose hyphenated compound bevy breaks
  where the model does not), and its bar then comes a frame late. The
  twenty longest English texts filled 25.8 % of a 308-pixel face and all
  twenty scrolled; they fill 54.1 % now and two scroll
  (`how_much_of_the_face_the_longest_texts_fill`).
