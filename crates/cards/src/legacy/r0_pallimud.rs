//! Pallimud as rules revision 0 plays it: the Partial 0/3 body, with no
//! opponent chosen and no power from their tapped lands (completed in
//! revision 1). A verbatim copy of the definition from before the fix, so a
//! record from before it replays with the hashes it holds. Never edit.

use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

card!(
    index = index::PALLIMUD,
    oracle_id = "cad0f865-62e0-47ba-84ae-8e97cb52bbd1",
    scryfall_id = "61adc314-cfb2-4fdd-925c-cc1dc4692992",
    color_identity = ColorSet::from_slice(&[Color::Red]),
    coverage = Coverage::Partial(
        "Counting tapped lands controlled by the single chosen opponent is not supported; only the 0/3 body is played."
    ),
    faces = &[face!(
        name = "Pallimud",
        mana_cost = mana!("{2}{R}"),
        types = TypeSet::CREATURE,
        subtypes = &[subtypes::creature::BEAST],
        power = Some(0),
        toughness = Some(3),
    ),],
    // NOT SUPPORTED: Counting tapped lands controlled by the single chosen opponent is not supported; only the 0/3 body is played.
);
