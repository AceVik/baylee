//! Thorn Elemental as rules revision 0 plays it: the Partial 7/7 body that
//! can't assign its combat damage as though it weren't blocked (completed in
//! revision 1). A verbatim copy of the definition from before the fix, so a
//! record from before it replays with the hashes it holds. Never edit.

use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

card!(
    index = index::THORN_ELEMENTAL,
    oracle_id = "9cdf840d-314e-46ef-9c04-74f145d9e65b",
    scryfall_id = "da901037-20e6-4445-8e7e-1ccd2e8b13ae",
    color_identity = ColorSet::from_slice(&[Color::Green]),
    coverage = Coverage::Partial(
        "You may have this creature assign its combat damage as though it weren't blocked — optional unblocked combat-damage assignment is not in the DSL",
    ),
    faces = &[face!(
        name = "Thorn Elemental",
        mana_cost = mana!("{5}{G}{G}"),
        types = TypeSet::CREATURE,
        subtypes = &[subtypes::creature::ELEMENTAL],
        power = Some(7),
        toughness = Some(7),
    ),],
);
