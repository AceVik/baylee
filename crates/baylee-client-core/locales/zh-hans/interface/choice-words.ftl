OptionTogether = { $first }，{ $second }
OptionLoses = 失去{ $ability }
AbilityBanding = 结合
AbilityFlying = 飞行
AbilityFirstStrike = 先攻
AbilityDoubleStrike = 连击
AbilityTrample = 践踏
AbilityHaste = 敏捷
AbilityVigilance = 警戒
AbilityLifelink = 系命
AbilityDeathtouch = 死触
AbilityMenace = 威慑
AbilityReach = 延势
AbilityHexproof = 辟邪
AbilityIndestructible = 不灭
AbilityShadow = 虚影
AbilitySwampwalk = 沼泽行者
AbilityDefender = 守军
AbilityRampage = 狂暴{ $amount }
AbilityProtectionWhite = 反白保护
AbilityProtectionBlue = 反蓝保护
AbilityProtectionBlack = 反黑保护
AbilityProtectionRed = 反红保护
AbilityProtectionGreen = 反绿保护
AbilityProtectionArtifacts = 反神器保护
AbilityProtectionColorless = 反无色保护
AbilityProtectionChosen = 反你所选颜色保护
OptionBaseSize = 基础力量与防御力为{ $power }/{ $toughness }
OptionBasePower = 基础力量为{ $power }
OptionBaseToughness = 基础防御力为{ $toughness }
OptionTap = 横置
OptionUntap = 重置
OptionPutCounters = 放置{ $count }个{ $counter }
OptionRemoveCounters = 移去{ $count }个{ $counter }
OptionDestroyEnchantments = 消灭所有结界
OptionDestroyNonwhiteEnchantments = 消灭所有非白色结界
OptionDestroyLands = 消灭所有地
OptionDestroyCreatures = 消灭所有生物
OptionDestroyGreenCreatures = 消灭所有绿色生物
OptionDestroyWhiteCreatures = 消灭所有白色生物
OptionDamageAttackers = 对每个进行攻击的生物造成{ $amount }点伤害
OptionDamageBlockers = 对每个进行阻挡的生物造成{ $amount }点伤害
OptionColorWord = 更改一个颜色字
OptionLandTypeWord = 更改一个基本地类别
OptionToBattlefield = 移回战场
OptionToHand = 移回其拥有者手上
OptionToLibraryTop = 置于其拥有者的牌库顶
OptionToLibraryBottom = 置于其拥有者的牌库底
OptionCreateToken = 派出一个{ $token }衍生物
OptionEnergy = 获得{ $amount }点能量
OptionPlayExiled = 本回合中可以使用该放逐牌
OptionRevealLand = 展示牌直到展示出地牌
OptionRevealNonland = 展示牌直到展示出非地牌
OptionSacrificeLand = 牺牲一个地
OptionSacrificeFood = 牺牲一个食品
OptionSacrificeNonland = 牺牲一个非地永久物
OptionSacrificeOtherNonland = 牺牲另一个非地永久物
OptionDiscardCreature = 弃一张生物牌
OptionDiscardNonland = 弃一张非地牌
OptionLoseLife = 失去{ $amount }点生命
OptionTakeDamage = 受到{ $amount }点伤害
OptionPayNothing = 什么都不支付
OptionErupt = 牺牲它：对每个不具飞行异能的生物和每位牌手造成伤害，数量等同于其上的{ $counter }
OptionSacrificeSelf = 牺牲它
# Arguments: count
OptionHandToTop =
    { $count ->
       *[other] 将 { $count } 张手牌置于你的牌库顶
    }
# Arguments: count
OptionHandToBottom =
    { $count ->
       *[other] 将 { $count } 张手牌置于你的牌库底
    }
# Counters something enters with: "1 menace counter".
# Arguments: count, counter
OptionWithCounters = { $count }个{ $counter }
