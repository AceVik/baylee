//! Ruham Djinn as rules revision 5 holds it: a stub. Fixed in revision 6
//! (`COMPAT(rules_revision 6)`). A verbatim copy of the definition from before
//! the fix, so a record from before it replays with the hashes it holds. Never
//! edit.

use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

card!(
    index = index::RUHAM_DJINN,
    oracle_id = "16ad3b64-a87f-47e8-8e7b-b97bf084a3d2",
    scryfall_id = "a46c7718-1ecc-418c-b213-13be9de5cb7f",
    color_identity = ColorSet::from_slice(&[Color::White]),
    faces = &[face!(
        name = "Ruham Djinn",
        mana_cost = mana!("{5}{W}"),
        types = TypeSet::CREATURE,
        subtypes = &[subtypes::creature::DJINN],
        power = Some(5),
        toughness = Some(5),
    ),],
);
