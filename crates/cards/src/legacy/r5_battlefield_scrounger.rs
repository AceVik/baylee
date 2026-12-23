//! Battlefield Scrounger as rules revision 5 holds it: a stub. Fixed in
//! revision 6 (`COMPAT(rules_revision 6)`). A verbatim copy of the definition
//! from before the fix, so a record from before it replays with the hashes it
//! holds. Never edit.

use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

card!(
    index = index::BATTLEFIELD_SCROUNGER,
    oracle_id = "92ac7531-10bb-47a2-9dd0-378d547b4ed6",
    scryfall_id = "f5a9f234-c1c1-4b4b-8385-6e0ced9977f1",
    color_identity = ColorSet::from_slice(&[Color::Green]),
    faces = &[face!(
        name = "Battlefield Scrounger",
        mana_cost = mana!("{3}{G}{G}"),
        types = TypeSet::CREATURE,
        subtypes = &[subtypes::creature::CENTAUR],
        power = Some(3),
        toughness = Some(3),
    ),],
);

// TODO(card): implement abilities, see docs/card-dsl.md.
