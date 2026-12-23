//! Timeless Witness as rules revision 5 holds it: an unfinished stub without
//! abilities. Fixed in revision 6 (`COMPAT(rules_revision 6)`). A verbatim copy
//! of the definition from before the fix, so a record from before it replays
//! with the hashes it holds. Never edit.

use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

card!(
    index = index::TIMELESS_WITNESS,
    oracle_id = "a52a06aa-56fc-4845-bbcd-a54f16369b34",
    scryfall_id = "8b63ec86-670b-4acd-b14c-3d90acbde087",
    color_identity = ColorSet::from_slice(&[Color::Green]),
    faces = &[face!(
        name = "Timeless Witness",
        mana_cost = mana!("{2}{G}{G}"),
        types = TypeSet::CREATURE,
        subtypes = &[subtypes::creature::HUMAN, subtypes::creature::SHAMAN],
        power = Some(2),
        toughness = Some(1),
    ),],
);

// TODO(card): implement abilities, see docs/card-dsl.md.
