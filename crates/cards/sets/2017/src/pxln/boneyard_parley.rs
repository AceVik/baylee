//! Boneyard Parley — {5}{B}{B} — Sorcery
//! Oracle: Exile up to five target creature cards from graveyards. An opponent separates those cards into two piles. Put all cards from the pile of your choice onto the battlefield under your control and the rest into their owners' graveyards.
//! Set: C19 #107 — Commander 2019 | Scryfall ID: 04a82af7-309d-46f5-b3ec-ea301dfa042f | Oracle ID: a3d048c8-e8df-4b50-a422-fc94a69f44bb
// IMPLEMENTED — written by hand from the Oracle text.

use baylee_cards_dsl::prelude::*;

card!(
    index = index::BONEYARD_PARLEY,
    oracle_id = "a3d048c8-e8df-4b50-a422-fc94a69f44bb",
    scryfall_id = "04a82af7-309d-46f5-b3ec-ea301dfa042f",
    color_identity = ColorSet::from_slice(&[Color::Black]),
    coverage = Coverage::Implemented,
    faces = &[face!(
        name = "Boneyard Parley",
        mana_cost = mana!("{5}{B}{B}"),
        types = TypeSet::SORCERY,
    ),],
    abilities = &[spell!(
        &[Effect::CaptureAffected {
            first: &[Effect::exile(TargetSpec::CardInGraveyard(
                &Filter::CREATURE,
                PlayerRel::EachPlayer
            ))],
            then: &[Effect::SeparateIntoTwoPiles {
                separator: PlayerRel::Opponent,
                pile_chooser: PlayerRel::You,
                zone: ZoneSel::ExileAll,
                filter: &Filter::IsRemembered,
                only_found: false,
                chosen_pile: &[Effect::ChooseCardEx {
                    chooser: PlayerRel::You,
                    zone: ChooseZone::Found,
                    filter: &Filter::Any,
                    min: 0,
                    max: Amount::Fixed(0),
                    reveal_chosen: false,
                    movement: ChooseMove::None,
                    not_chosen_movement: ChooseMove::Battlefield { tapped: false },
                    then: &[],
                    for_unchosen: &[]
                }],
                unchosen_pile: &[Effect::ChooseCardEx {
                    chooser: PlayerRel::You,
                    zone: ChooseZone::Found,
                    filter: &Filter::Any,
                    min: 0,
                    max: Amount::Fixed(0),
                    reveal_chosen: false,
                    movement: ChooseMove::None,
                    not_chosen_movement: ChooseMove::Graveyard,
                    then: &[],
                    for_unchosen: &[]
                }]
            }]
        }],
        targets = Some(TargetReq::up_to(
            TargetSpec::CardInGraveyard(&Filter::CREATURE, PlayerRel::EachPlayer),
            5
        ))
    ),],
);
