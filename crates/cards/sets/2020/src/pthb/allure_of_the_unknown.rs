//! Allure of the Unknown — {3}{B}{R} — Sorcery
//! Oracle: Reveal the top six cards of your library. An opponent exiles a nonland card from among them, then you put the rest into your hand. That opponent may cast the exiled card without paying its mana cost.
//! Set: THB #207 — Theros Beyond Death | Scryfall ID: f77e09c3-917c-4bbb-bb94-60f4e9417832 | Oracle ID: 252d9b25-45a1-40ca-b563-4cdefc791a44
// IMPLEMENTED — written by hand from the Oracle text.

use baylee_cards_dsl::prelude::*;

card!(
    index = index::ALLURE_OF_THE_UNKNOWN,
    oracle_id = "252d9b25-45a1-40ca-b563-4cdefc791a44",
    scryfall_id = "f77e09c3-917c-4bbb-bb94-60f4e9417832",
    color_identity = ColorSet::from_slice(&[Color::Black, Color::Red]),
    coverage = Coverage::Implemented,
    faces = &[face!(
        name = "Allure of the Unknown",
        mana_cost = mana!("{3}{B}{R}"),
        types = TypeSet::SORCERY,
    ),],
    abilities = &[
        // The six cards stay where they were turned over; one is exiled and linked to
        // this spell, the others go to the hand, and only then is the exiled one offered.
        spell!(&[Effect::CaptureAffected {
            first: &[Effect::PeekAndReveal {
                library: PlayerRel::You,
                count: Amount::Fixed(6),
                reveal_all: true,
                reveal_chosen: false,
                filter: &Filter::Any,
                min_pick: 0,
                max_pick: 0,
                picked: PeekPickDest::StayOnTop,
                rest: PeekRestDest::StayInOrder,
                if_picked: &[]
            }],
            then: &[Effect::ChoosePlayerEx {
                chooser: PlayerRel::You,
                filter: PlayerFilter::Among(PlayerRel::EachOpponent),
                random: false,
                remember: false,
                if_none: &[],
                then: &[
                    Effect::ChooseCardEx {
                        chooser: PlayerRel::Chosen,
                        zone: ChooseZone::Remembered,
                        filter: &Filter::NONLAND,
                        min: 1,
                        max: Amount::Fixed(1),
                        reveal_chosen: false,
                        movement: ChooseMove::ExileLinked,
                        not_chosen_movement: ChooseMove::None,
                        then: &[],
                        for_unchosen: &[]
                    },
                    Effect::ChooseCardEx {
                        chooser: PlayerRel::You,
                        zone: ChooseZone::Remembered,
                        filter: &Filter::InZone(ZoneRef::Library),
                        min: 0,
                        max: Amount::Fixed(0),
                        reveal_chosen: false,
                        movement: ChooseMove::None,
                        not_chosen_movement: ChooseMove::Hand,
                        then: &[],
                        for_unchosen: &[]
                    },
                    Effect::Play {
                        source: PlaySource::LinkedExile,
                        filter: &Filter::Any,
                        controller: PlayerRel::Chosen,
                        count: PlayCount::One,
                        cost: PlayCostMode::WithoutPayingManaCost,
                        cast_only: true,
                        copy: false,
                        exile_instead_of_graveyard: false,
                        optional: true
                    }
                ]
            }]
        }]),
    ],
);
