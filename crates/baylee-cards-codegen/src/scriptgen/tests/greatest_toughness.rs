use super::*;

fn read(text: &str) -> CardBody {
    let script = parse(text);
    transcode(&script, &cats(), None)
        .unwrap_or_else(|| panic!("refused: {:?}", refusal_reason(&script, &cats(), None)))
}

#[test]
fn greatest_toughness_scans_other_creatures_for_a_colored_mana_ability() {
    let body = read(
        "Name:Mana Reader\nManaCost:2 G\nTypes:Creature\nPT:1/4\n\
         A:AB$ Mana | Cost$ T | Produced$ Any | Amount$ Q\n\
         SVar:Q:Count$Valid Creature.Other+YouCtrl$GreatestCardToughness",
    );
    assert!(
        body.abilities[0].contains(
            "Effect::mana_choice_dynamic(ALL_MANA_COLORS, Amount::GreatestToughnessAmong(&Filter::ANOTHER_CREATURE_YOU_CONTROL))"
        ),
        "{:?}",
        body.abilities
    );
}

#[test]
fn greatest_toughness_is_available_to_resolving_effects_and_cast_reductions() {
    let body = read(
        "Name:Growth Reader\nManaCost:5 G\nTypes:Creature\nPT:1/3\n\
         S:Mode$ ReduceCost | ValidCard$ Card.Self | Type$ Spell | Amount$ Q | EffectZone$ All\n\
         T:Mode$ ChangesZone | Destination$ Battlefield | ValidCard$ Card.Self | Execute$ PutMarks\n\
         SVar:PutMarks:DB$ PutCounter | ValidTgts$ Creature | CounterType$ P1P1 | CounterNum$ 3 | TargetMin$ 1 | TargetMax$ 3 | DividedAsYouChoose$ 3 | SubAbility$ Gain\n\
         SVar:Gain:DB$ GainLife | LifeAmount$ Q\n\
         SVar:Q:Count$Valid Creature.YouCtrl$GreatestCardToughness",
    );
    let amount = "Amount::GreatestToughnessAmong(&Filter::YOUR_CREATURE)";
    assert!(
        body.abilities
            .iter()
            .any(|a| a.contains("Effect::PutCountersDivided")
                && a.contains(&format!("Effect::GainLife {{ amount: {amount} }}")))
    );
    assert!(
        body.abilities
            .iter()
            .any(|a| a.contains("Modifier::AdjustSpellCostByAmount") && a.contains(amount))
    );
}

#[test]
fn cyclic_or_cross_zone_greatest_toughness_forms_remain_refused() {
    for (pt, line) in [
        (
            "1/1",
            "S:Mode$ Continuous | Affected$ Creature.Self | AddToughness$ Q",
        ),
        (
            "1/*",
            "S:Mode$ Continuous | CharacteristicDefining$ True | SetToughness$ Q",
        ),
        (
            "1/1",
            "S:Mode$ Continuous | Affected$ Creature.YouCtrl | AddToughness$ 1 | CheckSVar$ Q | SVarCompare$ LE2",
        ),
        (
            "1/1",
            "S:Mode$ Continuous | Affected$ Creature.YouCtrl | AddToughness$ 1 | CheckSVar$ Q | SVarCompare$ GE2",
        ),
    ] {
        let text = format!(
            "Name:Unresolved Measure\nManaCost:2 G\nTypes:Creature\nPT:{pt}\n\
             {line}\nSVar:Q:Count$Valid Creature.YouCtrl$GreatestCardToughness"
        );
        assert!(transcode(&parse(&text), &cats(), None).is_none(), "{line}");
    }
    let text = "Name:Grave Measure\nManaCost:2 G\nTypes:Sorcery\n\
                A:SP$ GainLife | LifeAmount$ Q\n\
                SVar:Q:Count$ValidGraveyard Creature.YouOwn$GreatestCardToughness";
    assert!(transcode(&parse(text), &cats(), None).is_none());
}

#[test]
fn greatest_toughness_can_be_the_minimum_of_a_resolving_pump() {
    let body = read(
        "Name:Growing Attacker\nManaCost:3 G\nTypes:Creature\nPT:2/2\n\
         T:Mode$ Attacks | ValidCard$ Card.Self | Execute$ PumpIt | TriggerZones$ Battlefield\n\
         SVar:PumpIt:DB$ Pump | Defined$ Self | NumAtt$ +X | NumDef$ +X\n\
         SVar:X:SVar$Y/LimitMin.Z\n\
         SVar:Y:Count$Valid Creature.Other+YouCtrl$GreatestCardPower\n\
         SVar:Z:Count$Valid Creature.Other+YouCtrl$GreatestCardToughness",
    );
    let ability = &body.abilities[0];
    assert!(ability.contains("AmountCmp::AtLeast"));
    assert!(ability.contains("Amount::GreatestPowerAmong(&"));
    assert!(
        body.statics
            .contains("Filter::And(&[Filter::CREATURE, Filter::Another, Filter::ControlledByYou])")
    );
    assert!(
        ability.contains("Amount::GreatestToughnessAmong(&Filter::ANOTHER_CREATURE_YOU_CONTROL)")
    );
}
