LogReturned = { $player }が戻った
LogLandPlayedYou = { $you_subject }が{ $land }をプレイした{ $from }
LogLandPlayed = { $player }が{ $land }をプレイした{ $from }
LogCastYou = { $you_subject }が{ $spell }を唱えた{ $from }
LogCast = { $player }が{ $spell }を唱えた{ $from }
LogAbilityYou = { $you_subject }が{ $source }の能力をスタックに置いた
LogAbility = { $player }が{ $source }の能力をスタックに置いた
LogActivatedYou = { $you_subject }が{ $source }を起動した
LogActivated = { $player }が{ $source }を起動した
LogTriggeredYou = { $you_object }の{ $source }が誘発した
LogTriggered = { $player }の{ $source }が誘発した
LogLifeNowPoints =
    { $count ->
       *[other] ライフ{ $life }点（変更前{ $before }）
    }
LogCountered = { $spell }は打ち消された
LogDidNotResolve = { $object }は解決されなかった
LogAbilityDidNotResolve = { $object }の能力は解決されなかった
LogDrewYou = { $you_subject }が{ $cards }を引いた
LogDrew = { $player }が{ $cards }を引いた
LogDrewCardsYou =
    { $count ->
       *[other] { $you_subject }がカードを{ $count }枚引いた
    }
LogDrewCards =
    { $count ->
       *[other] { $player }がカードを{ $count }枚引いた
    }
LogDiscardedYou = { $you_subject }が{ $card }を捨てた
LogDiscarded = { $player }が{ $card }を捨てた
LogMovedShuffled = { $object }を{ $from }から{ $to }へ切り直して入れた
LogOntoLibraryTopYou = あなたのライブラリーの一番上に
LogOntoLibraryTop = { $player }のライブラリーの一番上に
LogOntoLibraryBottomYou = あなたのライブラリーの一番下に
LogOntoLibraryBottom = { $player }のライブラリーの一番下に
LogIntoLibraryAtYou = あなたのライブラリーの上から{ $position }番目に
LogIntoLibraryAt = { $player }のライブラリーの上から{ $position }番目に
LogFromOwnHand = その手札から
LogFromOwnLibrary = そのライブラリーから
LogFromOwnGraveyard = その墓地から
LogYouSubject = あなた
LogYouObject = あなた
LogYouIndirect = あなた
LogLostEmptyDrawYou = { $you_subject }は空のライブラリーからカードを引こうとした
LogLostPoisonYou = { $you_subject }は毒カウンターを10個以上持っていた
LogLostCommanderDamageYou = { $you_subject }は1体の統率者から21点以上の戦闘ダメージを受けた
LogLostConcededYou = { $you_subject }は投了した
LogLostEffectYou = 効果によって{ $you_object }は敗北した
LogMoved = { $object }が{ $from }から{ $to }に移動した
LogFromLibraryYou = あなたのライブラリー
LogFromLibrary = { $player }のライブラリー
LogFromHandYou = あなたの手札
LogFromHand = { $player }の手札
LogFromGraveyardYou = あなたの墓地
LogFromGraveyard = { $player }の墓地
LogFromBattlefield = 戦場
LogFromExile = 追放領域
LogFromCommand = 統率領域
LogIntoLibraryYou = あなたのライブラリー
LogIntoLibrary = { $player }のライブラリー
LogIntoHandYou = あなたの手札
LogIntoHand = { $player }の手札
LogIntoGraveyardYou = あなたの墓地
LogIntoGraveyard = { $player }の墓地
LogIntoBattlefield = 戦場
LogIntoExile = 追放領域
LogIntoCommand = 統率領域
LogCreatedYou = { $you_subject }が{ $token }を生成した
LogCreated = { $player }が{ $token }を生成した
LogCombatDamageYou = { $source }が{ $you_indirect }に{ $amount }点の戦闘ダメージを与えた
LogDamageYou = { $source }が{ $you_indirect }に{ $amount }点のダメージを与えた
LogCombatDamage = { $source }が{ $recipient }に{ $amount }点の戦闘ダメージを与えた
LogDamage = { $source }が{ $recipient }に{ $amount }点のダメージを与えた
LogDamageUnsourcedYou = { $you_subject }は{ $amount }点のダメージを受けた
LogDamageUnsourced = { $recipient }は{ $amount }点のダメージを受けた
LogLifePointsYou =
    { $count ->
       *[other] { $you_subject }のライフが{ $life }点になった（変更前{ $before }）
    }
LogLifePoints =
    { $count ->
       *[other] { $player }のライフが{ $life }点になった（変更前{ $before }）
    }
LogPlayerCountersYou = { $you_subject }の{ $counter }が{ $count }個になった（変更前{ $before }）
LogPlayerCounters = { $player }の{ $counter }が{ $count }個になった（変更前{ $before }）
LogCountersGot = { $object }が{ $counter }を{ $count }個得た
LogCounters = { $object }の{ $counter }が{ $count }個になった（変更前{ $before }）
LogCountersPlus =
    { $count ->
       *[other] +{ $power }/+{ $toughness }カウンター
    }
LogCountersMinus =
    { $count ->
       *[other] -{ $power }/-{ $toughness }カウンター
    }
LogCountersLoyalty =
    { $count ->
       *[other] 忠誠カウンター
    }
LogCountersBore =
    { $count ->
       *[other] 掘削カウンター
    }
LogCountersShield =
    { $count ->
       *[other] 盾カウンター
    }
LogCountersDefense =
    { $count ->
       *[other] 守備カウンター
    }
LogCountersLore =
    { $count ->
       *[other] loreカウンター
    }
LogCountersTime =
    { $count ->
       *[other] 時間カウンター
    }
LogCountersAge =
    { $count ->
       *[other] 経年カウンター
    }
LogCountersCharge =
    { $count ->
       *[other] 蓄積カウンター
    }
LogCountersPoison =
    { $count ->
       *[other] 毒カウンター
    }
LogCountersEnergy =
    { $count ->
       *[other] エネルギー・カウンター
    }
LogCountersRad =
    { $count ->
       *[other] 放射線カウンター
    }
LogCountersFlying =
    { $count ->
       *[other] 飛行カウンター
    }
LogCountersShadow =
    { $count ->
       *[other] シャドー・カウンター
    }
LogCountersIndestructible =
    { $count ->
       *[other] 破壊不能カウンター
    }
LogCountersFirstStrike =
    { $count ->
       *[other] 先制攻撃カウンター
    }
LogCountersDoubleStrike =
    { $count ->
       *[other] 二段攻撃カウンター
    }
LogCountersHaste =
    { $count ->
       *[other] 速攻カウンター
    }
LogCountersHexproof =
    { $count ->
       *[other] 呪禁カウンター
    }
LogCountersMenace =
    { $count ->
       *[other] 威迫カウンター
    }
LogCountersReach =
    { $count ->
       *[other] 到達カウンター
    }
LogCountersTrample =
    { $count ->
       *[other] トランプル・カウンター
    }
LogCountersVigilance =
    { $count ->
       *[other] 警戒カウンター
    }
LogCountersHone =
    { $count ->
       *[other] 研鑽カウンター
    }
LogCountersLifelink =
    { $count ->
       *[other] 絆魂カウンター
    }
LogCountersDeathtouch =
    { $count ->
       *[other] 接死カウンター
    }
LogCountersLevel =
    { $count ->
       *[other] レベル・カウンター
    }
