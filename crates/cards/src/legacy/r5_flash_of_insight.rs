//! Flash of Insight as rules revision 5 holds it: a stub. Fixed in revision 6
//! (`COMPAT(rules_revision 6)`). A verbatim copy of the definition from before
//! the fix, so a record from before it replays with the hashes it holds. Never
//! edit.

use baylee_cards_dsl::prelude::*;

card!(
    index = index::FLASH_OF_INSIGHT,
    oracle_id = "9196c8dc-bca6-4c35-949e-8c14a699a41d",
    scryfall_id = "ffaab905-0b97-42c2-a1a3-1e72275caa82",
    color_identity = ColorSet::from_slice(&[Color::Blue]),
    faces = &[face!(
        name = "Flash of Insight",
        mana_cost = mana!("{X}{1}{U}"),
        types = TypeSet::INSTANT,
    ),],
);

// TODO(card): implement abilities, see docs/card-dsl.md.
