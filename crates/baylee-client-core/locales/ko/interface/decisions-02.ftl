NounCardsToHand =
    { $count ->
       *[other] 손으로 가져올 카드
    }
NounCardsToHandOf =
    { $count ->
       *[other] { $player } 님의 손으로 가져갈 카드
    }
NounCardsToBottom =
    { $count ->
       *[other] 내 서고 맨 밑에 놓을 카드
    }
NounCardsFromLibraryOf =
    { $count ->
       *[other] { $player } 님의 서고에서 카드
    }
NounCardsFromLibraryOrGraveyardOf =
    { $count ->
       *[other] { $player } 님의 서고 또는 무덤에서 카드
    }
NounCardsToTopOf =
    { $count ->
       *[other] { $player } 님의 서고 맨 위에 놓을 카드
    }
NounCardsToBottomOf =
    { $count ->
       *[other] { $player } 님의 서고 맨 밑에 놓을 카드
    }
NounCardsToPlay =
    { $count ->
       *[other] 이 턴에 플레이할 수 있는 카드
    }
NounCardsToBattlefield =
    { $count ->
       *[other] 전장에 놓을 카드
    }
NounCardsToGraveyard =
    { $count ->
       *[other] 소유자의 무덤에 넣을 카드
    }
NounCardsForFirstPile =
    { $count ->
       *[other] 첫 번째 더미의 카드 (나머지는 두 번째 더미)
    }
NounCardsFromGraveyard =
    { $count ->
       *[other] 내 무덤의 카드, 또는 선택하지 않고 서고 찾아보기
    }
NounCardsOutside =
    { $count ->
       *[other] 게임 외부의 카드
    }
NounPermanentsToSacrifice =
    { $count ->
       *[other] 희생할 지속물
    }
NounLandsToRemoveCounters =
    { $count ->
       *[other] 카운터를 제거할 대지
    }
NounLandsToKeep =
    { $count ->
       *[other] 유지할 대지
    }
NounCreaturesToKeep =
    { $count ->
       *[other] 유지할 생물
    }
NounPermanentsToKeep =
    { $count ->
       *[other] 유지할 지속물
    }
NounCardsToKeep =
    { $count ->
       *[other] 손에 유지할 카드
    }
NounCardsToDiscard =
    { $count ->
       *[other] 버릴 카드
    }
NounPermanentsToTap =
    { $count ->
       *[other] 탭할 언탭된 지속물
    }
NounPermanentsToReturn =
    { $count ->
       *[other] 소유자의 손으로 되돌릴 지속물
    }
NounCardsToExile =
    { $count ->
       *[other] 내 무덤에서 추방할 카드
    }
NounPermanentsToRemoveCounter =
    { $count ->
       *[other] 카운터를 제거할 지속물
    }
NounPermanentsToLeaveTapped =
    { $count ->
       *[other] 탭된 채로 둘 지속물
    }
NounNewHostsFor =
    { $count ->
       *[other] { $aura } 부여할 객체
    }
NounTheAura = 오라
NounPermanentsToCopy =
    { $count ->
       *[other] 복사할 지속물
    }
NounPermanentsToUntap =
    { $count ->
       *[other] 언탭할 지속물
    }
NounDiscardsToReveal =
    { $count ->
       *[other] Nephalia Academy로 공개할 버려지는 카드 (나머지는 비공개)
    }
NounCardsToReveal =
    { $count ->
       *[other] 공개할 카드
    }
NounCardsToAmplify =
    { $count ->
       *[other] 증폭을 위해 공개할 카드
    }
NounCreaturesToDevour =
    { $count ->
       *[other] 포식할 생물
    }
NounCardsToManifest =
    { $count ->
       *[other] 현시할 카드
    }
NounCreaturesForRingBearer =
    { $count ->
       *[other] 반지 운반자가 될 생물
    }
NounCardsToSplice =
    { $count ->
       *[other] 접합할 카드
    }
NounCreatureForCipher =
    { $count ->
       *[other] 암호화할 생물
    }
NounPermanentToChampion =
    { $count ->
       *[other] 옹호할 지속물
    }
NounAttackersToBand =
    { $count ->
       *[other] 무리에 합류할 공격자
    }
NounCreaturesForPile =
    { $count ->
       *[other] 이 더미의 생물
    }
NounCreaturesForPileOf =
    { $count ->
       *[other] { $pile } / { $total }번째 더미의 생물 (각 더미는 무작위로 선택된 공격자를 방어합니다)
    }
NounCreaturesForLeft =
    { $count ->
       *[other] “왼쪽” 더미의 생물 (나머지는 오른쪽으로)
    }
ChooseRiverLabel = “왼쪽” (첫 번째) 또는 “오른쪽” 선택: 해당 더미와 비행 생물만 방어할 수 있습니다
ChooseRiverLabelFor = { $attacker }: “왼쪽” 또는 “오른쪽” 선택. 해당 더미와 비행 생물만 방어할 수 있습니다
NounAttackersToBlock =
    { $count ->
       *[other] 방어할 공격자
    }
NounAttackersForBlocker =
    { $count ->
       *[other] { $blocker } 방어할 공격자
    }
NounAttackersToBandWith =
    { $count ->
       *[other] { $leader }와 무리를 이룰 공격자
    }
ChooseUpTo = { $noun } 최대 { $count }개 선택
ChooseNewTarget = 새 목표 선택
ChooseNewTargetOrKeep = 새 목표를 선택하거나 선택하지 않고 현재 목표 유지
TargetBeforeZoneChange = 영역을 옮기기 전
TargetReturnedHint = 돌아온 카드를 목표로 지정하려면 아래에서 다시 선택하세요.
ChooseExactlyOrNoTaps =
    { $count ->
       *[other] 탭할 지속물을 정확히 { $count }개 선택하거나 아무것도 선택하지 마세요
    }
ChooseExactly = { $noun } { $count }개 선택
ChooseBetween = { $noun } { $min }~{ $max }개 선택
ChooseCreatureType = 생물 유형 선택
ChooseBasicLandType = 기본 대지 유형 선택
ChooseLandType = 대지 유형 선택
ChooseCardType = 카드 유형 선택
ChooseCardName = 카드 이름 선택
ChooseColour = 색 선택
ChooseColours = 색 선택
ChooseCounters = { $counter } 몇 개? ({ $min }~{ $max })
ChooseCountersNamed = { $target }의 { $counter } 몇 개? ({ $min }~{ $max })
ChooseReadAheadChapter = 미리 읽기: 시작 장 선택 ({ $min }~{ $max })
ChooseReadAheadChapterNamed = { $target } 미리 읽기: 시작 장 선택 ({ $min }~{ $max })
ChooseNumberIn = 숫자 선택 ({ $min }~{ $max })
ChooseNumberFrom = 숫자 선택 ({ $min } 이상)
CounterShare = 목표 { $position } / { $total }에 { $counter } 배분, { $remaining }개 남음 ({ $min }~{ $max })
CounterShareNamed = { $target }의 { $counter } ({ $position } / { $total }), { $remaining }개 배분 남음 ({ $min }~{ $max })
CombatDamageShare = 생물 { $position } / { $total }에 전투피해 배분, { $remaining }점 남음 ({ $min }~{ $max })
CombatDamageShareNamed = { $source }에서 { $recipient }에게 전투피해 배분 ({ $position } / { $total }), { $remaining }점 남음 ({ $min }~{ $max })
CombatDamageTrample = – 여기서 { $lethal }점은 치명적입니다. 모든 방어자에게 치명적인 피해를 배정하면 나머지는 공격 대상에게 돌진 피해로 넘어갑니다.
StackBoughtBack = 회수 지불됨: 해결되면서 손으로 돌아갑니다
StackKicked =
    { $count ->
       *[other] 키커 { $count }회 적용
    }
ChoosePlayer = 플레이어 선택
ChooseHowToCast = 발동 방법 선택
ChooseMode = 모드 선택
ChooseModes = 모드를 체크한 뒤 발동
ChooseCardAction = 이 카드로 할 일 선택
CastNormally = 발동
ChoosePileForHand = 손으로 가져올 더미 선택; 다른 더미는 무덤으로 갑니다
CastModeNumber = 모드 { $number }
CastBackFace = 뒷면
CastLandFace = 대지로 플레이
CastMiracle = 기적
CastMadness = 광기
CastFlashback = 회상
CastForetell = 예고
CastPlot = 모의
CastImpending = 임박
CastAwaken = 각성
CastBeamMeUp = 전송
CastMayhem = 대혼란
CastDash = 질주
CastBlitz = 전격
CastWarp = 왜곡
CastSneak = 잠입
CastEmerge = 출현
CastFused = 융합
CastMutate = 변용
CastBestow = 수여

ChosenManaValueOfMost = (총 마나 값: { $chosen } / 최대 { $most })
ChosenPowerOfMost = (총 공격력: { $chosen } / 최대 { $most })
ChosenToughnessOfMost = (총 방어력: { $chosen } / 최대 { $most })
