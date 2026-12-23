//! "Target creature and all other creatures with the same name as that
//! creature" (`scriptgen/lane_namesakes.rs`).

use super::{read, refused};

const SHRINK: &str = "Name:Test Echo\nManaCost:1 B\nTypes:Instant\n\
     A:SP$ Pump | ValidTgts$ Creature | NumAtt$ -2 | NumDef$ -2 | SubAbility$ DBAll\n\
     SVar:DBAll:DB$ PumpAll | ValidCards$ Targeted.sameName+Other | NumAtt$ -2 | NumDef$ -2\n\
     Oracle:Target creature and all other creatures with the same name as that creature get -2/-2 \
     until end of turn.";
const KEPT: &str = "Name:Test Blight\nManaCost:B B\nTypes:Instant\n\
     A:SP$ Pump | ValidTgts$ Creature | IsCurse$ True | RememberTargets$ True | NumAtt$ -3 \
     | NumDef$ -3 | SubAbility$ DBAll\n\
     SVar:DBAll:DB$ PumpAll | ValidCards$ Remembered.sameName+Other+Creature | NumAtt$ -3 \
     | NumDef$ -3 | SubAbility$ DBCleanup\n\
     SVar:DBCleanup:DB$ Cleanup | ClearRemembered$ True\n\
     Oracle:Target creature and all other creatures with the same name as that creature get -3/-3 \
     until end of turn.";
const SHOCK: &str = "Name:Test Caster\nManaCost:1 U R\nTypes:Creature Human Wizard\nPT:0/3\n\
     A:AB$ DealDamage | Cost$ T | ValidTgts$ Creature | NumDmg$ 1 | DamageMap$ True \
     | SubAbility$ DBAll\n\
     SVar:DBAll:DB$ DamageAll | ValidCards$ Targeted.sameName+Other | NumDmg$ 1 \
     | ValidDescription$ each other creature. | SubAbility$ DBResolve\n\
     SVar:DBResolve:DB$ DamageResolve\n\
     Oracle:{T}: Test Caster deals 1 damage to target creature and each other creature with the \
     same name as that creature.";

#[test]
fn a_target_and_its_namesakes_are_one_instruction() {
    for (script, effect) in [
        (SHRINK, "Effect::PumpFilter { filter: &NAMESAKES"),
        (KEPT, "Effect::PumpFilter { filter: &NAMESAKES"),
        (
            SHOCK,
            "Effect::DealDamageEach { amount: Amount::Fixed(1), filter: &NAMESAKES",
        ),
    ] {
        let card = read(script);
        let text = format!("{:?}", (&card.statics, &card.abilities));
        for part in [
            "Filter::Or(&[Filter::IsRemembered, Filter::And(&[Filter::CREATURE, \
             Filter::SharesNameWithRemembered])])",
            "Effect::RememberTargetsThen { then: &[Effect::",
            effect,
        ] {
            assert!(text.contains(part), "{part} in {text}");
        }
        assert!(!text.contains("Effect::PumpTarget"), "{text}");
        assert!(!text.contains("Effect::DealDamage {"), "{text}");
    }
}

#[test]
fn what_is_not_said_of_both_alike_is_refused() {
    for (script, from, to) in [
        (SHRINK, "Other | NumAtt$ -2", "Other | NumAtt$ -1"),
        (SHRINK, "all other creatures", "all other permanents"),
        (
            SHRINK,
            "Targeted.sameName+Other",
            "Remembered.sameName+Other+Creature",
        ),
        (KEPT, "| RememberTargets$ True ", ""),
        (SHOCK, " | DamageMap$ True", ""),
        (SHOCK, " | SubAbility$ DBResolve", ""),
        (SHOCK, "DB$ DamageResolve", "DB$ Draw"),
    ] {
        let changed = script.replacen(from, to, 1);
        assert_ne!(changed, script, "{from}");
        assert!(refused(&changed), "{changed}");
    }
}

fn text(script: &str) -> String {
    let card = read(script);
    format!("{:?}", (&card.statics, &card.abilities))
}

/// "Exile target attacking creature and all artifacts attached to it": all of
/// it leaves at once.
#[test]
fn a_target_goes_with_what_is_attached_to_it() {
    let nova = "Name:Test Nova\nManaCost:2 W W\nTypes:Instant\n\
         A:SP$ TargetOnly | ValidTgts$ Creature.attacking | IsCurse$ True | RememberTargets$ True \
         | SubAbility$ DBAll\n\
         SVar:DBAll:DB$ ChangeZoneAll | ChangeType$ Card.IsRemembered,Artifact.AttachedTo Targeted \
         | UseAllOriginZones$ True | Origin$ Battlefield | Destination$ Exile \
         | SubAbility$ DBCleanup\n\
         SVar:DBCleanup:DB$ Cleanup | ClearRemembered$ True\n\
         Oracle:Exile target attacking creature and all artifacts attached to it.";
    let read = text(nova);
    for part in [
        "Effect::RememberTargetsThen { then: &[Effect::ExileAll { filter: &SWEPT",
        "Filter::Or(&[Filter::IsRemembered, Filter::And(&[",
        "Filter::AttachedTo(&Filter::IsRemembered)])",
    ] {
        assert!(read.contains(part), "{part} in {read}");
    }
    assert!(refused(
        &nova.replace("Destination$ Exile", "Destination$ Hand")
    ));
    assert!(refused(&nova.replace(" | SubAbility$ DBCleanup", "")));
}

#[test]
fn some_of_the_targets_are_destroyed_behind_what_all_of_them_got() {
    let blow = "Name:Test Blow\nManaCost:2 R\nTypes:Sorcery\n\
         A:SP$ Pump | ValidTgts$ Creature | TargetMin$ 0 | TargetMax$ 3 | RememberTargets$ True \
         | KW$ HIDDEN CARDNAME can't block. | IsCurse$ True | SubAbility$ DBDestroy\n\
         SVar:DBDestroy:DB$ DestroyAll | ValidCards$ Goblin.IsRemembered | SubAbility$ DBCleanup\n\
         SVar:DBCleanup:DB$ Cleanup | ClearRemembered$ True\n\
         Oracle:Up to three target creatures can't block this turn. Destroy any of them that are Goblins.";
    let read = text(blow);
    for part in [
        "Effect::RememberTargetsThen { then: &[Effect::DestroyAll { filter: &SWEPT",
        ", Filter::IsRemembered])",
        "TargetReq::up_to(",
    ] {
        assert!(read.contains(part), "{part} in {read}");
    }
}
