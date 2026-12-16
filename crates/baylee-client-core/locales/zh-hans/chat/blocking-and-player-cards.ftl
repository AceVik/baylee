ConfirmBlockBody = { $name } 将无法再给你发消息、邀请你或请求成为好友，你也不会再看到其内容。你可以在“Chat 与隐私”中解除。
ConfirmLeaveGroupTitle = 离开“{ $name }”？
ConfirmLeaveGroupBody = 你将无法再阅读或发送“{ $name }”中的消息。只有新的邀请才能让你回来。
ConfirmDeleteGroupTitle = 删除“{ $name }”？
ConfirmDeleteGroupBody = “{ $name }”及其历史将对所有成员消失。此操作无法撤销。
ConfirmRemove = 移除
ConfirmLeave = 离开
ConfirmDelete = 删除
FilterTitle = { $tab } · 此标签显示的内容
KindGlobal = Lobby Chat
KindLog = 游戏日志
KindTable = 牌桌 Chat
KindTeam = 队伍 Chat
KindWhispers = 私聊
KindGroups = 群组
KindNotices = 通知
KindPresence = 好友上线/离线
KindTimestamps = 时间戳
FilterNote = 勾选某种类型的每个标签都会显示该类型的消息。标签名称和输入位置保持不变。
EmptyGlobal = 向 Lobby 中所有在线的人打个招呼！Lobby Chat 是公开的，且未加密。
EmptyGlobalGuest = 这里还没有消息。Lobby Chat 是公开的，且未加密。
EmptyTable = 还没有消息。你在此输入的内容会加密发送给此牌桌的玩家。
EmptyRoom = 打个招呼 – 在此入座的玩家会看到。
EmptyTeam = 还没有队伍对话。只有你的队伍能阅读此标签。
EmptyPrivate = 还没有私聊。输入 /w Name#tag，或点击 Chat 中的名称。
EmptyGroupNone = 你尚未加入任何群组。
EmptyGroup = 尚未有人在 { $group } 中发言。
EmptyAll = 目前很安静。
EmptyFiltered = 此标签未显示任何内容。点击 ⚙ 选择显示内容。
WriteWhisper = 私聊 { $player }…
TypeWhisper = 输入 /w Name#tag…
CopyButton = 复制
ReplyButton = 回复
AddFriendButton = 添加好友
GuestTag = 访客
GuestNamed = { $name }（访客）
GuestNoLobbyChat = 访客可以阅读 Lobby Chat，但不能发言
GuestNoContact = 不能添加访客或向其发消息
IgnoreButton = 忽略
ReportMessage = 举报消息
RetryButton = 重试
RemoveButton = 移除
GotIt = 知道了
MarkVerified = 标记为已验证
ClearVerified = 清除验证
EncryptionTitle = 端到端加密
SafetyWith = 与 { $player } 的安全号码
DevicesOf = { $player } 的设备：{ $devices }
NoKeysYet = 尚不知道对方的密钥：请先给对方发一次消息。
PrivacyTitle = Chat 与隐私
WhoMayWhisper = 谁可以私聊我
WhispersFriends = 仅好友
WhispersTables = 好友、同桌玩家和同一冒险世界的玩家
AcceptRequests = 接受好友请求
ShareTable = 向好友显示我所在的牌桌
KeepHistory = 在此设备保留聊天记录
HistoryOff = 关闭
HistoryDays =
    { $count ->
       *[other] { $count } 天
    }
SoundsLabel = 声音
SoundMention = 提及
SoundFriendOnline = 好友上线
ToastTextLabel = 在弹出通知中显示消息文本
YourDevices = 你的设备
ThisDevice = 此设备
ForgetDevice = 忘记此设备
ForgetConfirm = 移除此设备在本地和服务器上的聊天密钥及历史记录。再次点击确认。
BlockedPlayers = 已屏蔽的玩家
OnLabel = 开
OffLabel = 关
Members = 成员
YouMark = （你）
InvitedMark = （已邀请）
OwnerMark = 群主
InviteToWatch = 邀请观战
NotAtTable = 入座牌桌后可邀请好友
ChatOffline = Chat 正在重新连接…
RecentPlayers = 最近的玩家
StatusLabel = 状态：{ $status }
GroupInviteFrom = { $group } · 来自 { $player }
SectionPlaying = 游戏中
SectionAtTable = 在牌桌
SectionInLobby = 在 Lobby
UnreadMarker = 新建
PrivacyButton = Chat 与隐私…
NoticeUnread =
    { $count ->
       *[other] { $count } 条未读聊天消息
    }
NoticeFriendRequest = 来自 { $player } 的好友请求
CardYou = 这是你
CardFriend = 好友
CardFriendToday = 今天成为好友
CardFriendDays =
    { $count ->
       *[other] 已成为好友 { $count } 天
    }
CardFriendMonths =
    { $count ->
       *[other] 已成为好友 { $count } 个月
    }
CardFriendYears =
    { $count ->
       *[other] 已成为好友 { $count } 年
    }
CardAskedYou = 想与你成为好友
CardAsked = 已发送好友请求
CardBlocked = 已屏蔽
CardGuest = 访客 · 无法添加
CardPlayedToday = 今天一起玩过
CardPlayedDays =
    { $count ->
       *[other] { $count } 天前一起玩过
    }
CardOwnGames =
    { $count ->
       *[other] { $count } 场 · 赢得 { $wins } 场
    }
CardNoGames = 尚未一起玩过
