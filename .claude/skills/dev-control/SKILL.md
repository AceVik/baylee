---
name: dev-control
description: Drive, photograph and record the Bevy desktop client through its loopback HTTP harness or the Dev MCP adapter (baylee-client --mcp-dev); deal test boards, inspect real input, rendered frames, animations and flicker without OS input, and play a chair over the Game Seat MCP.
---

# Driving and recording the client

Read `docs/client/harness.md` §"Driving the client without its window" for
the full protocol and `docs/client/recording.md` §"Recording real render
frames" for capture limits. The harness is in
`crates/baylee-client/src/devctl.rs`, compiled only with `dev-control`. There
are two ways in, over the same loopback port:

- **The HTTP harness** (`curl`, `cargo tools shell devctl <route>`, the
  e2e framework's `Devctl`): every route below. Use it whenever a shell is
  at hand.
- **The Dev MCP adapter** (`baylee-client --mcp-dev PORT`, below): five
  tools for an agent that only speaks MCP.

The native Rust helper is `cargo tools …` (the alias for
`cargo run --locked --profile tools -p baylee-tools -- …`); Python and Pillow are not needed. The PyTorch
trainer under `tools/trainer` is a separate, intentionally Python workflow.

## Start an isolated, silent client

Every agent-started test client must be closed after the test, including on
failure or interruption (owner, 19.10.2026; again 29.10.2026: after **each**
test run, not left open between iterations). Record its exact PID/session at
launch and use finally/trap cleanup; verify the process exited and its harness
port stopped listening before finishing. Close helper services started for
the same test too. Never stop unrelated processes or leave cleanup to the
owner: passive windows cannot normally be closed by clicking. Leave a client
running only at the owner's explicit request.

Never test against the owner's account, production gateway, feedback or crash
reporting. Set separate `XDG_CONFIG_HOME`, `XDG_CACHE_HOME` and
`XDG_DATA_HOME` directories for each client; keep the real HOME. Bind only
loopback, use a free port, and set `BAYLEE_DEV_PASSIVE=1` so OS input passes
through. A dev-control run is silent by default; `BAYLEE_DEV_SOUND=1` is an
explicit opt-in, not appropriate for normal agent tests.

Choose a dedicated screen with `BAYLEE_DEV_MONITOR=1` (zero-based native
index) or `BAYLEE_DEV_MONITOR=primary` before launch. `GET /monitors` lists
indices, names, physical desktop rectangles and scale factors; these indices
are not Windows Settings display numbers and can change after reconnecting a
screen. An unavailable index closes the harness client before it is shown.
Keep `BAYLEE_DEV_PASSIVE=1`: screen selection does not itself prevent focus.
On the owner's Windows workstation, use the additional screen **left of the
primary display** (owner preference, 19.10.2026). On that date `/monitors`
reported index **0**, `\\.\DISPLAY2`, at physical `(-2560, 864)`, 2560 × 1600.
Use `BAYLEE_DEV_MONITOR=0` there; reconfirm after display topology changes.
Do not substitute the primary screen if the left screen is absent.
On the owner's MacBook, use the **built-in display** (owner, 22.10.2026: he
works on the external screens). The main display there is external, so
`primary` is wrong, and the built-in display's index changes with the screens
attached (it was 1 with two external screens, 0 with one, the same day).
`/monitors` names every screen `Monitor #…`, and its pixel size follows the
owner's resolution setting (3456×2234 and 4112×2658 were both seen). The
e2e framework finds it (`cargo dev e2e --monitor builtin`,
`BAYLEE_E2E_MONITOR=builtin`: `CGGetActiveDisplayList` with
`CGDisplayIsBuiltin`, `crates/baylee-client-e2e/src/monitor.rs`); with only
the built-in display attached it is index 0. Confirm right after launch that
the window is on it, and close the client at once if it opened anywhere else.

Build once, under the shared Cargo lock (`~/.baylee-locks/with-cargo-lock.sh`,
with a time limit inside it), the client and the engine it starts beside it.
The feature is named bare, so cargo enables it on each package that declares
it (`crates/baylee-dev/src/e2e.rs` says why `baylee-client/dev-control` is
wrong); add `-p baylee-seat` when a room seats a language model:

```bash
cargo build -p baylee-client -p baylee-engine-local --features dev-control
```

Copy `baylee-client` and `baylee-engine-local` together into a directory of
the run (`cp -c` clones on APFS): a copied client without its engine ends
every local game at once, and a later build replaces shared executables.
Then launch the copy with its own directories, a dead gateway and updater,
silent and passive (the e2e framework's `Client::launch` is the reference):

```bash
R=/tmp/baylee-qa/run1; mkdir -p $R/config/baylee $R/cache $R/data
echo '{"lang":"de","feedback_url":"","report_url":"","usage_count":false,"gateways":[]}' \
  > $R/config/baylee/client-settings.json
XDG_CONFIG_HOME=$R/config XDG_CACHE_HOME=$R/cache XDG_DATA_HOME=$R/data \
BAYLEE_DEV_CONTROL=28771 BAYLEE_DEV_PASSIVE=1 BAYLEE_DEV_SOUND= \
BAYLEE_DEV_SCALE=1 BAYLEE_DEV_WINDOW=1440x900 BAYLEE_DEV_IDLE_EXIT=900 \
BAYLEE_GATEWAY=http://127.0.0.1:9 BAYLEE_UPDATE_API=http://127.0.0.1:9/updates-disabled \
$R/bin/baylee-client > $R/stdout.log 2> $R/stderr.log
```

An empty configuration opens the lobby. "Play offline"
(`Front(PlayOffline)`), then "Play the house" (`Play(PlayHouse)`) reaches
`LocalHost`, an in-process duel requiring no gateway or account; "Table"
(`Play(CreateTable)`, `Play(Players(2))`, `Play(Open)`) opens an offline
room whose chairs take the house or a paired MCP agent. `/state.view` is null
before the duel. The very first click after startup can be eaten while the
front door settles: read `/state` and press again rather than assuming the
screen moved. A networked test uses only an explicitly authorised staging
gateway and isolated test accounts. Keep secrets out of command transcripts,
dumps and screenshots.

## Test boards

A `dev-control` client deals a position into every local game it starts
(the house duel and offline rooms; `host::deal_the_dev_board`, `docs/client/fixtures.md`):

| Variable | Deals |
| --- | --- |
| `BAYLEE_DEV_SEAT_BOARD` | Permanents onto the battlefield before turn one. |
| `BAYLEE_DEV_SEAT_HAND` | The opening hand; it **replaces** the deal. |
| `BAYLEE_DEV_SEAT_COMMANDER` | A card into the command zone as a commander, beside the deck's own. |
| `BAYLEE_DEV_SEED` | The game's seed, so a board plays the same game again. |
| `BAYLEE_DEV_DECKS` | The showcase decks (`data/decks/showcase/`) by key, `;`-separated, in place of the built-in decks: the player's chair takes the first, a room's other chairs the next. |

Lists are **semicolon**-separated card names (commas are part of names),
each optionally prefixed with a zero-based seat: `0:` is the player at
the house duel and the host's chair in a room, `1:` the next chair. An unknown
name is refused loudly. Both built-in decks (Allytifact, Victory) are
Commander decks, so a house duel is a Commander game at the current rules
revision; with `BAYLEE_DEV_DECKS` the built-ins are the decks it names. A
dealt card takes the printing its seat's deck pins, and with
`BAYLEE_DEV_DECKS` a card the seat's deck does not hold is refused, the
room's own starting board included. Lands dealt this way are untapped and
creatures are not summoning sick on turn one; the opening hand still asks
keep or mulligan (`K`). A gateway built with `dev-table` reads only
`BAYLEE_DEV_SEAT_BOARD`. For example, a commander that a cost, a put-back and a draw ask home:

```bash
BAYLEE_DEV_SEED=4242 BAYLEE_DEV_SEAT_COMMANDER="0:Llanowar Elves" \
BAYLEE_DEV_SEAT_BOARD="0:Forest;0:Forest;0:Island;0:Island;0:Swamp;0:Swamp;0:Mountain;0:Wirewood Symbiote" \
BAYLEE_DEV_SEAT_HAND="0:Brainstorm;0:Demonic Tutor;0:Unsummon;0:Thunderous Wrath;0:Island;0:Forest;0:Swamp"
```

### Pictures for publication

A screenshot or recording for the website, the README or the repository
shows no Universes Beyond card (owner, 18.12.2026), and the registry's
printings often are one (every basic land). Deal such a picture from the
showcase decks and run `cargo tools site showcase --fetch-bulk` before you
commit it (`docs/dev/media.md` §"Pictures for publication"). Launch the
client as above with the decks and a seed, then press through the lobby:

```bash
# four-player ring
BAYLEE_DEV_DECKS="ring-lyra;ring-ryusei;ring-tatyova;ring-sheoldred" BAYLEE_DEV_SEED=1218
cargo tools shell --port 28771 press 'Front(PlayOffline)' 'Play(CreateTable)' \
  'Play(Players(4))' 'Play(Open)' 'Room(StartRoom(0))'
# duel against the house
BAYLEE_DEV_DECKS="duel-stompy;duel-skies" BAYLEE_DEV_SEED=1218
cargo tools shell --port 28771 press 'Front(PlayOffline)' 'Play(PlayHouse)'
```

Deal a board only from cards the seat's own deck holds. The deck
builder's pool and card search show the registry's printings: check what they
loaded with `cargo tools site pictures`. The website's loops are filmed by
`crates/baylee-client-e2e/tests/site_scenes` (`docs/dev/media.md` §"Film a
scene for the website").

Read what the board became from `/state.cards` (`object`, `name`, `zone`
`hand`/`table`, `at_x`/`at_y`, `count` for a pile), the engine's offer from
`/state.interaction.pending`, the payment draft from `/state.pay`, an armed
deed from `/state.armed`, and each seat's plate (`/state.plates[].rect`,
where a click targets that player; it stays put when the stack panel opens).

A networked test always sets `BAYLEE_GATEWAY` to the QA gateway: without it
the client takes the production gateway. The front door may list the
production gateway (Baylee Sanctuary) beside the saved ones, and the cards'
order can change between runs, so never pick a card by index alone: strip
every non-loopback address from the profile's `gateways`, choose the card
whose entry in `/state.account.gateways` is `local` (never `official`),
and type nothing until the gateway's own username and password fields are on
screen and no Central control is. If the QA gateway is not answering, the
test stops instead of signing in anywhere (29.10.2026: a run picked the
production row by index after a QA restart and tried throwaway test
credentials there).

Run the copied binary for repeated checks and pass the matching checkout as
the helper's `--root`. Record its commit, features and settings. Wait for
`/health` with a bounded deadline and inspect stderr if it fails; never loop
forever. The passive macOS window stands behind the owner's windows and comes
above them only while a screenshot or recording captures (`/health` says
`"on_top"`), without focusing or taking OS pointer input. A screenshot asked
while it stands behind waits about a quarter of a second for the lift
(`window::release_held_shots`; before 09.12.2026 the first shot of a wholly
covered window came back black). A passive client closes itself after
`BAYLEE_DEV_IDLE_EXIT` seconds without a request (600 by default; set a
longer one only for a long recording run, never `0` for an agent run); that
is the backstop, not the way to close it. A black screenshot is not proof
of a shader defect: inspect the actual surface and window state first, and
the display (`ioreg -c IOHIDSystem` `HIDIdleTime`: asleep after the owner has
been away a while).

## Protocol and coordinates

```text
GET  /health                    frame, logical width/height, scale, clock
GET  /monitors                  native display indices and physical geometry
GET  /state                     live view, interaction, controls and geometry
POST /window       {"width":1280,"height":800}
POST /key          {"name":"Space","shift":false,"hold":false,"release":false}
POST /text         {"text":"a search"}
POST /pointer      {"x":100,"y":200,"button":"left","press":true}
POST /pointer      {"object":30,"press":true}   the card with that number in /state.cards
POST /pointer      {"x":100,"y":200,"hold":true}
POST /pointer      {"release":true}
POST /pointer/native {}         return to physical mouse input after release
POST /scroll       {"y":-3}
POST /screenshot   {"path":"/tmp/table.png"}
POST /timescale    {"speed":0.05}
POST /pause        {"paused":true}
POST /step         {"frames":6}
POST /seed         {"friends":500,"lines":450,"stack":80}
POST /images       {}                       what the image assets hold; {"allocator":true}: all of the graphics memory, by name
POST /allocs       {"live":true}            what the heap holds now by size, and who asked for the large pieces
                   {"live":true,"from":8192}     from now on also who asks for pieces of 8 kB and more (slows the client)
POST /archetypes   {}                       how many kinds of entity there are, and which bundles make bevy's books of them long
POST /recording/start {"duration_ms":3000,"fps":15}
GET  /recording/status
POST /recording/stop {"cancel":true}
```

The measuring routes (`/perf`, `/hide`, `/changed`, `/allocs`, `/executor`,
`/msaa`, `/scene`, `/layers`) are `docs/client/perf-client.md`'s; `/music`, `/replay`, `/shell`,
`/reveal` and `/advent` stage the screens `docs/client.md` names them for.

## The Dev MCP adapter

A `dev-control` build serves the harness as an MCP server over stdio:
`baylee-client --mcp-dev PORT` (`crates/baylee-client-mcp/src/dev.rs`,
`docs/client/client-mcp.md` §"Use the Dev MCP fixture"). It is a second
process of the same binary that talks to the running client's loopback
port, and it refuses to start when nothing answers there ("No development
fixture answered on that loopback port."): start the client first, then
register or reconnect the server, with the port fixed in the registration:

```bash
claude mcp add --transport stdio baylee-dev -- /tmp/baylee-qa/run1/bin/baylee-client --mcp-dev 28771
```

| Tool | Does | HTTP route |
| --- | --- | --- |
| `dev_state` | Reads the whole `/state` | `GET /state` |
| `dev_key` `{"name","shift"}` | Presses and releases one key | `POST /key` |
| `dev_click` `{"object"}` or `{"x","y"}` | One left click on a card of `cards`, or at logical coordinates | `POST /pointer` with `press` |
| `dev_text` `{"text"}` | Types into the focused field (≤ 4096 bytes) | `POST /text` |
| `dev_screenshot` | Returns the window as an inline PNG (≤ 8 MiB) | `POST /screenshot` |

What it cannot do goes over HTTP: hover, hold and drag, the wheel, the
window's size, the clock (`/timescale`, `/pause`, `/step`), recordings and
the measuring routes. `dev_state` carries the whole `/state` as structured
content and again as text (63 KB at the lobby, 09.12.2026), so an agent with
a shell reads `/state` through `jq` instead and keeps the adapter for what
needs MCP. The adapter is the client's development fixture only; the
**Game Seat** MCP (`--mcp-seat PAIRING_ID`) is the one that plays a chair.

## Playing a chair over the Game Seat MCP

The same narrator and wake rules a language-model seat plays by (offers,
`until`, stops) can be checked offline without a key or a gateway: open an
offline table, choose *Pair an MCP agent* on a chair (`Room(Mcp(Pair(n)))`),
read the pairing ID from the room's text, and run the companion with the
client's own `XDG_*` directories, fed from a file so each request is one
appended line:

```bash
tail -f $R/seat-in.jsonl | XDG_CONFIG_HOME=$R/config XDG_CACHE_HOME=$R/cache \
  XDG_DATA_HOME=$R/data $R/bin/baylee-client --mcp-seat PAIRING_ID > $R/seat-out.jsonl
```

Append `initialize`, `notifications/initialized`, then `tools/call`s
(`seat_ready`, which waits for the host: press `Room(Mcp(Approve(…)))`;
`seat_stops`; `seat_next`; `seat_submit`) and read the replies by `id`. A
board dealt with `1:` lands in that chair. Kill the companion and the
`tail` with the client.

Always read the JSON response, including `error`: older routes may report a
refusal with HTTP 200. Recording routes also enforce method, request size,
loopback Host, and reject browser Origin/fetch headers. Do not send browser
credentials or expose this socket remotely.

Below the desktop layout floor (1280 × 720), the UI shrinks uniformly.
`/state.presentation.ui_scale` reports that fit (and the table’s large-screen
scale). Control rectangles are already converted to window coordinates: do
not apply the UI scale to `/pointer` coordinates a second time.

Coordinates are **logical**; PNG dimensions are physical. Read `/health.scale`
and divide measured image coordinates accordingly. Use `/window`, then wait
for the reported size (the window manager can round by a pixel); resizing
through OS scripting is unnecessary. Find controls in `/state.lobby_controls`,
`desk_controls` or `buttons` and read `at_x`/`at_y`, not an old screenshot.

A pointer click already spans move, repeated aim, press, release and settle.
Its reply follows the consuming frame. Do not work around the old missing
move/click bug with unbounded resend loops. If a requested target differs,
re-read its live rectangle and the returned error before trying again. A
bare move also waits for aim/settle. The wheel lands at the current pointer:
aim at the intended scroll area first. A hold and a release are separate
requests, suitable for drags and Shift face previews.

`/pointer` uses a client-only virtual cursor in both passive and interactive
runs. It never moves the desktop cursor, including when `/window` resizes the
client. The position persists between requests. Use `/pointer/native` after
all requests settle and held buttons are released to return to physical mouse
movement (move the real mouse once). Passive mode still passes physical input
through the window; returning to native input does not disable passive mode.
Do not substitute OS mouse automation: it moves the owner's cursor.

Click a card by its `object`, not by the `at_x`/`at_y` of an earlier
`/state`: lands glide when one is tapped or a lane repacks, and the point then
lies on the neighbour. A named card is found in the frame of the click, and
refused while the table's cards move (`/state.arrangement.board_moving`).

Keys are physical names (`KeyK`, `Digit1`, `ArrowLeft`, `Space`, `Enter`);
letters/digits also have aliases. Read the result rather than assuming a key
exists. WASD moves the card cursor. Enter acts on that card; Space confirms a
choice. An ability chooser owns its own keys: A/D choose, E/Enter accepts,
Escape closes. For targets, E toggles and Space submits; min=0 with no
selection is a valid empty choice. Combat uses `interaction.assignments`
and `focus`, not `selected`. An irreversible action may first appear in
`armed`; the second action commits it. Inspect `outbox`, `mana_run`,
`ability_menu`, `interaction.pending` and `last_error` before diagnosing a
key as dead. `hovered` is a Debug string such as `"ObjectId(52#0)"`, not a
nested JSON object.

`/key` and `/text` bypass the native OS keyboard path. A Windows system-sound
report needs native/physical input plus output-device loopback audio capture;
validate the capture with an announced control tone. An elevated window in
front silently swallows `SendInput`, so read `SetCursorPos`'s result, and a
client that starts in front cannot show a focus fault at all: read
`GetGUIThreadInfo` and see `docs/client.md` for the method and the key beep's
cause.

## Animation and flicker evidence

```bash
cargo run --profile tools -p baylee-tools -- recording record --duration-ms 3000 --fps 15 --format all --diff
```

For an interaction, start via `/recording/start` (optionally with `"video": true` so the client worker writes `recording.mp4` and `recording-step.mp4` directly), perform input through the harness, poll status to completion, then encode the returned directory:

```bash
cargo run --profile tools -p baylee-tools -- recording encode /tmp/baylee-recording-UUID --format all --diff
```

The helper writes MP4 (`preview-CADENCE.mp4` and 1 FPS `preview-step.mp4` so 1 Hz video viewers inspect every captured frame), GIF/WebP previews, a contact sheet and pixel-difference
CSV, preserving the original PNGs, `frames.jsonl` and `recording.json`.
MP4/GIF/WebP are previews, not authoritative pixel evidence. Inspect selected raw
frames/contact sheets with an image viewer and correlate timestamps with the
input. Do not claim to perceive the full animation from a single image.
Adjacent differences are a heuristic; text carets, hover changes and normal
animation produce differences too. Check a paused, identical-frame control,
reproduce the suspected change, then restore it. A missing intermediate frame
or a dropped sample cannot establish that flicker did not happen.

Sampling is bounded: at most 30 seconds, 60 FPS, 900 requested samples, two
outstanding readbacks/writes, 32 MiB per raw frame and 2 GiB raw in total.
Status and ledger report dropped samples, request/receive times, virtual time,
speed and pause state. The request time is not a presentation timestamp and
the samples are not every displayed frame. Normal screenshots can occupy the
same target. Never hide drops or silently interpolate evidence. An
incomplete recording is refused unless recovery is explicitly requested;
keep its incomplete status visible. A debug build's readback is the limit in
practice: at 1440 × 900 one kept up with about six samples a second
(09.12.2026, 126 of 180 dropped at 20 FPS), so slow the clock with
`/timescale` or record a smaller window.

`/timescale` slows `Time<Virtual>`; zero is refused (use `/pause`). `/step`
counts rendered frames but its first delta can hit Bevy's 0.25 s clamp, so it
can jump over a short transition. Slow a short transition instead. A paused
real-time recording is useful for checking stable pixels and recorder cadence.

## Live shader editing and render claims

```bash
BAYLEE_DEV_CONTROL=28770 BAYLEE_DEV_PASSIVE=1 BEVY_ASSET_ROOT=$PWD \
    cargo run -p baylee-client --features dev-control,dev-reload
```

Also keep the isolated XDG configuration above. Edit the current `.wesl`
source, for example `crates/baylee-client/src/shaders/felt.wesl`.
`BEVY_ASSET_ROOT` must be the workspace root; startup refuses the wrong setup.
Pause, photograph twice (identical), change a known colour, photograph
(different), restore it, photograph (identical). Compare with a shader-free
clear-colour reference for black/incorrect surfaces. Bound pixel assertions
on both sides and inspect the actual render. `/state.shelves` explains
projected ledge geometry; compare the model's coordinates with measured ink.
Use `/perf` and the process/frame measurements in `docs/client/perf-client.md`
for performance claims; screenshot differences do not measure rendering cost.

A check worth repeating belongs in an end-to-end test (`cargo dev e2e`,
`crates/baylee-client-e2e`, `docs/dev/e2e.md`), which starts, drives and
closes its own isolated client and reads the same `/state`.

The harness supplements model tests; logic assertable in client-core belongs
there. It never impersonates an opponent. Use the engine-server's seat-scoped
harness for an explicitly authorised scripted opponent.
