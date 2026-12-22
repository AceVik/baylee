//! "Hasn't dealt damage yet", against made-up cards.

use super::*;

#[test]
fn a_creature_that_has_not_dealt_damage_yet_is_read_as_a_fact_of_its_object() {
    let shy = read(
        "Name:Shy Ogre\nManaCost:2 R\nTypes:Creature Ogre\nPT:4/2\n\
         S:Mode$ Continuous | AffectedDefined$ Self | Affected$ Card.!dealtDamagetoAny | \
         AddKeyword$ Hexproof",
    );
    assert!(
        shy.abilities[0].contains(
            "Filter::And(&[Filter::This, Filter::Not(&Filter::HasDealtDamage)]), \
             Modifier::AddKeyword(KeywordSet::HEXPROOF)"
        ),
        "{:?}",
        shy.abilities
    );
    let proven = read(
        "Name:Proven Ogre\nManaCost:2 R\nTypes:Creature Ogre\nPT:4/2\n\
         S:Mode$ Continuous | Affected$ Creature.YouCtrl+dealtDamagetoAny | AddKeyword$ Trample",
    );
    assert!(
        proven.abilities[0].contains("Filter::HasDealtDamage")
            && !proven.abilities[0].contains("Filter::Not"),
        "{:?}",
        proven.abilities
    );
}
