//! Mask of the Mimic as rules revision 0 holds it: the stub, with no
//! ability (completed in revision 1). No record holds a stub, but the
//! training encoding of revision 0 reads every card of the pool, so the copy
//! keeps that encoding as it was. A verbatim copy of the definition from
//! before the fix. Never edit.

use baylee_cards_dsl::prelude::*;

card!(
    index = index::MASK_OF_THE_MIMIC,
    oracle_id = "f1a16f6d-ea11-485e-8c5b-7f919a731fe0",
    scryfall_id = "09891c87-eb74-4174-ad46-11a7f79de859",
    color_identity = ColorSet::from_slice(&[Color::Blue]),
    faces = &[face!(
        name = "Mask of the Mimic",
        mana_cost = mana!("{U}"),
        types = TypeSet::INSTANT,
    ),],
);

// TODO(card): implement abilities, see docs/card-dsl.md.
