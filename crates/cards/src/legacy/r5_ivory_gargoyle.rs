//! Ivory Gargoyle as rules revision 5 holds it: a stub. Fixed in revision 6
//! (`COMPAT(rules_revision 6)`). A verbatim copy of the definition from before
//! the fix, so a record from before it replays with the hashes it holds. Never
//! edit.

use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

card!(
    index = index::IVORY_GARGOYLE,
    oracle_id = "e8cc9f83-4e4c-4820-9a7a-f82f728e9767",
    scryfall_id = "07d79058-2a78-4237-83b0-4715053e8267",
    color_identity = ColorSet::from_slice(&[Color::White]),
    faces = &[face!(
        name = "Ivory Gargoyle",
        mana_cost = mana!("{4}{W}"),
        types = TypeSet::CREATURE,
        subtypes = &[subtypes::creature::GARGOYLE],
        power = Some(2),
        toughness = Some(2),
    ),],
);

// TODO(card): implement abilities, see docs/card-dsl.md.
