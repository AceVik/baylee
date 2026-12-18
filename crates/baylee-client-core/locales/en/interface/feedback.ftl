# The button, the form's title and the keymap row that opens it.
ReportButton = Report a problem

# A kind of report: something did the wrong thing.
ReportKindBug = Bug

# A kind of report: something could be better.
ReportKindImprovement = Suggestion

# A kind of report: anything said about the game.
ReportKindFeedback = Feedback

# A kind of report the client sends by itself.
ReportKindCrash = Crash

# A kind of report: none of the others.
ReportKindOther = Other

# The empty text box's prompt.
ReportTextHint = What happened, and what did you expect?

# Under the text box. `$count` characters written of `$max`.
# Arguments: count, max
ReportChars = { $count } / { $max } characters

# The text is too long to send. `$count` is the limit.
# Arguments: count
ReportTextTooLong = The text is longer than { $count } characters.

# Above the boxes.
ReportIncludeHeading = Also send (remembered on this device):

# What is always sent, whatever is ticked.
ReportAlways = Always sent: your text, this client's version and the game's id. The gateway adds its own record of the game, which names no one.

# The same, for a report written at no networked table: no game id,
# and no record but one the player ticks below.
ReportAlwaysLocal = Always sent: your text and this client's version.

# A box: system and hardware.
ReportCatSystem = System and hardware

# Under it.
ReportCatSystemHint = Platform, CPU count, GPU, window and margins, language, frame times, FPS and card cache usage.

# A box: the table.
ReportCatGame = The table as you see it

# Under it.
ReportCatGameHint = Your view of the board, the open question and what you had selected. Nothing that is hidden from you.

# A box: the seat's log.
ReportCatLog = Your game log

# Under it.
ReportCatLogHint = Other players' names are replaced by Player A, Player B, …

# A box: settings.
ReportCatSettings = Settings

# Under it.
ReportCatSettingsHint = Language, display settings, key bindings and standing answers. No names, addresses or tokens.

# A box: the picture.
ReportCatScreenshot = Picture of the Baylee window

# Under it.
ReportCatScreenshotHint = Only Baylee's own window, as it was when you opened this form: never your desktop, other programs or other windows. It can show other players' names.

# A box with nothing behind it.
ReportCatNothing = (nothing to send here)

# Beside the screenshot box in a browser, which takes no picture.
ReportCatNoShotOnWeb = (the browser version takes no picture)

# Under the screenshot box in a browser.
ReportCatScreenshotHintWeb = The browser client cannot capture its window, so reports sent here never include a screenshot. This setting applies when you report from the desktop client.

# The picture's size. `$width` × `$height` pixels, `$kilobytes` kilobytes.
# Arguments: width, height, kilobytes
ReportShotSize = { $width } × { $height }, { $kilobytes } KB

# The box for crash reports, which the client sends by itself.
ReportCrashesBox = Send crash reports automatically

# Opens the preview.
ReportPreviewShow = What is sent

# Closes it.
ReportPreviewHide = Hide preview

# Sends.
ReportSend = Send

# Closes the form.
ReportClose = Close

# While it goes.
ReportSending = Sending …

# While a local game's record is compressed in the background.
ReportPreparing = Preparing attachments …

# Received. `$id` is the report's id.
# Arguments: id
ReportSent = Thank you. Report { $id } was received.

# 503.
ReportsUnavailable = This gateway does not take reports right now.

# 401.
ReportSignInAgain = Your session has ended. Sign in again, then send the report.

# 413, or too large even without the picture.
ReportTooLarge = The report is too large. Leave out the window picture or the log and try again.

# 429.
ReportTooMany = Too many reports in a short time. Wait a little, then send again.

# No answer at all.
ReportUnreachable = The gateway could not be reached. Your report is still here.

# 502: the gateway took it and its feedback service did not.
ReportNotPassedOn = The gateway could not pass the report on. Your report is still here; try again later.

# Any other answer.
ReportFailed = The report could not be sent. Try again later.

# No session to send it with, and no address to send it to otherwise.
ReportNeedsSession = Sign in to a gateway to send a report. This client knows no other address to send it to.

# Signed in nowhere, the report goes straight to the address this build or
# the settings name for that (Baylee's own gateway in a release, else the
# feedback service). `$url` is its address.
# Arguments: url
ReportGoesDirect = You are not signed in, so this report goes straight to Baylee at { $url }, without an account.

# 503 from the report address itself.
ReportsDirectUnavailable = Reports straight from a client are not taken there right now. Sign in to a gateway to send it.

# No answer from the report address.
ReportDirectUnreachable = The report address could not be reached. Your report is still here.

# The box for a local game's record, ticked per report.
ReportRecordBox = Attach the whole record of this game

# Under it. `$kilobytes` is its size in kilobytes.
# Arguments: kilobytes
ReportRecordHint = Every move of the game this device hosted, starting with the shuffle ({ $kilobytes } KB). It shows every seat's cards, including hidden hands, libraries and face-down cards. It names nobody. You will be asked again for each report.

# The standing "never" for records.
ReportRecordNever = Never offer to attach a game's record

# The confirmation's heading.
ReportConfirmTitle = Send this report?

# Where it goes. `$url` is the address.
# Arguments: url
ReportConfirmTo = To: { $url }

# The words. `$count` is how many characters.
# Arguments: count
ReportConfirmText =
    Your text ({ $count } { $count ->
        [one] character
       *[other] characters
    }) and this build's version

# A ticked box, before its label.
# Arguments: label
ReportConfirmPart = { $label }

# The record. `$kilobytes` is its size in kilobytes.
# Arguments: kilobytes
ReportConfirmRecord = The full record of the game this device hosted ({ $kilobytes } KB) includes every player's cards, even hidden ones.

# The device id, on a direct report.
ReportConfirmDevice = A random ID links reports from this device. It contains no name, account or address.

# Sends after the confirmation.
ReportConfirmSend = Send now

# Back to the form.
ReportConfirmBack = Back

# The record was too large and stayed home.
ReportRecordLeftOut = The game's record was too large to attach and was left out.

# `seal` found a secret. `$secret` names which, never its value.
# Arguments: secret
ReportLeaked = Not sent: the report contains your { $secret }. Remove it and try again.

# The report was cut to fit.
ReportTrimmed = To fit the size limit, the window picture or older log lines were left out.

# The report's attachments, a disclosure.
ReportAttachments = Attachments

# Beside it: how many are ticked of how many this report has.
# Arguments: count, total
ReportAttachmentsCount = { $count } of { $total }

# Under the report's text: `$count` characters of `$max`, and how to name
# a card or a player (window B).
# Arguments: count, max
ReportSmallLine = { $count } / { $max } characters · # a card · @ a player

# Why the report's Send is off when no gateway or service is known: the
# route line above it says the rest.
ReportNowhere = Nowhere to send it

# The report's footer: shows the body as it goes.
ReportWhatIsSent = What is sent

# A `#` suggestion's zone: the seat's own hand.
ReportRefHand = Hand

# A `#` suggestion's zone.
ReportRefBattlefield = Battlefield

# A `#` suggestion's zone.
ReportRefStack = Stack

# A `#` suggestion's zone.
ReportRefGraveyard = Graveyard

# A `#` suggestion's zone.
ReportRefExile = Exile

# A `#` suggestion's zone.
ReportRefCommand = Command

# A `#` suggestion's zone: shown for the question being answered.
ReportRefShown = Shown

# A `#` suggestion's zone: a revealed library top.
ReportRefLibraryTop = Library top

# A suggestion's place: a card seen earlier in the game, named by the
# game log and no longer in sight (#14).
ReportRefLogged = Seen this game

# Whose a `#` suggestion is, when it is the reader's.
ReportRefYours = yours

# The confirmation: how many cards the text names, one.
# Arguments: count
ReportConfirmCardRefs =
    { $count ->
        [one] { $count } card reference
       *[other] { $count } card references
    }

# The confirmation: how many players the text names, one.
# Arguments: count
ReportConfirmPlayerNames =
    { $count ->
        [one] { $count } player name
       *[other] { $count } player names
    }

# Where a report goes, signed in: the gateway, by name or address.
# Arguments: gateway
ReportGoesGateway = Goes to { $gateway } with your session

# Visible on the form and its mandatory review before account-linked bugs are sent.
ReportAccountBug = Baylee links this bug report to your account. From 1 January 2027 at 00:00 CET, each new bug report counts once.
ReportAiAsk = Check with AI
# Arguments: provider
ReportAiConsent = Only on request, Central shares your description and a log excerpt with { $provider }. Omit personal data. The AI note is attached unless removed.
# Arguments: provider
ReportAiDraftConsent = Central sends only your description to { $provider }. Omit personal data. The AI note is attached unless removed.
ReportAiPending = Checking… You can send now without the result.
ReportAiFailed = AI check unavailable. You can still send.
ReportAiWarning = Possible rules misunderstanding · Unverified AI note attached. You can still send.
ReportAiAttached = AI assessment attached · Unverified
ReportAiRemove = Remove AI note

# Opens the report form.
ReportOpen = Report a problem

# Heading above the report kind selector.
ReportTopic = Category

# Heading above the text field.
ReportDescription = Description

# Opens the confirmation before a report is sent.
ReportReview = Review

# Try sending a failed report again.
ReportRetry = Retry

# Heading on the receipt after the service accepts the report.
ReportDelivered = Report sent

# Copies the identifier on the receipt.
ReportCopyId = Copy report ID

# The clipboard did not accept the requested text.
ReportCopyFailed = Could not copy to clipboard.

# Heading when delivery fails or the report is blocked.
ReportDeliveryFailed = Report not sent

# A draft survives closing the sheet during this session.
ReportSavedDraft = Your draft is kept for this session.
