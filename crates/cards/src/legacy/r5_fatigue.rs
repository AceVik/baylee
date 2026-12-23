//! Fatigue as rules revision 5 holds it: a stub. Fixed in revision 6
//! (`COMPAT(rules_revision 6)`). A verbatim copy of the definition from before
//! the fix, so a record from before it replays with the hashes it holds. Never
//! edit.

use baylee_cards_dsl::prelude::*;

card!(
    index = index::FATIGUE,
    oracle_id = "0a88dcb6-a391-408f-8bfc-7b5b2cc34267",
    scryfall_id = "660fb109-dd65-4410-99b9-a2a14f8ea202",
    color_identity = ColorSet::from_slice(&[Color::Blue]),
    faces = &[face!(
        name = "Fatigue",
        mana_cost = mana!("{1}{U}"),
        types = TypeSet::SORCERY,
    ),],
);

// TODO(card): implement abilities, see docs/card-dsl.md.
