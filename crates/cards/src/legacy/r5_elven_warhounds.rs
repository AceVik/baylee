//! Elven Warhounds as rules revision 5 holds it: played in part. Fixed in
//! revision 6 (`COMPAT(rules_revision 6)`). A verbatim copy of the definition
//! from before the fix, so a record from before it replays with the hashes it
//! holds. Never edit.

use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

card!(
    index = index::ELVEN_WARHOUNDS,
    oracle_id = "ae997fee-2c1f-43c8-9dba-8b409d8e449e",
    scryfall_id = "29138c1e-11cb-488f-8e04-f5488e08a81e",
    color_identity = ColorSet::from_slice(&[Color::Green]),
    coverage = Coverage::Partial(
        "Only the 2/2 creature body is supported; putting the blocking creature on top of its owner's library is unsupported."
    ),
    faces = &[face!(
        name = "Elven Warhounds",
        mana_cost = mana!("{3}{G}"),
        types = TypeSet::CREATURE,
        subtypes = &[subtypes::creature::DOG],
        power = Some(2),
        toughness = Some(2),
    ),],
    // NOT SUPPORTED: the blocking creature must go on top of its owner's library, not into its hand.
    abilities = &[],
);
