EchoesCradleTier = 원하는 유형의 마나 { $mana }개를 지불해 녹색 1/1 식물 한 개를 만들 수 있습니다.
EchoesCradleTwoTier = 원하는 유형의 마나 { $mana }개를 지불해 녹색 1/1 식물 두 개를 만들 수 있습니다.
EchoesBannerTier = 내가 조종하는 생물 토큰들은 +{ $power }/+{ $toughness }를 받습니다.
EchoesBannerTrample = 돌진도 가집니다.
EchoesHarvestEvent = 내가 조종하는 생물 토큰이 죽을 때마다 여기에 충전 한 개가 저장됩니다. 다른 죽음과 추방은 인정되지 않습니다.
EchoesRootsEvent = 내 조종하에 생물 토큰이 전장에 들어올 때마다 여기에 충전 한 개가 저장됩니다. 토큰이 아닌 생물은 인정되지 않습니다.
EchoesStoredManaTier =
    { $count ->
       *[other] 탭하고 충전 { $count }개 사용: { $color } 마나 { $mana }개 추가.
    }
EchoesStoredManaFreeTier =
    { $count ->
       *[other] 충전 { $count }개 사용: { $color } 마나 { $mana }개 추가. 탭하지 않음.
    }
EchoesColorlessMana = 무색
EchoesGreenMana = 녹색
EchoesSatchel = 학자의 가방
EchoesCompass = 길잡이의 나침반
EchoesGrove = 살아 있는 숲
EchoesHealing = 치유 물약
EchoesMana = 마나 물약
EchoesMythic = 미식 물약
EchoesUnknownCard = 이 Client에서 사용할 수 없는 카드
EchoesCardEffect = 컬렉션에 한 장을 추가합니다. Deck에 넣으려면 편집하세요.
EchoesHealingEffect = 일회용: 활성화 능력으로 생명 5점을 얻습니다.
EchoesManaEffect = 일회용: 마나 능력으로 원하는 색의 마나 한 개를 추가합니다.
EchoesMythicEffect = 제작 재료: 레어 유물 한 개와 결합해 미식 레어 형태를 만듭니다. 테이블에서는 사용할 수 없습니다.
EchoesLifeEffect = 장착 중 시작 생명점 +{ $life }.
EchoesCardsEffect = 장착 중 시작 카드 +{ $cards }장 · 최대 손 크기 +{ $maximum }.
EchoesMulliganEffect = 장착 중 무료 Mulligan +{ $number }회.
EchoesGroveEffect =
    { $count ->
       *[other] 내 각 유지단 시작에 녹색 1/1 식물 { $count }개를 만드는 제거 가능한 마법물체를 가지고 시작합니다.
    }
EchoesDeckCount = 내 Deck · 카드 { $number } / 40~60장
EchoesDeckRules = 기본 대지는 무료입니다. 보유한 카드를 각각 최대 네 장까지 사용하세요. 초안 변경 사항은 저장할 때까지 로컬에 남습니다.
EchoesSaveDeck = Deck 저장
EchoesResetDeck = 변경 사항 버리기
EchoesAdd = 추가
EchoesRemove = 제거
EchoesConfirmBuy = { $goods }을 골드 { $price }에 구매할까요? 목적지: { $destination }. 서버가 구매를 확인한 후에만 상품이 소모됩니다.
EchoesConfirmSell = { $goods }을 골드 { $price }에 판매할까요? 보유한 해당 아이템이 소모됩니다.
EchoesConfirmMove = { $goods }을 { $destination }으로 옮길까요? 기존 아이템은 이전 슬롯으로 이동합니다.
EchoesConfirmFuse = 이 재료를 소모합니다: { $ingredients }. 강화된 유물은 { $destination }으로 갑니다. 소모된 재료는 복구할 수 없습니다.
EchoesConfirmDeck = 이 { $number }장 Deck을 다음 대결용으로 저장할까요?
EchoesConfirmPin = { $action }: { $goods }?
EchoesFreezeConfirm = 진열대를 고정할까요? 팔리지 않은 아이템이 다음 방문까지 유지됩니다. 빈 슬롯은 다시 채워집니다.
EchoesThawConfirm = 진열대 고정을 해제할까요? 다음 새로고침이나 방문 때 모든 아이템을 다시 뽑습니다.
EchoesRewardReady = 전리품 선택
EchoesConfirmReward = 이 카드 { $count }장을 받을까요? 이미 보유한 카드는 대신 표시된 골드를 줍니다.
EchoesRewardCount = { $required }개 중 { $selected }개 선택됨
EchoesRewardLead = 전투에서 얻은 상대 구성의 일부입니다. 이번 탐험에서 쓸 카드를 선택하고 상점에서 Deck에 추가하세요. 이미 컬렉션에 있는 카드는 대신 표시된 골드를 줍니다.
EchoesRewardDuplicate = 이미 보유 · 골드 +{ $gold }
EchoesRewardInspect = 카드 읽기
EchoesRewardSelected = 선택됨
EchoesRewardSelect = 선택
EchoesRewardEmpty = 이 상대에게 적합한 기본이 아닌 카드가 없습니다. 대결 골드는 그대로 받습니다.
EchoesRewardClaim = 전리품 받고 계속
EchoesFreezeShelf = 진열대 고정
EchoesShelfFrozen = 진열대 고정됨
EchoesConfirmRefresh = 골드 { $price }를 사용해 고정하지 않은 상품을 모두 교체할까요? 고정한 상품은 유지됩니다.
EchoesConfirmMythic = { $number }번 보조 상품을 골드 24짜리 미식 물약으로 교체할까요? 해당 상품의 기존 고정은 해제됩니다. 물약을 구매하는 것은 아닙니다.
EchoesSellCardBtn = 판매 +{ $gold }g
EchoesSellCardTip = 사용하지 않는 카드를 골드 { $gold }에 판매
EchoesSellSaveFirstTip = 제거한 카드를 판매하려면 먼저 Deck 변경 사항을 저장하세요
EchoesCardSold = { $card } 판매 완료 · 골드 +{ $gold }
EchoesRunSortNewestTip = 최신순 정렬
EchoesRunSortNameTip = 이름순 정렬 (A–Z)
EchoesRunSortValueTip = 골드 가치순 정렬
EchoesRunSortFamilyTip = 아이템 계열별 정렬
EchoesRunSortRarityTip = 희귀도순 정렬
EchoesRunGroupsTip = 아이템 그룹화
EchoesFreezeShelfTip = 진열대 고정 – 팔리지 않은 아이템을 다음 방문까지 유지
EchoesThawShelfTip = 진열대 고정됨 – 클릭하여 고정 해제
EchoesDeckButtonTip = Deck 편집 (카드 { $count }장)
EchoesRetireTip = 중단 – 이 탐험 포기
EchoesNotEnoughGold = 골드 부족
EchoesSpareCardsToggle = 여분 카드 ({ $count })
EchoesSpareCardsTitle = 여분 카드 판매
EchoesSpareCardsLead = 활성 Deck과 Sideboard 밖에 있는 보유 기본이 아닌 카드는 골드로 판매할 수 있습니다.
EchoesSpareCardsNoneTip = Deck 밖에 사용하지 않는 기본이 아닌 카드가 없습니다
EchoesConfirmSellCard = { $card } 카드를 골드 { $price }에 판매할까요? 탐험 컬렉션에서 사용하지 않는 카드 한 장이 제거됩니다.
EchoesRewardClaimProgress = 전리품 받기 ({ $selected } / { $required })
EchoesRewardNeedMore =
    { $count ->
       *[other] 계속하려면 카드 { $count }장을 더 선택하세요
    }
EchoesRewardMaxSelected = 선택이 가득 찼습니다 – 먼저 선택한 카드를 클릭해 해제하세요
EchoesRewardEarnedGold = 골드 +{ $gold }
EchoesRewardGoldBreakdownTip = 골드 내역 보기
EchoesRewardSourceDuel = 대결 완료
EchoesRewardSourceRelics = 장착한 유물
EchoesRewardSourceDuplicates = 중복 전환 (수령 시)
EchoesRewardDuplicateShort = 보유 · +{ $gold }g
EchoesRewardViewDeck = Deck 보기 ({ $count })
EchoesRewardCurveLabel = 마나 곡선
AdventCalendar = 겨울 선술집 · 대림절 달력
AdventTavern = 겨울 선술집
AdventName = 대림절 달력
AdventGallery = 내 컬렉션
AdventDoors = 달력
AdventUnavailable = Central이 요청을 완료하지 못했습니다.
AdventRetry = 다시 시도
AdventLoading = Central에서 불러오는 중…
AdventImageLoading = 비공개 아트 불러오는 중…
AdventImageFailed = 아트를 불러오지 못했습니다.
AdventApplyDeck = Deck에 적용
AdventEmpty = 수집한 대림절 보상이 여기에 표시됩니다.
AdventDoor = { $door }번 문
AdventLocked = 아직 열리지 않음
AdventAvailable = 퍼즐 가능
AdventSolved = 해결함
