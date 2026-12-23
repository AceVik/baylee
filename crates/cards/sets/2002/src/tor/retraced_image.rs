//! Retraced Image — {U} — Sorcery
//! Oracle: Reveal a card in your hand, then put that card onto the battlefield if it has the same name as a permanent.
//! Set: TOR #46 — Torment | Scryfall ID: c62fa778-ce44-4a3e-958a-91dfe5398944 | Oracle ID: a97f2f2a-5a8c-4f8a-99d1-83ebc4b0bdba
// IMPLEMENTED — written by hand from the Oracle text.

use baylee_cards_dsl::prelude::*;

card!(
    index = index::RETRACED_IMAGE,
    oracle_id = "a97f2f2a-5a8c-4f8a-99d1-83ebc4b0bdba",
    scryfall_id = "c62fa778-ce44-4a3e-958a-91dfe5398944",
    color_identity = ColorSet::from_slice(&[Color::Blue]),
    coverage = Coverage::Implemented,
    faces = &[face!(
        name = "Retraced Image",
        mana_cost = mana!("{U}"),
        types = TypeSet::SORCERY,
    ),],
    abilities = &[spell!(&[Effect::ChooseCardEx {
        chooser: PlayerRel::You,
        zone: ChooseZone::Hand(PlayerRel::You),
        filter: &Filter::Any,
        min: 1,
        max: Amount::Fixed(1),
        reveal_chosen: true,
        movement: ChooseMove::None,
        not_chosen_movement: ChooseMove::None,
        then: &[Effect::ChooseCardEx {
            chooser: PlayerRel::You,
            zone: ChooseZone::Found,
            filter: &Filter::SharesNameWithAnotherPermanent,
            min: 0,
            max: Amount::Fixed(0),
            reveal_chosen: false,
            movement: ChooseMove::None,
            not_chosen_movement: ChooseMove::Battlefield { tapped: false },
            then: &[],
            for_unchosen: &[]
        }],
        for_unchosen: &[]
    }]),],
);
