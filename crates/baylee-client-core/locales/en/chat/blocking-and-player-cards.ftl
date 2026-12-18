# What blocking does.
# Arguments: name
ConfirmBlockBody = { $name } can no longer write to you, invite you or ask to be your friend, and you see nothing more of them. You can lift it under Chat & privacy.

# Asked before leaving a group.
# Arguments: name
ConfirmLeaveGroupTitle = Leave “{ $name }”?

# What leaving a group does.
# Arguments: name
ConfirmLeaveGroupBody = You no longer read or write in “{ $name }”. Only a new invitation brings you back.

# Asked before deleting a group.
# Arguments: name
ConfirmDeleteGroupTitle = Delete “{ $name }”?

# What deleting a group does.
# Arguments: name
ConfirmDeleteGroupBody = “{ $name }” disappears for every member, with its history. This cannot be undone.

# The button that removes a friend after asking.
ConfirmRemove = Remove

# The button that leaves a group after asking.
ConfirmLeave = Leave

# The button that deletes a group after asking.
ConfirmDelete = Delete

# The filter dialog's title.
# Arguments: tab
FilterTitle = { $tab } · what this tab shows

# A filter kind.
KindGlobal = Lobby chat

# A filter kind.
KindLog = Game log

# A filter kind.
KindTable = Table chat

# A filter kind.
KindTeam = Team chat

# A filter kind.
KindWhispers = Whispers

# A filter kind.
KindGroups = Groups

# A filter kind.
KindNotices = Notices

# A filter kind.
KindPresence = Friends online/offline

# A filter option.
KindTimestamps = Timestamps

# Under the filter dialog's boxes.
FilterNote = A line is shown on every tab that ticks its kind. The tab's name and where you write stay.

# The Global Lobby tab, empty.
EmptyGlobal = Say hello to everyone online in the lobby! The lobby chat is public and not encrypted.

# The same, to a guest, who reads there and does not write.
EmptyGlobalGuest = Nothing here yet. The lobby chat is public and not encrypted.

# The Table tab, empty, in a game.
EmptyTable = Nothing said yet. What you write here goes to the players at this table, encrypted.

# The Table tab, empty, in a waiting room.
EmptyRoom = Say hello — the players who sit down here will read it.

# The Team tab, empty.
EmptyTeam = No team talk yet. Only your team reads this tab.

# The Private tab, empty.
EmptyPrivate = No whispers yet. Type /w Name#tag, or click a name in the chat.

# The Group tab with no group.
EmptyGroupNone = You're in no group yet.

# The Group tab, empty.
# Arguments: group
EmptyGroup = Nobody has written in { $group } yet.

# The All tab, empty.
EmptyAll = Quiet so far.

# A tab whose filter admits nothing.
EmptyFiltered = This tab shows nothing. ⚙ picks what it shows.

# The placeholder for a whisper.
# Arguments: player
WriteWhisper = Whisper { $player }…

# The placeholder with no whisper partner.
TypeWhisper = Type /w Name#tag…

# Copy a line.
CopyButton = Copy

# Answer a whisper.
ReplyButton = Reply

# Add someone as a friend.
AddFriendButton = Add friend

# The small mark beside a guest, wherever another player is named.
GuestTag = Guest

# A guest's name with that mark, in a line of words.
# Arguments: name
GuestNamed = { $name } (guest)

# In place of the lobby chat's box, for a guest: it reads there and does not write.
GuestNoLobbyChat = Guests can read the lobby chat but not write in it

# Why a guest offers neither: said in their place, and over the mark.
GuestNoContact = Guests cannot be added or messaged

# Hide someone's lines.
IgnoreButton = Ignore

# Report a message.
ReportMessage = Report message

# Send a failed line again.
RetryButton = Retry

# Remove a failed line or a device.
RemoveButton = Remove

# Close the encryption notice.
GotIt = Got it

# Mark a safety number verified.
MarkVerified = Mark as verified

# Drop the verified mark.
ClearVerified = Clear verification

# The encryption sheet's title.
EncryptionTitle = End-to-end encrypted

# The safety number's heading.
# Arguments: player
SafetyWith = Safety number with { $player }

# A contact's devices.
# Arguments: player, devices
DevicesOf = { $player }'s devices: { $devices }

# A safety number not known yet.
NoKeysYet = Their keys aren't known yet: write to them once.

# Settings → Chat & privacy.
PrivacyTitle = Chat & privacy

# A setting.
WhoMayWhisper = Who may whisper me

# A setting's value.
WhispersFriends = Friends only

# A setting's value.
WhispersTables = Friends, my table and my Adventure realm

# A setting.
AcceptRequests = Accept friend requests

# A setting.
ShareTable = Show friends which table I'm at

# A setting.
KeepHistory = Keep chat history on this device

# History off.
HistoryOff = Off

# History kept.
# Arguments: count
HistoryDays =
    { $count ->
        [one] { $count } day
       *[other] { $count } days
    }

# A setting.
SoundsLabel = Sounds

# A sound.
SoundMention = Mentions

# A sound.
SoundFriendOnline = A friend comes online

# A setting.
ToastTextLabel = Show message text in toasts

# A settings list.
YourDevices = Your devices

# A settings list's mark.
ThisDevice = This device

# Remove this device from the chat.
ForgetDevice = Forget this device

# Confirm forgetting this device.
ForgetConfirm = Removes this device's chat keys and history here and on the server. Press again to confirm.

# A settings list.
BlockedPlayers = Blocked players

# A switch that is on.
OnLabel = On

# A switch that is off.
OffLabel = Off

# A group's members.
Members = Members

# Marks this player in a list.
YouMark = (you)

# Marks an invited player.
InvitedMark = (invited)

# Marks the group's owner.
OwnerMark = owner

# Invite a friend to watch this table.
InviteToWatch = Invite to watch

# Invites need a table.
NotAtTable = Sit at a table to invite friends

# The chat's link is down.
ChatOffline = Chat is reconnecting…

# The drawer's recent players.
RecentPlayers = Recent players

# The drawer's status menu.
# Arguments: status
StatusLabel = Status: { $status }

# A group invite in the drawer.
# Arguments: group, player
GroupInviteFrom = { $group } · from { $player }

# Online friends at a running table.
SectionPlaying = Playing

# Online friends seated at a waiting table.
SectionAtTable = At a table

# Online friends in the lobby or elsewhere.
SectionInLobby = In the lobby

# The divider above the first line that was unread when a tab opened.
UnreadMarker = New

# The drawer's door to the settings.
PrivacyButton = Chat & privacy…

# The lobby header's notice for unread chat messages.
# Arguments: count
NoticeUnread =
    { $count ->
        [one] { $count } unread chat message
       *[other] { $count } unread chat messages
    }

# The lobby header's notice for a friend request.
# Arguments: player
NoticeFriendRequest = Friend request from { $player }

# The card that opens over a person's name: the account's own.
CardYou = This is you

# The same card: a friend whose date the account was not told.
CardFriend = Friends

# The same card: a friend since today.
CardFriendToday = Friends since today

# Arguments: count
CardFriendDays =
    { $count ->
        [one] Friends for { $count } day
       *[other] Friends for { $count } days
    }

# Arguments: count
CardFriendMonths =
    { $count ->
        [one] Friends for { $count } month
       *[other] Friends for { $count } months
    }

# Arguments: count
CardFriendYears =
    { $count ->
        [one] Friends for { $count } year
       *[other] Friends for { $count } years
    }

# They asked to be this account's friend.
CardAskedYou = Wants to be your friend

# This account asked them.
CardAsked = Friend request sent

# Blocked by this account.
CardBlocked = Blocked

# A guest has no account.
CardGuest = Guest · cannot be added

# This account sat at a table with them today.
CardPlayedToday = Played together today

# Arguments: count
CardPlayedDays =
    { $count ->
        [one] Played together { $count } day ago
       *[other] Played together { $count } days ago
    }

# The account's own card: what its decks have played on this device.
# Arguments: wins, count
CardOwnGames =
    { $count ->
        [one] { $count } game · { $wins } won
       *[other] { $count } games · { $wins } won
    }

# The same line before any game was played.
CardNoGames = No games played yet
