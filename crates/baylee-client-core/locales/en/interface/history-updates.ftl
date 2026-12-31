# Library and front-door interface.
NoChanges = No changes in this section.

# Library and front-door interface.
Composition = Deck overview

# Library and front-door interface.
UniqueCards = Unique cards

# Library and front-door interface.
AverageMana = Avg. mana · nonlands

# Library and front-door interface.
LandShare = Land share

# Library and front-door interface.
OpeningLand = Land in opening seven

# Library and front-door interface.
ConfirmDeleteDeck = Delete permanently?

# The product's name. Not translated, and here so that the one place it
# is written stays one place.
AppName = Baylee

# Caption over the username field.
Username = USERNAME

# The account form's submit, in both of its modes: the tab above it
# already says which.
Continue = Continue

# The button that registers.
CreateAccount = Create account

# Swaps the form to registering.
WantAnAccount = Create an account

# Swaps the form back to signing in.
HaveAnAccount = I already have an account

# Edge smoothing on the table.
AntiAliasing = Edge smoothing

# Whether frames wait for the display.
VSync = VSync

# Vertical sync that lets a late frame through.
VSyncAdaptive = adaptive

# The most frames per second with the window in front.
FrameLimit = Frame limit

# No frame limit.
Unlimited = unlimited

# The most frames per second behind other windows and on an idle
# front door.
BackgroundFrames = In the background

# Graphics: how many frames a table at rest draws.
RowRestLimit = Frame rate at rest

# How much the ambient surfaces (the front door's world, the cloth,
# the sky) move and how finely.
AmbientEffects = Ambient effects

# Every sound and the music together.
MasterVolume = Overall

# Silence while another window has the focus.
MuteInBackground = Silent in the background
MuteAllAudio = Mute all audio
HelpMuteAllAudio = Silence music and sound effects while keeping their volume levels

# A newer release is downloaded, verified and waiting. `$version` its version.
# Arguments: version
UpdateReady = Update { $version } ready – installs when you quit

# A newer release exists and will not install itself. `$version` its version.
# Arguments: version
UpdateAvailable = Update { $version } available – download it here

# Shown once, at the first start after an update. `$version` the version.
# Arguments: version
UpdatedTo = Updated to { $version }

# Why an update is only a link: the player switched installing off.
UpdateWhyOff = Automatic updates are off in the settings.

# Why: a development build.
UpdateWhyDev = This is a development build: it checks, and never installs by itself.

# Why: the folder it runs from cannot be written by this user.
UpdateWhyFolder = Baylee cannot write to its own folder, so it cannot replace itself.

# Why: macOS runs the app from a read-only copy (App Translocation)
# and would not say where the original is.
UpdateWhyMoveApp = macOS runs Baylee from a read-only copy. Move it to Applications and it can update itself.

# Why, exactly: the folder of the installation cannot be written by
# this user. `$folder` the folder, `$error` what the system answered.
# Arguments: folder, error
UpdateWhyReadOnly = Baylee installs no updates here: it may not write to { $folder } ({ $error }). Move it to your Applications folder and it can.

# Settings: macOS runs the app from a read-only copy, and updates
# install anyway.
UpdateTranslocated = macOS runs Baylee from a read-only copy, because it still lies where it was unpacked. Updates install anyway; moved to Applications, it starts without the detour.

# The button: copy the app into `~/Applications` and start it there.
UpdateMoveHome = Move to my Applications folder

# The button: copy the app into `/Applications`, for every user.
UpdateMoveSystem = Move to Applications for all users

# Under the buttons: what moving does.
UpdateMoveWhat = Copies Baylee there, starts the copy and closes this one. The old copy is deleted only if you say so.

# Moving failed. `$error` why.
# Arguments: error
UpdateMoveFailed = Baylee could not be moved: { $error }

# The first start after a move. `$path` where it runs now.
# Arguments: path
UpdateMoved = Baylee now runs from { $path }.

# Under it. `$path` the old copy.
# Arguments: path
UpdateOldCopy = The old copy is still at { $path }.

# Moves the old copy to the Trash.
UpdateTrashOld = Move old copy to Trash

# Keeps the old copy, and stops asking.
UpdateKeepOld = Keep it

# The Trash refused. `$error` why.
# Arguments: error
UpdateTrashFailed = It could not be moved to the Trash ({ $error }); drag it there yourself if you like.

# Why: the download's signature or checksum did not verify.
UpdateWhyNotVerified = The download could not be verified as ours, so it was not installed.

# Why: the player cancelled the download.
UpdateWhyCancelled = You cancelled this download.

# Why: anything else (no archive for this system, no signature, a
# failed download or install).
UpdateWhyOther = This update cannot be installed automatically.

# Opens the release page.
ReleaseNotes = Release notes

# The ready update's offer, under its title (beta.6): a restart
# installs it and comes back to where the player is; else it installs
# when the player quits.
UpdateRestartOffer = Restart now and carry on right where you are – or later: it installs when you quit.

# The ready update's button: restart into it now.
UpdateRestartNow = Restart to update

# The ready update's other button: hide for this session, install when quitting.
UpdateLater = Install on quit

# The ready update's third button: keep staged, skip installing on this exit.
UpdateRemindLater = Remind me later

# The restart could not be started. `$error` what the system said.
# Arguments: error
UpdateRestartFailed = Could not restart: { $error }

# After a restart, the place could not be taken up again.
ResumeFailed = Could not continue where you left off – started fresh.

# After a restart, the house game rebuilt from its record is not the
# game that was left (its hash differs), so it is not played on.
ResumeGameDiffers = The game could not be rebuilt exactly as it was, so it was not resumed.

# After a restart, back in a hosted game whose chair the house played
# meanwhile (the reconnect window had run out).
ResumeHousePlayed = Back at your table – the house played for you while you restarted.

# After a restart, back in a hosted game whose chair the house held.
ResumeSeatHeld = Back at your table – your seat was held while you restarted.

# Settings: the per-device switch for asking GitHub.
UpdateAutoCheck = Check for updates automatically

# Under it: what that costs in privacy (`docs/privacy.md`).
UpdateAutoCheckWhy = Asks GitHub at start and every hour, and more often while a new version is expected. GitHub sees your IP address and this version. Off: no request at all.

# Settings: the per-device switch for installing.
UpdateAutoInstall = Update automatically

# Under it.
UpdateAutoInstallWhy = Downloads a signed update and installs it when you quit.

# Settings: asks now.
UpdateCheckNow = Check for updates

# While a check runs.
UpdateChecking = Checking…

# A check found nothing newer.
UpdateUpToDate = Baylee is up to date.

# A check that could not ask (offline, rate limited).
UpdateCheckFailed = Could not check for updates.

# The update card's title while an update downloads, verifies or
# unpacks, or after its download failed. `$version` its version.
# Arguments: version
UpdateCardTitle = Update { $version }

# The update card's title once the update is downloaded, verified and
# waiting to be installed.
# Arguments: version
UpdateCardReady = Update { $version } is ready

# The update card's title for an update that does not install itself.
# Arguments: version
UpdateCardAvailable = Update { $version } available

# Above the card's bar: the update's archive is arriving.
UpdateDownloading = Downloading…

# Above the full bar: its checksum and signature are being checked.
UpdateVerifying = Verifying…

# Above the full bar: it is being unpacked beside the installation.
UpdateUnpacking = Unpacking…

# Under the bar: how much has arrived of how much. `$received` a number,
# `$total` a number and its unit ("150 MB").
# Arguments: received, total
UpdateBytesOf = { $received } of { $total }

# Beside the stage, above the bar: how much has arrived, `$percent`
# whole percent.
# Arguments: percent
UpdatePercent = { $percent }%

# Under the bar: the time left, under a minute. `$count` seconds, in
# steps of five; "s" is the unit, so it has no plural.
# Arguments: count
UpdateLeftSeconds = about { $count } s left

# Under the bar: the time left, in whole minutes ("min", no plural).
# Arguments: count
UpdateLeftMinutes = about { $count } min left

# Under the bar: hardly any time left.
UpdateLeftMoment = a few seconds left

# Under the bar: an hour or more left.
UpdateLeftHours = more than an hour left

# Under the full bar while it verifies. `$size` a number and its unit.
# Arguments: size
UpdateDownloaded = { $size } downloaded

# Under the full bar while it unpacks.
UpdateSignatureVerified = Signature verified

# The table menu's line and the settings' status while the update
# downloads. `$version` its version.
# Arguments: version
UpdateDownloadingLine = Downloading update { $version }

# The same while it verifies.
# Arguments: version
UpdateVerifyingLine = Verifying update { $version }…

# The same while it unpacks.
# Arguments: version
UpdateUnpackingLine = Unpacking update { $version }…

# The table menu's line and the settings' status after the download
# failed. `$version` its version.
# Arguments: version
UpdateFailedLine = Update { $version } did not download – tried again at the next check

# The update card's line after the download failed. `$error` what went
# wrong, as the system said it.
# Arguments: error
UpdateFailedWhy = The download stopped ({ $error }). Baylee tries again at the next check.

# The failed card's button: check, and download, again now. It is also the
# button under a start-up that took too long.
UpdateTryAgain = Try again

# Settings: the per-device switch for parallel connections while updating.
UpdateParallel = Parallel downloads

# Under it.
UpdateParallelWhy = Splits large updates across multiple connections for faster downloads. Off: single connection.

# Step indicator: downloading the archive.
UpdateStepDownload = Download

# Step indicator: verifying checksum and signature.
UpdateStepVerify = Verify

# Step indicator: unpacking the archive.
UpdateStepUnpack = Unpack

# Step indicator: staged and ready to install.
UpdateStepReady = Ready

# Above the bar while paused.
UpdatePaused = Paused

# Table menu and settings status while paused. `$version` its version.
# Arguments: version
UpdatePausedLine = Update { $version } paused

# Downloading card: pause the download, keeping what arrived.
UpdatePause = Pause

# Paused card: continue where the download stopped.
UpdateResume = Resume

# Downloading or paused card: stop and discard partial download.
UpdateCancel = Cancel

# Cancelled card: start downloading again.
UpdateDownloadAgain = Download

# Fold header: release notes.
UpdateWhatsNew = What's new

# Fold header: technical details.
UpdateDetails = Details

# Failed card: copy diagnostic details to clipboard.
UpdateCopyDetails = Copy details
