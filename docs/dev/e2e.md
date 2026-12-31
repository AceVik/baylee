# The client's end-to-end tests

[Documentation](../README.md) › Working here

**What this is.** Desktop tests using a real client and its loopback
harness. **For** developers changing what players see or press.

**In short.** Run `cargo dev e2e` with a test name to limit the run.
Check the display before starting. Each test opens a window and checks
input and output through `dev-control`. Make sure every client exits,
including after a failure.

## Running a test

See `docs/client/harness.md` §"Driving the client without its window"
for the harness. On the owner's Mac use the OLED as directed in
[the workspace rules](../../AGENTS.md). Select it explicitly since the
default can be a different screen.

```bash
cargo dev e2e                          # build the client once, run every test, one client at a time
cargo dev e2e house_game               # only tests whose names contain a filter
cargo dev e2e --no-build --jobs 2      # the client the last build left, two clients at once
cargo dev e2e --monitor primary        # explicitly use the primary display
cargo test -p baylee-client-e2e        # the framework's own unit tests; no window (the gates run these)
```

The tests open windows, so they are `#[ignore]`d: the gates compile them and
run only the framework's unit tests. `cargo dev e2e` is local, like the
development features (`docs/dev/commands.md`); CI does not run it. Run it
after a change to anything a player sees or presses.

## Safety, and what a run leaves

Every client gets configuration, cache and data directories of its own
under `target/e2e/<run>/<test>/`, a free loopback port, a passive window
at scale 1 (`BAYLEE_DEV_PASSIVE`, `BAYLEE_DEV_SOUND` empty by default,
`BAYLEE_DEV_SCALE=1`), a two-minute idle exit as the backstop, and
dead loopback addresses for the gateway and the updater: without
`BAYLEE_GATEWAY` a client takes the production gateway even when it only
plays offline. The client can probe saved gateways with an anonymous
`GET /info`. It waits while the Central choice is pending
(`unasked_gateways`). The framework refuses any click on
the card of the production gateway (`Screen::refuse_a_real_gateway`, by what
`/state.account.gateways` says of each card: `official`, `local` or
`other`), so no test signs in there. The card
images come from Scryfall, as in every client.

A client built with `dev-control` opens a LAN party for this computer only. A second
client comes in at `127.0.0.1` with the code from the first one's page, and no system asks
anybody whether the program may be reached from the network.

The signed Advent scenario uses an owned PostgreSQL 18, a loopback Central and
gateway, a synthetic account and an invented campaign. Build the client with
`cargo build -p baylee-client -p baylee-engine-local --features dev-control`, then run
`cargo dev central client --advent --monitor INDEX` with an eligible
display. This driver accepts a positive index or `builtin` and rejects
`primary` and an explicit `0` (see [display selection](../../crates/baylee-dev/src/central/client.rs)).
If the required monitor is at index zero, this driver cannot target it
by index. Check the mapping and the workspace rules before launching.

The driver visits the calendar, asks for a hint, retries a losing line, wins,
collects and equips the reward on one of two private decks. It checks the
live shader phase, stable button geometry, 24 door numbers and restored
equipment on a fresh login. It also opens the calendar with Tab and Enter
and closes it with Escape. The run captures the lobby entry, mosaic, puzzle,
reward, equipment and gallery, plus the native ranked board for visual
comparison. It checks each capture for contrast before leaving the screen.
For a private visual review, `BAYLEE_CENTRAL_ADVENT_UI_HERO` can point to a
local calendar illustration. Keep those captures outside version control.
Run `BAYLEE_CENTRAL_ADVENT_UI=1 cargo dev central integration`
to exercise the same synthetic campaign and signed account without a window.

Set `BAYLEE_CENTRAL_RANK_COLLECTION_UI=1` on the native Advent command to
exercise ranked cosmetics. Two synthetic players start one confirmed game
short of Gold II. The host runs their match and reports the result to Central.
The client opens the newly earned sleeve and playmat, equips both on the
winning deck and verifies the saved selection and unchanged deck Elo after
a fresh login. The rewards in these captures use synthetic artwork.

A test's client is closed when the test ends, also on failure, and its port
proven closed; `cargo dev e2e` then checks that no process of the run's
client is left and kills and reports one that is. A test process that
aborts (not panics) leaves its client to the idle exit.

A failed test leaves `failure.state.json` (the reading, as a recording),
a screenshot, `client.stderr.log` and the client's configuration in its
directory; `across` leaves one of each per size that failed. A recording
reads back with `Screen::from_recording`, which is how the unit tests run
the layout checks on real screens (`tests/fixtures/`), each check shown to
fire on a fault injected into a recording. When `/state` changes shape,
`cargo run -p baylee-client-e2e --example record_fixtures` records them
again from a dev-control build. Recordings hold no secret; keep it so (no
signed-in client's reading goes into a fixture).

One client at a time is the default (`--jobs`, `BAYLEE_E2E_JOBS`): every
client is a window and a GPU context, and a test timed out under load
proves nothing. The window opens on the built-in display on macOS
(`BAYLEE_E2E_MONITOR`; the launch checks `/monitors` agrees) behind the
owner's windows. A capture raises it temporarily without focusing it. If
Metal withholds the first drawable behind other windows for 250 ms, the
passive harness also raises it briefly to finish the startup handover.

## Ranked results

`ranked_result_separates_player_and_deck_notices` finishes a local house
game with a synthetic settlement. It checks both Elo changes and captures
the player's division change on the result sheet and the deck's league
change after exiting. Each notice is captured with its previous crest,
during the transition and with its new crest. Both names must stay legible.
The fixture requires an offline seat and the passive
ranked loopback harness. It never queues a match.

## Reproducing desk and puzzle regressions

| Filter for `cargo dev e2e` | What it exercises |
| --- | --- |
| `emperor` | Photograph the two rows before and during the local general's attack at 1920 × 1080, 1366 × 768 and 844 × 390. Check the wide range default and the defending seat. |
| `log_assistant_survives` | Drag and resize the live log, open the assistant, concede with cards on both sides, check the results log and return to the offline lobby. Set `BAYLEE_E2E_VIDEO=1` for two short clips of the transitions. No external AI request. |
| `keep_watching` | Concede in a three-player free-for-all, see two mats and another live turn without another player's hand, stop watching or leave immediately. `BAYLEE_E2E_VIDEO=1` records the change in seating. |
| `touch_sizes` | Every place of the shell and a turn at the table under a finger, photographed at 844 × 390, 915 × 412, 1180 × 820 and 1440 × 900. A full table of four and a fight of two and of four players are walked by finger. On the two phones the area that takes a finger is held to 44 points (36 where controls stand close), a control with one line on it is drawn 40 high at most, and each letter is held to 11; what misses this is listed in `too-small.txt` beside the pictures and fails the test, unless `BAYLEE_E2E_SIZES=report` |
| `pad` | Go from the front door over the settings, a deck and the house's page to a first hand with a controller alone, at a desk and on a phone; open a table; choose the pictures and the button that confirms; photograph the prompts for all four kinds of buttons; play a whole duel against the house, at a desk and on a phone; go round the parts of the table, its menu round the stick, the ring of the skip and the game menu (`docs/client/input.md`) |
| `table_shelf` | Photograph the table's shelf, the whole window and the shelf alone at 1:1: asked and not, both switches off, one on, both on, paying, choosing targets, each sort order, each tooltip, eight seats with the chat's door, and under a finger, at 844 × 390, 1280 × 720, 1920 × 1080 and 3840 × 2160. It checks that the switches keep their place in every state and answer nothing when pressed, and that a tooltip has its two texts, stays in the window and off its icon; whether it looks right is for the eye. |
| `report_review_wait` | On a German client, review a report, go back, then submit to a one-use loopback fixture. The test captures the draft, confirmation, wait and receipt. |
| `personal_gifts` | Stage two personal gifts at the front door, enter the offline lobby, close them one after the other, then restart: neither comes back. |
| `gateway_activity_cache` | Open the gateway summary, hover and pin the image-cache readout, then reproduce the budget stop. |
| `updater_progress_retry` | Check updater control positions, retry and pause with simulated downloads. |
| `ranked_keeps` | Check the six mana filters and automatic deck rating through selection, queueing and cancellation. Follow the same recorded Gold II deck into the ranked picker, the profile book's list of decks (its score in the row and on the facing page) and the host's seat picker. The local fixture supplies the rating and queue replies. |
| `deck_mana_filters` | In offline Play, check the alignment of the personal and template tiles, combine colours, switch to colourless and verify the keys stay in place and the profile book's list of decks keeps its own filters. |
| `ranked_loading_plates` | Check the separate player and deck divisions, the opponent's public deck details and both frame sizes on a synthetic 1v1 loading cover. |
| `ranked_own_book` | Open the own profile's book from the table, turn to its decks, awards and games with the digits and leave it with Escape. |
| `ranked_updates` | Publish a new leader on the first open ladder. Check it updates without input, a blank interval or a moving header. |
| `the_ring_tempts`, `a_dungeon_is_walked` | The Ring tempts four times by the house's table: the circle on the plate and the chip, its level, the plate's sheet and the bearer's preview (`/state.journeys.ring`); and the Lost Mine is walked on its map with the mouse, the keys and a finger, on a desktop's window and a phone's (`/state.journeys.map`). |
| `mana_choices` | Switch Dismember's two Phyrexian symbols to life on the pay row and with `Q`, then strike Gut Shot's only Mountain: Pay sends nothing until the symbol is switched. Click a Forest under three Great Divide Guides and a Chromatic Lantern: five colours and nothing else, and one line in its preview. Photographed at three window sizes. |
| `protection_borders` | Deal Mirran Crusader, Tolarian Terror and Sword of Fire and Ice, equip the Sword, and check the layers and colours of the borders drawn on the table and in the preview (`/state.cards[].border`, `/state.preview_border`). |
| `trigger_dialog` | Photograph the sheet that orders a player's triggers at 844 × 390, 1280 × 800, 1920 × 1080 and 3840 × 2160: two, three with a choice, twins, twenty, sixty, an order that wins and one that loses, folded to its bar, its counts, a rule and the note of its answer, the list of what is remembered, tables of four and eight, the smallest and largest writing, other languages, and a finger, on a phone and at every other size. It also plays them: what goes on the stack is what the rows showed, for a player, for a rule over three turns and for a clock that runs out. In every picture no word lies over another, and a finger's targets are 44 points. Whether it looks right is for the eye. |
| `trigger_run` | Two Allies enter beside two Tuktuk Scrappers and a Hagra Diabolist: aim the six triggers together with a counted number of presses, remember an answer and see it given again; and the same run under a thumb on a phone. |
| `combat_stage` | Declare a flank attack, force a block and photograph the strike in slow motion. Verify damage and the two creatures' destinations. |
| `site_scenes` | The website's moving pictures, filmed only when `BAYLEE_SITE_FILM` names a directory ([media](media.md) §"Film a scene for the website"). |
| `dice` | Two, four and eight players roll for the first turn at 1920 × 1080 and two at 844 × 390, then a coin, a d20 and five d6 of real cards fall at a duel in both sizes. No throw lies on a card, a control or a name plate, and the opening hand is kept while the dice lie there. Every other walk starts with throws switched off (`Launch`), so none of them waits for a roll that is not its subject. |
| [`upkeep_dice`](#upkeep-dice-preview) | Roll every face of both dice at the same priority stop and check the results clear without advancing the game. |
| `ranked_page_searches` | Moving from the player ladder to a Highlander search, changing opponents during the countdown, cancelling on a narrow screen and showing a Commander result. All opponents are fixtures. |
| `room_team_drag` | Creating, transferring and dissolving two teams by dragging the seat controls. |
| `room_deck_warnings` | A seated guest sees the host's banned card and duplicate, each with its own reason. |
| `ban_lists` | The ban lists' page from the deck check on a made-up answer of `GET /bans`: a German desktop with its changes, another format and a search, `Esc` twice back to the check; and the page in a narrow and a phone's window. |
| `room_position` | The host handover, guest controls, seat exchanges, two aligned rows, eight teams and a reversible starting-position preview. |
| `door_eight` | Casting Giant Growth, choosing the Hawk, resolving the stack and attacking twice. The engine must report a win with the drawn Forest still in hand. Only then does the test stage a reward preview. |

These checks use isolated accounts or local games. The puzzle check does
not submit a win. The independent replay check runs with
`cargo test -p baylee-gamehost --lib door_eight` and also covers a refused
second mana click, two pump timings, two priority settings and both land choices.

### Whole games

`cargo dev e2e whole_` plays games against the house to their end and goes back
to the lobby, with keys only (`baylee_client_e2e::player`): a duel, a four-seat
Commander table in German while the window changes size, a Highlander duel in
Japanese with a deck saved in the run before, and a duel on a table with more
than forty permanents and a hand of twenty. A key that changes nothing for
ninety presses fails the test with the question that stood, which is how a
question no key answers shows itself. Each takes two to eight minutes.

### Losing the connection

The tests in `tests/lost_connection.rs` play on a local guest stack through a
wire they can break (`baylee_client_e2e::wire`): cut, so every connection
closes, or quiet, so nothing arrives any more. One plays a whole game over
four such breaks, the other closes the client in the middle and opens it
again. Without `BAYLEE_E2E_STACK_PORT` they are skipped, and a server that
takes accounts or has terms is refused.

```bash
BAYLEE_TERMS_PATH=off cargo dev stack up --no-client --gateway-port 28776 --state-dir target/wire-stack
BAYLEE_E2E_STACK_PORT=28776 cargo dev e2e lost_connection
cargo dev stack down --state-dir target/wire-stack
```

### The way back to the table

`tests/way_back.rs` needs the same stack and opens two clients. One gives a
game up and presses *Play again*; the other, already in the lobby, goes back to
the chair kept for it by the brass tab, the painted table, the key, the tab of a
client started again and the strip of a phone, one game each.

```bash
BAYLEE_E2E_STACK_PORT=28776 cargo dev e2e way_back
```

### An update beside a game

`tests/crowded_line.rs` needs the same stack. The client plays a game the
gateway hosts and downloads an update meanwhile, both over one line that the
test makes narrow and wide again (`wire::Line`). The download has to keep to
its rate while there is room, stand still when the game's frames come late, and
be as fast as before some minutes after the line is. It takes up to twelve
minutes and prints what the line carried in every second. The release is made
of zeros, is never finished and never installed; up to 1.2 GB of it lies in the
temporary folder until the test ends.

```bash
BAYLEE_E2E_STACK_PORT=28776 cargo dev e2e crowded_line
```

### Booster drafts

The two tests in `tests/booster_draft.rs` need the same stack. One opens a
draft of the newest set for eight, takes a card out of every pack with the
pointer and the keyboard in turn, hands the deck in, plays the first match to
its end and concedes the other six. The other closes the client in the middle
of a pack and in the middle of building, and opens it again.

```bash
BAYLEE_E2E_STACK_PORT=28776 cargo dev e2e booster_draft
```

### A walk through the lobby

`tests/lobby_tour.rs` walks through the lobby for somebody who watches: about
four minutes with a drawn pointer that glides, from the painted home over the
open tables, a waiting room with three guests and one deck that does not fit,
to two turns against the house and back. It needs the guest stack of the
section above. The home's name, rank and tasks are laid out by hand (`/seed`),
since a guest has none.

```bash
BAYLEE_E2E_STACK_PORT=28776 BAYLEE_TOUR_WINDOW=2560x1440 BAYLEE_TOUR_LANG=de cargo dev e2e lobby_tour
```

`BAYLEE_TOUR_SCALE=2` draws it at a Retina display's own sharpness, and
`BAYLEE_TOUR_PICTURES=1` photographs every stop. `BAYLEE_TOUR_PACE=0.2`
walks five times as fast, to rehearse, and `BAYLEE_TOUR_SPARE=1920x1080` is the
size it goes on at when the first seconds stay under 40 frames. `BAYLEE_TOUR_CACHE=<folder>`
keeps the card pictures from one walk to the next.

## Chat between real clients

`cargo dev central chat [filter]` proves that people can write to each other.
It starts an owned PostgreSQL 18, the pinned Baylee Central and a gateway, and
runs the tests in `crates/baylee-client/src/social/live/` against them. Each
client is a process of its own: the client's real lobby session, account
worker, social machine and disk, without a window. The tests give it orders
over its standard input and read back what a player would see.

- `history.rs`: private chat both ways, offline and later, a restart, a second
  machine and back, a wrong clock, a friend looked up or written to before they
  had chat, a friend's new vault with and without a verification by hand, an
  account without a name, a group of three, an account without any gateway, and
  what "Check chat" says.
- `tables.rs`: a table's chat with three people of whom one has old devices, five
  old devices that leave no room, devices from under an earlier tag.
- `old.rs`: a client of an earlier release and this one, both ways, what the
  earlier one had held back, and the earlier one over an archive and a disk this
  one wrote. These test nothing without `--old-client` and say so.

`--servers-only` holds the servers up and prints how to stop them.
`--old-client <path>` gives the tests that need one the test program of an
older client: `cargo test -p baylee-client --lib --no-run` in a worktree at the
tag of the release before prints its path. (0.5.2 has no such tests of its own;
the commit that brought them was put on top of its tag.) The run needs Docker or a native PostgreSQL 18, no display and
no credential store, and touches no server but its own.

## Upkeep dice preview

Run `cargo dev e2e upkeep_dice` to test the preview at a 1920 × 1080
offline table against the house. The test sets `BAYLEE_PREVIEW_DICE=1` for
its native `dev-control` client. On the owner's Mac, check the display mapping
first. When the PG32UCDMR is primary, use this command to listen live and
record four silent clips. Otherwise replace `primary` with the OLED's current
monitor index.

```bash
BAYLEE_E2E_MONITOR=primary BAYLEE_E2E_DICE_SOUND=1 BAYLEE_E2E_VIDEO=1 cargo dev e2e upkeep_dice
```

The test clicks **Würfeln** eight times, starting with **Hellsicht 3** and
**Blitz**, then **Grab** and **Leben +1**. It compares the first landing with
the cleared table to check for both the ivory body and the light engraving
on the black die. After the results clear, the same priority decision and
game sequence must still be present. The button cycles through
eight fixed pairs so a developer can inspect every face on both dice. There
is no automatic upkeep trigger or rules effect.

The run saves a still of each result in
`target/e2e/<run>/upkeep_dice_roll_at_the_house_table/`. The two options
work independently. `BAYLEE_E2E_DICE_SOUND=1` plays effects through the
client with music muted for listening to the impacts. `BAYLEE_E2E_VIDEO=1`
saves the first four throws as MP4s, covering every mark. Without video the
test also captures a still during the first throw. For full-resolution study
use `BAYLEE_E2E_VIDEO=dice-study` with audio off. It runs the first four
throws at one eighth speed. The log names each temporary recording directory.
Use the `virtual_us` timestamps in `frames.jsonl` to play the PNGs at game
speed. The recorder captures video only, even when the effects are audible.

## Planechase

The ignored `plane_review` tests use a passive offline client and its
local engine. Set `BAYLEE_E2E_CLIENT` to the dev-control executable and
`BAYLEE_PLANE_SHOTS` to a fresh directory. `BAYLEE_DEV_WORLDS` names a
directory of numbered 1280 × 720 trial JPEGs and the trial loop
`10.avif`. Beside it, `stills/` holds just the JPEGs. Use an isolated
profile and a display large enough for the UHD window.

Run the table library test
`planechase_spectator_reconnect_and_replay_back_two_planes` with
`BAYLEE_PLANE_FIXTURE` set to an existing output directory to write the
local record and its three positions. For the visual run set that variable
to the resulting `plane.jsonl`, keeping `plane.json` beside it. Run
`cargo test -p baylee-client-e2e --test plane_review -- --ignored --test-threads=1`.

For the signed run set `BAYLEE_PLANE_PACK` to the publisher's local
`public` directory and run just the `signed` tests. The driver starts
its own loopback server and supplies `BAYLEE_DEV_PLANE_PORT`. It serves
only the public plane path. Here `BAYLEE_DEV_WORLDS` supplies the two
trial mats. `BAYLEE_PLANE_ART` may point to a shelf of cached card JPEGs.
An offline draw never downloads a missing print. The driver also opens
each type of table with five lands, ends a game during a passage and
checks the glass with a missing film and a missing still.

The ignored table library test `packed_planes_on_loopback` takes the same
pack directory. It checks every slot, bad responses and the time to the
first decoded still at three line speeds without starting a window.

The row check measures the controls and the dealt cards in each offered
arrangement. The passage check steps the recorded game forward one frame
at a time. With the scene paused, `POST /seed` with `plane_step_ms`
advances the glass, mats and dice by that interval. The strip records the world
number, front radius, mat fade and film opacity in `frames.tsv`. The signed
strip includes the throw and its landing. The rapid
pair also seeks back over both changes.

## Multiplayer and visual checks

`cargo dev e2e scenery_toggles_on_login_gateways_and_lobby` takes three
screenshots per scene (normal, unobstructed, restored). It also sends a
click, text and Tab while the controls are hidden.

For an offline check of animated sleeve and playmat artwork, set
`BAYLEE_E2E_COSMETICS` to an absolute directory outside the checkout with
`Sleeve.webp` and `Spielmatte.webp` (WebP with one embedded animation,
`BAV1` or `BHVC`). Use the selected representation for the test machine.
For an explicit
still-image framing review, set
`BAYLEE_E2E_POSTERS_ONLY` and provide ordinary WebP files. That mode captures
only screenshots and provides no evidence of motion. Run
`cargo dev e2e local_cosmetics`. Without the fixture directory variable
the case returns before opening a window. The passive desktop client uses
the gallery's example identities, then lends the same textures to a local
puzzle. The test samples changing upload data and saves five screenshots
(Full HD, QHD and portrait, with a sixth at 4K when `BAYLEE_E2E_UHD` is set),
`sleeve.mp4`, `playmat.mp4` and `table.mp4` in its artifacts directory. A local
`catalog.json`, if present, supplies titles and expected digests. The native recorder
also keeps its source frames in the system temporary directory. Keep both
sets of captures private when testing unpublished artwork.

In a passive client with `BAYLEE_E2E_RANKED_FIXTURE=1`, send
`POST /shell {"ranked_lobby":true,"card_fill":"downloading"}` and wait for
the 25% indicator. Hover `Header(CardFill)` to see the summary or click
it for the full panel. Send `{"card_fill":"budget"}` to show a stop at 74%
or `{"card_fill":"off"}` to remove the sample. These readings belong to
the isolated Play session. They use no cache workers, network or disk.

`cargo dev e2e table_8_separate` seats eight players offline, drags the
chairs onto eight sides and starts a real game. The other cases in
`tests/multiplayer.rs` cover three to seven seats, including an unassigned
chair, alternating partners, pairs, unequal teams and renaming. Each
captures the room, mulligan, automatic camera and landscape overview. The
test lets the house answer normally. It stops before playing a full match.

`cargo dev e2e loading_lineups` holds the loading screen for ten different
lineups at laptop and landscape-phone sizes. The digits in each image name
are the teams in seat order, with zero for an independent player. These are
synthetic previews. Wait for a positive `loading.lineup_seconds` before
capturing the settled roster. The four-seat offline table also checks that
the scheduled departure is at least five seconds after `loading.lineup_since`.

`cargo dev e2e login_cover_flows_into_the_ready_form` captures the loading
cover, the handoff and the usable login form. It seeds
`{"arrival_preview":"login:3"}` then `{"arrival_preview":"login:reveal"}`.
The latter releases only the fixture override and runs normal readiness
and the logo handoff. Set `BAYLEE_E2E_VIDEO=1` to capture the transition
in `login-handoff.mp4`. The `clear` command skips the transition.

`cargo dev e2e contacts_solid` films twenty seconds in the offline lobby.
Presence changes, a request comes and is answered, the search narrows,
a portrait arrives and five notices come in a burst. The run answers
one and pushes another away. With `BAYLEE_DEV_CONTACT_FILM` on this
passive client, `config/contacts.tsv` records the entities and boxes
after layout on every frame, including those between requests for state.

`cargo dev e2e offline_chat` uses a local conversation
with fictional names and no credentials. `cargo dev e2e seek_and_open_history`
uses the house-s7 bot recording to exercise replay seek, pause and the game
log at both viewport sizes.

The ignored `seat_desktop` integration tests in `baylee-client-mcp`
require the desktop client built with `dev-control`. Run
`german_room_keeps_the_same_pairing_across_sizes` for the setup sheet
at two widths and `offline_room_pairs_replaces_and_plays_a_real_mcp_chair`
to check registration examples, revocation, approval and the opening hand.
The tests inspect displayed commands without executing them or overwriting
the clipboard. They launch the companion with separate arguments.

`cargo dev e2e all_locales_fit` checks the front door in all eleven
languages and saves a PNG per language. To repeat a visual comparison,
set `BAYLEE_E2E_REFERENCE` to an independent directory of reviewed PNGs
from the same monitor, scale and viewport. A missing image, different
dimensions or more than 1/16 of pixels differing by over 24 values in any
RGB channel fails the comparison. The threshold allows motion in the
background. Text and hitboxes are also checked separately by the layout
assertions. References are never updated by a test run.

`cargo dev e2e lobby_settles_without_growing_its_tree` measures two-second
intervals with `/perf`. Set `BAYLEE_E2E_SOAK_WINDOWS=300` for ten minutes
of observations after warm-up. Inspect frame duration, allocation rates
and live entity counts. A stable entity count alone cannot rule out a
leak in a driver or native allocation.

## A guest's first Adventure

[Start a private realm and follow a hero](e2e/adventure.md). The example
runs separately because it needs a live local stack.

## Writing a test

```rust
use baylee_client_e2e::prelude::*;

#[test]
#[ignore = "opens a client window: cargo dev e2e"]
fn the_key_on_the_keep_button_keeps_the_hand() {
    e2e::run(|client| {
        client.play_the_house()?;
        client.press("K")?;
        let kept = client.wait_until("the hand kept", |s| s.control("Keep").is_none())?;
        kept.expect_not_shown("Keep this hand?")
    });
}
```

- **`e2e::run(|client| …)`** starts a client with the defaults, runs the
  test and closes the client whatever happened; `e2e::run_with(Launch, …)`
  starts it otherwise: `Launch::new().viewport(Viewport::PHONE)`,
  `.lang("de")`, `.text_step(TextStep::Xl)`,
  `.setting("key", json)` (written into `client-settings.json` before the
  start), `.preference("reduce_motion", true.into())` (written to the
  isolated profile's `preferences.json`), `.env(…)`, `.arg(…)` (as a launcher passes a
  `baylee:` link on a cold start).
- **Acting**: `click`, `right_click`, `hover`, `drag`, `scroll` (lines
  down, negative up, as the harness's `/scroll` counts them), `press`
  (`"K"`, `Key::named("KeyP").shift()`), `type_text`, `resize` (which asks
  sway for the size where `SWAYSOCK` is set, on a machine without a screen,
  because a window that asks for itself does not keep it there), and the
  clock: `pause`, `timescale`, `step`. A click aims at a **target** where it
  is drawn now:
  - `press("Front(PlayOffline)")`: a control by its `Press` spelling, from
    `lobby_controls`, `desk_controls`, `update_buttons`, the chat's
    controls, and at the table `buttons` (`press("Keep")`,
    `press("SortHand(Mana)")`); `press_prefix("Front(SelectGateway(")`.
  - `label("Play offline")`: a pressable node by the words on it.
  - `text("…")`: a visible text node; `in_hand("Forest")`, `card("…")`: a
    card the table draws; `at(x, y)`: a point.

  A target that matches nothing or more than one thing is refused, naming
  what is there instead: a click is never a guess. Nor is a click on a
  middle that is out of view: `click`, `right_click` and `hover` (and so
  `scroll`) first turn the wheel over the scrolling box that holds a
  control below or above its fold, as a player scrolls to it, and refuse
  one whose middle a box cuts off or scrolls sideways (`Screen::reach`).
  A blind click there can press the footer instead.
- **The profile book** holds the decks and the recorded games.
  `Header(Nav(1))` and `Header(Nav(2))` open it at that chapter,
  `Header(Nav(0))` and `Escape` close it, and while it is open the digits
  `1` to `6` turn to its bookmarks. A deck's row carries no press until it
  is pointed at: the first click points, the second opens, so press
  `Decks(Edit(n))`. The book draws that press, and `Decks(AddAndUse(n))`,
  more than once; `client.click_first(…)` presses the first. In a window
  without the painted home the book covers the header, and only the
  `Header(Return)` at its foot is left.
- **Touch** uses `client.tap(target)?` for one visible control, with the
  same scrolling and gateway safeguards as a click. For a gesture call
  `touch_start(id, x, y)`, then `touch_move(id, x, y)` with absolute logical
  window coordinates and finish with `touch_end(id, x, y)` or
  `touch_cancel(id, x, y)`. Each call waits for its input frame. A tap is one
  request, down in one frame and up in the next: with a request for each end
  it could last long enough to be a hold. Use
  distinct IDs to overlap fingers, for instance during a pinch. A tap uses
  ID 1. Leave the input class on automatic to check that the touch itself
  switches the interface.
- **Reading**: `client.screen()` is one reading; `settled()` waits until two
  readings draw the same lobby tree (`shell_nodes`) and the same controls
  and the front door is still. At the table that means the buttons hold
  still; the HUD's own nodes are not compared, because the seat chips and
  clocks breathe, so a check of a HUD animation waits for what it means;
  `wait_until("what", |screen| …)` polls until a condition holds (20 s,
  `wait_for` with a deadline of its own). A `Screen` answers `shows`,
  `expect_shows`, `expect_not_shown`, `locate`, `control`, `cards_in`,
  `hovered`, `in_duel`, `flag("/account/offline")`, and `at("/json/pointer")`
  for anything else in `/state`. The log assistant's words are left out of
  every dump. `/state.draft` carries only the draft's `chars`, `selected` and
  `caret` as counts, null while the assistant is closed, to check its editing.
- **Ways through**: `client.play_offline()`, `client.play_the_house()`
  (`src/flows.rs`). A way a second test needs belongs there.
- **Window sizes**: `client.across(Viewport::ALL, |client, viewport| …)` runs
  a check at every size, resizing one client, and reports every size it
  failed at with a screenshot each. The presets sit on the shell's
  breakpoints: `PHONE` 844 × 390, `COMPACT` 720 × 900, `NARROW` 960 × 700,
  `DESKTOP_FLOOR` 1280 × 720, `LAPTOP` 1440 × 900 (the default), `FULL_HD`,
  `QHD` 2560 × 1440 (Vast), `UHD`; sets `ALL`, `SMALL`, `DESKTOP`; or
  `Viewport::new("name", w, h)`. Sizes are logical pixels at scale 1, so a
  QHD layout fits a Retina screen; a size the screen cannot hold fails
  naming the size it got.
- **Layout**: `screen.expect_layout_ok()` finds what a size breaks (`src/layout.rs`):
  a pressable node cut off by a box that clips without scrolling (the
  lobby's root clips at the window's edge), one out of the window, a table
  button out of the window, a text whose glyphs measure larger than its
  box, two pressable nodes on the same pixels. A row a list has scrolled
  away is not misplaced and is skipped. `Layout::touch()` adds 44-px
  targets, for the phone builds to come: the desktop front door's text
  links are 23 px high by design. `Layout::desktop().may_overflow("…")` and
  `.ignoring("…")` excuse one text or node, by name, in the test that needs
  it.

## What the harness reports for it

- `shell_nodes`: the lobby's tree (and the gallery's and the report
  sheet's); `ui_nodes`: every other UI tree in the same rows (the table's
  HUD, the chat, the updater's card), each root `"r":"ui"`, roots top
  to bottom then left to right. Both are byte-stable for one screen.
- Each row: `d` depth, `x y w h`, `t` text, `tw th ln` what the glyphs
  measure, `hid` hidden (inherited), `i` carries a `Press`, `k` the kit's
  role, `cx`/`cy` how the node clips its children across and down
  (`"scroll"` or `"cut"`; absent: it does not).
- The one driver of the harness is `Devctl` (`src/devctl.rs`), which `cargo dev
  central`, `cargo tools shell` and `cargo tools recording` use too: loopback
  by port, no proxy or redirect, a deadline for the whole reply, and any
  `error` or `"ok": false` a `Refused` that names the harness's reason, which
  can repeat a request field (`cargo tools shell` withholds it).
- At the table only the lobby's nodes say they are pressable; what can be
  pressed there is `buttons` and `cards`.
