//! Emerge given to the spells you cast at their mana cost, against a made-up
//! card.

use super::*;

#[test]
fn emerge_at_the_mana_cost_is_given_on_the_stack() {
    let patron = read(
        "Name:Tide Patron\nManaCost:1 B G U\nTypes:Creature Squid\nPT:3/3\n\
         S:Mode$ Continuous | Affected$ Creature.YouCtrl+wasCast | AffectedZone$ Stack | \
         EffectZone$ Battlefield | AddKeyword$ Emerge:CardManaCost",
    );
    assert!(
        patron.abilities[0].contains("Modifier::GrantEmergeCardManaCost")
            && patron.abilities[0].contains("Filter::InZone(ZoneRef::Stack)"),
        "{:?}",
        patron.abilities
    );
    assert_eq!(patron.emerge, None, "given, not printed");
}
