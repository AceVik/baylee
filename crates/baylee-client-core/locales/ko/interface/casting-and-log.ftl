CastJumpStart = 재시동
CastRetrace = 회상
ChooseFirstCostBranchAsk = 첫 번째 비용을 지불할까요? (아니요를 선택하면 두 번째 비용을 지불합니다.)
CastEscape = 탈출
CastLibraryTopLife = 서고 맨 위: 마나 비용 대신 생명 { $life }점 지불
CastPermission = 이 발동 허가 사용
CastPermissionUnlimited = 제한 없는 발동 허가 사용
LogClassLevel = { $object }의 직업 레벨이 { $level }에 도달했습니다
PayLifeOrTapped = 생명 { $amount }점을 지불할까요? 지불하지 않으면 탭된 채로 들어옵니다
PayAdditionalCost = 추가 비용을 지불할까요?
PayLife = 생명 { $amount }점을 지불할까요?
PayLifeFor = { $permanent }에 생명 { $amount }점을 지불할까요?
PayLifeForTheirs = { $player } 님의 { $permanent }에 생명 { $amount }점을 지불할까요?
PayTax = { "{" }{ $mana }{ "}" }를 지불할까요?
PayMana = { $cost } 지불할까요?
PayManaAndLife = { $cost } 및 생명 { $life }점을 지불할까요?
PayPact = 계약: { $cost } 지불. 지금 마나를 만들까요? 거절하거나 마나가 부족한 채로 마치면 게임에서 패배합니다.
CastForMiracle = 기적 비용으로 발동할까요?
CastForMadness = 광기 비용으로 발동할까요, 아니면 무덤에 넣을까요?
CastWithoutPaying = 마나 비용을 지불하지 않고 발동할까요?
CastPaying = 지금 마나 비용을 지불하고 발동할까요? 먼저 마나를 만듭니다.
CastDiscovered = 이 카드를 발견했습니다. 마나 비용을 지불하지 않고 발동할까요? (아니요를 선택하면 손으로 가져옵니다.)
Attack = 공격
Block = 방어
TargetingFor = { $source }의 목표
TargetingSecond = 두 번째 목표 조건
TargetingTotal = 목표를 하나씩 고르세요. 합계에 아직 들어가는 것만 표시되며, 아무것도 고르지 않으면 끝납니다.
TargetingExactly =
    선택: { $selected }/{ $min } • { $count ->
       *[other] 선택 가능한 목표 { $count }개
    }
TargetingChoices =
    { $min }~{ $max }개 선택 • { $count ->
       *[other] 적법한 선택지 { $count }개
    } • { $selected }개 선택됨
TargetingBatch = { $count }개 모두에 확인
TargetingBatchHint = 동일한 격발 { $count }개가 대기 중입니다. 한 번만 확인하거나 이 선택을 { $count }개 모두에 적용하세요.
TargetingSelected = 선택: { $targets }
TargetingAllSeats = 모든 플레이어
TargetingShowFrom = 목표 표시:
TargetingTargets = 목표
TargetAttacking = 공격 중
TargetBlocking = 방어 중
TargetTapped = 탭됨
TargetingPage = 선택지 { $first }~{ $last } / { $total }. 테이블에서도 선택할 수 있습니다.
CastKicked = 키커 적용
CastOptionalCost = 추가 비용 적용
CastOptionalFlash = 섬광 적용
CastDisguise = 변장 – 2/2, 호법 { "{" }2{ "}" }
CastMorph = 변이 – 뒷면으로 2/2
TurnFaceUp = 앞면으로 돌리기
CastPrototype = 시제품
StackRun = 스택 해결
StackRunTo = 선택 항목까지 해결
StackStopHint = 표시한 능력 전에 멈춥니다. 다시 클릭하면 해제됩니다.
StackSelectHint = 그 전에 멈출 항목을 선택하세요.
StackAbilityPolicy = 이 카드 능력
StackAlwaysPass = 항상 패스
StackAsk = 항상 묻기
StackAlwaysYes = 항상 예
StackAlwaysNo = 항상 아니요
StackResetRules = 능력 자동화 초기화
StackNoPolicy = 이 항목에는 재사용 가능한 카드 능력이 없습니다.
StackPolicyHint = 목표와 비용 지불은 여전히 직접 결정해야 합니다.
StackRuleName = { $card } · 능력 { $number }
StackTitle = 스택
StackSpell = 주문
StackAbilityBare = 능력
StackAbility = 능력 · { $source }
StackMore = +{ $count }개
CastModeWithdrawn = 엔진에서 더 이상 해당 발동 방법을 제공하지 않습니다
ManaPool = 마나풀
PayEnergy =
    { $count ->
       *[other] 에너지 카운터 { $count }개를 지불할까요?
    }
NounProliferatePermanents =
    { $count ->
       *[other] 각 종류의 카운터를 한 개씩 추가할 지속물 { $count }개
    }
LogACard = 카드
LogAFaceDownCard = 뒷면 카드
LogAPlaneswalker = 플레인즈워커
LogABattle = 전투
StackDividedDamage = 피해 { $amount }점
LogAnd = { $list } 및 { $last }
LogYouInList = 나
LogRepeated = { $line } (×{ $count })
LogTurnYou = { $turn }턴 · 내 턴
LogTurn = { $turn }턴 · { $player }
LogMulliganYou = { $you_subject } Mulligan했습니다
LogMulligan = { $player } 님이 Mulligan했습니다
LogKeptCardsYou =
    { $count ->
       *[other] { $you_subject } 카드 { $count }장을 유지했습니다
    }
LogKeptCards =
    { $count ->
       *[other] { $player } 님이 카드 { $count }장을 유지했습니다
    }
LogTimedPassedYou = { $you_subject } 시간이 다 되어 패스했습니다
LogTimedPassed = { $player } 님의 시간이 다 되어 패스했습니다
LogTimedKeptYou = { $you_subject } 시간이 다 되어 손을 유지했습니다
LogTimedKept = { $player } 님의 시간이 다 되어 손을 유지했습니다
LogTimedNoAttackersYou = { $you_subject } 시간이 다 되어 공격하지 않았습니다
LogTimedNoAttackers = { $player } 님의 시간이 다 되어 공격하지 않았습니다
LogTimedNoBlockersYou = { $you_subject } 시간이 다 되어 방어하지 않았습니다
LogTimedNoBlockers = { $player } 님의 시간이 다 되어 방어하지 않았습니다
LogTimedDeclinedYou = { $you_subject } 시간이 다 되어 거절했습니다
LogTimedDeclined = { $player } 님의 시간이 다 되어 거절했습니다
LogTimedChosenYou = { $you_subject } 시간이 다 되어 하우스가 { $you_object } 대신 선택했습니다
LogTimedChosen = { $player } 님의 시간이 다 되어 하우스가 대신 선택했습니다
LogStandInYou = { $you_subject } 자리를 비워 하우스가 내 자리를 맡았습니다
LogStandIn = { $player } 님이 자리를 비워 하우스가 그 자리를 맡았습니다
LogConnectionLostYou = { $you_subject } 연결이 끊겼습니다 – 하우스가 맡기 전 테이블이 { $wait } 동안 기다렸습니다
LogConnectionLost = { $player } 님의 연결이 끊겼습니다 – 재연결을 { $wait } 동안 기다립니다
LogConnectionLostPausedYou = { $you_subject } 연결이 끊겼습니다 – 돌아올 때까지 게임이 일시 중지되었습니다
LogConnectionLostPaused = { $player } 님의 연결이 끊겼습니다 – 재연결할 때까지 게임이 일시 중지됩니다
LogReturnedYou = { $you_subject } 돌아왔습니다
