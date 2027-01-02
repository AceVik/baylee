DeckAppearance = Deck 외형
DeckAppearanceOffline = 슬리브와 플레이매트를 선택하려면 Central에 로그인하세요.
DeckAppearancePrivate = 외형을 선택하려면 Central 라이브러리에 Deck을 저장하세요.
DeckAppearanceSleeve = 카드 슬리브
DeckAppearanceMat = 플레이매트
DeckAppearanceDefault = 기본 디자인
DeckAppearanceNoItems = 이 자리에 사용할 디자인을 아직 수집하지 않았습니다.
DeckAppearanceApply = 이 Deck에 적용
DeckAppearanceSaved = 이 Deck에 저장됨
DeckAppearanceCurrent = 이 Deck에 장착됨
DeckAppearanceUnavailable = 선택한 디자인을 사용할 수 없습니다.
DeckAppearanceRetry = 다시 시도
DeckAppearanceChanged = 다른 기기에서 선택이 변경되었습니다. 계속하려면 Deck을 다시 불러오세요.
DeckAppearanceFailed = Central에서 이 선택을 불러오거나 저장하지 못했습니다.
DeckAppearancePrevious = 이전 페이지
DeckAppearanceNext = 다음 페이지
DeckAppearanceNoDecks = 비공개 Deck 라이브러리가 비어 있습니다.
DeckAppearanceChooseDeck = Deck 선택
SpiresCircles = 이 카드의 색 두 가지에 동그라미 치기
SpiresNeedsCircles = Cryptic Spires에는 두 가지 색을 표시해야 합니다. 판본 선택기에서 선택하세요.
SpiresOutsideIdentity = Cryptic Spires에 표시한 색이 Commander의 색 정체성을 벗어납니다.
DeckStatistics = 통계
DeckMigrateOpen = 저장된 Deck 가져오기
DeckMigrateDevice = 이 기기에서
DeckMigrateGateway = 선택한 Gateway에서
DeckMigrateHelp = Central에 복사되었습니다. 원본도 그대로 사용할 수 있습니다.
DeckMigrateProgress = { $scanned }개 확인 · { $imported }개 가져옴
DeckMigrateFailed = 가져오기가 일시 중지되었습니다. 원본과 연결을 확인한 뒤 다시 시도하세요. 저장된 Deck은 컬렉션에 남습니다.
DeckMigrateDone = 가져오기 완료
DeckHistory = 기록
DeckSaved = Deck 저장됨
DeckDeleted = Deck 삭제됨
DeckIsSaved = 저장됨
PrintingAt = { $position } / { $total }
DeckNameLabel = DECK 이름
DeckMakeup =
    { $lands ->
       *[other] 대지 { $lands }장
    } · { $creatures ->
       *[other] 생물 { $creatures }장
    } · { $spells ->
       *[other] 기타 주문 { $spells }장
    }
DeckEmptyHint = 비어 있음 – 추가하려면 왼쪽 카드를 누르세요
DeckNeedsName = Deck 이름이 필요합니다.
DeckNameTooLong = 이름이 너무 깁니다 (최대 64자).
DeckIsEmpty = Deck이 비어 있습니다.
DeckTooSmall =
    { $count ->
       *[other] 카드 { $count }장 – 구성 Deck에는 최소 { $min }장이 필요합니다.
    }
SideboardTooBig = Sideboard는 보통 최대 { $count }장입니다.
DecksSortSaved = 마지막 저장
DecksSortName = 이름
DecksSortFormat = 포맷
DecksSortColours = 색
DeckMeta = { $count } · SB { $sideboard }
DecksNextGame = 다음 게임
DecksUnplayable =
    { $count ->
       *[other] 카드 { $count }장을 아직 사용할 수 없습니다
    }
DecksBlockedOne = 여기서 { $card } 차단됨
DecksBlockedMany = 여기서 카드 { $count }장 차단됨
BuildBlocked = 여기서 차단됨
DecksSearchHint = Deck 검색…
DecksSortBy = 정렬: { $order }
DecksNoMatch = “{ $query }”와 일치하는 Deck이 없습니다
DecksDuplicate = 복제
DecksHistory = 기록…
DecksFavourite = 즐겨찾기
DecksUnfavourite = 즐겨찾기 해제
DecksEmptyTitle = 보관함이 비어 있습니다 – 하우스 Deck으로 시작하거나 직접 만들거나 목록을 가져오세요.
DecksNewTileHint = 또는 목록 가져오기 – Ctrl/Cmd+V 또는 파일 놓기
DecksNewTileTouch = 또는 목록 가져오기 ›
BuildUntitled = 새 Deck
BuildSave = 저장
BuildNothingToSave = 저장할 내용 없음
BuildUnsavedOne = 저장 안 됨 · 변경 1개
BuildUnsavedMany = 저장 안 됨 · 변경 { $count }개
BuildSaving = 저장 중…
BuildSavedNow = 저장됨 · 방금
BuildSavedAgo = 저장됨 · { $count }분 전
BuildSaved = 저장됨
BuildNotSaved = 아직 저장되지 않음
BuildSaveFailed = 저장하지 못함
BuildRename = 이름 변경
BuildEmptyDeck = Deck 비우기…
BuildSettings = 빌더 설정
BuildDiscardQuestion = 변경 사항을 버릴까요?
BuildDiscardBody = 이 Deck에 저장하지 않은 변경 사항이 있습니다. 저장하거나 버릴 때까지 초안이 이 기기에 남습니다.
BuildKeepEditing = 계속 편집
BuildDiscard = 버리기
BuildDraftRestored = 저장하지 않은 초안을 복원했습니다
BuildSyntax = 구문
BuildSyntaxTitle = 검색에서 인식하는 항목
BuildSyntaxType = 유형 줄에 포함
BuildSyntaxText = 규칙 텍스트에 포함
BuildSyntaxColour = 최소한 이 색 포함
BuildSyntaxIdentity = 색 정체성이 범위 내
BuildSyntaxMana = 마나 값
BuildSyntaxPower = 공격력 (tou, loy도 가능)
BuildSyntaxCost = 마나 비용에 이 기호 포함
BuildSyntaxCommander = Deck을 이끌 수 있음
BuildSyntaxPartial = 알려진 미구현 부분 있음
BuildSyntaxNot = 제외
BuildSyntaxExact = 정확히 이 이름
BuildSyntaxOr = 어느 쪽이든
BuildSyntaxRarity = 판본 희귀도
BuildSyntaxSet = 이 세트에 인쇄됨
BuildSyntaxFormat = 이 포맷에서 사용 가능
BuildSyntaxBanned = 이 포맷에서 금지 (restricted:도 가능)
BuildFilters = 필터
