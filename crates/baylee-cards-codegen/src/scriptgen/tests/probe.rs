//! Which parameter a refusal names, on scripts written for the test.

use super::*;

const FACE: &str = "Name:Test\nManaCost:2 R\nTypes:Creature Goblin\nPT:2/2\n";

fn first(text: &str) -> Blocker {
    let script = parse(text);
    assert!(transcode(&script, &cats(), None).is_none(), "{text}");
    let found = diagnose(&script, &cats(), None);
    found.blockers.into_iter().next().expect("it is refused")
}

/// An attack trigger that does this.
fn attack(ability: &str) -> String {
    format!(
        "{FACE}T:Mode$ Attacks | ValidCard$ Card.Self | Execute$ Do\nSVar:Do:{ability}\n\
         SVar:Gain:DB$ GainLife | Defined$ You | LifeAmount$ 1\n"
    )
}

#[test]
fn the_parameter_in_the_way_is_named_and_not_the_last_one_looked_at() {
    for (ability, cause) in [
        (
            "DB$ PutCounterAll | ValidTgts$ Opponent | ValidCards$ Creature | CounterType$ P1P1 | CounterNum$ 1",
            "`PutCounterAll` refused at `ValidTgts$ Opponent`",
        ),
        (
            "DB$ LosesGame | Defined$ Juggler",
            "`LosesGame` refused at `Defined$ Juggler`",
        ),
    ] {
        let found = first(&attack(ability));
        assert_eq!(found.cause, cause);
        assert_eq!(found.evidence, Evidence::Named, "{ability}");
    }
}

#[test]
fn a_line_below_the_one_the_reader_stopped_on_can_be_at_fault() {
    let found = first(&attack(
        "DB$ Tap | ValidTgts$ Creature | SubAbility$ Flip\n\
         SVar:Flip:DB$ FlipCoin | NoCall$ True | HeadsSubAbility$ Gain",
    ));
    assert_eq!(found.cause, "`FlipCoin` refused at `NoCall$ True`");
}

#[test]
fn a_reason_that_leaves_the_parameter_open_gets_it_added() {
    let found = first(&attack(
        "DB$ ChangeZone | Origin$ Sideboard | Destination$ Hand | ChangeType$ Card | \
         ChangeNum$ 1 | Hidden$ True",
    ));
    assert!(
        found
            .cause
            .starts_with("`ChangeZone` with neither a target nor `Defined$`: "),
        "{}",
        found.cause
    );
    assert!(leaves_the_parameter_open(
        "`ChangeZone` with neither a target nor `Defined$`"
    ));
    assert!(!leaves_the_parameter_open(&found.cause));
    assert!(leaves_the_parameter_open("unreadable value in `Draw`"));
    assert!(!leaves_the_parameter_open("filter atom `juggled`"));
}
