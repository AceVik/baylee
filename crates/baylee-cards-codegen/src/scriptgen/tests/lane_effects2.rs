//! Instructions of the second effects lane ([`super::super::lane_effects2`]).

use super::read;

/// The abilities of a script this reader takes, as one text.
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

fn sorcery(cost: &str, lines: &str) -> String {
    format!("Name:Ledger Entry\nManaCost:{cost}\nTypes:Sorcery\n{lines}")
}

#[test]
fn a_limited_total_is_read_beside_the_count() {
    let bury = |keys: &str| {
        sorcery(
            "2 B",
            &format!(
                "A:SP$ ChangeZone | Origin$ Graveyard | Destination$ Battlefield | ValidTgts$ Creature.YouOwn | {keys}"
            ),
        )
    };
    says(
        &bury("TargetMin$ 0 | TargetMax$ 4 | MaxTotalTargetCMC$ 5"),
        &[
            "TargetReq::up_to(TargetSpec::CardInGraveyard(&Filter::CREATURE, PlayerRel::You), 4)",
            ".with_constraint(TargetConstraint::TotalAtMost { of: TargetMeasure::ManaValue, most: &Amount::Fixed(5) })",
        ],
    );
    says(
        &format!(
            "{}\nSVar:N:Count$ValidGraveyard Creature.YouOwn",
            bury("TargetMin$ 0 | TargetMax$ N | MaxTotalTargetPower$ 7")
        ),
        &[
            ", 255).with_constraint(TargetConstraint::TotalAtMost { of: TargetMeasure::Power, most: &Amount::Fixed(7) })",
        ],
    );
    // One target, a required one, and a limit nobody announced.
    refused(&bury("MaxTotalTargetCMC$ 5"));
    refused(&bury("TargetMin$ 2 | TargetMax$ 2 | MaxTotalTargetCMC$ 5"));
    refused(&format!(
        "{}\nSVar:N:Count$CardsInYourHand",
        bury("TargetMin$ 0 | TargetMax$ 4 | MaxTotalTargetCMC$ N")
    ));
}

#[test]
fn a_limit_of_x_is_the_x_that_was_announced() {
    let line = |cost: &str| {
        format!(
            "Name:Ledger Beast\nManaCost:{cost}\nTypes:Creature Beast\nPT:2/2\nT:Mode$ ChangesZone | Origin$ Any | Destination$ Battlefield | ValidCard$ Card.Self | Execute$ Break\nSVar:Break:DB$ Destroy | ValidTgts$ Artifact | TargetMin$ 0 | TargetMax$ 3 | MaxTotalTargetCMC$ X\nSVar:X:Count$xPaid"
        )
    };
    says(&line("X G"), &["most: &Amount::X }"]);
    refused(&line("2 G"));
}
