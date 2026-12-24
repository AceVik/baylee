DraftTitle = 부스터 드래프트
DraftSets = 완성된 세트
DraftBaylee = Baylee 팩
DraftCube = 큐브
DraftOpen = 모집 중인 자리
DraftAllSets = 모든 세트
DraftComplete = 완성
DraftMissing = { $count }장 부족
DraftPackPlay = 플레이 부스터
DraftPackDraft = 드래프트 부스터
DraftPackOther = 부스터
DraftPackBaylee = Baylee 팩
DraftCards = 카드 { $count }장
DraftPacksEach = 한 사람이 { $count }팩씩 엽니다
DraftPacksOf = { $count }장짜리 { $packs }팩
DraftHolds = 카드 { $size }장: { $parts }.
DraftSlotCommon =
    { $count ->
       *[other] 커먼 { $range }장
    }
DraftSlotUncommon =
    { $count ->
       *[other] 언커먼 { $range }장
    }
DraftSlotRare =
    { $count ->
       *[other] 레어 { $range }장
    }
DraftSlotRareOrMythic =
    { $count ->
       *[other] 레어 또는 미식레어 { $range }장
    }
DraftSlotAny = 희귀도 무관 { $range }장
DraftSlotSpecial = 특별 카드 { $range }장
DraftSlotLand =
    { $count ->
       *[other] 대지 { $range }장
    }
DraftSlotOther = 기타 { $range }장
DraftReplaced = 인쇄된 그대로는 플레이할 수 없어 다른 카드가 대신 들어갑니다: { $names }
DraftNotBuilt = { $all }장 중 { $missing }장은 아직 구현되지 않아 나오지 않습니다.
DraftSearch = 세트 이름이나 코드 검색
DraftYear = 연도: { $year }
DraftYearAll = 전체
DraftDecade = { $year }년대
DraftNoMatch = “{ $query }”에 맞는 세트가 없습니다.
DraftClearSearch = 검색 지우기
DraftNoneComplete = 이 버전에는 아직 완성된 세트가 없습니다.
DraftSetsFailed = 세트를 불러오지 못했습니다.
DraftNoPod = 모집 중인 자리가 없습니다. 직접 만들어 보세요.
# The gateway is older than the draft.
DraftNone = 이 서버는 아직 드래프트를 지원하지 않습니다.
DraftChooseSet = 세트를 선택하세요.
DraftCubeHelp = 목록을 붙여넣거나 내 덱을 선택하세요.
DraftCubeCount = 카드 { $cards }장 · { $need }장 필요
DraftCubeSmall = 카드 { $count }장이 더 필요합니다
DraftCreate = 자리 만들기
DraftJoin = 참가
DraftSeats = 좌석
DraftRefresh = 새로 고침
DraftBack = 뒤로
DraftError = 드래프트를 이용할 수 없습니다
DraftConfirm = 확인
DraftStart = 드래프트 시작
DraftWaiting = 방장이 시작하기를 기다리는 중입니다.
DraftHost = 방장
DraftChairOpen = 빈자리
DraftHouseFills = 빈자리는 하우스가 채웁니다.
DraftPodClosed = 자리가 닫혔습니다.
# After eight wrong passwords. Said under the password box of a locked pod.
DraftAskInvite = 비밀번호를 너무 많이 틀렸습니다. 5분 기다리거나 초대를 받으세요. 초대를 받으면 바로 들어갈 수 있습니다.
# A draft that had begun and is no longer there.
DraftGone = 이 드래프트는 종료되었습니다. 서버가 재시작되었거나 시간이 다 되었습니다.
DraftLeavePod = 이 자리에서 나갈까요?
DraftLeaveAsk = 드래프트에서 나갈까요? 남은 선택은 하우스가 마치고 대전은 기권패가 됩니다.
DraftLeaveDone = 드래프트가 끝났습니다. 나가면 결과와 이 덱을 다시 열 수 없습니다.
DraftStay = 머물기
DraftLeave = 나가기
DraftPackOf = 팩 { $pack }/{ $packs }
DraftPickOf = 선택 { $pick }/{ $picks }
DraftPackShort = P{ $pack } · { $pick }/{ $picks }
DraftPassLeft = 왼쪽 { $name }에게 전달
DraftPassRight = 오른쪽 { $name }에게 전달
DraftChoose = 카드를 고르세요
DraftPickCard = { $name } 가져오기
DraftPick = 가져오기
DraftSending = 보내는 중…
DraftPickedForYou = 대신 고른 카드: { $name }
DraftNextPack = 다음 팩을 기다리는 중
DraftStillPicking = { $count }명이 아직 고르는 중
DraftLastPick = 마지막 선택
DraftPool = 내 카드
DraftMoved = 그 팩은 이미 넘어갔습니다. 다시 고르세요.
DraftCreatures = 생물 { $count }
DraftOthers = 기타 { $count }
DraftLands = 대지 { $count }
DraftPoolEmpty = 고른 카드가 여기에 표시됩니다.
DraftByColour = 색
DraftByCurve = 곡선
DraftByOrder = 순서
DraftColourless = 무색
DraftManaValue = 마나 값 { $value }
DraftSideboard = 사이드보드 · { $count }
DraftBuildTitle = 덱 만들기
DraftAuto = 추천
DraftSuggestLands = 대지 추천
DraftReady = 준비 완료
DraftDeckCount = { $spells } + 대지 { $lands } = { $total } / { $least }
DraftAddMore = 카드 { $count }장을 더 넣으세요
DraftReadyAsk = 이 덱을 등록할까요? 등록한 뒤에는 바꿀 수 없습니다.
DraftKeepBuilding = 계속 만들기
DraftAutoAsk = 지금 덱을 추천 덱으로 바꿀까요?
DraftReplace = 바꾸기
DraftLocked = 덱을 등록했습니다. { $count }명을 기다리는 중입니다.
DraftNotHandedIn = 덱이 제출되지 않았습니다: { $reason }
DraftTimeRanOut = 시간이 다 되어 추천 덱이 등록되었습니다.
DraftRoundOf = { $round }/{ $rounds } 라운드
DraftYourMatch = 내 대전: { $name }
DraftPlay = 대전하기
DraftMatchRunning = 내 대전이 진행 중입니다
DraftRejoin = 게임으로 돌아가기
DraftWaitMatches = 다른 대전을 기다리는 중 ({ $count }건 진행 중)
DraftDone = 드래프트 종료
DraftSaveDeck = 내 덱에 저장
DraftRank = 순위
DraftPlayer = 플레이어
DraftRecord = 전적
DraftRoundShort = R{ $round }
DraftWon = 승 { $name }
DraftLost = 패 { $name }
# Lost because nobody was at the match for ten minutes.
# Arguments: name
DraftLostAway = 패 { $name } (부재)
DraftDrawn = 무 { $name }
DraftLegend = 승: 이김 · 패: 짐 · 무: 비김 · –: 안 함
DraftPlaying = { $name }와(과) 대전 중
DraftVersus = 대 { $name }
DraftLineLost = 연결이 끊겼습니다. 다시 시도하는 중…
DraftHousePicks = 시간이 다 되면 하우스가 대신 고릅니다.
DraftNoConnection = 연결 없음
DraftNowPick = 드래프트 진행 중 · 팩 { $pack }, 선택 { $pick }
DraftNowBuild = 드래프트 진행 중 · 덱 만들기
DraftNowRound = 드래프트 진행 중 · { $round }라운드
DraftNowPod = 드래프트 자리가 시작을 기다리고 있습니다
DraftAway = 자리를 비운 동안 하우스가 고른 카드: { $names }
DraftNewer = 이 드래프트에는 더 새로운 버전의 Baylee가 필요합니다.
