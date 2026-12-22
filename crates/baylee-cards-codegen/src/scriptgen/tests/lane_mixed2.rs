//! Wordings of the lane "mixed2" ([`super::super::lane_mixed2`]).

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

/// One creature with a rules line and what it names.
fn creature(lines: &str) -> String {
    format!("Name:Ledger Keeper\nManaCost:2 G\nTypes:Creature Goblin\nPT:2/3\n{lines}")
}

/// One sorcery with a rules line and what it names.
fn sorcery(lines: &str) -> String {
    format!("Name:Ledger Entry\nManaCost:X U\nTypes:Sorcery\n{lines}")
}

#[test]
fn a_toughness_is_compared_with_an_amount() {
    let sweep = |atom: &str, amount: &str| {
        sorcery(&format!(
            "A:SP$ DestroyAll | ValidCards$ Creature.{atom}\nSVar:X:{amount}"
        ))
    };
    says(
        &sweep("toughnessLEX", "Count$xPaid"),
        &["Filter::CREATURE, Filter::ToughnessAtMostAmount(&Amount::X)"],
    );
    says(
        &sweep("toughnessLTX", "Count$Valid Island.YouCtrl"),
        &[
            "Filter::Not(&Filter::ToughnessAtLeastAmount(&Amount::CountOf",
            "Filter::HasSubtype(subtypes::land::ISLAND), Filter::ControlledByYou",
        ],
    );
    // A spell has no toughness of its own to measure by.
    refused(&sweep("toughnessLEX", "Count$CardToughness"));
    // Nor is an amount nobody knows a bound.
    refused(&sweep("toughnessLEX", "Count$SomethingUnheardOf"));
}

#[test]
fn the_sources_own_toughness_bounds_an_ability() {
    says(
        &creature(
            "A:AB$ Destroy | Cost$ T | ValidTgts$ Creature.Other+toughnessLTX\nSVar:X:Count$CardToughness",
        ),
        &["Filter::Not(&Filter::ToughnessAtLeastAmount(&Amount::SourceToughness))"],
    );
}

#[test]
fn a_creature_that_outgrows_this_one_is_compared_once_and_asked_twice() {
    let outgrown = |valid: &str, again: &str| {
        creature(&format!(
            "T:Mode$ ChangesZone | Origin$ Any | Destination$ Battlefield | ValidCard$ {valid} | Execute$ Grow | TriggerZones$ Battlefield\n\
             SVar:Grow:DB$ PutCounter | Defined$ Self | CounterType$ P1P1 | CounterNum$ 1 | ConditionCheckSVar$ X\n\
             SVar:X:TriggeredCard$Valid {again}\n\
             SVar:Y:Count$CardPower\n\
             SVar:Z:Count$CardToughness"
        ))
    };
    let valid = "Creature.Other+YouCtrl+powerGTY,Creature.Other+YouCtrl+toughnessGTZ";
    let again = "Creature.powerGTY,Creature.toughnessGTZ";
    says(
        &outgrown(valid, again),
        &[
            "Filter::And(&[Filter::CREATURE, Filter::Another, Filter::ControlledByYou])",
            "condition = Some(Condition::EvolveFromEvent)",
        ],
    );
    // The two halves speak of different creatures, or the effect asks
    // something else than the trigger did: that is no such comparison, and
    // is read clause by clause.
    for (valid, again) in [
        (
            "Creature.Other+YouCtrl+powerGTY,Creature.Other+OppCtrl+toughnessGTZ",
            again,
        ),
        (
            "Creature.Other+YouCtrl+powerGTZ,Creature.Other+YouCtrl+toughnessGTY",
            again,
        ),
        (valid, "Creature.powerGTY,Creature.toughnessGTZ+nonToken"),
    ] {
        assert!(!said(&outgrown(valid, again)).contains("EvolveFromEvent"));
    }
}
