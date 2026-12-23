//! Emberwilde Djinn as rules revision 5 holds it: a stub. Fixed in revision 6
//! (`COMPAT(rules_revision 6)`). A verbatim copy of the definition from before
//! the fix, so a record from before it replays with the hashes it holds. Never
//! edit.

use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

card!(
    index = index::EMBERWILDE_DJINN,
    oracle_id = "3e1a7146-75d5-499f-8718-303bc6ea139b",
    scryfall_id = "c9e8c9f5-61dd-4dcc-bd40-8f366374ea18",
    color_identity = ColorSet::from_slice(&[Color::Red]),
    faces = &[face!(
        name = "Emberwilde Djinn",
        mana_cost = mana!("{2}{R}{R}"),
        types = TypeSet::CREATURE,
        subtypes = &[subtypes::creature::DJINN],
        power = Some(5),
        toughness = Some(4),
    ),],
);
