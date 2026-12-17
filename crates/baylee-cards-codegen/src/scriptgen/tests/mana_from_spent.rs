//! "Whenever you cast a creature spell, if three or more mana from creatures
//! was spent to cast it" (Inga and Esika) and "if mana from a Treasure was
//! spent to cast it": a cast trigger's `ValidSA$ Spell.ManaFrom<kind>[_<n>]`
//! read as `Filter::ManaFromSpentAtLeast` beside the spell's own filter. The
//! scripts are written for these tests, in the reference's syntax.

use super::*;

#[test]
fn mana_from_creatures_joins_the_cast_triggers_filter() {
    let body = read(
        "Name:Probe Grove\nManaCost:2 G\nTypes:Enchantment\n\
         T:Mode$ SpellCast | ValidCard$ Creature | ValidSA$ Spell.ManaFromCreature_2 | ValidActivatingPlayer$ You | Execute$ TrigDraw | TriggerZones$ Battlefield | TriggerDescription$ Whenever you cast a creature spell, if two or more mana from creatures was spent to cast it, draw a card.\n\
         SVar:TrigDraw:DB$ Draw",
    );
    assert!(
        body.statics.contains(
            "Filter::And(&[Filter::YOUR_CREATURE, Filter::ManaFromSpentAtLeast(SpentManaSource::Creature, 2)])"
        ),
        "{:?}",
        body.statics
    );
    assert!(
        body.abilities[0].starts_with("triggered!(Trigger::SpellCast(&TRIGGER"),
        "{:?}",
        body.abilities
    );
}

#[test]
fn mana_from_a_treasure_is_at_least_one() {
    let body = read(
        "Name:Probe Hoard\nManaCost:1 R\nTypes:Enchantment\n\
         T:Mode$ SpellCast | ValidCard$ Card | ValidActivatingPlayer$ You | TriggerZones$ Battlefield | ValidSA$ Spell.ManaFromTreasure | Execute$ TrigDraw | TriggerDescription$ Whenever you cast a spell, if mana from a Treasure was spent to cast it, draw a card.\n\
         SVar:TrigDraw:DB$ Draw",
    );
    assert!(
        body.statics.contains(
            "Filter::And(&[Filter::ControlledByYou, Filter::ManaFromSpentAtLeast(SpentManaSource::Treasure, 1)])"
        ),
        "{:?}",
        body.statics
    );
}

/// Another kind of source, or a count that is zero or no number, is no
/// reading.
#[test]
fn other_mana_sources_are_not_this_reading() {
    let script = |sa: &str| {
        format!(
            "Name:Probe Grove\nManaCost:2 G\nTypes:Enchantment\n\
             T:Mode$ SpellCast | ValidCard$ Creature | ValidSA$ {sa} | ValidActivatingPlayer$ You | Execute$ TrigDraw | TriggerZones$ Battlefield | TriggerDescription$ Whenever you cast a creature spell, draw a card.\n\
             SVar:TrigDraw:DB$ Draw"
        )
    };
    assert!(refused(&script("Spell.ManaFromArtifact")));
    assert!(refused(&script("Spell.ManaFromCreature_0")));
    assert!(refused(&script("Spell.ManaFromCreature_x")));
}
