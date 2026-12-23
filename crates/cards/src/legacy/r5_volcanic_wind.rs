//! Volcanic Wind as rules revision 5 holds it: a stub. Fixed in revision 6
//! (`COMPAT(rules_revision 6)`). A verbatim copy of the definition from before
//! the fix, so a record from before it replays with the hashes it holds. Never
//! edit.

use baylee_cards_dsl::prelude::*;

card!(
    index = index::VOLCANIC_WIND,
    oracle_id = "baa85b14-1c9f-4a19-9f07-93e3192c597d",
    scryfall_id = "3c69dd00-46ce-42b2-a2ed-43b4cf04a975",
    color_identity = ColorSet::from_slice(&[Color::Red]),
    faces = &[face!(
        name = "Volcanic Wind",
        mana_cost = mana!("{4}{R}{R}"),
        types = TypeSet::SORCERY,
    ),],
);

// TODO(card): implement abilities, see docs/card-dsl.md.
