//! Fire Servant before the revision 9 correction. `COMPAT(rules_revision 9)`

use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

static SOURCE1: Filter = Filter::Or(&[
    Filter::And(&[Filter::HasType(TypeSet::INSTANT), Filter::ControlledByYou]),
    Filter::And(&[Filter::HasType(TypeSet::SORCERY), Filter::ControlledByYou]),
]);

card!(
    index = index::FIRE_SERVANT,
    oracle_id = "dbf64afa-ace6-44b9-b47f-750c7e52cc29",
    scryfall_id = "f3af0acc-258e-4979-bab7-7792006ec7bc",
    color_identity = ColorSet::from_slice(&[Color::Red]),
    coverage = Coverage::Generated,
    faces = &[face!(
        name = "Fire Servant",
        mana_cost = mana!("{3}{R}{R}"),
        types = TypeSet::CREATURE,
        subtypes = &[subtypes::creature::ELEMENTAL],
        power = Some(4),
        toughness = Some(3),
    ),],
    abilities = &[static_ability!(
        Filter::Any,
        Modifier::MultiplyDamageFrom {
            sources: &SOURCE1,
            factor: 2,
            combat_only: false,
            noncombat_only: false,
            recipients: DamageRecipients::Any
        }
    ),],
);
