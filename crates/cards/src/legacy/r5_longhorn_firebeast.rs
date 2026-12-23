//! Longhorn Firebeast as rules revision 5 holds it: a stub. Fixed in revision 6
//! (`COMPAT(rules_revision 6)`). A verbatim copy of the definition from before
//! the fix, so a record from before it replays with the hashes it holds. Never
//! edit.

use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

card!(
    index = index::LONGHORN_FIREBEAST,
    oracle_id = "c6ca1f21-3aaf-4a5e-938e-7daed67a9d6e",
    scryfall_id = "bf0dcf33-8d3f-429c-8ad8-a65d07d7c790",
    color_identity = ColorSet::from_slice(&[Color::Red]),
    faces = &[face!(
        name = "Longhorn Firebeast",
        mana_cost = mana!("{2}{R}"),
        types = TypeSet::CREATURE,
        subtypes = &[
            subtypes::creature::ELEMENTAL,
            subtypes::creature::OX,
            subtypes::creature::BEAST
        ],
        power = Some(3),
        toughness = Some(2),
    ),],
);

// TODO(card): implement abilities, see docs/card-dsl.md.
