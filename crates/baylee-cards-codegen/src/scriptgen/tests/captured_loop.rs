//! Loops over the objects an earlier line acted on, on small invented scripts.
use super::{read_with_tokens, refused_with_tokens};

/// Every artifact is destroyed, and each controller gets a Goblin for theirs.
const RUIN: &str = "Name:Fair Ruin\nManaCost:3 R\nTypes:Sorcery\n\
    A:SP$ DestroyAll | ValidCards$ Artifact | RememberDestroyed$ True | SubAbility$ Each\n\
    SVar:Each:DB$ RepeatEach | UseImprinted$ True | DefinedCards$ DirectRemembered | RepeatSubAbility$ Make | ChangeZoneTable$ True | SubAbility$ Forget\n\
    SVar:Make:DB$ Token | TokenScript$ r_1_1_goblin | TokenOwner$ ImprintedController\n\
    SVar:Forget:DB$ Cleanup | ClearRemembered$ True";

#[test]
fn each_destroyed_permanent_gives_its_controller_a_token() {
    let line = &read_with_tokens(RUIN).abilities[0];
    let (destroy, each) = line.split_once("then: &[").expect("two halves");
    assert!(
        destroy.contains("Effect::CaptureAffected { first: &[Effect::destroy_all("),
        "{line}"
    );
    assert!(
        each.starts_with(
            "Effect::ForEachRemembered { filter: &Filter::Any, effects: &[\
             Effect::CreateTokensFor { player: PlayerRel::EventPlayer, "
        ),
        "the controller is the one of the current permanent: {line}"
    );
    // The value is a flag, and the lower-case spelling closes the same scope.
    let lower = RUIN.replace("ClearRemembered$ True", "ClearRemembered$ true");
    assert_eq!(&read_with_tokens(&lower).abilities[0], line);

    for (from, to) in [
        // Its owner is somebody else as soon as control has changed.
        ("ImprintedController", "ImprintedOwner"),
        // Without the flag `Remembered` is all of them, in every round.
        ("UseImprinted$ True | ", ""),
        ("UseImprinted$ True", "UseImprinted$ False"),
        // Each of these changes what the loop does.
        ("RepeatSubAbility$", "ChooseOrder$ True | RepeatSubAbility$"),
        (
            "RepeatSubAbility$",
            "ClearRemembered$ True | RepeatSubAbility$",
        ),
        ("RepeatSubAbility$", "Zone$ Exile | RepeatSubAbility$"),
        ("DirectRemembered", "Targeted"),
        // Nothing was captured.
        ("RememberDestroyed$ True | ", ""),
        ("ClearRemembered$ True", "ClearRemembered$ False"),
    ] {
        assert!(RUIN.contains(from));
        assert!(
            refused_with_tokens(&RUIN.replace(from, to)),
            "{from} -> {to}"
        );
    }
}

#[test]
fn a_loop_over_one_kind_keeps_the_kind() {
    let lands = RUIN.replace("DirectRemembered", "DirectRemembered.Land");
    let line = &read_with_tokens(&lands).abilities[0];
    assert!(
        line.contains("Effect::ForEachRemembered { filter: &Filter::LAND, "),
        "{line}"
    );
    assert!(refused_with_tokens(
        &RUIN.replace("DirectRemembered", "DirectRemembered.Nonsense")
    ));
}

#[test]
fn a_creature_dealt_damage_this_way_is_pumped() {
    let sting = "Name:Stinging Rebuke\nManaCost:R\nTypes:Instant\n\
        A:SP$ DealDamage | ValidTgts$ Any | NumDmg$ 1 | RememberDamaged$ True | SubAbility$ Grow\n\
        SVar:Grow:DB$ Pump | Defined$ Remembered.Creature | NumAtt$ +2 | SubAbility$ Forget\n\
        SVar:Forget:DB$ Cleanup | ClearRemembered$ True";
    let card = read_with_tokens(sting);
    let line = &card.abilities[0];
    assert!(
        line.contains("Effect::CaptureAffected { first: &[Effect::DealDamage"),
        "{line}"
    );
    assert!(line.contains("power: Amount::Fixed(2)"), "{line}");
    assert!(
        card.statics
            .contains("Filter::And(&[Filter::IsRemembered, Filter::CREATURE])"),
        "only a creature, and only the damaged one: {}",
        card.statics
    );
    assert!(refused_with_tokens(
        &sting.replace("RememberDamaged$ True | ", "")
    ));
    assert!(refused_with_tokens(
        &sting.replace("Remembered.Creature", "Remembered.Creature,Artifact")
    ));
}
