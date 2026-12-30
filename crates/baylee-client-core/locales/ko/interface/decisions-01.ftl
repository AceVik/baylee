NounArmiesToAmass =
    { $count ->
       *[other] 소집할 군대
    }
EnterTappedForCounters = 탭된 채로 들어오고 { $counter } { $count }개를 받을까요?
RevealToEnterUntapped = 손에서 이 카드 중 한 장을 공개하여 이 대지가 언탭된 채로 들어오게 할까요?
RevealNothing = 공개하지 않음
ChooseEntryOrder = 어느 지속물의 진입 대체 효과를 먼저 적용할까요?
ChooseEntryReplacement = 다음으로 어느 진입 대체 효과를 적용할까요?
ChooseDredge = 뽑는 대신 카드를 발굴할까요? 무덤에서 선택하거나 선택하지 않고 확인하여 카드를 뽑으세요.
ChooseDrawReplacement = 이 뽑기에 다음으로 어느 대체 효과를 적용할까요?
ChooseLifeGainReplacement = 이 생명점 획득에 어느 대체 효과를 적용할까요?
CastYourVote = 투표하세요: 하나를 선택하세요.
VotesSoFar = 현재 투표: { $ballots }
BallotFor = { $voter }: { $choice }
ChoicesSoFar = 현재 선택: { $choices }
ChoiceToSacrifice = { $player } 님이 { $object } 희생
ChoiceToDiscard = { $player } 님이 { $object } 버림
ChoiceToDestroy = { $player } 님이 { $object } 파괴
ChoiceToReturn = { $player } 님이 { $object } 되돌림
SacrificeToEnter =
    { $count ->
       *[other] 이 카드가 들어오도록 적합한 지속물 { $count }개를 희생할까요?
    }
ChooseSacrificeCount = 지속물을 몇 개 희생할까요? ({ $min }~{ $max })
ChooseEnergyPayment =
    에너지 지불 ({ $min }~{ $max }); { $count ->
       *[other] 탭된 지속물 최대 { $count }개
    }에 카운터를 올려놓을 수 있습니다
NounTappedForCounters =
    { $count ->
       *[other] 카운터를 받을 탭된 지속물
    }
NounForTimeCounter =
    { $count ->
       *[other] 시간 카운터를 하나 더 받을 지속물 또는 카드
    }
ChooseCounterKind = 카운터 종류 선택
LogCountersStun =
    { $count ->
       *[other] 기절 카운터
    }
LogCountersFinality =
    { $count ->
       *[other] 종결 카운터
    }
ChooseCommander = 선택 / 교체
ChoosePartner = + 파트너
ChooseDeck = Deck 선택
ChooseDeckToBegin = 테이블을 열고 방에서 Deck을 선택하세요. 친구는 테이블 검색을 통해 참가할 수 있습니다.
ChooseGateway = Gateway 선택
ChooseGatewayFirst = 로그인하거나 가입할 Gateway를 선택하세요.
LibraryReadFailed = 라이브러리 응답을 읽지 못했습니다. 다시 시도하세요.
ChoosePrintShort = 아트
LibraryEmpty = 아직 공개된 Deck이 없습니다. 직접 만들 수 있습니다.
LibraryLoading = 라이브러리 불러오는 중…
LibraryRetry = 다시 시도
LibraryBack = 뒤로
LibraryMain = 메인 Deck
LibrarySide = Sideboard
LibraryCommanders = Commander
LibraryCounts =
    { $count ->
       *[other] 카드 { $count }장 · Sideboard { $sideboard }장
    }
ChooseNewPassword = 새 비밀번호 선택
HandingOver = 방 넘기는 중…
RemovingPlayer = 자리 비우는 중…
CombatShareTitle = 전투피해 배정
CombatShareRecipient = 피해를 받는 생물
CombatShareConfirm = 이 피해 배정
CombatShareProgress = 받는 대상 { $current } / { $total }
CombatSharePool = 배정 가능한 피해 { $amount }점
CombatShareRemaining = 이 배정 후 피해 { $amount }점 남음
CombatShareMinimum = 최소 · { $amount }
CombatShareLethal = 치명적 · { $amount }
CombatShareAll = 전부 · { $amount }
CombatShareTrampleTarget = 돌진 → { $target }
CombatShareTrampleExact = 이 목표에 피해 { $amount }점 도달
CombatShareTramplePending = 모든 방어자에게 치명적인 피해를 배정한 뒤 초과분이 넘어갑니다
CombatShareTrampleBlocked = 이 배정으로 돌진 피해가 넘어가지 못합니다
CastFirstQuestion = { $spell } 발동: { $question } – 나중에 지불
ChooseMutatePosition = 합치는 방법 선택
ChooseSpellEnding = 주문은 어디로 가나요?
SpellEndingHand = 손으로 돌아가기 (회수)
SpellEndingRebound = 추방 후 다음 유지단에 무료로 발동 (반동)
SpellEndingAdventure = 추방하여 모험 보내기
SpellEndingOmen = 소유자의 서고에 섞어 넣기 (징조)
SpellEndingExile = 추방
ChooseDungeon = 던전 선택
ChooseDungeonRoom = 다음 방 선택
PayOrPass = 마나를 지불해야 합니다. 대지를 선택해 넣거나 빼세요. 지불하기 전에는 아무것도 탭되지 않습니다.
PayGo = 지불
PayCostHint = 채워진 기호는 지불되었고 고리는 아직 남았습니다. 테이블의 원천을 선택해 넣거나 빼세요. 지불하기 전에는 아무것도 탭되지 않습니다.
PayCancelHint = 취소
PaySpareHint = 필요량보다 { $spare } 많음: 해당 마나가 마나풀에 남습니다
PayResetHint = 추천 복원
PaymentShort = 마나 부족: 남은 기호에 사용할 원천이 없습니다.
ChooseTextReplacement = 기존 단어와 대체 단어 선택
ChooseRequiredMana = 대지 마나 능력 선택
ChooseManaPayment = 마나를 얼마나 지불할까요? ({ $min }~{ $max }; 피해 최대 { $amount }점 방지)
ChooseVariableMana = 마나를 얼마나 지불할까요? ({ $min }~{ $max })
ChooseVariableEnergy = 에너지를 얼마나 지불할까요? ({ $min }~{ $max })
ChooseVariableLife = 생명점을 얼마나 지불할까요? ({ $min }~{ $max })
ChooseDamageSource = 피해 원천 선택
LogFromStack = 스택에서
LogIntoStack = 스택으로
ChooseDamageEffect = 다음으로 피해를 수정할 효과 선택
SacrificeForPlayer = { $player } 님이 선택한 지속물을 희생합니다. { $selection }
AttackAim = 대상: { $defender } · { $count }개 배정됨
AttackRemaining = 남은 생물 모두 공격 → { $defender }
AttackWithdrawAll = 모든 공격자 철회
AttackListHide = 목록 숨기기 ▾
AttackListShow = 목록 표시 ({ $count }) ▸
AttackSend = 공격: { $card } → { $defender }
AttackWithdraw = 철회: { $card } → { $defender }
AttackDraftHint = 방어자를 선택한 뒤 생물을 선택하세요. 여기서 공격자를 철회해 다시 배정할 수 있습니다. 준비되면 확인하세요.
AttackPage = { $page } / { $total } 페이지
BlockDraftHint = 공격자를 선택한 뒤 방어할 생물을 선택하세요. 방어자를 다시 선택하면 취소됩니다. 준비되면 확인하세요.
BlockAim = 공격자: { $attacker } · 방어자 { $count }개
BlockSend = 방어: { $blocker } → { $attacker }
BlockWithdraw = 취소: { $blocker } → { $attacker }
NounCards =
    { $count ->
       *[other] 카드
    }
NounTargets =
    { $count ->
       *[other] 목표
    }
NounCardsFromLibrary =
    { $count ->
       *[other] 내 서고의 카드
    }
NounCardsFromLibraryOrGraveyard =
    { $count ->
       *[other] 내 서고 또는 무덤의 카드
    }
NounCardsFromLibraryTappedAndHand =
    { $count ->
        [1] 내 서고의 카드 (탭된 채로 전장에 들어옴)
       *[other] 내 서고의 카드 (첫 번째는 탭된 채로 전장에, 두 번째는 손으로)
    }
NounCardsToTop =
    { $count ->
       *[other] 내 서고 맨 위에 놓을 카드
    }

ChoiceToGiveControl = { $player } 님이 { $object }의 조종권을 넘김
