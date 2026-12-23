//! Ringsight — {1}{U}{B} — Sorcery
//! Oracle: The Ring tempts you. Search your library for a card that shares a color with a legendary creature you control, reveal it, put it into your hand, then shuffle.
//! Set: LTR #220 — The Lord of the Rings: Tales of Middle-earth | Scryfall ID: 3700a65c-6f54-4d56-9c6f-8364c45a058c | Oracle ID: 66e42be3-5125-41b4-9efe-8a6a66899bb6
// IMPLEMENTED — written by hand from the Oracle text.

use baylee_cards_dsl::prelude::*;

static YOUR_LEGENDARY_CREATURE: Filter = Filter::And(&[
    Filter::CREATURE,
    Filter::HasSupertype(SupertypeSet::LEGENDARY),
    Filter::ControlledByYou,
]);

static OF_ITS_COLOR: Filter = Filter::SharesAColorWith(&YOUR_LEGENDARY_CREATURE);

card!(
    index = index::RINGSIGHT,
    oracle_id = "66e42be3-5125-41b4-9efe-8a6a66899bb6",
    scryfall_id = "3700a65c-6f54-4d56-9c6f-8364c45a058c",
    color_identity = ColorSet::from_slice(&[Color::Black, Color::Blue]),
    coverage = Coverage::Implemented,
    faces = &[face!(
        name = "Ringsight",
        mana_cost = mana!("{1}{U}{B}"),
        types = TypeSet::SORCERY,
    ),],
    abilities = &[spell!(&[
        Effect::RingTemptsYou,
        Effect::SearchLibrary {
            filter: &OF_ITS_COLOR,
            finds: &[Find::HAND],
            optional: false
        }
    ]),],
);
