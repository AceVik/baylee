use super::*;

const LIFE_COMPARE: &str = "Condition::LifeTotalCompare { left: LifeTotalOperand::You, op: AmountCmp::GreaterThan, right: LifeTotalOperand::LowestOpponent }";

#[test]
fn live_life_comparison_is_an_intervening_condition_or_a_conditional_instruction() {
    let trigger = read(
        "Name:Life Observer\nTypes:Enchantment\n\
         T:Mode$ Phase | Phase$ BeginCombat | TriggerZones$ Battlefield | Execute$ Learn | CheckSVar$ Own | SVarCompare$ GTOther\n\
         SVar:Learn:DB$ Draw | NumCards$ 2\n\
         SVar:Own:Count$YourLifeTotal\n\
         SVar:Other:PlayerCountOpponents$LowestLifeTotal",
    );
    assert!(trigger.abilities[0].contains(&format!("condition = Some({LIFE_COMPARE})")));

    let spell = "Name:Life Ledger\nTypes:Sorcery\n\
                 A:SP$ GainLife | LifeAmount$ 3 | SubAbility$ Learn\n\
                 SVar:Learn:DB$ Draw | NumCards$ 2 | ConditionCheckSVar$ Own | ConditionSVarCompare$ GTOther\n\
                 SVar:Own:Count$YourLifeTotal\n\
                 SVar:Other:PlayerCountOpponents$LowestLifeTotal";
    let variant = spell.replace(
        "ConditionCheckSVar$ Own | ConditionSVarCompare$",
        "ConditionLifeTotal$ You | ConditionLifeAmount$",
    );
    for script in [spell, &variant] {
        let body = read(script);
        let ability = &body.abilities[0];
        let gain = ability.find("Effect::GainLife").unwrap();
        let condition = ability.find("Effect::IfCondition").unwrap();
        let draw = ability.find("Effect::DrawCards").unwrap();
        assert!(gain < condition && condition < draw);
        assert!(ability.contains(LIFE_COMPARE));
    }
    assert!(refused(&variant.replace(
        "ConditionLifeTotal$ You",
        "ConditionLifeTotal$ Opponent"
    )));
}
