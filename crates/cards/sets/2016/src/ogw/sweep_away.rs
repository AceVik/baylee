//! Sweep Away — {2}{U} — Instant
//! Oracle: Return target creature to its owner's hand. If that creature is attacking, you may put it on top of its owner's library instead.
//! Set: JMP #180 — Jumpstart | Scryfall ID: cad50269-6e80-47ea-a027-fa274f904e86 | Oracle ID: c6901a89-ac7d-4797-a027-97bb1cf42e60
// IMPLEMENTED — written by hand from the Oracle text.

use baylee_cards_dsl::prelude::*;

card!(
    index = index::SWEEP_AWAY,
    oracle_id = "c6901a89-ac7d-4797-a027-97bb1cf42e60",
    scryfall_id = "cad50269-6e80-47ea-a027-fa274f904e86",
    color_identity = ColorSet::from_slice(&[Color::Blue]),
    coverage = Coverage::Implemented,
    faces = &[face!(
        name = "Sweep Away",
        mana_cost = mana!("{2}{U}"),
        types = TypeSet::INSTANT,
    ),],
    abilities = &[spell!(
        &[Effect::IfCondition {
            condition: Condition::ObjectMatches {
                what: &TargetSpec::Object(&Filter::Any),
                filter: &Filter::Attacking
            },
            then: &[Effect::ChooseOne {
                choices: &[
                    Effect::bounce(TargetSpec::Object(&Filter::CREATURE)),
                    Effect::PutTargetOnTopOfLibrary
                ]
            }],
            otherwise: &[Effect::bounce(TargetSpec::Object(&Filter::CREATURE))]
        }],
        targets = Some(TargetReq::one(TargetSpec::Object(&Filter::CREATURE)))
    ),],
);
