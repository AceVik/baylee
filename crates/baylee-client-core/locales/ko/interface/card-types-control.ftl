KindSorcery = 집중마법
KindArtifact = 마법물체
KindKindred = 종족
KindEnchantment = 부여마법
KindPlaneswalker = 플레인즈워커
KindBattle = 전투
KindLand = 대지
KindOther = 기타
GroupCreatures = 생물
GroupPlaneswalkers = 플레인즈워커
GroupInstants = 순간마법
GroupSorceries = 집중마법
GroupArtifacts = 마법물체
GroupEnchantments = 부여마법
GroupBattles = 전투
GroupLands = 대지
GroupOther = 기타
SortName = A–Z
SortCost = 비용
SortType = 유형
SortBy = 정렬: { $order }
PaneCards = 카드 ({ $count })
PaneDeck = Deck ({ $count } / { $sideboard })
LeaveWithoutSaving = 저장하지 않고 나가기
BackToDecks = ‹ Deck
EditingADeck = Deck 편집
ANewDeck = 새 Deck
SaveDeck = Deck 저장
HideFilters = 필터 숨기기
ShowFilters = 필터
ClearFilters = 지우기
PoolTally = 카드 { $total }장 중 { $count }장{ $suffix }
PoolNarrow = { " " }– { $count }장 표시 중, 계속 입력하여 좁히기
NothingMatches = 일치하는 항목이 없습니다 – 필터를 줄여 보세요
NoPrintings = 판본 없음
LookingForPrintings = 다른 판본 찾는 중…
NoCatalogOnlyThis = 다른 판본을 불러오지 못했습니다. 기준 판본을 표시합니다.
ReferencePrinting = 기준 판본
AllSets = 모두
FinishPlain = 일반
FinishFoil = 포일
FinishEtched = 에칭
AddPrinting = 추가
CountInZone = { $zone }에 { $count }장
ZoneDeck = Deck
ZoneSideboard = Sideboard
NoArtForPrinting = 이 판본의 아트 없음
NoRulesText = 규칙 텍스트 없음 – 이 Gateway에 카드 카탈로그가 없습니다
NotAsPrinted = { $coverage } – 이 카드는 인쇄된 대로 작동하지 않습니다
AddToDeck = + Deck
AddToSideboard = + Sideboard
MoveToSideboard = → Sideboard
MoveToDeck = → Deck
RemoveCard = 제거
IsCommander = Commander ✓
SetCommander = Commander로 설정
HeldInDeck = Deck에 { $count }장
HeldInSideboard = Sideboard에 { $count }장
HeldInBoth = Deck에 { $count }장, Sideboard에 { $sideboard }장
CoverageGenerated = 테스트 안 됨
CoveragePartial = 일부 구현
CoverageStub = 미구현
TabMain = 메인 { $count }
TabSide = Sideboard { $count }
EmptyTheDeck = Deck 비우기
DroppedCards = 제거됨: { $card }
TooManyLines = 목록당 서로 다른 카드 최대 { $count }장.
TooManyCards = 각 목록에 카드 최대 { $count }장.
CardGoneFromPool = { $card } 카드가 더 이상 카드 풀에 없습니다.
CommanderNoLongerEligible = { $card } 카드를 더 이상 Commander로 쓸 수 없습니다 – Commander 없이 Deck이 저장됩니다.
ThinOnLands =
    { $count ->
       *[other] 카드 { $total }장 중 대지 { $count }장은 이 마나 곡선에 비해 적습니다.
    }
ShakyCards =
    { $count ->
       *[other] 카드 { $count }장이 아직 완전히 구현되지 않아 인쇄된 대로 작동하지 않습니다: { $names }.
    }
CardUnderneath = 아래
CardAttached = 부착됨
WaitingForPlayer = { $player } 님 대기 중
WaitingForPlayers = 플레이어 { $count }명 대기 중
WaitingForHeldSeat = 하우스 대기 중 – { $player } 님이 자리를 비웠습니다
DeclinePayment = 지불하지 않기
DeclinePaymentCast = 지불하지 않기 – 주문이 돌아갑니다
DeclinePact = 지불하지 않기 – 게임에서 패배합니다
AiSaidHead = { $player } 님이 생각 중
AiSaidThinking = 추론: { $thought }
AiSaidChose = 선택: { $choice }
AiSaidCost =
    { $count ->
       *[other] Token { $count }개, { $seconds }초
    }
MaskChoose = 뒷면으로 발동할 생물을 선택하거나 (X = { $x }) 거절하세요
MaskReceipt = 실제 마나 지불: { $mana }; 고정 활성화 비용: { $fixed_cost }
CommandChoose = 이 플레이어가 가능하면 플레이해야 하는 카드를 선택하세요
ConfirmFaceDown = 뒷면으로 발동
DeclineCast = 발동 거절
TextReplacementSummary = 단어 변경: { $from } → { $to }
TextOldWord = 이전 단어
TextNewWord = 새 단어
RequiredManaProgress =
    { $count ->
       *[other] 필수 – 활성화 { $count }회 완료
    }
DecidingFor = { $player } 님을 대신해 결정합니다
ForPlayer = { $player } 님 대신: { $question }
ControlTakesYourTurn = { $player } 님이 내 턴을 조종합니다
ControlDecidesForYou = { $player } 님이 나를 대신해 결정합니다
ControlDecidesForOther = { $controller } 님이 { $player } 님을 대신해 결정합니다
ControlUnderYours = 조종 중
ControlUnderYoursShown = 표시됨
