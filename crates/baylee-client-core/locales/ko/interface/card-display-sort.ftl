CardFillRoundLarge = 큰 이미지, { $round } / { $rounds }회차
CardFillMissing =
    { $count ->
       *[other] 서버에 없는 이미지 { $count }개
    }
CardFillDownloaded = { $size } 다운로드됨
CardFillHours = { $hours }시간 { $minutes }분
CardFillMinutes = { $minutes }분
CardFillSeconds = { $seconds }초
CardFillElapsed = 지금까지 { $time }
CardFillLeft = 약 { $time } 남음
CardFillCache = 캐시: { $used } / { $budget }
CardFillIndicator = 카드 이미지: { $status } · { $detail }
CheckFormat = 포맷
CheckNoFormat = 포맷 없음
CheckList = 금지 목록
CheckNoList = 포맷 자체 목록
CheckFree = 선택한 포맷이 없어 검사하지 않습니다.
CheckLegal = { $name }에서 사용 가능
CheckIllegal =
    { $count ->
       *[other] { $name }에서 사용 불가: 문제 { $count }개
    }
CheckUnknown = { $name }에서 사용 가능한지 확인할 수 없습니다
CheckCountAtLeast =
    { $have ->
       *[other] 카드 { $have }장
    }, 최소 { $need }장 필요
CheckCountExactly =
    { $need ->
       *[other] 카드 { $need }장 중 { $have }장
    }
CheckCount =
    { $have ->
       *[other] 카드 { $have }장
    }
CheckWaitsForPool = 카드 풀을 기다리는 중입니다.
CheckNoStatuses = 금지, 제한 및 포맷의 카드 목록을 확인하지 못했습니다. Gateway 카드 테이블이 필요합니다.
CheckGatewayNoTable = 금지, 제한 및 포맷의 카드 목록을 확인하지 못했습니다. 이 Gateway에는 아직 카드 테이블이 없습니다. 채우는 일은 운영자가 맡습니다. 랭크전에는 참가할 수 있으며, 덱은 대전의 Gateway가 확인합니다.
CheckNoShape = 이 포맷의 Deck 크기, 카드 수량 및 리더는 여기서 검사하지 않습니다.
CheckCardsUnknown =
    { $count ->
       *[other] 카드 { $count }장을 확인하지 못했습니다. 테이블에 이 포맷의 정보가 없습니다.
    }
CheckUnscripted =
    { $count ->
       *[other] 카드 { $count }장에 스크립트가 없습니다. 사용은 가능하지만 게임에서 아무 효과가 없습니다.
    }
ProblemUnknownCard = { $card } 카드를 이 빌드에서 알 수 없습니다.
ProblemTooFew = Deck에 카드가 { $have }장 있습니다. 최소 { $need }장이 필요합니다.
ProblemWrongSize = Deck에 카드가 { $have }장 있습니다. 정확히 { $need }장이 필요합니다.
ProblemTooManyCopies = { $card }: { $have }장, 최대 { $limit }장 허용.
ProblemSideboardTooBig = Sideboard에 카드가 { $have }장 있습니다. 최대 { $limit }장 허용됩니다.
ProblemNoSideboard = Sideboard에 카드가 { $have }장 있습니다. 이 포맷에서는 Sideboard를 사용할 수 없습니다.
ProblemNoLeader = Deck에 Commander가 없습니다.
ProblemLeaders = Commander가 { $have }명입니다. Deck에는 한 명 또는 함께 이끌 수 있는 두 명이 필요합니다.
ProblemNotALeader = { $card } 카드는 Commander가 될 수 없습니다.
ProblemCannotLeadTogether = { $card } 및 { $other } 카드는 같은 Deck을 이끌 수 없습니다.
ProblemOutsideIdentity = { $card } 카드는 Commander의 색 정체성에 포함되지 않습니다.
ProblemLeadersNotTaken = 이 포맷에는 Commander가 없습니다.
ProblemBanned = { $card } 카드는 { $format }에서 금지되어 있습니다.
ProblemRestricted = { $card } 카드는 { $format }에서 제한되어 있습니다. { $have }장이 아닌 한 장만 허용됩니다.
ProblemNotLegal = { $card } 카드는 { $format }에서 사용할 수 없습니다.
ProblemListBanned = { $card } 카드는 { $list }에서 금지되어 있습니다.
ProblemListRestricted = { $card } 카드는 { $list }에서 제한되어 있습니다. { $have }장이 아닌 한 장만 허용됩니다.
ProblemListBannedAsCommander = { $list }에 따라 { $card } 카드는 Deck을 이끌 수 없습니다.
BadgeBanned = 금지
BadgeRestricted = 제한
BadgeNotLegal = 사용 불가
BadgeTooMany = 수량 초과
BadgeOffColour = 색 불일치
BadgeNoLeader = 리더 불가
CheckOpen = 포맷 및 목록
CheckTitle = 이 Deck의 기준
CheckMore =
    { $count ->
       *[other] 외 { $count }개
    }
RefusedNote = { $list } 목록에 따라 이 Deck을 사용할 수 없습니다.
RefusedTitle = 이 Deck은 { $list } 목록을 따르지 않습니다
ListNone = 없음
ListNew = 새 목록
ListCopy = 복사
ListEdit = 수정
ListRead = 읽기
ListDelete = 목록 삭제
ListSave = 목록 저장
ListNameLabel = 이름
ListSearchLabel = 카드 찾기
ListOfficial = 공식
ListEmpty = 목록에 카드가 없습니다.
ListStatusBanned = 금지
ListStatusRestricted = 제한: 한 장
ListStatusBannedAsCommander = Commander로 금지
ListTitle = 금지 목록
ListTitleOfficial = 공식 목록
ListCopyName = { $name } 사본
ListNewName = 내 목록
ListNeedsGateway = 금지 목록은 Gateway에 저장됩니다. Gateway에 로그인하세요.
FilterKeyList = 금지 목록에 있음
FilterNoLists = 금지 목록은 Gateway에서 가져오며 현재 사용할 수 없습니다. 해당 조건이 유지되는 동안 목록이 비어 있습니다.
GatewayConnecting = Gateway에 연결 중…
GatewaySearchPlaceholder = 이름, 주소 또는 버전으로 Gateway 검색…
GatewayGroupCompatible = 온라인 · 호환됨
GatewayGroupIncompatible = 온라인 · 버전 호환 안 됨
GatewayGroupOffline = 오프라인
GatewayFilterAll = 모두
GatewayFilterCompatible = 호환됨
GatewayFilterIncompatible = 호환 안 됨
GatewayFilterOffline = 오프라인
GatewaySortLastUsed = 정렬: 최근 사용순
GatewaySortName = 정렬: 이름순
GatewaySortAddress = 정렬: 주소순
GatewaySortVersion = 정렬: 버전순
GatewayRefresh = Gateway 새로고침
GatewayOfficialBadge = 공식
GatewayLastUsedBadge = 최근 사용
GatewayCompatibleShort = 호환됨
GatewayIncompatibleShort = 호환 안 됨
GatewayEmptyGroup = 이 그룹에 Gateway가 없습니다.
GatewayNoMatches = 검색 또는 필터에 맞는 Gateway가 없습니다.
GatewayClearSearch = 모든 Gateway 표시
SortDirAscHint = 순서: 오름차순 (Asc)
SortDirDescHint = 순서: 내림차순 (Desc)
SortDirUnsetHint = 순서: 기본값 (Unset)
