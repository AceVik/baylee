//! Goham Djinn as rules revision 5 holds it: a stub. Fixed in revision 6
//! (`COMPAT(rules_revision 6)`). A verbatim copy of the definition from before
//! the fix, so a record from before it replays with the hashes it holds. Never
//! edit.

use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

card!(
    index = index::GOHAM_DJINN,
    oracle_id = "e9db02fb-78e2-44b3-9e1b-ef0148234337",
    scryfall_id = "d67796c7-4d93-4c50-8839-bb69e075bc42",
    color_identity = ColorSet::from_slice(&[Color::Black]),
    faces = &[face!(
        name = "Goham Djinn",
        mana_cost = mana!("{5}{B}"),
        types = TypeSet::CREATURE,
        subtypes = &[subtypes::creature::DJINN],
        power = Some(5),
        toughness = Some(5),
    ),],
);
