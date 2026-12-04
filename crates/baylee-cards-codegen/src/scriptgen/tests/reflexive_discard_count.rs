use super::*;

#[test]
fn discarded_count_bounds_a_reflexive_target_group() {
    let script = "Name:Discarding Watcher\nTypes:Creature Wizard\nPT:2/2\n\
        T:Mode$ ChangesZone | Origin$ Any | Destination$ Battlefield | ValidCard$ Card.Self | Execute$ Choice\n\
        SVar:Choice:DB$ Discard | DiscardValid$ Card | AnyNumber$ True | Optional$ True | Mode$ TgtChoose | RememberDiscarded$ True | SubAbility$ Reflex\n\
        SVar:Reflex:DB$ ImmediateTrigger | ConditionDefined$ Remembered | ConditionPresent$ Card | ConditionCompare$ GE1 | RememberObjects$ Remembered | Execute$ Weaken | SubAbility$ Cleanup | TriggerDescription$ When you do, weaken up to that many target creatures.\n\
        SVar:Weaken:DB$ Pump | ValidTgts$ Creature | TargetMin$ 0 | TargetMax$ N | NumAtt$ -1 | NumDef$ -1\n\
        SVar:N:TriggerRemembered$Amount\n\
        SVar:Cleanup:DB$ Cleanup | ClearRemembered$ True\n\
        Oracle:When this creature enters, you may discard any number of cards. When you do, up to that many target creatures each get -1/-1 until end of turn.";
    let body = read(script);
    let ability = &body.abilities[0];
    assert!(
        ability.contains("Effect::DiscardAnyNumberForPlayers"),
        "{ability}"
    );
    assert!(ability.contains("Effect::CaptureAffected"), "{ability}");
    assert!(
        ability.contains("ReflexiveWhen::ControllerDiscardedInCapture"),
        "{ability}"
    );
    assert!(
        ability.contains("TargetConstraint::UpToEventAmount"),
        "{ability}"
    );

    let graveyard = script
        .replace("DiscardValid$ Card", "DiscardValid$ Land")
        .replace(
            "DB$ Pump | ValidTgts$ Creature | TargetMin$ 0 | TargetMax$ N | NumAtt$ -1 | NumDef$ -1",
            "DB$ ChangeZone | ValidTgts$ Permanent.nonLand+YouCtrl | TargetMin$ 0 | TargetMax$ N | Origin$ Graveyard | Destination$ Hand",
        );
    let returned = read(&graveyard);
    assert!(returned.abilities[0].contains("Effect::CaptureAffected"));
    assert!(returned.abilities[0].contains("TargetConstraint::UpToEventAmount"));
    assert!(refused(
        &graveyard.replace("Destination$ Hand", "Destination$ Battlefield")
    ));

    for changed in [
        script.replace("TriggerRemembered$Amount", "Count$xPaid"),
        script.replace("ConditionCompare$ GE1", "ConditionCompare$ EQ2"),
        script.replace("RememberObjects$ Remembered", "RememberObjects$ Targeted"),
        script.replace(
            "TriggerDescription$ When you do",
            "TriggerDescription$ Whenever you do",
        ),
        script.replace(
            " | TriggerDescription$ When you do, weaken up to that many target creatures.",
            "",
        ),
        script.replace(
            "ValidCard$ Card.Self | Execute$ Choice",
            "ValidCard$ Card.Self | OptionalDecider$ You | Execute$ Choice",
        ),
        script.replace("NumDef$ -1", "NumDef$ -1 | SubAbility$ Cleanup"),
    ] {
        assert!(
            refused(&changed),
            "unsupported binding was accepted: {changed}"
        );
    }
}
