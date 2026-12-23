//! Sinister Waltz — {3}{B}{R} — Sorcery
//! Oracle: Choose three target creature cards in your graveyard. Return two of them at random to the battlefield and put the other on the bottom of your library.
//! Set: VOC #30 — Crimson Vow Commander | Scryfall ID: e44f81b2-768f-4874-99e3-2f87b73b0159 | Oracle ID: 36a7d1a6-4eb8-4ddc-942c-00fd2acbf2ee
// IMPLEMENTED — written by hand from the Oracle text.

use baylee_cards_dsl::prelude::*;

card!(
    index = index::SINISTER_WALTZ,
    oracle_id = "36a7d1a6-4eb8-4ddc-942c-00fd2acbf2ee",
    scryfall_id = "e44f81b2-768f-4874-99e3-2f87b73b0159",
    color_identity = ColorSet::from_slice(&[Color::Black, Color::Red]),
    coverage = Coverage::Implemented,
    faces = &[face!(
        name = "Sinister Waltz",
        mana_cost = mana!("{3}{B}{R}"),
        types = TypeSet::SORCERY,
    ),],
    abilities = &[spell!(
        &[Effect::RememberTargetsThen {
            then: &[
                Effect::ChooseCardConstrained {
                    chooser: PlayerRel::You,
                    zone: ChooseZone::Remembered,
                    filter: &Filter::Any,
                    min: 2,
                    max: Amount::Fixed(2),
                    at_random: true,
                    distinct_names: false,
                    reveal_chosen: false,
                    movement: ChooseMove::Battlefield { tapped: false },
                    then: &[]
                },
                Effect::ChooseCardEx {
                    chooser: PlayerRel::You,
                    zone: ChooseZone::Remembered,
                    filter: &Filter::InZone(ZoneRef::Graveyard),
                    min: 0,
                    max: Amount::Fixed(0),
                    reveal_chosen: false,
                    movement: ChooseMove::None,
                    not_chosen_movement: ChooseMove::BottomOfLibrary,
                    then: &[],
                    for_unchosen: &[]
                }
            ]
        }],
        targets = Some(TargetReq::exactly(
            TargetSpec::CardInGraveyard(&Filter::CREATURE, PlayerRel::You),
            3
        ))
    ),],
);
