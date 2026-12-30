ControlledBy = { $player } 님이 조종 중
ControlHandOf = { $player } 님의 손 · 내가 조종 중
ControlChipHint = 눌러서 { $player } 님의 자리에서 플레이: 그 플레이어의 손, 마나 및 질문
ControlChipHintBack = 눌러서 내 손으로 돌아가기
ControlTurnOf = { $player } 님의 턴 – { $controller } 님이 조종 중
RowFollowControl = 대신 결정하는 플레이어 따라가기
HelpFollowControl = 다른 플레이어를 조종하는 동안 (Mindslaver) 그 플레이어의 결정이 오면 해당 플레이어의 손, 마나 및 질문을 보여주고 내 결정이 오면 다시 내 것을 보여줍니다. 자리 표시를 눌러 선택한 자리는 다음 결정까지 유지됩니다. 끄면 테이블은 직접 정한 위치에 머뭅니다.
RowOneTapLands = 한 번의 탭으로 대지 플레이
HelpOneTapLands = 터치 화면에서는 손에 있는 대지를 한 번 탭하면 선택만 되고 두 번째 탭에 플레이됩니다. 켜면 첫 번째 탭에 바로 플레이됩니다.
ActCyclePerspective = 내가 조종하는 다음 자리에서 플레이
DamageTurnFaceUp = 피해 전에 앞면으로 돌리기
GrantedPaymentHint = 마나를 생산하거나 패스하세요.
PrepareManaPayment = 마나를 생산해 피해를 최대 { $amount }점 방지할 수 있습니다. 수량을 선택하려면 패스하세요.
PrepareVariableMana = 마나를 생산할 수 있습니다. 지불할 양을 선택하려면 패스하세요 ({ $min }~{ $max }).
SourceHand = 손
SourceLibrary = 서고
SourceCurrent = 현재
SourceHistorical = 이전 화신
SourceVersion = 화신 { $version }
SourceReferences = 스택에 { $count }개
SourceFaceDown = 뒷면 원천
CardFaceDown = 뒷면
SourceUnknown = 알 수 없는 원천
DamageCombat = 전투피해
DamageNoncombat = 비전투피해
DamagePart = { $source } → { $recipient }: { $amount } ({ $kind })
DamageShield = 다음 피해 방지; 남은 보호막: { $remaining }
DamageReplaceAmount = 표시된 각 원천이 각 대상에게 입히는 피해를 { $amount }로 설정합니다. 방지는 아닙니다
DamageMultiplyAmount = 표시된 각 피해량에 { $factor }를 곱합니다. 방지는 아닙니다
DamageAddAmount = 표시된 각 원천이 각 대상에게 입히는 피해에 { $extra }를 더합니다. 방지는 아닙니다
DamageReflect = 이 효과의 원천도 { $player } 님에게 표시된 피해를 입힙니다
DamageShieldCounter = 방패 카운터 한 개를 제거하고 이 사건의 피해를 방지합니다
DamageEventShield = 이 사건의 피해를 방지합니다; 남음: { $remaining }; 초과분은 소멸합니다
DamagePreventAll = 표시된 모든 피해 방지
DamagePreventCombat = 표시된 모든 전투피해 방지
DamageProtection = 보호가 표시된 피해를 방지합니다
DamageRedirect = 피해를 { $recipient }에게 돌립니다
DamageRedirectNext = 피해를 { $recipient }에게 돌립니다; 남음: { $remaining }
DamageCounter = { $counter } 카운터 한 개를 제거하고 피해 1점을 방지하려 합니다; 남은 카운터: { $remaining }
DamageSourceShield = { $source }에 보호막 사용; 피해 { $amount }점은 방지되지 않습니다
DamageShieldLife = ; { $player } 님이 방지된 피해만큼 생명점을 얻습니다
PreventionShare = { $part } – 최대 { $max } 중 { $count } 방지
RedirectionShare = { $part } – 최대 { $max } 중 { $count } 돌리기
DamageRule = 규칙 효과
DamageUnpreventable = ; 피해를 방지할 수 없습니다
AllocateDamageCounters =
    { $count ->
       *[other] 카운터 제거 { $count }개 배분
    } – { $remaining }개 남음. 원천을 선택하고 배분량을 입력하세요.
DamageCounterShare =
    { $part } – { $count ->
       *[other] 카운터 제거 { $count }개 적용
    } (최대 { $max })
AllocatePrevention = 피해 방지 { $count }점 배분 – { $remaining }점 남음. 원천을 선택하고 배분량을 입력하세요.
AllocateRedirection = 피해 { $count }점 돌리기 – { $remaining }점 남음. 원천을 선택하고 배분량을 입력하세요.
OptionalPayment = 선택적 지불
JustWaiting = 대기 중
MulliganFree = 이 손을 유지할까요? (다음 Mulligan은 무료입니다)
MulliganTaken = 이 손을 유지할까요? ({ $count }회 진행)
MulliganKeepBottom =
    { $count ->
        [0] 이 손을 유지할까요? Mulligan: { $taken }회 · 유지 시 맨 밑에 놓을 카드 없음
       *[other] 이 손을 유지할까요? Mulligan: { $taken }회 · 유지 시: 카드 { $count }장을 맨 밑에 놓기
    }
MulliganNextFree = · 다음 Mulligan 무료
MulliganNextCosts = · 다음 Mulligan 시 카드 +1장
PutOnBottom =
    { $count ->
       *[other] 카드 { $count }장을 맨 밑에 놓기
    }
DeclareAttackers = 공격자 선언
DeclareBlockers = 방어자 선언
DiscardCards =
    { $count ->
       *[other] 카드 { $count }장 버리기
    }
LegendRule = 전설 규칙: 하나 유지
InspectLibrary = 서고의 카드를 살펴본 뒤 아무것도 선택하지 않고 확인하세요.
BeholdInstructions = 조건에 맞는 내가 조종하는 지속물을 선택하거나 손에서 조건에 맞는 카드를 공개하세요.
BeholdOptionalInstructions = 조건에 맞는 내가 조종하는 지속물을 선택하거나 손에서 조건에 맞는 카드를 공개하세요. 거절하려면 선택하지 않고 확인하세요.
BeholdOrPayInstructions = 조건에 맞는 내가 조종하는 지속물을 선택하거나 손에서 조건에 맞는 카드를 공개하세요. 대신 { $mana }를 추가로 지불하려면 선택하지 않고 확인하세요.
InspectHand = 손을 살펴본 뒤 완료되면 확인하세요
RiverLeftRow = 왼쪽: { $cards }
RiverRightRow = 오른쪽: { $cards }
TapToHelpPay = 비용 지불을 돕기 위해 지속물을 탭하세요 – 각각 1을 지불합니다
DelveToHelpPay = 비용 지불을 돕기 위해 무덤에서 카드를 추방하세요 – 각각 1을 지불합니다
CrewWithPower = 탑승 { $power }: 내가 조종하는 다른 언탭된 생물을 총 공격력이 { $power } 이상이 되도록 원하는 만큼 탭하세요
SaddleWithPower = 안장 { $power }: 내가 조종하는 다른 언탭된 생물을 총 공격력이 { $power } 이상이 되도록 원하는 만큼 탭하세요
TapWithPower = 내가 조종하는 언탭된 생물을 총 공격력이 { $power } 이상이 되도록 원하는 만큼 탭하세요
PowerTally = 선택한 총 공격력: { $have } / { $need }
CollectEvidenceWithManaValue = 증거 수집 { $mv }: 무덤에서 총 마나 값이 { $mv } 이상이 되도록 카드를 원하는 만큼 추방하세요
ExileForSymbols = 무덤에서 { $color } 마나 기호가 모두 합해 { $need }개 이상이 되도록 카드를 추방하세요 (선택: { $have } / { $need })
SymbolsTally = { $color } 마나 기호: { $have } / { $need }
SymbolsMissing = 기호 { $missing }개 더 필요
ManaValueTally = 선택한 총 마나 값: { $have } / { $need }
TotalMissing = { $missing } 더 필요
RetargetContext = 목표 { $position } / { $total }: { $target }. { $question }
TargetForPlayer = { $question } ({ $player }의 것만)
RetargetOriginal = 이전 목표 { $position } / { $total }: { $target }
PreviousTarget = 이전 목표
KeepCurrentTarget = 현재 목표 유지
ChangeTarget = 목표 변경
RetargetKeepOrChange = 목표 { $position } / { $total }: 유지하거나 새로 선택하세요
RetargetMustChange = 목표 { $position } / { $total }: 새 목표를 선택하세요
KeepRemainingTargets = 남은 { $count }개 모두 유지
KeepTargetsForAllCopies = 모든 복사본에 유지
NameChooserHint = 이름을 입력하고 클릭하거나 Enter를 누르세요.
NameChosenHint = “{ $name }” 선택됨: Enter를 누르거나 클릭하여 지정하세요.
DamageShare = 목표 { $position } / { $total }에 피해 배분, { $remaining }점 남음 ({ $min }~{ $max })
DividedShieldShare = 목표 { $position } / { $total }에 방지할 피해 배분, { $remaining }점 남음 ({ $min }~{ $max })
ReplicateHowOften = 복제 { $cost }: 몇 번 지불할까요? ({ $min }~{ $max })
MultikickerHowOften = 다중키커 { $cost }: 몇 번 지불할까요? ({ $min }~{ $max })
SquadHowOften = 분대 { $price }: 몇 번 지불할까요? ({ $min }~{ $max })
BuybackAsk = 회수: { $price }? 주문이 해결되면서 손으로 돌아옵니다.
KickerOptionAsk = 키커 비용 { $price } 지불할까요?
BargainAsk = 흥정: 마법물체, 부여마법 또는 토큰을 희생할까요?
OffspringAsk = 자손: { $price }? 전장에 들어올 때 1/1 토큰 복사본을 만듭니다.
CasualtyAsk = 사상 { $power }: 공격력 { $power } 이상인 생물을 희생해 이 주문을 복사할까요?
ConspireAsk = 공모: 조건에 맞는 언탭된 생물 두 개를 탭하여 이 주문을 복사할까요?
TributeAsk = 헌납 { $count }: 전장에 들어올 때 { $counter } { $count }개를 올려놓을까요?
GiftAskCard = 카드 선물: 상대에게 카드 한 장을 약속할까요?
GiftAskFood = 음식 선물: 상대에게 음식 토큰을 약속할까요?
GiftAskTappedFish = 탭된 물고기 선물: 상대에게 탭된 1/1 청색 물고기 토큰을 약속할까요?
GiftAskTreasure = 보물 선물: 상대에게 보물 토큰을 약속할까요?
GiftAskOctopus = 문어 선물: 상대에게 8/8 청색 문어 토큰을 약속할까요?
GiftAskExtraTurn = 추가 턴 선물: 상대에게 추가 턴을 약속할까요?
AssignDamageAsThoughUnblocked = 방어되지 않은 것처럼 전투피해를 배정할까요? 방어자가 전투를 떠났다면 피해를 배정하지 않습니다.
EndureAsk =
    { $count ->
       *[other] 인내 { $count }: { $count }/{ $count } 백색 신령 토큰을 만드는 대신 +1/+1 카운터 { $count }개를 올려놓을까요?
    }
