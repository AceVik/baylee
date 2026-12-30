# The client on a phone

## The Android package of a release

Since 0.4.4 a release can carry an Android package (owner, 19.12.2026), a
test version for 64-bit ARM and Android 8 or later:
`Baylee-<version>-android-arm64-test.apk`, with its `.sha256` and its
`.sig` (the Ed25519 signature every archive of a release has,
`docs/releasing.md` §"Signing"). iOS is not released and nothing here asks
for it.

**It holds no release up.** The package is built on the owner's Mac, where
the training runs, so it may come hours after the tag. A tag neither builds
nor waits for it nor mentions a missing one; the workflow `android.yml`
signs it and adds it to the published release, from the same commit,
whenever it is there. Nobody types a password (owner, 24.12.2026): the key
is in GitHub's environment `mobile-release`
([what that protects](#where-the-android-key-is)). Three steps, at the
release commit in a clean checkout, on the Mac:

1. **Build it** (nobody's key; two long builds with a training between them,
   so start it as soon as the release commit stands):

   ```text
   export BAYLEE_FEEDBACK_PUBLIC_URL=https://feedback.baylee.app BAYLEE_REPORT_PUBLIC_URL=https://gateway.baylee.app
   cargo build --locked --profile tools -p baylee-dev -p baylee-tools --bin baylee-dev --bin baylee-tools
   target/tools/baylee-dev mobile-release android --device emulator-5554
   ```

   The two addresses are compiled in, as in the desktop packages
   (`docs/releasing.md`); without them the APK has nowhere to send a report.

   It installs an instrumented client under a random id on that device, lets
   it play a local match for 600 frames, builds the release client from the
   counts and leaves it **unsigned** in `<output>/<commit>/android-unsigned`
   with its build record. The output is
   `~/.local/share/baylee/mobile-release` unless `--output` says otherwise.
   It took 34 minutes on the M1 Max (20.12.2026: 19:30 for the instrumented
   build, 1:12 for the training, 13:34 for the profiled build) and prints
   when each phase began. The last lines are the command for step 2.
   Before you send it, **start the built package on a real phone**: the same
   commit under an id of its own, which leaves an installed Baylee alone, signed
   with this Mac's development key.

   ```text
   cargo dev android --release --no-dev-control --id local.baylee.trial --run --device <serial>
   ```

   The front door has to appear, and a game against the house has to reach its
   first turn. Tests on a computer do not show what Android itself refuses: on
   30.12.2026 all of them were green and no phone started the client, because
   Android would not read `classes.dex`. Afterwards take the trial away with
   `adb -s <serial> uninstall local.baylee.trial`.
2. **Send it**, from any directory:

   ```text
   (cd '<that checkout>' && target/tools/baylee-dev mobile-release android --send)
   ```

   It checks the package against its build record and puts both into the
   private draft `client-profiles`, as `mobile-android-<commit>-unsigned.apk`
   and `.json`. The command can be repeated as often as it takes: what is
   sent is not sent again, and another file under one of the names stops it.
   `gh` has to be signed in as the repository's owner, because the workflow
   signs no package that anybody else uploaded. `--send --check` only looks
   whether the package is there and is what its record says.
3. **Add it to the release**, once the tag's release is published:

   ```text
   gh workflow run android.yml --repo AceVik/baylee --ref v<version>
   ```

   It takes the package built from exactly the tag's commit, signs it with
   the Android key in a job that runs only the SDK's `apksigner`, and checks
   in another that the build record belongs to this version, that the signed
   APK holds the built files byte for byte and nothing else but its
   signature, and that it is signed with the one certificate Baylee's
   packages have. Then it signs the APK with the update key, once the
   signer has checked its version and commit
   ([releasing](releasing.md#signing)), uploads the
   three files, downloads them again, compares them and adds the section
   "Android test version" to the release's notes. Started again after a
   failure it goes on where it stopped; it never replaces a file. (Signing
   the same package again on the same image makes the same bytes, so a second
   run meets its own files. If it ever does not, it stops and says that the
   release has another file.) Then install the published file on a real phone,
   over the version before it, and start it once: this is the first time the
   very package runs on one. A package that turns out bad is followed
   by the next version.

**The certificate** is public, and its SHA-256 is written down once, in
`CERTIFICATE` in `crates/baylee-tools/src/release/mobile.rs`, as
`apksigner verify --print-certs` reads it from the published 0.4.4 package.
The workflow's input `certificate` may be left out; one that names another
certificate stops the run, and so does a package signed with another.

**Signing by hand, the fallback.** If GitHub cannot sign, the owner does, in
the place of step 2 and in under a minute, in a terminal:

```text
(cd '<that checkout>' && target/tools/baylee-dev mobile-release android --sign)
```

The SDK's signer asks for the keystore's password; this tool never gets it.
The result is verified and goes with its record to the same draft, as
`mobile-android-<commit>.apk` and `.json`. Step 3 stays the same: a package
signed by hand comes before an unsigned one, and the run then never enters
the environment with the Android key. If a run has failed already, start a
new one, or re-run **all** its jobs: "re-run failed jobs" keeps what the
first job took and never sees the package signed since. A wrong password
signs and sends nothing. The command can be repeated: what is signed is not signed again,
what is sent is not sent again. The keystore is
`~/.config/baylee/signing/baylee-release.p12` with the key `baylee-release`,
unless `BAYLEE_ANDROID_KEYSTORE` and `BAYLEE_ANDROID_ALIAS` say otherwise.
`--sign --check` looks whether the package and the keystore are there,
without a password. The release Mac can also be set up to build, sign and
start the workflow by itself ([below](#optional-let-the-release-mac-do-it)).

### Where the Android key is

The keystore and its password are two secrets of GitHub's environment
`mobile-release`, `BAYLEE_ANDROID_KEYSTORE` (the `.p12` in base64) and
`BAYLEE_ANDROID_STORE_PASSWORD`. The keystore itself stays on the owner's
Mac and in the backup. The environment admits tags `v*` and the branch
`main`. It was stored with this, which shows nothing:

```text
base64 -i ~/.config/baylee/signing/baylee-release.p12 | gh secret set BAYLEE_ANDROID_KEYSTORE --repo AceVik/baylee --env mobile-release
```

**What this protects.** GitHub gives the two secrets only to a job that names
the environment and runs at a `v*` tag or on `main`. A pull request, from a
fork or not, gets neither, and neither does a changed workflow on any other
branch, also when the branch is named like the tag. In `android.yml` one job
has them, `android-sign`. It checks nothing out, compiles nothing and runs
no action but the two that carry files; each secret is in one step, the
password reaches `apksigner` by the name of a variable and never as an
argument, the keystore is a file only that job's user can read, and it is
deleted before the next action runs. The signer's own output never reaches
the log, only the kind of its error. Inputs, names and commits reach the
scripts as variables and never as program text.

**What it does not.**

- Whoever can push a `v*` tag can reach the key, as with the other release
  keys (`release`, `server-release`): the workflow that runs is the tag's
  own. The ruleset "release tags: admin only" leaves that to the
  administrators. While the environment also admits `main`, the same holds
  for whoever can push to `main`; `android.yml` does not need that.
- The key signs what lies in the draft for the tag's commit, and nobody can
  tell from an unsigned package who built it. So the workflow takes one only
  if the owner's account uploaded it. That keeps out a workflow's own token,
  which may write to the draft (`ci.yml`'s `client-profile` holds one for
  hours). It does not keep out somebody who has the owner's account or Mac.
- A key that got out cannot be exchanged like the update key: every
  installed app accepts only packages of its certificate.

**Which build replaces which.** Android installs a package over another only
when both are signed with the same key, have the same id
(`app.baylee.client`) and the `versionCode` is no lower. The code therefore
comes from the version alone (`baylee_update::version::build_number`):
`major·10⁷ + minor·10⁵ + patch·10³ + stage`, where the stage is the number
of a pre-release (`0.4.4-beta.o1` is 404001) and 999 for the release itself.
0.4.4 is the first package ever published, so any code would have done for
it; every later version is higher. The word "test" is in the file name and
the app's label, never in the id, so a finished version installs over this
one.

**A lost password or keystore.** Packages are out, so a new key makes every
installed one refuse the next version (the player has to uninstall first,
and loses what is only on the device). Neither can be read back from
GitHub's secrets. So keep the password in a password manager and the
keystore in an encrypted offline backup. If a new key has to be made after
all, as below, its certificate goes into `CERTIFICATE` before the next
version's tag, and both secrets are set anew.

**The signing host, once.** Install the Rust target and LLVM tools, the
Android dependencies below, SDK platform 35, build tools 35.0.0 and JDK 17,
and create the [release key](https://developer.android.com/studio/publish/app-signing)
in a private directory outside Git (mode 0700). keytool prompts for the
password.

```text
rustup target add aarch64-linux-android
rustup component add llvm-tools
keytool -genkeypair -storetype PKCS12 -keystore baylee-release.p12 -alias baylee-release -keyalg RSA -keysize 4096 -sigalg SHA256withRSA -validity 12000 -dname "CN=Baylee Android Release"
```

The training app uses the SDK's debug key. `--check` on any step verifies
what that step needs and stops. If Android times out waiting for the first
frame of the training activity, the host still waits up to ten minutes for
the completed profile.

**A trial build.** `target/tools/baylee-dev mobile-release android --trial
--output <private directory>` builds the release client of the working tree
without a profile, signs it with the SDK's debug key and prints the APK's
path, for an emulator. It has no build record, so nothing can publish it,
and no signed version installs over it: uninstall it first.

**It must keep compiling.** CI's job `android` runs `cargo check` for
`aarch64-linux-android` on every Rust change. Nothing else compiles the
client for Android before a package is due: from 16.12. to 19.12.2026 it did
not compile there (`reward/crest.rs` used the desktop-only
`baylee-client-world-ui` outside a `cfg`), and no job said so.

**The launcher icon** is rendered from the painting
(`assets/brand/baylee-icon.png`) by `cargo tools installers art` into
`scripts/installers/android/res`, which is committed and packed as it is: an
adaptive icon whose moon fills the circle no launcher mask cuts, in five
densities, and a plain one. `--review <directory>` writes previews under the
round, squircle and square masks.

### A test version, and saying so

Touch is behind the desktop's controls, so the Android client says what it
is (owner, 19.12.2026): the app is called "Baylee Test", a small "Test" chip
stands on the sign-in screen and in the lobby's header and explains itself
on a tap, and every installed version says it once at its first start, until
the player has answered. The words are one phrase in every language
(`TestVersionNotice`, `crates/baylee-client/src/testversion.rs`); the
release's notes carry the English ones (a test holds the two together) and
the website the same. No desktop build draws any of it. The browser client
does on a phone or a tablet, and only there
(`shellkit::size::touch_first`, the `pointer: coarse` query): the same chip and
the same first start, with words that name phones and tablets
(`WebTestVersion`). Before that, and before it downloads anything, the page says
how much memory the game takes and waits for *Start anyway*
([client.md](client.md) §"Serving it at /play/").

> This is a test version for Android. It isn't as far along as the desktop
> version, touch controls above all. Some things that work on the desktop may
> not work properly here yet. For the full experience, use Baylee on Windows,
> Linux or Mac.

### Updates on Android

Android lets nobody but the player replace an app, so the client downloads
nothing. It asks GitHub like a desktop, sooner when its gateway is newer
(`docs/client.md` §"Updating"), waits like one for a release whose Android
package comes later, and offers the newest release **that has an Android
package**, with a button to `https://baylee.app/download`. A server that refuses the client as too old
gets the same answer: the text names that page instead of claiming that the
client updates itself.

## Optional: let the release Mac do it

For versions after 0.4.4 a Mac set up for the steps above, signing by hand
included, can do them itself. `android-follow` looks every 15 minutes, while the owner is logged
in, for the newest published release without an APK, and builds, signs,
uploads and dispatches it. It is off until the owner sets it up, and the
steps by hand stay as they are.

**What it trusts.** Only a tag signed by a key the owner lists. Before
anything of the tag is checked out, the agent checks in a clone of its own
that the tag is GitHub's, is annotated, carries its own name and a signature
by a key in the signers file (`git verify-tag` with none of the user's git
settings), and sits on main at the version's own commit: its subject is
`chore(release): <version>`, alone or followed by a space or a comma. Every
other tag stops it. So once it is on, release tags have to be signed
([releasing.md](releasing.md#cutting-one)). It dispatches nothing while a
branch on GitHub has the tag's name.

**Where the boundary is.** The agent signs only with the key of the pinned
certificate, asks the finished APK for its certificate before the upload,
and gives its child programs none of its environment but a short list. It
builds and signs as the same user, though. Any program running as that user,
a build script of a dependency included, could replace the JDK, the SDK's
signer or the agent itself and so get at the password. The Keychain's rule
"this program only" does not prevent that. Whoever wants it prevented has to
sign under another account or on another machine.

**Setting it up**, once, on the Mac that already builds the package. Every
`android-follow` below runs in the permanent checkout of 1, which is also
where the job will run, and SIGNERS is an absolute path:

1. Keep a permanent checkout for it and make an ARM64 AVD of its own; it
   runs headless and read-only on port 5580. Sign `gh` in with an account
   that may write releases and start workflows. Build and install:

   ```text
   cargo build --locked --profile tools -p baylee-dev --features android-agent
   install -m 700 target/tools/baylee-dev ~/.local/bin/baylee-android-agent
   ```
2. Write the signers file, a line `<name> <public key>` for every SSH key
   that may sign a release tag, in the format of the server's
   ([deploy-hooks.md](deploy-hooks.md#signed-release-tags)). It must be a
   regular file that only its owner can write (`chmod 600`).
3. In Keychain Access, add a password item to the login keychain: service
   `app.baylee.android.release`, account `baylee-release`, the password of
   the release keystore (store and key share it).
4. Set the two addresses every release client is built with, as GitHub has
   them (`gh variable list --repo AceVik/baylee`).

   ```text
   export BAYLEE_FEEDBACK_PUBLIC_URL=https://feedback.baylee.app BAYLEE_REPORT_PUBLIC_URL=https://gateway.baylee.app
   ```

   The job of 5 keeps them. From the same shell it also keeps
   `BAYLEE_ANDROID_KEYSTORE`, `BAYLEE_ANDROID_ALIAS`, `GH_CONFIG_DIR`,
   `JAVA_HOME` and where Android's and Rust's tools are, if they are set; so
   use one shell for 4 and 5. It finds programs only in `~/.cargo/bin`,
   Homebrew's directories and the system's.

   Check everything. PIN is the certificate's SHA-256
   ([above](#the-android-package-of-a-release)). `--keychain` reads the password, so macOS asks now, while
   somebody is there: allow it always for this program. It then compares
   the key's certificate with PIN.

   ```text
   ~/.local/bin/baylee-android-agent android-follow --after 0.4.4-beta.o1 --certificate PIN --avd AVD --signers SIGNERS --check --keychain
   ```
5. Write the job, read it and start it:

   ```text
   ~/.local/bin/baylee-android-agent android-follow --after 0.4.4-beta.o1 --certificate PIN --avd AVD --signers SIGNERS --launch-agent | plutil -convert xml1 -o ~/Library/LaunchAgents/app.baylee.android-release.plist -
   cat ~/Library/LaunchAgents/app.baylee.android-release.plist
   launchctl bootstrap gui/$(id -u) ~/Library/LaunchAgents/app.baylee.android-release.plist
   ```

**A Keychain prompt nobody expects is denied.** macOS asks at step 4 and
again after you replaced the binary. While it waits, the log ends with
"waiting for Keychain approval". At any other time deny it, stop the agent and find out
what changed the binary.

**When something fails.** The log is
`~/Library/Logs/app.baylee.android-release.log`: each line has its time in
UTC, and a failure names its step. Beside the packages, in
`~/.local/share/baylee/mobile-release/agent`, `v<version>.json` holds the
step, the attempts, the last error and the next try. `--check` shows it too.
A failure is tried again after 15 minutes, one hour and four hours. After
that, or at once where trying again cannot help (no allowed signature, a tag
that is not on main, another certificate, another package in the draft), the
agent stops and posts one notification. A run that takes three hours is
ended and counts as failed. What fails before an attempt is counted (`gh`
signed out, no network, a signers file moved or open to others, an unreadable
`v<version>.json`) is only in the log and is tried again every 15 minutes
without end: after a release, look whether its APK came. Every attempt goes
on where the last one stopped: what is built is not built again, and a
package in the draft is only dispatched. Try a stopped version again with

```text
~/.local/bin/baylee-android-agent android-follow --retry <version>
```

The agent is finished once it has started `android.yml`. If the workflow
fails, re-run its failed jobs, or all of them once its files are gone (three
days) or the draft has another package than it took.

**Agent and hand.** Stop the agent before working on a version by hand, with
`--send` or with `--sign`: two builds of one commit differ. The draft takes
one signed and one unsigned, the workflow prefers the signed, and once one
of them is on the release the other cannot follow. To finish what it
built, build the two tools in a clean checkout of the tag as in step 1, run
step 2 or `--sign` there with `--output
~/.local/share/baylee/mobile-release/agent`, then step 3. The agent
dispatches a signed package already sent by hand, if it has the pinned certificate,
and leaves a release alone once it has its APK. After the dispatch it deletes
its unsigned build and keeps the last three signed packages.

**Stopping and updating.** `launchctl bootout
gui/$(id -u)/app.baylee.android-release` stops it, a build in progress
included; without its plist in `LaunchAgents` it stays off. To update the
binary, stop it, build and install as in 1, repeat 4 and start it as in 5.

## A private iOS build

Not part of any release. `target/tools/baylee-dev mobile-release ios
--device <UDID> --output <private directory>` trains on a registered iPhone
and signs an Ad Hoc IPA for the registered devices. It needs an isolated,
trusted Apple silicon host with Xcode, a signed-in Apple Developer team, an
unlocked signing keychain, a paired iPhone with Developer Mode, and the
target `aarch64-apple-ios`.

In the Apple developer account, [register the devices](https://developer.apple.com/help/account/devices/register-a-single-device/).
Create explicit iOS identifiers and matching certificates in the same team.
The host needs the identities with their private keys. Obtain public
certificate fingerprints with `security find-identity -v -p codesigning`.

| Purpose | Bundle ID | Certificate and provisioning profile |
|---|---|---|
| Training | `app.baylee.client.pgo` | Apple Development, [iOS App Development](https://developer.apple.com/help/account/provisioning-profiles/create-a-development-provisioning-profile/) including the training iPhone |
| Testers | `app.baylee.client` | Apple Distribution, [Ad Hoc](https://developer.apple.com/help/account/provisioning-profiles/create-an-ad-hoc-provisioning-profile/) including the registered test devices |

Keep both profiles outside the checkout and the IPA private, because its
embedded profile identifies devices. Install it via Apple Configurator on
the registered devices. The environment guide lists
[the variables](dev/environment.md#mobile-release).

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
0.5.5 would vanish with the name.

`BayleeBiometric` extends the system prompt callback and implements the
negative button listener. Only `baylee-quick` loads it, through the activity's
class loader on API 30 or later. Its callbacks are dormant until the client
links that crate. The play and development manifests declare `USE_BIOMETRIC`.
All packages disable backup. The [device record](native-credential-store.md#device-sign-in)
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

**Landscape and scaling.** Two canvases, one for the shell and one for the
table. At the table, native mobile and desktop share a minimum layout area of
1280 × 720 logical pixels. Below either edge the smaller ratio scales the
canvas and pointer coordinates together. At 844 × 390 this leaves the height
at 720 layout units and keeps the extra width for the table. Mobile keeps
touch input and the host OS keeps its original DPI.

Everywhere else (sign-in, lobby, decks, settings, chat) a **phone has a canvas
of its own since 28.12.2026**, which replaces the choice of 12.12.2026 to
squeeze the desktop's there too: at 844 × 390 that drew letters of 6 to 8
points and buttons of 24. A phone is a window under a finger less than 500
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

**A process draws one game.** winit makes one event loop per process, and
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
# …  _adb-tls-pairing._tcp   192.168.1.92:39295   # only while the dialog is open
# …  _adb-tls-connect._tcp   192.168.1.92:37139
adb pair 192.168.1.92:39295 <the six digits on the phone>
```

Then stop. The mDNS transport connects on its own, and an `adb connect` on top
of it gives one phone **two** transports, after which every command answers
"more than one device/emulator"; `adb disconnect <ip>:<connect port>` removes
the manual one and leaves the mDNS one.

## iOS simulator

```sh
cargo dev ios-sim --device "iPhone 15 Pro"
```

No Xcode project, deliberately: a simulator app is a directory with a Mach-O
binary and an `Info.plist`, nothing is signed, and `simctl install` takes it as
it is. A project would be a second place for the build settings to live in.
dev-control needs no forwarding here — the client binds *this* machine's
loopback. With Xcode 27.2, open Device Hub from Xcode's Applications
directory to see the running simulator. If the device is shown upright,
use Rotate Left so the landscape client is upright in the device frame.

**A phone's run loop is not a desktop's**, and this is the one line of code
the two phone targets needed. `WinitSettings::default()` is `game()`, which
asks for `UpdateMode::Continuous`; on iOS winit hands the thread to
`UIApplicationMain`, and nothing there wakes the run loop again — the client
drew the table once and then sat in `CFRunLoopRun` at 3 % CPU, alive, never
asked for another frame, with every dev-control request answering
`{"error":"no answer within 10s"}` because `pump` runs once per frame and
there were no more frames. `standalone::run` now inserts
`WinitSettings::mobile()` on android and ios: a 1/60 s `Reactive` wait, which
is a timer the run loop honours by itself, and which bevy's own
`winit_config.rs` names "default settings for mobile".

## The browser, as the fallback

`trunk serve index.html --release` from `crates/baylee-client/`, then the
phone's browser at `http://<LAN IP>:8080/?gateway=http://<LAN IP>:28766`. It
has no dev-control and it has one trap: the client renders through **WebGPU**,
which browsers only expose in a secure context, and a LAN `http://` origin is
not one. Chrome on Android will treat it as one if the origin is listed under
`chrome://flags/#unsafely-treat-insecure-origin-as-secure`; Safari has no such
switch, so on iOS this needs HTTPS or the native build.

## Touch operation in landscape

A short tap activates a control. On a labelled control, a stationary hold
of 380 ms reveals its explanation. It stays for five seconds after release
or until the next gesture. Tapping a disabled control with a reason shows
the reason immediately. The shell and table share this gesture and a
finger-sized reading panel. Moving more than nine logical window points,
bringing a second finger down, or cancelling disqualifies a tap even if the
finger returns to the original point. Scrolling and drag/drop still receive
their end events. These distances use window coordinates, before the canvas
is applied.

On the hand, battlefield, stack and choice cards, holding reads the card.
Slide sideways while reading to turn it. A swipe started before the hold
scrolls the hand. A player's plate opens details on tap outside targeting.
Holding the plate or the bottom player chip reads the details even when a
player is a legal target. The overlay has previous, next and close controls.
The short tap on a chip keeps its camera or targeting action.

Whether a finger held is decided by the frames that found it down. A page
that takes half a second to draw hands a short tap over with half a second
between its two ends; at most 100 ms of such a frame count
(`ui_button::let_go`).

### The table on a phone

A window lower than 500 points under a finger is drawn on a canvas 480
units high, so 44 points are about 54 units there. What is drawn and what is
touched are two sizes: a control is drawn about 35 points high, a text field
33, a row of a list 36, and a finger beside it still presses it as long as it
is within the 44 points around its middle and nearer to it than to any other
(56 for the answer that sends; `ui_button/reach.rs`). Letters have 11 points.
All these sizes stand in one file, `baylee-client-kit/src/phone.rs`, and only
a window that is a phone's glass takes them: a desk and a tablet have their
own and are not moved by a change there.

- **The bar** runs from end to end. The turn and its step stand at its left
  end, then what goes back (Cancel, Undo, None, Mulligan), the question in
  the middle, and at the right end the skip and the answer that sends. A
  question longer than its first sentence has a mark that reads the rest.
  Nothing lies over the bar in any state. A question the table itself
  answers (attackers, blockers, targets on the battlefield) keeps its sheet
  folded to one line in the middle of the bar, so that no card it asks for is
  covered; it says what the choice comes to, and a tap opens the sheet
  (`decisionfold`, `hud/ledge/drawer`). A fight that stands is told there
  too, in red where it reaches the player.
- **The stack** folds to its head over the board while only the player's own
  spells are on it, and opens for what another player adds
  (`StackFold::fold_by_itself`). A tap on its arrow does either.
- **The step** is written in words. A tap shows every step of both turns,
  which is also where stops are set (`hud/ledge/steps.rs`). The current step
  is marked, and one line says what the colours mean. The letters on the
  players' plates are left out.
- **Skip**: a tap skips the phase, a hold the turn (`hud/ledge/skip.rs`).
- **The hand peeks**: about 45 points of its cards stand over the window's
  edge and what can be played a little higher. Each carries its name and its
  cost in letters of a readable size (`hud/hand_drawer/title.rs`). A tap or a
  swipe up opens it,
  a swipe down, the arrow beside it or playing a card lets it sink. It is
  open while the engine asks for cards of the hand.
- **Playing a card**: two taps, the second on the armed card, also where the
  hand has sunk between them, or drag it out of the open hand past the bar.
  Lands take two taps as well; *Settings → Gameplay* has the switch for one.
- **The players** stand in a column of small plates down the left edge: life,
  hand, whose turn it is. A tap shows that player's board, a second tap or
  one on oneself brings one's own back, a hold reads the details. When a
  question could mean that player or a card on their board, the first tap
  shows the board and the second chooses the player.
- **One board at a time** from three players on (`boards.rs`,
  `client-core::tableview::boards`). A swipe sideways goes to the next. A
  fight is laid as the duel of the two it is between. A question whose cards
  lie on another board goes there by itself, a line says whose it is, and the
  view comes back when it is answered.
- **Cards** take the room there is: they grow while a board is nearly empty
  and shrink as it fills, two places at a time, so one new card does not
  move the rest (`layout/phone.rs`). Power, toughness and counters have
  letters of 11 points on the smallest card (`phonemarks`), and are turned to
  be read on a board across the table.
- **The doors** stand in a column down the right edge: the menu, the zones,
  and skip while there is something to skip. Log, chat and the rest are in
  the menu, whose door shows a dot when something in it is new. What they
  open stands beside them, so the same door closes it. The two standing
  orders are switches in the menu: a row says whether its order holds, and a
  hold says what it does. The menu opens at its head each time. A tap outside
  closes a menu, the steps and a card's abilities.
- **The order of triggers** stands at the lower edge over the whole bar, its
  answer where the bar's was.
- **Reading**: hold a card. Slide sideways to turn it, upwards for its words
  as text.
- **The guard**: an answer that sends is deaf for 350 ms after a new question
  appears, and until the finger that was down then has left
  (`input/answer_guard.rs`). A tap meant for the last question does not
  answer the next one.

For a reproducible offline check, run the `mobile_touch` end-to-end tests
with a dev-control client. `touch_sizes` photographs every place at two
phones, a tablet and a desktop and measures its controls and letters. They
inject native contacts into Bevy at 844 × 390. The development hook is excluded from release builds.

## Android landscape layout and typing

The Android activity draws behind the camera cutout. System bars hide on
focus and can be recalled by swiping. On focus or resize, the UI thread
measures the cutout after relayout. The larger inset on each axis applies
to both opposing edges for controls and camera framing. Backgrounds and
the main navigation strip still span the display. Modal scrims extend to
the edges too, with matching inner padding to keep the dialog in place.
The landscape minimum canvas fits inside that safe rectangle.

A field activation opens a single transparent Android editor. It holds
the IME connection across field changes. The lobby renders the text and
selection, translating Android UTF-16 offsets to UTF-8. Android window
panning is disabled. The lobby measures the covered height and lifts the
form only as far as the caret needs, keeping the UI scale constant.
Back dismisses the keyboard without submitting. With no keyboard up it means
what Escape means on a desktop: the topmost sheet, menu or prompt closes
(`standalone::back_is_escape`). The lobby and the deck builder hear it though
the system does their typing (`keyboard::go_back`), and a caret left in a search
does not hold its page. A desktop's Escape leaves neither the builder nor the
settings; Back does, as a controller's button does (`pad::WentBack`). A real
keyboard types on after Back, its arrows, Home and End too, and a field that a
cross or an Escape emptied is emptied in the editor (`Hold::follow`). Life and
mulligans use
numeric input and the clock requests time input. Android 11 and later use
IME insets. Earlier versions have a best-effort system inset fallback.

## A phone's keyboard in a field that reads keys

The report form, the chat's boxes, the question to the log's assistant, the name
a question asks for and the rows of the filter builder read keys on every
platform and say each frame that they have the caret and what they hold
(`SoftKeyboard::serve`, [client.md](client.md), "Two ways into a field").
`softkeys/relay.rs` lets the system's editor type for them. It knows nothing of
either system and is tested without one; `android.rs` and `ios.rs` do what it
orders and tell it how the editor stands.

- **It comes for a tap on a field**, or for Enter leading on from one, as in a
  browser. A caret that came by itself (a chat that opens) raises nothing. An
  app also brings it for a box that a tap opened to be written in, a chat's
  search or its question for a name (`Place::opens_to_write`), where a browser
  needs a second tap.
- **What the editor took becomes keys** (`strokes.rs`), so limits, suggestions
  and Enter are the field's own.
- **Enter is a line break.** Neither system tells of the key, so the editor for
  these fields has several lines (`TYPE_TEXT_FLAG_MULTI_LINE`, a `UITextView`)
  and its keyboard a Return key. A break among at most three new letters is
  that key; among more it came with a paste, which never sends a message.
- **What the field made of the text is written back** after two frames of
  silence, and only while the editor still holds what it was last seen with. A
  letter typed meanwhile is thus never overwritten; it goes to the game first.
- **Keys that reach the game directly** (a real keyboard's, a soft one's digits
  and deletes on Android) are read by the field itself and arrive in the
  editor by being written back. Only for the lobby's fields does
  `forward_keypad` pass them on.
- **Back puts the keyboard away and leaves the caret**, and so does a tap beside
  everything. The next tap on the field brings it again. Without a keyboard
  Back is Escape, as anywhere.
- **A finger that rests on a field for half a second pastes**, in the lobby's
  fields too. The system may say that the clipboard was read.
- **Everything over the table goes up** by what the tapped field lacks above the
  keyboard (`raise.rs`), and nothing moves while a finger is on the screen.
  The lobby's own form goes by itself (`lift_form`), and the chat's window
  stands on the keyboard (`SoftKeyboard::covers_the_chat`), without its tabs
  while a message is written. When a press beside the field takes the caret from
  it, the keyboard waits for the finger to lift.

## Returning to a hosted game

On iOS and Android the table listens for Bevy's `AppLifecycle` after
processing outstanding host messages. At `WillSuspend` or `Suspended`
it releases the socket and any unfinished ticket request, keeps the
in-memory seat and board, and stops the local retry schedule. The first
`Running` after suspension brings the next dial forward immediately.
Repeated events, initial startup and changes in window focus trigger
no additional dials. Local games, finished games and final refusals stay
outside this path.

The connection notice stays visible until a replacement view arrives.
The player may need to choose again if the connection broke during a
decision. The client never resends an ambiguous move. The server still
decides how long the seat is available, and only Central can confirm a
pause of both ranked clocks. This flow assumes the OS kept the process
alive. See [the retry policy](client.md#when-the-socket-goes-away).

## When memory is short

Android ends an app that holds too much, and a game with it, and it is
likeliest to choose one that is off the screen. The client lets go of what it
can fetch again at three moments: when Android warns (`onTrimMemory`, off the
screen or before Android 14), when Android says memory is short in answer to a
question asked every ten seconds (since Android 14 nobody warns the app that
is being used), and when the client loses the focus, which on a phone comes
a few frames before it leaves the screen: freeing takes those frames, and
afterwards none runs. All three send one message,
`memory::LetGo` (`crates/baylee-client-table/src/memory.rs`), and every cache
of pictures hears it, the lobby's during a game as well: a picture on the
screen stays, one still on its way stays, the rest goes and comes back from the
disk the next time it is drawn. Of the table's cards a quarter of the cache may
stay, those on the screen first. Fetching ahead stops for half a minute and then
goes on; a phone that is still short by then has said so again. A new cache of
pictures that a phone can fill has to hear it too. A material counts: it holds
its picture.

## Links and files

**A `baylee:` link** starts the client or comes to the one that runs: the
manifest has the intent filter, `singleTask` keeps it to one activity, and
`activity.rs` hands the text to `links::arrived`, where every platform's links
go. Any app and any page can send one, so nothing is taken but a `baylee:`
address, its length is asked before it is copied, and the player is asked as
on a desktop (`docs/client.md` §"Links from the website"). A link is not
followed twice: a client that Android ended and brings back, or one opened from
the list of recent apps, gets its old intent again and ignores it. Another app
can claim the same scheme; Android then asks the player which to open. The
pairing link is built for that: its secret is worth nothing without the code
both screens show (`docs/proposals/deep-links.md`).

```sh
adb shell am start -a android.intent.action.VIEW -d "'baylee://open'"
```

**The file dialog** is Android's document picker (`filepick/android.rs`). It
needs no permission: the player chooses one document and the client may read
that one, never past the limit of what it is for. Only a `content:` address is
opened, so no answer can point at one of the client's own files. The document
is read on a thread of its own, because its app may have to download it. If
Android ends the client while the picker is open, the answer finds no question
and is dropped, and so is one that comes after the import or the page it was
asked from was left, on every platform (`filepick.rs`, `Desk::leave`).

**Nothing is saved as a file yet.** Android has no folder an app may simply
write to, and its dialog for a new document (`ACTION_CREATE_DOCUMENT`) is not
built. So a phone offers no *Save* (`can_save_files`): a deck's export is
copied, and the account's own data comes from the website.

**A profile picture that moves** stands still on a phone: a stranger's film is
decoded in a second process only, and a phone starts none.

## Login and lobby motion

Android and iOS embed two 1280 × 720, 30 fps AVIF tracks in place of
the desktop movies (`vista/loops/mobile.rs`). Both run for eight seconds.
The first frame supplies the motion mask over the existing high-resolution
still, so the background retains its detail in stationary regions. The
player uses two decoder threads and four lookahead frames per scene,
about 7 MiB per active ring including its reference frame. Reduced motion
and Low ambient effects still stop playback.

The decoder wakes as ring slots become available or playback changes.
The renderer selects the nearest mobile frame and records the plane
copies in Bevy's frame encoder. At most eight staging buffers are in
flight or ready for reuse. After the menu settles, phones match the
track's 30 fps until the next interaction. A table rests the same way three
seconds after the last thing moved, and a finger, held or moving, brings the
full rate back. Its scene is drawn at three quarters of the window's size to
begin with (`docs/client.md`, *Table resolution*), and everything the render
world does runs on one thread. What that saves is measured in
`docs/perf-client.md` §"The phone". To measure this on a device,
build with `CARGO_PROFILE_DEV_OPT_LEVEL=1 CARGO_PROFILE_DEV_DEBUG=0 cargo dev android`
and sample the activity's actual presentation timestamps after warm-up.

The Android ARM64 packaging crate links its shared library with
`-Wl,-Bsymbolic` so rav1d's NEON instructions can address their local
lookup tables with PC-relative relocations. No external player is needed.

On 12.12.2026 the Pixel 11 Pro XL showed changing wing poses at login
and dancing figures in the offline tavern. A second pair of captures after
backgrounding and resuming the same activity confirmed continued playback.
The same checks passed on the iPhone 15 Pro simulator with iOS 17.5.
Screenshots from `simctl io` showed different poses both before and after
switching to Settings and returning to the same process. A physical iPhone
has not been tested.

Two artwork workers initially panicked when Android attempted to use
`rustls-platform-verifier` without its Java bridge. With bundled roots
the Pixel fetched and displayed the lobby deck image and populated the
art cache without either panic. This test used the offline lobby and
did not exercise a signed-in Android session.

## What is verified, and what is not

### Every feature, as it was played

On 29.12.2026, on an **emulator** (API 35, half resolution) with made-up
accounts at a local stack. What a real phone has shown since stands below the
table.

| Feature | Played | Not played |
| --- | --- | --- |
| Account | sign-in, the gateway's terms, a real keyboard's password | signing in by pairing: there is none on a phone |
| Casual tables | two devices at one table, seated and ready; a game against the house AI, the app killed in the middle and the seat taken up again | a whole game between two devices; watching |
| Chat | friend request, presence, private messages between two devices; the table's window | a message at the table |
| Draft | pod, three picks, Home and back, leaving it | a match with the drafted deck |
| Decks | list from a file, text pasted from the clipboard, saved, found on a second device | |
| Deck appearance | the page | a sleeve, playmat or banner: a new account owns none |
| Ranked | the queue joined and left, standings, the profile's pages | a Ranked game |
| Tower | expedition, purchase, item equipped, duel, the choice of spoils | the shop after it |
| Daily | won, and marked as done | Weekly, Advent, a reward |
| Invites and links | link made and copied; a gateway's `baylee:` link with the client running and not, an invite's with it running; both named on the sign-in the link started, the gateway asked about after *Play offline* and without an account, and dropped there | accepting somebody else's invite |
| Settings | changed, found again on a new device | |
| Profile pictures | chosen, cropped, saved; another player's in the list, at the seat and before the game | the rank badge: nobody had a rank |
| Administration | tables, players, ladder | the overview, whose answer the client of that day could not read on any platform; the other sections |
| Records and replays | the phone's own from the list, a hosted game's from the end screen | sharing one, archiving one, the list while signed in |
| House AI offline | several turns, Home and back | |
| Report | sent from the table with the picture of the window | |
| Files | a list and a picture chosen, one too large refused, the choice given up, the button pressed three times at once, the client ended while the picker was open | saving a file: not built |
| Short memory | Home, and the system's warning in the foreground, both logged as letting go; no fall seen in the process's size, whose pictures the host holds here | |
| Updates | the package over 0.5.4's: icon, language and name kept | the notice of a newer version |
| Newer signed films, others' sleeves and playmats | | a local stack has none |

Later that day the build started on an emulator with **Android 13** (API 33)
as well: a game against the house AI, a list from the file dialog, a gateway's
link with the client running and not, *Quit* and a new start. A switch turned
0.3 s before Home, and before the system took the activity down, was on the
disk, and the log shows the game's last frame before the process's end. The
record of a game whose process was stopped hard was whole to its last step.
After the system's warning in the middle of a game every card in the hand still
had its picture. When another program starts the client with
`FLAG_ACTIVITY_CLEAR_TASK` while it runs, Android makes the new activity before
it takes the old one down: the process ends, and the next start says the client
closed unexpectedly. The home screen's icon does not do that.

On 30.12.2026 a **Pixel 6 Pro** (Android 17) was played by finger, through
`adb shell input`, without an account and without a server: a whole game against
the house AI to its end, Home and back in it three times, targets, a reveal, an
ability and a sacrifice, the deck search and the builder with the phone's
keyboard and a real one, the settings, emoji in the report form, a challenge's
link with the client running, one of no known kind that started the client and
was dropped, a controller made with `uinput`, and forty tables opened and left. *Back* closed
what was open and left each page. With the battery saver on, a table a finger
drags on kept its 60 frames a second and a resting one its 30. Muted music lets
its thread rest; Android's own sound thread goes on. Not seen on it: anything
that needs a server or an account (chat, groups, Ranked, Tower, the assistant),
the screen turned off and on, thirty minutes on a cable, and a package built
with the profile that is shipped.

On 12.12.2026 the Pixel 11 Pro XL ran the Bevy 0.20.1 development APK
in landscape over wireless debugging. Login, offline setup and the table
lobby rendered correctly. The PowerVR driver aborted with
`spvcompiler: unexpected source language` when wgpu embedded shader debug
metadata. The Android PowerVR path now omits that metadata while retaining
validation. The notes below record the earlier build.

Measured on 14.09.2026 on this machine:

- **The client runs on a physical phone and is drivable from here.** A Pixel
  11 Pro XL (kodiak, Android 17) over wireless debugging: the APK builds
  (2 m 35 s), installs, launches, and `curl -s localhost:28773/health` through
  `adb forward tcp:28773 tcp:28770` answers frame 278 on a 920.21 × 443.08
  window at scale 2.4375 — the phone's own 2243 × 1080 landscape screen, not
  a default. `/screenshot` writes a 2243 × 1080 PNG that `run-as` brings
  back. That is the requirement at the top of this file, met on real
  hardware.
- It took one line to get there, and the line is not about the client.
  **The Pixel 11 falls one generation outside bevy's own carve-out.** Its GPU
  is a `"PowerVR C-Series CXTP-48-1536 MC1"`, and PowerVR's SPIR-V compiler
  aborts (`SIGABRT` in the "Async Compute T" thread, inside
  `libufwriter.so`'s `spvcompiler::getMangledImageTypeString`, called from
  `IMG_vkCreateComputePipelines`) on a sampled image inside a compute shader
  — which is `mesh_preprocess.wgsl`'s `depth_pyramid: texture_2d<f32>`, and
  that shader exists only under `GpuPreprocessingMode::Culling`. Bevy already
  holds this family to `PreprocessingOnly`, but recognises it by comparing
  the adapter name against the literal `"PowerVR D-Series DXT-48-1536 MC1"`,
  the Pixel 10's. `standalone::run` disables `INDIRECT_FIRST_INSTANCE` on
  Android, which is the one feature `GpuPreprocessingSupport::from_world`
  reads as `culling_feature_support` and which nothing else in bevy reads at
  all, so it asks for that mode and clamps no limit. `logcat` then says `Some
  GPU preprocessing are limited on this device.` instead of `fully
  supported`, and **that line is the measurement** — read it before blaming
  or crediting anything else. Reported upstream as
  [bevyengine/bevy#25788](https://github.com/bevyengine/bevy/issues/25788),
  which carries the tombstone and the suggested fix: a
  `starts_with("PowerVR")` in `get_pixel10_driver_version` would cover the
  family, the way the Adreno and Mali checks beside it already do.
- **ARM's Mali driver refuses a descriptor pool that has free sets**, and
  wgpu 30.0.0 to 30.0.2 ends the process for it (`entered unreachable code`,
  `wgpu-hal` `vulkan/descriptor.rs:208`). On a Pixel 6 Pro (Mali-G78, Android
  17) every table died 7 to 17 seconds after entering it, in every version
  from 0.4.4 to 0.5.4 by their lock files; no emulator shows it, since none
  has that driver. The client is built with a patched copy
  (`vendor/README.md`). `RUST_LOG=wgpu_hal::vulkan::descriptor=debug` in the
  package's environment logs each pool that is set aside.
- **The same driver cannot resolve 4x multisampling either**, and that one is
  worth knowing before it costs somebody a day. `Msaa` defaults to
  `Sample4`; on a tiler the end-of-pass resolve is where tile memory is
  written back, and the damage falls on whatever was written last — the UI
  pass. The lobby drew three or four oversized glyphs out of a screen of
  text, a panel in two halves at different offsets, and a different subset on
  every frame. **It reads exactly like a font that failed to load, and it is
  not**: nothing is logged, the fonts are in the APK, and the same build
  draws them on the desktop and in the simulator. The 3D behind it is
  untouched, which is why the felt and the sky look perfect throughout and
  point away from the cause.

  Both cameras ask `crate::gpu::msaa` what to carry, and it asks the
  *adapter*: `Msaa::Off` on a name starting `PowerVR`, bevy's own `Sample4`
  on everything else. `Msaa` is a component in bevy 0.19 and not a resource,
  so it has to be repeated on every camera; `RenderAdapterInfo` is a
  main-world resource (`bevy_render-0.19.1/src/settings.rs:197`), so an
  ordinary system can read it.

  The measurement, with the clock stopped (`POST /pause`) and two screenshots
  five seconds apart, same APK on both phones:

  | | Pixel 11 Pro XL (`PowerVR C-Series`) | Pixel 6 Pro (`Mali-G78`) |
  | --- | --- | --- |
  | `Sample4` (bevy's default) | 105 000 differing / 1 200 bright | 0 / 180 077 |
  | `Msaa::Off` | 4 300 / 4 700 | 0 / 180 209 |

  The Pixel 6 column is the **control**, and it is what turned a suspicion
  into a finding: same APK, same code path, `Mali-G78` on driver
  `v1.r54p2-01eac0` (Android 17, `raven`) — a complete, correct lobby at
  both settings, 4x costing it nothing. That is also why the gate moved off
  `target_os`: the blanket rule was taking antialiasing away from every Mali
  device to work around a driver they do not have.

  And `Msaa::Off` here is a **mitigation, not a fix** — 105 000 → 4 300 is
  the difference between a screen carrying six glyph fragments and a screen
  carrying its labels. The bullet below says what is still wrong.

  Seven other things were ruled out, each by a build and a measurement or by
  a grep of bevy's own source, and they are listed so that nobody re-runs
  them: the fractional scale factor (2.4375, pinned to 2 — no change),
  `WgpuSettingsPriority::WebGPU` in place of the adapter's own claims (no
  change), `WinitSettings::continuous()` instead of `mobile()`'s `Reactive`
  (no change, and the frame rate did not move either — the client is bound at
  about 22 fps in a debug build, not waiting on a timer),
  `desired_maximum_frame_latency: 1` (no change), GPU preprocessing
  (`bevy_ui_render` does not use it), push constants (it does not use those
  either) and the font atlas churning per subpixel offset (`GlyphCacheKey` is
  `glyph_id` alone — the doc comment above it still describes subpixel bins
  the struct no longer has).

  What is left after `Msaa::Off` is sharper than where it started, and it is
  the thing to pick up: the lobby's backdrop is a UI node too
  (`GlobalZIndex(-1)`, an `ambience` material) and it draws perfectly on
  every frame, while the panels and the text beside it — the **standard** UI
  pipeline, the one that writes a fresh `RawBufferVec` every frame — come and
  go. One captured frame had 5 929 bright pixels and the next had **zero**,
  with the backdrop correct in both. So it is that one pipeline's per-frame
  vertex buffer, not the pass, not the atlas and not the layout.

  **And the Vulkan validation layers say the client is innocent**, which is
  the fact that settles who has to fix this. `libVkLayer_khronos_validation.so`
  (Khronos `vulkan-sdk-1.4.357.0`, arm64) copied into the app's own directory,
  `gpu_debug_app` / `gpu_debug_layers` pointed at it, and the Android loader
  confirms it: `vulkan: Loaded layer VK_LAYER_KHRONOS_validation`. Across
  several twenty-second runs with the UI visibly broken it reported
  **nothing**. That covers synchronisation hazards too, and not by luck —
  `wgpu-hal`'s `instance.rs` says `// Always enable synchronization
  validation` and pushes `SYNCHRONIZATION_VALIDATION` whenever the layer is
  present, which in a debug APK it now is. Bevy's log filter is `wgpu=error`,
  so warnings would have been dropped, but every validation *error* and every
  sync hazard is `ERROR` severity and would have come through.

  So: no missing barrier, no buffer written while it is being read, no
  invalid API use. The commands are correct and the driver draws them wrong.
  This is a bevy/wgpu defect rather than one to hunt in this repo — the
  evidence is the pipeline split above plus this silence. One limit worth
  stating: the layer's own `vk_layer_settings.txt` is only read
  from `/data/local/debug/vulkan/`, which needs root, so best-practices and
  info-level output could not be turned on. Errors did not need it.

  This went upstream as a comment on an existing thread rather than as a new
  issue, because the thread already existed:
  [bevyengine/bevy#14710](https://github.com/bevyengine/bevy/issues/14710)
  ("UI elements randomly disappear for some frames on specific android
  devices"), open since August 2024 and 35 comments long. Every device named
  in it until now is MediaTek, Mali or Exynos, so `PowerVR` is a new family
  on that list. Our
  [comment](https://github.com/bevyengine/bevy/issues/14710#issuecomment-5669534508)
  carries the two-phone table above, the pipeline split, and the one finding
  worth repeating here: the thread's leading suspect is
  [gfx-rs/wgpu#8853](https://github.com/gfx-rs/wgpu/issues/8853), a missing
  barrier between two render passes writing the same colour attachment, and
  the fix that closed it (wgpu PR #8924) **is already in the wgpu 29.0.4 we
  build against** — `wgpu-hal-29.0.4/src/vulkan/adapter.rs:3080` returns
  `TextureUses::INCLUSIVE` alone, where the gles, dx12 and metal backends
  still add `COLOR_TARGET | DEPTH_STENCIL_WRITE`. So that barrier is being
  emitted on this phone and the symptom is still there: either there is a
  second cause, or this driver needs more than the barrier. Check that
  before spending a day on the assumption that a wgpu bump will fix it.

  Two facts about the phone, read off it rather than guessed, because they
  are the first things anyone will want to try: there is **no updatable
  graphics driver installed** (`pm list packages` finds none, so Developer
  options → Graphics Driver Preferences has nothing to switch to), and the
  panel is adaptive 0–120 Hz (`hasArrSupport true`) while the client draws
  about 22. Locking the display to 60 (Settings → Display → Smooth Display)
  and Developer options → "Disable HW overlays" are both free and reversible
  and are worth trying before anything else — but neither can explain a frame
  whose UI batch is simply absent.
- The fonts are in the APK at `assets/fonts/…`, which is why
  `standalone::asset_root` returns `""` on Android: bevy reads through the
  APK's `AssetManager`, whose root *is* that directory.
- **The iOS simulator is a working dev-control surface.** The app runs at
  about 60 fps (`/health` reported frame 12094 and, three seconds later,
  12276), answers every route with no forwarding at all, and `/screenshot`
  writes a 3840×2160 picture of the lobby. That took `WinitSettings::mobile()`
  — see above; before it, the same build drew one frame and stopped.

The original windowed build asked for 1280×720 points at scale 3. The
simulator displayed only the upper-left portion of that image. Since
12.12.2026 the iOS window requests borderless fullscreen on the primary
display. On the iPhone 15 Pro simulator `/health` now reports 852×393
points at scale 3. The canvas fit scales the entire landscape UI into
those bounds. Verify this with `xcrun simctl io <UDID> screenshot
<path.png>` to see the composited screen, including the home indicator.

In landscape, keep the controls clear of the larger of the two lateral
safe insets. Reserve the home indicator at the bottom only. The glass
header and modal shade reach the screen edges. On explicit activation,
a main-thread UIKit `UITextField` handles composition, secure input and
selection. The keyboard layout guide drives the same form lift as on
Android. To check dismissal, type on the simulator's software keyboard,
tap Done and verify that the value remains visible and the keyboard stays
closed. The winit view can otherwise reclaim focus and open it again.

### Android emulator on Apple Silicon

Use one AVD at a time and prefer `-gpu host`. On this M1 Max, Android
Emulator 37.3.10 with an API 35 ARM64 Pixel 8 Pro presented the full
2992 × 1344 login, animated lobby and create-table dialog. A tap opened
the native keyboard and 42 life persisted after closing it. The previous
device loss on the first frame with MoltenVK was not reproduced in this
configuration. Use `-read-only -no-snapshot` for disposable test sessions
and `adb -s emulator-<port>` for every operation, especially when a real
phone is also paired.

On the API 35 Pixel Fold, switch between the inner (2208 × 1840) and
cover (2092 × 1080) displays with the create-table dialog open. The
dialog should reflow in both directions without restarting the process.
The same PID and dialog survived an unfold and refold on 37.3.10.

**The game table can take the emulator down.** On 29.12.2026 the first frame
of a table ended the emulator with `VK_ERROR_DEVICE_LOST` in four runs of
four. Started with `MVK_CONFIG_LOG_LEVEL=3 MVK_CONFIG_DEBUG=1` in its
environment and drawn at half size (`adb shell wm size 672x1496`, `wm density
240`) it held in most runs, not in all. No phone is known to do this. On a loaded machine `adb shell input text` drops
letters; type in pieces and look before you press.

A client against `cargo dev stack up --central` needs `adb reverse` for the
gateway, for Central, for its website **and for the Tower service**, which the
client dials at its own address: without the last one the Tower says that it
does not answer.

Software rendering is much slower and does not provide useful timing
measurements. The API 35 ranchu bridge crashed while naming a Vulkan
object with lavapipe on 37.1.11. On 37.3.10 with `-gpu host`, the Pixel
9 Pro XL AVD reported the Apple M1 Max as an integrated Vulkan GPU.
After 323 seconds with the deck picker open, the same bridge faulted in
`vk_common_SetDebugUtilsObjectNameEXT` while wgpu named a swapchain
image view. The client omits the wgpu DEBUG flag on Android software
adapters and on Vulkan when `ro.hardware.vulkan` is `ranchu`. Validation
stays enabled independently of debug names.
