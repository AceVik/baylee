# Display & Interface, on a chip.
SectionDisplayShort = Display

# Network & Gateway, on a chip.
SectionNetworkShort = Network

# Language models, on a chip.
SectionModelsShort = Models

# Privacy & Data, on a chip.
SectionPrivacyShort = Privacy

# Graphics: the preset.
RowPreset = Preset

# Graphics: what the preset does.
HelpPreset = Writes this device's rows below; Custom once one of them differs

# Graphics: the GPU the preset was picked for. $gpu its name.
# Arguments: gpu
HelpPresetAuto = Picked for { $gpu }

# Graphics: windowed, borderless or fullscreen.
RowDisplayMode = Display mode

# Graphics: the display mode's revert.
HelpDisplayMode = A change asks to be kept and reverts in 15 s

# The 15-s revert's question. $count seconds left.
# Arguments: count
KeepDisplayMode = Keep these settings? Reverts in { $count } s

# Keeps a changed display mode.
KeepIt = Keep

# Puts the display mode back at once.
RevertIt = Revert

# Graphics: which monitor.
RowMonitor = Monitor

# Graphics: the monitor row.
HelpMonitor = Which screen the window stands on

# Graphics: edge smoothing's cost.
HelpAntiAliasing = Smooths card edges and lettering · GPU ↑

# Graphics: anti-aliasing on a phone.
AntiAliasingLocked = Off on phones — tilers pay most for it

# Graphics: vsync's effect.
HelpVSync = Waits for the display: no tearing, one frame of delay · power ↓

# Graphics: the frame limit's effect.
HelpFrameLimit = Caps frames per second · lower is cooler and quieter

# Graphics: the rest limit's effect.
HelpRestLimit = Frames per second at a table where nothing has happened for two seconds · power ↓↓

# Graphics: the background limit's effect.
HelpBackgroundLimit = Frames per second while another window has the focus · power ↓↓

# Graphics: the frame-time counter.
RowShowFrameRate = Show frame rate

# Graphics: the counter.
HelpShowFrameRate = A small counter in a corner; a report carries it too

# Graphics: the painting behind the panels.
RowBackdrop = Backdrop

# Graphics: the backdrop's effect.
HelpBackdrop = The painting behind every screen; Plain is the easiest to read and the cheapest frame

# A backdrop.
BackdropPainting = Painting

# A backdrop.
BackdropDimmed = Dimmed

# A backdrop.
BackdropPlain = Plain

# Graphics: ambient detail's effect.
HelpAmbient = Drifting light and dust; never above your account's Atmosphere · GPU ↑

# Ambient detail: standing still.
AmbientStill = Still

# Ambient detail: the lighter one.
AmbientSoft = Soft

# Ambient detail: everything.
AmbientFull = Full

# Graphics: the account's atmosphere.
HelpAtmosphere = The ceiling for ambient detail on every device

# Graphics: the account's reduce-motion switch.
RowHoldStill = Hold the table still

# Graphics: holding the table still.
HelpHoldStill = Cards jump instead of gliding, everywhere; every rule stays

# Graphics: the sky.
HelpSky = The light behind the table: follows your clock, or stays at day or night

# Audio: the master volume.
HelpMaster = Every sound, the music included

# Audio: the music.
RowMusic = Music

# Audio: the music's theme.
RowMusicTheme = Music theme

# Audio: the recorded soundtrack (default), fifteen synthesised suites and automatic rotation.
HelpMusicTheme = The Baylee soundtrack is recorded music for sign-in, lobby, games, results and the Tower, and its title melody returns at a game’s great moments. The fifteen suites are synthesised for your games; Rotating chooses a different one each game.

# Recorded instrument bank.
RowMusicSamples = Instrument sound

# Source and playback rates of the banks.
HelpMusicSamples = For game music, Studio prepares the CC0 recordings for 48 kHz; Original uses the 44.1 kHz bank. Baylee’s remembrance always uses its stereo piano and strings at 48 kHz.

# Audio: the music's volume.
HelpMusic = Music throughout the title screen, lobby and game

# Audio: the table's sounds.
HelpEffects = The table's sounds, under your account's Table sounds

# Audio: silence behind other windows.
HelpMuteUnfocused = Silence while another window has the focus

# Audio: the account's table sounds.
RowTableSounds = Table sounds

# Audio: the account's ceiling.
HelpTableSounds = Off, half or full on every device; Off wins over every slider

# Display: the language.
HelpLanguage = The interface's language, and the card text's where the gateway has it

# Display: the five text steps.
RowTextSize = Text size

# Display: the text steps.
HelpTextSize = Five steps for every screen outside the table · Ctrl/Cmd + = − 0

# Display: the card preview's size.
RowPreviewSize = Card preview size

# Display: the preview.
HelpPreviewSize = How large a card shows when pointed at

# Display: the text face.
RowTextFace = Prefer the text face

# Display: the text face's effect.
HelpTextFace = Draw cards as text instead of their print; the modifier key swaps for as long as it is held

# Controls: the shell's shortcuts.
RowShellKeys = Shortcuts

# Controls: rebinding a shortcut.
HelpShellKeys = The keys of every screen outside the table; a key already in use is refused, a second press takes it

# Controls: the table's keys.
RowTableKeys = Table keys

# Controls: the table's keys.
HelpTableKeys = The keys while a game is open

# Gameplay: automation.
HelpAutomation = What the client answers for you; no rule changes

# Gameplay: kept ability answers.
RowAbilityAnswers = Ability answers

# Gameplay: kept ability answers.
HelpAbilityAnswers = Answers you asked the client to keep giving

# Account: the handle.
RowHandle = Handle

# Account: the handle.
HelpHandle = What other players see you as

# Account: copies the handle.
CopyHandle = Copy my handle

# Account: signing out.
RowSignOut = Sign out

# Account: what signing out does.
HelpSignOut = Ends this session here and on the gateway

# Account: what deleting does.
HelpDeleteAccount = The account, its decks and its settings, for good

# Network: the gateway.
RowGateway = Gateway

# Network: the gateway row.
HelpGateway = Where this client plays, and which version it runs

# Network: back to the list.
HelpSwitchGateway = Back to the list of gateways

# Network: the connection's state.
RowDiagnostics = Diagnostics

# Network: diagnostics.
HelpDiagnostics = The connection's state as text, to copy into a report

# Copies diagnostics.
CopyAsText = Copy as text

# Network: playing offline.
NetworkOffline = Offline · local decks, no gateway

# Language models: the profiles.
RowProfiles = Profiles

# Updates: checking on its own.
RowCheckUpdates = Check automatically

# Updates: what checking sends.
HelpCheckUpdates = Asks GitHub at start and every six hours; GitHub sees your IP address and this version. Off: no request at all

# Updates: installing on its own.
RowInstallUpdates = Install automatically

# Updates: installing.
HelpInstallUpdates = Downloads a signed update and installs it when you quit

# Updates: parallel connections while downloading.
RowParallelDownloads = Parallel downloads

# Updates: parallel downloads help.
HelpParallelDownloads = Splits large updates across multiple connections for faster downloads

# Updates: asking now.
RowCheckNow = Check now

# Updates: what was found, and why it does not install.
HelpCheckNow = What the last check found, and why an update does not install itself

# Privacy: what is kept and sent.
RowWhatIsKept = What is kept and sent

# Privacy: the true list.
HelpWhatIsKept = The gateway keeps your account, decks, settings and which terms you accepted. This client sends, on its own, only update checks to GitHub (desktop, while checking is on), crash reports once you agree, while an offline game runs an anonymous still-playing count (unless switched off below), and asks Scryfall for card images in a browser

# Privacy: what a report may carry.
RowReportConsent = What a report may carry

# Privacy: what a report carries, chosen on the form before it is sent
# (an opt-out, not a consent; crash reports are asked for apart).
HelpReportConsent = Ticked here, ticked on the report form; a report shows exactly what is sent

# Privacy: crash reports.
RowCrashReports = Crash reports

# Privacy: crash reports.
HelpCrashReports = After a crash: send a report, ask each time, or never

# Privacy: the anonymous offline count.
RowUsageCount = Send anonymous usage count

# Privacy: the anonymous offline count.
HelpUsageCount = While you play offline, says once a minute that a game is running: no account, no device id, nothing about the game

# Crash reports: always.
CrashSend = Send

# Crash reports: ask.
CrashAsk = Ask

# Crash reports: never.
CrashNever = Never

# Privacy: the report form.
HelpReportProblem = Opens the report form (F8)

# Help for the chat's privacy row
HelpChatPrivacy = Who may whisper you, friend requests, chat history, sounds and this account's chat devices

# Controls: a key no shortcut may take.
KeyFixed = This key is fixed and cannot be bound

# Controls: a key another shortcut holds. `$shortcut` the holder.
# Arguments: shortcut
KeyHeldBy = Already { $shortcut } — press the key again, or take it

# Controls: takes the refused key.
KeyTake = Take it

# Gameplay: no ability answers kept.
NoAbilityAnswers = None kept yet

# A volume at nothing.
SliderOff = off

