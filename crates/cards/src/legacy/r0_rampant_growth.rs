//! Rampant Growth as rules revision 0 plays it: the library is shuffled
//! before the found land enters (fixed in revision 1: it enters, then the
//! library is shuffled). A verbatim copy of the definition from before the
//! fix, so a record from before it replays with the hashes it holds. Never
//! edit.

use baylee_cards_dsl::prelude::*;

card!(
    index = index::RAMPANT_GROWTH,
    oracle_id = "8539f295-5d58-4436-a73a-b9277c4c7795",
    scryfall_id = "b7c47024-5e08-4b17-b41a-7647f8b814b9",
    color_identity = ColorSet::from_slice(&[Color::Green]),
    coverage = Coverage::Implemented,
    faces = &[face!(
        name = "Rampant Growth",
        mana_cost = mana!("{1}{G}"),
        types = TypeSet::SORCERY,
    ),],
    abilities = &[spell!(&[Effect::SearchLibrary {
        filter: &Filter::BASIC_LAND,
        finds: &[Find::BATTLEFIELD_TAPPED],
        optional: false,
    }])],
);
