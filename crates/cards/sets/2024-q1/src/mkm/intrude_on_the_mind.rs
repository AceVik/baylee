//! Intrude on the Mind — {3}{U}{U} — Instant
//! Oracle: Reveal the top five cards of your library and separate them into two piles. An opponent chooses one of those piles. Put that pile into your hand and the other into your graveyard. Create a 0/0 colorless Thopter artifact creature token with flying, then put a +1/+1 counter on it for each card put into your graveyard this way.
//! Set: MKM #61 — Murders at Karlov Manor | Scryfall ID: fbe62f47-df17-4646-88ca-89a8ec4deee9 | Oracle ID: eedb1527-548a-435a-a3e1-8ad7d9d6d8a9
// IMPLEMENTED — written by hand from the Oracle text.

use crate::generated_tokens;
use baylee_cards_dsl::prelude::*;

card!(
    index = index::INTRUDE_ON_THE_MIND,
    oracle_id = "eedb1527-548a-435a-a3e1-8ad7d9d6d8a9",
    scryfall_id = "fbe62f47-df17-4646-88ca-89a8ec4deee9",
    color_identity = ColorSet::from_slice(&[Color::Blue]),
    coverage = Coverage::Implemented,
    faces = &[face!(
        name = "Intrude on the Mind",
        mana_cost = mana!("{3}{U}{U}"),
        types = TypeSet::INSTANT,
    ),],
    abilities = &[spell!(&[
        Effect::RevealUntilThen {
            library: PlayerRel::You,
            filter: &Filter::Any,
            count: Amount::Fixed(5),
            max_revealed: Some(Amount::Fixed(5)),
            exile_while_revealing: false,
            found: RevealUntilFound::StayInLibrary,
            rest: RevealUntilRest::StayInLibrary,
            then: &[Effect::SeparateIntoTwoPiles {
                separator: PlayerRel::You,
                pile_chooser: PlayerRel::Opponent,
                zone: ZoneSel::LibraryYou,
                filter: &Filter::Any,
                only_found: true,
                chosen_pile: &[Effect::ChooseCardEx {
                    chooser: PlayerRel::You,
                    zone: ChooseZone::Found,
                    filter: &Filter::Any,
                    min: 0,
                    max: Amount::Fixed(0),
                    reveal_chosen: false,
                    movement: ChooseMove::None,
                    not_chosen_movement: ChooseMove::Hand,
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
        },
        Effect::CreateTokenThenCounters {
            token: &generated_tokens::THOPTER_ARTIFACT_0_0_FLYING,
            kind: CounterKind::P1P1,
            amount: Amount::ThisWay(ThisWay::Milled(&Filter::Any))
        },
    ])],
);
