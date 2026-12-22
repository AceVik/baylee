OptionTogether = { $first }, { $second }
OptionLoses = { $ability } 상실
AbilityBanding = 결속
AbilityFlying = 비행
AbilityFirstStrike = 선제공격
AbilityDoubleStrike = 이단공격
AbilityTrample = 돌진
AbilityHaste = 신속
AbilityVigilance = 경계
AbilityLifelink = 생명연결
AbilityDeathtouch = 치명타
AbilityMenace = 호전적
AbilityReach = 대공
AbilityHexproof = 방호
AbilityIndestructible = 무적
AbilityShadow = 음영
AbilitySwampwalk = 늪잠입
AbilityDefender = 수비태세
AbilityRampage = 광포 { $amount }
AbilityProtectionWhite = 백색으로부터 보호
AbilityProtectionBlue = 청색으로부터 보호
AbilityProtectionBlack = 흑색으로부터 보호
AbilityProtectionRed = 적색으로부터 보호
AbilityProtectionGreen = 녹색으로부터 보호
AbilityProtectionArtifacts = 마법물체로부터 보호
AbilityProtectionColorless = 무색으로부터 보호
AbilityProtectionChosen = 내가 선택한 색으로부터 보호
OptionBaseSize = 기본 공격력 및 방어력 { $power }/{ $toughness }
OptionBasePower = 기본 공격력 { $power }
OptionBaseToughness = 기본 방어력 { $toughness }
OptionTap = 탭
OptionUntap = 언탭
OptionPutCounters = { $counter } { $count }개 올려놓기
OptionRemoveCounters = { $counter } { $count }개 제거
OptionDestroyEnchantments = 모든 부여마법 파괴
OptionDestroyNonwhiteEnchantments = 백색이 아닌 모든 부여마법 파괴
OptionDestroyLands = 모든 대지 파괴
OptionDestroyCreatures = 모든 생물 파괴
OptionDestroyGreenCreatures = 모든 녹색 생물 파괴
OptionDestroyWhiteCreatures = 모든 백색 생물 파괴
OptionDamageAttackers = 공격 중인 각 생물에게 피해 { $amount }점
OptionDamageBlockers = 방어 중인 각 생물에게 피해 { $amount }점
OptionColorWord = 색 단어 하나 변경
OptionLandTypeWord = 기본 대지 유형 하나 변경
OptionToBattlefield = 전장으로 되돌리기
OptionToHand = 소유자의 손으로 되돌리기
OptionToLibraryTop = 소유자의 서고 맨 위에 놓기
OptionToLibraryBottom = 소유자의 서고 맨 밑에 놓기
OptionCreateToken = { $token } 토큰 한 개 만들기
OptionEnergy = 에너지 { $amount }개 얻기
OptionPlayExiled = 추방된 카드를 이 턴에 플레이할 수 있음
OptionRevealLand = 대지 카드가 나올 때까지 공개
OptionRevealNonland = 대지가 아닌 카드가 나올 때까지 공개
OptionSacrificeLand = 대지 한 개 희생
OptionSacrificeFood = 음식 한 개 희생
OptionSacrificeNonland = 대지가 아닌 지속물 한 개 희생
OptionSacrificeOtherNonland = 대지가 아닌 다른 지속물 한 개 희생
OptionDiscardCreature = 생물 카드 한 장 버리기
OptionDiscardNonland = 대지가 아닌 카드 한 장 버리기
OptionLoseLife = 생명 { $amount }점 잃기
OptionTakeDamage = 피해 { $amount }점 받기
OptionPayNothing = 아무것도 지불하지 않기
OptionErupt = 희생: 비행이 없는 각 생물과 각 플레이어에게 { $counter } 수만큼 피해
OptionSacrificeSelf = 희생
# Arguments: count
OptionHandToTop =
    { $count ->
       *[other] 손에 있는 카드 { $count }장을 서고 맨 위에 놓기
    }
# Arguments: count
OptionHandToBottom =
    { $count ->
       *[other] 손에 있는 카드 { $count }장을 서고 맨 밑에 놓기
    }
# Counters something enters with: "1 menace counter".
# Arguments: count, counter
OptionWithCounters = { $counter } { $count }개
