//! Wordings of effects, modes and choices ([`super::super::lane_effects`]).

use super::read;

/// The statics and the abilities of a script this reader takes, as one text.
fn said(script: &str) -> String {
    let body = read(script);
    format!("{}{}", body.statics, body.abilities.join("\n"))
}

#[track_caller]
fn says(script: &str, needles: &[&str]) {
    let said = said(script);
    for needle in needles {
        assert!(said.contains(needle), "no `{needle}` in\n{said}");
    }
}

#[track_caller]
fn refused(script: &str) {
    assert!(super::refused(script), "read as\n{}", said(script));
}

/// An instant with a rules line and what it names.
fn instant(cost: &str, lines: &str) -> String {
    format!("Name:Ledger Entry\nManaCost:{cost}\nTypes:Instant\n{lines}")
}

/// A creature with a rules line and what it names.
fn creature(lines: &str) -> String {
    format!("Name:Ledger Keeper\nManaCost:2 G\nTypes:Creature Goblin\nPT:2/2\n{lines}")
}

#[test]
fn a_spell_for_the_player_under_attack_asks_both_clauses() {
    let gain = |count: &str| {
        instant(
            "W",
            &format!(
                "A:SP$ GainLife | LifeAmount$ 3 | CheckSVar$ X | ActivationPhases$ Declare Attackers\nSVar:X:{count}"
            ),
        )
    };
    says(
        &gain("PlayerCountPropertyYou$HasPropertyBeenAttackedThisCombat"),
        &[
            "condition = Some(Condition::All(&[Condition::DuringStep(StepKind::DeclareAttackers), Condition::YouWereAttackedThisCombat]))",
        ],
    );
    // An opponent under attack is somebody else's clause.
    refused(&gain(
        "PlayerCountPropertyOpponent$HasPropertyBeenAttackedThisCombat",
    ));
}

#[test]
fn choosing_up_to_one_mode_on_a_trigger_adds_a_mode_that_does_nothing() {
    let modes = "SVar:Gain:DB$ GainLife | LifeAmount$ 5\nSVar:Draw:DB$ Draw";
    let enters = "T:Mode$ ChangesZone | Origin$ Any | Destination$ Battlefield | ValidCard$ Card.Self | Execute$ Pick";
    says(
        &creature(&format!(
            "{enters}\nSVar:Pick:DB$ Charm | Choices$ Gain,Draw | MinCharmNum$ 0\n{modes}"
        )),
        &["mode!(&[Effect::draw(1)]), mode!(&[])]"],
    );
    // "Choose one" has no such way out.
    let one = said(&creature(&format!(
        "{enters}\nSVar:Pick:DB$ Charm | Choices$ Gain,Draw\n{modes}"
    )));
    assert!(!one.contains("mode!(&[])"), "{one}");
    // "That hasn't been chosen" would count the way out as a choice.
    refused(&creature(&format!(
        "{enters}\nSVar:Pick:DB$ Charm | Choices$ Gain,Draw | MinCharmNum$ 0 | ChoiceRestriction$ ThisGame\n{modes}"
    )));
}

#[test]
fn an_announced_x_on_a_modal_spell_is_the_one_in_its_cost() {
    let charm = |x: &str| {
        instant(
            "X G",
            &format!(
                "A:SP$ Charm | Choices$ Gain,Draw | Announce$ X\nSVar:Gain:DB$ GainLife | LifeAmount$ X\nSVar:Draw:DB$ Draw\nSVar:X:{x}"
            ),
        )
    };
    says(&charm("Count$xPaid"), &["Amount::X"]);
    refused(&charm("Count$Valid Creature.YouCtrl"));
}

#[test]
fn a_scry_of_target_player_is_not_the_controllers() {
    let scry = |who: &str| instant("U", &format!("A:SP$ Scry | ScryNum$ 2{who}"));
    says(&scry(""), &["Effect::scry(2)"]);
    refused(&scry(" | ValidTgts$ Player"));
}
