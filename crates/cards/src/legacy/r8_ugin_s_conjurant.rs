//! Ugin's Conjurant before the revision 9 correction. `COMPAT(rules_revision 9)`

use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

card!(
    index = index::UGIN_S_CONJURANT,
    oracle_id = "787055e6-5d65-458e-a56e-66ef0574d2ca",
    scryfall_id = "9957ecca-5ea0-446f-bfd3-46c2aaa42f08",
    coverage = Coverage::Generated,
    faces = &[face!(
        name = "Ugin's Conjurant",
        mana_cost = mana!("{X}"),
        types = TypeSet::CREATURE,
        subtypes = &[subtypes::creature::SPIRIT, subtypes::creature::MONK],
        power = Some(0),
        toughness = Some(0),
        enter_modifiers = &[EnterModifier::WithCounters {
            kind: CounterKind::P1P1,
            amount: Amount::X
        }],
    ),],
    abilities = &[static_ability!(
        Filter::This,
        Modifier::CountersPreventDamage(CounterKind::P1P1)
    ),],
);
