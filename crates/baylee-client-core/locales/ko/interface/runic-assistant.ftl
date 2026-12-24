RunicRewardDrain = 각 상대는 생명 { $count }점을 잃는다
RunicRewardScry = 점술 { $count }
RunicRewardPlant =
    { $count ->
       *[other] 1/1 녹색 식물 생물 토큰 { $count }개를 만든다
    }
RunicRewardDraw = 카드 한 장을 뽑는다
RunicRewardSoldier =
    { $count ->
       *[other] 1/1 백색 병사 생물 토큰 { $count }개를 만든다
    }
RunicRewardMana = 원하는 색의 마나 한 개를 추가한다
RunicRewardGuard = 내가 조종하는 생물들은 턴종료까지 +0/+{ $count }를 받는다
RunicRewardPower = 내가 조종하는 생물들은 턴종료까지 +{ $count }/+0을 받는다
RunicRewardLoot = 카드 한 장을 뽑은 후 카드 한 장을 버린다
RunicAttackDrain = 내가 조종하는 생물 하나 이상이 공격할 때마다 각 상대는 생명 1점을 잃는다.
RunicDiscardLife = 카드를 버릴 때마다 생명 1점을 얻는다.
FilterChipHideInDeck = Deck에 없음
FilterChipHideInSide = Sideboard에 없음
FilterResetAll = 필터 초기화
FilterSectionSort = 정렬
FilterSectionQuery = 고급 검색 쿼리
PlatePlayerRank = 플레이어
PlateDeckRank = Deck
PlateTopAward = 최고 배지
PlateEstimated = Deck (추정)
PrivateDeckChanged = 이 Deck이 다른 기기에서 변경되었습니다. 저장하기 전에 현재 버전을 불러오세요.
PrivateDraftRecoveredCopy = 이 Deck이 다른 기기에서 변경되었습니다. 저장하지 않은 수정 사항을 별도 복사본으로 열었습니다.
AiKindHouse = 하우스 AI
AiKindModel = 언어 모델
AiKindNet = Baylee AI
AiKindOther = AI
AiBadgeSpoken = AI 플레이어: { $label } ({ $kind })
# An AI account's name in a sentence.
# Arguments: name
AiNamed = { $name } (AI)
AiPlaysFair = 여러분처럼 자신의 시야로 플레이합니다.
AiModelProvider = 플레이하는 게임의 행동이 제공자에게 전달됩니다.
AssistName = 도우미
AssistSearchHint = 찾는 것을 설명하세요…
AssistTableHint = 테이블을 설명하세요…
AssistRefines = 현재 필터를 다듬습니다.
AssistTierLow = 빠르게
AssistTierMedium = 균형
AssistTierHigh = 꼼꼼하게
AssistVia = { $provider } 경유 · 오늘 { $daily }회 중 { $left }회 남음
AssistPrivacy = 입력한 텍스트는 처리를 위해 외부 제공자인 { $provider }에 전송됩니다.
AssistCreateFilter = 필터 만들기
AssistFillTable = 테이블 채우기
AssistCancel = 취소
AssistProgress = 최대 { $limit }초 중 { $secs }초
AssistCount = { $count } / { $limit }
AssistFilterSet = 필터 설정됨.
AssistTableFilled = 테이블이 채워졌습니다. 표시된 필드를 확인하세요.
AssistUndo = 실행 취소
AssistMarked = 도우미가 설정함
AssistTimeout = 시간이 너무 오래 걸렸습니다. 단어를 줄이거나 “빠르게”를 시도하세요.
AssistUnreadable = 응답을 사용할 수 없었습니다. 다른 말로 시도하세요.
AssistUnavailable = 지금 도우미를 사용할 수 없습니다.
AssistNeedsCentral = 도우미에는 Baylee Central Account가 필요합니다. 사용하려면 로그인하세요.
AssistNotOffered = Baylee Central이 현재 도우미를 제공하지 않습니다.
AssistRunning = 요청이 아직 진행 중입니다. 잠시만 기다려 주세요.
AssistExhausted = 오늘 사용량을 모두 썼습니다. 내일 다시 이용할 수 있습니다.
AssistBusy = 지금 사용 중입니다. 잠시 후 다시 시도하세요.
AssistFailed = 작업에 실패했습니다. 다시 시도하세요.
AssistDeckOffer = AI에 카드와 판본 식별을 요청합니다. 적용하기 전에 목록을 확인하세요.
AssistReadDeck = 도우미로 읽기
AssistDeckTooLong = 도우미는 최대 60,000자를 읽습니다. 더 적게 붙여넣으세요.
AssistDeckRead = 도우미가 읽었습니다. 행: { $count } · 카드: { $copies }. 잘못 읽을 수 있으니 적용하기 전에 목록을 확인하세요.
AssistDeckTook = 도우미로 가져왔습니다. 행: { $count } · 카드: { $copies }
AssistNoDeck = 도우미가 이 텍스트에서 Deck 목록을 찾지 못했습니다.
