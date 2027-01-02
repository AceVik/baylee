# Installing and updating Baylee

**English** · [Deutsch](install.de.md) · [back to the README](../../README.md)

Download Baylee for your system from the
**[releases page](https://github.com/AceVik/baylee/releases)** (pre-releases
are listed there too), or from the [website](https://baylee.app/download),
which picks the right file for you. Each system has an **installer**, which
is the easy way, and an **archive** with the same game to unpack anywhere.
Baylee then updates itself ([Updating](#updating)).

| System | Installer | Archive |
| --- | --- | --- |
| Windows, Intel/AMD 64-bit | `Baylee-Setup-<version>-x64.exe` | `baylee-client-<version>-x86_64-pc-windows-msvc.zip` |
| Windows on ARM | `Baylee-Setup-<version>-arm64.exe` | `baylee-client-<version>-aarch64-pc-windows-msvc.zip` |
| macOS, Apple silicon (M1 and later) | `Baylee-<version>-aarch64.dmg` | `baylee-client-<version>-aarch64-apple-darwin.zip` |
| Linux, x86-64 | `Baylee-<version>-x86_64.AppImage` or `baylee_<version>_amd64.deb` | `baylee-client-<version>-x86_64-unknown-linux-gnu.tar.gz` |
| Linux, ARM64 | `Baylee-<version>-aarch64.AppImage` or `baylee_<version>_arm64.deb` | `baylee-client-<version>-aarch64-unknown-linux-gnu.tar.gz` |
| Android 8 or later, 64-bit ARM (**test version**) | `Baylee-<version>-android-arm64-test.apk` | |

Every archive contains the game, its `assets` folder, `LICENSE`, `NOTICE` and
a `README.txt` with these first-start steps.

The builds are **not code-signed**, because signing costs money. Windows and
macOS therefore warn you the first time you start Baylee. The steps below get
you past the warning.

## Windows

1. Run `Baylee-Setup-<version>-x64.exe` (or `-arm64` on Windows on ARM).
2. If Microsoft Defender SmartScreen says "Windows protected your PC", click
   **More info** and then **Run anyway**.
3. The setup installs Baylee for your user only, in
   `%LOCALAPPDATA%\Programs\Baylee`, and asks for no administrator rights.
   It adds Baylee to the Start menu and, if you tick the box, to the
   desktop.

To remove it, use **Settings → Apps**. Downloaded updates and cached card
images stay in `%LOCALAPPDATA%\baylee`; delete that folder too to remove
everything.

Without the setup: unpack the zip to any folder, for example
`Documents\Baylee`, keep the `assets` folder next to `baylee-client.exe`,
and start `baylee-client.exe`.

The x64 installer and archive need a processor with x86-64-v2. The archives
ending in `-v2` hold the same program; they are there for old updaters.

## macOS

Baylee needs a Mac with Apple silicon (M1 or later; Apple menu → About This
Mac names the chip) and macOS 11 or later. **Intel Macs are no longer
supported:** 0.4.3 is the last version with a build for them, and it stays on
the [releases page](https://github.com/AceVik/baylee/releases/tag/v0.4.3-beta.o1).
It gets no updates, so it stops working online once the servers move on.

1. Open `Baylee-<version>-aarch64.dmg` and drag **Baylee** onto
   **Applications**. Then eject the disk image. With the zip instead, unpack
   it and drag `Baylee.app` into **Applications** the same way.
2. Open Baylee from Applications. The first time, macOS refuses because the
   app is not notarised.
3. Open **System Settings → Privacy & Security**, scroll down to the message
   about Baylee and click **Open Anyway**.

Or, in Terminal:

```bash
xattr -dr com.apple.quarantine /Applications/Baylee.app
```

If you start Baylee straight from the download (the disk image, or the
unpacked folder in Downloads), macOS runs it from a hidden read-only copy.
Baylee still updates itself then, and its settings screen offers **Move to
my Applications folder**: it copies itself to `~/Applications` (no password
needed), checks the copy, starts it and closes. On its first start the copy
asks whether to move the old one to the Trash; nothing is deleted unless you
say so.

## Android (test version)

This is a test version for Android. It isn't as far along as the desktop
version, touch controls above all. Some things that work on the desktop may
not work properly here yet. For the full experience, use Baylee on Windows,
Linux or Mac.

1. Download `Baylee-<version>-android-arm64-test.apk` on the phone or tablet
   and open it. When Android asks, allow your browser to install apps.
2. The app is called **Baylee Test**. A newer version installs over it and
   keeps your data; Baylee tells you when there is one.

The Android package comes out a little after the desktop ones.
[baylee.app/download](https://baylee.app/download) always has the newest; on
GitHub it is a release of its own, `android/v<version>`.

## Linux

The **AppImage** is one file that runs on its own:

```bash
chmod +x Baylee-<version>-x86_64.AppImage
./Baylee-<version>-x86_64.AppImage
```

The **.deb** (Debian, Ubuntu and their relatives) installs Baylee in
`/opt/baylee` with a menu entry, and the command `baylee`:

```bash
sudo apt install ./baylee_<version>_amd64.deb
```

Or unpack the archive:

```bash
tar -xzf baylee-client-<version>-x86_64-unknown-linux-gnu.tar.gz
cd baylee-client-<version>-x86_64-unknown-linux-gnu
./baylee-client
```

You need a Vulkan driver and the ALSA, udev, X11/Wayland and xkbcommon
runtime libraries; the `.deb` names them, so `apt` installs them for you,
and the AppImage uses the system's like the archive does. On Debian or
Ubuntu these are
`libasound2 libudev1 libxkbcommon-x11-0 libx11-6 libx11-xcb1 libxcursor1
libxi6 libwayland-client0 libvulkan1 libsecret-1-0`. The
binaries are built on Ubuntu 22.04 and run on any distribution with glibc
2.35 or newer. The x86-64 packages have the same CPU requirement as Windows x64.

## Checking the download

Next to each installer and archive on the release page there is a `.sha256`
file, and the release notes list the installers' checksums too. Download the
file and its `.sha256` into the same folder and run:

```bash
# Linux
sha256sum -c Baylee-<version>-x86_64.AppImage.sha256
# macOS
shasum -a 256 -c Baylee-<version>-aarch64.dmg.sha256
```

On Windows, run
`certutil -hashfile Baylee-Setup-<version>-x64.exe SHA256` in PowerShell
and compare the result with the number in the `.sha256` file.

## Updating

Baylee updates itself. It asks GitHub for a newer release as it starts,
every hour, and as soon as your gateway runs a newer version. It
downloads it, quietly during a game too, checks its signature, and
installs it when you quit. While you still have a seat at a game on a
gateway it waits, so that the game takes you back. A card in the lobby's lower left corner shows
the download as it happens (the share, the megabytes, the speed and the
time left), then the check and the unpacking; once the update is ready
it offers **Restart to update**, which restarts into the new version and
carries on where you were, or **Later**, which installs it when you
quit. The card waits for the end of a game. The next start
says "Updated to X" once. An update whose signature does not verify is
never installed. The settings screen has two switches, "Update
automatically" and "Check for updates automatically" (off: Baylee asks
GitHub nothing until you press "Check for updates");
[docs/privacy.md](../privacy.md) says what GitHub sees.

Updates are kept in your own state folder (`~/.local/state/baylee`, or
`%LOCALAPPDATA%\baylee` on Windows), never written into the program's
folder, so the Windows setup's installation, a Mac app wherever it lies and
an AppImage in a folder of your own all update themselves. Where the
program's folder belongs to someone else (the `.deb`'s `/opt/baylee`, for
example), Baylee never asks for administrator rights: it links to the
release page, and you update by hand by installing the new package over the
old one.

On Android nobody but you can replace an app. Baylee tells you there when a
newer package is out and opens the download page.

## Where your things are

Replacing the program keeps your settings,
because they are not stored next to it: on Windows in `%APPDATA%\Baylee`, on
Linux and macOS in `~/.config/baylee/` (`$XDG_CONFIG_HOME/baylee` if you set
that variable). There you find

- `client-settings.json`: language, your list of gateways, report consent,
  and a guest's session;
- `preferences.json`: key bindings and standing answers;
- `offline-decks.json`: decks built offline;
- `update.json`: the two update switches;
- `records/`: your last 20 games against the house, for replays
  (`records/archive/` keeps the ones you archived);
- `vault/`: for each account and gateway, your chat keys, locked with your
  account password, and your chat history, encrypted;
- `llm-seat.json` and `llm-spend.json`, once you set up a language model.

Card images are cached separately, in `~/Library/Caches/baylee` (macOS),
`%LOCALAPPDATA%\baylee` (Windows) or `~/.cache/baylee` (Linux). A Baylee
account lives at Baylee Central, with your list of gateways, your settings
and a backup of your chat keys and history, all encrypted on your computer
before they leave it; your online decks, your friends and your replays live
on the gateway. Both are there on any computer you sign in on.

Every build shows its version and commit in the lobby. A new version may be
unable to talk to an older gateway, so update when a new release comes out.
