OptionTogether = { $first }，{ $second }
OptionLoses = 失去{ $ability }
AbilityBanding = 結合
AbilityFlying = 飛行
AbilityFirstStrike = 先攻
AbilityDoubleStrike = 連擊
AbilityTrample = 踐踏
AbilityHaste = 敏捷
AbilityVigilance = 警戒
AbilityLifelink = 繫命
AbilityDeathtouch = 死觸
AbilityMenace = 威懾
AbilityReach = 延勢
AbilityHexproof = 辟邪
AbilityIndestructible = 不滅
AbilityShadow = 虛影
AbilitySwampwalk = 沼澤行者
AbilityDefender = 守軍
AbilityRampage = 狂暴{ $amount }
AbilityProtectionWhite = 反白保護
AbilityProtectionBlue = 反藍保護
AbilityProtectionBlack = 反黑保護
AbilityProtectionRed = 反紅保護
AbilityProtectionGreen = 反綠保護
AbilityProtectionArtifacts = 反神器保護
AbilityProtectionColorless = 反無色保護
AbilityProtectionChosen = 反你所選顏色保護
OptionBaseSize = 基礎力量與防禦力為{ $power }/{ $toughness }
OptionBasePower = 基礎力量為{ $power }
OptionBaseToughness = 基礎防禦力為{ $toughness }
OptionTap = 橫置
OptionUntap = 重置
OptionPutCounters = 放置{ $count }個{ $counter }
OptionRemoveCounters = 移去{ $count }個{ $counter }
OptionDestroyEnchantments = 消滅所有結界
OptionDestroyNonwhiteEnchantments = 消滅所有非白色結界
OptionDestroyLands = 消滅所有地
OptionDestroyCreatures = 消滅所有生物
OptionDestroyGreenCreatures = 消滅所有綠色生物
OptionDestroyWhiteCreatures = 消滅所有白色生物
OptionDamageAttackers = 對每個進行攻擊的生物造成{ $amount }點傷害
OptionDamageBlockers = 對每個進行阻擋的生物造成{ $amount }點傷害
OptionColorWord = 更改一個顏色字
OptionLandTypeWord = 更改一個基本地類別
OptionToBattlefield = 移回戰場
OptionToHand = 移回其擁有者手上
OptionToLibraryTop = 置於其擁有者的牌庫頂
OptionToLibraryBottom = 置於其擁有者的牌庫底
OptionCreateToken = 派出一個{ $token }衍生物
OptionEnergy = 獲得{ $amount }點能量
OptionPlayExiled = 本回合中可以使用該放逐牌
OptionRevealLand = 展示牌直到展示出地牌
OptionRevealNonland = 展示牌直到展示出非地牌
OptionSacrificeLand = 犧牲一個地
OptionSacrificeFood = 犧牲一個食品
OptionSacrificeNonland = 犧牲一個非地永久物
OptionSacrificeOtherNonland = 犧牲另一個非地永久物
OptionDiscardCreature = 棄一張生物牌
OptionDiscardNonland = 棄一張非地牌
OptionLoseLife = 失去{ $amount }點生命
OptionTakeDamage = 受到{ $amount }點傷害
OptionPayNothing = 什麼都不支付
OptionErupt = 犧牲它：對每個不具飛行異能的生物和每位牌手造成傷害，數量等同於其上的{ $counter }
OptionSacrificeSelf = 犧牲它
# Arguments: count
OptionHandToTop =
    { $count ->
       *[other] 將 { $count } 張手牌置於你的牌庫頂
    }
# Arguments: count
OptionHandToBottom =
    { $count ->
       *[other] 將 { $count } 張手牌置於你的牌庫底
    }
# Counters something enters with: "1 menace counter".
# Arguments: count, counter
OptionWithCounters = { $count }個{ $counter }
