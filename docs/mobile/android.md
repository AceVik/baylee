# Running an Android development build

[Documentation](../README.md) › [Mobile](../mobile.md)

**What this is.** Installing a test client and reaching it from the harness. **For** platform developers and testers.

**In short.** Choose the address the phone can reach. Test the installed package and the input connection separately. Close the test client when done.

## Development clients

Three surfaces, one client, and one requirement that decided the whole shape:
**dev-control has to reach the client while it runs on the phone.** That rules
out the browser build as the answer — `devctl.rs` is a `TcpListener`, and wasm
has no sockets — so Android is a real APK and iOS a real `.app`, and the
browser stays what it was: a fallback with no remote control.

The loopback bind stays exactly as it was, and that is the point. `adb forward`
connects this machine to the **device's** own 127.0.0.1, and the iOS simulator
shares the host's network stack outright, so a harness that listens on
loopback is reachable from here on both without ever being reachable from the
network.

## What is installed, and where

`cargo dev android` sets everything an Android build needs for its own build
only — `JAVA_HOME` (Homebrew's JDK 17 on macOS; `/usr/libexec/java_home` does
not find it), `ANDROID_HOME`, `ANDROID_NDK_ROOT` (the NDK's toolchain for this
host: macOS, Linux or Windows), the NDK's `clang` as the C/C++ compiler and
linker for `aarch64-linux-android`, and the SDK's own `cmake` on `PATH`. A
value already set in the environment wins. `cargo dev android env` prints the
same as `export` lines (PowerShell assignments on Windows) for a shell that
wants them by hand, `eval "$(cargo dev android env)"`. Never put it in a shell
profile: an `ANDROID_NDK_ROOT` left set in every terminal is how a desktop
build picks up a cross compiler by accident.

Beyond the SDK that was already here, this needs one thing:
`rustup target add aarch64-linux-android aarch64-apple-ios-sim`.

## Android

```sh
cargo dev android                          # LAN address, dev-control on
cargo dev android --gateway http://127.0.0.1:28766 --run --device <adb serial>
cargo dev android --id local.baylee.trial --env RUST_LOG=wgpu_hal=debug
```

It prints the APK's path, `target/aarch64-linux-android/debug/apk/<id>.apk`,
and the commands to install it and to reach it by hand. `--run` does it:
`adb reverse` for the gateway's port, the install, the start.

**One builder makes every APK**, `crates/baylee-dev/src/mobile_release/android.rs`:
the release's, its training's, a trial's and this one. `cargo` builds the
library, `aapt2` compiles the manifest and the icon, `jar` adds the library
and `classes.dex`, `zipalign` and `apksigner` finish it. The four differ in
their manifest only: a development client is debuggable, may dial a gateway
without a certificate and has an id of its own (`local.baylee.client`, or
`--id`), so it stands beside an installed Baylee and beside another branch's.
It can never take `app.baylee.client`.

Five things about that are worth knowing before changing any of them.

**The package has two classes.** `app.baylee.client.BayleeActivity` is a
`NativeActivity` with five methods that have no body: Android hands the
answer of its document picker, a link, its memory warning and the activity's
end to methods of the activity's class, and `NativeActivity` keeps them to
itself. Nobody compiles Java for it. `mobile_release/android/dex.rs` writes
the tables of `classes.dex` for both classes, and a test reads them back.
The activity bodies are in `crates/baylee-client/src/activity.rs`, found by their names
(`Java_app_baylee_client_BayleeActivity_…`). The builder refuses a library
that lacks one. To add a method, add it to both. Android calls them on its own
thread, before the game is up and while it sleeps, so a body leaves what it
was told in a static and does no more. The old name,
`android.app.NativeActivity`, is still there as an `activity-alias` with the
icon: an icon on a home screen names what it starts, and one placed before
0.6.0 would vanish with the name.

`BayleeBiometric` extends the system prompt callback and implements the
negative button listener. Only `baylee-quick` loads it, through the activity's
class loader on API 30 or later. Its callbacks are dormant until the client
links that crate. The play and development manifests declare `USE_BIOMETRIC`.
All packages disable backup. The [device record](../accounts/native-credential-store.md#device-sign-in)
also goes in Android's no-backup directory.

**An Android app never calls `main`.** It loads `libbaylee_client_android.so`
and calls `android_main`, which is why `crates/baylee-client-android` exists at
all: a crate's `crate-type` cannot be made conditional on the target, so
`cdylib` on `baylee-client` itself would link a half-gigabyte shared object on
every desktop `cargo build --workspace`. The shim declares **every** dependency
under `cfg(target_os = "android")`, so off Android it is an empty `.so` that
links in no time. `#[bevy_main]` writes the entry point, and it needs bevy's
`android-native-activity` feature — without it `android-activity` refuses to
compile at all, with six `cannot find type …Impl` errors and a
`compile_error!` explaining why.

**An Android app inherits no environment.** A development client can be
given one: `--env NAME=VALUE`, as often as needed, goes into the package as
Android's own `wrap.sh`, which starts the process of a debuggable app (from
Android 8.1). A client for a local Central takes
`--env BAYLEE_CENTRAL_DEV_ENDPOINT=http://127.0.0.1:28790`, with
`adb reverse tcp:28790 tcp:28790`, because it accepts no address but
loopback. Everything else is compiled in: `BAYLEE_GATEWAY` and
`BAYLEE_DEV_CONTROL` cannot be read at runtime there, so on Android and iOS
they fall back to `option_env!` — compiled in, and *after* the two runtime
lookups, so the iOS simulator's `SIMCTL_CHILD_…` still wins. Changing the
gateway therefore means a rebuild, and `crates/baylee-client/build.rs` is what
makes cargo notice: without its `rerun-if-env-changed` the phone would keep
dialling the address from the previous build with nothing anywhere saying so.

## Landscape and scaling

Two canvases, one for the shell and one for the
table. At the table, native mobile and desktop share a minimum layout area of
1280 × 720 logical pixels. Below either edge the smaller ratio scales the
canvas and pointer coordinates together. At 844 × 390 this leaves the height
at 720 layout units and keeps the extra width for the table. Mobile keeps
touch input and the host OS keeps its original DPI.

Everywhere else (sign-in, lobby, decks, settings, chat) a **phone has a canvas
of its own**. A phone is a window under a finger less than 500
points high (`baylee_client_kit::scale::is_phone`), in the app and in a page
alike. Its canvas is 480 units high (`PHONE_CANVAS`), and lower on a lower
phone rather than smaller: a unit is never worth less than 0.8 points
(`PHONE_UNIT`), and what the camera cutout takes comes off the canvas. The
shell then lays itself out in its `Phone` frame, and `ShellMetrics` holds its
floors in points of the glass: 44 for whatever is pressed, 11 for the smallest
letters and 12 for a body. A panel opened over the table (settings, report)
has the same sizes in the table's units (`ShellMetrics::under`), and the open
chat is a sheet from the header to the window's foot. Tablets and desktops
keep their canvas and their layouts; under a finger what had been smaller
there than the rest (the chat's controls, a search box's help, a slider) is a
full target too, and under a mouse every size is as it was (the chat's
channel names there no longer break inside their boxes). The phone's deck builder
has Import, Export, History and Delete in its header's `⋯` menu.
`baylee-client-e2e`'s `touch_sizes` measures all of it.

A table is played
across and not down, and the activity is placed before a frame is ever drawn —
so a client that asked for landscape once it was running would start portrait
and turn. The manifest carries `screenOrientation="sensorLandscape"` (both
landscape directions, neither portrait
one, and the device's own rotation lock is not consulted); the iOS side is
`UISupportedInterfaceOrientations` in `mobile.rs`'s plist, saying the
same thing.

## One game per process

winit makes one event loop per process, and
Android likes to keep a process and give it a new activity. So the activity
takes every configuration change itself (`CHANGES` in the builder: a
foldable's other display, the evening's dark mode, another language, a second
SIM card), because Android would end it for one that is not named. Until 0.5.4
switching to dark mode froze a running game. And when the activity does end,
by *Quit* or by Android, the process ends with it
(`BayleeActivity.onDestroy`): until 0.5.4 a client that was quit did not
start again until Android had dropped its process
(`RecreationAttempt` in the log).

**Nothing waits past the last frame.** Android may end a client that is off the
screen without another word. So whatever the client holds back to write it once
is written in the frame that leaves the screen, as it is when a desktop's client
is closed: a setting (it waits 1.5 s), the edit of a deck (1 s), the chat's state
(2 s). A writer that waits says so with `leaving::on_leaving`
(`crates/baylee-client-table/src/leaving.rs`); a new one has to. The rest never
waits: the window's settings, a deck that was saved and a message are on the disk
when they happen, and a running game's record is appended step by step, whole
after each (`records/live.rs`). `onDestroy` comes on Android's own thread and can
overtake that frame, so it waits for it, two seconds at most. What an ended
client does not do is send its chat history to Central; it goes with the next
change of it, whole.

A deck deleted less than six seconds ago still has its Undo. Leaving the
client's screen ends that as leaving the Decks screen does: the deletion is
sent in the last frame, and the frame waits for the answer, one second at most
(`lobby/decks/undo.rs`). With no answer by then the process may end before the
server has heard of it, and the deck is there again.

**The address depends on where the client runs**, and this is the part that is
guessed wrong:

| where | the gateway is |
| --- | --- |
| Pixel on WiFi | `http://<this machine's LAN IP>:28766` |
| Pixel over USB | `http://127.0.0.1:28766`, after `adb reverse tcp:28766 tcp:28766` |
| Android emulator | `http://10.0.2.2:28766` |
| iOS simulator | `http://127.0.0.1:28766` |

`cargo dev serve-lan` starts the gateway (it needs `DATABASE_URL`, like any
gateway) on every interface (`BAYLEE_BIND=0.0.0.0`, where a gateway started
any other way listens on loopback alone) and one agent, and prints all four.
Over a cable `--gateway http://127.0.0.1:28766` with `adb reverse` is always
right.

### dev-control over the cable

```sh
adb forward tcp:28773 tcp:28770
curl -s localhost:28773/health
```

28773 on this side because 28770 and 28772 are taken by clients running on this
machine. Screenshots go to the one directory on the device the app may write
to, and come back through `run-as` — which is what a debuggable package is
for, rather than cosmetics:

```sh
curl -s -XPOST localhost:28773/screenshot \
     -d '{"path":"/data/data/local.baylee.client/files/shot.png"}'
adb exec-out run-as local.baylee.client cat files/shot.png > shot.png
```

**Install with `--no-incremental`.** `adb install -r` on a phone that supports
it streams the APK and lets pages arrive on demand, and this one does not
survive it: the app dies before bevy starts with `Fatal signal 7 (SIGBUS),
code 2 (BUS_ADRERR)` in `__dl_load_library` — the dynamic linker reading a
page of `libbaylee_client_android.so` that is not there yet. It looks exactly
like a crash in the client and is not one.

### Wireless debugging

The phone's *pairing* port is not its *connect* port, and only mDNS knows
either. With "Wireless debugging" open on the phone and the pairing dialog
showing, `adb mdns services` advertises both:

```sh
adb mdns services
# …  _adb-tls-pairing._tcp   <device>:<pairing-port>   # only while the dialog is open
# …  _adb-tls-connect._tcp   <device>:<connect-port>
adb pair <device>:<pairing-port> <the six digits on the phone>
```

Then stop. The mDNS transport connects on its own, and an `adb connect` on top
of it gives one phone **two** transports, after which every command answers
"more than one device/emulator"; `adb disconnect <ip>:<connect port>` removes
the manual one and leaves the mDNS one.
