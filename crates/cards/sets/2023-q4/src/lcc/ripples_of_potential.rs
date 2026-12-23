//! Ripples of Potential — {1}{U} — Instant
//! Oracle: Proliferate, then choose any number of permanents you control that had a counter put on them this way. Those permanents phase out. (To proliferate, choose any number of permanents and/or players, then give each another counter of each kind already there. Treat phased-out permanents and anything attached to them as though they don't exist until their controller's next turn.)
//! Set: EOC #77 — Edge of Eternities Commander | Scryfall ID: 8e724c6d-3922-406f-b9e6-e478e1039416 | Oracle ID: 45bcebd0-5e93-4433-b92f-b4c161d04bd6
// IMPLEMENTED — written by hand from the Oracle text.

use baylee_cards_dsl::prelude::*;

card!(
    index = index::RIPPLES_OF_POTENTIAL,
    oracle_id = "45bcebd0-5e93-4433-b92f-b4c161d04bd6",
    scryfall_id = "8e724c6d-3922-406f-b9e6-e478e1039416",
    color_identity = ColorSet::from_slice(&[Color::Blue]),
    coverage = Coverage::Implemented,
    faces = &[face!(
        name = "Ripples of Potential",
        mana_cost = mana!("{1}{U}"),
        types = TypeSet::INSTANT,
    ),],
    abilities = &[spell!(&[Effect::CaptureAffected {
        first: &[Effect::Proliferate],
        then: &[Effect::CaptureAffected {
            first: &[Effect::ChooseCardEx {
                chooser: PlayerRel::You,
                zone: ChooseZone::Remembered,
                filter: &Filter::ControlledByYou,
                min: 0,
                max: Amount::RememberedCount,
                reveal_chosen: false,
                movement: ChooseMove::None,
                not_chosen_movement: ChooseMove::None,
                then: &[],
                for_unchosen: &[]
            }],
            then: &[Effect::PhaseOutFilter(&Filter::IsRemembered)]
        }]
    }]),],
);
