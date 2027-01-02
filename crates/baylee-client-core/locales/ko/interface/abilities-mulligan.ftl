BuybackPriceLife = 생명 { $amount }점 지불
BuybackPriceSacrifice =
    { $count ->
       *[other] 지속물 { $count }개 희생
    }
BuybackPriceDiscard =
    { $count ->
       *[other] 카드 { $count }장 버리기
    }
BuybackPriceDiscardRandom =
    { $count ->
       *[other] 카드 { $count }장 무작위로 버리기
    }
SuspendCard = 유예
PileRow = 더미 { $pile }: { $cards }
EmptyPile = 카드 없음
DifferentManaValues = 마나 값이 서로 다른 목표 선택
RiotAsk = 폭동: +1/+1 카운터 한 개를 올려놓고 전장에 들어올까요? (아니요를 선택하면 신속을 얻습니다)
RiotAskNamed = 폭동 ({ $permanent }): +1/+1 카운터 한 개를 올려놓고 전장에 들어올까요? (아니요를 선택하면 신속을 얻습니다)
UnleashAsk = 해방: +1/+1 카운터 한 개를 올려놓고 전장에 들어올까요? (+1/+1 카운터가 있으면 방어할 수 없습니다)
UnleashAskNamed = 해방 ({ $permanent }): +1/+1 카운터 한 개를 올려놓고 전장에 들어올까요? (+1/+1 카운터가 있으면 방어할 수 없습니다)
HudSuspected = 용의자
HudMonstrous = 괴수화됨
HudRenowned = 명성을 얻음
HudSaddled = 안장됨
HudSolved = 해결됨
HudHarnessed = 제어됨
HudGoaded = 선동됨
HudGoadedRule = 선동됨: 가능하다면 각 전투마다 공격하며, 가능하다면 선동한 플레이어가 아닌 플레이어를 공격합니다
HudReturning = 저절로 돌아옴
AlreadyMonstrous = 이미 괴수화됨: 아무 일도 일어나지 않습니다
AlreadyHarnessed = 이미 제어됨: 아무 일도 일어나지 않습니다
HudDoesNotUntap = 언탭되지 않음
OpeningHandBattlefieldAsk = 시작 손: 이 카드를 전장에 놓은 채로 게임을 시작할까요?
OpeningHandRevealAsk = 시작 손: 시작 손에서 이 카드를 공개할까요?
HintClickHand = 손에 있는 카드를 선택하세요
HintClickBoard = 테이블에서 선택하세요
HintTypeToFilter = 목록을 좁히려면 입력하세요
NoAbilities = 능력 없음
LevelShort = 레벨 { $level }
LevelLong = 레벨 { $level }
ClassLevel = 직업 레벨 { $level }
AdditionalVoteAsk = 추가로 한 번 더 투표할까요?
SearchLibraryAsk = 서고를 찾아본 뒤 섞을까요? 무덤만 찾아보려면 아니요를 선택하세요.
FilterPlaceholder = 검색어 입력…
PutInOrder = 순서를 정하세요
OrderGraveyard = 무덤 카드 순서 정하기: 첫 번째 카드가 맨 위
OrderOnTop = 맨 위에 되돌려 놓기: 첫 번째 카드가 새 맨 위 카드
OrderOnBottom = 맨 밑에 놓기: 마지막 카드가 맨 밑 카드
OrderOnTopOf = { $player }의 서고 맨 위에 되돌려 놓기: 첫 번째 카드가 새 맨 위 카드
OrderOnBottomOf = { $player }의 서고 맨 밑에 놓기: 마지막 카드가 맨 밑 카드
TriggerOrderPrompt = 격발 순서 정하기: 첫 번째가 먼저 해결됨
ScryPrompt = 점술: 카드를 맨 위에 두거나 맨 밑에 놓기
LookAtTopOf = { $player }의 서고: 카드를 맨 위에 두거나 맨 밑에 놓기
SurveilPrompt = 카드를 맨 위에 두거나 무덤에 넣기
DiscardToLibraryPrompt = 버리기: 무덤에 넣거나 대신 서고 맨 위에 놓기
TheGameIsOver = 게임이 종료되었습니다
UseManaAnyType = North Star를 사용해 이 주문의 마나 비용을 원하는 유형의 마나로 지불할까요? 추가 비용은 평소대로 적용됩니다.
RemoveCountersInsteadOfUntapping = 언탭하는 대신 { $counters } { $count }개를 제거할까요? 아니요를 선택하면 다른 대체 효과를 선택합니다.
MiracleStackAbility = 기적. 공개된 카드를 기적 비용으로 발동할 수 있습니다.
SuspendCountdownStackAbility = 유예. 그 카드에서 시간 카운터 한 개를 제거합니다.
SuspendCastStackAbility = 유예. 추방된 그 카드를 마나 비용을 지불하지 않고 발동할 수 있습니다.
ReboundStackAbility = 반동. 추방된 그 카드를 마나 비용을 지불하지 않고 발동할 수 있습니다.
RevealForMiracle = 기적을 위해 뽑은 카드를 공개할까요? 발동 여부는 나중에 선택합니다.
RevealNamedForMiracle = 기적을 위해 { $card } 카드를 공개할까요? 발동 여부는 나중에 선택합니다.
DrawOfferedBy = { $player } 님이 무승부를 제안합니다. 수락할까요?
CommanderToCommandZone = 커맨더를 커맨드 영역에 놓을까요?
ReturningCommanderToCommandZone = 커맨더를 커맨드 영역에 놓을까요? 추방된 상태로 두면 저절로 전장으로 돌아옵니다.
CommanderInsteadOfHand = 커맨더가 손으로 돌아갑니다. 대신 커맨드 영역에 놓을까요?
CommanderInsteadOfLibrary = 커맨더가 서고로 들어갑니다. 대신 커맨드 영역에 놓을까요?
UseRegenerationShield = 재생 보호막을 사용할까요? 아니요를 선택하면 지속물 자신의 재생을 사용하고 보호막은 유지합니다.
UseShieldCounter = 재생 대신 방패 카운터를 사용할까요?
UseDamageClearingReplacement = 피해 표시를 모두 제거하여 파괴를 대체할까요? 아니요를 선택하면 적용 가능한 다른 대체 효과를 사용합니다.
ReplaceDestructionBy = { $card }의 효과로 파괴를 대체할까요? 아니요를 선택하면 적용 가능한 다른 대체 효과를 사용합니다.
UnspentManaBy = 사용하지 않은 마나를 잃는 대신 { $card }의 효과로 바꿀까요? 아니요를 선택하면 다른 효과를 사용합니다.
AttackInstead = 무엇을 공격할까요? 이 중 하나를 선택하거나, 선택하지 않으면 플레이어를 공격합니다.
ApplyAdditionalCountersNext =
    다음으로 각 종류의 카운터를 { $count }개씩 추가할까요? { $count ->
       *[other] 추가 카운터
    } 아니요를 선택하면 다른 대체 효과를 먼저 적용합니다.
ApplyAdditionalCountersOfKindNext = 다음으로 { $kind } { $count }개를 추가할까요? 아니요를 선택하면 다른 대체 효과를 먼저 적용합니다.
ContinueRemovingCounters =
    { $count ->
       *[other] 카운터를 최대 { $count }개 더 제거할까요?
    } 아니요를 선택하면 제거를 멈춥니다.
UseTheOptionalAbility = 이 능력은 선택 사항입니다. 사용할까요?
TokenOffer = { $declined } 대신 { $accepted }를 만들까요?
TokenOfferCopy = 지속물을 선택하면 { $declined } 대신 { $accepted }를 만듭니다. 선택하지 않아도 됩니다.
TokenOfferAgain = { $question } (거절하면 다른 대체 효과 다음에 다시 묻습니다.)
TokenOfferKind = { $token } 토큰 { $count }개
TokenOfferCard = { $card } 복사본 { $count }개
TokenOfferChosen = 그 복사본 { $count }개
TokenOfferOthers = 다른 토큰 { $count }개
TopOfLibraryOrBottom = 카드가 서고로 들어갑니다. 맨 위에 놓을까요? (아니요를 선택하면 맨 밑에 놓습니다.)
SecondFromTopOrBottom = 카드가 서고로 들어갑니다. 맨 위에서 두 번째에 놓을까요? (아니요를 선택하면 맨 밑에 놓습니다.)
ClashPutOnBottom = 공개된 카드를 서고 맨 밑에 놓을까요? (아니요를 선택하면 맨 위에 둡니다.)
TakeOneOfType = { $card_type } 카드 최대 한 장을 손으로 가져오기
SkipTurnToUntap = 이 지속물을 언탭하기 위해 이번 턴을 건너뛸까요?
GuessNamedCardInHand = 추측: { $player } 님의 손에 선택한 이름의 카드가 있을까요?
RevealHandForGuessInHand = { $player } 님이 내 손에 지정된 카드가 있다고 추측했습니다. 손을 공개할까요? (틀렸다면 카드를 한 장 뽑습니다.)
RevealHandForGuessNotInHand = { $player } 님이 내 손에 지정된 카드가 없다고 추측했습니다. 손을 공개할까요? (틀렸다면 카드를 한 장 뽑습니다.)
YesOrNo = 예 또는 아니요?
OfferADraw = 무승부 제안
Concede = 항복
Watch = 관전
StopWatching = 관전 중지
SpectatorCount = 관전자 { $count }명
TableWatchOn = 관전 허용
TableWatchOff = 관전 불허
StoppedWatching = 관전을 중지했습니다
YouAreWatching = 관전 중입니다
ConcedeConfirm = 항복할까요? 다시 누르세요
ConcedeYourself = 직접 항복
ConcedeYourselfConfirm = 직접 항복할까요? 다시 누르세요
LeaveTable = 테이블 떠나기
LeftTheTable = 테이블을 떠났습니다
LeaveTableConfirm = 떠날까요? 다시 누르세요
LeaveTableCost = 하우스가 대신 게임을 이어갑니다.
LeaveTableCostOffline = 게임이 종료됩니다.
LeaveTableCostTower = 대결이 일시 중지됩니다. 언제든 돌아올 수 있습니다.
LeftTowerTable = Tower 대결이 일시 중지되었습니다 – 언제든 테이블로 돌아올 수 있습니다.
RevealedBy = { $player } 님이 공개합니다
RevealedWaiting = { $count }개 더 남음
RevealedHint = 카드를 가리켜 확대
RevealNext = 다음
RevealDone = 완료
HoldingPriority = 묻지 않음
HoldRelease = 다시 묻기
ArmedPlay = 이 카드 플레이
ArmedActivate = 능력 활성화
ArmedSuspend = { $cost } 지불 후 유예
TraySuspended = 유예 { $count }
ArmedSuspendNow = 이 카드 유예
ArmedForetell = { $cost } 지불 후 예고
ArmedForetellNow = 이 카드 예고
ArmedCancel = 아직 아님
AimNext = 다음 목표 지정
DeclareNone = 없음
KeepHand = 유지
TakeMulligan = Mulligan

LuckOfferAsk = 시작 손: { $card }에 행운 카운터를 하나 놓은 채로 전장에 놓고 게임을 시작할까요? 그렇게 하면 손에서 카드 한 장을 추방합니다.
LuckOfferYes = 전장에 놓고 한 장 추방
LuckOfferNo = 손에 유지

ExertAttacker = 이 공격생물을 분전시키시겠습니까? 당신의 다음 언탭단에 언탭되지 않습니다.

ExertNamedAttacker = { $card } 분전을 선택하시겠습니까? 당신의 다음 언탭단에 언탭되지 않습니다.

SearchAndShuffleAsk = 서고를 찾아본 뒤 섞을까요?

OrderBothEnds = 각 카드를 서고 맨 위 또는 맨 밑에 놓으세요. 각 더미를 위에서 아래로 정렬하세요.
