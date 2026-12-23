//! Discerning Taste — {2}{B} — Sorcery
//! Oracle: Look at the top four cards of your library. Put one of them into your hand and the rest into your graveyard. You gain life equal to the greatest power among creature cards put into your graveyard this way.
//! Set: MH2 #82 — Modern Horizons 2 | Scryfall ID: 9f395828-9d6d-4ffa-be92-b681350031b0 | Oracle ID: 1896c513-ec48-4c8f-9acb-30bc6357fce2
// IMPLEMENTED — written by hand from the Oracle text.

use baylee_cards_dsl::prelude::*;

static CREATURE_PUT_THERE: Filter = Filter::And(&[
    Filter::CREATURE,
    Filter::IsRemembered,
    Filter::InZone(ZoneRef::Graveyard),
]);

card!(
    index = index::DISCERNING_TASTE,
    oracle_id = "1896c513-ec48-4c8f-9acb-30bc6357fce2",
    scryfall_id = "9f395828-9d6d-4ffa-be92-b681350031b0",
    color_identity = ColorSet::from_slice(&[Color::Black]),
    coverage = Coverage::Implemented,
    faces = &[face!(
        name = "Discerning Taste",
        mana_cost = mana!("{2}{B}"),
        types = TypeSet::SORCERY,
    ),],
    abilities = &[
        // The four cards are looked at and remembered; one goes to the hand, the
        // others go to the graveyard as one group, and that group is what the life
        // is counted from.
        spell!(&[Effect::CaptureAffected {
            first: &[Effect::PeekAndReveal {
                library: PlayerRel::You,
                count: Amount::Fixed(4),
                reveal_all: false,
                reveal_chosen: false,
                filter: &Filter::Any,
                min_pick: 0,
                max_pick: 0,
                picked: PeekPickDest::StayOnTop,
                rest: PeekRestDest::StayInOrder,
                if_picked: &[]
            }],
            then: &[
                Effect::ChooseCard {
                    chooser: PlayerRel::You,
                    zone: ChooseZone::Remembered,
                    filter: &Filter::InZone(ZoneRef::Library),
                    min: 1,
                    max: Amount::Fixed(1),
                    movement: ChooseMove::Hand,
                    then: &[]
                },
                Effect::CaptureAffected {
                    first: &[Effect::ChooseCardEx {
                        chooser: PlayerRel::You,
                        zone: ChooseZone::Remembered,
                        filter: &Filter::InZone(ZoneRef::Library),
                        min: 0,
                        max: Amount::Fixed(0),
                        reveal_chosen: false,
                        movement: ChooseMove::None,
                        not_chosen_movement: ChooseMove::Graveyard,
                        then: &[],
                        for_unchosen: &[]
                    }],
                    then: &[Effect::GainLife {
                        amount: Amount::GreatestPowerAmong(&CREATURE_PUT_THERE)
                    }]
                }
            ]
        }]),
    ],
);
