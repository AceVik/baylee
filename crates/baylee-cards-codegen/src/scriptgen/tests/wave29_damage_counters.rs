use super::{read, refused};

#[test]
fn choose_card_prevent_next_from_source_unlocks_and_refusals() {
    let basic = read(
        "Name:Color Shield\nManaCost:1 W\nTypes:Enchantment\n\
         A:AB$ ChooseCard | Cost$ 1 | Choices$ Creature.Red | SubAbility$ Shield\n\
         SVar:Shield:DB$ Effect | ReplacementEffects$ StopNext\n\
         SVar:StopNext:Event$ DamageDone | ValidSource$ Card.ChosenCard | ValidTarget$ You | ReplaceWith$ EndShield | PreventionEffect$ True\n\
         SVar:EndShield:DB$ ChangeZone | Defined$ Self | Origin$ Command | Destination$ Exile",
    );
    assert!(
        basic.abilities[0].contains(
            "Effect::PreventNextFromChosenSource { sources: &SOURCE1, combat_only: false, all_but: 0, gain_life: false }"
        ) && basic.statics.contains("Color::Red"),
        "{}\n{:?}",
        basic.statics,
        basic.abilities
    );

    let all_but_combat = read(
        "Name:Unblocked Guard\nManaCost:3\nTypes:Artifact\n\
         A:AB$ ChooseCard | Cost$ 1 | Choices$ Creature.unblocked | Mandatory$ True | SubAbility$ DBEffect\n\
         SVar:DBEffect:DB$ Effect | ReplacementEffects$ RPrevent | SubAbility$ DBCleanup | ConditionDefined$ ChosenCard | ConditionPresent$ Card | ConditionCompare$ GE1\n\
         SVar:RPrevent:Event$ DamageDone | ValidSource$ Card.ChosenCard | ValidTarget$ You | ReplaceWith$ PreventDmg | PreventionEffect$ True | IsCombat$ True\n\
         SVar:PreventDmg:DB$ ReplaceDamage | Amount$ ShieldAmount | SubAbility$ ExileSelf\n\
         SVar:ShieldAmount:ReplaceCount$DamageAmount/Minus.1\n\
         SVar:ExileSelf:DB$ ChangeZone | Defined$ Self | Origin$ Command | Destination$ Exile\n\
         SVar:DBCleanup:DB$ Cleanup | ClearChosenCard$ True",
    );
    assert!(
        all_but_combat.abilities[0].contains(
            "Effect::PreventNextFromChosenSource { sources: &SOURCE1, combat_only: true, all_but: 1, gain_life: false }"
        ) && all_but_combat.statics.contains("Filter::Unblocked"),
        "{}\n{:?}",
        all_but_combat.statics,
        all_but_combat.abilities
    );

    let shadow_ward = read(
        "Name:Shadow Ward\nManaCost:1 W\nTypes:Enchantment\n\
         A:AB$ ChooseCard | Cost$ 1 | Choices$ Creature.withShadow | Mandatory$ True | SubAbility$ DBEffect\n\
         SVar:DBEffect:DB$ Effect | ReplacementEffects$ RNext | SubAbility$ DBCleanup | ConditionDefined$ ChosenCard | ConditionPresent$ Card | ConditionCompare$ GE1\n\
         SVar:RNext:Event$ DamageDone | ValidSource$ Card.ChosenCardStrict+withShadow | ValidTarget$ You | ReplaceWith$ ExileSelf | PreventionEffect$ True\n\
         SVar:ExileSelf:DB$ ChangeZone | Defined$ Self | Origin$ Command | Destination$ Exile\n\
         SVar:DBCleanup:DB$ Cleanup | ClearChosenCard$ True",
    );
    assert!(
        shadow_ward.abilities[0].contains(
            "Effect::PreventNextFromChosenSource { sources: &SOURCE1, combat_only: false, all_but: 0, gain_life: false }"
        ) && shadow_ward.statics.contains("KeywordSet::SHADOW"),
        "{}\n{:?}",
        shadow_ward.statics,
        shadow_ward.abilities
    );

    for bad in [
        // Sentinel `u8::MAX` in `all_but` must be refused.
        "Name:BadMaxKeep\nManaCost:3\nTypes:Artifact\n\
         A:AB$ ChooseCard | Cost$ 1 | Choices$ Creature | SubAbility$ E\n\
         SVar:E:DB$ Effect | ReplacementEffects$ R\n\
         SVar:R:Event$ DamageDone | ValidSource$ Card.ChosenCard | ValidTarget$ You | ReplaceWith$ RW | PreventionEffect$ True\n\
         SVar:RW:DB$ ReplaceDamage | Amount$ ReplaceCount$DamageAmount/Minus.255 | SubAbility$ Ex\n\
         SVar:Ex:DB$ ChangeZone | Defined$ Self | Origin$ Command | Destination$ Exile",
        // Shield missing self-exile cannot behave as one-shot.
        "Name:BadNoExile\nManaCost:3\nTypes:Artifact\n\
         A:AB$ ChooseCard | Cost$ 1 | Choices$ Creature | SubAbility$ E\n\
         SVar:E:DB$ Effect | ReplacementEffects$ R\n\
         SVar:R:Event$ DamageDone | ValidSource$ Card.ChosenCard | ValidTarget$ You | ReplaceWith$ RW | PreventionEffect$ True\n\
         SVar:RW:DB$ ReplaceDamage | Amount$ ReplaceCount$DamageAmount/Minus.1",
        // Mandatory$ True without the empty-choice guard on Effect stays refused.
        "Name:BadMandatoryUnguarded\nManaCost:3\nTypes:Artifact\n\
         A:AB$ ChooseCard | Cost$ 1 | Choices$ Creature.unblocked | Mandatory$ True | SubAbility$ E\n\
         SVar:E:DB$ Effect | ReplacementEffects$ R\n\
         SVar:R:Event$ DamageDone | ValidSource$ Card.ChosenCard | ValidTarget$ You | ReplaceWith$ Ex | PreventionEffect$ True\n\
         SVar:Ex:DB$ ChangeZone | Defined$ Self | Origin$ Command | Destination$ Exile",
        // Mismatched qualifier between Choices$ and ValidSource$ stays refused.
        "Name:BadMismatchQual\nManaCost:1 W\nTypes:Enchantment\n\
         A:AB$ ChooseCard | Cost$ 1 | Choices$ Creature.withShadow | Mandatory$ True | SubAbility$ E\n\
         SVar:E:DB$ Effect | ReplacementEffects$ R | ConditionDefined$ ChosenCard | ConditionPresent$ Card | ConditionCompare$ GE1\n\
         SVar:R:Event$ DamageDone | ValidSource$ Card.ChosenCardStrict+flying | ValidTarget$ You | ReplaceWith$ Ex | PreventionEffect$ True\n\
         SVar:Ex:DB$ ChangeZone | Defined$ Self | Origin$ Command | Destination$ Exile",
    ] {
        assert!(refused(bad), "must refuse:\n{bad}");
    }
}

#[test]
fn evenly_divided_damage_and_target_cost_unlock_and_refusals() {
    let grid_volley = read(
        "Name:Grid Volley\nManaCost:X R\nTypes:Sorcery\n\
         S:Mode$ RaiseCost | ValidCard$ Card.Self | Type$ Spell | Amount$ IncCost | Relative$ True | EffectZone$ All\n\
         A:SP$ DealDamage | ValidTgts$ Any | NumDmg$ X | TargetMin$ 0 | TargetMax$ MaxT | DivideEvenly$ RoundedDown\n\
         SVar:X:Count$xPaid\n\
         SVar:MaxT:SVar$MP/Plus.MObj\n\
         SVar:MP:PlayerCountPlayers$Amount\n\
         SVar:MObj:Count$Valid Any\n\
         SVar:IncCost:TargetedObjects$Amount/Minus.1",
    );
    assert!(
        grid_volley
            .abilities
            .iter()
            .any(|a| a.contains("AdjustSpellCostBeyondFirstTarget"))
            && grid_volley
                .abilities
                .iter()
                .any(|a| a.contains(
                    "Effect::DealDamageEvenly { amount: Amount::X, target: TargetSpec::AnyTarget }"
                ) && a.contains("TargetReq::up_to(TargetSpec::AnyTarget, 255)")),
        "{:?}",
        grid_volley.abilities
    );

    for bad in [
        // Bounded TargetMax$ must not be rewritten as unbounded.
        "Name:BadBoundedEven\nManaCost:X R\nTypes:Sorcery\n\
         A:SP$ DealDamage | ValidTgts$ Any | NumDmg$ X | TargetMin$ 0 | TargetMax$ 3 | DivideEvenly$ RoundedDown\n\
         SVar:X:Count$xPaid",
        // Non-zero TargetMin$ is refused.
        "Name:BadMinOneEven\nManaCost:X R\nTypes:Sorcery\n\
         A:SP$ DealDamage | ValidTgts$ Any | NumDmg$ X | TargetMin$ 1 | TargetMax$ MaxT | DivideEvenly$ RoundedDown\n\
         SVar:X:Count$xPaid\nSVar:MaxT:SVar$MP/Plus.MObj\nSVar:MP:PlayerCountPlayers$Amount\nSVar:MObj:Count$Valid Any",
        // Non-Any ValidTgts$ stays refused.
        "Name:BadCreatureOnlyEven\nManaCost:X R\nTypes:Sorcery\n\
         A:SP$ DealDamage | ValidTgts$ Creature | NumDmg$ X | TargetMin$ 0 | TargetMax$ MaxT | DivideEvenly$ RoundedDown\n\
         SVar:X:Count$xPaid\nSVar:MaxT:SVar$MP/Plus.MObj\nSVar:MP:PlayerCountPlayers$Amount\nSVar:MObj:Count$Valid Any",
    ] {
        assert!(refused(bad), "must refuse:\n{bad}");
    }
}

#[test]
#[allow(clippy::too_many_lines)]
fn remove_counter_attached_all_and_remembered_chains() {
    let aura_strip = read(
        "Name:Counter Cleanse\nManaCost:1 U\nTypes:Enchantment Aura\n\
         K:Enchant:Creature\n\
         T:Mode$ ChangesZone | ValidCard$ Card.Self | Origin$ Any | Destination$ Battlefield | Execute$ TrigTap\n\
         SVar:TrigTap:DB$ Tap | Defined$ Enchanted | SubAbility$ DBRem\n\
         SVar:DBRem:DB$ RemoveCounter | Defined$ Enchanted | CounterType$ All | CounterNum$ All",
    );
    assert!(
        aura_strip.abilities.iter().any(|a| a.contains(
            "Effect::RemoveCounters { subject: RemoveCounterSubject::Attached, kind: None, count: RemoveCounterCount::All }"
        )),
        "{:?}",
        aura_strip.abilities
    );

    let dynamic_branch = read(
        "Name:Growth Giant\nManaCost:3 G\nTypes:Creature Mutant\nPT:0/0\n\
         K:etbCounter:P1P1:2\n\
         T:Mode$ Phase | Phase$ Upkeep | ValidPlayer$ You | TriggerZones$ Battlefield | Execute$ TrigB\n\
         SVar:TrigB:DB$ Branch | BranchConditionSVar$ Pow | BranchConditionSVarCompare$ GT10 | TrueSubAbility$ DBRem | FalseSubAbility$ DBMul\n\
         SVar:DBMul:DB$ MultiplyCounter | CounterType$ P1P1 | Defined$ Self\n\
         SVar:DBRem:DB$ RemoveCounter | Defined$ Self | CounterType$ P1P1 | CounterNum$ Y | RememberRemoved$ True | SubAbility$ DBGain\n\
         SVar:DBGain:DB$ GainLife | LifeAmount$ X | SubAbility$ DBClean\n\
         SVar:DBClean:DB$ Cleanup | ClearRemembered$ True\n\
         SVar:Y:Count$CardCounters.P1P1/Minus.1\n\
         SVar:X:Count$RememberedSize\n\
         SVar:Pow:Count$CardPower",
    );
    assert!(
        dynamic_branch.abilities[0].contains(
            "Effect::RemoveCounters { subject: RemoveCounterSubject::Source, kind: Some(CounterKind::P1P1), count: RemoveCounterCount::Exact(Amount::SaturatingSub { base: &Amount::CountersOnSource(CounterKind::P1P1), subtract: 1 }) }"
        ) && dynamic_branch.abilities[0].contains(
            "Effect::GainLife { amount: Amount::ThisWay(ThisWay::CountersRemoved(CounterKind::P1P1)) }"
        ),
        "{:?}",
        dynamic_branch.abilities
    );

    let target_gate = read(
        "Name:Blight Leecher\nManaCost:4 W\nTypes:Creature Elemental\nPT:3/4\n\
         A:AB$ RemoveCounter | Cost$ W T | ValidTgts$ Creature | CounterType$ M1M1 | CounterNum$ 1 | RememberRemoved$ True | SubAbility$ DBGain\n\
         SVar:DBGain:DB$ GainLife | LifeAmount$ 2 | ConditionCheckSVar$ X | SubAbility$ DBClean\n\
         SVar:DBClean:DB$ Cleanup | ClearRemembered$ True\n\
         SVar:X:Count$RememberedSize",
    );
    assert!(
        target_gate.abilities[0].contains(
            "Effect::RemoveCounters { subject: RemoveCounterSubject::Targets, kind: Some(CounterKind::M1M1), count: RemoveCounterCount::Exact(Amount::Fixed(1)) }"
        ) && target_gate.abilities[0].contains(
            "Effect::IfCondition { condition: Condition::AmountAtLeast(Amount::ThisWay(ThisWay::CountersRemovedAny), 1), then: &[Effect::gain_life(2)], otherwise: &[] }"
        ),
        "{:?}",
        target_gate.abilities
    );

    let self_omitted_defined = read(
        "Name:Strength Tester\nManaCost:1 G\nTypes:Creature Warrior\nPT:4/4\n\
         T:Mode$ Attacks | ValidCard$ Card.Self | Execute$ TrigRem | TriggerZones$ Battlefield\n\
         SVar:TrigRem:DB$ RemoveCounter | CounterType$ M1M1 | CounterNum$ 1 | RememberRemoved$ True | SubAbility$ DBGain\n\
         SVar:DBGain:DB$ GainLife | Defined$ You | ConditionCheckSVar$ X | LifeAmount$ 1 | SubAbility$ DBClean\n\
         SVar:DBClean:DB$ Cleanup | ClearRemembered$ True\n\
         SVar:X:Count$RememberedSize",
    );
    assert!(
        self_omitted_defined.abilities[0]
            .contains("Effect::RemoveCounterSelf { kind: CounterKind::M1M1, n: 1 }")
            && self_omitted_defined.abilities[0].contains(
                "Effect::IfCondition { condition: Condition::AmountAtLeast(Amount::ThisWay(ThisWay::CountersRemoved(CounterKind::M1M1)), 1), then: &[Effect::gain_life(1)], otherwise: &[] }"
            ),
        "{:?}",
        self_omitted_defined.abilities
    );

    let upkeep_sweep = read(
        "Name:Upkeep Wolf\nManaCost:1 B G\nTypes:Creature Wolf\nPT:3/3\n\
         T:Mode$ Phase | Phase$ Upkeep | ValidPlayer$ You | CheckSVar$ X | Execute$ TrigRem | TriggerZones$ Battlefield | OptionalDecider$ You\n\
         SVar:TrigRem:DB$ RemoveCounter | Defined$ Self | CounterType$ P1P1 | CounterNum$ All | RememberAmount$ True | SubAbility$ DBExile\n\
         SVar:DBExile:DB$ ChangeZoneAll | Origin$ Battlefield | Destination$ Exile | ChangeType$ Permanent.nonLand+Other+cmcLEY | SubAbility$ DBClean\n\
         SVar:DBClean:DB$ Cleanup | ClearRemembered$ True\n\
         SVar:X:Count$CardCounters.P1P1\n\
         SVar:Y:Count$RememberedNumber",
    );
    assert!(
        upkeep_sweep.abilities[0].contains("Effect::MayDo { effects: &[")
            && upkeep_sweep.abilities[0].contains(
                "Effect::RemoveCounters { subject: RemoveCounterSubject::Source, kind: Some(CounterKind::P1P1), count: RemoveCounterCount::All }"
            )
            && upkeep_sweep
                .abilities[0]
                .contains("condition = Some(Condition::CountersOnSelf(CounterKind::P1P1, 1))")
            && upkeep_sweep
                .statics
                .contains("Filter::CmcAtMostAmount(&Amount::ThisWay(ThisWay::CountersRemoved(CounterKind::P1P1)))"),
        "{}\n{:?}",
        upkeep_sweep.statics,
        upkeep_sweep.abilities
    );

    let equip_strip = read(
        "Name:Reset Blade\nManaCost:2\nTypes:Artifact Equipment\n\
         K:Equip:2\n\
         A:AB$ RemoveCounter | Cost$ 1 T | Defined$ Equipped | CounterType$ All | CounterNum$ All",
    );
    assert!(
        equip_strip.abilities.iter().any(|a| a.contains(
            "Effect::RemoveCounters { subject: RemoveCounterSubject::Attached, kind: None, count: RemoveCounterCount::All }"
        )),
        "{:?}",
        equip_strip.abilities
    );

    let up_to_draw = read(
        "Name:Variable Siphon\nManaCost:2 U\nTypes:Sorcery\n\
         A:SP$ RemoveCounter | ValidTgts$ Creature | CounterType$ Any | CounterNum$ 3 | UpTo$ True | RememberRemoved$ True | SubAbility$ DBDraw\n\
         SVar:DBDraw:DB$ Draw | NumCards$ X | SubAbility$ DBClean\n\
         SVar:DBClean:DB$ Cleanup | ClearRemembered$ True\n\
         SVar:X:Count$RememberedSize",
    );
    assert!(
        up_to_draw.abilities[0].contains(
            "Effect::RemoveCounters { subject: RemoveCounterSubject::Targets, kind: None, count: RemoveCounterCount::UpTo(Amount::Fixed(3)) }"
        ) && up_to_draw.abilities[0].contains(
            "Effect::DrawCards { amount: Amount::ThisWay(ThisWay::CountersRemovedFromTargets) }"
        ),
        "{:?}",
        up_to_draw.abilities
    );

    let optional_up_to = read(
        "Name:Optional Drain\nManaCost:2 B\nTypes:Sorcery\n\
         A:SP$ RemoveCounter | ValidTgts$ Creature | CounterType$ Any | CounterNum$ 1 | Optional$ True | RememberRemoved$ True | SubAbility$ DBDraw\n\
         SVar:DBDraw:DB$ Draw | ConditionCheckSVar$ X | ConditionSVarCompare$ GE1 | SubAbility$ DBClean\n\
         SVar:DBClean:DB$ Cleanup | ClearRemembered$ True\n\
         SVar:X:Count$RememberedSize",
    );
    assert!(
        optional_up_to.abilities[0].contains("Effect::MayDo { effects: &[")
            && optional_up_to.abilities[0].contains(
                "Effect::RemoveCounters { subject: RemoveCounterSubject::Targets, kind: None, count: RemoveCounterCount::Exact(Amount::Fixed(1)) }"
            )
            && optional_up_to.abilities[0].contains(
                "Effect::IfCondition { condition: Condition::AmountAtLeast(Amount::ThisWay(ThisWay::CountersRemovedFromTargets), 1)"
            ),
        "{:?}",
        optional_up_to.abilities
    );

    let optional_tail_only = read(
        "Name:Cleanse Boost\nManaCost:G\nTypes:Instant\n\
         A:SP$ Pump | ValidTgts$ Creature | NumAtt$ +2 | NumDef$ +2 | SubAbility$ DBRem\n\
         SVar:DBRem:DB$ RemoveCounter | Defined$ Targeted | Optional$ True | CounterType$ M1M1 | CounterNum$ 1",
    );
    assert!(
        optional_tail_only.abilities[0].contains("Effect::MayDo { effects: &[Effect::RemoveCounters { subject: RemoveCounterSubject::Targets, kind: Some(CounterKind::M1M1), count: RemoveCounterCount::Exact(Amount::Fixed(1)) }] }"),
        "{:?}",
        optional_tail_only.abilities
    );

    for bad in [
        // Optional$ True on RemoveCounter with EQ0 gate must be refused.
        "Name:BadOptionalEq0\nManaCost:2\nTypes:Artifact\n\
         T:Mode$ Phase | Phase$ Upkeep | ValidPlayer$ You | TriggerZones$ Battlefield | Execute$ R\n\
         SVar:R:DB$ RemoveCounter | Defined$ Self | CounterType$ P1P1 | CounterNum$ 1 | Optional$ True | RememberRemoved$ True | SubAbility$ S\n\
         SVar:S:DB$ Sacrifice | SacValid$ Self | ConditionCheckSVar$ X | ConditionSVarCompare$ EQ0 | SubAbility$ C\n\
         SVar:C:DB$ Cleanup | ClearRemembered$ True\nSVar:X:Count$RememberedSize",
        // Optional$ True on RemoveCounter without a positive removal gate must be refused.
        "Name:BadOptionalNoGate\nManaCost:2 U\nTypes:Sorcery\n\
         A:SP$ RemoveCounter | ValidTgts$ Creature | CounterType$ P1P1 | CounterNum$ 1 | Optional$ True | RememberRemoved$ True | SubAbility$ D\n\
         SVar:D:DB$ Draw | NumCards$ X | SubAbility$ C\n\
         SVar:C:DB$ Cleanup | ClearRemembered$ True\nSVar:X:Count$RememberedSize",
        // Multi-permanent Choices$ removal is outside single-subject RemoveCounters.
        "Name:BadChoicesRemove\nManaCost:3 B\nTypes:Sorcery\n\
         A:SP$ RemoveCounter | Choices$ Permanent | CounterType$ Any | CounterNum$ Any | RememberAmount$ True | SubAbility$ D\n\
         SVar:D:DB$ Draw | NumCards$ X | SubAbility$ C\n\
         SVar:C:DB$ Cleanup | ClearRemembered$ True\nSVar:X:Count$RememberedNumber",
        // Non-All Count with CounterType$ All stays refused.
        "Name:BadAllCountOne\nManaCost:1 B\nTypes:Sorcery\n\
         A:SP$ RemoveCounter | ValidTgts$ Creature | CounterType$ All | CounterNum$ 2 | RememberRemoved$ True | SubAbility$ D\n\
         SVar:D:DB$ Draw | ConditionCheckSVar$ X | SubAbility$ C\n\
         SVar:C:DB$ Cleanup | ClearRemembered$ True\nSVar:X:Count$RememberedSize",
        // Attached removal with non-All count stays refused.
        "Name:BadAttachedNonAll\nManaCost:1 U\nTypes:Enchantment Aura\n\
         K:Enchant:Creature\n\
         T:Mode$ ChangesZone | ValidCard$ Card.Self | Origin$ Any | Destination$ Battlefield | Execute$ R\n\
         SVar:R:DB$ RemoveCounter | Defined$ Enchanted | CounterType$ All | CounterNum$ 1",
    ] {
        assert!(refused(bad), "must refuse:\n{bad}");
    }
}
