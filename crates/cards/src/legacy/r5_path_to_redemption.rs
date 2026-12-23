//! Path to Redemption as rules revision 5 holds it: a stub. Fixed in revision 6
//! (`COMPAT(rules_revision 6)`). A verbatim copy of the definition from before
//! the fix, so a record from before it replays with the hashes it holds. Never
//! edit.

use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

card!(
    index = index::PATH_TO_REDEMPTION,
    oracle_id = "ac94860b-70b8-4624-9758-4bb024a56f60",
    scryfall_id = "f936d64a-0db4-49c1-8a57-6d99e012a555",
    color_identity = ColorSet::from_slice(&[Color::White]),
    faces = &[face!(
        name = "Path to Redemption",
        mana_cost = mana!("{1}{W}"),
        types = TypeSet::ENCHANTMENT,
        subtypes = &[subtypes::enchantment::AURA],
    ),],
);

// TODO(card): implement abilities, see docs/card-dsl.md.
