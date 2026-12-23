//! Moonhold — {2}{R/W} — Instant
//! Oracle: Target player can't play lands this turn if {R} was spent to cast this spell and can't cast creature spells this turn if {W} was spent to cast this spell. (Do both if {R}{W} was spent.)
//! Set: EVE #143 — Eventide | Scryfall ID: c72245a8-6f5e-4564-804f-30407c1c4e57 | Oracle ID: 9b515bb8-6e37-4b2d-8d56-bb517c3b267c
// IMPLEMENTED — written by hand from the Oracle text.

use baylee_cards_dsl::prelude::*;

card!(
    index = index::MOONHOLD,
    oracle_id = "9b515bb8-6e37-4b2d-8d56-bb517c3b267c",
    scryfall_id = "c72245a8-6f5e-4564-804f-30407c1c4e57",
    color_identity = ColorSet::from_slice(&[Color::Red, Color::White]),
    coverage = Coverage::Implemented,
    faces = &[face!(
        name = "Moonhold",
        mana_cost = mana!("{2}{R/W}"),
        types = TypeSet::INSTANT,
    ),],
    abilities = &[spell!(
        &[
            Effect::IfCondition {
                condition: Condition::AmountAtLeast(
                    Amount::ManaColorSpentToCast(ManaColor::Red),
                    1
                ),
                then: &[Effect::continuous(
                    &Filter::Any,
                    Modifier::Rule(StaticRule::CantPlayLands {
                        who: PlayerRel::Chosen,
                        cards: &Filter::Any
                    }),
                    Duration::UntilEndOfTurn
                )],
                otherwise: &[]
            },
            Effect::IfCondition {
                condition: Condition::AmountAtLeast(
                    Amount::ManaColorSpentToCast(ManaColor::White),
                    1
                ),
                then: &[Effect::continuous(
                    &Filter::Any,
                    Modifier::PlayersCantCast {
                        who: PlayerRel::Chosen,
                        filter: &Filter::CREATURE
                    },
                    Duration::UntilEndOfTurn
                )],
                otherwise: &[]
            }
        ],
        targets = Some(TargetReq::one(TargetSpec::AnyPlayer))
    ),],
);
