# Server display-name rules, displayed before a registration is
# submitted, and what the display name is for: the username is private.
AccountNameHint = Others see it as Name#tag. 3–16 characters: A–Z, 0–9, _ or -, a letter or number at each end.

# Password registration guidance.
AccountPasswordHint = At least 8 characters, not a common password, and neither of your names.

# A rejected password during registration.
AccountPasswordInvalid = Choose a password with 8–256 characters, different from your username and display name, and not a common password.

# Caption over the password field.
Password = PASSWORD

# Caption of the second password box, when an account is created.
PasswordAgain = REPEAT PASSWORD

# The button that signs in.
SignIn = Sign in

# The account is gone.
AccountDeleted = account deleted

# Registering, and the password was typed differently the second time.
PasswordsDiffer = the two passwords differ

# What that face says, under its title.
PasswordWasReset = An admin reset your password. Choose a new one to sign in.

# Signing in.
SigningIn = signing in…

# Registered, and signing in with the same credentials.
AccountCreated = account created — signing in…

# In-card sign-in progress title.
AuthProgressTitle = Signing in

# In-card registration progress title.
AuthProgressRegisterTitle = Creating account

# In-card guest session progress title.
AuthProgressGuestTitle = Entering as guest

# In-card queue status title.
AuthProgressQueueTitle = Waiting in Login Queue

# Step 1 pill in the sign-in progress view.
AuthStepConnect = Connection

# Step 2 pill in the sign-in progress view.
AuthStepVerify = Verification

# Step 3 pill in the sign-in progress view.
AuthStepSession = Session

# Description while connecting to Baylee Central.
AuthDescConnecting = Establishing encrypted connection to Baylee Central…

# Description while connecting to a direct gateway.
AuthDescConnectingGateway = Establishing connection to gateway…

# Description during OPAQUE password-authenticated key exchange.
AuthDescAuthenticating = Performing cryptographic key exchange (OPAQUE)…

# Description while restoring profile and opening session.
AuthDescOpeningSession = Synchronising profile, gateways and session…

# Queue position badge text. `$position` is the 1-based queue slot.
# Arguments: position
AuthQueueBanner = Queue position #{ $position } · Your place is reserved

# Estimated queue wait line. `$seconds` is the estimated wait in seconds.
# Arguments: seconds
AuthQueueEstimate = Estimated wait: ~{ $seconds } s

# Queue fallback text when exact position is not reported.
AuthQueueStandby = High server load · Holding your spot in the login queue…

# The sheet's title for Baylee Central's own terms.
CentralTermsTitle = Terms of use of Baylee Central

# The caption for Baylee Central's own terms. `$version` version.
# Arguments: version
CentralTermsVersion = Your Baylee account · version { $version }

# Opens a profile's sheet.
ProfileOpen = Edit

# The Central sign-in form's link to the website, where a Baylee account is
# made (registration is not in the client yet).
CentralRegister = Register

# Central sign-in or a restored Central session failed.
CentralSignInFailed = Couldn’t verify your sign-in. Check your username and password.
CentralStartFailed = Couldn’t start the account service on this device.
CentralDiscoverFailed = Couldn’t reach Baylee Central to look up your account.
CentralMoveFailed = Couldn’t transfer your gateway account. Sign in again to continue.
CentralRestoreFailed = Couldn’t read your saved account data.
CentralConfirmFailed = Couldn’t confirm the restore with Baylee Central.
CentralTermsFailed = Couldn’t check whether you’ve accepted the terms of use.

# A gateway, or Central for it, refused to admit the signed-in account: a ban
# there, a gateway that takes no Central accounts, or a refused ticket. The
# gateway's refusal is a bare status, so the sentence cannot say which.
CentralAdmissionRefused = This gateway did not let your account in. Try again, or choose another gateway.

# Central or the gateway could not be reached to admit the signed-in account.
CentralAdmissionUnavailable = Baylee Central or this gateway is not answering. Try again in a moment.

# Syncing the Central account's data failed; local changes stay.
CentralSyncFailed = Account synchronization failed. Your local changes are retained; please sign in again.

# The front door's button that signs out of the Baylee (Central) account.
CentralSignOut = Sign out

# Central login and gateway list controls.
CentralSigningIn = Signing in to Baylee Central …
CentralWebsite = baylee.app
CentralWebsiteHint = Open baylee.app in your browser
CentralRegisterDirect = Create account
CentralRegisterHint = Create your Baylee account at baylee.app/register
CentralWithoutAccount = Continue without an account
CentralWithoutAccountHint = Shows the gateways saved on this device. Some take guests, some have accounts of their own.
CentralSignInInstead = Sign in with an account
ProfileReadAgain = Refresh profile
ProfileReadFailed = Central could not refresh this profile.
ProfileRankedAwards = Ranked honours
ProfileNoAwards = No honours earned yet.
ProfilePeak = Season peak
ProfileSeasonFinish = Season finish
ProfileDeck = Best deck
ProfilePlayer = Player
ProfileSeason = Season
ProfileCareer = Career
# Arguments: period, games, wins, losses, draws, rate
ProfileResults = { $period } · { $games } games · { $wins } W / { $losses } L / { $draws } D · { $rate } wins
# Arguments: rank
ProfileNext = Next rank · { $rank }
ProfileTrophies = My Tower and challenge medals
ProfileAwardsFailed = Some medals could not be refreshed.


# The line under an AI player's name on its profile.
ProfileAiIntro = An AI player. It plays from its own view, as you do, and is always marked as AI.
