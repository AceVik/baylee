# The strip's way back to the table.
ShellReturn = Return

# The strip's way to give the chair up (waiting tables only).
ShellLeave = Leave

# The gateway pill's counts. `$count` tables waiting, `$online` players online.
# Arguments: count, online
ShellTablesOnline =
    { $count ->
        [one] { $count } table · { $online } online
       *[other] { $count } tables · { $online } online
    }

# The gateway pill's count before `/lobby/stats` has answered. `$count`
# tables waiting.
# Arguments: count
ShellTablesWaiting = { $count } waiting

# The lobby feed is down and being dialled again.
ShellReconnecting = Reconnecting…

# Dial the lobby feed again now.
ShellRetryNow = Retry now

# The front door after a `401`: the session ended, nothing typed is lost.
ShellSessionEnded = Signed out — your session ended · Sign in again

# The account pill's menu: sign out.
ShellSignOut = Sign out

# The account pill's menu: back to the gateway picker.
ShellSwitchGateway = Switch gateway

# The account pill's menu: the report form.
ShellReportProblem = Report a problem

# The shell key that opens the friends drawer
ShellKeyFriends = Friends

# The shell key that opens the chat
ShellKeyChat = Open the chat

# The header's chat button
ShellChat = Chat

# The settings row that opens the chat's privacy sheet
ShellChatPrivacy = Chat & privacy

# The bell, with nothing in it.
ShellBellEmpty = Nothing new

# A bell line: somebody sat down at the player's table. `$player` who.
# Arguments: player
ShellBellJoined = { $player } sat down at your table

# A bell line: somebody left the player's table. `$player` who.
# Arguments: player
ShellBellLeft = { $player } left your table

# A bell line: every chair at the player's table is taken.
ShellBellFilled = Your table is full

# The bell's list: its head.
ShellBellTitle = Notifications

# The bell's list: what stands while it is true (unread chat, requests, invitations).
ShellBellWaiting = Waiting for you

# The bell's list: what happened at the player's table.
ShellBellTable = At your table

# The bell's list with nothing in it: what will appear there.
ShellBellEmptyHint = Invitations, friend requests and what happens at your table show up here.

# When a bell line happened: under a minute ago.
ShellAgoNow = just now

# When a bell line happened, in whole minutes.
# Arguments: minutes
ShellAgoMinutes = { $minutes } min ago

# When a bell line happened, in whole hours.
# Arguments: hours
ShellAgoHours = { $hours } h ago

# When a bell line happened, in whole days.
# Arguments: days
ShellAgoDays = { $days } d ago

# The gateway pill while there is no gateway.
ShellOfflinePill = Offline · local decks

# The gateway popover: this client's version follows.
ShellThisClient = This client

# The gateway popover's counts. `$online` players online, `$waiting` tables
# waiting, `$playing` games running.
# Arguments: online, waiting, playing
ShellStatsLine = { $online } online · { $waiting } waiting · { $playing } playing

# The gateway now refuses this client's protocol: an update is needed.
ShellUpdateRequired = Update required — this gateway runs a newer version

# The gateway refuses this client's games because it is the older side:
# this client needs nothing, the gateway's update is coming. Never asks
# the player to update (04.12.2026).
ShellGatewayBehind = Your client is newer than this gateway — its games open here once the gateway is updated

# Why a server refused (docs/protocol/connecting.md "Refusals"), in the
# client's words. This client is too old. The updater needs no sign-in.
RefusalUpdateRequired = Update required — this client is too old. It updates itself, and needs no sign-in for that.

# The same, naming the lowest version that would be let in.
# Arguments: version
RefusalUpdateRequiredTo = Update required — this client is too old, version { $version } or newer is needed. It updates itself, and needs no sign-in for that.

# The same on Android, where nothing updates itself and no version is named:
# the page has the newest one.
RefusalUpdatePhone = Update required — this client is too old. Get the new version at baylee.app/download and install it over this one.

# Why an update is only a link, on Android: the player installs it.
UpdateWhyPhone = Download it from baylee.app and install it over this version.

# The update card's button on Android, which opens baylee.app/download.
UpdateDownloadPage = Download page

# The small mark of a test version, on the sign-in screen and in the lobby's
# header (`testversion.rs`). One short word.
TestVersionBadge = Test

# The heading over the notice below.
TestVersionTitle = Test version

# What a test version is, under its mark and once at the first start of every
# version. The release notes and the website say the same.
TestVersionNotice = This is a test version for Android. It isn't as far along as the desktop version, touch controls above all. Some things that work on the desktop may not work properly here yet. For the full experience, use Baylee on Windows, Linux or Mac.

# The server is closed for maintenance.
RefusalMaintenance = This server is closed for maintenance. Try again later.

# The account is banned here.
RefusalBanned = This account is banned here.

# Terms of use have to be accepted first.
RefusalTerms = Accept the terms of use in force to go on.

# The session ended: signed out elsewhere, or by the server.
RefusalSessionEnded = Your session has ended. Sign in again to go on.

# The server is too busy for now.
RefusalBusy = This server is busy just now. Try again in a moment.

# This server installs an update soon and opens no table a restart would end.
RefusalUpdating = This server installs an update soon. Until then it opens no table with a language model, no Tower run and no challenge.

# A reason this client does not know yet.
RefusalOther = This server refused. An update of this client may say more.

# What a server added, quoted as its words after the client's own sentence.
# Arguments: own, text
RefusalServerSaid = { $own } The server says: “{ $text }”

# The front door's version verdict when nothing is wrong.
FrontCompatible = compatible

# The front door's line naming this client's own version. `$version`.
# Arguments: version
FrontThisClient = this client { $version }

# Under the username when an account is made.
FrontUsernameHint = Signs you in; nobody else sees it

# Under a password while Caps Lock looks on.
FrontCapsLock = Caps Lock is on

# The gateway did not answer: the head of the sign-in face. `$gateway` the
# gateway.
# Arguments: gateway
FrontUnreachable = Can’t reach { $gateway }

# Asks the gateway again.
FrontRetry = Retry

# The guest's face's title and its button.
FrontGuestTitle = Play as guest

# The text row's door to the About sheet.
FrontAbout = About

# The one-line colophon's notice: the policy's words, shortened; the
# full notice is on the About sheet one press away (`docs/legal.md`).
ColophonNotice = Unofficial Fan Content

# The one-line colophon's Scryfall credit.
ColophonScryfall = Card data and images by Scryfall

# The one-line colophon's source link.
ColophonSource = Source (AGPL-3.0)

# The About sheet's title.
AboutTitle = About Baylee

# The About sheet's header subtitle.
AboutSubtitle = Unofficial, non-commercial open-source fan project

# The About sheet: section heading over the fan-content and card-data notices.
AboutSectionLegal = Fan Content & Card Data

# The About sheet: section heading over the software licence and source offer.
AboutSectionSource = Free Software & Source Code

# The About sheet: hyperlink label for the GNU AGPL v3.0 licence text.
AboutLicenceLink = GNU AGPL v3.0 Licence

# The About sheet: the licence of this program.
AboutLicence = Baylee is free software: you may run, study, share and change it under the GNU Affero General Public License, version 3. Whoever runs a changed gateway offers its players that version’s source. A changed version says so and does not pass itself off as the official Baylee (NOTICE).

# The About sheet: the heading over the third-party licences.
AboutThirdParty = Third-party licences

# The About sheet: subheading for typefaces.
AboutCatTypography = Typefaces

# The About sheet: the interface's and the card text's typefaces.
AboutFonts = Alegreya Sans (Juan Pablo del Peral, Huerta Tipográfica) and Faustina (Omnibus-Type): SIL Open Font License 1.1.

# The About sheet: subheading for icons and card symbols.
AboutCatIcons = Icons & Card Symbols

# The About sheet: the icon font.
AboutIcons = Font Awesome Free 6.7.2 (Fonticons, Inc.): the font files under the SIL Open Font License 1.1.

# The About sheet: the mana font.
AboutMana = Mana 1.18 (Andrew Gioia): SIL Open Font License 1.1. The symbols it draws are Wizards of the Coast’s.

# The About sheet: subheading for preconstructed deck lists.
AboutCatDecks = Preconstructed Decks

# The About sheet: the preconstructed deck lists.
AboutPrecons = Preconstructed deck lists from MTGJSON (Zach Halpern): MIT License.

# The About sheet: subheading for the engine, graphics and video libraries.
AboutCatEngine = Engine, Graphics & Video

# The About sheet: engine, WebGPU and AV1/AVIF decoding credits.
AboutEngine = Bevy 0.20 and wgpu / Naga (MIT or Apache-2.0) render the 3D table, shaders and interface; rav1d / dav1d via re_rav1d (VideoLAN, ISRG Prossimo & Rerun: BSD-2-Clause) decodes animated AV1 / AVIF backdrops and portraits.

# The About sheet: subheading for networking, server and persistence crates.
AboutCatNetwork = Networking, Server & Database

# The About sheet: networking, TLS and database credits.
AboutNetwork = Tokio, Axum and Hyper (MIT), Rustls (Apache-2.0, ISC or MIT), ureq / ehttp / ewebsock and SeaORM (MIT or Apache-2.0) power asynchronous networking, TLS transport and PostgreSQL persistence.

# The About sheet: subheading for cryptography and credential storage.
AboutCatCrypto = Cryptography & Account Security

# The About sheet: cryptography and OS keyring credits.
AboutCrypto = OPAQUE (opaque-ke), Argon2id, Ed25519 / X25519 (dalek), ChaCha20-Poly1305 and HKDF (RustCrypto: MIT, Apache-2.0 or BSD-3-Clause) secure sign-in, release signatures and end-to-end encrypted chat; GNOME libsecret (LGPL-2.1+) stores credentials on Linux via D-Bus.

# The About sheet: subheading for music and sound effects.
AboutCatAudio = Music & Sounds

# The About sheet: how the music, effects and voices were made, and the decoder. Facts from NOTICE.
AboutAudio = The music, the effects and the Adventure voices were generated for Baylee from our own texts with Artlist, Higgsfield and ElevenLabs. opus-decoder (MIT or Apache-2.0) plays the music. NOTICE in the source names where each file comes from.

# The About sheet: subheading for localisation, QR generation and remaining Rust crates.
AboutCatEcosystem = Localisation, QR & Rust Ecosystem

# The About sheet: the engine and the libraries.
AboutCrates = Bevy and the other Rust crates this build links: each under its own licence (MIT, Apache-2.0 and the like), held to an allow-list by cargo-deny; NOTICE in the source names the rest.

# Closes a sheet.
SheetClose = Close

# The terms sheet's title. `$gateway` the gateway.
# Arguments: gateway
TermsTitle = Before you play at { $gateway }

# The terms sheet's caption. `$version` the version.
# Arguments: version
TermsVersion = Terms of this gateway · version { $version }

# After the version: when the operator last changed them. `$date`.
# Arguments: date
TermsUpdated = updated { $date }

# While the text is asked for.
TermsLoading = Loading the terms…

# The text could not be read; nothing is accepted.
TermsLoadFailed = Couldn’t load the terms

# Asks for the text again.
TermsRetry = Retry

# Signs out, nothing stored (a guest is asked first).
TermsNotNow = Not now

# Accepts the terms shown.
TermsAccept = Accept & continue

# Why Accept waits.
TermsScrollToAccept = Read to the end to accept

# While the acceptance is on its way.
TermsSending = Sending…

# What accepting stores, and where.
TermsStoredNote = Read to the end to accept. Your acceptance (version and time) is stored with your account on this gateway; this device remembers it too.

# A guest pressed Not now.
TermsGuestAsk = A guest that signs out loses its decks. Sign out anyway?

# The guest stays and reads on.
TermsStay = Stay

# The guest signs out after all.
TermsSignOut = Sign out

# Declines the terms and deletes the account (its own confirmation
# follows). The terms text names this button word for word.
TermsDecline = Decline and delete account

# Decides later: signs out of the gateway, nothing accepted.
TermsLater = Later (sign out)

# Decides later on a gateway's terms while signed in at Baylee Central:
# leaves this gateway, and the sign-in at Central stands.
TermsLaterGateway = Later (leave this gateway)

# For a Baylee account: deletes its data on this gateway (decks,
# settings, friends); the Baylee account itself stays.
TermsDeleteHere = Delete my data on this gateway

# Under the text, for a Baylee account: where the acceptance is kept.
TermsStoredCentral = Read to the end to accept. Your acceptance (version, text and time) is kept with your Baylee account at Baylee Central, so another device does not ask again.

# The heading of what the client itself says about chat, after a
# gateway's terms on the same sheet.
TermsChatTitle = Chat

# What the client itself says about chat: true of every gateway that
# offers chat, since the client does the encrypting, so no gateway's
# text can weaken it.
TermsChatNote = Where a gateway offers chat, messages to friends and to your table are end-to-end encrypted: your device encrypts them, only the recipients’ devices decrypt them, and the gateway passes them on without being able to read them. It sees only who writes to whom, when, and how much. If you report a message, your device sends its text to this gateway’s moderators. Computer opponents and spectators take no part in chat.

# The hint of the deletion's confirmation for a Baylee account on a
# gateway: only its data here goes.
DeleteGatewayDataHint = Your decks, settings and friends on this gateway go for good. Your Baylee account stays.

# A clock's span in minutes. `$count` minutes.
# Arguments: count
ClockMinutes = { $count } min

# How long a running table has gone, under an hour. `$count` minutes.
# Arguments: count
RunningMinutes = { $count } min

# The mark of a staging client, on the sign-in page and in the lobby's header. The word
# is the system's name and is not translated.
StagingMark = STAGING
StagingHarness = STAGING · dev-control

# The signed staging index can be replayed even when no newer build is offered.
StagingIndexOld = The staging update list is over 30 days old or undated. Newer builds may be missing.

# The settings' Updates section in a staging client, in the place of its switches.
StagingUpdatesOff = This is a staging client. It takes no updates: install a newer package instead.

# A gateway that was typed, or came with a link, and is at a name of the deployment this
# client does not belong to.
GatewayOtherDeployment = This address belongs to Baylee's other system. A client started for staging plays only there, and every other client only on live.
