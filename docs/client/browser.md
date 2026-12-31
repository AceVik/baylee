# Playing in a browser

[Documentation](../README.md) › [Client](../client.md)

**What this is.** The page, its storage and the features available there. **Normative.** **For** players and web developers.

**In short.** A gateway page plays at that gateway. Baylee’s own page offers a choice. Opening a link must not silently change the destination. Check which data the browser keeps on this device.

## In the browser

`trunk serve index.html --release` from `crates/baylee-client/` serves the
client on <http://127.0.0.1:8080> (card art streams from the Scryfall CDN on
first use, so the first minute needs a network connection). The build that
ships is §"Serving it at /play/"'s. Two notes: always build `--release` (a
dev-profile wasm is ~350 MB), and the acceptance deck file is embedded with `include_str!` because a browser
has no filesystem.

Fonts are not embedded, and that is what `<link data-trunk rel="copy-dir"
href="assets">` in `index.html` is for. Bevy's asset server resolves
`fonts/Faustina.ttf` against `./assets/` in a browser exactly as it does
natively, but nothing puts that directory into `dist/` unless trunk is told
to — and the failure is silent: no error, just every glyph the client draws
rendering as nothing. The icons and the mana symbols are that; a native run
never shows it, because a native run reads the directory in place.

## Selecting the gateway

On a gateway page `gateway_list::page_gateway` takes the serving origin.
`with_page` lists just that gateway. Baylee’s own page has the account
worker [described below](#baylees-own-page).

A link can come from anyone. Ignore destination and seat parameters on
served pages and clear the query in `boot.js`. Only local development
accepts a gateway override (`?gateway=http://127.0.0.1:28766` for
`trunk serve`) or a loopback website override. See
[the address tests](../../crates/baylee-client-core/src/webpage.rs).

## Preferences and storage

The missing filesystem is why settings take a second back end. Natively
they are JSON files in the client's config directory; in a browser the identical
JSON lives in `localStorage` under `baylee:client-settings`, scoped to the
origin the client is served from. Both are best-effort — a corrupt file, a
private window, a browser set to block site data — so `ClientSettings::load`
falls back to defaults rather than failing a launch.

**Where the files live** (`client-settings.json`, `preferences.json`,
`offline-decks.json`, `crash-report.json`, …) starts with
`client-core::userdirs::user_dir`, a pure function of the operating system
and environment. On Android the settings store also checks the app directory
provided by NativeActivity. Both decisions have platform-independent tests.

| System | Settings and card-art cache |
| --- | --- |
| any, when set | **Settings** `$XDG_CONFIG_HOME/baylee` (app-private only on Android). **Cache** `$XDG_CACHE_HOME/baylee` (absolute only) |
| Windows | **Settings** `%APPDATA%\Baylee`, else `%USERPROFILE%\AppData\Roaming\Baylee`. **Cache** `%LOCALAPPDATA%\baylee` |
| macOS, iOS | **Settings** `~/.config/baylee`. **Cache** `~/Library/Caches/baylee` |
| Linux | **Settings** `~/.config/baylee`. **Cache** `~/.cache/baylee` |
| Android | **Settings** app-private `~/.config/baylee` when available, otherwise the app's `no_backup/baylee`. **Cache** the app's cache directory |

Android may start without a home directory or with `HOME=/`. The client
resolves the fallback relative to the app's internal files directory. Settings,
offline decks and chat use the same guarded location across restarts and updates.

**Only the player's client opens that store.** Both back ends answer nothing
and write nothing until `settings::open_store()` is called, and only
`standalone::run` calls it. A unit test, an integration test and a bench never
pass through `run`, so none of them reads or writes the player's settings,
preferences, hand-built offline decks or card-text cache, on any machine. Tests must supply their own starting state.
`settings::store::tests::a_process_that_never_opened_the_store_reads_and_writes_nothing`
is the proof, and goes red when the door is taken out.

### Serving it at /play/

The live gateway's host serves the browser client at
**<https://gateway.baylee.app/play/>**. Caddy terminates TLS there and
hands every path to the gateway except `/play`, which
`scripts/server/play.caddy` answers from `/opt/baylee/web/play`; the gateway
has no route under `/play` and a test keeps it so
(`crates/baylee-gateway/tests/e2e_play.rs`).

- **Build.** `trunk build index.html --release --locked --public-url /play/`
  in `crates/baylee-client/`. `baylee-deploy stage` runs exactly that on the
  server when trunk and the `wasm32-unknown-unknown` target are installed
  (`rust-toolchain.toml` lists the target, so rustup adds it on the first
  cargo run in the tree), before it stops the agent; `finish` installs the
  build with the gateway (a copy beside the old directory, then one rename),
  because gateway and clients ship as one build. Without the toolchain, or
  when the build fails, the client installed last stays and the backend
  deploys all the same. Trunk is pinned at **0.22.3** and installed once by
  hand, never by the script: `cargo install --locked trunk@0.22.3`. Its
  first build downloads `wasm-bindgen` and `wasm-opt` into `~/.cache/trunk`,
  so the server needs to reach GitHub then. Check the module, gzip and account worker
  bounds in [webclient.rs](../../crates/baylee-ops/src/webclient.rs).
  Where available, pack with zstd and Brotli so the server can send the
  precompressed files. The browser decodes the two `.browser.webp`
  paintings and copies them into textures. This avoids permanently growing
  the WebAssembly heap. Warn and leave a painting dark if the copy fails.

## Serving and caching the files

- **Caddy.** `play.caddy` goes into the gateway's site block, imported ahead
  of the proxy, with the proxy in a `handle` of its own; its header says how.
  `/play` redirects to `/play/`; trunk's content-hashed files
  (the client JS, wasm and page CSS with 1–16 lowercase hex digits,
  since Trunk skips leading zeroes) are cached for a year as `immutable`,
  everything else (the page, `boot.js`, `assets/`) is `no-cache` and
  revalidated; `.wasm` is served as `application/wasm`; answers are zstd or
  gzip compressed; and nothing is logged. So a new release reaches a player with
  the next load of the page: the page is never cached, names its files by their
  content, and there is no service worker to serve an old one. A page that was
  open across a deploy speaks the old protocol until then; the gateway refuses
  it with `update_required`, and the client says to load the page again
  (`refusal::say`).
- **The bare address.** `scripts/server/start.caddy` sends exactly
  `https://gateway.baylee.app/` to `/play/` (302, never permanent: a browser
  would keep a 308 for good) and touches no other path. It is a file of its own
  because it goes live on its own: only once a player can sign in there. Until
  then the bare address leads to baylee.app.
- **The policy.** `default-src 'self'; script-src 'self' 'wasm-unsafe-eval';
  style-src 'self'; connect-src 'self' wss://{host}` and the three Scryfall
  hosts (`images::SCRYFALL_CDN`, `SCRYFALL_BACKS_CDN`, `SCRYFALL_API`) and the
  one folder newer signed artwork is published in (`docs/dev/media.md`), plus
  `object-src`, `base-uri`, `form-action` and `frame-ancestors` shut.
  `'wasm-unsafe-eval'` compiles the client and allows no JavaScript `eval`.
  So the page carries nothing inline: its stylesheet is `web/page.css`, and
  `Trunk.toml`'s `pattern_script` writes, where trunk's inline loader would
  stand, a tag loading `web/boot.js` with the hashed file names on it.
  `boot.js` wakes sound on the first press, then starts the wasm.
  `softkeys.rs` styles its input through the CSSOM, which the policy allows,
  and not with a `style` attribute, which it refuses.
  `crates/baylee-client-core/tests/play_caddy.rs` holds all of this: the
  policy against the client's host constants, the constants against every
  Scryfall address in the client's source, the snippet against the deploy,
  the page against inline code, and (ignored, it builds the wasm) a real
  trunk build against the snippet's hash pattern.
- **One gateway per page.** `connect-src` names this gateway only, so a page
  served by one gateway cannot play on another, and the client lists no other.
  Another gateway serves the same build under its own `/play/`, and a player
  who wants several uses the native client.
- **One tab plays.** `boot.js` holds a Web Lock named `baylee-play`. A second
  tab says that Baylee is open in another one and offers *Play here*, which
  stops the first; two would share one session and one table and take both away
  from each other. A page the browser brings back from its back cache starts
  over.
- **A hidden page plays on.** The game takes a step with each frame, and a
  browser asks a hidden page for none: a turn the player skips would keep the
  table waiting, and a ranked game must hear every few seconds that its seat is
  taken. So `boot.js` starts `web/clock.js` (named by its content, as every script a
  worker starts with) in a worker, which beats four times a
  second while the page is hidden, and each beat hands the game the frame it asked
  the browser for (`playOnWhileHidden`). Such a frame draws nothing
  (`standalone::page`). The page's own timers would not do, a browser slows them
  to one a minute. A browser that freezes the page stops this clock too, as a
  phone does that puts the browser away and a laptop that falls asleep. The first
  frame afterwards is then ten seconds late or more, which every platform treats
  as a lost line (`lifecycle`, `passing`): the client dials again and says so.

## Starting on a small device

- **Ask before loading.** A phone can run out of memory and reload
  the game repeatedly. Where the first pointer is a finger (`(pointer: coarse)`, as
  `shellkit::size::touch_first`), `boot.js` says so in the browser's language,
  with what a first visit downloads, and fetches the WebAssembly only after
  *Start anyway*. A device that has drawn the game once goes straight in
  (`baylee:drawn` in its local storage). A page that went without being left
  (`baylee:playing` is still in the tab's storage) died, and the next one asks
  again instead of dying in turn. A desktop is asked nothing.
- **WebGPU or a sentence.** The client renders through WebGPU only. Trunk
  preloads the JavaScript module. The post-build hook moves the wasm
  SHA-384 digest from the fetch preload to the bootstrap tag so Safari
  does not download the game twice. After finding a compatible adapter,
  `boot.js` makes one same-origin request with that integrity check.
  The browser requests the cloud portrait when the front door begins to leave
  or the memorial is opened, instead of holding the initial screen for a
  picture it does not yet show. Native builds retain it at startup.
  A loading indicator stays until Bevy's
  `PostStartup` event. On startup and render failures the page offers
  a reload without including exception data. It uses the browser's first
  supported interface language. If no adapter is available it explains why
  (no WebGPU, not a
  secure context, no usable adapter) and which browsers run it, instead of
  leaving a black page. As of the gpuweb implementation-status page
 : Chrome and Edge from 113 (Linux: Intel Gen12+ from 144,
  NVIDIA on Wayland from 147, others behind a flag), Chrome on Android from
  121, Safari 26 on macOS, iOS and iPadOS, Firefox 141 on Windows and 145
  (Apple silicon) or 147 on macOS; Firefox on Linux and Android not yet.
  WebGPU exists only in a secure context, so over plain http the page works
  on `localhost` alone.
- **Signing in** (`docs/history/2026-12-30-proposals/browser-sign-in.md`,
  `docs/central-login.md` §"Signing in from a browser"). The player signs in on
  baylee.app and comes back with a code; the page never asks for a password.
  `boot.js` takes the code out of the address before anything loads and trades
  it for the gateway's session: a cookie no script can read, which is good for a
  new bearer and nothing else. The bearer stays in memory. While the gateway's
  Central does not serve this (`web_sign_in` in `GET /auth/config` is false),
  the door says so and leads to the desktop client.
- **A guest's** token is in `localStorage` ([guest sessions](lobby.md#joining-without-an-account)), where any
  script of the page's origin can read it. Sockets open with tickets bought
  over `POST /ws-ticket`, because a browser cannot put a header on a
  WebSocket.
- **What a gateway's page leaves out**, and says so where it would stand: Ranked,
  friends, chat, the account's own deck collection (encrypted under a key that
  never reaches the page), the Tower, Daily and Weekly, Advent, Adventure, the
  assistant, language-model seats, updates. The table's chat is left out too
  (`LobbyState::can_use_contacts`): a page keeps its chat keys in memory, so
  every visit registered another device, and after five the account had none
  left for its desktop, while everybody at the table had to verify each one. The
  others at a table are told that this player does not see the chat. A device
  that stays in the browser would change that and is not built. Offline play
  works, on the one thread a page has. Decks built in a browser are the gateway's collection,
  which the desktop client can import.
- **Safari's WGSL**. Bevy 0.20 writes `let texture = binding;` in
  its material, the language feature `texture_and_sampler_let`, which Safari 26
  and Firefox 162 do not list. Safari refuses the shader, every frame after it
  fails, and the picture stands still where the table should open. Where a
  browser lacks the feature, `web/wgsl.js` puts the binding in the place of its
  name before a shader module is made.
- **Its pace and its quality** (`quality/page.rs`). A page has to find
  out three things a window is told. Whether the player is there: while they
  type, the page's text field has the keyboard and not the canvas, so the page
  is asked and never `Window::focused`, or every form ran at the background's
  30 pictures a second. The display's refresh rate: it is read from two dozen
  refreshes every half minute; a rate the display has is then drawn at the
  display's own beat, and a slower one asks for its picture half a refresh
  early, because a page's timer can only ask for the next one. The graphics
  card: WebGPU keeps its name back and WebGL tells it, so a new player's
  machine starts at the same level as in the desktop client.
- **What the page keeps** (`files.rs`). The settings and a guest's
  token are in `localStorage`. Whole files, the records of games against the
  house, lie in the origin's private file system. `files::Shelf` is a folder of
  such files with the same calls on every platform, all of them asynchronous,
  because a page cannot wait for its browser. A write takes the file's place
  when it is complete, so closing the tab in the middle of one leaves the file
  as it was. One write is under way at a time and the steps played meanwhile go
  into the next, so a tab closed in the middle of a game loses the last moment
  of its record at most. Only pages of the same origin can read these files, the
  browser counts them against the site's quota, and clearing the site's data
  deletes them. The page never asks for storage that the browser may not clear:
  Firefox would ask the player for it. Where there is no such store (a private
  window in Firefox, blocked site data) or it is full, a record is not kept and
  the game goes on.

## Work and memory

- **What a page has in memory**. Its WebAssembly memory grows and never
  shrinks, so what counts is the most it ever holds at once. A picture from a
  file goes to the graphics card whole (`pixels.rs`), and so does every picture and
  mesh the client makes and does not change. Bevy would keep the letters on both
  sides, a picture of a megabyte for every font and size, for good.
  `pixels/letters.rs` looks once a second, on every platform: a picture no line
  points into goes, and one whose letters have not changed for three looks keeps
  only its side on the graphics card. A letter that comes later opens a second
  picture. Whoever reads the pixels of a line's letters marks the line
  (`pixels::ReadsLetters`, the lobby's gilded wish). The rules themselves are in the module once: whoever wants a local
  game takes it from `baylee_engine_local::session::open`, because a crate that names
  `LocalGame<D>` compiles them again, which is 4 MB.
- **Work beside the frames** (`beside.rs`). A page has one thread, so
  what the desktop hands to its thread pool would stand in the way of the next
  frame. `Beside` runs the same work in slices of 2 ms between the frames of a page.
  The table cloth's slow fields are baked that way: until then a page worked them
  out for every pixel of every frame, for as long as the table stood.
- **The keys.** winit keeps every key the canvas hears from the browser.
  `boot.js` gives some back: F5, F11, F12, and Ctrl or Cmd with R and L. With
  Ctrl or Cmd+V the browser goes first, so that pasting needs no permission for
  the clipboard; the client hears the key once the text is there.
- **On a phone** the first pointer is a finger (`shellkit::size::touch_first`):
  the touch layout stands from the first frame, and the notice that this is a
  test version with it ([mobile.md](../mobile/package.md) §"A test version, and saying so").
- **The smoke test.** `cargo tools web smoke <dist>` serves a build under the
  snippet's own headers, opens it in headless Chrome and checks that it draws,
  that the browser refused nothing and no file is missing, that a sign-in's way
  back reaches the gateway with the address clean and a spent code goes
  nowhere, that one tab plays, and that a phone is asked before it downloads
  anything while a desktop is not. The release runs it before the server
  package is packed (`server-package` in `ci.yml`).
- **What the page keeps.** `cargo tools web keep <dist>` visits a build three
  times. First it is offered a forged media catalog, which it has to refuse
  while its own film runs, and plays some turns offline. Then a signed catalog
  one revision on is there: the page has to keep it with its films, and list and
  show the replay of the game. On the third visit the media host answers
  nothing, the kept film has to run, the game goes into the archive, and a
  report arrives with its picture. Nothing leaves the machine: the browser hands
  the media host's requests to the test. Nobody but the media key's owner signs a
  catalog the page accepts, so the test serves the build with a key of its own in
  that one's place (`web/keep.rs`); the build has no switch for it. It has to be
  built from the checkout the tool runs in. The release's own checklist has it
  ([releasing.md](../releasing.md) §"Cutting one").
- **The first turns.** `cargo tools web play <dist> --gateway 127.0.0.1:PORT`
  first opens the page with one byte of every film changed, of which it may draw
  no picture, and again with the films as they are, which have to run. Then it
  plays on a test gateway of this machine that takes guests: a guest signs
  in, takes a starter deck, opens a table with three house players and passes
  until turn 5. It believes no press: each step has to lead to its request, and
  the game is followed by the views its socket brings the page. An error in the
  console, a file the build does not hold, a refusal at the table or the clock
  (`--seconds`) fails it, with a picture of where it stood.

### Baylee's own page

`https://play.baylee.app` is the same build, served by a site block of its own
(`scripts/server/play-app.caddy`). `boot.js` tells by its address that no gateway
stands behind it, and the client is then the desktop's: an account of Baylee Central,
the gateways Central lists, friends and chat, invitations, the account's own decks,
Ranked and the Tower. What protects the account, and against what, stands in
`docs/central-login.md` §"Baylee's own page"; here is how it is put together.

- **The account is not in the game.** `baylee-account-worker` is a second, small
  program in a worker beside the game. It alone holds the session and the master key.
  The game asks it by messages (`baylee-account`, `ToAccount`), and what the lobby
  calls is one interface: a direct call on a desktop, a message in a page. The game's
  own module does not link the code that could hold a key: a test of the gate reads
  what each of the two links (`platform/page_tests.rs` in baylee-tools).
- **Signing in** happens on baylee.app, as in a gateway's page. The code comes back
  behind the `#`, `boot.js` takes it out before anything loads, and the worker trades
  it for a session of twelve hours at most. A reload stays signed in.
- **A link** (`baylee://…`) opens the page as `#baylee://…` and waits in the tab until
  the player is signed in.
- **What it leaves out**, and says so where it would stand: administration (in the
  gateway's popover, for a page never asks who administers), Adventure,
  language-model seats and updates.

## Playing it in a browser

A compile check cannot show whether a browser displays the fonts or
allows the client to read a reply. Check both in the running page.

- Set `AssetPlugin::meta_check` to `AssetMetaCheck::Never` everywhere.
  The project ships no metadata files. A development server can return
  HTML for a missing file, which makes the font fail to load.
- For local cross-origin development, test both the preflight and the
  actual response. Keep credentials out of cross-origin requests. See
  [the gateway tests](../../crates/baylee-gateway/tests/e2e_cors.rs).
- Fill the viewport with the canvas and hide page overflow. The page
  does not request fullscreen. Check [desktop startup](start.md)
  separately.

For measured loads see [the run notes](../history/2026-12-31-client-runs.md).
