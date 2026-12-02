//! Cut the Tethers — {2}{U}{U} — Sorcery
//! Oracle: For each Spirit, return it to its owner's hand unless that player pays {3}.
//! Set: CHK #56 — Champions of Kamigawa | Scryfall ID: 4ff18307-9ef8-4e3a-89e9-cb8c04997222 | Oracle ID: 9af9b8de-eff6-48da-979b-4125e7965a11
// IMPLEMENTED — transcoded from the card's rules, adopted from `xtask codegen`.

use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

static REPEAT1: Filter = Filter::HasSubtype(subtypes::creature::SPIRIT);

card!(
    index = index::CUT_THE_TETHERS,
    oracle_id = "9af9b8de-eff6-48da-979b-4125e7965a11",
    scryfall_id = "4ff18307-9ef8-4e3a-89e9-cb8c04997222",
    color_identity = ColorSet::from_slice(&[Color::Blue]),
    coverage = Coverage::Generated,
    faces = &[face!(
        name = "Cut the Tethers",
        mana_cost = mana!("{2}{U}{U}"),
        types = TypeSet::SORCERY,
    ),],
    abilities = &[spell!(&[Effect::RepeatEachObject {
        zone: ZoneSel::Battlefield,
        filter: &REPEAT1,
        only_found: false,
        then: &[Effect::PlayerMayPayOr {
            player: PlayerRel::OwnerOfEvent,
            mana: Amount::Fixed(3),
            effect: &Effect::bounce(TargetSpec::EventObject)
        }]
    }]),],
);
