//! Special Move — {2}{R} — Instant
//! Oracle: Choose two —
//! Oracle: • Jump Kick — Destroy target artifact.
//! Oracle: • Dash Attack — Put two +1/+1 counters on target attacking or blocking creature you control.
//! Oracle: • Foot Toss — Target creature you control deals damage equal to its power to any other target. Then sacrifice it.
//! Set: TMC #26 — Teenage Mutant Ninja Turtles Eternal | Scryfall ID: 600e2c3f-dfbd-4d5c-813a-47ae2d75ac12 | Oracle ID: 7564afbb-b29e-4234-a3b2-3354c6f5c90a
// IMPLEMENTED — written by hand from the Oracle text.

use baylee_cards_dsl::prelude::*;

static YOUR_FIGHTER: Filter = Filter::And(&[
    Filter::CREATURE,
    Filter::Or(&[Filter::Attacking, Filter::Blocking]),
    Filter::ControlledByYou,
]);

card!(
    index = index::SPECIAL_MOVE,
    oracle_id = "7564afbb-b29e-4234-a3b2-3354c6f5c90a",
    scryfall_id = "600e2c3f-dfbd-4d5c-813a-47ae2d75ac12",
    color_identity = ColorSet::from_slice(&[Color::Red]),
    coverage = Coverage::Implemented,
    faces = &[face!(
        name = "Special Move",
        mana_cost = mana!("{2}{R}"),
        types = TypeSet::INSTANT,
    ),],
    abilities = &[AbilityDef::ModalSpell {
        choose: ModeCount::TWO,
        modes: &[
            mode!(
                &[Effect::destroy(TargetSpec::Object(&Filter::ARTIFACT))],
                targets = Some(TargetReq::one(TargetSpec::Object(&Filter::ARTIFACT)))
            ),
            mode!(
                &[Effect::AddCounter {
                    kind: CounterKind::P1P1,
                    amount: Amount::Fixed(2)
                }],
                targets = Some(TargetReq::one(TargetSpec::Object(&YOUR_FIGHTER)))
            ),
            mode!(
                &[Effect::RememberTargetsThen {
                    then: &[Effect::ForEachRemembered {
                        filter: &Filter::Any,
                        effects: &[
                            Effect::WithSecondTarget(&[
                                Effect::EventObjectDealsDamageEqualToPower {
                                    target: TargetSpec::AnyTarget
                                }
                            ]),
                            Effect::SacrificeObject {
                                target: TargetSpec::EventObject
                            }
                        ]
                    }]
                }],
                targets = Some(TargetReq::one(TargetSpec::Object(&Filter::YOUR_CREATURE))),
                second_targets = Some(
                    TargetReq::one(TargetSpec::AnyTarget)
                        .with_constraint(TargetConstraint::DistinctFromPriorTargetGroups)
                )
            )
        ]
    },],
);
