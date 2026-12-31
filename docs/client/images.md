# Fetching and keeping card pictures

[Documentation](../README.md) › [Client](../client.md)

**What this is.** Where an image comes from and how long it stays. **Normative.** **For** players and developers.

**In short.** A card remains readable while its picture loads. Keep a request tied to the face and printing it was made for so a late reply cannot replace another card.

**Where the bytes come from is one process-wide setting.** By default the
Scryfall CDN; when `GET /auth/config` says `art_cache`, the gateway's own
mirror instead (`images::use_art_base`, and `docs/protocol/catalog.md` §"Card
art (GET /art/…)" for the route). A setting rather than a parameter,
deliberately: the places that turn a printing into a picture include pure
helpers in the deck builder and the lobby preview that have no resource to
read, and threading a base URL through all of them would spread the knowledge
instead of containing it. It is told rather than guessed, because a gateway
with the mirror off answers 404 for every printing and a client that assumed
wrong would draw a table of constructed faces.

The gateway is asked at sign-in, so a client launched straight into a game with
a `SeatTicket` (`dev-table`) never asks
and keeps the CDN. That is the correct fallback rather than a gap: the pictures
still arrive, they are simply not the gateway's copies.

**Both schemes have to be registered.** A scheme with no asset source does not
fail the way a missing file does: the request never leaves, the load never
settles, and `textures::Failure` never hears about it. The table draws
constructed faces on grey slabs and looks like a slow network. A native client
registers both through its own reader (below); a browser gets them from bevy's
`http` and `https` cargo features, which only the wasm build turns on.
`textures`' `a_card_picture_can_arrive_over_either_scheme` is what stops the
pair being trimmed to one — because a development gateway is
`http://127.0.0.1:28766`, so `https` alone means every picture disappears the
moment a client signs in and adopts the mirror, while an unsigned-in client on
the CDN goes on looking perfectly healthy. That asymmetry is what made it look
like a card bug for a week.

**A native client fetches art through its own reader (#250, `artreader.rs`).**
Bevy's `web_asset_cache` kept its cache in `.web-asset-cache` under the
*working directory*, and `save_to_cache(..).await?` failed the load after a
download that had succeeded (bevy_asset 0.19.1, `io/web.rs`). A macOS app
started from Finder or the Dock runs in `/`, so every card drew its text face
and the log said only `No such file or directory`. Measured: the same binary
and config drew no art started from `/` and all of it from any writable
directory. `ArtReaderPlugin` now registers the `http` and `https` sources
before `AssetPlugin`, and:

- caches in `$XDG_CACHE_HOME/baylee/art` when that is set, else
  `~/Library/Caches/baylee/art` (macOS, iOS), `%LOCALAPPDATA%\baylee\art`
  (Windows), `~/.cache/baylee/art` elsewhere, and the app's cache directory on
  Android. It never uses the working directory;
- treats the cache as optional: a read or write that fails is one `WARN` per
  operation and error kind, and the downloaded bytes still load;
- names a cached picture by the SHA-256 of what is drawn, the URL's path below
  its base (`images::art_path`, the printed back's two shapes made one), and
  writes it to a `.part` that
  is synced and then renamed into place, so a crash cannot leave half a JPEG
  that fails to decode on every later launch;
- asks only under `https://cards.scryfall.io/`, `https://backs.scryfall.io/`
  and the art base in force (`images::art_base`, which is the gateway mirror
  after sign-in). Anything else, and any path containing `..`, is refused with
  an error naming the host before a request is sent;
- follows no redirect, and a non-success answer (a 3xx among them) is an error
  and never a picture, since a redirect could leave the allowlist;
- sends `baylee-client/<version>` as its User-Agent, gives up connecting after
  10 s and on the whole request after 30 s, reads at most 16 MB, and trusts
  certificates the way the system does (`platform-verifier`, as bevy's reader
  did).

A cache that bevy's reader left in `<repo>/.web-asset-cache` is simply no
longer read: pictures are fetched again, once, into the new place. So it went
with the cache's own old names, the hash of the whole URL (until):
they cannot be turned back into a path, so they are fetched again, and the fill's
next listing removes them, since nothing reads them and they would eat the
budget. The new names end in `.jpg`, which is how a listing tells them apart.

**A gateway answers for its own table only.** A gateway may
answer any valid picture for a printing, and a hostile one would, so nothing it
served is drawn anywhere else. Scryfall's own answers lie on one shelf
(`art/shelf`), which the fill writes and every gateway may read, and a mirror's
lie on a shelf of its own (`art/shelf/mirrors/<digest of its address>`). A picture is
looked for on Scryfall's shelf first, then on the mirror's. Two gateways download
the same picture twice; that is the price, and it is accepted. Pictures filed
before this say nothing of where they came from, so they are cleared at the next
start and fetched again. Card text works the same way: its documents are per
language and gateway (`card-text-<lang>-<digest>.json`), or Scryfall's alone
(`card-text-<lang>-scryfall.json`), and changing gateway starts over from that
gateway's.

## The cache fills itself
`client-core::cachefill` decides and `crate::cachefill` does: a few threads of
its own, the HTTP and the disk. It fetches what the deck builder and the table
will ask for before they ask, so a first scroll through the pool and a first
hover find their pictures on disk.

*What it fetches*, read off what a draw reads: every card in the compiled
registry, the ones this build does not play yet too (the
builder lists them and a player looks them up; until then it was
`Coverage::Implemented` only), at the printing a row that picks nothing shows,
in two rounds. First `small`, front and back, which is what a row and the table
draw. Then `normal`, which is what a preview and the card window draw.
The common printed back is fetched once at `normal`. Each round starts
with basic lands, then cards this build plays (`Source::playable`), then the
rest, each in the builder's own list order (`Sort::Name`). Printed tokens
and emblems follow in both sizes. They use the table's printing IDs, and
several tokens sharing a printing require only one download per size.
Pictures of those objects and of reverse faces count in the file total,
while each card contributes just its front to the round's card count.

The former default of 2 GB could stop a download partway through the
second round. The percentage counts files while the limit counts bytes.
At 13.6 kB per thumbnail and 97 kB per preview (one sample), 28 000 fronts
alone need about 3.1 GB. File sizes vary, and mirror shelves use part of
the same allowance. The test
`the_default_covers_the_current_pool_backs_tokens_and_emblems` checks the
actual compiled pool and reports an estimate without contacting the CDN.

Left out, with the reason. `GET /printings` and `GET /pool` are a gateway's, and
none of the fill reaches a gateway, so the builder's first opening still waits
for `/pool` as it did. `GET /catalog/text` is not read by the builder at all,
which takes its text from `/pool`. A card's other printings are many times as
many pictures, for a dialog opened now and then. Those printings and deck
art bands load on demand. Objects without a known printing keep their
locally drawn face.

*It goes straight to Scryfall*: `cards.scryfall.io` and `backs.scryfall.io`,
only after sign-in and while online. No fill traffic reaches a
gateway, the fill shows no session, and its URLs are built from ids the client
holds, so there is no call to `api.scryfall.com` either. That works because the
name of a cached picture does not depend on the host: `cachefill::plan_with_extras` builds
with the functions a draw uses, `artreader::fill_one` is the reader's own
allowlist, `download`, limits, User-Agent, `key` and `store`, and the mirror's
path is Scryfall's. Its bytes go to the file and no further: nothing is decoded
and nothing is uploaded, which is why the frame never feels it.
`the_plan_holds_what_a_row_a_preview_and_the_table_ask_for` holds the join
against the real row, preview and print-table code, and
`a_picture_filled_from_the_cdn_is_drawn_after_sign_in_with_no_request` fills a
cache from one server on loopback and draws every picture under another's
address, asking neither. A client started on a seat ticket has no lobby and
fills nothing, and neither does a `dev-control` build, because a harness's run
has to stay measurable and a driver must not start bulk traffic.

*What is wanted goes first, and nothing is in front of it.* A wanted picture goes
as it always went: no queue, no pace, no slot. It only tells the fill it is on
its way (`Courier::wanted`). The fill starts nothing while one runs and for
750 ms after the last, and a fill request already running gives way between two
16 kB reads of its body and goes back to the head of the queue. Measured on
loopback, the fill's requests taking 750 ms and a wanted picture 30,
`a_running_batch_adds_almost_nothing_to_a_wanted_picture`: on a Mac at work a
wanted picture took 49 ms with nothing running and 56 ms beside a running batch,
the worst of seven 61 ms. Thirty wanted pictures at once beside a fill all reach the server
within 13 ms of each other (`wanted_pictures_have_nothing_in_front_of_them`).

*How fast.* `*.scryfall.io` has no rate limit (`docs/legal/images.md` §3), so
the fill has none either, only a cap on requests in flight, out of courtesy and
for the player's own line: 1, 2 or 3 by pace, 2 by default. Within it the next
picture starts when the last is done.

*When a server objects.* `Retry-After`, seconds or a date, keeps the fill away for
as long as it says, up to an hour. A retry or a settings change can check
the disk again but must still wait before the next request, even if a reply
arrives after its plan was replaced. A 429 or 503 that names no time costs it at
least a minute; other failures wait 2 s, doubling to 5 min, a quarter of that
stretched per client so a server coming back up is not asked by everybody in one
second. Eight failures in a row stop the fill with the reason, and a refusal
(401, 403, a redirect) or sixteen 404s in a row stop it at once. A stop lasts
until *Try again* or the next start. None of this touches a wanted picture.

*It rests.* Any `DuelPhase` but `Closed` is a table, a replay's among them, and
from that moment no fill request starts and no cache is listed, and a request
in flight gives way to the table's own pictures. It goes on by itself. A

## Pausing and resuming downloads

Pause lasts for the run. Nothing about the fill is stored: on every start, and
whenever the reach changes, it lists the cache and plans around what is there
(an empty file is missing, as the reader says). The listing also clears a
`.part` over an hour old.

*Disk limits.* The background download stops at the device limit (1, 2, 5
or 10 GB) or when the volume has 2 GB left. A device without a saved limit
starts at 5 GB. Existing limits remain in force until the player changes
them. The workers check space when planning and every minute, including
pictures fetched on demand. A draw can still fetch and keep a picture.
On Windows the volume lookup handles verbatim drive paths. A temporary
file lock on the final rename allows four short retries on the worker
thread, reusing the synced file. A persistent write failure stops the fill.

*What the player sees*: Settings › Network & Gateway, device rows
(`ClientSettings::card_fill`). Desktop fill starts on. It rests during a game and stops at
its budget. Switching it off keeps the pictures already cached.
Nothing is filled before the sign-in or offline; there the shelf, the builder
and the table fetch only what they show. A
browser caches for itself and a phone's data plan is not spent behind its
owner's back, so neither is offered it. Under the switch the state and its
reason, a bar, cards done of this round's, bytes, time at work, the current speed
(the last 10 s), the time left (the last minute's pace, said only while it runs)
and the cache's size against its budget (`lobby::card_fill`, written in place
twice a second, like the update card, and not read during a game); then Pause,
Resume or Try again, *Empty the cache* (two presses), and the three choices.
The bar and percentage count pictures on disk. A provider miss leaves
the bar below 100% and the control available in amber for another attempt.
Hover shows the active round, cached and planned files, pending and missing
pictures, disk budget, speed with a 24-second history, and estimated time
remaining. It indicates when a foreground image has priority. The estimate
disappears if no new picture has arrived for ten seconds. Clicking pins the
panel and shows active requests, pictures and bytes downloaded during this
run, elapsed time and free disk space where known. The panel offers Pause,
Resume, Try again or an explicit increase of a reached budget, and a shortcut
to the network settings. Increasing the limit checks the cache again and
resumes with the missing files. The panel keeps its own UI tree while the
readings and lobby update.


Board cards are fetched `small` (146×204); only the focused card is fetched
`normal`. That is the difference between ~36 MB and ~400 MB for a large table.
A byte-budgeted LRU (`TextureBudget`) decides evictions; the browser budget is
deliberately below the desktop one and the ordering is checked at compile time.

## Loading the right size

**Everything the board draws is one size, and the hover preview is the
exception.** The stack panel used to ask for `normal` — for a card it draws 66
logical pixels wide — which made a spell cast out of a hand the player was
already looking at fetch its art a second time and draw the constructed face
until it landed. `board.rs` now asks `small` everywhere; the only key at the
readable size is the one `hud::overlay` rewrites for the preview, which is also
the only place drawing a card big enough to need it.

The duel preview wears one keyboard hint, and only where it says something
about the card (replacing a 34-pixel footer under every
preview that named Shift and Alt): a small pill under a card that has another
face, or a half read the other way up, naming held Shift and what it shows
(`hud::preview_keys::turn`). A card with neither wears nothing, and Alt/Option
(the alternate view) is written in `docs/keyboard-map/mouse.md` §"Mouse". The
pill uses the Shift mark on Apple platforms and a named keycap elsewhere,
drawn as simple UI geometry so a missing glyph cannot erase it. It keeps its
orientation while the card turns, is part of the preview's bounds above the
hand's action ledge (the panel is sized with its room before the card is, so
the card keeps its aspect ratio), casts no part of the card's shadow, and does
not intercept the pointer.

**The preview comes up and goes away** (`hud::overlay::pop`).
It rises from the card it describes: from `motion::ZOOM_FROM` to full size on
the HUD's opening curve in `motion::ZOOM_IN`, 12 pixels short of its place
towards the card or pointer, while the shadow under it widens from a contact
shadow to the height it is held at, with a breath of moonlight round its
edge. When the pointer leaves, it sinks back towards the card over
`motion::ZOOM_OUT` and is then gone. One preview handed straight on to the
next card (the pointer running along a hand) does not open again: that is one
panel showing another card. The opening's clock is a resource
(`PreviewPop`), so a preview rebuilt while it opens carries on from the pose
it had; a leaving preview's nodes are handed over by the rebuild
(`PreviewLeave`) instead of being swept, and give up their bounds, their
resize handle and the pointer. Only nodes move and only the shadow changes:
nothing is drawn on the print and the print is never faded
(`docs/legal/images.md` §3). With `reduce_motion` the preview stands and goes
at once, and a preview at rest is written by nothing
(`a_preview_at_rest_is_not_written`). For a double-faced card, including one
in hand, Shift requests the reverse of the selected printing. Both faces
retain that printing's language and finish. This inspection gesture does not
change the card's state on the battlefield.

**A card is shown the way it is read, and a picture is a picture of its
card**. A rules face is not a picture: an Adventure cast
as its Adventure, a split card's right half, a prepared spell and a flipped
card are face 1 of one piece of cardboard, so `ImageKey::of` /
`Face::of_card` draw them from the front and only a card in
`baylee_cards::sides::has_back_image` reaches Scryfall's `back` shelf (the
client installs that table with `images::know_second_pictures`). Scans are
always portrait, so `sides::quarter_turns` (generated with the sides table,
from the layout and the type line) says how each face is turned to be read:
a split card or a Room `[1, 1]`, a battle `[1, 0]` (its back is an upright
creature), a flip card `[0, 2]`, an Aftermath card `[0, 3]`. The duel's
preview, the deck builder's hover preview and the card window stand such a
picture in its reading (`flip::Reading`): one lying across gets a landscape
box and is turned into it; under Shift a card whose halves read differently
rotates to the other half instead of showing a back, and a split card, whose
halves read alike, does not move; a card with a back still turns over, and a
battle turns from sideways to its upright back. The frame keeps its box, and
a card turned across it is scaled to fit (`flip::fit`); `reduce_motion`
snaps. A constructed text face is never turned, and the table and the stack
draw every card as it lies.

That preview reads a size nothing else does, and it asks at the instant the
pointer arrives — too late to fetch. So `Preload` warms `normal` for the local
hand and the local command zone: the two zones the preview can point at that
the rules keep small (a hand is about seven cards, CR 514.1; a command zone at
most a pair). A battlefield has no such bound, and eighty permanents at 1.3 MB
each would spend the whole browser budget on a convenience and then thrash it —
so hovering a permanent still fetches on the spot.

**What is drawn during that fetch was the wrong thing.** `wants_face` answers
"is this key's art here yet", and with the answer "no" the preview drew the
*constructed face* — the text card, which reads "Rules text unavailable"
wherever the catalog is not wired up. So hovering an opponent's land produced
a paragraph of apology for as long as the download took, every single time,
which is a worse picture of a card than a slightly soft one. The preview now
falls back to the `small` art the board is already holding for that same
permanent: `stopgap` is taken only when the big key has *not* arrived and the
small one has, the full-size fetch is still started (asking is what starts
it, so a preview that settled would never sharpen), and `CardLook` is built
from whichever key is actually being drawn — a look naming one texture beside
a handle holding another would hand the same material two different images on
consecutive frames. The constructed face keeps its two real jobs: the
modifier held, and a card whose art is nowhere at all.

**Two things in that path could not recover, and both were invisible.** The
preload queue was built on the first frame a view existed — when the
battlefield is empty and every printing but the player's own deck is still a
hole in `GameStatic.prints` — and never again, so nothing a seat *earned*
during the game was ever warmed. And `CardTextures::failed` had no way out at
all: a printing asked for before its print entry arrived was recorded as failed
and stayed that way, so an opponent's land could draw as a blank rectangle for
the rest of the game. The set now records *why* (`Failure::Unresolved` vs
`Failure::Load`), and the two come back by different routes because different
things change their answer: a new print table forgives an unresolvable printing,
because a print table is the only thing that can resolve it; a failed fetch is
retried on a timer, three times, four seconds apart.

That second one was very nearly shipped as permanent, on the reasoning that a
URL which answered with nothing would answer the same way next time. **The
measurement says otherwise.** One offline game recorded two load failures while
a plain `curl` of all 194 printings of both decks returned 200 for every one of
them — the fetches were transient, and a transient failure believed the first
time is a card drawn blank for the rest of the game, which is what the player
reported. The attempt count is what keeps the other case honest: a printing
whose art really is gone costs three requests in a game, not one every four
seconds forever. The unresolvable path also logs now; it was the silent one,
which is the whole reason all of this hid.
