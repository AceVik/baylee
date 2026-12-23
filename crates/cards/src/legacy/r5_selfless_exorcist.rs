//! Selfless Exorcist as rules revision 5 holds it: a stub. Fixed in revision 6
//! (`COMPAT(rules_revision 6)`). A verbatim copy of the definition from before
//! the fix, so a record from before it replays with the hashes it holds. Never
//! edit.

use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

card!(
    index = index::SELFLESS_EXORCIST,
    oracle_id = "78e875b1-e621-4bf0-ad81-24ed9e2b43f8",
    scryfall_id = "c9b1c300-aec3-4512-9902-309615e86c73",
    color_identity = ColorSet::from_slice(&[Color::White]),
    faces = &[face!(
        name = "Selfless Exorcist",
        mana_cost = mana!("{3}{W}{W}"),
        types = TypeSet::CREATURE,
        subtypes = &[subtypes::creature::HUMAN, subtypes::creature::CLERIC],
        power = Some(3),
        toughness = Some(4),
    ),],
);
