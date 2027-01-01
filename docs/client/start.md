# Launching the client

[Documentation](../README.md) › [Client](../client.md)

**What this is.** Startup options, fonts and platform checks. **Normative.** **For** packagers and client developers.

**In short.** Start the same client with a different host or display. A packaged copy must find its own assets regardless of the directory it starts in.

## What the client can be started with

`src/started.rs` reads the arguments before anything is
opened, read or written, and `started/arguments.rs` decides, as a pure function
over the list:

- `--help`, `-h`, `--version` and `-V` print and end with 0, wherever they
  stand.
- The game takes a `baylee:` link in any case (`links.md` §"Links from the
  website"), `--console` (Windows' log), `--staging` (below),
  `--auto-login-env <file>` and
  `--resume` (`restart.md` §"Restarting into an update"). As the first argument,
  `--mcp-seat`, a `dev-control` build's `--mcp-dev`, `--check-local-engine` and
  the client's own helpers (`--picture-frames`, `--cosmetic-frames`,
  `--baylee-relaunch`) make the process something other than the game.
- What a system may add by itself is passed over, since nobody typed it and
  nobody would see why the game did not start: an empty argument, a placeholder
  left standing (`%u`, `%U`, `%1`), `-psn_…` from older versions of macOS, and Cocoa's
  defaults (`-NS… value`, `-Apple… value`).
- Anything else is named in one line on stderr, without what follows a `=`
  (it can be a secret), and the client ends with 2.

A new argument goes into that function as well, or the client refuses it.
The program in a package is the launcher, which passes every argument on and
refuses none: it is never replaced and would refuse what a later client takes.
It passes `--help` and `--version` to the client it would start
(`baylee_update::launch::ask`), without a lock or a write, and hands on that
client's exit status. On Windows, where a release build has no console, both
print in the console the launcher was started from; the line about a refused
argument is seen only where stderr is redirected or `baylee-runtime.exe` is
started directly. A phone and a page have no arguments.

### A staging client

`--staging` makes this start a client of [staging](../central-login.md#staging). Nothing
else does: no link, no server, no saved setting and no environment variable. It must
stand before a `baylee:` link. Such a client

- signs in at staging's Central and has staging's gateway first in its list;
- refuses live's names, also when they are typed or come in a link, as a live client
  refuses staging's;
- keeps settings, sign-in, caches, lock and keychain entries of its own
  (`baylee-staging`), so it may run beside a live client;
- shows "STAGING" in the header and on the sign-in page;
- takes no updates, and says so in the settings. It runs the client that is in the
  package, so install the version you want to try;
- keeps the switch when it restarts itself.

A package from before the switch refuses it. Links from a website start or reach the
client without the switch, which is live's; to open one on staging, pass it after
`--staging`. On macOS the system gives a link to whichever client is running.

## Where a packaged desktop build finds its fonts

`standalone::asset_root` takes the `assets` directory **beside the executable**
when one exists, and the crate's own `assets` directory otherwise. The second
is baked in at build time as an absolute path, which is what `cargo run` needs
from any working directory, and it used to be the only answer. On a player's
machine that answer points into the build machine's checkout: a release built
on CI would look for its fonts under the runner's workspace. `target/debug/` has no `assets`
beside the binary, so a development build still takes the baked path.
`BEVY_ASSET_ROOT` and `dev-reload`'s check on it are untouched.

The choice is logged once at info, `assets from <path>`, after `LogPlugin` is
installed. That line is how a smoke test tells the two apart, because both
builds start and look the same. Test the fallback on a machine without the source tree.

## Verification

- `cargo test -p baylee-client --test integration duel_flow::` plays real games headlessly
  through the client's own path (host → view → board model → interaction).
- `cargo dev gate wasm`, part of `cargo dev land`, type-checks the crates that
  must keep compiling for `wasm32-unknown-unknown` (`gate::wasm` in `baylee-dev`
  names them). The browser-only paths (settings storage, entropy) compile
  nowhere else, so without that check they rot silently until the release's
  server package builds the page.
- Browser entropy is the `wasm_js` feature on `getrandom`, and nothing else.
  It used to need a `getrandom_backend` cfg in `.cargo/config.toml` beside it —
  `getrandom` 0.4 dropped that value from the ones it declares, so the flag
  stopped selecting anything and was removed. A stale rustflag is worse than
  no rustflag: it reads as load-bearing and is not, and cargo says nothing
  about a cfg value a dependency no longer knows.


## The first desktop frame

**The desktop waits for a rendered arrival screen** (`standalone::opening`).
The window opens hidden so winit can position and maximise it first. On
Windows and Linux, the renderer checks for a presented frame with a drawable
arrival material and a compiled blit to the window format. A GPU queue
completion callback then releases the window. Metal skips drawable acquisition
for an invisible window, so macOS shows a native Baylee logo on that same
window during startup. The callback crossfades it into the rendered arrival
screen over 140 ms, immediately with reduced motion. Neither path waits on
network probes or the animated background. Drivers that need a mapped window
get one within three seconds. The GPU watchdog gives them eight seconds from
the first visible update to finish drawing before releasing the cover and
music. Stalled frames that outlast the crossfade skip it. Logs distinguish `window
shown on frame N`, `arrival visible on frame N` and the watchdog warning.

A browser's canvas and a phone's surface are the page's and the system's
to show, and keep `visible` as bevy sets it. A minimised window
draws no frames: Windows sends no occlusion for it but resizes it to
nothing, which `quality::window_minimised` reads
(`docs/client/perf-client.md` §"Windows"). The hidden window is never
paced as minimised or occluded (`quality::pace`): Windows sends a hidden
window no event at all, not even the redraw winit asks for, so a loop
paused at 0 fps before first paint could sleep for good with the window
hidden.

## The desktop icon and window name

The native window and in-client app name are `Baylee`. On macOS the standalone
client also installs the bundled `brand/baylee.icns` into AppKit at startup,
so Cargo/direct launches use the same Dock icon as the packaged `.app`.
The setter runs on the main thread and accepts only a decoded, non-null image;
the installed image is read back to verify the assignment.

On Windows and Linux X11 the client sets its window's icon itself
(`window_icon.rs`), since Bevy (0.19, and 0.20 still) has none: once winit has made the primary
window, a main-thread system reaches it through `bevy::winit::WINIT_WINDOWS`.
Windows loads the executable's own icon resource (ordinal 1, `build.rs`) at
the title bar's and the taskbar's size; X11 takes `brand/baylee-window.png`.
The window is named `baylee` (`Window::name`): Wayland's `app_id` and X11's
`WM_CLASS`, matching `baylee.desktop`, from which a Wayland shell takes the
icon. On Windows the process claims the `AppUserModelID` of the setup's
shortcuts before its first window. Where each package puts the icon:
`docs/releasing.md` §"Installers".
