# Driving a test client

[Documentation](../README.md) › [Client](../client.md)

**What this is.** The development harness and shader reload. **Normative.** **For** test authors.

**In short.** Use an isolated development build. Inspect what the client saw before choosing an action. Close the client you started and check that it exited.

## Driving the client without its window

The [client MCP guide](client-mcp.md) covers the offline Game Seat companion
and the separate development-only MCP adapter for this harness.

For native Central login tests, a `dev-control` build accepts
`BAYLEE_CENTRAL_DEV_ENDPOINT=http://127.0.0.1:<port>`. The origin must be an
explicit numeric loopback address; invalid overrides fail closed. This does not
enable legacy login fallback or skip authentication. Use the synthetic fixture
in `cargo dev central integration`; see `docs/central-login.md` for the
protocol and deployment gates. Do not test with production accounts.
The `account` field of `GET /state` reports Central pending/ready,
gateway-authenticated, offline and front-panel-transition booleans plus
the saved-gateway count. It contains no username, saved URL, password or token.
`cargo dev central client` uses this state and live control rectangles to
test login, restoration and admission, then verifies owned client/backend cleanup.
Build `baylee-client --features dev-control` first; the script defaults to this
workstation's left display (native index 0) and rejects a non-left monitor.

`crates/baylee-client/src/devctl.rs` is a loopback HTTP harness that presses
keys, moves and clicks the pointer, dumps what the client believes, and saves a
screenshot — with input injected independently of OS focus. Agent runs use a passive,
unfocused window that stands behind the owner's windows; on macOS it comes
above them only while it captures, so the renderer can obtain a drawable
surface, and it closes itself after ten minutes without a request.
It exists because the alternative is bringing a window to the front, pressing a
key by hand and looking at it, which is neither repeatable nor available to
anything automated.

```bash
XDG_CONFIG_HOME=/tmp/baylee-qa/config XDG_CACHE_HOME=/tmp/baylee-qa/cache \
XDG_DATA_HOME=/tmp/baylee-qa/data BAYLEE_DEV_PASSIVE=1 \
BAYLEE_DEV_CONTROL=28770 cargo run -p baylee-client --features dev-control
curl -s localhost:28770/health        # {"ok":true,"frame":1183,"width":1728,"height":1052,"scale":2}
curl -s localhost:28770/state         # the view, the pending choice, the interaction
curl -s -XPOST localhost:28770/pointer   -d '{"x":864,"y":655,"press":true}'
curl -s -XPOST localhost:28770/pointer   -d '{"object":30,"press":true}'   # a card of /state.cards, where it lies now
curl -s -XPOST localhost:28770/pointer   -d '{"x":509,"y":966,"press":true,"hold":true}'
curl -s -XPOST localhost:28770/pointer   -d '{"release":true}'
curl -s -XPOST localhost:28770/key       -d '{"name":"Space","shift":false}'
curl -s -XPOST localhost:28770/scroll    -d '{"y":-6}'
curl -s -XPOST localhost:28770/drop      -d '{"path":"/tmp/me.png"}'   # a file dropped on the window
curl -s -XPOST localhost:28770/screenshot -d '{"path":"/tmp/table.png"}'
curl -s -XPOST localhost:28770/timescale -d '{"speed":0.1}'
curl -s -XPOST localhost:28770/pause     -d '{}'
curl -s -XPOST localhost:28770/step      -d '{"frames":6}'
curl -s -XPOST localhost:28770/perf      -d '{"reset":true}'   # then again: the window's numbers
curl -s -XPOST localhost:28770/hide      -d '{"what":"felt"}'  # {"hidden":false} gives it back
curl -s -XPOST localhost:28770/msaa      -d '{"samples":1,"fxaa":false}'
curl -s -XPOST localhost:28770/scene     -d '{"own":true,"scale":0.6}'   # {"own":null} asks the chip again
curl -s -XPOST localhost:28770/layers    -d '{"x":500,"y":300}'
curl -s -XPOST localhost:28770/executor  -d '{"single":true}'   # "render":true for the render world
```

Use a fresh isolated configuration for each test client; never point agent
runs at production gateways, crash reporting or feedback. Dev-control runs
are silent unless `BAYLEE_DEV_SOUND=1` explicitly opts in. The native Rust
helpers (`cargo run --profile tools -p baylee-tools -- shell …` and `recording …`) replace
the Python drivers; see `docs/dev/tools.md` for the command mapping.

`/key` and `/text` inject Bevy input, bypassing the Windows message queue.
They cannot reproduce an OS keyboard beep on their own. For such a report,
use native input in an isolated, silent client that is not passive (passive
sets `Window::focused` to false). Record the output device through WASAPI
loopback (not the microphone), and validate that capture with one explicitly
announced Windows control tone. Silence without that positive control is
inconclusive, and so is a run with an elevated window in front: Windows then
drops a normal process's input, `SendInput` still reports success and only
`SetCursorPos` fails. `EVENT_SYSTEM_SOUND` does not fire for `MessageBeep`, so
it proves nothing either way.

## Testing focus

To test input without foreground focus, let a small window hold the foreground under
`LockSetForegroundWindow` while the client starts. `GetGUIThreadInfo` for the
client's thread reads `hwndActive` = the window and `hwndFocus` = null, and a
real click brings the window to the front and leaves the focus empty. Traced in
milliseconds on that start: `SW_MAXIMIZE` shows the hidden window (about 700 ms),
`SW_HIDE` hides it 12–20 ms later and takes the focus but not the activation, and
the last `SW_SHOW` (about 1,140 ms) activates nothing. Started in front, the same
`SW_HIDE` takes both, and `SW_SHOW` gives them back.

Without the focus Windows sends each key as a system key. Measured at 150%
on the shipped window path, 1.6 s per key so that no tone runs into the next:
`Q`, `1`, Space, Backspace, Tab and `ß` beeped (loopback peak 0.3457, the control
tone's), and Delete, the arrows, Home, the function keys, Shift, Ctrl and the
dead key `^` did not. A posted `WM_SYSKEYDOWN` beeps the same way and a posted
`WM_KEYDOWN` does not. The front door, the offline lobby, the deck list and its
search, the deck builder and the table all beeped. Minimising and restoring,
or going to another window and coming back, ended it. It cost no frames at the
front door: 30 frames a second in both states.

`keyboard_focus` gives the window in front its focus back, and only in front:
a focus taken behind another program reaches bevy's `focus_window`, whose
made-up Alt press took the foreground from the program in use (measured on the
first version of the fix, 550 ms after the window appeared). With the check the
other program keeps the foreground, the focus follows 4 ms after the click
brings the window to the front, and the same start and the same keys read peak
0.0000 on all those screens. `Alt+Q`, `Alt+1`, `AltGr+Q` and `Ctrl+A` are silent
with the focus in place. Through the launcher, started from a shell, the old
client came up in front and silent too; a double click in Explorer was not
tried, because Explorer would not pass the isolated environment on.

When worktrees share a Cargo target directory, copy the finished client and
helper into a directory for that test run: another build can replace the
shared executable. Pass the matching checkout as the helper's `--root`.
Gallery keyboard checks start in an offline or signed-in lobby. Shell panel
contrast measurements exclude the separately rendered social controls;
scroll checks aim around them rather than sending their wheel events to chat.

The last six are for measuring, and `docs/client/perf-client.md` says how:
`/perf` reports frame time, main-schedule time, entities, systems and
allocations per frame (a `dev-control` build counts allocations through its own
global allocator) over the window since the last reset; `/hide` takes every
entity of one material away (`felt`, `mat`, `card`, `floor`, `shell`, `plate`,
`badge`, `marks`, `arrow`, `sky`, `vista`, `ambience`, `frontal`, `card_ui`,
`shell_ui`, `chat_glass`), an interface material by the name of its type
(`SnowMaterial`), or every box shadow (`shadow`), so one switch gives both a
drawing's GPU cost and, by a full-frame diff, what it contributes to the
picture; `soft_shadow` gives Bevy's own shadow shader back (`softshadow.rs`).
`/scene` draws the table in our one pass or in Bevy's two and at a part of the
window's size (`scenepass.rs`), and `/layers` counts how often the interface
paints each pixel and names what lies over a point. `home` puts the lobby
of panels in the painted home's place, in the same window and run, and
`parting` lets a page one leaves be gone at once (`lobby/shell/parting.rs`).
`/perf` names each render pass's GPU time and shaded fragments under `gpu` when
the client was started with `BAYLEE_DEV_GPU=1`.

`/sky {"hour":19.2}` holds the sky behind the table at an hour, at once, or as a
change of setting goes with `"ease":true`; `"pace":0.15` lets it go on by so
many hours a second, which films an evening; `/sky {}` gives the player's clock
back. `/seed {"table_theme":"adventure:town"}` (`forest`, `vault`),
`"advent:<door>"`, `"ranked:<0..=11>"` or `"standard"` dresses the table.

## Reading the lobby

Three rows of `/state` measure the lobby rather than the table.
`ui_rebuilds` counts how often the lobby despawned and redrew its whole tree,
by cause (`state`, `prefs`, `cast`, `frame`), beside the builder's in-place
`patches` and the report form's `report` redraws; it only grows, so a caller
reads it before and after what it measures. An idle screen reads zero, a
keystroke one, a moving caret or a ticked report box zero. `shell_nodes` is every node under the lobby's root in tree order —
depth, rect in logical pixels, its text, `"i"` where it carries a `Press` —
and nothing a behaviour-free refactor may change (no entity index, no `Press`
spelling): two dumps of the same screen compare byte for byte. A row includes
`"stack"` for its computed drawing order; text rows include `"alpha"`, so
renderer diagnosis can distinguish invisible ink from a missing or covered node.
A row says
`"cx"`/`"cy"` (`"scroll"` or `"cut"`) where the node clips its children
across or down, so a check can tell a row scrolled out of its list from a
control cut off at the window's edge. `ui_nodes` is every other UI tree in
the same rows — the table's HUD, the chat, the updater's card — each
root `"r":"ui"`, roots top to bottom then left to right; the end-to-end
tests read both (`docs/dev/e2e.md`).
`desk_controls` lists the report form's buttons as `lobby_controls` lists the
lobby's. `BAYLEE_DEV_SCALE=1` beside `BAYLEE_DEV_WINDOW` sets the window's
scale factor, so a 2560 × 1440 logical window fits a Retina display and the
layout under test is the one asked for (`/health` says what was granted), and
`/window {"width":844,"height":390}` resizes it without a relaunch.
`BAYLEE_DEV_PASSIVE=1` opens a window to be watched, not touched: no focus,
and hit testing off, so the real pointer passes through to what lies beneath
and a person watching an agent's run cannot hover or click into its checks
(the injected input never came from the OS and is unaffected), and an
injected move never warps the real mouse. Agents start their dev-control
clients with it. Covered by other windows, a passive window is not paced as
hidden (`quality::note_hidden`):
it is meant to stand behind, and at one frame a second a click was five
seconds and a two-frame comparison a guess.

Since bevy 0.20 it no longer stands behind: a passive window
stays **above** other windows (`WindowLevel::AlwaysOnTop`), still unfocused
and still letting the pointer through. bevy 0.20 activates the app only when
a window opens focused, so a passive one opened behind the owner's windows,
and wgpu acquires no drawable for a window macOS reports occluded: covered,
it drew nothing, and every `/screenshot` came back black (measured: a 0.20
client black where a 0.19 client started beside it, activated and in front,
drew the table). Never the active app, it was also napped (priority 4,
under a frame a second, once a hang of minutes), so it holds a process
activity against App Nap for the run (`devctl::keep_a_passive_window_awake`).

Keep a passive window at its normal level between captures.
`devctl::window::lift_while_capturing`
lifts it to `AlwaysOnTop` while a screenshot is pending or a recording takes
frames, still unfocused and still letting the pointer through, then lets it
sink back one second after the last capture (`LIFT_LINGER`), so a run of
screenshots does not bob it up and down. `/health` says which it is
(`"on_top"`). A screenshot requested while a passive window stands at the normal level
(`window::lift_first`) now waits in `DevControl::held_shots`: the request lifts
the window, and `window::release_held_shots` hands it to the renderer once the
window has stood above the others for three frames and 250 ms
(`SETTLE_FRAMES`, `SETTLE`). A screenshot of a window still up from the last
capture is taken at once, as before.

## Closing the test and keeping input isolated

**A forgotten client closes itself.** Close each test client and verify its exit. A passive client that has been sent no request for
`BAYLEE_DEV_IDLE_EXIT` seconds (600 when unset, `0` never) logs "no request
for … s" and exits (`devctl::exit_when_idle`); every request starts the wait
afresh.
A client a person drives is not passive and never closes itself. This is the
backstop, not the rule: close the client when the test is done.

**Large data for a scene.** `/seed {"friends":500,"lines":450,"stack":80}` makes the
rows a measurement of a long list or a scene of `cargo tools pgo client` stands on,
without a gateway: friends and lobby chat lines go into the social machine as frames,
and copies of a permanent onto the stack of the view the table holds. Every field is
optional. Offline the shipped client has no social machine (contacts are for
accounts), so a seed of friends or lines first stands up the harness's own
memory-only session (`LobbyState::seeded_social`, `SocialHost::start_seeded`): no
gateway, no token, nothing sent, and the contacts open as for an account. It exists
in `dev-control` builds alone. The engine knows nothing of that stack, and its next view takes it away.
`"said":[["Mira","Anybody up for a long one?"],["Wanderer","Me!"]]` puts a
conversation of your own into the lobby's chat, and `"me":"Wanderer"` says who
of them the player is.
`"away": 2` marks that seat away in the roster the table holds, so the house plays
for it and the banner says so (`hud::lostbanner`; beside the players' strip at a
ring); a later roster from the host takes it back.
`/images` lists what the image assets hold, largest first, for telling a texture
budget from a render target.

**Virtual pointer and dedicated display (Windows and native desktop).**
`POST /pointer` keeps its coordinates inside the client, whether passive mode
is enabled or not. `devctl/window.rs` restores the virtual position before
`PreUpdate` and clears it after `PostUpdate`, before winit's `Last` window
synchronisation. Merely bypassing change detection was insufficient: resizing
or changing another `Window` field could still cause winit to warp the OS
cursor to the injected coordinates. Picking and hit testing see the virtual
position; winit never receives it. The position persists until another
`/pointer` request or `POST /pointer/native {}`. The latter refuses pending
clicks or held mouse buttons: finish the requests and send
`/pointer {"release":true}` first, then move the physical mouse once after
switching back. Passive mode remains click-through. Use it for isolated
automation; physical input can still enter an interactive client.

`POST /pointer/glide {"x":100,"y":200,"ms":900}` moves the same pointer there
over that time, slow at both ends, and answers on arrival, so whatever a hover
shows on the way is shown. `POST /pointer/draw {"on":true}` draws it, for a
film or for somebody who watches: until it is taken off again
(`{"on":false}`), a passive window also stays above the others.

Set `BAYLEE_DEV_MONITOR=1` before starting the harness to centre its window
on native monitor index 1, including when maximized. `primary` selects the
primary display; leaving it unset preserves the platform default. With
`BAYLEE_DEV_WINDOW=1280x800`, the requested non-maximized viewport is centred
on the chosen screen. `GET /monitors` returns `{"monitors":[...]}`, with each
entry's `index`, `name`, physical desktop `x`, `y`, `width`, `height`, and
`scale`. Negative desktop coordinates are valid. Indices use winit's native
ordering, not Windows Settings numbering or ECS entity order, and may change
when displays are reconnected. Query the inventory again after such changes.
Malformed selections are rejected before startup; an unavailable numeric
index closes the running harness during startup while its window is hidden,
instead of showing a fallback on the owner's working screen.

For PowerShell, after setting the isolated XDG directories shown above:

```powershell
$env:BAYLEE_DEV_PASSIVE = '1'
$env:BAYLEE_DEV_CONTROL = '28770'
$env:BAYLEE_DEV_MONITOR = '1'
$env:BAYLEE_DEV_WINDOW = '1280x800'
cargo run -p baylee-client --features dev-control
# From another terminal:
Invoke-RestMethod http://127.0.0.1:28770/monitors
```

Screen selection does not itself suppress focus; keep passive mode enabled.
These settings and routes exist only in builds with `dev-control`.

The dev-control tests cover pointer staging, held/released buttons,
the winit boundary during unrelated window changes, native-pointer return,
and monitor-selection parsing.

## Editing a shader without stopping the game

`--features dev-reload` puts bevy's embedded-asset watcher behind every shader
registered with `embedded_asset!` — all eight in `src/shaders/`, `arrow.wesl`
included — so saving `felt.wesl` repaints the table in the
client already on screen — no rebuild, no restart, no reconnect, and the game
keeps its position. Together with `/pause` it is how a look is worked on: stop
the picture, edit, look, edit again.

```bash
BAYLEE_DEV_CONTROL=28770 BEVY_ASSET_ROOT=$PWD \
    cargo run -p baylee-client --features dev-control,dev-reload
```

`BEVY_ASSET_ROOT` is not optional and the binary refuses to start without it,
which is the interesting part. `embedded_asset!` files each shader under the path
`file!()` gives it, and cargo writes that relative to the **workspace** root;
bevy's watcher strips its *own* base path off every changed file before looking
it up, and that base is `CARGO_MANIFEST_DIR` — this package, two directories
deeper — unless `BEVY_ASSET_ROOT` overrides it. Every lookup would miss, and
the failure is completely silent: a client that watches, notices, and reloads
nothing. A hard stop naming the right value is the only honest answer, since
the reload is the whole feature. Nothing else changes: the asset root proper is
already an absolute path, and an absolute join replaces the base rather than
extending it.

`BAYLEE_DEV_CONTROL` is on that line for a reason of its own and is the piece
most easily dropped: `--features dev-control` builds the harness in but opens
no socket without it, so a launch missing it hot-reloads perfectly and has
nothing to stop the picture with — and stopping the picture is half of what
the line is for.

The proof is the counter-test, because "the picture changed" is worth nothing
on a table that animates on its own. Pause the clock, screenshot twice, and the
two files are byte-identical; then turn `FELT_CLOTH` magenta and the felt is
magenta in the next screenshot; then put the colour back and the frame returns
byte for byte. The middle step is the claim, and the two outer ones are what
make it a measurement.

`--features dev-dylink` is the neighbouring feature and it is documented here
mostly to stop it being rediscovered: it links bevy as one shared library, and
on this crate a one-line edit to `main.rs` rebuilds in 2.0 s statically against
1.6 s through the dylib, for a two-minute first build. The workspace's
`[profile.dev] debug = "line-tables-only"` had already taken the link cost this
would have saved.

Both features were written up as impossible at bevy 0.19.1, with a resolver
error to prove it — `bevy_dylib ^0.19.1` and `notify-debouncer-full ^0.7.0`
each "could not be selected". Both crates had been on crates.io the whole time.
What had stopped was this machine's registry index cache, a year stale for
those two entries and never revalidated, so an error naming crates.io was
describing one laptop. Cargo's manifest carries the longer version of that;
the short one is that a resolver failure against a crate that plainly exists
is a claim about the local index until a `curl https://index.crates.io/…` says
otherwise.
