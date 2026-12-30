## Installers

The owner asked on 06.10.2026 for installers like other desktop apps have.
They stand **beside** the archives, never instead of them: the updater only
ever downloads `baylee-client-<version>-<target>.{zip,tar.gz}`, checks its
`.sig` and the signed root folder's name (§"Desktop launcher and
recovery"), and an installed client updates itself from there. So the
installers get no `.sig`; each has a `.sha256` beside it, and the `notes`
job writes a table of them into the release notes
(`baylee-tools release installer-sums`, which also refuses a release missing one).

| Target | Installer | Built with |
| --- | --- | --- |
| aarch64 macOS | `Baylee-<version>-aarch64.dmg` | native `hdiutil` + Rust Finder metadata |
| x86_64 / aarch64 Windows | `Baylee-Setup-<version>-{x64,arm64}.exe` | Inno Setup 7.1.0 |
| x86_64 / aarch64 Linux | `Baylee-<version>-{x86_64,aarch64}.AppImage` | appimagetool 1.9.1, type2 runtime 20251108 |
| x86_64 / aarch64 Linux | `baylee_<version>_{amd64,arm64}.deb` | the runner's `dpkg-deb` |

In `client-packages.yml`, after `cargo tools package client`,
`cargo tools installers tools` checks the macOS system tools or fetches the
Windows/Linux tools (each download pinned by version and SHA-256), `cargo tools package installers` wraps the staged tree, and
`cargo tools release check-installers --install` installs each one on the
throwaway runner, checks it and removes it again: the dmg's app is copied to
`/Applications` and started from there until it logs `assets from
/Applications/Baylee.app/…` (60 seconds). The log is read once more after the
limit, so a runner that stalls past it does not fail a client that logged
the line, and the launcher's whole process group is killed afterwards, so the
client never outlives the check. The setup installs for the runner's user and
uninstalls; the `.deb` goes in with `apt`, which proves its dependencies
resolve. Without `--install` the check only mounts, extracts and lists,
which also works on a Mac. The pictures (dmg background, `.ico`, Linux icon)
are our own, drawn by `baylee-tools installers art` from the brand icon
and Alegreya Sans, and committed.

The app icon is one rounded square (quarter-superellipse corners,
transparent outside) at every size, all written by that script: the
bundle's `baylee.icns` on Apple's 824/1024 grid, the Windows `.ico`
(16–256 px), the Linux hicolor PNGs (16–512 px) and the 128 px window icon.
Where each platform finds it:

- **macOS**: `CFBundleIconFile` in the bundle; a `cargo run` client sets the
  same `.icns` on the Dock itself (`app_icon.rs`).
- **Windows**: both executables carry the `.ico` as resource 1, embedded by
  `build.rs` of `baylee-client` and `baylee-update` through `winresource`
  and the SDK's `rc.exe` (a build-dependency on a Windows host only; a
  cross-build from elsewhere warns and carries none). That is Explorer's,
  the taskbar's and the title bar's icon: the running client loads it for
  its window (`window_icon.rs`) and claims the AppUserModelID
  `AceVik.Baylee`, which the setup also writes on its shortcuts, so the
  window joins a pinned Baylee button rather than opening a second one
  whose pin would bypass the launcher. The launcher starts the client with
  `CREATE_NO_WINDOW`, so no console window opens beside it. The setup, its
  uninstaller, the shortcuts and Settings → Apps use the `.ico` file.
  `cargo tools release check-installers` reads both executables' resource tables
  (`baylee-tools release pe-icon`) before it installs anything.
- **Linux**: `baylee.desktop` (`Icon=baylee`, `StartupWMClass=baylee`) and
  the hicolor sizes in the `.deb` and inside the AppImage (plus its
  `.DirIcon`). The window's Wayland `app_id` and X11 `WM_CLASS` are
  `baylee`, which is how a dock pairs it with the entry; on X11 the window
  also sets the icon itself. An AppImage shows in a menu or dock only once
  something integrates it (appimaged, AppImageLauncher, Gear Lever).

What each installer does, and whether the client then updates itself
(`launch::placement` decides, by trying to create a file beside the
original package, or beside the AppImage file):

- **dmg**: the classic window, Baylee.app and a link to `/Applications`. The
  app keeps the ad hoc signature `cargo tools package client` gave it; a copy dragged to
  `/Applications` is writable for an administrator account (the default),
  so it updates itself. Started straight from a downloaded image, macOS
  translocates it and it still updates into its per-user state, keyed by
  `/Volumes/…/Baylee.app`; an image without quarantine is read-only, so it
  only links and offers the move to Applications.
- **Setup**: per user, `%LOCALAPPDATA%\Programs\Baylee`, no administrator
  rights and no UAC prompt, a Start-menu entry, an optional desktop icon and
  an uninstall entry under HKCU (Settings → Apps). The folder is the
  player's, so it updates itself. The uninstaller leaves
  `%LOCALAPPDATA%\baylee` (downloaded updates and the card-image cache,
  shared by every installation of this user).
- **.deb**: the tree in `/opt/baylee`, `/usr/bin/baylee`, a `.desktop` entry
  and icon. `/opt/baylee` is root's, so the client only says a release is
  out and links to it; the player installs the new `.deb`. Version
  `0.1.0-beta.5` becomes `0.1.0~beta.5`, which dpkg sorts before `0.1.0`.
- **AppImage**: the same tree in one file, using the system's libraries
  exactly as the tarball does (nothing is bundled; its README lists them).
  The image is mounted read-only at a fresh `/tmp/.mount_…` each start, so
  the launcher keys its state on the image file (`$APPIMAGE`, believed only
  with `$APPDIR` around the launcher; `launch::appimage_of`): one state
  folder per image, and where the image's folder is writable (`~/Apps`,
  say) it updates itself into that state like the other packages. The
  image file is never rewritten (only the archive is signed). It carries no
  zsync update information: the client's updater is the update path.

Installing a newer package by hand over the original (or replacing an
unpacked archive in place) wins over an older downloaded generation: the
launcher starts the original whenever its own version is at least that of
`current.json` (`launch::chosen`).

### No Intel Mac package

From 0.4.4 a release has no `x86_64-apple-darwin` package (owner,
19.12.2026). The row, its disk image, the Rosetta steps that started and
trained an Intel client on an arm Mac, and its place in `release
verify-run` are gone. Why:

- **Few players.** In Steam's hardware survey of November 2026 Intel Macs
  were about 9.5 % of the Macs, so roughly 0.2 % of all players.
- **Apple has moved on.** macOS 27 no longer runs on them.
- **It held the release up.** In 0.4.3 its renderer was the last of all to
  finish, 28 minutes after the next slowest (11:49 against 11:21, run
  50468826627), and more than half of that build is one `dsymutil` thread
  (§"Build reuse and caches").

0.4.3-beta.o1 is the last version with an Intel build (a row since
12.10.2026, cross-compiled on the arm runner). Every release that has one
stays published with its files.

**What an installed Intel client sees.** It cannot be changed any more. Its
check finds the new release but no archive for its target, so it downloads
nothing and reports no error: the card in the lobby's corner says
that 0.4.4 is available and cannot be installed automatically, and links
to the release page
(`release::newest` with no files, `Manual::NoArchive`;
`an_intel_mac_is_shown_the_release_and_never_the_apple_silicon_archive`).
The one sentence of ours it can still show is in the release notes, which
the same card folds out under "What's new", so the notes of every release
begin by saying that Intel Macs are no longer supported (`release.yml`,
`notes`; a test holds the line). Keep it there while 0.4.3 clients are
about. It goes on playing online until a server asks for a newer protocol;
then it is told, wrongly for it, that the client updates itself.

**What signing would add.** macOS: an Apple Developer Program membership
("The Apple Developer Program is 99 USD per membership year",
developer.apple.com/programs/enroll, read 06.10.2026) buys a Developer ID
certificate; signing the app and the dmg with it and notarising both lets
Gatekeeper open the app without the trip to Privacy & Security. Windows: an
Authenticode certificate from a certificate authority or Microsoft's
Artifact Signing service (an Azure subscription; its price page names none
we could read) signs the setup and the executables; SmartScreen still warns
until the signature has earned reputation. Both are the owner's call, and
neither changes the update signature, which stays our own Ed25519 key.

## Signing

The client installs updates by itself (#326, `docs/client.md` §"Updating"),
and only an archive whose Ed25519 signature verifies against a key compiled
into it (`crates/baylee-update/src/sign.rs`, `TRUSTED_KEYS`). So every
archive gets a `<archive>.sig` (base64 of the 64-byte signature) before it is
published. The `.sha256` beside it only catches a broken download; anyone who
can replace an archive can replace its checksum.

In `release.yml` the `signer` job builds `baylee-update-sign` with no secret
in reach, and the `sign` job downloads it with the promoted archives and runs
`baylee-update-sign release`, which signs them with the seed in the secret
`BAYLEE_UPDATE_SIGNING_KEY` and then verifies each signature against the
compiled keys. `sign` checks nothing out and compiles nothing, so no build
script runs beside the seed, and it alone enters the environment `release`,
which admits a `v*` tag and `main` (29.10.2026); the secret belongs there, not
at repository level, where every workflow on every branch could read it.

The signer it runs is the file `signer` built: that job names the program's
SHA-256 as an output, and `sign` checks the file it downloaded against it
in the step before the one that reads the seed. Every job that runs a program
of ours beside a key or a token that writes does the same: `server-sign`
here, `sign` in `android.yml` and in `media.yml`, and `client-profile` in
`ci.yml`. `crates/baylee-ops/tests/signing_jobs.rs` holds each of them, and
fails when a new such job does not.

It signs only the packages of one version and commit. The workflow names
both (`--version`, `--commit`), and before anything else `release` reads each
archive's manifest: it must name this repository, the version, the commit and
the SHA-256 of the archive and of each installer beside it. On a tag the
version must be the tag's, and a desktop package one built in `dist`. An
archive without a manifest, or with a name no package of that version has,
stops the job. What `sign`, `notes` and `publish` take is every
artifact named `client-*`: the packages, their compatibility archives and the
client's profiles. Whatever else a row hands on has a name of another kind.
The compatibility archives and the Android package bring
manifests of their own (`<target>-v2.manifest.json`,
`android-arm64-test.manifest.json`), which `legacy-archives` and
`android-assets` write from the package they checked. A dry run checks them
too, also without the secret. No manifest is published.

The
release notes are written in `notes`, which compiles `cargo tools` without
the write token; `publish` only uploads, and only the files `notes` listed.
A secret that is not the client's key therefore fails the release, not every
player's updater. On a tag, a missing secret fails the job and nothing is
published; `notes` also refuses an archive without its `.sig`. A dry run from
`main` without the secret warns in `sign` and stops at `notes`, which needs the
signatures; one dispatched from another branch is refused before anything is
built. Only the build step sets `BAYLEE_RELEASE_BUILD=1`, which is what lets a
client replace itself; a build made anywhere else only checks and links.

The Android package has a second signature inside it, by a key of its own in
the environment `mobile-release`, which `android.yml` uses before it signs
the file like every archive
([where that key is](mobile.md#where-the-android-key-is)).

`crates/baylee-update/tests/sign_script.rs` runs `release` against a test key,
on what the workflow's own pattern takes too, and holds its wiring;
`signing_jobs.rs` holds every artifact a job takes to one it waits for; `cargo
run -p baylee-update --bin baylee-update-sign -- verify <archive>` checks a
published archive by hand.

### The key, once

The owner does this once, on their own machine:

1. `cargo run -p xtask -- update-key` writes a new seed to
   `~/.config/baylee-release/update-signing.key` (mode `0600`, never
   overwritten) and prints the public key. The seed of 27.09.2026 is there
   already, and its public key is the one in `TRUSTED_KEYS`.
2. Store the file's content as the secret of the `release` environment:
   `gh secret set BAYLEE_UPDATE_SIGNING_KEY --env release < ~/.config/baylee-release/update-signing.key`.
   Not at repository level: there every workflow on every branch could read
   it, and a repository secret of the same name would go on being read by
   nothing once the environment has one, so a rotation written there changes
   nothing.
3. Back the file up somewhere offline (a password manager, an encrypted
   stick). Lost, no client that has only this key can be updated
   automatically again; its players have to download the next release by
   hand once.

The seed never enters the repository, a log or an issue.

### Rotating the key

1. Make a new key with `update-key --out <path>` and **append** its public
   key to `TRUSTED_KEYS`; keep the old one.
2. Release that build signed with the **old** key, so every installed client
   takes it.
3. Once players have had time to update, switch the secret to the new seed
   and release; a later release may drop the old key from the list.

A key that leaked is removed from the list at once instead, and players on
older builds update by hand once.

## Desktop launcher and recovery

`cargo tools package client` requires the renderer, launcher, local engine and
seat bridge in its input directory. Main CI builds them in `package-check` and
a tag uses `dist`. On macOS all four live in `Baylee.app/Contents/MacOS`; `CFBundleExecutable`
names the launcher `baylee-client`. The runtime, local engine and seat bridge are
signed before the enclosing bundle. Automatic updates never alter this original
bundle, its resource seal, or the normal launch executable.

The launcher stores each user's state under `$XDG_STATE_HOME/baylee` (or
`$HOME/.local/state/baylee`) on Unix and `$LOCALAPPDATA/baylee` on Windows.
A hash of the canonical path of the original package isolates installations.
Under macOS App Translocation that is the bundle the player unpacked, as the
Security framework names it, not the randomised read-only mount it runs
from, so in-place and translocated starts share one state
(`launch::in_state_root_of`, `docs/client.md` §"Updating"). An AppImage,
mounted at a fresh `/tmp/.mount_…` each start, is keyed by its image file
(`$APPIMAGE`, believed only with `$APPDIR` around the launcher;
`launch::appimage_of`), and installs updates where that file's folder is
writable. The image file itself is never rewritten: updates are generations
in the state directory, as for every package, because only the archive is
signed.
Moving or renaming the original package starts a separate state directory.
The original client always remains in the package; downloaded complete
release trees live in `versions/<UUIDv7>` in the state directory.

The archive's **signed internal root name** must exactly equal the expected
`baylee-client-<version>-<target>` name. A valid signature for another release
or CPU architecture is insufficient. Checksums and release metadata alone
cannot establish that identity.

`activation.json` records intent before the staged tree moves. Files are
flushed, the whole tree is renamed into a new generation, and `current.json`
is atomically replaced to select it. The launcher starts the selected
generation unless its own package is at least as new (its compiled version
against `current.json`'s, `launch::chosen`): a newer package installed by hand
over the original then starts, and the session names the runtime it started.
The launcher resumes pending
activation before starting a client. If recovery cannot finish, it retains
its intent and payload and starts the previously selected client. The
original launch path is never part of the transaction. These guarantees
cover process termination; hardware/power-loss durability also depends on
the filesystem (directory flushes are best effort, unavailable via this
implementation on Windows).

**Two stages** (`baylee_update::bootstrap`; owner, 07.11.2026). The launcher in a
package is never replaced, so it does as little as it can: it reads
`current.json`, and when the generation selected there is newer than the
package (the rule of `launch::chosen`, which so comes first) it starts that
generation's copy of the same program and waits for it. That copy does the rest,
from recovery and locks to the session and the link door, so a fix to any of it
reaches a player with the update. The two stages are one binary, and
`BAYLEE_LAUNCH_PACKAGE` says which one runs: it carries the package's `Install`
and version, because the second stage runs from `versions/<id>` and would
otherwise key a state of its own and take its own version for the package's. It
stops there, and no runtime sees it. Arguments and stdin pass through untouched;
the handoff of "Restart to update" crosses on stdin and nowhere else.
`--help` and `--version` are the exception: the first stage asks the client that
would start, and writes nothing (`launch::ask`; `docs/client.md` §"What the client
can be started with").

The first stage holds no lock and leaves `activation.json` alone: `current.json`
is replaced atomically and only after the whole tree stands in `versions/<id>`,
so an activation cut short leaves it on the generation before, whose launcher
finishes the job. It starts nothing but `versions/<id>/` of its own state: the id
is a UUID by type, the launcher is resolved, and a link leading out of that folder
is refused. Every doubt (no pointer, an unreadable one, a version that does not
parse, a tree without a launcher, a failed start) falls to the package's own
logic at once.

A launcher that starts and then dies leaves nobody to say so, so each attempt is
written to `launch-attempts.json` first. A client joining a session that came
through the second stage clears it, and so does the second stage when it reaches
the lifetime lock and finds a client running, or when its client ends because it
does not know an argument. After two attempts that nothing
cleared, the package's own logic starts the client, for as long as that generation
stands; the next one gets two of its own. That is the way out "the original launch
path is never part of the transaction" keeps. A client the package's own logic
started clears nothing, or a failing launcher would get its attempts back.

Frozen for as long as such a package is installed, so frozen for good: the
variable and its record, the attempts file, and where a generation keeps its
launcher. A package from before the first stage goes on using its own logic, and
a player gets this by installing a new package by hand once.

The client in such a package is as old as its launcher, and it is what starts when
an update's launcher fails. From 0.5.1 on it refuses an argument it does not know.
So whatever a later release passes on a restart or with a link has to be one this
client takes (`docs/client.md` §"What the client can be started with"), or that
way out ends with 2 instead of a game.

The updater's target is fixed at compile time. Both historical x86 target
names can install the common v2 build (§"The fallback build").

Permanent OS file locks serialize mutations. An admission lock and shared
lifetime leases in both launcher and client prevent simultaneous launches,
including when a launcher is killed but its child remains alive. A session
token rejects a late child of a superseded launcher. Only while holding an
exclusive lifetime lease does the launcher prune old generations; it keeps
the selected generation and its predecessor. Cleanup failures are retried
at the next launch. The untouched original package is retained separately.
A read-only original installation still starts, including an already selected
payload, but its session disables automatic installation: updates would not
write that folder, but whoever can is the one to manage it. The session names
the folder and the error (`launch::Blocked`), and a macOS client offers to
move itself to `~/Applications`. A translocated macOS app is not read-only
in this sense (it is the player's own download) and installs updates. The
session's fields after `writable` are `#[serde(default)]`: the launcher in a
package is permanent, so a runtime must read a session from every
older launcher. A directly started runtime also cannot auto-install; use the
normal packaged launch path.

"Restart to update" (`baylee_update::relaunch`, `docs/client.md` §"Restarting
into an update") needs no launcher change: the runtime leaves its own
executable behind as a helper that waits for the old runtime (the end of
its stdin) and the old launcher (the lifetime lock) before it starts the
package's launcher, which an older launcher would otherwise refuse as a
second instance; the launcher hands its stdin to the runtime, as every
shipped one does.

**Links from the website** (`docs/client.md` §"Links from the website")
changed the launcher once, in the 30.10.2026 packages: a second launcher
whose arguments hold a `baylee:` link no longer refuses at the lifetime
lock (or the entry lock of a launcher still starting) but hands the link
to the running client's door (`baylee_update::link`) and ends. The door's
frame is frozen like the rest of the launcher's protocol. Every package
also claims the scheme (the bundle's `CFBundleURLTypes`, the setup's
`HKCU\Software\Classes\baylee`, the desktop entry's
`MimeType=x-scheme-handler/baylee;`), and `check-installers` checks each.
Neither arrives through an update: a player gets links by installing a
new package by hand once. On macOS a downloaded generation is a whole
`Baylee.app` with the same `Info.plist`; LaunchServices registers it when
it runs. A spike on 30.10.2026 found the original bundle preferred when
both claim the scheme; an original from before that date claims none, so
until it is replaced a link may start the generation's launcher, which
then keeps a state directory of its own.

The old rename journal code remains for explicit legacy recovery. Rollback
has a persisted direction and progress; failed reverse renames retain the
journal and required files, and neither staging nor a new legacy transaction
may erase an outstanding recovery. It is no longer the native installation
path. Packages predating the launcher must be replaced manually once; a
change to the first stage likewise requires a new manual package; the second stage
comes with each update.

Focused regressions: `cargo test -p baylee-update --all-targets` includes
actual launcher/runtime subprocesses, both stages, killed activation processes,
concurrent activation and startup, an orphaned runtime, read-only Unix
installations, bounded cleanup, signed version/architecture replay, and
retryable legacy rollback. Run this on each desktop OS. Before release,
additionally smoke-test the real packaged Bevy app via Finder/Explorer/the
normal Linux entry, since a test runtime cannot prove GUI activation,
platform security dialogs, or the macOS bundle's runtime behavior.

