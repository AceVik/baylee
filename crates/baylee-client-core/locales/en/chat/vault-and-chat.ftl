### One thing the chat says.

# Local encrypted vault.
VaultTitle = Encrypted local vault

# Local encrypted vault.
VaultExplain = Your account password unlocks local chat keys. After a password reset, use your previous vault password. A new password protects the same keys. Repeat it in the last field. Creating a vault adds a new chat device. Guests and browser tabs keep keys in memory only.

# Local encrypted vault.
VaultOpen = Unlock chat

# Local encrypted vault.
VaultPassword = Vault password

# Repeated new wrapping password prevents accidental lockout.
VaultPasswordAgain = Repeat new vault password

# Two copies of the new password differ.
VaultPasswordMismatch = The two new vault passwords differ.

# Local encrypted vault.
VaultNewPassword = New vault password (optional)

# Local encrypted vault.
VaultUnlock = Unlock / change vault password

# Local encrypted vault.
VaultCreate = Create new encrypted vault

# Local encrypted vault.
VaultConfirmCreate = Confirm: create a new chat device

# Local encrypted vault.
VaultLater = Continue without chat · Esc

# Local encrypted vault.
VaultWorking = Unlocking… You can continue playing while this finishes.

# Local encrypted vault.
VaultWrongPassword = Cannot unlock: wrong original password or damaged vault. Nothing was replaced.

# Local encrypted vault.
VaultMissing = No encrypted vault found. You can create a new vault.

# Local encrypted vault.
VaultBusy = Another vault operation or Baylee process is still using the vault.

# Local encrypted vault.
VaultExists = A vault or chat data already exists. Unlocking preserves the existing keys.

# Local encrypted vault.
VaultFailed = The vault could not be safely read or saved. Existing data was preserved.

# A line that failed its signature, wrap or body check.
MessageDropped = A message failed its check and was dropped

# A line from a device this client couldn't find.
# Arguments: player
UnknownDevice = A message from { $player } came from a device that couldn't be checked and was dropped

# A line addressed somewhere it doesn't belong.
MisaddressedDropped = A message that didn't belong in this conversation was dropped

# A contact added a device.
# Arguments: player, device, date
DeviceAdded = { $player } added a device ({ $device } · { $date })

# A contact removed a device.
# Arguments: player
DeviceRemoved = { $player } removed a device

# A verified contact's devices changed.
# Arguments: player
VerifyAgain = { $player }'s devices changed · Verify again

# A send held until the player verifies someone's devices (the lock beside the conversation).
# Arguments: player
VerifyToSend = Your message waits until you verify { $player }'s devices · open the lock

# A message held until the player verifies its sender's devices.
# Arguments: player
VerifyToRead = { $player } wrote from devices you haven't verified yet · open the lock to read it

# This account gained a device.
# Arguments: device, date
OwnDeviceAdded = A new device was added to your account: { $device } · { $date }. Not you? Remove it under Settings → Chat & privacy → Your devices; the gateway's admin can reset your password.

# The gateway listed someone the table doesn't show.
RosterMismatch = The server listed someone who isn't at this table; your message wasn't sent to them

# A table member with no chat device here: left out of table messages.
# Arguments: player
NoChatHere = { $player } has no chat on this server and won't see your table messages

# A direct message or group to someone with no chat at all: it waits for their first device.
# Arguments: player
NoChatYet = { $player } hasn't set up chat yet · your message waits until they do

# A send that failed for good.
SendFailed = Not sent

# A send refused: not a member, or not allowed.
SendNotAllowed = You can't write to this conversation

# A send refused: too long.
SendTooLarge = That message is too long

# A send refused: the recipient holds too many messages.
SendRecipientFull = They have too many messages waiting; try again later

# A send refused: this computer's clock is off.
SendStale = Your computer's clock is off, so the message was refused

# A send refused: the gateway has no chat.
ChatOff = This server has no chat

# A send refused for a reason this build doesn't know.
SendRefused = The server refused the message

# An unknown command.
# Arguments: command
UnknownCommand = Unknown command /{ $command } — /help lists them

# A command that needs a name.
# Arguments: command
MissingName = /{ $command } needs a name

# A command that needs a message.
# Arguments: command
MissingText = /{ $command } needs a message

# /t away from a table.
NoTable = You aren't seated at a table

# /team at a table without teams.
NoTeam = This table has no teams

# /g with no group.
NoGroup = There is no group to write to

# /1–/9 past the groups there are.
# Arguments: number
NoGroupNumber = You have no group number { $number }

# /r before anyone whispered.
NoReply = Nobody has whispered you yet

# A name that matches nobody.
# Arguments: name
NoSuchPlayer = Nobody called “{ $name }” among your friends, recent whispers or this table

# A name that matches several people.
# Arguments: name, candidates
AmbiguousName = “{ $name }” could be: { $candidates }

# A guest tried something only registered players have.
GuestsCannot = Guests have no friends list or groups

# Right-clicking a card whose identity isn't the player's to share.
PrivateCard = That card's identity isn't yours to share

# Right-clicking a card only this player can see.
OwnCardHint = You're naming a card only you can see

# The divider a rematch room begins with.

# The gateway: someone joined the group.
# Arguments: player
MemberJoined = { $player } joined the group (server notice)

# The gateway: someone left the group.
# Arguments: player
MemberLeft = { $player } left the group (server notice)

# The gateway: the group was renamed.
# Arguments: group
GroupRenamed = The group is now called { $group } (server notice)

# The gateway: the group has a new owner.
# Arguments: player
OwnerNow = { $player } owns the group now (server notice)

# A table invite was sent.
# Arguments: player
Invited = Invited { $player }

# A table invite was declined.
# Arguments: player
InviteDeclined = { $player } declined

# `/who`: one member.
# Arguments: player, count
WhoLine =
    { $count ->
        [one] { $player } · { $count } device
       *[other] { $player } · { $count } devices
    }

# `/who` in a conversation with no member list.
WhoNobody = Nobody else is in this conversation

# `/clear` done.
Cleared = History cleared on this device

# `/mute` done.
Muted = This conversation is muted

# `/unmute` done.
Unmuted = This conversation is no longer muted

# `/ignore` done.
# Arguments: player
Ignoring = Hiding { $player }'s lines on this device

# `/unignore` done.
# Arguments: player
NotIgnoring = Showing { $player }'s lines again

# `/nick` set.
# Arguments: player, nick
NickSet = { $player } is now shown as { $nick } on this device

# `/nick` cleared.
# Arguments: player
NickCleared = { $player } is shown by their own name again

# Several hidden lines from ignored players.
# Arguments: count
HiddenLines = { $count } hidden messages

# One hidden line from an ignored player.
HiddenLine = 1 hidden message

# The encryption line under a conversation.
# Arguments: count, devices
EncryptedTo =
    Encrypted to { $count } { $count ->
        [one] player
       *[other] players
    } ({ $devices } { $devices ->
        [one] device
       *[other] devices
    })

# The encryption line's count of devices: one.
NoteOneDevice = 1 device

# The encryption line's count of devices.
# Arguments: count
NoteDevices = { $count } devices

# The encryption line's count of people: one.
NoteOnePerson = 1 person

# The encryption line's count of people.
# Arguments: count
NotePeople = { $count } people

# A whisper's lock hover.
# Arguments: player, count
EncryptedWith =
    End-to-end encrypted · { $player } ({ $count } { $count ->
        [one] device
       *[other] devices
    })

# The notice's first part (§11.8).
# Arguments: count
NoticeBody =
    Messages are end-to-end encrypted to the listed recipient devices. Compare safety numbers through a trusted channel: the gateway supplies first-contact keys and group/table membership, so a malicious operator can misrepresent recipients. Verified peer keys alone do not verify group membership. The server keeps encrypted messages for up to { $count } { $count ->
        [one] day
       *[other] days
    } until delivery and sees who writes to whom, group names and online status. Reporting sends that message to moderators. Anyone who can use your unlocked device can read its chat history.

# Password-wrapped random local encryption key.
KeysInPasswordVault = Your keys are encrypted locally. Your account password unlocks the vault; a password reset cannot recover it. Keep your original password until you have changed the vault password too.

# Account-encrypted central archive.
KeysInCentralVault = Your chat keys are encrypted in your Baylee account. One account session uses the shared chat identity; signing in restores its encrypted archive and pending deliveries.

# Local sign-out must not revoke an account-wide chat identity.
CentralDeviceSignOut = Use account sign-out to disconnect this installation. The shared chat identity stays available on your next device.

# Local changes still await the encrypted Central backup.
ArchivePending = Chat backup pending · keep this device online

# A failed backup must never be shown as synchronized.
ArchiveFailed = Chat backup failed · latest changes may exist only on this device

# Every completed local write is in an acknowledged Central manifest.
ArchiveSaved = This device's chat is backed up

# Where the keys are: memory.
KeysInMemory = Your keys are kept in memory only and are lost when Baylee closes.

# The safety number's instructions.
# Arguments: player
SafetyCompare = Compare these numbers with { $player }, in person or by voice. If they match, mark as verified.

# The safety number's state: verified.
SafetyVerified = Verified

# The safety number's state: not verified.
SafetyNotVerified = Not verified

# A friend request arrived.
# Arguments: player
ToastFriendRequest = { $player } wants to be friends

# A friend request was accepted.
# Arguments: player
ToastFriendAccepted = { $player } accepted your friend request

# An invite to join a table.
# Arguments: player, table
ToastJoinInvite = { $player } invites you to { $table }

# An invite to watch a table.
# Arguments: player, table
ToastWatchInvite = { $player } invites you to watch { $table }

# An invite to a booster draft that waits for players.
# Arguments: player, table
ToastDraftInvite = { $player } invites you to a booster draft: { $table }

# A group invite.
# Arguments: player, group
ToastGroupInvite = { $player } invites you to the group { $group }

# A group invite whose inviter the event doesn't name.
# Arguments: group
ToastGroupInvited = You're invited to the group { $group }

# A report was sent.
ToastReported = Reported. Thank you.

# A whisper arrived (with text).
# Arguments: player, message
ToastWhisper = { $player } whispers: { $message }

# A whisper arrived (toasts without text).
# Arguments: player
ToastWhisperQuiet = { $player } whispered you

# A mention arrived.
# Arguments: player
ToastMention = { $player } mentioned you

# A line arrived in a group (toast, the group chat is not open).
# Arguments: player, group
ToastGroupLine = { $player } wrote in { $group }

# A friend came online.
# Arguments: player
ToastOnline = { $player } is online

# This account has as many devices as it may.
ToastTooManyDevices = This account already has the most chat devices it may; remove one in Settings → Chat & privacy

# The device couldn't be registered.
ToastRegisterFailed = Chat couldn't start on this device

# This device was removed from the account.
ToastDeviceRemoved = This device was removed from your chat; its history was deleted

# The server refused the request the player made.
ToastRefused = The server refused that

# The player was not found.
# Arguments: handle
ToastNoSuchPlayer = There is no player { $handle }
