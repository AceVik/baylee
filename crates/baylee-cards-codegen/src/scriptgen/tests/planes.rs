use super::{read, refused};

#[test]
fn a_planar_type_is_one_name_and_does_not_grant_another_type() {
    use crate::scryfall::current_type_line;
    assert_eq!(current_type_line("Plane — The Great Forest"), "Plane");
    assert_eq!(current_type_line("Plane — Island"), "Plane");
    assert_eq!(current_type_line("Land — Island"), "Land — Island");
    assert_eq!(
        current_type_line("Planeswalker — Jace"),
        "Planeswalker — Jace"
    );
}

#[test]
fn a_plane_listens_in_command_including_when_its_zone_is_implicit() {
    for (mode, event) in [
        ("ChaosEnsues", "ChaosEnsues"),
        ("PlaneswalkedTo", "PlaneswalkedTo"),
        ("PlaneswalkedFrom", "PlaneswalkedAway"),
    ] {
        for zone in ["", " | TriggerZones$ Command"] {
            let script = format!("Types:Plane\nT:Mode$ {mode}{zone} | Execute$ A\nSVar:A:DB$ Draw");
            let ability = &read(&script).abilities[0];
            assert!(ability.contains(&format!("Trigger::{event}")));
            assert!(ability.contains("zone = TriggerZone::Command"));
            assert!(refused(&script.replace("Types:Plane", "Types:Artifact")));
            assert!(refused(
                &script.replace("Types:Plane", "Types:Planeswalker")
            ));
            if !zone.is_empty() {
                assert!(refused(&script.replace("Command", "Battlefield")));
            }
        }
    }
}

#[test]
fn a_walk_away_is_specific_to_this_plane() {
    let script = "Types:Plane\nT:Mode$ PlaneswalkedFrom | ValidCard$ Plane.Self | Execute$ A\nSVar:A:DB$ Draw";
    assert!(read(script).abilities[0].contains("Trigger::PlaneswalkedAway"));
    assert!(refused(&script.replace("Plane.Self", "Plane.Other")));
}

#[test]
fn planeswalk_is_a_resolving_instruction() {
    assert!(read("Types:Sorcery\nA:SP$ Planeswalk").abilities[0].contains("Effect::Planeswalk"));
}

#[test]
fn a_planar_land_grant_must_apply_in_command() {
    let rule = "Types:Plane\nS:Mode$ Continuous | AdjustLandPlays$ Unlimited | Affected$ You | EffectZone$ Command";
    assert!(read(rule).abilities[0].contains("ExtraLandDrops(u8::MAX)"));
    assert!(refused(&rule.replace("Plane", "Artifact")));
    assert!(refused(&rule.replace("Command", "Battlefield")));
    assert!(refused(&rule.replace("You", "Opponent")));
}

#[test]
fn library_top_restrictions_need_an_exact_scope() {
    let rule = "Types:Plane\nS:Mode$ CantBeCast | EffectZone$ Command | ValidCard$ Card.sharesCardTypeWith EachTopLibrary";
    assert!(read(rule).abilities[0].contains("CantCastSharingLibraryTop"));
    assert!(refused(&rule.replace("EachTopLibrary", "TopLibrary")));
    assert!(refused(&rule.replace("Command", "Exile")));
    assert!(refused(&format!("{rule} | Caster$ Opponent")));
}

#[test]
fn a_revealed_draw_cannot_be_a_different_draw() {
    let rule = "Types:Plane\nR:Event$ Draw | ReplaceWith$ A | ValidPlayer$ Player | ActiveZones$ Command\nSVar:A:DB$ Draw | NumCards$ 1 | RememberDrawn$ True | SubAbility$ B | Defined$ ReplacedPlayer\nSVar:B:DB$ Reveal | RevealValid$ Card.IsRemembered | SubAbility$ C | Defined$ ReplacedPlayer\nSVar:C:DB$ Cleanup | ClearRemembered$ True";
    assert!(read(rule).abilities[0].contains("RevealsEveryDraw"));
    assert!(refused(&rule.replace("NumCards$ 1", "NumCards$ 2")));
    assert!(refused(&rule.replace("ReplacedPlayer", "You")));
    assert!(refused(&rule.replace("Card.IsRemembered", "Card")));
}
