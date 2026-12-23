VaultTitle = 加密本機保險庫
VaultExplain = 你的 Account 密碼會解鎖本機 Chat 金鑰。重設密碼後，請使用原本的保險庫密碼。新密碼會保護相同的金鑰。請在最後欄位再次輸入。建立保險庫會新增 Chat 裝置。訪客和瀏覽器分頁只將金鑰保留在記憶體中。
VaultOpen = 解鎖 Chat
VaultPassword = 保險庫密碼
VaultPasswordAgain = 再次輸入新保險庫密碼
VaultPasswordMismatch = 兩次輸入的新保險庫密碼不同。
VaultNewPassword = 新保險庫密碼（選填）
VaultUnlock = 解鎖 / 更改保險庫密碼
VaultCreate = 建立新的加密保險庫
VaultConfirmCreate = 確認：建立新的 Chat 裝置
VaultLater = 不使用 Chat 繼續 · Esc
VaultWorking = 解鎖中…你可以在完成前繼續遊玩。
VaultWrongPassword = 無法解鎖：原密碼錯誤或保險庫損毀。沒有取代任何資料。
VaultMissing = 找不到加密保險庫。你可以建立新的保險庫。
VaultBusy = 另一項保險庫操作或 Baylee 程序仍在使用保險庫。
VaultExists = 保險庫或 Chat 資料已存在。解鎖會保留現有金鑰。
VaultFailed = 無法安全讀取或儲存保險庫。現有資料已保留。
MessageDropped = 一則訊息未通過檢查，已捨棄
UnknownDevice = 來自 { $player } 的一則訊息來自無法驗證的裝置，已捨棄
MisaddressedDropped = 一則不屬於此對話的訊息已捨棄
DeviceAdded = { $player } 新增了一台裝置（{ $device } · { $date }）
DeviceRemoved = { $player } 移除了一台裝置
VerifyAgain = { $player } 的裝置已變更 · 請重新驗證
VerifyToSend = 你的訊息會等到你驗證 { $player } 的裝置後才傳送 · 開啟鎖頭
VerifyToRead = { $player } 從你尚未驗證的裝置傳訊 · 開啟鎖頭以閱讀
OwnDeviceAdded = 你的 Account 新增了一台裝置：{ $device } · { $date }。不是你嗎？請至「設定 → Chat 與隱私 → 你的裝置」移除；Gateway 管理員可以重設你的密碼。
RosterMismatch = Server 列出了一位不在此牌桌的人；你的訊息未傳送給對方
NoChatHere = { $player } 在此 Server 沒有 Chat，將看不到你的牌桌訊息
NoChatYet = { $player } 尚未設定 Chat · 你的訊息會等到對方設定完成
SendFailed = 未傳送
SendNotAllowed = 你無法在此對話發言
SendTooLarge = 訊息太長
SendRecipientFull = 對方有太多待收訊息；請稍後重試
SendStale = 你的電腦時鐘不正確，因此訊息被拒絕
ChatOff = 此 Server 沒有 Chat
SendRefused = Server 拒絕了訊息
UnknownCommand = 未知指令 /{ $command } – /help 列出所有指令
MissingName = /{ $command } 需要名稱
MissingText = /{ $command } 需要訊息
NoTable = 你尚未在牌桌入座
NoTeam = 此牌桌沒有隊伍
NoGroup = 沒有可發言的群組
NoGroupNumber = 你沒有編號 { $number } 的群組
NoReply = 尚無人私訊你
NoSuchPlayer = 好友、最近的私訊或此牌桌中沒有人叫「{ $name }」
AmbiguousName = 「{ $name }」可能是：{ $candidates }
GuestsCannot = 訪客沒有好友清單或群組
PrivateCard = 你無權分享該牌的身分
OwnCardHint = 你正在指定只有你能看到的牌
MemberJoined = { $player } 加入了群組（Server 通知）
MemberLeft = { $player } 離開了群組（Server 通知）
GroupRenamed = 群組現在名為 { $group }（Server 通知）
OwnerNow = { $player } 現在是群組擁有者（Server 通知）
Invited = 已邀請 { $player }
InviteDeclined = { $player } 已拒絕
WhoLine =
    { $count ->
       *[other] { $player } · { $count } 台裝置
    }
WhoNobody = 此對話中沒有其他人
Cleared = 已清除此裝置上的歷史紀錄
Muted = 此對話已靜音
Unmuted = 此對話已取消靜音
Ignoring = 已在此裝置隱藏 { $player } 的訊息
NotIgnoring = 已再次顯示 { $player } 的訊息
NickSet = 此裝置現在將 { $player } 顯示為 { $nick }
NickCleared = 已再次顯示 { $player } 的原名稱
HiddenLines = { $count } 則隱藏訊息
HiddenLine = 1 則隱藏訊息
EncryptedTo =
    已加密傳送給 { $count } { $count ->
       *[other] 位玩家
    }（{ $devices } { $devices ->
       *[other] 台裝置
    }）
NoteOneDevice = 1 台裝置
NoteDevices = { $count } 台裝置
NoteOnePerson = 1 人
NotePeople = { $count } 人
EncryptedWith =
    端對端加密 · { $player }（{ $count } { $count ->
       *[other] 台裝置
    }）
NoticeBody =
    訊息以端對端加密方式傳送給列出的接收者裝置。請透過可信管道比對安全號碼：Gateway 提供首次聯絡金鑰和群組／牌桌成員資訊，因此惡意營運者可能虛報接收者。僅驗證對方金鑰並不能驗證群組成員。Server 在送達前最多保留加密訊息 { $count } { $count ->
       *[other] 天
    }，並能看到誰向誰傳訊、群組名稱和線上狀態。檢舉會將該訊息傳送給管理員。任何能使用你已解鎖裝置的人都能閱讀其 Chat 歷史。
KeysInPasswordVault = 你的金鑰在本機加密。Account 密碼可解鎖保險庫；重設密碼無法還原它。請保留原密碼，直到你也更改了保險庫密碼。
KeysInCentralVault = 你的 Chat 金鑰加密儲存在 Baylee Account 中。一個 Account 工作階段使用共用 Chat 身分；登入會還原其加密封存與待送訊息。
CentralDeviceSignOut = 使用 Account 登出以中斷此安裝的連線。共用 Chat 身分在你的下一台裝置上仍可使用。
ArchivePending = Chat 備份待處理 · 請保持此裝置連線
ArchiveFailed = Chat 備份失敗 · 最新變更可能只存在於此裝置
ArchiveSaved = 此裝置的 Chat 已備份
KeysInMemory = 你的金鑰只保留在記憶體中，Baylee 關閉時會遺失。
SafetyCompare = 當面或透過語音與 { $player } 比對這些號碼。若相符，請標記為已驗證。
SafetyVerified = 已驗證
SafetyNotVerified = 未驗證
ToastFriendRequest = { $player } 想和你成為好友
ToastFriendAccepted = { $player } 接受了你的好友請求
ToastJoinInvite = { $player } 邀請你加入 { $table }
ToastWatchInvite = { $player } 邀請你觀看 { $table }

# An invite to a booster draft that waits for players.
# Arguments: player, table
ToastDraftInvite = { $player } 邀請你參加補充包輪抽：{ $table }
ToastGroupInvite = { $player } 邀請你加入群組 { $group }
ToastGroupInvited = 你受邀加入群組 { $group }
ToastReported = 已檢舉。謝謝。
ToastWhisper = { $player } 私訊：{ $message }
ToastWhisperQuiet = { $player } 私訊了你
ToastMention = { $player } 提及了你
ToastGroupLine = { $player } 在 { $group } 中發言
ToastOnline = { $player } 已上線
ToastTooManyDevices = 此 Account 的 Chat 裝置已達上限；請在「設定 → Chat 與隱私」移除一台
ToastRegisterFailed = 此裝置無法啟動 Chat
ToastDeviceRemoved = 此裝置已從你的 Chat 移除；其歷史紀錄已刪除
ToastRefused = Server 拒絕了該操作
ToastNoSuchPlayer = 沒有玩家 { $handle }
