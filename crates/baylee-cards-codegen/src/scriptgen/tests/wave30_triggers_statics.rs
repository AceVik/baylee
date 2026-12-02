//! Synthetic unit tests and soundness refusal pins for Wave 30 Lane 2
//! (triggers, statics, replacements, and cost/activation conditions).

use super::*;

#[test]
#[allow(clippy::too_many_lines)]
fn wave30_reduce_cost_amounts_and_day_night() {
    let energy = read(
        "Name:Synth Energy Discount\nManaCost:5 U\nTypes:Sorcery\n\
         S:Mode$ ReduceCost | ValidCard$ Card.Self | Type$ Spell | Amount$ X | EffectZone$ All\n\
         A:SP$ Draw | NumCards$ 2\n\
         SVar:X:Count$CountersRemovedThisTurn ENERGY You",
    );
    assert!(
        energy
            .abilities
            .iter()
            .any(|a| a.contains("Amount::EnergyRemovedThisTurn(PlayerRel::You)")),
        "{:?}",
        energy.abilities
    );

    let noncombat = read(
        "Name:Synth Burn Discount\nManaCost:5 R\nTypes:Creature Goblin\nPT:6/6\n\
         S:Mode$ ReduceCost | ValidCard$ Card.Self | Type$ Spell | Amount$ X | EffectZone$ All\n\
         SVar:X:PlayerCountRegisteredOpponents$NonCombatDamageDealtThisTurn",
    );
    assert!(
        noncombat
            .abilities
            .iter()
            .any(|a| a.contains("Amount::NonCombatDamageDealtToOpponentsThisTurn")),
        "{:?}",
        noncombat.abilities
    );

    let opp_attacked = read(
        "Name:Synth Raid Discount\nManaCost:4 R\nTypes:Sorcery\n\
         S:Mode$ ReduceCost | ValidCard$ Card.Self | Type$ Spell | Amount$ X | EffectZone$ All\n\
         A:SP$ Draw | NumCards$ 1\n\
         SVar:X:PlayerCountPropertyYou$OpponentsAttackedThisTurn",
    );
    assert!(
        opp_attacked
            .abilities
            .iter()
            .any(|a| a.contains("Amount::OpponentsAttackedThisTurn")),
        "{:?}",
        opp_attacked.abilities
    );

    let opp_damaged = read(
        "Name:Synth Blood Discount\nManaCost:5 R\nTypes:Creature Goblin\nPT:5/5\n\
         S:Mode$ ReduceCost | ValidCard$ Card.Self | Type$ Spell | Amount$ X | EffectZone$ All\n\
         SVar:X:PlayerCountOpponents$HasPropertywasDealtDamageThisTurn",
    );
    assert!(
        opp_damaged
            .abilities
            .iter()
            .any(|a| a.contains("Amount::OpponentsDealtDamageThisTurn")),
        "{:?}",
        opp_damaged.abilities
    );

    let sac_types = read(
        "Name:Synth Sac Types\nManaCost:6 B\nTypes:Sorcery\n\
         S:Mode$ ReduceCost | ValidCard$ Card.Self | Type$ Spell | Amount$ X | EffectZone$ All\n\
         A:SP$ Draw | NumCards$ 2\n\
         SVar:X:PlayerCountPropertyYou$SacrificedPermanentTypesThisTurn",
    );
    assert!(
        sac_types
            .abilities
            .iter()
            .any(|a| a.contains("Amount::DistinctSacrificedCardTypesThisTurn(PlayerRel::You)")),
        "{:?}",
        sac_types.abilities
    );

    let gy_types = read(
        "Name:Synth Graveyard Types\nManaCost:8\nTypes:Creature\nPT:7/7\n\
         S:Mode$ ReduceCost | ValidCard$ Card.Self | Type$ Spell | Amount$ X | EffectZone$ All\n\
         SVar:X:Count$ValidGraveyard Card.YouOwn$CardTypes",
    );
    assert!(
        gy_types.abilities.iter().any(|a| {
            a.contains("Amount::DistinctCardTypesInZone { zone: ZoneSel::GraveyardYou, filter: &Filter::Any }")
        }),
        "{:?}",
        gy_types.abilities
    );

    let day_discount = read(
        "Name:Synth Day Spell\nManaCost:2 W\nTypes:Instant\n\
         S:Mode$ ReduceCost | ValidCard$ Card.Self | Type$ Spell | Amount$ 1 | EffectZone$ All | Condition$ Day\n\
         A:SP$ GainLife | LifeAmount$ 3",
    );
    assert!(
        day_discount
            .abilities
            .iter()
            .any(|a| a.contains("Condition::IsDay") && a.contains("Modifier::SpellsCostLess(1)")),
        "{:?}",
        day_discount.abilities
    );

    // Soundness refusals: non-permanent-type mismatch ($CardTypesPermanent) and Alchemy ValidBattlefield,Hand.
    assert!(refused(
        "Name:Synth Bad Perm Types\nManaCost:6\nTypes:Creature\nPT:4/4\n\
         S:Mode$ ReduceCost | ValidCard$ Card.Self | Type$ Spell | Amount$ X | EffectZone$ All\n\
         SVar:X:Count$ValidGraveyard Card.YouOwn$CardTypesPermanent"
    ));
    assert!(refused(
        "Name:Synth Bad Alchemy Zone\nManaCost:4 U\nTypes:Instant\n\
         S:Mode$ ReduceCost | ValidCard$ Card.Self | Type$ Spell | Amount$ X | EffectZone$ All\n\
         A:SP$ Draw | NumCards$ 1\n\
         SVar:X:Count$ValidBattlefield,Hand Artifact.YouCtrl"
    ));
}

#[test]
fn wave30_cant_prevent_damage_and_conditional_uncounterable() {
    let self_no_prevent = read(
        "Name:Synth Unpreventable Brute\nManaCost:5 R\nTypes:Creature\nPT:6/6\n\
         S:Mode$ CantPreventDamage | ValidSource$ Card.Self",
    );
    assert_eq!(
        self_no_prevent.abilities,
        ["static_ability!(Filter::This, Modifier::DamageCantBePrevented)"]
    );

    let x_burn = read(
        "Name:Synth X Burn\nManaCost:X R\nTypes:Sorcery\n\
         A:SP$ DealDamage | ValidTgts$ Any | NumDmg$ X\n\
         S:Mode$ CantPreventDamage | EffectZone$ Stack | ValidSource$ Spell.Self | CheckSVar$ X | SVarCompare$ GE5\n\
         R:Event$ Counter | Layer$ CantHappen | ValidCard$ Card.Self | ValidSA$ Spell | CheckSVar$ X | SVarCompare$ GE5\n\
         SVar:X:Count$xPaid",
    );
    assert!(
        x_burn.abilities.iter().any(|a| {
            a.contains("Modifier::DamageCantBePrevented")
                && a.contains("zone = ZoneRef::Stack")
                && a.contains("Condition::XAtLeast(5)")
        }),
        "{:?}",
        x_burn.abilities
    );
    assert!(
        x_burn.abilities.iter().any(|a| {
            a.contains("Modifier::AddKeyword(KeywordSet::UNCOUNTERABLE)")
                && a.contains("zone = ZoneRef::Stack")
                && a.contains("Condition::XAtLeast(5)")
        }),
        "{:?}",
        x_burn.abilities
    );

    let hellbent_burn = read(
        "Name:Synth Empty Hand Burn\nManaCost:1 R\nTypes:Sorcery\n\
         A:SP$ DealDamage | ValidTgts$ Any | NumDmg$ 3\n\
         S:Mode$ CantPreventDamage | EffectZone$ Stack | ValidSource$ Spell.Self | CheckSVar$ H | SVarCompare$ EQ0\n\
         R:Event$ Counter | Layer$ CantHappen | ValidCard$ Card.Self | ValidSA$ Spell | CheckSVar$ H | SVarCompare$ EQ0\n\
         SVar:H:Count$ValidHand Card.YouOwn",
    );
    assert!(
        hellbent_burn.abilities.iter().any(|a| {
            a.contains("Modifier::DamageCantBePrevented")
                && a.contains("Condition::HandSizeAtMost(0)")
        }),
        "{:?}",
        hellbent_burn.abilities
    );
    assert!(
        hellbent_burn.abilities.iter().any(|a| {
            a.contains("KeywordSet::UNCOUNTERABLE") && a.contains("Condition::HandSizeAtMost(0)")
        }),
        "{:?}",
        hellbent_burn.abilities
    );

    let mastery_burn = read(
        "Name:Synth Mastery Bolt\nManaCost:1 R R\nTypes:Sorcery\n\
         A:SP$ DealDamage | ValidTgts$ Any | NumDmg$ 4\n\
         R:Event$ Counter | Layer$ CantHappen | ValidCard$ Card.Self | ValidSA$ Spell | \
         IsPresent$ Instant.YouOwn,Sorcery.YouOwn | PresentZone$ Graveyard | PresentCompare$ GE2",
    );
    assert!(
        mastery_burn.abilities.iter().any(|a| {
            a.contains("KeywordSet::UNCOUNTERABLE")
                && a.contains("zone = ZoneRef::Stack")
                && a.contains("Filter::INSTANT_OR_SORCERY")
        }),
        "{:?}",
        mastery_burn.abilities
    );

    // Soundness refusals.
    assert!(refused(
        "Name:Synth Stack NonSelf\nManaCost:1 R\nTypes:Sorcery\n\
         A:SP$ DealDamage | ValidTgts$ Any | NumDmg$ 2\n\
         S:Mode$ CantPreventDamage | EffectZone$ Stack | ValidSource$ Creature.YouCtrl"
    ));
    assert!(refused(
        "Name:Synth Bad Counter SVar\nManaCost:1 R\nTypes:Sorcery\n\
         A:SP$ Draw | NumCards$ 1\n\
         R:Event$ Counter | Layer$ CantHappen | ValidCard$ Card.Self | ValidSA$ Spell | CheckSVar$ Z | SVarCompare$ GE1\n\
         SVar:Z:Count$YouDrewLastTurn"
    ));
}

#[test]
fn wave30_etb_replacement_other_counters_and_regenerate_replacement() {
    let fixed_other = read(
        "Name:Synth Mentor\nManaCost:2 G\nTypes:Creature Wizard\nPT:2/2\n\
         K:ETBReplacement:Other:AddExtraCounter:Mandatory:Battlefield:Creature.Wizard+YouCtrl+Other\n\
         SVar:AddExtraCounter:DB$ PutCounter | ETB$ True | Defined$ ReplacedCard | CounterType$ P1P1 | CounterNum$ 1",
    );
    assert!(
        fixed_other.abilities.iter().any(|a| {
            a.contains("Modifier::AdditionalCounterOnEntryByCount { kind: CounterKind::P1P1, count: PtCount::Fixed(1) }")
                && a.contains("Filter::Another")
        }),
        "{:?}",
        fixed_other.abilities
    );

    let count_from_self = read(
        "Name:Synth Counter Sharer\nManaCost:3 G\nTypes:Creature\nPT:2/2\n\
         K:ETBReplacement:Other:AddExtraCounter:Mandatory:Battlefield:Creature.YouCtrl+Other\n\
         SVar:AddExtraCounter:DB$ PutCounter | ETB$ True | Defined$ ReplacedCard | CounterType$ P1P1 | CounterNum$ X\n\
         SVar:X:Count$CardCounters.P1P1",
    );
    assert!(
        count_from_self
            .abilities
            .iter()
            .any(|a| { a.contains("count: PtCount::CountersOnThis(CounterKind::P1P1)") }),
        "{:?}",
        count_from_self.abilities
    );

    let count_controlled = read(
        "Name:Synth Tribal Scaler\nManaCost:1 W\nTypes:Creature Wizard\nPT:2/2\n\
         K:ETBReplacement:Other:AddExtraCounter:Mandatory:Battlefield:Creature.Wizard+YouCtrl+Other\n\
         SVar:AddExtraCounter:DB$ PutCounter | ETB$ True | Defined$ ReplacedCard | CounterType$ P1P1 | CounterNum$ X\n\
         SVar:X:Count$Valid Wizard.YouCtrl",
    );
    assert!(
        count_controlled
            .abilities
            .iter()
            .any(|a| a.contains("count: PtCount::YouControl(&ETB_COUNT1)")),
        "{:?}",
        count_controlled.abilities
    );

    let graveyard_etb = read(
        "Name:Synth Tomb Guide\nManaCost:4 W\nTypes:Creature\nPT:3/3\n\
         K:ETBReplacement:Other:AddExtraCounter:Mandatory:Graveyard:Creature.Wizard+YouCtrl\n\
         SVar:AddExtraCounter:DB$ PutCounter | ETB$ True | Defined$ ReplacedCard | CounterType$ P1P1 | CounterNum$ 1",
    );
    assert!(
        graveyard_etb.abilities.iter().any(|a| {
            a.contains("Modifier::AdditionalCounterOnEntryByCount")
                && a.contains("zone = ZoneRef::Graveyard")
        }),
        "{:?}",
        graveyard_etb.abilities
    );

    let conditional_etb = read(
        "Name:Synth Blood Patron\nManaCost:B R\nTypes:Creature\nPT:2/2\n\
         K:ETBReplacement:Other:AddExtraCounter:Mandatory:Battlefield:Creature.YouCtrl+Other\n\
         SVar:AddExtraCounter:DB$ PutCounter | ETB$ True | Defined$ ReplacedCard | CounterType$ P1P1 | CounterNum$ 1 | ConditionCheckSVar$ X\n\
         SVar:X:Count$LifeOppsLostThisTurn",
    );
    assert!(
        conditional_etb.abilities.iter().any(|a| {
            a.contains("Modifier::AdditionalCounterOnEntryByCount")
                && a.contains("condition = Some(Condition::OpponentLostLifeThisTurn)")
        }),
        "{:?}",
        conditional_etb.abilities
    );

    let auto_regen = read(
        "Name:Synth Nimbus Guard\nManaCost:W W\nTypes:Creature\nPT:2/2\n\
         R:Event$ Destroy | ActiveZones$ Battlefield | ValidCard$ Card.Self | Regeneration$ True | ReplaceWith$ RegenSelf\n\
         SVar:RegenSelf:DB$ Regeneration | Defined$ ReplacedCard",
    );
    assert_eq!(
        auto_regen.abilities,
        ["static_ability!(Filter::This, Modifier::RegenerateInsteadOfDestroy)"]
    );

    // Soundness refusals.
    assert!(refused(
        "Name:Synth Optional ETB\nManaCost:2 G\nTypes:Creature\nPT:2/2\n\
         K:ETBReplacement:Other:AddExtraCounter:Optional:Battlefield:Creature.YouCtrl+Other\n\
         SVar:AddExtraCounter:DB$ PutCounter | ETB$ True | Defined$ ReplacedCard | CounterType$ P1P1 | CounterNum$ 1"
    ));
    assert!(refused(
        "Name:Synth Exile ETB\nManaCost:2 W\nTypes:Creature\nPT:2/2\n\
         K:ETBReplacement:Other:AddExtraCounter:Mandatory:Exile:Creature.YouCtrl\n\
         SVar:AddExtraCounter:DB$ PutCounter | ETB$ True | Defined$ ReplacedCard | CounterType$ P1P1 | CounterNum$ 1"
    ));
    assert!(refused(
        "Name:Synth Destroy Without Regen\nManaCost:W\nTypes:Creature\nPT:1/1\n\
         R:Event$ Destroy | ActiveZones$ Battlefield | ValidCard$ Card.Self | ReplaceWith$ RegenSelf\n\
         SVar:RegenSelf:DB$ Regeneration | Defined$ ReplacedCard"
    ));
}

#[test]
fn wave30_class_replacement_and_implicit_battlefield_counter_replacement() {
    let class_doubler = read(
        "Name:Synth Counter Class\nManaCost:1 G\nTypes:Enchantment Class\n\
         T:Mode$ Phase | Phase$ BeginCombat | ValidPlayer$ You | TriggerZones$ Battlefield | Execute$ TrigC\n\
         SVar:TrigC:DB$ PutCounter | ValidTgts$ Creature.YouCtrl | CounterType$ P1P1 | CounterNum$ 1\n\
         K:Class:2:2 G:AddReplacementEffect$ DoubleC\n\
         SVar:DoubleC:Event$ AddCounter | ActiveZones$ Battlefield | ValidSource$ You | \
         ValidObject$ Permanent.inZoneBattlefield,Player | ReplaceWith$ DoubleBody\n\
         SVar:DoubleBody:DB$ ReplaceCounter | ChooseCounter$ True | Amount$ X\n\
         SVar:X:ReplaceCount$CounterNum/Twice",
    );
    assert!(
        class_doubler.abilities.iter().any(|a| {
            a.contains("Modifier::DoubleCountersPlacedByYou")
                && a.contains("condition = Some(Condition::ClassLevelAtLeast(2))")
        }),
        "{:?}",
        class_doubler.abilities
    );

    let minus_one_remedy = read(
        "Name:Synth Remedy Cleric\nManaCost:1 W\nTypes:Creature\nPT:2/1\n\
         R:Event$ AddCounter | ActiveZones$ Battlefield | ValidCard$ Creature.YouCtrl | ValidCounterType$ M1M1 | ReplaceWith$ SubOne\n\
         SVar:SubOne:DB$ ReplaceCounter | ValidCounterType$ M1M1 | ChooseCounter$ True | Amount$ X\n\
         SVar:X:ReplaceCount$CounterNum/Minus.1",
    );
    assert!(
        minus_one_remedy.abilities.iter().any(|a| {
            a.contains("ReplacementRule::ModifyCounterPlacement")
                && a.contains("kind: Some(CounterKind::M1M1)")
                && a.contains("op: CounterReplaceOp::Sub(1)")
        }) && minus_one_remedy
            .statics
            .contains("Filter::InZone(ZoneRef::Battlefield)"),
        "{:?}\n{}",
        minus_one_remedy.abilities,
        minus_one_remedy.statics
    );

    // Soundness refusal: missing inZoneBattlefield without ValidCounterType$ (or EffectOnly$ True) stays refused.
    assert!(refused(
        "Name:Synth Untyped Missing Zone\nManaCost:2 G\nTypes:Enchantment\n\
         R:Event$ AddCounter | ActiveZones$ Battlefield | ValidCard$ Creature.YouCtrl | EffectOnly$ True | ReplaceWith$ DoubleC\n\
         SVar:DoubleC:DB$ ReplaceCounter | Amount$ X\n\
         SVar:X:ReplaceCount$CounterNum/Twice"
    ));
}

#[test]
fn wave30_etb_mana_spent_and_trigger_fixes() {
    let mana_spent = read(
        "Name:Synth Spent Haste\nManaCost:3 G\nTypes:Creature\nPT:3/2\n\
         T:Mode$ ChangesZone | Origin$ Any | Destination$ Battlefield | ValidCard$ Card.Self | ManaSpent$ R | Execute$ TrigHaste\n\
         SVar:TrigHaste:DB$ Pump | Defined$ Self | KW$ Haste",
    );
    assert!(
        mana_spent.abilities[0].contains(
            "condition = Some(Condition::AmountAtLeast(Amount::ManaColorSpentToCast(ManaColor::Red), 1))"
        ),
        "{:?}",
        mana_spent.abilities
    );

    let mana_not_spent = read(
        "Name:Synth Unless White\nManaCost:2 U\nTypes:Creature\nPT:1/3\n\
         T:Mode$ ChangesZone | Origin$ Any | Destination$ Battlefield | ValidCard$ Card.Self | ManaNotSpent$ W | Execute$ TrigSac\n\
         SVar:TrigSac:DB$ Sacrifice | Defined$ Self",
    );
    assert!(
        mana_not_spent.abilities[0].contains(
            "Effect::IfCondition { condition: Condition::Not(&Condition::AmountAtLeast(Amount::ManaColorSpentToCast(ManaColor::White), 1)), then: &[Effect::SacrificeSelf], otherwise: &[] }"
        ),
        "{:?}",
        mana_not_spent.abilities
    );

    let self_dmg_ctrl = read(
        "Name:Synth Self Explorer\nManaCost:3 G\nTypes:Creature\nPT:4/3\n\
         T:Mode$ DamageDone | ValidSource$ Card.Self | ValidTarget$ Player | CombatDamage$ True | \
         TriggerController$ TriggeredSourceController | Execute$ TrigDraw\n\
         SVar:TrigDraw:DB$ Draw | NumCards$ 1",
    );
    assert!(
        self_dmg_ctrl.abilities[0].contains("Trigger::DealsCombatDamageToPlayer(&Filter::This)"),
        "{:?}",
        self_dmg_ctrl.abilities
    );

    let end_of_turn_cap = read(
        "Name:Synth End Step Cap\nManaCost:1 W\nTypes:Enchantment\n\
         T:Mode$ Phase | Phase$ End Of Turn | ValidPlayer$ You | TriggerZones$ Battlefield | Execute$ TrigDraw\n\
         SVar:TrigDraw:DB$ Draw | NumCards$ 1",
    );
    assert!(
        end_of_turn_cap.abilities[0].contains("StepKind::End"),
        "{:?}",
        end_of_turn_cap.abilities
    );

    let opp_more = read(
        "Name:Synth Catch Up\nManaCost:2 W\nTypes:Creature\nPT:2/2\n\
         T:Mode$ ChangesZone | Origin$ Any | Destination$ Battlefield | ValidCard$ Card.Self | \
         CheckSVar$ X | SVarCompare$ GTY | Execute$ TrigDraw\n\
         SVar:TrigDraw:DB$ Draw | NumCards$ 1\n\
         SVar:X:PlayerCountOpponents$HighestValid Creature.YouCtrl\n\
         SVar:Y:Count$Valid Creature.YouCtrl",
    );
    assert!(
        opp_more.abilities[0].contains("Condition::OpponentControlsMore(&Filter::CREATURE)"),
        "{:?}",
        opp_more.abilities
    );

    // Soundness refusals: targeted ManaNotSpent$, non-self ManaSpent$, non-self TriggerController$.
    assert!(refused(
        "Name:Synth Targeted NotSpent\nManaCost:2 U\nTypes:Creature\nPT:2/2\n\
         T:Mode$ ChangesZone | Origin$ Any | Destination$ Battlefield | ValidCard$ Card.Self | ManaNotSpent$ W | Execute$ TrigKill\n\
         SVar:TrigKill:DB$ Destroy | ValidTgts$ Creature"
    ));
    assert!(refused(
        "Name:Synth NonSelf ManaSpent\nManaCost:2 G\nTypes:Enchantment\n\
         T:Mode$ ChangesZone | Origin$ Any | Destination$ Battlefield | ValidCard$ Creature.YouCtrl | ManaSpent$ R | TriggerZones$ Battlefield | Execute$ TrigDraw\n\
         SVar:TrigDraw:DB$ Draw | NumCards$ 1"
    ));
    assert!(refused(
        "Name:Synth NonSelf TrigCtrl\nManaCost:2 G\nTypes:Enchantment\n\
         T:Mode$ DamageDone | ValidSource$ Creature | ValidTarget$ Player | CombatDamage$ True | \
         TriggerController$ TriggeredSourceController | TriggerZones$ Battlefield | Execute$ TrigDraw\n\
         SVar:TrigDraw:DB$ Draw | NumCards$ 1"
    ));
}

#[test]
fn wave30_cant_block_unless_spell_cant_be_cast_and_relative_presents() {
    let block_tax = read(
        "Name:Synth Block Tax Aura\nManaCost:U\nTypes:Enchantment Aura\n\
         K:Enchant:Creature\n\
         S:Mode$ CantBlockUnless | Attacker$ Creature.AttachedBy | Cost$ 3",
    );
    assert!(
        block_tax.abilities.iter().any(|a| {
            a.contains("Modifier::CantBlockMatchingUnlessPayMana { attacker: &ATTACKER1, mana: 3 }")
        }),
        "{:?}",
        block_tax.abilities
    );

    let spell_cast_gate = read(
        "Name:Synth Spell Gate\nManaCost:2 G\nTypes:Instant\n\
         S:Mode$ CantBeCast | ValidCard$ Card.Self | EffectZone$ All | CheckSVar$ X | SVarCompare$ EQ0\n\
         A:SP$ Draw | NumCards$ 1\n\
         SVar:X:Count$ThisTurnCast_Creature.OppCtrl",
    );
    assert_eq!(spell_cast_gate.abilities.len(), 1);
    assert!(
        spell_cast_gate.abilities[0].starts_with("spell!(")
            && spell_cast_gate.abilities[0].contains("condition = Some(CHECK1)")
            && spell_cast_gate
                .statics
                .contains("Amount::SpellsCastMatchingThisTurn"),
        "{:?}\n{}",
        spell_cast_gate.abilities,
        spell_cast_gate.statics
    );

    let god_restriction = read(
        "Name:Synth Devout God\nManaCost:3 W\nTypes:Creature\nPT:3/6\n\
         S:Mode$ CantAttack,CantBlock | ValidCard$ Card.Self | IsPresent$ Creature.Other+YouCtrl | PresentCompare$ LE2",
    );
    assert!(
        god_restriction.abilities[0].contains("Condition::BattlefieldCountAtMost(&CHECK1, 2)")
            && god_restriction.statics.contains("Filter::Another"),
        "{:?}\n{}",
        god_restriction.abilities,
        god_restriction.statics
    );

    let state_sac = read(
        "Name:Synth Lonely Beast\nManaCost:3 G\nTypes:Creature\nPT:5/5\n\
         T:Mode$ Always | TriggerZones$ Battlefield | IsPresent$ Creature.Other+YouCtrl | PresentCompare$ EQ0 | Execute$ TrigSac\n\
         SVar:TrigSac:DB$ Sacrifice",
    );
    assert!(
        state_sac.abilities[0].contains("Trigger::State(&STATE2)")
            && state_sac
                .statics
                .contains("Condition::BattlefieldCountAtMost(&CHECK1, 0)")
            && state_sac.statics.contains("Filter::Another"),
        "{:?}\n{}",
        state_sac.abilities,
        state_sac.statics
    );

    let aura_attached_cond = read(
        "Name:Synth Mountain Aura\nManaCost:1 R R\nTypes:Enchantment Aura\n\
         K:Enchant:Land\n\
         S:Mode$ Continuous | Affected$ Creature.Goblin | AddToughness$ 2 | IsPresent$ Land.AttachedBy+Basic+Mountain",
    );
    assert!(
        aura_attached_cond.abilities.iter().any(|a| {
            a.contains("Modifier::ModifyPT(0, 2)")
                && a.contains("Condition::AttachedMatches(&CHECK1)")
        }),
        "{:?}",
        aura_attached_cond.abilities
    );

    let equip_activated_cond = read(
        "Name:Synth Equipped Draw\nManaCost:2\nTypes:Artifact Equipment\n\
         K:Equip:2\n\
         A:AB$ Draw | Cost$ 2 | NumCards$ 1 | IsPresent$ Card.EquippedBy",
    );
    assert!(
        equip_activated_cond
            .abilities
            .iter()
            .any(|a| a.contains("Condition::AttachedMatches(&Filter::Any)")),
        "{:?}",
        equip_activated_cond.abilities
    );

    // Soundness refusals: unlinked LinkedExile count and activated relative Other count stay refused.
    assert!(refused(
        "Name:Synth Unlinked Exile Types\nManaCost:G G\nTypes:Creature\nPT:3/3\n\
         S:Mode$ Continuous | AffectedDefined$ Self | AddPower$ 4 | CheckSVar$ X | SVarCompare$ GE4\n\
         A:AB$ ChangeZone | Cost$ 1 | Origin$ Graveyard | Destination$ Exile | ValidTgts$ Card\n\
         SVar:X:Count$ValidExile Card.ExiledWithSource$CardTypes"
    ));
    assert!(refused(
        "Name:Synth Bad Spell Caster\nManaCost:1 G\nTypes:Instant\n\
         S:Mode$ CantBeCast | ValidCard$ Card.Self | EffectZone$ All | Caster$ Opponent | Condition$ PlayerTurn\n\
         A:SP$ Draw | NumCards$ 1"
    ));
}
