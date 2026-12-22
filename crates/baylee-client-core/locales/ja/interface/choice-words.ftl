OptionTogether = { $first }、{ $second }
OptionLoses = { $ability }を失う
AbilityBanding = バンド
AbilityFlying = 飛行
AbilityFirstStrike = 先制攻撃
AbilityDoubleStrike = 二段攻撃
AbilityTrample = トランプル
AbilityHaste = 速攻
AbilityVigilance = 警戒
AbilityLifelink = 絆魂
AbilityDeathtouch = 接死
AbilityMenace = 威迫
AbilityReach = 到達
AbilityHexproof = 呪禁
AbilityIndestructible = 破壊不能
AbilityShadow = シャドー
AbilitySwampwalk = 沼渡り
AbilityDefender = 防衛
AbilityRampage = ランページ{ $amount }
AbilityProtectionWhite = プロテクション（白）
AbilityProtectionBlue = プロテクション（青）
AbilityProtectionBlack = プロテクション（黒）
AbilityProtectionRed = プロテクション（赤）
AbilityProtectionGreen = プロテクション（緑）
AbilityProtectionArtifacts = プロテクション（アーティファクト）
AbilityProtectionColorless = プロテクション（無色）
AbilityProtectionChosen = プロテクション（自分が選んだ色）
OptionBaseSize = 基本のパワーとタフネスは{ $power }/{ $toughness }
OptionBasePower = 基本のパワーは{ $power }
OptionBaseToughness = 基本のタフネスは{ $toughness }
OptionTap = タップする
OptionUntap = アンタップする
OptionPutCounters = { $counter }を{ $count }個置く
OptionRemoveCounters = { $counter }を{ $count }個取り除く
OptionDestroyEnchantments = すべてのエンチャントを破壊する
OptionDestroyNonwhiteEnchantments = 白でないすべてのエンチャントを破壊する
OptionDestroyLands = すべての土地を破壊する
OptionDestroyCreatures = すべてのクリーチャーを破壊する
OptionDestroyGreenCreatures = すべての緑のクリーチャーを破壊する
OptionDestroyWhiteCreatures = すべての白のクリーチャーを破壊する
OptionDamageAttackers = 各攻撃クリーチャーに{ $amount }点のダメージ
OptionDamageBlockers = 各ブロック・クリーチャーに{ $amount }点のダメージ
OptionColorWord = 色の単語１つを変更する
OptionLandTypeWord = 基本土地タイプ１つを変更する
OptionToBattlefield = 戦場に戻す
OptionToHand = オーナーの手札に戻す
OptionToLibraryTop = オーナーのライブラリーの一番上に置く
OptionToLibraryBottom = オーナーのライブラリーの一番下に置く
OptionCreateToken = { $token }・トークン１つを生成する
OptionEnergy = エネルギー{ $amount }個を得る
OptionPlayExiled = 追放したカードをこのターンにプレイしてもよい
OptionRevealLand = 土地カードが出るまで公開する
OptionRevealNonland = 土地でないカードが出るまで公開する
OptionSacrificeLand = 土地１つを生け贄に捧げる
OptionSacrificeFood = 食物１つを生け贄に捧げる
OptionSacrificeNonland = 土地でないパーマネント１つを生け贄に捧げる
OptionSacrificeOtherNonland = 土地でない他のパーマネント１つを生け贄に捧げる
OptionDiscardCreature = クリーチャー・カード１枚を捨てる
OptionDiscardNonland = 土地でないカード１枚を捨てる
OptionLoseLife = { $amount }点のライフを失う
OptionTakeDamage = { $amount }点のダメージを受ける
OptionPayNothing = 何も支払わない
OptionErupt = 生け贄に捧げる：飛行を持たない各クリーチャーと各プレイヤーに、上の{ $counter }の数に等しいダメージ
OptionSacrificeSelf = 生け贄に捧げる
# Arguments: count
OptionHandToTop =
    { $count ->
       *[other] 手札のカード{ $count }枚をライブラリーの一番上に置く
    }
# Arguments: count
OptionHandToBottom =
    { $count ->
       *[other] 手札のカード{ $count }枚をライブラリーの一番下に置く
    }
# Counters something enters with: "1 menace counter".
# Arguments: count, counter
OptionWithCounters = { $counter }{ $count }個
