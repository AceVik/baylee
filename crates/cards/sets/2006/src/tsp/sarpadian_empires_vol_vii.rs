//! Sarpadian Empires, Vol. VII — {3} — Artifact — Book
//! Oracle: As this artifact enters, choose white Citizen, blue Camarid, black Thrull, red Goblin, or green Saproling.
//! Oracle: {3}, {T}: Create a 1/1 creature token of the chosen color and type.
//! Set: TSP #263 — Time Spiral | Scryfall ID: b37a6cf7-f239-4bca-b4c3-a48932ef56b5 | Oracle ID: f71d55f5-f220-4cb0-9468-b8d339ab8535
// IMPLEMENTED — written by hand from the Oracle text.

use crate::generated_tokens;
use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

card!(
    index = index::SARPADIAN_EMPIRES_VOL_VII,
    oracle_id = "f71d55f5-f220-4cb0-9468-b8d339ab8535",
    scryfall_id = "b37a6cf7-f239-4bca-b4c3-a48932ef56b5",
    coverage = Coverage::Implemented,
    faces = &[face!(
        name = "Sarpadian Empires, Vol. VII",
        mana_cost = mana!("{3}"),
        types = TypeSet::ARTIFACT,
        subtypes = &[subtypes::artifact::BOOK],
        enter_modifiers = &[EnterModifier::ChooseMode(&[
            "White Citizen",
            "Blue Camarid",
            "Black Thrull",
            "Red Goblin",
            "Green Saproling"
        ])],
    ),],
    abilities = &[activated!(
        cost!("{3}", TapSelf),
        &[
            Effect::IfCondition {
                condition: Condition::ChosenMode(0),
                then: &[Effect::CreateToken {
                    token: &generated_tokens::CITIZEN_1_1_WHITE
                }],
                otherwise: &[]
            },
            Effect::IfCondition {
                condition: Condition::ChosenMode(1),
                then: &[Effect::CreateToken {
                    token: &generated_tokens::CAMARID_1_1_BLUE
                }],
                otherwise: &[]
            },
            Effect::IfCondition {
                condition: Condition::ChosenMode(2),
                then: &[Effect::CreateToken {
                    token: &generated_tokens::THRULL_1_1_BLACK
                }],
                otherwise: &[]
            },
            Effect::IfCondition {
                condition: Condition::ChosenMode(3),
                then: &[Effect::CreateToken {
                    token: &generated_tokens::GOBLIN_1_1_RED
                }],
                otherwise: &[]
            },
            Effect::IfCondition {
                condition: Condition::ChosenMode(4),
                then: &[Effect::CreateToken {
                    token: &generated_tokens::SAPROLING_1_1_GREEN
                }],
                otherwise: &[]
            }
        ]
    ),],
);
