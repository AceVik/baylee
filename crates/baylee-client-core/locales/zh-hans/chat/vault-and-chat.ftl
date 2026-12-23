VaultTitle = 本地加密保险库
VaultExplain = 你的 Account 密码可解锁本地聊天密钥。重置密码后，请使用之前的保险库密码。新密码保护相同的密钥。请在最后一个字段中再次输入。创建保险库会添加一个新聊天设备。访客和浏览器标签页仅在内存中保存密钥。
VaultOpen = 解锁 Chat
VaultPassword = 保险库密码
VaultPasswordAgain = 再次输入新保险库密码
VaultPasswordMismatch = 两次输入的新保险库密码不同。
VaultNewPassword = 新保险库密码（可选）
VaultUnlock = 解锁 / 更改保险库密码
VaultCreate = 创建新的加密保险库
VaultConfirmCreate = 确认：创建新的聊天设备
VaultLater = 不使用 Chat 继续 · Esc
VaultWorking = 正在解锁…你可以在完成期间继续游戏。
VaultWrongPassword = 无法解锁：原密码错误或保险库已损坏。没有替换任何内容。
VaultMissing = 未找到加密保险库。你可以创建新的保险库。
VaultBusy = 另一个保险库操作或 Baylee 进程仍在使用保险库。
VaultExists = 已存在保险库或聊天数据。解锁会保留现有密钥。
VaultFailed = 无法安全读取或保存保险库。现有数据已保留。
MessageDropped = 一条消息未通过检查，已丢弃
UnknownDevice = 来自 { $player } 的一条消息来自无法验证的设备，已丢弃
MisaddressedDropped = 一条不属于此对话的消息已丢弃
DeviceAdded = { $player } 添加了一个设备（{ $device } · { $date }）
DeviceRemoved = { $player } 移除了一个设备
VerifyAgain = { $player } 的设备已更改 · 请重新验证
VerifyToSend = 你的消息正在等待你验证 { $player } 的设备 · 打开锁
VerifyToRead = { $player } 从你尚未验证的设备发送了消息 · 打开锁以阅读
OwnDeviceAdded = 你的 Account 添加了新设备：{ $device } · { $date }。不是你操作的？请在“设置 → Chat 与隐私 → 你的设备”中移除；Gateway 管理员可以重置你的密码。
RosterMismatch = 服务器列出了一位不在此牌桌的人员；你的消息未发送给该人员
NoChatHere = { $player } 在此服务器没有 Chat，将看不到你的牌桌消息
NoChatYet = { $player } 尚未设置 Chat · 你的消息将等待其设置完成
SendFailed = 未发送
SendNotAllowed = 你无法在此对话中发言
SendTooLarge = 消息过长
SendRecipientFull = 对方等待接收的消息过多；请稍后重试
SendStale = 你的电脑时钟不准确，因此消息被拒绝
ChatOff = 此服务器没有 Chat
SendRefused = 服务器拒绝了消息
UnknownCommand = 未知命令 /{ $command } – /help 列出所有命令
MissingName = /{ $command } 需要名称
MissingText = /{ $command } 需要消息
NoTable = 你没有在牌桌入座
NoTeam = 此牌桌没有队伍
NoGroup = 没有可发言的群组
NoGroupNumber = 你没有编号为 { $number } 的群组
NoReply = 尚未有人私聊你
NoSuchPlayer = 好友、最近的私聊和此牌桌中没有名为“{ $name }”的人
AmbiguousName = “{ $name }”可能是：{ $candidates }
GuestsCannot = 访客没有好友列表或群组
PrivateCard = 你无权分享该牌的身份
OwnCardHint = 你正在指明一张只有你能看到的牌
MemberJoined = { $player } 加入了群组（服务器通知）
MemberLeft = { $player } 离开了群组（服务器通知）
GroupRenamed = 群组现名为 { $group }（服务器通知）
OwnerNow = { $player } 现在是群主（服务器通知）
Invited = 已邀请 { $player }
InviteDeclined = { $player } 已拒绝
WhoLine =
    { $count ->
       *[other] { $player } · { $count } 个设备
    }
WhoNobody = 此对话中没有其他人
Cleared = 此设备上的历史记录已清除
Muted = 此对话已静音
Unmuted = 此对话已取消静音
Ignoring = 正在此设备隐藏 { $player } 的消息
NotIgnoring = 再次显示 { $player } 的消息
NickSet = 此设备上 { $player } 现在显示为 { $nick }
NickCleared = { $player } 再次显示为原名
HiddenLines = { $count } 条隐藏消息
HiddenLine = 1 条隐藏消息
EncryptedTo =
    已加密发送给 { $count } 位{ $count ->
       *[other] 玩家
    }（{ $devices } 个{ $devices ->
       *[other] 设备
    }）
NoteOneDevice = 1 个设备
NoteDevices = { $count } 个设备
NoteOnePerson = 1 人
NotePeople = { $count } 人
EncryptedWith =
    端到端加密 · { $player }（{ $count } 个{ $count ->
       *[other] 设备
    }）
NoticeBody =
    消息端到端加密发送给列出的收件人设备。请通过可信渠道比较安全号码：Gateway 提供首次联系密钥以及群组和牌桌成员信息，因此恶意运营者可能虚报收件人。仅验证对方密钥不能验证群组成员。服务器在送达前最多保留加密消息 { $count } { $count ->
       *[other] 天
    }，并可看到通信双方、群组名称和在线状态。举报会将该消息发送给版主。任何能使用你已解锁设备的人都可以阅读其聊天记录。
KeysInPasswordVault = 你的密钥在本地加密。Account 密码可解锁保险库；重置密码无法恢复保险库。在更改保险库密码之前，请保留原密码。
KeysInCentralVault = 你的聊天密钥在 Baylee Account 中加密。一个 Account 会话使用共享聊天身份；登录会恢复其加密存档和待送达消息。
CentralDeviceSignOut = 使用 Account 退出登录以断开此安装。共享聊天身份仍可在下一台设备上使用。
ArchivePending = Chat 备份等待中 · 请保持此设备在线
ArchiveFailed = Chat 备份失败 · 最新更改可能仅存在于此设备
ArchiveSaved = 此设备的 Chat 已备份
KeysInMemory = 你的密钥仅保存在内存中，Baylee 关闭时会丢失。
SafetyCompare = 当面或通过语音与 { $player } 比较这些号码。如果一致，请标记为已验证。
SafetyVerified = 已验证
SafetyNotVerified = 未验证
ToastFriendRequest = { $player } 想成为好友
ToastFriendAccepted = { $player } 接受了你的好友请求
ToastJoinInvite = { $player } 邀请你加入 { $table }
ToastWatchInvite = { $player } 邀请你观看 { $table }

# An invite to a booster draft that waits for players.
# Arguments: player, table
ToastDraftInvite = { $player } 邀请你参加补充包轮抽：{ $table }
ToastGroupInvite = { $player } 邀请你加入群组 { $group }
ToastGroupInvited = 你受邀加入群组 { $group }
ToastReported = 已举报。谢谢。
ToastWhisper = { $player } 私聊：{ $message }
ToastWhisperQuiet = { $player } 私聊了你
ToastMention = { $player } 提及了你
ToastGroupLine = { $player } 在 { $group } 中发言
ToastOnline = { $player } 已上线
ToastTooManyDevices = 此 Account 的聊天设备已达上限；请在“设置 → Chat 与隐私”中移除一个
ToastRegisterFailed = 无法在此设备启动 Chat
ToastDeviceRemoved = 此设备已从你的 Chat 中移除；其历史记录已删除
ToastRefused = 服务器拒绝了该操作
ToastNoSuchPlayer = 没有玩家 { $handle }
