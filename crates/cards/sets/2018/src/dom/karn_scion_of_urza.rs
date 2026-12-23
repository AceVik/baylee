//! Karn, Scion of Urza — {4} — Legendary Planeswalker — Karn
//! Oracle: +1: Reveal the top two cards of your library. An opponent chooses one of them. Put that card into your hand and exile the other with a silver counter on it.
//! Oracle: −1: Put a card you own with a silver counter on it from exile into your hand.
//! Oracle: −2: Create a 0/0 colorless Construct artifact creature token with "This token gets +1/+1 for each artifact you control."
//! Set: DOM #1 — Dominaria | Scryfall ID: 07a3d9e8-8597-498b-869c-cff79e0df516 | Oracle ID: 060209fa-4b7d-4e08-bf8b-8759bba5641b
// IMPLEMENTED — written by hand from the Oracle text.

use crate::generated_tokens;
use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

static SILVER_CARD: Filter = Filter::CountersAtLeast(counters::SILVER, 1);

card!(
    index = index::KARN_SCION_OF_URZA,
    oracle_id = "060209fa-4b7d-4e08-bf8b-8759bba5641b",
    scryfall_id = "07a3d9e8-8597-498b-869c-cff79e0df516",
    coverage = Coverage::Implemented,
    faces = &[face!(
        name = "Karn, Scion of Urza",
        mana_cost = mana!("{4}"),
        types = TypeSet::PLANESWALKER,
        supertypes = SupertypeSet::LEGENDARY,
        subtypes = &[subtypes::planeswalker::KARN],
        loyalty = Some(5),
    ),],
    abilities = &[
        loyalty!(
            1,
            &[Effect::RevealUntilThen {
                library: PlayerRel::You,
                filter: &Filter::Any,
                count: Amount::Fixed(2),
                max_revealed: Some(Amount::Fixed(2)),
                exile_while_revealing: false,
                found: RevealUntilFound::StayInLibrary,
                rest: RevealUntilRest::StayInLibrary,
                // At a table with several opponents you say which of them chooses.
                then: &[Effect::ChoosePlayerEx {
                    chooser: PlayerRel::You,
                    filter: PlayerFilter::Among(PlayerRel::EachOpponent),
                    random: false,
                    remember: false,
                    if_none: &[],
                    then: &[Effect::ChooseCardEx {
                        chooser: PlayerRel::Chosen,
                        zone: ChooseZone::Found,
                        filter: &Filter::Any,
                        min: 1,
                        max: Amount::Fixed(1),
                        reveal_chosen: false,
                        movement: ChooseMove::Hand,
                        not_chosen_movement: ChooseMove::None,
                        then: &[],
                        for_unchosen: &[Effect::ExileTargetsWithCounters {
                            target: TargetSpec::EventObject,
                            kind: counters::SILVER,
                            n: 1
                        }]
                    }]
                }]
            }]
        ),
        loyalty!(
            -1,
            &[Effect::ChooseCard {
                chooser: PlayerRel::You,
                zone: ChooseZone::Exile(PlayerRel::You),
                filter: &SILVER_CARD,
                min: 1,
                max: Amount::Fixed(1),
                movement: ChooseMove::Hand,
                then: &[]
            }]
        ),
        loyalty!(
            -2,
            &[Effect::CreateToken {
                token: &generated_tokens::CONSTRUCT_ARTIFACT_0_0_A47644F8C
            }]
        ),
    ],
);
