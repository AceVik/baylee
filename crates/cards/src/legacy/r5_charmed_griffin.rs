//! Charmed Griffin as rules revision 5 holds it: a stub. Fixed in revision 6
//! (`COMPAT(rules_revision 6)`). A verbatim copy of the definition from before
//! the fix, so a record from before it replays with the hashes it holds. Never
//! edit.

use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

card!(
    index = index::CHARMED_GRIFFIN,
    oracle_id = "6a58f2a6-ff5e-4823-b3a7-49df14d64ffe",
    scryfall_id = "66d36960-3c78-4032-9325-8002b2a48503",
    color_identity = ColorSet::from_slice(&[Color::White]),
    faces = &[face!(
        name = "Charmed Griffin",
        mana_cost = mana!("{3}{W}"),
        types = TypeSet::CREATURE,
        subtypes = &[subtypes::creature::GRIFFIN],
        power = Some(3),
        toughness = Some(3),
    ),],
);

// TODO(card): implement abilities, see docs/card-dsl.md.
