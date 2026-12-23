//! Truce as rules revision 5 holds it: a stub. Fixed in revision 6
//! (`COMPAT(rules_revision 6)`). A verbatim copy of the definition from before
//! the fix, so a record from before it replays with the hashes it holds. Never
//! edit.

use baylee_cards_dsl::prelude::*;

card!(
    index = index::TRUCE,
    oracle_id = "fe4aa72b-f176-461a-aca0-1519721609b2",
    scryfall_id = "de4f53fc-69d7-49fb-885b-4cc02bf5facc",
    color_identity = ColorSet::from_slice(&[Color::White]),
    faces = &[face!(
        name = "Truce",
        mana_cost = mana!("{2}{W}"),
        types = TypeSet::INSTANT,
    ),],
);

// TODO(card): implement abilities, see docs/card-dsl.md.
