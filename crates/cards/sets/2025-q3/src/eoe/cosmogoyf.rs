//! Cosmogoyf — {B}{G} — Creature — Elemental Lhurgoyf
//! Oracle: Cosmogoyf's power is equal to the number of cards you own in exile and its toughness is equal to that number plus 1.
//! Set: EOE #215 — Edge of Eternities | Scryfall ID: 5e07d3c6-60a5-44d1-a926-6414be85bd50 | Oracle ID: 99d8c5f9-ad8f-450e-9a7c-51a4c0ca5043
// IMPLEMENTED — written by hand from the Oracle text.

use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

static YOUR_EXILED_CARDS: Amount = Amount::CountOf {
    filter: &Filter::OwnedByYou,
    zone: ZoneSel::ExileAll,
};

card!(
    index = index::COSMOGOYF,
    oracle_id = "99d8c5f9-ad8f-450e-9a7c-51a4c0ca5043",
    scryfall_id = "5e07d3c6-60a5-44d1-a926-6414be85bd50",
    color_identity = ColorSet::from_slice(&[Color::Black, Color::Green]),
    coverage = Coverage::Implemented,
    faces = &[face!(
        name = "Cosmogoyf",
        mana_cost = mana!("{B}{G}"),
        types = TypeSet::CREATURE,
        subtypes = &[subtypes::creature::ELEMENTAL, subtypes::creature::LHURGOYF],
        power = Some(0),
        toughness = Some(0)
    )],
    abilities = &[static_ability!(
        Filter::This,
        Modifier::CharacteristicPTSeparate {
            power: PtCount::Of(&YOUR_EXILED_CARDS),
            toughness: PtCount::Sum(&PtCount::Of(&YOUR_EXILED_CARDS), &PtCount::Fixed(1))
        }
    )],
);
