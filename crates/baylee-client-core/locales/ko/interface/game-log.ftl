LogReturned = { $player } 님이 돌아왔습니다
LogLandPlayedYou = { $you_subject } { $land }{ $from } 플레이했습니다
LogLandPlayed = { $player } 님이 { $land }{ $from } 플레이했습니다
LogCastYou = { $you_subject } { $spell }{ $from } 발동했습니다
LogCast = { $player } 님이 { $spell }{ $from } 발동했습니다
LogAbilityYou = { $you_subject } { $source }의 능력을 스택에 올렸습니다
LogAbility = { $player } 님이 { $source }의 능력을 스택에 올렸습니다
LogActivatedYou = { $you_subject } { $source } 활성화했습니다
LogActivated = { $player } 님이 { $source } 활성화했습니다
LogTriggeredYou = { $source } 능력이 { $you_object } 위해 격발했습니다
LogTriggered = { $source } 능력이 { $player } 님을 위해 격발했습니다
LogLifeNowPoints =
    { $count ->
       *[other] 현재 생명 { $life }점 (이전 { $before }점)
    }
LogCountered = { $spell } 무효화되었습니다
LogDidNotResolve = { $object } 해결되지 않았습니다
LogAbilityDidNotResolve = { $object }의 능력이 해결되지 않았습니다
LogDrewYou = { $you_subject } { $cards } 뽑았습니다
LogDrew = { $player } 님이 { $cards } 뽑았습니다
LogDrewCardsYou =
    { $count ->
       *[other] { $you_subject } 카드 { $count }장을 뽑았습니다
    }
LogDrewCards =
    { $count ->
       *[other] { $player } 님이 카드 { $count }장을 뽑았습니다
    }
LogDiscardedYou = { $you_subject } { $card } 버렸습니다
LogDiscarded = { $player } 님이 { $card } 버렸습니다
LogMovedShuffled = { $object } { $from } { $to } 섞여 들어갔습니다
LogOntoLibraryTopYou = 내 서고 맨 위에
LogOntoLibraryTop = { $player } 님의 서고 맨 위에
LogOntoLibraryBottomYou = 내 서고 맨 밑에
LogOntoLibraryBottom = { $player } 님의 서고 맨 밑에
LogIntoLibraryAtYou = 내 서고 맨 위에서 { $position }번째
LogIntoLibraryAt = { $player } 님의 서고 맨 위에서 { $position }번째
LogFromOwnHand = 그 플레이어의 손에서
LogFromOwnLibrary = 그 플레이어의 서고에서
LogFromOwnGraveyard = 그 플레이어의 무덤에서
LogYouSubject = 나
LogYouObject = 나
LogYouIndirect = 나
LogLostEmptyDrawYou = { $you_subject } 빈 서고에서 카드를 뽑으려 했습니다
LogLostPoisonYou = { $you_subject } 독 카운터가 10개 이상 쌓였습니다
LogLostCommanderDamageYou = { $you_subject } 한 Commander에게 전투피해를 21점 이상 입었습니다
LogLostConcededYou = { $you_subject } 항복했습니다
LogLostEffectYou = 효과로 { $you_object } 패배했습니다
LogMoved = { $object } { $from } { $to } 이동했습니다
LogFromLibraryYou = 내 서고에서
LogFromLibrary = { $player } 님의 서고에서
LogFromHandYou = 내 손에서
LogFromHand = { $player } 님의 손에서
LogFromGraveyardYou = 내 무덤에서
LogFromGraveyard = { $player } 님의 무덤에서
LogFromBattlefield = 전장에서
LogFromExile = 추방 영역에서
LogFromCommand = 커맨드 영역에서
LogIntoLibraryYou = 내 서고로
LogIntoLibrary = { $player } 님의 서고로
LogIntoHandYou = 내 손으로
LogIntoHand = { $player } 님의 손으로
LogIntoGraveyardYou = 내 무덤으로
LogIntoGraveyard = { $player } 님의 무덤으로
LogIntoBattlefield = 전장으로
LogIntoExile = 추방 영역으로
LogIntoCommand = 커맨드 영역으로
LogCreatedYou = { $you_subject } { $token } 만들었습니다
LogCreated = { $player } 님이 { $token } 만들었습니다
LogCombatDamageYou = { $source } { $you_indirect } 전투피해 { $amount }점을 입혔습니다
LogDamageYou = { $source } { $you_indirect } 피해 { $amount }점을 입혔습니다
LogCombatDamage = { $source } { $recipient }에게 전투피해 { $amount }점을 입혔습니다
LogDamage = { $source } { $recipient }에게 피해 { $amount }점을 입혔습니다
LogDamageUnsourcedYou = { $you_subject } 피해 { $amount }점을 입었습니다
LogDamageUnsourced = { $recipient } 피해 { $amount }점을 입었습니다
LogLifePointsYou =
    { $count ->
       *[other] { $you_subject } 생명이 { $life }점이 되었습니다 (이전 { $before }점)
    }
LogLifePoints =
    { $count ->
       *[other] { $player } 님의 생명이 { $life }점이 되었습니다 (이전 { $before }점)
    }
LogPlayerCountersYou = { $you_subject } { $counter } { $count }개가 되었습니다 (이전 { $before }개)
LogPlayerCounters = { $player } 님의 { $counter } { $count }개가 되었습니다 (이전 { $before }개)
LogCountersGot = { $object } { $counter } { $count }개를 얻었습니다
LogCounters = { $object } { $counter } { $count }개가 되었습니다 (이전 { $before }개)
LogCountersPlus =
    { $count ->
       *[other] +{ $power }/+{ $toughness } 카운터
    }
LogCountersMinus =
    { $count ->
       *[other] -{ $power }/-{ $toughness } 카운터
    }
LogCountersLoyalty =
    { $count ->
       *[other] 충성 카운터
    }
LogCountersBore =
    { $count ->
       *[other] 구멍 카운터
    }
LogCountersShield =
    { $count ->
       *[other] 방패 카운터
    }
LogCountersDefense =
    { $count ->
       *[other] 방어 카운터
    }
LogCountersLore =
    { $count ->
       *[other] 서사시 카운터
    }
LogCountersTime =
    { $count ->
       *[other] 시간 카운터
    }
LogCountersAge =
    { $count ->
       *[other] 나이 카운터
    }
LogCountersCharge =
    { $count ->
       *[other] 충전 카운터
    }
LogCountersPoison =
    { $count ->
       *[other] 독 카운터
    }
LogCountersEnergy =
    { $count ->
       *[other] 에너지 카운터
    }
LogCountersRad =
    { $count ->
       *[other] 방사능 카운터
    }
LogCountersFlying =
    { $count ->
       *[other] 비행 카운터
    }
LogCountersShadow =
    { $count ->
       *[other] 음영 카운터
    }
LogCountersIndestructible =
    { $count ->
       *[other] 무적 카운터
    }
LogCountersFirstStrike =
    { $count ->
       *[other] 선제공격 카운터
    }
LogCountersDoubleStrike =
    { $count ->
       *[other] 이단공격 카운터
    }
LogCountersHaste =
    { $count ->
       *[other] 신속 카운터
    }
LogCountersHexproof =
    { $count ->
       *[other] 방호 카운터
    }
LogCountersMenace =
    { $count ->
       *[other] 호전적 카운터
    }
LogCountersReach =
    { $count ->
       *[other] 대공 카운터
    }
LogCountersTrample =
    { $count ->
       *[other] 돌진 카운터
    }
LogCountersVigilance =
    { $count ->
       *[other] 경계 카운터
    }
LogCountersHone =
    { $count ->
       *[other] 연마 카운터
    }
LogCountersLifelink =
    { $count ->
       *[other] 생명연결 카운터
    }
LogCountersDeathtouch =
    { $count ->
       *[other] 치명타 카운터
    }
LogCountersLevel =
    { $count ->
       *[other] 레벨 카운터
    }
