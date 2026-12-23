//! Choice of Damnations — {5}{B} — Sorcery — Arcane
//! Oracle: Target opponent chooses a number. You may have that player lose that much life. If you don't, that player sacrifices all but that many permanents of their choice.
//! Set: SOK #62 — Saviors of Kamigawa | Scryfall ID: 05939f15-2d95-47df-b66f-131c3e7ea95f | Oracle ID: 506714a8-b9c2-443a-a9e8-ef9130e674ba
// IMPLEMENTED — written by hand from the Oracle text.

use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

card!(
    index = index::CHOICE_OF_DAMNATIONS,
    oracle_id = "506714a8-b9c2-443a-a9e8-ef9130e674ba",
    scryfall_id = "05939f15-2d95-47df-b66f-131c3e7ea95f",
    color_identity = ColorSet::from_slice(&[Color::Black]),
    coverage = Coverage::Implemented,
    faces = &[face!(
        name = "Choice of Damnations",
        mana_cost = mana!("{5}{B}"),
        types = TypeSet::SORCERY,
        subtypes = &[subtypes::spell::ARCANE],
    ),],
    abilities = &[spell!(
        &[Effect::ChooseNumberEx {
            chooser: PlayerRel::Chosen,
            min: Amount::Fixed(0),
            max: Amount::Fixed(u32::MAX),
            prompt: NumberChoiceKind::Choice,
            pay_cost: None,
            then: &[Effect::ChooseOne {
                choices: &[
                    Effect::LoseLife {
                        amount: Amount::ResolutionChosenNumber,
                        target: PlayerRel::Chosen
                    },
                    Effect::SacrificeAmountForPlayers {
                        who: PlayerRel::Chosen,
                        filter: &Filter::Any,
                        amount: Amount::Difference {
                            left: &Amount::ControlledCount {
                                who: PlayerRel::Chosen,
                                filter: &Filter::Any
                            },
                            right: &Amount::ResolutionChosenNumber
                        }
                    }
                ]
            }]
        }],
        targets = Some(TargetReq::one(TargetSpec::AnyOpponent))
    ),],
);
