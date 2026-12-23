//! Laquatus's Champion as rules revision 5 holds it: a stub. Fixed in revision
//! 6 (`COMPAT(rules_revision 6)`). A verbatim copy of the definition from
//! before the fix, so a record from before it replays with the hashes it holds.
//! Never edit.

use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

card!(
    index = index::LAQUATUS_S_CHAMPION,
    oracle_id = "693ddb18-00d2-4784-90a0-701a64195034",
    scryfall_id = "0e7ed355-894a-4592-9a64-ef061550d560",
    color_identity = ColorSet::from_slice(&[Color::Black]),
    faces = &[face!(
        name = "Laquatus's Champion",
        mana_cost = mana!("{4}{B}{B}"),
        types = TypeSet::CREATURE,
        subtypes = &[subtypes::creature::NIGHTMARE, subtypes::creature::HORROR],
        power = Some(6),
        toughness = Some(3),
    ),],
);

// TODO(card): implement abilities, see docs/card-dsl.md.
