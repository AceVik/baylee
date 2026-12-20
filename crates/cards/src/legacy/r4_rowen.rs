//! Rowen as rules revision 4 holds it: a stub that plays nothing, until the
//! reader read "reveal the first card you draw each turn" on 19.12.2026. Fixed
//! in revision 5 (`COMPAT(rules_revision 5)`). A verbatim copy of the
//! definition from before the fix, so a record from before it replays with the
//! hashes it holds. Never edit.

use baylee_cards_dsl::prelude::*;

card!(
    index = index::ROWEN,
    oracle_id = "eb44f5eb-1c6a-49f0-9751-23d167bf8288",
    scryfall_id = "bbc536ff-3e12-4e1b-b96f-b0c32dcb6734",
    color_identity = ColorSet::from_slice(&[Color::Green]),
    faces = &[face!(
        name = "Rowen",
        mana_cost = mana!("{2}{G}{G}"),
        types = TypeSet::ENCHANTMENT,
    ),],
);

// TODO(card): implement abilities, see docs/card-dsl.md.
