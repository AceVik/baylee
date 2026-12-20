//! Final Fortune as rules revision 5 holds it: Final Fortune was a stub. Fixed
//! in revision 6 (`COMPAT(rules_revision 6)`). A verbatim copy of the
//! definition from before the fix, so a record from before it replays with the
//! hashes it holds. Never edit.

use baylee_cards_dsl::prelude::*;

card!(
    index = index::FINAL_FORTUNE,
    oracle_id = "8d0adc5c-3fdd-4e22-b783-5651f8e57b65",
    scryfall_id = "fb80afc3-4887-42a0-afb2-7fa997981fb2",
    color_identity = ColorSet::from_slice(&[Color::Red]),
    faces = &[face!(
        name = "Final Fortune",
        mana_cost = mana!("{R}{R}"),
        types = TypeSet::INSTANT,
    ),],
);

// TODO(card): implement abilities, see docs/card-dsl.md.
