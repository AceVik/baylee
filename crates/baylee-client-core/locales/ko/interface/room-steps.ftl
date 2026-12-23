RoomStepsHint = 테이블에서 바꿀 점을 말하세요. 모든 변경을 먼저 보고 직접 결정합니다. AI는 입력한 말과 자리 숫자를 받고, 이름은 직접 쓴 것만 받습니다.
RoomStepsPrompt = 예: 두 팀을 번갈아 앉혀 주세요
RoomStepsMore = 무엇을 다르게 할까요?
RoomStepsTitle = 제안
RoomStepsGroupLeaves = 테이블에서 내보내기
RoomStepsGroupSeats = 자리와 팀
RoomStepsGroupPlayers = AI와 Deck
RoomStepsGroupRules = 규칙과 시작
RoomStepsGroupRoom = 방
RoomStepsGroupHost = 새 방장
RoomStepsNow = 지금
RoomStepsThen = 변경 후
# Arguments: what, from, to
RoomStepsChange = { $what }: { $from } → { $to }
# Arguments: seat
RoomStepsSeat = { $seat }번 자리
# Arguments: seat
RoomStepsAiAt = { $seat }번 자리 AI
RoomStepsSeating = 새 자리 배치
RoomStepsSpread = 팀을 번갈아 앉히기
# Arguments: player
RoomStepsFix = { $player }: 자리 고정
# Arguments: player
RoomStepsUnfix = { $player }: 자리 고정 해제
# Arguments: player, what
RoomStepsStart = { $player } 시작: { $what }
# Arguments: player, what
RoomStepsStartMore = { $player } 시작 시 추가: { $what }
RoomStepsCardUnknown = 알 수 없는 카드
# Arguments: player
RoomStepsStartPlain = { $player } 시작: 규칙대로, 추가 없음
# Arguments: player, other
RoomStepsStartLike = { $player } 시작: { $other }와(과) 같게
# Arguments: player, decks
RoomStepsDeck = { $player }의 Deck: { $decks }
# Arguments: count, player, decks
RoomStepsDecks =
    { $count ->
       *[other] { $player }의 Deck { $count }개, 하나를 뽑음: { $decks }
    }
# Arguments: player
RoomStepsDeckOwn = { $player }: 기본 Deck 사용
# Arguments: player
RoomStepsRemove = { $player } 님을 테이블에서 내보내기
# Arguments: player
RoomStepsRemoveNote = { $player } 님에게 내보낸 사실이 알려지며, 다시 앉을 수 있습니다.
# Arguments: player
RoomStepsHost = 새 방장: { $player }
# Arguments: player
RoomStepsHostNote = 그 뒤로는 { $player }만 이 방을 관리하고 돌려줄 수 있습니다.
RoomStepsReady = 준비됨
RoomStepsNotReady = 준비 안 됨
RoomStepsBegin = 게임 시작
RoomStepsModel = AI 모델
RoomStepsAlready = 이미 그렇습니다
RoomStepsForGood = 되돌릴 수 없음
RoomStepsNews = 다시 확인함
RoomStepsNoRemove = 플레이어를 내보내려면 누구인지 분명히 말해 주세요.
RoomStepsNoPlayerDeck = Deck은 각 플레이어가 고릅니다.
RoomStepsNoPlayerName = 이름은 각 플레이어가 고릅니다.
RoomStepsNoPlayerReady = 준비 여부는 각 플레이어가 알립니다.
# Arguments: control
RoomStepsNoPassword = 비밀번호는 “{ $control }”에서 직접 설정하세요.
RoomStepsNoClock = 열린 방에서는 시계를 바꿀 수 없습니다.
RoomStepsNoSpectators = 열린 방에서는 관전 설정을 바꿀 수 없습니다.
RoomStepsNoCardDetails = 시작 카드의 카운터와 그림은 직접 설정합니다.
RoomStepsNoOwnModel = 내 AI는 직접 연결하고 끊습니다.
RoomStepsNoLeave = 방은 직접 나가야 합니다.
RoomStepsNoUnclear = 한 부분이 분명하지 않습니다. 다르게 말해 주세요.
RoomStepsNoStart = 게임은 분명히 말할 때만 시작됩니다.
RoomStepsNoOther = 방에 그런 설정이 없습니다.
RoomStepsNoSeat = 그런 자리는 없습니다.
RoomStepsNoGone = 그사이 다른 사람이 앉았습니다.
RoomStepsNoTaken = 이 자리에는 플레이어가 있습니다.
RoomStepsNoNobody = 이 자리에는 아무도 없습니다.
RoomStepsNoModelMove = AI 모델은 자리를 옮기지 않습니다.
RoomStepsNoMoves = 이 방에서는 자리를 옮길 수 없습니다.
RoomStepsNoTeams = 아직 두 팀이 없습니다.
RoomStepsNoPersonStays = 플레이어가 자리를 잃게 됩니다.
RoomStepsNoGiantSeats = 쌍두거인은 네 자리입니다.
RoomStepsNoGiantLife = 쌍두거인은 모두 같은 생명점 30 또는 60으로 시작합니다.
RoomStepsNoCard = 이 클라이언트가 모르는 카드가 있습니다.
RoomStepsNoManyCards = 한 자리의 시작 카드가 너무 많습니다.
RoomStepsNoDeck = 맞는 Deck을 찾지 못했습니다.
# Arguments: deck
RoomStepsNoDeckFits = “{ $deck }”은(는) 이 방에 맞지 않습니다.
RoomStepsNoOneDeck = 내 Deck은 정확히 하나입니다.
RoomStepsNoManyDecks = AI 하나에 Deck이 너무 많습니다.
RoomStepsNoOldServer = 이 서버는 아직 지원하지 않습니다.
RoomStepsNoWhichModel = 어떤 AI 모델인지 말해 주세요.
RoomStepsNoModel = 여기서 쓸 수 있는 AI 모델이 없습니다.
RoomStepsNoName = 사용할 수 없는 이름입니다.
RoomStepsNoTeam = 그런 팀은 없습니다.
RoomStepsNoPerson = 플레이어만 방장이 될 수 있습니다.
RoomStepsNoLocal = 서버의 방에서만 됩니다.
RoomStepsNoReady = 아직 모두 준비되지 않았습니다.
RoomStepsNoHostReady = Deck이 있으면 항상 준비된 상태입니다. 시작은 직접 누르세요.
RoomStepsNoFreeSeats = 아직 빈자리가 있습니다.
RoomStepsNoOneSide = 모두 같은 팀이 됩니다.
RoomStepsNoWay = 방에서 허용하지 않습니다.
# Arguments: count
RoomStepsAccept =
    { $count ->
       *[other] 변경 { $count }개 수락
    }
RoomStepsRefuse = 거절
RoomStepsRefused = 거절했습니다. 변경된 것은 없습니다. 무엇을 다르게 할지 말하세요.
RoomStepsChanged = 방이 바뀌었습니다. 표시된 줄을 다시 확인했습니다.
# Arguments: piece
RoomStepsUnsure = “{ $piece }”은(는) 여기서 여러 뜻이 될 수 있어 플레이어 이름으로 보지 않았습니다. 자리 번호로 말해 주세요.
RoomStepsNothing = 바꿀 것을 찾지 못했습니다.
RoomStepsDraft = 먼저 내 변경 사항을 저장하거나 취소하세요.
RoomStepsAsking = 도우미가 아직 생각 중입니다.
RoomStepsNoLine = 가능한 변경이 선택되지 않았습니다.
RoomStepsNoEffect = 이 변경을 모두 합치면 방은 지금 그대로입니다.
# Arguments: done, count
RoomStepsRunning = { $count }단계 중 { $done }단계
RoomStepsStopping = 이 변경 뒤에 멈춥니다
RoomStepsStop = 멈추기
# Arguments: count
RoomStepsDone =
    { $count ->
       *[other] 변경 { $count }개 완료
    }
RoomStepsUndone = 되돌렸습니다. 방이 이전과 같습니다.
RoomStepsUndonePart = 다음을 빼고 되돌렸습니다:
RoomStepsStayPlayer = 떠난 플레이어는 저절로 돌아오지 않습니다.
RoomStepsStayModel = 떠난 AI 모델은 저절로 돌아오지 않습니다.
RoomStepsStayDecks = 이 기기는 AI의 이전 Deck을 모릅니다.
RoomStepsStayOwnDeck = 내 Deck은 지금 그대로 남습니다.
RoomStepsStayList = 이 기기는 이전 금지 목록을 모릅니다.
RoomStepsStayReady = 플레이어가 다시 준비를 알려야 합니다.
# Arguments: done, count
RoomStepsStopped = 멈췄습니다. { $count }단계 중 { $done }단계가 끝났습니다.
# Arguments: change
RoomStepsStoppedAt = 안 됨: { $change }
# Arguments: change
RoomStepsOpen = 확인되지 않음: { $change }
RoomStepsStopRefused = 방이 받아들이지 않았습니다.
RoomStepsStopLost = 서버에 연결할 수 없었습니다. 이 변경은 이루어졌을 수도 있습니다.
RoomStepsStopUnseen = 방에 아직 이 변경이 보이지 않습니다. 이루어졌을 수도 있습니다.
RoomStepsStopChanged = 그사이 다른 사람이 방을 변경했습니다.
RoomStepsStopHost = 직접 멈췄습니다.
# Arguments: control
RoomStepsPassword = 비밀번호는 AI에 보내지 않습니다. “{ $control }”에서 설정하세요.
RoomStepsTurns = 팀 번갈아 앉기
RoomStepsTurnsWords = 팀을 번갈아 앉혀 주세요
RoomStepsTeams = 두 팀
RoomStepsTeamsWords = 두 팀을 만들어 번갈아 앉혀 주세요
RoomStepsFill = AI로 채우기
RoomStepsFillWords = 빈자리에 맞는 Deck을 가진 AI를 앉혀 주세요
RoomStepsQuick = 짧은 게임
RoomStepsQuickWords = 생명점 30, 무료 Mulligan 1회로 시작
