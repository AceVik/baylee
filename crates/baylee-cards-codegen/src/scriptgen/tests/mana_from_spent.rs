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

/// With no other qualifier the filter is the mana alone; and the mana of one
/// named card ("using mana produced by this") is not this reading.
#[test]
fn the_mana_alone_and_a_named_sources_mana() {
    let body = read(
        "Name:Probe Vault\nManaCost:2\nTypes:Artifact\n\
         T:Mode$ SpellCast | ValidCard$ Card | TriggerZones$ Battlefield | ValidSA$ Spell.ManaFromCreature | Execute$ TrigGain | TriggerDescription$ Whenever a player casts a spell, if mana from a creature was spent to cast it, you gain 1 life.\n\
         SVar:TrigGain:DB$ GainLife | LifeAmount$ 1",
    );
    assert!(
        body.statics.contains(
            "static TRIGGER1: Filter = Filter::ManaFromSpentAtLeast(SpentManaSource::Creature, 1);"
        ),
        "{:?}",
        body.statics
    );
    let named = transcode(
        &parse(
            "Name:Probe Forge\nManaCost:2\nTypes:Artifact\n\
             T:Mode$ SpellCast | ValidCard$ Permanent | ValidSA$ Spell.ManaFromCard.StrictlySelf | ValidActivatingPlayer$ You | TriggerZones$ Battlefield | Execute$ TrigGain | TriggerDescription$ Whenever you cast a permanent spell using mana produced by CARDNAME, you gain 1 life.\n\
             SVar:TrigGain:DB$ GainLife | LifeAmount$ 1",
        ),
        &cats(),
        None,
    );
    assert!(
        named.is_none_or(|body| body
            .abilities
            .iter()
            .chain(std::iter::once(&body.statics))
            .all(|line| !line.contains("ManaFromSpentAtLeast"))),
        "a named source's mana is another sentence"
    );
}

/// "If at least four mana was spent to cast it" (*Sahagin*), "if no mana was
/// spent" (*Vexing Bauble*), "less than its mana value" (*Tokka & Rahzar*).
#[test]
fn the_amount_of_mana_spent_joins_the_filter_too() {
    let script = |valid: &str, spent: &str| {
        format!(
            "Name:Probe Meter\nManaCost:2\nTypes:Artifact\n\
             T:Mode$ SpellCast | ValidCard$ {valid} | ValidActivatingPlayer$ You | \
             TriggerZones$ Battlefield | {spent} | Execute$ TrigDraw\n\
             SVar:TrigDraw:DB$ Draw\n\
             SVar:X:Count$CardManaCost\n\
             SVar:Y:Count$CardPower"
        )
    };
    for (valid, spent, filter) in [
        (
            "Card.nonCreature",
            "ValidSA$ Spell.ManaSpent GE4",
            "Filter::ManaFromSpentAtLeast(SpentManaSource::Any, 4)",
        ),
        (
            "Card.nonCreature",
            "ValidSAonCard$ Spell.ManaSpent GE8",
            "Filter::ManaFromSpentAtLeast(SpentManaSource::Any, 8)",
        ),
        (
            "Card",
            "ValidSA$ Spell.ManaSpent EQ0",
            "Filter::Not(&Filter::ManaFromSpentAtLeast(SpentManaSource::Any, 1))",
        ),
        (
            "Card",
            "ValidSAonCard$ Spell.ManaSpent LTX",
            "Filter::ManaSpentBelowManaValue",
        ),
    ] {
        let body = read(&script(valid, spent));
        assert!(body.statics.contains(filter), "{spent}: {:?}", body.statics);
        assert!(
            body.abilities[0].starts_with("triggered!(Trigger::SpellCast(&TRIGGER"),
            "{:?}",
            body.abilities
        );
    }
    // This card's own mana value, another number and "exactly four" are
    // other words.
    for spent in [
        "ValidSA$ Spell.ManaSpent LTX",
        "ValidSAonCard$ Spell.ManaSpent LTY",
        "ValidSA$ Spell.ManaSpent EQ4",
        "ValidSA$ Spell.ManaSpent GTY",
    ] {
        assert!(refused(&script("Card", spent)), "{spent}");
    }
}

/// "Counter target spell if no mana was spent to cast it" (*Nix*).
#[test]
fn a_target_spell_is_asked_about_its_payment() {
    let script = |spent: &str| {
        format!(
            "Name:Probe Snap\nManaCost:U\nTypes:Instant\n\
             A:SP$ Counter | TargetType$ Spell | ValidTgts$ Card | ConditionDefined$ Targeted | \
             ConditionPresent$ Spell.ManaSpent {spent}"
        )
    };
    let body = read(&script("EQ0"));
    assert!(
        body.statics
            .contains("Filter::Not(&Filter::ManaFromSpentAtLeast(SpentManaSource::Any, 1))"),
        "{}",
        body.statics
    );
    assert!(
        body.abilities[0].contains("Effect::IfTargetMatches { filter: &COND"),
        "{:?}",
        body.abilities
    );
    assert!(refused(&script("LE3")));
}
