use super::{cats, parse, read, refusal_reason};

const AMONG_CREATURES: &str =
    "Filter::PowerEqualsAmount(&Amount::GreatestPowerAmong(&Filter::CREATURE))";

/// The one filter in `body`'s statics or abilities that asks for the greatest
/// power, as written.
fn holds(body: &crate::body::CardBody, filter: &str) -> bool {
    body.statics.contains(filter) || body.abilities.iter().any(|a| a.contains(filter))
}

#[test]
fn a_creature_with_the_greatest_power_is_a_target_ties_included() {
    let body = read(
        "Name:Level the Field\nManaCost:3 W\nTypes:Sorcery\n\
         A:SP$ Destroy | ValidTgts$ Creature.greatestPower",
    );
    assert!(
        holds(
            &body,
            &format!("Filter::And(&[Filter::CREATURE, {AMONG_CREATURES}])")
        ),
        "{body:?}"
    );
}

#[test]
fn the_greatest_power_keeps_its_controller_and_counts_the_other_side() {
    let body = read(
        "Name:Rule of the Strong\nManaCost:4 R\nTypes:Enchantment\n\
         T:Mode$ Phase | Phase$ Upkeep | ValidPlayer$ You | TriggerZones$ Battlefield | Execute$ Reward | CheckSVar$ N | SVarCompare$ EQ0\n\
         SVar:Reward:DB$ Draw | NumCards$ 1\n\
         SVar:N:Count$Valid Creature.greatestPower+YouDontCtrl",
    );
    assert!(
        holds(
            &body,
            &format!(
                "Filter::And(&[Filter::CREATURE, {AMONG_CREATURES}, Filter::Not(&Filter::ControlledByYou)])"
            )
        ),
        "{body:?}"
    );
}

/// A permanent that is no creature can have a printed power (a Vehicle), and
/// it is not "a creature with the greatest power": the clause comes with the
/// atom when the base did not say it.
#[test]
fn the_greatest_power_is_asked_of_creatures_only() {
    let body = read(
        "Name:Banner of Might\nManaCost:2 G\nTypes:Enchantment Aura\nK:Enchant:Permanent\n\
         T:Mode$ ChangesZone | Origin$ Any | Destination$ Battlefield | ValidCard$ Card.Self | IsPresent$ Permanent.EnchantedBy+greatestPower | Execute$ Reward\n\
         SVar:Reward:DB$ Draw | NumCards$ 1",
    );
    assert!(
        holds(&body, &format!("Filter::CREATURE, {AMONG_CREATURES}")),
        "{body:?}"
    );
}

/// In a card zone there is no "among creatures on the battlefield" to be the
/// greatest of, and the per-player form is another sentence.
#[test]
fn the_greatest_power_off_the_battlefield_and_per_player_stay_refused() {
    let refusal = |line: &str| {
        let script = parse(&format!(
            "Name:Misplaced Pride\nManaCost:2 B\nTypes:Sorcery\n{line}"
        ));
        refusal_reason(&script, &cats(), None).unwrap_or_default()
    };
    assert_eq!(
        refusal(
            "A:SP$ ChangeZone | ValidTgts$ Creature.greatestPower+YouOwn | Origin$ Graveyard | Destination$ Hand"
        ),
        "filter atom `greatestPower`"
    );
    assert_eq!(
        refusal("A:SP$ Destroy | ValidTgts$ Creature.greatestPowerControlledByYou"),
        "filter atom `greatestPowerControlledByYou`"
    );
}
