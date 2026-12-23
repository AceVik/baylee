//! Reviving Vapors as rules revision 5 holds it: a stub. Fixed in revision 6
//! (`COMPAT(rules_revision 6)`). A verbatim copy of the definition from before
//! the fix, so a record from before it replays with the hashes it holds. Never
//! edit.

use baylee_cards_dsl::prelude::*;

card!(
    index = index::REVIVING_VAPORS,
    oracle_id = "57104a79-cfb6-4330-8ea1-7726534ada56",
    scryfall_id = "b7a6c902-4705-4210-8e5e-08d6a6f67573",
    color_identity = ColorSet::from_slice(&[Color::Blue, Color::White]),
    faces = &[face!(
        name = "Reviving Vapors",
        mana_cost = mana!("{2}{W}{U}"),
        types = TypeSet::INSTANT,
    ),],
);

// TODO(card): implement abilities, see docs/card-dsl.md.
