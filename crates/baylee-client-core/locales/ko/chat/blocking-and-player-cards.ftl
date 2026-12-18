ConfirmBlockBody = { $name } 님이 더 이상 메시지, 초대 또는 친구 요청을 보낼 수 없으며 내게도 표시되지 않습니다. Chat 및 개인정보에서 차단을 해제할 수 있습니다.
ConfirmLeaveGroupTitle = “{ $name }”에서 나갈까요?
ConfirmLeaveGroupBody = 더 이상 “{ $name }”에서 읽거나 쓸 수 없습니다. 새 초대를 받아야 돌아갈 수 있습니다.
ConfirmDeleteGroupTitle = “{ $name }”을 삭제할까요?
ConfirmDeleteGroupBody = “{ $name }”과 기록이 모든 멤버에게서 사라집니다. 실행 취소할 수 없습니다.
ConfirmRemove = 제거
ConfirmLeave = 나가기
ConfirmDelete = 삭제
FilterTitle = { $tab } · 이 탭의 표시 내용
KindGlobal = Lobby Chat
KindLog = 게임 로그
KindTable = 테이블 Chat
KindTeam = 팀 Chat
KindWhispers = 귓속말
KindGroups = 그룹
KindNotices = 알림
KindPresence = 친구 온라인/오프라인
KindTimestamps = 시간 표시
FilterNote = 종류가 선택된 모든 탭에 해당 줄이 표시됩니다. 탭 이름과 입력 위치는 유지됩니다.
EmptyGlobal = Lobby에 접속한 모두에게 인사하세요! Lobby Chat은 공개되며 암호화되지 않습니다.
EmptyGlobalGuest = 아직 내용이 없습니다. Lobby Chat은 공개되며 암호화되지 않습니다.
EmptyTable = 아직 대화가 없습니다. 여기서 쓴 내용은 암호화되어 이 테이블의 플레이어에게 전달됩니다.
EmptyRoom = 인사해 보세요 – 여기에 앉는 플레이어가 읽게 됩니다.
EmptyTeam = 아직 팀 대화가 없습니다. 이 탭은 팀원만 읽을 수 있습니다.
EmptyPrivate = 아직 귓속말이 없습니다. /w Name#tag를 입력하거나 Chat에서 이름을 클릭하세요.
EmptyGroupNone = 아직 속한 그룹이 없습니다.
EmptyGroup = 아직 { $group }에 작성된 내용이 없습니다.
EmptyAll = 아직 조용합니다.
EmptyFiltered = 이 탭에는 표시할 내용이 없습니다. ⚙에서 표시할 항목을 선택하세요.
WriteWhisper = { $player } 님에게 귓속말…
TypeWhisper = /w Name#tag 입력…
CopyButton = 복사
ReplyButton = 답장
AddFriendButton = 친구 추가
GuestTag = 게스트
GuestNamed = { $name } (게스트)
GuestNoLobbyChat = 게스트는 Lobby Chat을 읽을 수 있지만 쓸 수 없습니다
GuestNoContact = 게스트는 추가하거나 메시지를 보낼 수 없습니다
IgnoreButton = 무시
ReportMessage = 메시지 신고
RetryButton = 다시 시도
RemoveButton = 제거
GotIt = 확인
MarkVerified = 인증됨으로 표시
ClearVerified = 인증 해제
EncryptionTitle = 종단 간 암호화
SafetyWith = { $player } 님과의 보안 번호
DevicesOf = { $player } 님의 기기: { $devices }
NoKeysYet = 아직 상대의 키를 모릅니다. 먼저 메시지를 한 번 보내세요.
PrivacyTitle = Chat 및 개인정보
WhoMayWhisper = 귓속말 허용 대상
WhispersFriends = 친구만
WhispersTables = 친구, 같은 테이블 및 모험 세계의 플레이어
AcceptRequests = 친구 요청 수락
ShareTable = 친구에게 내 테이블 표시
KeepHistory = 이 기기에 Chat 기록 보관
HistoryOff = 끄기
HistoryDays =
    { $count ->
       *[other] { $count }일
    }
SoundsLabel = 소리
SoundMention = 멘션
SoundFriendOnline = 친구가 온라인 상태가 됨
ToastTextLabel = 알림에 메시지 내용 표시
YourDevices = 내 기기
ThisDevice = 이 기기
ForgetDevice = 이 기기 삭제
ForgetConfirm = 이 기기의 Chat 키와 기록을 여기와 서버에서 제거합니다. 다시 눌러 확인하세요.
BlockedPlayers = 차단한 플레이어
OnLabel = 켜기
OffLabel = 끄기
Members = 멤버
YouMark = (나)
InvitedMark = (초대됨)
OwnerMark = 소유자
InviteToWatch = 관전 초대
NotAtTable = 친구를 초대하려면 테이블에 앉으세요
ChatOffline = Chat 재연결 중…
RecentPlayers = 최근 플레이어
StatusLabel = 상태: { $status }
GroupInviteFrom = { $group } · 보낸 사람 { $player }
SectionPlaying = 플레이 중
SectionAtTable = 테이블에 있음
SectionInLobby = Lobby에 있음
UnreadMarker = 신규
PrivacyButton = Chat 및 개인정보…
NoticeUnread =
    { $count ->
       *[other] 읽지 않은 Chat 메시지 { $count }개
    }
NoticeFriendRequest = { $player } 님의 친구 요청
CardYou = 나입니다
CardFriend = 친구
CardFriendToday = 오늘부터 친구
CardFriendDays =
    { $count ->
       *[other] 친구가 된 지 { $count }일
    }
CardFriendMonths =
    { $count ->
       *[other] 친구가 된 지 { $count }개월
    }
CardFriendYears =
    { $count ->
       *[other] 친구가 된 지 { $count }년
    }
CardAskedYou = 친구가 되고 싶어 합니다
CardAsked = 친구 요청 보냄
CardBlocked = 차단됨
CardGuest = 게스트 · 추가 불가
CardPlayedToday = 오늘 함께 플레이함
CardPlayedDays =
    { $count ->
       *[other] { $count }일 전에 함께 플레이함
    }
CardOwnGames =
    { $count ->
       *[other] { $count }게임 · { $wins }승
    }
CardNoGames = 아직 함께 플레이한 게임 없음
