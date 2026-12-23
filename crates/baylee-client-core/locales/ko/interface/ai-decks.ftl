AiDecksTitle = Deck 선택
AiDecksFixed = 고정 Deck
AiDecksRandom = 여러 개 중 무작위
AiDecksFixedHint = AI가 항상 이 Deck을 사용합니다.
AiDecksRandomHint = 게임이 시작될 때 이 중 하나가 뽑힙니다. 그 전에는 아무도 알 수 없습니다.
AiDecksAllGroups = 전체
AiDecksPrecons = 구축 완료 Deck
# Arguments: count
AiDecksOneOf =
    { $count ->
       *[other] Deck { $count }개 중 하나
    }
# Arguments: count, max
AiDecksChosen = { $max }개 중 { $count }개 선택
AiDecksUse = 이 Deck들 사용
AiDecksUseOne = 이 Deck 사용
AiDecksPickFirst = Deck을 하나 이상 선택하세요.
# Arguments: max
AiDecksFull = AI는 Deck을 최대 { $max }개까지 가질 수 있습니다.
AiDecksOwn = 기본 Deck
AiDecksFixOne = 고정 Deck으로 플레이
# Arguments: count
AiDecksAgain =
    { $count ->
       *[other] 기억한 Deck { $count }개 중 하나로 다시 플레이
    }
AiDecksRemember = 이 AI용으로 기억하기
AiDecksRemembered = 지난번과 같은 Deck
AiDecksOneHere = 이 서버는 AI마다 Deck을 하나만 받습니다. 여러 개를 고르면 바로 하나가 뽑힙니다.
AiDecksOnlyYours = 이 서버의 Deck은 AI에게 줄 수 없습니다. 내 Deck에서 선택하세요.
# Arguments: deck
AiDecksDrawnNow = 지금 뽑힌 Deck: { $deck }. 이 서버는 AI마다 Deck을 하나만 받습니다.
AiDecksLoading = 다른 Deck을 불러오는 중…
AiDecksNoSideboard = Sideboard 제외
