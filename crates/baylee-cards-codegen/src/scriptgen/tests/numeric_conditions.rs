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
        let gain = ability
            .find("Effect::gain_life(3)")
            .expect("gain three life");
        let condition = ability
            .find("Effect::IfCondition")
            .expect("compare live totals");
        let draw = ability
            .find("Effect::draw(2)")
            .expect("draw two cards when it holds");
        assert!(gain < condition && condition < draw);
        assert!(ability.contains(LIFE_COMPARE));
    }
    assert!(refused(&variant.replace(
        "ConditionLifeTotal$ You",
        "ConditionLifeTotal$ Opponent"
    )));
}

#[test]
fn previous_turn_life_loss_reads_presence_for_the_bound_seats() {
    let text = "Name:Turn Observer\nTypes:Enchantment\n\
                T:Mode$ Phase | Phase$ Upkeep | TriggerZones$ Battlefield | Execute$ Learn | CheckSVar$ Loss\n\
                SVar:Learn:DB$ Draw | NumCards$ 2\n\
                SVar:Loss:PlayerCountPropertyYou$LifeLostLastTurn";
    for (script, by_opponent) in [
        (text.to_owned(), false),
        (text.replace("PropertyYou$", "Opponents$"), true),
    ] {
        let body = read(&script);
        assert!(body.abilities[0].contains(&format!(
            "condition = Some(Condition::LifeLostLastTurn {{ by_opponent: {by_opponent} }})"
        )));
    }
    assert!(refused(&text.replace(
        "CheckSVar$ Loss",
        "CheckSVar$ Loss | SVarCompare$ GE2"
    )));
}

#[test]
fn counter_placement_conditions_keep_placer_kind_and_recipient_independent() {
    let text = "Name:Counter Observer\nTypes:Enchantment\n\
                T:Mode$ Phase | Phase$ End of Turn | TriggerZones$ Battlefield | Execute$ Learn | CheckSVar$ Placed\n\
                SVar:Learn:DB$ Draw | NumCards$ 2\n\
                SVar:Placed:Count$CountersAddedThisTurn SHAPE";
    for (shape, kind, by_you, on) in [
        ("Any You Creature", "None", true, "Creature"),
        ("Any Player Card.Self", "None", false, "Source"),
        (
            "P1P1 Player Permanent.YouCtrl",
            "Some(CounterKind::P1P1)",
            false,
            "YourPermanent",
        ),
    ] {
        let body = read(&text.replace("SHAPE", shape));
        assert!(body.abilities[0].contains(&format!(
            "condition = Some(Condition::CountersPlacedThisTurn {{ kind: {kind}, by_you: {by_you}, on: CounterPlacementSubject::{on} }})"
        )));
    }
    let unmodeled_count = text.replace("CheckSVar$ Placed", "CheckSVar$ Placed | SVarCompare$ GE2");
    assert!(refused(
        &unmodeled_count.replace("SHAPE", "Any You Creature")
    ));
    assert!(refused(&text.replace("SHAPE", "Any You Creature.YouCtrl")));
}
