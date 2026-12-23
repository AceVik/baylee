//! Reward the Faithful as rules revision 5 holds it: a stub. Fixed in revision
//! 6 (`COMPAT(rules_revision 6)`). A verbatim copy of the definition from
//! before the fix, so a record from before it replays with the hashes it holds.
//! Never edit.

use baylee_cards_dsl::prelude::*;

card!(
    index = index::REWARD_THE_FAITHFUL,
    oracle_id = "7fb7c848-377c-4476-9b3f-d95d145137f1",
    scryfall_id = "df6e8844-3736-4fb1-bedb-6a6bfa6ccdc8",
    color_identity = ColorSet::from_slice(&[Color::White]),
    faces = &[face!(
        name = "Reward the Faithful",
        mana_cost = mana!("{W}"),
        types = TypeSet::INSTANT,
    ),],
);

// TODO(card): implement abilities, see docs/card-dsl.md.
