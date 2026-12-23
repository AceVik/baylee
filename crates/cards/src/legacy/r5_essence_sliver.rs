//! Essence Sliver as rules revision 5 holds it: a stub. Fixed in revision 6
//! (`COMPAT(rules_revision 6)`). A verbatim copy of the definition from before
//! the fix, so a record from before it replays with the hashes it holds. Never
//! edit.

use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

card!(
    index = index::ESSENCE_SLIVER,
    oracle_id = "1f35f5e3-ddd1-4293-96f8-1181bbda77eb",
    scryfall_id = "54e01152-944b-47dc-838e-753925ac64e2",
    color_identity = ColorSet::from_slice(&[Color::White]),
    faces = &[face!(
        name = "Essence Sliver",
        mana_cost = mana!("{3}{W}"),
        types = TypeSet::CREATURE,
        subtypes = &[subtypes::creature::SLIVER],
        power = Some(3),
        toughness = Some(3),
    ),],
);

// TODO(card): implement abilities, see docs/card-dsl.md.
