VaultTitle = 암호화된 로컬 보관함
VaultExplain = Account 비밀번호로 로컬 Chat 키를 잠금 해제합니다. 비밀번호를 초기화한 후에는 이전 보관함 비밀번호를 사용하세요. 새 비밀번호는 같은 키를 보호합니다. 마지막 필드에 다시 입력하세요. 보관함을 만들면 새 Chat 기기가 추가됩니다. 게스트와 브라우저 탭은 키를 메모리에만 보관합니다.
VaultOpen = Chat 잠금 해제
VaultPassword = 보관함 비밀번호
VaultPasswordAgain = 새 보관함 비밀번호 확인
VaultPasswordMismatch = 두 새 보관함 비밀번호가 다릅니다.
VaultNewPassword = 새 보관함 비밀번호 (선택 사항)
VaultUnlock = 보관함 잠금 해제 / 비밀번호 변경
VaultCreate = 새 암호화 보관함 만들기
VaultConfirmCreate = 확인: 새 Chat 기기 만들기
VaultLater = Chat 없이 계속 · Esc
VaultWorking = 잠금 해제 중… 완료되는 동안 계속 플레이할 수 있습니다.
VaultWrongPassword = 잠금 해제 실패: 기존 비밀번호가 틀리거나 보관함이 손상되었습니다. 아무것도 교체되지 않았습니다.
VaultMissing = 암호화된 보관함을 찾지 못했습니다. 새 보관함을 만들 수 있습니다.
VaultBusy = 다른 보관함 작업 또는 Baylee 프로세스가 아직 보관함을 사용 중입니다.
VaultExists = 보관함 또는 Chat 데이터가 이미 있습니다. 잠금 해제하면 기존 키가 유지됩니다.
VaultFailed = 보관함을 안전하게 읽거나 저장하지 못했습니다. 기존 데이터는 보존되었습니다.
MessageDropped = 메시지 검증에 실패해 폐기되었습니다
UnknownDevice = { $player } 님의 메시지가 확인할 수 없는 기기에서 와서 폐기되었습니다
MisaddressedDropped = 이 대화에 속하지 않는 메시지가 폐기되었습니다
DeviceAdded = { $player } 님이 기기를 추가했습니다 ({ $device } · { $date })
DeviceRemoved = { $player } 님이 기기를 제거했습니다
VerifyAgain = { $player } 님의 기기가 변경됨 · 다시 인증하세요
VerifyToSend = { $player } 님의 기기를 인증할 때까지 메시지가 대기합니다 · 자물쇠 열기
VerifyToRead = { $player } 님이 아직 인증하지 않은 기기에서 보냈습니다 · 읽으려면 자물쇠 열기
OwnDeviceAdded = Account에 새 기기가 추가되었습니다: { $device } · { $date }. 본인이 아니라면 설정 → Chat 및 개인정보 → 내 기기에서 제거하세요. Gateway 관리자가 비밀번호를 초기화할 수 있습니다.
RosterMismatch = 서버가 이 테이블에 없는 사람을 목록에 넣었습니다. 그 사람에게 메시지를 보내지 않았습니다
NoChatHere = { $player } 님은 이 서버에서 Chat을 사용하지 않아 테이블 메시지를 볼 수 없습니다
NoChatYet = { $player } 님이 아직 Chat을 설정하지 않았습니다 · 설정할 때까지 메시지가 대기합니다
SendFailed = 전송되지 않음
SendNotAllowed = 이 대화에 쓸 수 없습니다
SendTooLarge = 메시지가 너무 깁니다
SendRecipientFull = 상대에게 대기 중인 메시지가 너무 많습니다. 나중에 다시 시도하세요
SendStale = 컴퓨터의 시계가 맞지 않아 메시지가 거부되었습니다
ChatOff = 이 서버에는 Chat이 없습니다
SendRefused = 서버가 메시지를 거부했습니다
UnknownCommand = 알 수 없는 명령 /{ $command } – /help에서 목록을 확인하세요
MissingName = /{ $command }에는 이름이 필요합니다
MissingText = /{ $command }에는 메시지가 필요합니다
NoTable = 테이블에 앉아 있지 않습니다
NoTeam = 이 테이블에는 팀이 없습니다
NoGroup = 메시지를 쓸 그룹이 없습니다
NoGroupNumber = 그룹 번호 { $number }이 없습니다
NoReply = 아직 귓속말을 받은 적이 없습니다
NoSuchPlayer = 친구, 최근 귓속말 또는 이 테이블에 “{ $name }”이라는 사람이 없습니다
AmbiguousName = “{ $name }”의 후보: { $candidates }
GuestsCannot = 게스트에게는 친구 목록이나 그룹이 없습니다
PrivateCard = 해당 카드의 정체는 공유할 권한이 없습니다
OwnCardHint = 나만 볼 수 있는 카드를 지정하고 있습니다
MemberJoined = { $player } 님이 그룹에 참가했습니다 (서버 알림)
MemberLeft = { $player } 님이 그룹을 떠났습니다 (서버 알림)
GroupRenamed = 그룹 이름이 { $group }으로 변경되었습니다 (서버 알림)
OwnerNow = { $player } 님이 그룹 소유자가 되었습니다 (서버 알림)
Invited = { $player } 님을 초대했습니다
InviteDeclined = { $player } 님이 거절했습니다
WhoLine =
    { $count ->
       *[other] { $player } · 기기 { $count }대
    }
WhoNobody = 이 대화에 다른 사람이 없습니다
Cleared = 이 기기의 기록이 지워졌습니다
Muted = 이 대화의 알림이 꺼졌습니다
Unmuted = 이 대화의 알림이 다시 켜졌습니다
Ignoring = 이 기기에서 { $player } 님의 메시지를 숨깁니다
NotIgnoring = { $player } 님의 메시지를 다시 표시합니다
NickSet = 이 기기에서 { $player } 님을 { $nick }으로 표시합니다
NickCleared = { $player } 님을 다시 본래 이름으로 표시합니다
HiddenLines = 숨겨진 메시지 { $count }개
HiddenLine = 숨겨진 메시지 1개
EncryptedTo =
    { $count ->
       *[other] 플레이어 { $count }명
    }에게 암호화됨 ({ $devices ->
       *[other] 기기 { $devices }대
    })
NoteOneDevice = 기기 1대
NoteDevices = 기기 { $count }대
NoteOnePerson = 1명
NotePeople = { $count }명
EncryptedWith =
    종단 간 암호화 · { $player } ({ $count ->
       *[other] 기기 { $count }대
    })
NoticeBody =
    메시지는 표시된 수신 기기에 종단 간 암호화됩니다. 신뢰할 수 있는 경로로 보안 번호를 비교하세요. Gateway가 첫 연락의 키와 그룹/테이블 멤버 정보를 제공하므로 악의적인 운영자가 수신자를 허위로 표시할 수 있습니다. 상대 키를 인증하는 것만으로 그룹 멤버가 검증되지는 않습니다. 서버는 전달될 때까지 암호화된 메시지를 최대 { $count ->
       *[other] { $count }일
    } 보관하며 누가 누구에게 쓰는지, 그룹 이름 및 온라인 상태를 볼 수 있습니다. 신고하면 해당 메시지가 관리자에게 전송됩니다. 잠금 해제된 내 기기를 사용할 수 있는 사람은 Chat 기록을 읽을 수 있습니다.
KeysInPasswordVault = 키는 로컬에서 암호화됩니다. Account 비밀번호로 보관함을 잠금 해제하며, 비밀번호 초기화로는 보관함을 복구할 수 없습니다. 보관함 비밀번호도 변경할 때까지 기존 비밀번호를 보관하세요.
KeysInCentralVault = Chat 키는 Baylee Account에 암호화되어 있습니다. 하나의 Account 세션이 공유 Chat 신원을 사용하며 로그인하면 암호화된 기록과 대기 중인 메시지가 복원됩니다.
CentralDeviceSignOut = 이 설치의 연결을 끊으려면 Account에서 로그아웃하세요. 공유 Chat 신원은 다음 기기에서도 사용할 수 있습니다.
ArchivePending = Chat 백업 대기 중 · 이 기기를 온라인 상태로 유지하세요
ArchiveFailed = Chat 백업 실패 · 최근 변경 사항이 이 기기에만 있을 수 있습니다
ArchiveSaved = 이 기기의 Chat이 백업되었습니다
KeysInMemory = 키는 메모리에만 보관되며 Baylee를 닫으면 사라집니다.
SafetyCompare = { $player } 님과 직접 만나거나 음성으로 이 번호를 비교하세요. 일치하면 인증됨으로 표시하세요.
SafetyVerified = 인증됨
SafetyNotVerified = 인증되지 않음
ToastFriendRequest = { $player } 님이 친구가 되고 싶어 합니다
ToastFriendAccepted = { $player } 님이 친구 요청을 수락했습니다
ToastJoinInvite = { $player } 님이 { $table }에 초대합니다
ToastWatchInvite = { $player } 님이 { $table } 관전에 초대합니다

# An invite to a booster draft that waits for players.
# Arguments: player, table
ToastDraftInvite = { $player } 님이 부스터 드래프트에 초대합니다: { $table }
ToastGroupInvite = { $player } 님이 { $group } 그룹에 초대합니다
ToastGroupInvited = { $group } 그룹에 초대되었습니다
ToastReported = 신고되었습니다. 감사합니다.
ToastWhisper = { $player } 님의 귓속말: { $message }
ToastWhisperQuiet = { $player } 님이 귓속말을 보냈습니다
ToastMention = { $player } 님이 나를 멘션했습니다
ToastGroupLine = { $player } 님이 { $group }에 글을 남겼습니다
ToastOnline = { $player } 님이 온라인입니다
ToastTooManyDevices = 이 Account의 Chat 기기가 최대 개수에 도달했습니다. 설정 → Chat 및 개인정보에서 하나를 제거하세요
ToastRegisterFailed = 이 기기에서 Chat을 시작하지 못했습니다
ToastDeviceRemoved = 이 기기가 Chat에서 제거되었고 기록이 삭제되었습니다
ToastRefused = 서버가 요청을 거부했습니다
ToastNoSuchPlayer = 플레이어 { $handle }이 없습니다
