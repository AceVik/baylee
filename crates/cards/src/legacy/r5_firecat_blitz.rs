//! Firecat Blitz as rules revision 5 holds it: a stub. Fixed in revision 6
//! (`COMPAT(rules_revision 6)`). A verbatim copy of the definition from before
//! the fix, so a record from before it replays with the hashes it holds. Never
//! edit.

use baylee_cards_dsl::prelude::*;

card!(
    index = index::FIRECAT_BLITZ,
    oracle_id = "8f262a8b-2553-45c9-b37f-218a5547fcff",
    scryfall_id = "d4e1d485-02d5-4a07-bcc6-d2a8d95763e8",
    color_identity = ColorSet::from_slice(&[Color::Red]),
    faces = &[face!(
        name = "Firecat Blitz",
        mana_cost = mana!("{X}{R}{R}"),
        types = TypeSet::SORCERY,
    ),],
);

// TODO(card): implement abilities, see docs/card-dsl.md.
