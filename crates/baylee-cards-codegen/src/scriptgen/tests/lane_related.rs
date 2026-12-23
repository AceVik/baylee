//! What `scriptgen/lane_related.rs` reads: one group of targets that stand in
//! a relation to one another.

use super::{read, refused};

fn spell(line: &str, words: &str) -> String {
    format!("Name:Test Relation\nManaCost:1 U\nTypes:Sorcery\nA:SP$ {line}\nOracle:{words}")
}

/// The relation is in the requirement, with the number of targets the line
/// asks for: two, up to two, or any number.
#[test]
fn a_relation_joins_the_group_it_is_said_of() {
    const BOUNCE: &str = "ChangeZone | Origin$ Battlefield | Destination$ Hand";
    for (line, words, requirement) in [
        (
            format!(
                "{BOUNCE} | ValidTgts$ Creature | TargetMin$ 2 | TargetMax$ 2 \
                 | TargetsWithDifferentControllers$ True"
            ),
            "Return two target creatures controlled by different players.",
            "TargetReq::exactly(TargetSpec::Object(&Filter::CREATURE), 2)\
             .with_constraint(TargetConstraint::Related(TargetRelation::DifferentControllers))",
        ),
        (
            format!(
                "{BOUNCE} | ValidTgts$ Creature | TargetMin$ 0 | TargetMax$ 2 \
                 | TargetsWithDifferentControllers$ True"
            ),
            "Return up to two target creatures controlled by different players.",
            "TargetReq::up_to(TargetSpec::Object(&Filter::CREATURE), 2)\
             .with_constraint(TargetConstraint::Related(TargetRelation::DifferentControllers))",
        ),
        (
            "Destroy | ValidTgts$ Creature | TargetMin$ 0 | TargetMax$ Count$Valid Creature \
             | TargetsWithEqualToughness$ True"
                .to_string(),
            "Destroy any number of target creatures with equal toughness.",
            "TargetReq::up_to(TargetSpec::Object(&Filter::CREATURE), 255)\
             .with_constraint(TargetConstraint::Related(TargetRelation::SameToughness))",
        ),
    ] {
        let body = read(&spell(&line, words));
        let text = format!("{:?}", (&body.statics, &body.abilities));
        assert!(text.contains(requirement), "{text}");
    }
}

/// One name in the script for "share a card type" and for "share a permanent
/// type": the card's words tell them apart, and without either the line is
/// refused.
#[test]
fn the_cards_words_say_which_type_is_shared() {
    let line = "ExchangeControl | ValidTgts$ Permanent | TargetMin$ 2 | TargetMax$ 2 \
                | TargetsWithSameCardType$ True";
    for (words, relation) in [
        ("that share a card type", "SharesCardType"),
        ("that share a permanent type", "SharesPermanentType"),
    ] {
        let words = format!("Exchange control of two target permanents {words}.");
        let body = read(&spell(line, &words));
        let text = format!("{:?}", (&body.statics, &body.abilities));
        assert!(
            text.contains("Effect::ExchangeControl")
                && text.contains(&format!("Related(TargetRelation::{relation})")),
            "{text}"
        );
    }
    assert!(refused(&spell(
        line,
        "Exchange control of two target permanents."
    )));
}

/// "You may exchange control of two target creatures" is asked as it
/// resolves, with and without a relation.
#[test]
fn an_exchange_may_be_declined() {
    let line = "ExchangeControl | ValidTgts$ Permanent | TargetMin$ 2 | TargetMax$ 2 \
                | TargetsWithSameCardType$ True | Optional$ True";
    let body = read(&spell(
        line,
        "You may exchange control of two target permanents that share a card type.",
    ));
    let text = format!("{:?}", (&body.statics, &body.abilities));
    assert!(
        text.contains("Effect::MayDo { effects: &[Effect::ExchangeControl] }"),
        "{text}"
    );
}

/// What this can't carry is refused: an effect that takes one target of a
/// group, a number that is some other count, and players.
#[test]
fn what_a_relation_cannot_say_is_refused() {
    for (line, words) in [
        (
            "ChangeZone | Origin$ Battlefield | Destination$ Hand | ValidTgts$ Creature \
             | TargetMin$ 0 | TargetMax$ Count$Valid Artifact \
             | TargetsWithDifferentControllers$ True",
            "Return up to that many target creatures controlled by different players.",
        ),
        (
            "ExchangeControl | ValidTgts$ Permanent | TargetMin$ 0 | TargetMax$ 2 \
             | TargetsWithSameCardType$ True",
            "Exchange control of up to two target permanents that share a card type.",
        ),
        (
            "Fight | ValidTgts$ Creature | TargetMin$ 2 | TargetMax$ 2 \
             | TargetsWithDifferentControllers$ True",
            "Two target creatures controlled by different players fight each other.",
        ),
    ] {
        assert!(refused(&spell(line, words)), "{line}");
    }
}

/// What a second target has to do with the first: its card type, its mana
/// value or its power at most, or the same controller and not itself.
#[test]
fn a_second_target_is_measured_against_the_first() {
    for (line, filter, effect) in [
        (
            "ExchangeControl | Defined$ ParentTarget | ValidTgts$ Permanent.OppCtrl \
             | TargetsWithSharedCardType$ ParentTarget",
            "Filter::SharesCardTypeWithReference",
            "Effect::ExchangeControl",
        ),
        (
            "ExchangeControl | Defined$ ParentTarget | ValidTgts$ Permanent.OppCtrl \
             | TargetsWithRelatedProperty$ LECMC",
            "Filter::CmcAtMostAmount(&Amount::GreatestManaValueAmong(&Filter::Reference))",
            "Effect::ExchangeControl",
        ),
        (
            "ExchangeControl | Defined$ ParentTarget | ValidTgts$ Creature.OppCtrl \
             | TargetsWithRelatedProperty$ LEPower",
            "Filter::PowerAtMostReference",
            "Effect::ExchangeControl",
        ),
        (
            "DealDamage | ValidTgts$ Creature | TargetUnique$ True \
             | TargetsWithDefinedController$ ParentTargetedController | NumDmg$ X \
             | DamageSource$ ParentTarget",
            "Filter::Not(&Filter::NotControlledByReferenceController), \
             Filter::Not(&Filter::Reference)",
            "Power",
        ),
    ] {
        let body = read(&format!(
            "Name:Test Partner\nManaCost:1 U\nTypes:Sorcery\n\
             A:SP$ TargetOnly | ValidTgts$ Creature.OppCtrl | SubAbility$ DBSecond\n\
             SVar:DBSecond:DB$ {line}\nSVar:X:ParentTargeted$CardPower"
        ));
        let text = format!("{:?}", (&body.statics, &body.abilities));
        assert!(text.contains(filter) && text.contains(effect), "{text}");
        assert!(
            text.contains("second_targets = Some(TargetReq::one(TargetSpec::Object("),
            "{text}"
        );
    }
}

/// "Two target creatures that share no creature types … fight each other":
/// one target of the fight in each slot, the second measured by the first.
#[test]
fn two_rivals_share_no_creature_type() {
    let line = "Fight | ValidTgts$ Creature | TargetMin$ 2 | TargetMax$ 2 \
                | TargetsWithoutSameCreatureType$ True";
    let body = read(&spell(
        line,
        "Two target creatures that share no creature types fight each other.",
    ));
    let text = format!("{:?}", (&body.statics, &body.abilities));
    for part in [
        "Filter::Not(&Filter::SharesCreatureTypeWith(&Filter::Reference))",
        "Effect::Fight { fighter: TargetSlot::First, foe: TargetSlot::Second }",
        "with_constraint(TargetConstraint::DistinctFromPriorTargetGroups)",
    ] {
        assert!(text.contains(part), "{text}");
    }
}
