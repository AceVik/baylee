VaultTitle = 暗号化されたローカル保管庫
VaultExplain = アカウントのパスワードでローカルのチャット鍵を解除します。パスワードをリセットした後は以前の保管庫パスワードを使ってください。新しいパスワードで同じ鍵を保護できます。最後の欄に再入力してください。保管庫を作成すると新しいチャット端末が追加されます。ゲストとブラウザータブは鍵をメモリーにのみ保持します。
VaultOpen = チャットのロックを解除
VaultPassword = 保管庫のパスワード
VaultPasswordAgain = 新しい保管庫パスワードを再入力
VaultPasswordMismatch = 新しい保管庫パスワードが一致しません。
VaultNewPassword = 新しい保管庫パスワード（任意）
VaultUnlock = 保管庫のロック解除 / パスワード変更
VaultCreate = 新しい暗号化保管庫を作成
VaultConfirmCreate = 確認：新しいチャット端末を作成
VaultLater = チャットなしで続行 · Esc
VaultWorking = ロック解除中…完了するまでプレイを続けられます。
VaultWrongPassword = ロックを解除できません。元のパスワードが違うか、保管庫が破損しています。何も置き換えていません。
VaultMissing = 暗号化保管庫が見つかりません。新しい保管庫を作成できます。
VaultBusy = 別の保管庫操作またはBayleeプロセスがまだ保管庫を使用しています。
VaultExists = 保管庫またはチャットデータがすでに存在します。ロックを解除すると既存の鍵が保持されます。
VaultFailed = 保管庫を安全に読み込みまたは保存できませんでした。既存のデータは保持されました。
MessageDropped = 検証に失敗したメッセージを破棄しました
UnknownDevice = { $player }からのメッセージは検証できない端末から届いたため破棄しました
MisaddressedDropped = この会話に属さないメッセージを破棄しました
DeviceAdded = { $player }が端末を追加しました（{ $device } · { $date }）
DeviceRemoved = { $player }が端末を削除しました
VerifyAgain = { $player }の端末が変更されました · 再度検証してください
VerifyToSend = { $player }の端末を検証するまでメッセージは保留されます · 鍵を開いてください
VerifyToRead = { $player }が未検証の端末から送信しました · 鍵を開いて読んでください
OwnDeviceAdded = アカウントに新しい端末が追加されました：{ $device } · { $date }。心当たりがない場合は「設定 → チャットとプライバシー → あなたの端末」で削除してください。Gatewayの管理者はパスワードをリセットできます。
RosterMismatch = サーバーがこの卓にいない人を表示しました。その人にはメッセージを送信していません
NoChatHere = { $player }はこのサーバーでチャットを利用しておらず、卓のメッセージを見ることができません
NoChatYet = { $player }はまだチャットを設定していません · 設定するまでメッセージは保留されます
SendFailed = 未送信
SendNotAllowed = この会話には書き込めません
SendTooLarge = メッセージが長すぎます
SendRecipientFull = 相手の保留中のメッセージが多すぎます。後ほど再試行してください
SendStale = コンピューターの時計がずれているため、メッセージが拒否されました
ChatOff = このサーバーにチャットはありません
SendRefused = サーバーがメッセージを拒否しました
UnknownCommand = 不明なコマンド /{ $command } – /helpで一覧を表示
MissingName = /{ $command }には名前が必要です
MissingText = /{ $command }にはメッセージが必要です
NoTable = 卓に着席していません
NoTeam = この卓にチームはありません
NoGroup = 送信先のグループがありません
NoGroupNumber = グループ番号{ $number }はありません
NoReply = まだ誰からもささやきを受け取っていません
NoSuchPlayer = フレンド、最近のささやき、この卓に「{ $name }」という人はいません
AmbiguousName = 「{ $name }」の候補：{ $candidates }
GuestsCannot = ゲストにはフレンドリストやグループがありません
PrivateCard = このカードの正体はあなたが共有できる情報ではありません
OwnCardHint = あなたにしか見えないカードを指定しています
MemberJoined = { $player }がグループに参加しました（サーバー通知）
MemberLeft = { $player }がグループを退出しました（サーバー通知）
GroupRenamed = グループ名が{ $group }になりました（サーバー通知）
OwnerNow = { $player }がグループのオーナーになりました（サーバー通知）
Invited = { $player }を招待しました
InviteDeclined = { $player }は辞退しました
WhoLine =
    { $count ->
       *[other] { $player } · { $count }端末
    }
WhoNobody = この会話に他の参加者はいません
Cleared = この端末の履歴を消去しました
Muted = この会話の通知を停止しました
Unmuted = この会話の通知を再開しました
Ignoring = この端末で{ $player }の発言を非表示にします
NotIgnoring = { $player }の発言を再表示します
NickSet = この端末では{ $player }を{ $nick }と表示します
NickCleared = { $player }を元の名前で表示します
HiddenLines = 非表示のメッセージ{ $count }件
HiddenLine = 非表示のメッセージ1件
EncryptedTo =
    { $count }{ $count ->
       *[other] 人
    }に暗号化（{ $devices }{ $devices ->
       *[other] 端末
    }）
NoteOneDevice = 1端末
NoteDevices = { $count }端末
NoteOnePerson = 1人
NotePeople = { $count }人
EncryptedWith =
    エンドツーエンド暗号化 · { $player }（{ $count }{ $count ->
       *[other] 端末
    }）
NoticeBody =
    メッセージは表示された受信端末宛てにエンドツーエンドで暗号化されます。安全番号を信頼できる経路で比較してください。Gatewayが初回の鍵とグループ・卓のメンバー情報を提供するため、悪意ある運営者は受信者を偽ることができます。相手の鍵の検証だけではグループメンバーを検証できません。サーバーは配送まで暗号化メッセージを最大{ $count }{ $count ->
       *[other] 日間
    }保持し、送信者と受信者、グループ名、オンライン状態を確認できます。報告するとそのメッセージがモデレーターに送信されます。ロック解除済み端末を使える人は誰でもそのチャット履歴を読めます。
KeysInPasswordVault = 鍵はローカルで暗号化されています。アカウントのパスワードで保管庫を解除しますが、パスワードのリセットでは復元できません。保管庫のパスワードも変更するまで元のパスワードを保管してください。
KeysInCentralVault = チャット鍵はBayleeアカウントで暗号化されています。1つのアカウントセッションが共有チャットIDを使用し、サインインすると暗号化されたアーカイブと保留中の配送が復元されます。
CentralDeviceSignOut = このインストールを切断するにはアカウントからサインアウトしてください。共有チャットIDは次の端末でも利用できます。
ArchivePending = チャットのバックアップ待ち · この端末をオンラインに保ってください
ArchiveFailed = チャットのバックアップに失敗 · 最新の変更はこの端末にしかない可能性があります
ArchiveSaved = この端末のチャットはバックアップ済みです
KeysInMemory = 鍵はメモリーにのみ保持され、Bayleeを閉じると失われます。
SafetyCompare = { $player }と対面または音声でこの番号を比較してください。一致したら検証済みにしてください。
SafetyVerified = 検証済み
SafetyNotVerified = 未検証
ToastFriendRequest = { $player }からフレンド申請
ToastFriendAccepted = { $player }がフレンド申請を承認しました
ToastJoinInvite = { $player }が{ $table }に招待しています
ToastWatchInvite = { $player }が{ $table }の観戦に招待しています

# An invite to a booster draft that waits for players.
# Arguments: player, table
ToastDraftInvite = { $player }がブースタードラフトに招待しています: { $table }
ToastGroupInvite = { $player }がグループ{ $group }に招待しています
ToastGroupInvited = グループ{ $group }に招待されました
ToastReported = 報告しました。ありがとうございます。
ToastWhisper = { $player }のささやき：{ $message }
ToastWhisperQuiet = { $player }からささやき
ToastMention = { $player }があなたをメンションしました
ToastGroupLine = { $player }が{ $group }にメッセージを送りました
ToastOnline = { $player }がオンラインになりました
ToastTooManyDevices = このアカウントのチャット端末は上限に達しています。「設定 → チャットとプライバシー」で1台削除してください
ToastRegisterFailed = この端末でチャットを開始できませんでした
ToastDeviceRemoved = この端末はチャットから削除され、履歴も削除されました
ToastRefused = サーバーが拒否しました
ToastNoSuchPlayer = プレイヤー{ $handle }はいません
