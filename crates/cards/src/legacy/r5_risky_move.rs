//! Risky Move as rules revision 5 holds it: a stub. Fixed in revision 6
//! (`COMPAT(rules_revision 6)`). A verbatim copy of the definition from before
//! the fix, so a record from before it replays with the hashes it holds. Never
//! edit.

use baylee_cards_dsl::prelude::*;

card!(
    index = index::RISKY_MOVE,
    oracle_id = "1a4c03ab-519a-4840-893a-769dfc5cf161",
    scryfall_id = "0b09315c-d6ff-4fdb-8774-c6402b45e959",
    color_identity = ColorSet::from_slice(&[Color::Red]),
    faces = &[face!(
        name = "Risky Move",
        mana_cost = mana!("{3}{R}{R}{R}"),
        types = TypeSet::ENCHANTMENT,
    ),],
);

// TODO(card): implement abilities, see docs/card-dsl.md.
