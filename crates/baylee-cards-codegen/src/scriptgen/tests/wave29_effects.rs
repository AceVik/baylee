use super::*;

fn w29_cats() -> SubtypeCatalogs {
    let mut c = SubtypeCatalogs {
        creature: vec!["Goblin".into(), "Spirit".into(), "Wizard".into()],
        planeswalker: vec!["Gideon".into()],
        artifact: vec!["Clue".into()],
        land: vec!["Forest".into(), "Island".into(), "Mountain".into()],
        ..SubtypeCatalogs::default()
    };
    c.normalize();
    c
}

fn read_w29(src: &str) -> CardBody {
    let script = parse(src);
    let cats = w29_cats();
    transcode(&script, &cats, None)
        .unwrap_or_else(|| panic!("expected transcode to accept:\n{src}"))
}

fn refused_w29(src: &str) -> bool {
    let script = parse(src);
    let cats = w29_cats();
    transcode(&script, &cats, None).is_none()
}

#[test]
fn wave29_effects_self_blink_delayed_returns_and_guards() {
    // 1. Plain end-step self-blink with `RememberObjects$ Remembered`.
    let plain = read_w29(
        "Name:MistShifter\nManaCost:2 U\nTypes:Creature Shapeshifter\nPT:3/3\n\
         A:AB$ ChangeZone | Cost$ U | Defined$ Self | Origin$ Battlefield | Destination$ Exile | \
         RememberChanged$ True | SubAbility$ DelTrig\n\
         SVar:DelTrig:DB$ DelayedTrigger | Mode$ Phase | Phase$ End of Turn | Execute$ TrigReturn | \
         ConditionDefined$ Remembered | ConditionPresent$ Card | RememberObjects$ Remembered\n\
         SVar:TrigReturn:DB$ ChangeZone | Defined$ DelayTriggerRememberedLKI | Origin$ Exile | \
         Destination$ Battlefield\n\
         Oracle:{U}: Exile MistShifter. Return it to the battlefield under its owner's control at the beginning of the next end step.",
    );
    let ab = &plain.abilities[0];
    assert!(
        ab.contains("Effect::ExileSource")
            && ab.contains("TriggerRemember::EachExiledThisWay")
            && ab.contains("expected_origin: Some(ZoneRef::Exile)")
            && ab.contains("owner_control: true")
            && ab.contains("tapped: false"),
        "{ab}"
    );

    // 2. Tapped self-blink return.
    let tapped = read_w29(
        "Name:TideDrifter\nManaCost:4 U U\nTypes:Creature Serpent\nPT:5/5\n\
         A:AB$ ChangeZone | Cost$ Discard<2/Card> | Defined$ Self | Origin$ Battlefield | Destination$ Exile | \
         RememberChanged$ True | SubAbility$ DelTrig\n\
         SVar:DelTrig:DB$ DelayedTrigger | Mode$ Phase | Phase$ End of Turn | Execute$ TrigReturn | \
         RememberObjects$ Remembered\n\
         SVar:TrigReturn:DB$ ChangeZone | Defined$ DelayTriggerRememberedLKI | Origin$ Exile | \
         Destination$ Battlefield | Tapped$ True\n\
         Oracle:Discard two cards: Exile TideDrifter. Return it to the battlefield tapped under its owner's control at the beginning of the next end step.",
    );
    assert!(
        tapped.abilities[0].contains("tapped: true")
            && tapped.abilities[0].contains("owner_control: true"),
        "{}",
        tapped.abilities[0]
    );

    // 3. Upkeep self-blink with `Origin$ Exile,Command` and permanent Haste follow-up `Pump`.
    let council = read_w29(
        "Name:NightCouncil\nManaCost:2 W B\nTypes:Legendary Creature Spirit\nPT:4/4\n\
         T:Mode$ Phase | Phase$ End of Turn | ValidPlayer$ You | TriggerZones$ Battlefield | \
         OptionalDecider$ You | Execute$ TrigExile\n\
         SVar:TrigExile:DB$ ChangeZone | Defined$ Self | Origin$ Battlefield | Destination$ Exile | \
         RememberChanged$ True | SubAbility$ DelTrig\n\
         SVar:DelTrig:DB$ DelayedTrigger | Mode$ Phase | Phase$ Upkeep | ValidPlayer$ You | \
         Execute$ Ret | ConditionDefined$ Remembered | ConditionPresent$ Card | RememberObjects$ Remembered\n\
         SVar:Ret:DB$ ChangeZone | Defined$ DelayTriggerRememberedLKI | Origin$ Exile,Command | \
         Destination$ Battlefield | SubAbility$ GrantHaste\n\
         SVar:GrantHaste:DB$ Pump | Defined$ Remembered | KW$ Haste | Duration$ Permanent\n\
         Oracle:At the beginning of your end step, you may exile NightCouncil. If you do, return it to the battlefield under its owner's control at the beginning of your next upkeep. It gains haste.",
    );
    let cb = &council.abilities[0];
    assert!(
        cb.contains("DelayedStep::Upkeep")
            && cb.contains("whose: Some(PlayerRel::You)")
            && cb.contains("Modifier::GrantKeyword(Keyword::Haste)")
            && cb.contains("duration: Duration::Indefinitely"),
        "{cb}"
    );

    // 4. Soundness guards: missing `GainControl$ True` against "under your control" text must refuse;
    //    `RememberObjects$ RememberedLKI` must stay refused; non-Haste follow-up pump must refuse.
    assert!(refused_w29(
        "Name:MismatchedControl\nManaCost:2 U U\nTypes:Creature Sphinx\nPT:4/3\n\
         A:AB$ ChangeZone | Cost$ U | Defined$ Self | Origin$ Battlefield | Destination$ Exile | \
         RememberChanged$ True | SubAbility$ DelTrig\n\
         SVar:DelTrig:DB$ DelayedTrigger | Mode$ Phase | Phase$ End of Turn | Execute$ TrigReturn | \
         RememberObjects$ Remembered\n\
         SVar:TrigReturn:DB$ ChangeZone | Defined$ DelayTriggerRememberedLKI | Origin$ Exile | \
         Destination$ Battlefield\n\
         Oracle:{U}: Exile MismatchedControl. Return it to the battlefield under your control at the beginning of the next end step."
    ));
    assert!(refused_w29(
        "Name:BadRemLki\nManaCost:2 U\nTypes:Creature\nPT:2/2\n\
         A:AB$ ChangeZone | Cost$ U | Defined$ Self | Origin$ Battlefield | Destination$ Exile | \
         RememberChanged$ True | SubAbility$ DelTrig\n\
         SVar:DelTrig:DB$ DelayedTrigger | Mode$ Phase | Phase$ End of Turn | Execute$ TrigReturn | \
         RememberObjects$ RememberedLKI\n\
         SVar:TrigReturn:DB$ ChangeZone | Defined$ DelayTriggerRememberedLKI | Origin$ Exile | \
         Destination$ Battlefield"
    ));
    assert!(refused_w29(
        "Name:BadFollowupPump\nManaCost:2 W B\nTypes:Creature\nPT:2/2\n\
         A:AB$ ChangeZone | Cost$ W | Defined$ Self | Origin$ Battlefield | Destination$ Exile | \
         RememberChanged$ True | SubAbility$ DelTrig\n\
         SVar:DelTrig:DB$ DelayedTrigger | Mode$ Phase | Phase$ End of Turn | Execute$ Ret | \
         RememberObjects$ Remembered\n\
         SVar:Ret:DB$ ChangeZone | Defined$ DelayTriggerRememberedLKI | Origin$ Exile | \
         Destination$ Battlefield | SubAbility$ BadPump\n\
         SVar:BadPump:DB$ Pump | Defined$ Remembered | KW$ Flying | Duration$ Permanent"
    ));
}

#[test]
fn wave29_effects_redirect_graveyard_exile_hidden_and_emblem_replacements() {
    // 1. Attached-host full damage redirection to enchanted creature for you & your permanents.
    let aegis = read_w29(
        "Name:ShieldedAegis\nManaCost:1 W\nTypes:Enchantment Aura\nK:Flash\nK:Enchant:Creature.YouCtrl\n\
         T:Mode$ ChangesZone | Origin$ Any | Destination$ Battlefield | ValidCard$ Card.Self | Execute$ TrigRedir\n\
         SVar:TrigRedir:DB$ Effect | RememberObjects$ Enchanted | Duration$ EndOfTurn | ReplacementEffects$ RRedir\n\
         SVar:RRedir:Event$ DamageDone | ValidTarget$ You,Permanent.YouCtrl | DamageTarget$ Remembered | ReplaceWith$ DmgRedir\n\
         SVar:DmgRedir:DB$ ReplaceEffect | VarName$ Affected | VarValue$ Remembered | VarType$ Card",
    );
    assert!(
        aegis.abilities.iter().any(|a| {
            a.contains("Filter::AttachedToBySource")
                && a.contains("Modifier::RedirectDamageToAffected")
                && a.contains("DamageRecipients::PlayersOrTheirPermanents(PlayerRel::You)")
                && a.contains("combat_only: false")
        }),
        "{:?}",
        aegis.abilities
    );
    // Refusal guard: narrower recipient set (`You,Creature.YouCtrl`) must stay refused.
    assert!(refused_w29(
        "Name:NarrowAegis\nManaCost:1 W\nTypes:Enchantment Aura\nK:Enchant:Creature.YouCtrl\n\
         T:Mode$ ChangesZone | Origin$ Any | Destination$ Battlefield | ValidCard$ Card.Self | Execute$ TrigRedir\n\
         SVar:TrigRedir:DB$ Effect | RememberObjects$ Enchanted | Duration$ EndOfTurn | ReplacementEffects$ RRedir\n\
         SVar:RRedir:Event$ DamageDone | ValidTarget$ You,Creature.YouCtrl | DamageTarget$ Remembered | ReplaceWith$ DmgRedir\n\
         SVar:DmgRedir:DB$ ReplaceEffect | VarName$ Affected | VarValue$ Remembered | VarType$ Card"
    ));

    // 2. Room UnlockDoor granting graveyard nonland spell-casting + exile-instead replacement.
    let cellar = read_w29(
        "Name:QuietHall\nManaCost:2 G\nTypes:Enchantment Room\n\
         S:Mode$ Continuous | Affected$ Land.YouOwn | MayPlay$ True | AffectedZone$ Graveyard\n\
         AlternateMode:Split\n\n\
         ALTERNATE\n\n\
         Name:HiddenCellar\nManaCost:3 G G\nTypes:Enchantment Room\n\
         T:Mode$ UnlockDoor | ValidPlayer$ You | ValidCard$ Card.Self | ThisDoor$ True | Execute$ TrigPlay | \
         TriggerDescription$ When you unlock this door, you may cast spells from your graveyard this turn, and if a card would be put into your graveyard from anywhere this turn, exile it instead.\n\
         SVar:TrigPlay:DB$ Effect | ReplacementEffects$ GraveToExile | StaticAbilities$ STPlay | AINoRecursiveCheck$ True\n\
         SVar:STPlay:Mode$ Continuous | Affected$ Card.YouCtrl+nonLand | AffectedZone$ Graveyard | MayPlay$ True\n\
         SVar:GraveToExile:Event$ Moved | ActiveZones$ Command | Destination$ Graveyard | ValidCard$ Card.!token+YouOwn | ReplaceWith$ Exile\n\
         SVar:Exile:DB$ ChangeZone | Hidden$ True | Origin$ All | Destination$ Exile | Defined$ ReplacedCard",
    );
    let back = cellar.back.as_ref().expect("room back face");
    assert!(
        back.abilities[0].contains("Modifier::CastSpellsFromGraveyard")
            && back.abilities[0].contains("Modifier::ExileInsteadOfYourGraveyard"),
        "{}",
        back.abilities[0]
    );
    // Refusal guard: `Card.YouOwn` (which allows playing lands too) must refuse.
    assert!(refused_w29(
        "Name:BadGraveSpell\nManaCost:3 B\nTypes:Sorcery\n\
         A:SP$ Effect | ReplacementEffects$ GraveToExile | StaticAbilities$ STPlay\n\
         SVar:STPlay:Mode$ Continuous | Affected$ Card.YouOwn | AffectedZone$ Graveyard | MayPlay$ True\n\
         SVar:GraveToExile:Event$ Moved | ActiveZones$ Command | Destination$ Graveyard | ValidCard$ Card.!token+YouOwn | ReplaceWith$ Exile\n\
         SVar:Exile:DB$ ChangeZone | Hidden$ True | Origin$ All | Destination$ Exile | Defined$ ReplacedCard"
    ));

    // 3. `Effect` with `AddHiddenKeyword$` block/attack lock and `CantAttack,CantBlock,CantBeActivated`.
    let lock = read_w29(
        "Name:StasisWave\nManaCost:2 U\nTypes:Instant\n\
         A:SP$ Effect | ValidTgts$ Creature | RememberObjects$ Targeted | StaticAbilities$ NoBlock,FullLock\n\
         SVar:NoBlock:Mode$ Continuous | Affected$ Card.IsRemembered | AddHiddenKeyword$ CARDNAME can't block.\n\
         SVar:FullLock:Mode$ CantAttack,CantBlock,CantBeActivated | ValidCard$ Card.IsRemembered",
    );
    assert!(
        lock.abilities[0].contains("Modifier::CantBlock(&Filter::Any)")
            && lock.abilities[0].contains("Modifier::CantAttack")
            && lock.abilities[0].contains("Modifier::CantActivate"),
        "{}",
        lock.abilities[0]
    );
    assert!(refused_w29(
        "Name:UnknownHidden\nManaCost:1 U\nTypes:Instant\n\
         A:SP$ Effect | ValidTgts$ Creature | RememberObjects$ Targeted | StaticAbilities$ Bad\n\
         SVar:Bad:Mode$ Continuous | Affected$ Card.IsRemembered | AddHiddenKeyword$ CARDNAME phases out."
    ));
}

#[test]
fn wave29_effects_damage_aliases_and_emblem_replacements() {
    // 4. Damage multiplier aliases: `Card.YouCtrl,Emblem.YouCtrl` & `Permanent.OppCtrl,Opponent`.
    let tripler = read_w29(
        "Name:CrimsonSurge\nManaCost:2 R\nTypes:Sorcery\n\
         A:SP$ Effect | ReplacementEffects$ RTriple\n\
         SVar:RTriple:Event$ DamageDone | ActiveZones$ Command | ValidSource$ Card.YouCtrl,Emblem.YouCtrl | \
         ValidTarget$ Permanent.OppCtrl,Opponent | ReplaceWith$ Dmg3\n\
         SVar:Dmg3:DB$ ReplaceEffect | VarName$ DamageAmount | VarValue$ X\n\
         SVar:X:ReplaceCount$DamageAmount/Times.3",
    );
    assert!(
        tripler.abilities[0].contains("Modifier::MultiplyDamageFrom")
            && tripler.abilities[0].contains("factor: 3")
            && tripler.abilities[0]
                .contains("DamageRecipients::PlayersOrTheirPermanents(PlayerRel::EachOpponent)"),
        "{}",
        tripler.abilities[0]
    );

    // 5. Command-zone emblems with `ReplacementEffects$` (`GameLoss`/`GameWin` and `LifeReduced`).
    let pact_emblem = read_w29(
        "Name:OathWalker\nManaCost:1 W W\nTypes:Legendary Planeswalker Gideon\nLoyalty:3\n\
         A:AB$ Effect | Cost$ AddCounter<0/LOYALTY> | Planeswalker$ True | Name$ Emblem — OathWalker | \
         ReplacementEffects$ NoLose,NoWin | Duration$ Permanent | Stackable$ False\n\
         SVar:NoLose:Event$ GameLoss | ValidPlayer$ You | Layer$ CantHappen | IsPresent$ Planeswalker.Gideon+YouCtrl\n\
         SVar:NoWin:Event$ GameWin | ValidPlayer$ Opponent | Layer$ CantHappen | IsPresent$ Planeswalker.Gideon+YouCtrl | Secondary$ True",
    );
    assert!(
        pact_emblem.abilities[0].contains("Effect::CreateEmblem")
            && pact_emblem.abilities[0].contains("Modifier::NamedPlayersCantLose(PlayerRel::You)")
            && pact_emblem.abilities[0]
                .contains("Modifier::PlayersCantWin(PlayerRel::EachOpponent)")
            && pact_emblem.abilities[0].contains("Condition::ControlCount"),
        "{}",
        pact_emblem.abilities[0]
    );

    let floor_emblem = read_w29(
        "Name:RadiantWalker\nManaCost:2 W W\nTypes:Legendary Planeswalker\nLoyalty:4\n\
         A:AB$ Effect | Cost$ SubCounter<6/LOYALTY> | Planeswalker$ True | Name$ Emblem — RadiantWalker | \
         Image$ emblem_radiant | ReplacementEffects$ Floor | Duration$ Permanent | Stackable$ False\n\
         SVar:Floor:Event$ LifeReduced | ValidPlayer$ You.lifeGE1 | Result$ LT1 | IsDamage$ True | \
         IsPresent$ Creature.YouCtrl | ReplaceWith$ ReduceLoss\n\
         SVar:ReduceLoss:DB$ ReplaceEffect | VarName$ Amount | VarValue$ X\n\
         SVar:X:ReplaceCount$Amount/LimitMax.Diff\n\
         SVar:Diff:Count$YourLifeTotal/Minus.1",
    );
    assert!(
        floor_emblem.abilities[0].contains("Effect::CreateEmblem")
            && floor_emblem.abilities[0].contains(
                "static_ability!(Filter::Any, Modifier::DamageLifeLossFloor { players: PlayerRel::You, minimum: 1 }"
            )
            && !floor_emblem.abilities[0].contains("Filter::This"),
        "{}",
        floor_emblem.abilities[0]
    );

    // Refusal guard: replacing GameLoss with custom effects (non-CantHappen) stays refused.
    assert!(refused_w29(
        "Name:BadEmblemRepl\nManaCost:3 W\nTypes:Legendary Planeswalker\nLoyalty:3\n\
         A:AB$ Effect | Cost$ SubCounter<3/LOYALTY> | Planeswalker$ True | Name$ Emblem — Bad | \
         ReplacementEffects$ BadLoss | Duration$ Permanent\n\
         SVar:BadLoss:Event$ GameLoss | ActiveZones$ Command | ValidPlayer$ You | ReplaceWith$ SetLife\n\
         SVar:SetLife:DB$ SetLife | Defined$ You | LifeAmount$ 20"
    ));
}

#[test]
fn wave29_effects_amounts_conditions_phases_addturn_and_idle_ward() {
    // 1. Opponent total poison counters & binary SVar sum in static P/T.
    let blight = read_w29(
        "Name:BlightBehemoth\nManaCost:3 G\nTypes:Creature Horror\nPT:2/2\n\
         S:Mode$ Continuous | AffectedDefined$ Self | AddPower$ X | AddToughness$ X\n\
         SVar:X:Count$TotalOppPoisonCounters",
    );
    assert!(
        blight.abilities[0].contains(
            "Amount::PlayerCounters { player: PlayerRel::EachOpponent, kind: CounterKind::Poison }"
        ),
        "{}",
        blight.abilities[0]
    );

    let summed = read_w29(
        "Name:DualTracker\nManaCost:2 G\nTypes:Creature\nPT:0/0\n\
         S:Mode$ Continuous | AffectedDefined$ Self | AddPower$ S | AddToughness$ S\n\
         SVar:A:Count$Valid Creature.YouCtrl\n\
         SVar:B:Count$Valid Artifact.YouCtrl\n\
         SVar:S:SVar$A/Plus.B",
    );
    assert!(
        summed.abilities[0].contains("Amount::Sum {"),
        "{}",
        summed.abilities[0]
    );

    // 2. `PlayerCountPropertyYou$OpponentsAttackedThisTurn` in cost reduction, trigger, and mana ability,
    //    plus self-ETB `TriggeredCardController$OpponentsAttackedThisTurn`.
    let raider = read_w29(
        "Name:FrontlineRaider\nManaCost:3 R\nTypes:Creature Warrior\nPT:3/2\n\
         S:Mode$ ReduceCost | ValidCard$ Card.Self | Type$ Spell | Amount$ X | EffectZone$ All\n\
         T:Mode$ Attacks | ValidCard$ Card.Self | TriggerZones$ Battlefield | Execute$ TrigDraw\n\
         SVar:TrigDraw:DB$ Draw | Defined$ You | NumCards$ X\n\
         A:AB$ Mana | Cost$ T | Produced$ Any | Amount$ X\n\
         SVar:X:PlayerCountPropertyYou$OpponentsAttackedThisTurn",
    );
    assert!(
        raider.abilities[0]
            .contains("Modifier::SpellsCostLessByAmount(Amount::OpponentsAttackedThisTurn)")
            && raider.abilities[1].contains("Amount::OpponentsAttackedThisTurn")
            && raider.abilities[2].contains("Amount::OpponentsAttackedThisTurn"),
        "{:?}",
        raider.abilities
    );

    let etb_raider = read_w29(
        "Name:VanguardAngel\nManaCost:3 W W\nTypes:Creature Spirit\nPT:3/4\n\
         T:Mode$ ChangesZone | Origin$ Any | Destination$ Battlefield | ValidCard$ Card.Self | Execute$ TrigGain\n\
         SVar:TrigGain:DB$ GainLife | Defined$ You | LifeAmount$ X\n\
         SVar:X:TriggeredCardController$OpponentsAttackedThisTurn",
    );
    assert!(
        etb_raider.abilities[0].contains("Amount::OpponentsAttackedThisTurn"),
        "{}",
        etb_raider.abilities[0]
    );
    // Refusal guard: `TriggeredCardController$OpponentsAttackedThisTurn` on non-self trigger stays refused.
    assert!(refused_w29(
        "Name:OtherEtbRaider\nManaCost:3 W\nTypes:Creature\nPT:2/2\n\
         T:Mode$ ChangesZone | Origin$ Any | Destination$ Battlefield | ValidCard$ Creature.Other | Execute$ TrigGain\n\
         SVar:TrigGain:DB$ GainLife | Defined$ You | LifeAmount$ X\n\
         SVar:X:TriggeredCardController$OpponentsAttackedThisTurn"
    ));
}

#[test]
fn wave29_effects_conditions_static_guards_and_addturn() {
    // 3. `Condition::AnyPlayerLifeAtMostHalfStarting`, `Condition::OpponentHasNoCardsInHand`,
    //    `Condition::IsDay`/`IsNight`, and `DistinctCardTypesInZone` in Exile.
    let half_life = read_w29(
        "Name:FinalBell\nManaCost:3 B B\nTypes:Sorcery\n\
         S:Mode$ ReduceCost | ValidCard$ Card.Self | Type$ Spell | Amount$ 2 | EffectZone$ All | CheckSVar$ X\n\
         A:SP$ DestroyAll | ValidCards$ Creature\n\
         SVar:X:PlayerCountPlayers$ConditionLEY LifeTotal\n\
         SVar:Y:PlayerCountDefinedPlayer.PlayerUID_RelativePlayerUID$StartingLife/HalfDown",
    );
    assert!(
        half_life.abilities[0].contains("Condition::AnyPlayerLifeAtMostHalfStarting"),
        "{}",
        half_life.abilities[0]
    );
    assert!(refused_w29(
        "Name:BadHalfLife\nManaCost:3 B B\nTypes:Sorcery\n\
         S:Mode$ ReduceCost | ValidCard$ Card.Self | Type$ Spell | Amount$ 2 | EffectZone$ All | CheckSVar$ X\n\
         A:SP$ DestroyAll | ValidCards$ Creature\n\
         SVar:X:PlayerCountPlayers$ConditionLEY LifeTotal\n\
         SVar:Y:Number$10"
    ));

    let curator = read_w29(
        "Name:RelicKeeper\nManaCost:G G\nTypes:Creature\nPT:3/3\n\
         S:Mode$ Continuous | AffectedDefined$ Self | AddPower$ 4 | AddToughness$ 4 | CheckSVar$ X | SVarCompare$ GE4\n\
         SVar:X:Count$ValidExile Card.ExiledWithSource$CardTypes",
    );
    assert!(
        curator.abilities[0].contains(
            "Amount::DistinctCardTypesInZone { zone: ZoneSel::Exile, filter: &Filter::ExiledWithSource }"
        ),
        "{}",
        curator.abilities[0]
    );

    let day_act = read_w29(
        "Name:SunBeacon\nManaCost:2 W\nTypes:Artifact\n\
         A:AB$ Draw | Cost$ T | NumCards$ 1 | Condition$ Day",
    );
    assert!(
        day_act.abilities[0].contains("Condition::IsDay"),
        "{}",
        day_act.abilities[0]
    );

    // 4. Self-scoped `CantPreventDamage`, instant-speed loyalty activation, and multi-turn `AddTurn`.
    let unpreventable = read_w29(
        "Name:UnstoppableBrute\nManaCost:3 R R\nTypes:Creature\nPT:5/5\n\
         S:Mode$ CantPreventDamage | ValidSource$ Card.Self",
    );
    assert!(
        unpreventable.abilities[0]
            .contains("static_ability!(Filter::This, Modifier::DamageCantBePrevented)"),
        "{}",
        unpreventable.abilities[0]
    );

    let chrono = read_w29(
        "Name:ChronoWalker\nManaCost:2 U U\nTypes:Legendary Planeswalker\nLoyalty:3\n\
         S:Mode$ CastWithFlash | ValidCard$ Card.Self | ValidSA$ Activated.Loyalty | Caster$ You\n\
         A:AB$ AddTurn | Cost$ SubCounter<10/LOYALTY> | Planeswalker$ True | NumTurns$ 2",
    );
    assert!(
        chrono.abilities[0]
            .contains("Modifier::MayActivateLoyaltyAsInstant { who: PlayerRel::You }")
            && chrono.abilities[1].contains("Effect::TakeExtraTurn, Effect::TakeExtraTurn"),
        "{:?}",
        chrono.abilities
    );
    // Refusal guards: targeted multi-turn `AddTurn` and excessive turn count stay refused.
    assert!(refused_w29(
        "Name:TargetedTwoTurns\nManaCost:8 U U\nTypes:Sorcery\n\
         A:SP$ AddTurn | ValidTgts$ Player | NumTurns$ 2"
    ));
    assert!(refused_w29(
        "Name:FiveTurns\nManaCost:9 U\nTypes:Sorcery\nA:SP$ AddTurn | NumTurns$ 5"
    ));
}

#[test]
fn wave29_effects_phases_self_sacrifice_and_idle_ward() {
    // 5. `Phases` extensions (self after target, land group, targeted phase-out until source leaves)
    //    and bare `DB$ Sacrifice | ConditionDefined$ Self`.
    let land_phaser = read_w29(
        "Name:TidalLeviathan\nManaCost:3 U U\nTypes:Creature\nPT:5/5\n\
         T:Mode$ Phase | Phase$ Upkeep | ValidPlayer$ You | TriggerZones$ Battlefield | Execute$ TrigPhase\n\
         SVar:TrigPhase:DB$ Phases | Defined$ Valid Land.YouCtrl",
    );
    assert!(
        land_phaser.abilities[0].contains("Effect::PhaseOutFilter(&Filter::YOUR_LAND)"),
        "{}",
        land_phaser.abilities[0]
    );

    let hourglass = read_w29(
        "Name:RiftHourglass\nManaCost:2\nTypes:Artifact\n\
         A:AB$ Untap | Cost$ 2 T | ValidTgts$ Creature.YouCtrl | SubAbility$ DBPhase\n\
         SVar:DBPhase:DB$ Phases | Defined$ Targeted | RememberAffected$ True | WontPhaseInNormal$ True | \
         ConditionPresent$ Card.Self | SubAbility$ DBEffect\n\
         SVar:DBEffect:DB$ Effect | Triggers$ TrigBack | RememberObjects$ Remembered | ImprintCards$ Self | \
         ConditionPresent$ Card.Self | Duration$ Permanent | ForgetOnPhasedIn$ True\n\
         SVar:TrigBack:Mode$ ChangesZone | Origin$ Battlefield | Destination$ Any | ValidCard$ Card.IsImprinted | \
         Execute$ DBIn | TriggerZones$ Command | TriggerController$ TriggeredCardController | Static$ True\n\
         SVar:DBIn:DB$ Phases | Defined$ Remembered | PhaseInOrOut$ True | SubAbility$ DBExile\n\
         SVar:DBExile:DB$ ChangeZone | Origin$ Command | Destination$ Exile | Defined$ Self\n\
         A:AB$ Draw | Cost$ 3 T | NumCards$ 1 | SubAbility$ DBSac\n\
         SVar:DBSac:DB$ Sacrifice | ConditionDefined$ Self",
    );
    assert!(
        hourglass.abilities[0].contains("Effect::UntapTarget")
            && hourglass.abilities[0]
                .contains("Effect::PhaseOutUntilSourceLeaves { tap_on_phase_in: false }")
            && hourglass.abilities[1].contains("Effect::SacrificeSelf"),
        "{:?}",
        hourglass.abilities
    );
    // Refusal guard: `DB$ Sacrifice | ConditionDefined$ Opponent` must stay refused.
    assert!(refused_w29(
        "Name:CondSacOpp\nManaCost:2\nTypes:Artifact\n\
         A:AB$ Draw | Cost$ T | NumCards$ 1 | SubAbility$ DBSac\n\
         SVar:DBSac:DB$ Sacrifice | ConditionDefined$ Opponent"
    ));

    // 6. Idle-last-turn attack-lock four-rule idiom (both `Bookkeeping` and `Pump` variants) + refusal guard.
    for api in ["Bookkeeping", "Pump"] {
        let idle = read_w29(&format!(
            "Name:IdleSanctuary\nManaCost:2 G G\nTypes:World Enchantment\n\
             S:Mode$ CantAttack | ValidCard$ Creature | Target$ Player.!IsRemembered\n\
             T:Mode$ SpellCast | ValidCard$ Card | ValidActivatingPlayer$ Player.Active+!IsRemembered | Static$ True | Execute$ RemCast\n\
             SVar:RemCast:DB$ {api} | Defined$ TriggeredCardController | RememberObjects$ TriggeredCardController\n\
             T:Mode$ ChangesZone | Origin$ Any | Destination$ Battlefield | ValidCard$ Card.ActivePlayerCtrl+!token | Static$ True | Execute$ RemEtb\n\
             SVar:RemEtb:DB$ {api} | Defined$ TriggeredCardController | RememberObjects$ TriggeredCardController\n\
             T:Mode$ TurnBegin | ValidPlayer$ Player | Execute$ Clr | Static$ True\n\
             SVar:Clr:DB$ Cleanup | ForgetDefined$ ActivePlayer"
        ));
        assert_eq!(
            idle.abilities,
            ["static_ability!(Filter::CREATURE, Modifier::CantAttackPlayerIdleLastTurn)"]
        );
    }
    assert!(refused_w29(
        "Name:IncompleteIdle\nManaCost:2 G G\nTypes:Enchantment\n\
         S:Mode$ CantAttack | ValidCard$ Creature | Target$ Player.!IsRemembered\n\
         T:Mode$ TurnBegin | ValidPlayer$ Player | Execute$ Clr | Static$ True\n\
         SVar:Clr:DB$ Cleanup | ForgetDefined$ ActivePlayer"
    ));
}
