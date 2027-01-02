# Getting a new version

[Documentation](../README.md) › [Client](../client.md)

**What this is.** The update notice, download and installation. **Normative.** **For** players and release developers.

**In short.** You can continue a game while a desktop update downloads. The notice must distinguish a link from an update the launcher has verified and can install.

## Updating

A desktop build updates itself. An Android build checks the same way
and links to the download page, because only its player can install the new
version (`update::phone`, `docs/mobile/package.md` §"Updates on Android"). A
browser build has no updater (the page is the update), and neither has an
iOS one; both compile `baylee-update` out. `update::controls` draws its
switches on a desktop alone.

### Staging updates

The [staging desktop package](../staging.md#desktop-packages) checks
`https://staging.home.baylee.app/desktop/index.json`. A filming build checks
only `index-harness.json` in the same directory. Both check at startup and
every two minutes in the lobby. The gateway names only ordinary builds.
A hint can bring the next check forward to one minute after the last check.
It cannot set a minimum version, supply an address or key, or shorten the
wait after a failed download (one, two and five minutes, then an hour).
At a table or in the world the client holds even a manual check and waits
to install. The usual switches for checking and installing still apply.

The launcher and updater share a staging state directory. Each installation
remembers the newest signed index seen, even if its own target is absent.
It can resume from that index or take a higher number. Changing the source
back to an older commit requires a new signed build. After two starts
where a generation's launcher fails to admit the runtime, the next start
restores the previous generation or the original package. Successful
helpers clear the attempt count too. The index number stays put.

An ordinary release started with `--staging` uses the public key installed
by `cargo dev staging client`. Without it the client leaves updates off.
See [changing the staging key](../staging.md#changing-the-staging-key).

### Release checks

**Checking.** A thread of its own (`baylee_update::service`) asks
`https://api.github.com/repos/AceVik/baylee/releases?per_page=10` at start,
every hour, and at once when a gateway names a newer version ("Expecting",
below): no account, `User-Agent: Baylee/<version>`, the last
`ETag` sent back, and after a `403`/`429` nothing until the limit's reset. Drafts are skipped; a stable
build is offered stable releases only, a pre-release build both, ordered by
semver precedence (`0.1.0-beta.10` after `beta.9`). A release whose tag is no
version is passed over; an Android build also reads `android/v<version>`, where
[its package](../mobile/package.md#updates-on-android) is.

Start the first check in `update::native::begin` as soon as the settings
store opens, before building the window, renderer or lobby. Log its start
when the plugin installs the logger. With automatic checks off, send no
request.

**GitHub's limit** is sixty requests an hour for one address without a
sign-in, and players behind one address share it. A `304` counts as well: it
is free only for a request "made while correctly authorized with an
`Authorization` header" ([GitHub’s guidance](https://docs.github.com/en/rest/using-the-rest-api/best-practices-for-using-the-rest-api#use-conditional-requests)). So a client looks at most
eight times an hour by itself, whatever is awaited or broken (`Pace::most`):
six clients stay at 48. A press on "Check for updates" is always heard.

**Expecting** (`baylee_update::pace`). A gateway
restarts into a new version minutes to an hour before the client's packages
are published (`docs/releasing.md`), so a client that hears of it is early.
Every page of the lobby names the gateway's `version` and, where it knows of
one, a newer `release` (`docs/protocol/lobby.md` §"The lobby feed"); the
client holds that socket in the lobby and at a table, and it opens again
after every restart. An older gateway's version is read from `/info`.
`lobby::versions` hands each new word to the updater as a **hint**.

A hint newer than this build, that no release found so far answers, starts an
expectation: a look at once, then after 1, 2 and 5 minutes, every 10 to 15
minutes at random, and after two hours every half hour. It ends with a
release at least that new which has **this platform's package**, and the
download starts in the same look. A release without that package counts as
not yet there and is awaited as well, without any gateway's word
(`Outcome::Preparing`), for the first day after its publication. After that
nobody expects the package any more, and it is a link as any other update this
client cannot install.

What went wrong outranks what is awaited, also when a gateway names a version
nobody ever publishes:

- A download that failed is tried again after 1, 2 and 5 minutes and then
  every hour, and continues where it stopped.
- An archive that arrived whole and could not be unpacked, for want of room or
  because the disk failed, stays. It is not fetched again: the next look
  verifies it once more and unpacks it when there is room.
- An archive that was refused (its checksum, its signature, or another version
  or target inside) is deleted and written down in `refused.json`. The same
  file of the same release is not fetched again for six hours, not even by a
  client started again. Looks go on, since a later release is another
  archive, and "Check for updates" tries it at once.

A hint is only a reason to look: what is offered and installed is GitHub's
and signed. A lying gateway costs looks, and those are bounded: an
expectation lasts a day, another version named meanwhile takes the first one's
place once a minute at most and does not speed anything up, and after one that was not met no hint is heard for a day. With
automatic checks off a hint makes no request.

The settings' status line names what is awaited ("Version X is being prepared
and comes by itself"), and so do the places that say a gateway is too new for
this client: the strip under the header, the front page's beam and the bar of
a table that refused the protocol say "being prepared", "downloading" or
"restart Baylee" (`client-core::updating::Updating`), and "update required"
only where the player has to do it. "By itself" is said only where it is true
(`UpdateNotice::installs`): with "Update automatically" on, in an installation
that can be replaced. Elsewhere, and on Android, the version is only "being
prepared".

**A browser's page** has no updater: it was served by the gateway it plays
at, so a gateway of another version has another page, and the strip in the
lobby offers **Reload** (`Updating::Page`). Never at a table.

**During a game** the download runs as well, out of the way
(`download::Manners`, set by `update::native::mind_the_game`): one connection,
1 MiB/s at most, read 32 KiB at a time. The table's own connection is measured
meanwhile (`DuelHost::measure`, `net/pulse.rs`): once a second, and only while
something is downloaded, by a WebSocket ping, which the gateway answers by
itself behind the frames of the game. Central's relay carries it, so a ranked
table is measured too; the clock probe would not do there, since the two
engines that mirror a ranked game answer none. Nothing is read for the first
two answers, so that the quickest one is the line's own. When two answers in a
row take 250 ms longer than the last minute's quickest, or one is two seconds
overdue, nothing is read until the line has been well for five seconds, and
the rate is halved (128 KiB/s at least). Every minute without trouble gives an
eighth of the full rate back. A connection that is down is not a crowded one:
the download goes on, since the gateway may just be restarting into the
version that is being fetched. The world counts as a game, unmeasured. The updater's
threads always run below the client's in priority (`aside`), and beside a game
a zip is unpacked on one thread. No card stands and nothing sounds; the
table's menu has its one line.

## Staging and downloading

**Staging.** For a newer release it fetches the archive's `.sig` and
`.sha256` (two short lines) and then the archive for its own target
(`baylee_build::TARGET`, which names a fallback build's variant too, `docs/releasing.md`
§"The fallback build")
into its per-user state directory, and checks the size, the `.sha256` (a
sanity check against a broken download, nothing more) and the Ed25519
`.sig` against the keys compiled into the client (`sign::TRUSTED_KEYS`, a
list so a key can be rotated). Only an archive whose signature verifies is
unpacked (no path out of the folder, no link out of it) into `new/`, and
the signed internal folder must name the exact offered version and target;
only then is `staged.json` written. An unsigned archive is never
downloaded, and a refused one is deleted with its part; the notice then only
links to the release page. An older package that is staged already stays until
the newer one is unpacked and checked, and is what an exit in between installs
(the exit stops the download and waits up to 1.5 seconds for the folder);
the change is a rename, with `staged.json` gone while it happens.

The signature and the checksum are computed as the bytes arrive when one
connection fetches the archive from its first byte, and in one pass of
1 MiB reads after it otherwise (`sign::Verifier`): the archive is no longer
read whole into memory for the signature, as it was. `ed25519-dalek` offers its
streaming verifier only under `hazmat` and with the plain equation, so the
two refusals `verify_strict` adds are made before any byte is fed: a key of
small order is never used, and a signature whose `R` is not a point or of
small order is refused (`strict_stream_agrees_with_verify_strict` and the
small-order forgery test hold the stream to `verify_strict`).

**Downloading** (`baylee_update::download`). Until then a
download had one connection, no retry and a 60 s budget for the whole body
(ureq 3's `timeout_recv_body` is a total, not a silence timeout): any line
slower than about 2.5 MB/s failed a 150 MB archive every time, and a dropped
connection threw away what had arrived. Now:

- The archive goes into `<name>.part`, sized to the whole archive at once,
  with a record beside it (`<name>.part.json`: the release's own stable
  download address, never the storage address it redirects to, the tag, the
  asset, its size, `ETag`/`Last-Modified`, and how far each segment has
  got), written every 2 s after the part's data is flushed.
- A later attempt at the same asset (the next check, the next start, a
  resume) continues with `Range` and `If-Range`. A `206` with the expected
  `Content-Range` sends only what is missing; anything else (the file
  changed, ranges not honoured) begins again from nothing, as one stream.
- An archive of 16 MiB or more is cut into 8 MiB segments. The first request
  asks for the first one alone: a `206` naming the listed size proves the
  server honours ranges, and four connections (at most six) share the rest,
  each writing at its own offsets. A `200` is the whole archive in one
  answer and is read as one stream, with no request spent on asking first.
  "Parallel downloads" in the settings switches this off.
- A connection that drops, stalls (no byte for 30 s, ureq's per-read
  timeout) or is answered `408`/`425`/`429`/`5xx` is tried again from
  where it was, after 0.5 s doubling to at most 15 s with jitter, or as long
  as a `Retry-After` says (at most a minute); six attempts in a row without
  a byte, and the download fails, keeping what arrived. Reasons are a few
  words (`HTTP 503`, `stalled: no data arrived`), never an address or a
  header, so a storage token never reaches the log.
- Before the first byte the volume must have room for what is missing plus
  64 MiB, and before unpacking for what the archive unpacks to (the zip's
  directory, the gzip trailer); a full disk is said as such.
- A zip is unpacked in two passes: names, folders and links in order, then
  the files, largest first, over up to four threads, each through its own
  buffered handle.

**Reporting.** The thread says how far it has got (`service::Report`):
a check begun (with when), what is offered (`Stage::Offered`: version,
release notes, size, asset, target, before anything is fetched and whether
or not it may install), found, the download as it arrives, every retry
(`Stage::Retrying`: attempt, of how many, the pause, why), verifying,
unpacking, and the check's end (`Report::Done(Outcome)`). `progress::Meter`
turns the reads into at most four readings a second, always the first and
the last, so the readings a client sees add up to the archive; its rate is
smoothed over a 3 s time constant and said only after 0.75 s of download,
and the time left follows it. A reading also carries the average and peak
rate, the time since the attempt began, how many connections are reading,
the bytes resumed rather than fetched (`reused_bytes`) and the retries; a
client keeps the rate's last sixteen seconds in a `progress::History` for a
small graph.

**Pause, resume, cancel.** `service::Command::Pause` stops a download at
once (the door sets the shared `download::Control`, read between reads) and
keeps the part; `Cancel` stops it and deletes the part. Either holds the
thread: no automatic check starts until `Resume` or "Check for updates".
A client that quits in the middle is a pause: the next start continues the
download. The switches are read during a download too: "Update automatically"
or "Check for updates automatically" switched off stops it at once and keeps
the part, and "Parallel downloads" switched off lets the other connections end
with the segment they are at. A download that fails is said as such ("tried again at the next
check"); the next check, or "Try again", continues it.

The update card keeps its four steps and controls in place across progress
samples. Only the fill transform animates between samples and reduced motion
applies immediately. Pausing freezes the speed graph. During a retry the
wait replaces the previous rate and time estimate. Open details follow
the transfer. Paused downloads can be discarded, and a failed check on
resume returns to a recoverable state. A manual check reveals a hidden
transfer without queuing a duplicate.

## Installing on exit

The public executable is a permanent launcher; the
real client is `baylee-runtime`. On exit the updater places the verified
release in an immutable generation and atomically selects it with
`current.json`. The original executable and macOS bundle are never renamed
or modified. `activation.json` lets the launcher resume an interrupted
activation before starting the runtime; failed recovery retains its records
and leaves the previous client launchable. State and payloads are per-user,
isolated by the original package's canonical path (`docs/releasing.md`
§"Desktop launcher and recovery"). A read-only package still starts, with
automatic installation disabled.
The launcher in the package is only the first stage: it starts the selected
generation's own launcher, which does all this, so the launcher updates with
the client (`baylee_update::bootstrap`, the same section).

OS locks serialize staging and activation. Launcher and runtime both retain
a lifetime lease, including if the launcher dies first. A second launch is
refused while either is active. Once neither is active, the next launcher
may delete obsolete generations; it keeps the selected version, its
predecessor, and the untouched original package. The legacy rename journal
is not used for new installations; its rollback remains retryable on error.

**When it only links.** The notice says why: installing switched off, a
development build, a folder this user cannot write (the client never asks
for elevated rights; the `.deb`'s `/opt/baylee` is such a folder, and so is
a read-only folder holding an AppImage file, `docs/releasing.md`
§"Installers"; the notice names the folder and the system's error,
from the launcher's `launch::Blocked::ReadOnly`), an app macOS runs from a
read-only copy whose original it would not name, a missing or refused
signature, or a failed download.

**App Translocation (macOS).** A quarantined app opened where it was
unpacked (never moved by the Finder) runs from a read-only, randomised mount
under `…/AppTranslocation/<id>/`, new each time it is registered. Updates
never write the package. A new mount path on each launch would lose
the saved update state. The launcher asks the Security
framework where the original is (`SecTranslocateIsTranslocatedURL`,
`SecTranslocateCreateOriginalPathForURL`, looked up with `dlsym`;
`baylee_update::translocation`) and keys the state by the original bundle,
the same key as when the app runs in place. Such an app is the player's own
download, so it installs updates; its folder is not probed, because that is
usually `~/Downloads`, which macOS guards with a privacy prompt. Only when
the framework would not answer does a `/AppTranslocation/` path still switch
installing off (`Blocked::Translocated`).

**Moving the app (macOS).** Where installing is off because of where the app
lies, and whenever macOS translocates it, the notice and the settings screen
offer "Move to my Applications folder" (`~/Applications`, always this user's)
and, where this user may write it, "Move to Applications for all users"
(`baylee_update::relocate`). The client copies the bundle it runs from (the
original package, or the update generation the launcher selected, which is
a whole release bundle with its own launcher) into a hidden temporary beside
the destination, keeping links, modes and the signature's files; removes
`com.apple.quarantine` from every entry of the copy; runs `codesign --verify
--deep --strict` on it; renames it into place (never over an existing app);
opens it with `open -n`; and quits. The copy's state is new, keyed by its own
path: it needs nothing of the old one, being a copy of the newest client.
The copy reads `moved.json` (beside the settings) at its first start and
offers the old package to the Trash (`NSFileManager` `trashItemAtURL:`, so the
Finder can put it back and no Full Disk Access is needed, which a rename into
`~/.Trash` would), or keeps it; nothing is deleted unasked.
Packages up to 0.1.0-beta.5 carry the old launcher, which switches
installing off when translocated; they are moved by hand once.

## Offers in each build

**Development builds.** Only a build the release workflow made
(`BAYLEE_RELEASE_BUILD=1` at compile time, optimised, clean commit;
`update::native::is_release_build`) replaces itself. Any other build checks
and shows what it found, with "development build" as the reason, because the
folder it runs from is `target/release`, not an installation. Under
`dev-control` only, `BAYLEE_UPDATE_API`, `BAYLEE_UPDATE_VERSION` and
`BAYLEE_UPDATE_KEY` point it at a stub, make it pretend to be an older
version and make it trust a test key. `BAYLEE_UPDATE_INTO` names an empty
folder such a build stages the update into, download and all, where it would
otherwise stop at the offer.

**The card.** `update::UpdateNotice` is what is shown, and `update::card`
draws it on the shell's kit: one card in the lobby's bottom-right corner,
408 px wide at the default text step and opaque, with an accent edge on its
left. Its title names the version beside a mark in the accent; while an
update is staged or fetched in the lobby, a four-step indicator
(Download → Verify → Unpack → Ready) stands under the title, followed by:

- **Downloading**: a slim bar, the share beside "Downloading…" ("45%",
  German "45 %"), and "45 of 150 MB · 3.2 MB/s · about 30 s left" under it
  (SI megabytes; what has arrived rounded down, so it never reads the whole
  early; the time left in steps of 5 s, then whole minutes, then "more than
  an hour"; `update/words.rs`). Below the bar sits a 32-bar rolling speed
  sparkline beside live statistics (average/peak speed, parallel connection
  count, resumed offset) or a gold retry status line ("Connection trouble …
  – retrying in 2 s, attempt 2 of 6"), with **Pause** and **Cancel** actions.
- **Paused**: gold accent, the bar frozen at what arrived ("45 of 150 MB"),
  with **Resume** and **Cancel** (keeping or discarding the `.part`).
- **Verifying**, **unpacking**: the full bar, "Verifying…" over "150 MB
  downloaded", then "Unpacking…" over "Signature verified".
- **Ready**: "Update X is ready", "Restart now and carry on right where you
  are – or later: it installs when you quit", **Restart to update** (the
  screen's one primary), **Install on quit** (hides the card, still installs
  on exit), and in the lobby **Remind me later** (`UpdateRequest::Defer`:
  hides the card and skips installing on this exit, keeping the update
  staged for the next start).
- **Failed**: why, in the system's words (or disk space needed vs free for
  `Manual::NoSpace`), a brief diagnosis hint for network or server trouble,
  **Try again**, **Copy details** (copies plain-text version/target/archive/
  transfer diagnostics to the clipboard without URLs or headers), and the
  release notes link.
- **Only a link** (installing off, a development build, a folder this user
  cannot write, a refused signature, or a cancelled download): why, the
  moves where one helps ("Moving the app", above), **Download** when
  cancelled, and the release notes; **Updated to X** after an update, with
  its release notes.

In the lobby **What's new** shows up to 40 lines of simplified release
notes. **Details** lists the installed and offered versions, build target,
archive size and publication date. Its transfer summary follows elapsed
time, average and peak speeds, parallel streams, resumed bytes and retries
while open. The final sample stays visible at restart. The signature badge
appears only once verification succeeds.

Each section can open independently. Toggling it keeps its header, the
other section, the meter and the buttons in place in the UI tree. Opening
an overflowing section reveals its start once. The slim scrollbar uses the
existing padding, so it leaves line widths unchanged. A stage or scale
change preserves the reading position for the same release. Closing a
section or enlarging the window clamps that position to the new range.
The restart and install-on-quit actions share a row where they fit, with
the reminder below in the lobby. Narrow windows stack the buttons, and
short windows let the pinned footer scroll separately from the text.

Every card but the ready one has a close mark, which hides it for the
session; **Install on quit** and **Remind me later** do that for the ready
one. It comes back only for news: another version, or one that has become
ready (`UpdateNotice::show`), so a card hidden during the download stays
hidden through its stages and returns once there is something to restart
into. Nothing plays a sound, takes the keyboard or covers the screen. During a
game no card stands (`restart.md` §"Restarting into an update"); the
table menu's line says the rest and follows a download's share ("Downloading
update X · 45%"), and the settings' status line says the whole download line
or how long ago the last check finished. The pages open only over `https`,
or a loopback stub.

A reading updates the bar's width in tenths of a percent, its caption,
the statistics, the sparkline and any open transfer summary. Each part
compares before writing. Between readings a transform eases the fill
from its last visible position unless reduced motion is enabled. The card
reserves space for the first percentage and graph captions. An unknown
archive size shows a connecting state. During a retry the stale rate and
ETA disappear and the countdown advances even without a new reading.
`UpdateNotice::progress`, `speeds` and `retry` live separately from
`shown` so samples leave the card and table-menu controls intact.

The settings
screen has "Check for updates automatically" (off: no request at all, until
"Check for updates" is pressed), "Update automatically", "Parallel
downloads" (on by default; off forces a single stream), and "Check for
updates" with the last-checked timestamp, kept per device in `update.json`.

**Showing every state without a release** (`dev-control` only):
`POST /shell {"update":{"stage":…}}` feeds the card the reports the thread
would send, by the same path (`update/native/dev.rs`): `offered` (`size`,
`notes`), `found`, `downloading` (`received`, `total`, `rate`, `left`,
`average`, `peak`, `elapsed_ms`, `streams`, `reused`, `retries`, `sparkline`),
`retrying` (`attempt`, `of`,
`wait_secs`, `why`), `paused` (`received`, `total`), `cancelled`,
`verifying`, `unpacking`, `staged`, `failed` (`reason`), `nospace` (`need`,
`free`), `available` (`why`: `dev`, `off`, `unsigned`, `folder`, `cancelled`,
`other`), `updated`, `moved` and `kept` (the start's own cards, set
directly), and `simulate` (`size`, `ms`): a whole download in real time
through the updater's own meter on a line whose speed wanders (filling the
sparkline with a simulated retry around 40%), then verifying, unpacking and
ready. For release tests, point `BAYLEE_UPDATE_API` at a closed loopback
port to keep requests local. Staging ignores the test feed and key
overrides. Switch automatic checks off before filming a simulated update.

**macOS quarantine.** Files the client writes are not quarantined: macOS
marks a download with `com.apple.quarantine` only when the program that
wrote it opted in (browsers do), so the new `Baylee.app` starts without the
first-start warning the downloaded archive gave. See [the measurements](../history/2026-12-31-client-runs.md).
