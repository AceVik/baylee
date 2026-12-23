//! Demonic Junker — {6}{B} — Artifact — Vehicle
//! Oracle: Affinity for artifacts (This spell costs {1} less to cast for each artifact you control.)
//! Oracle: When this Vehicle enters, for each player, destroy up to one target creature that player controls. If a creature you controlled was destroyed this way, put two +1/+1 counters on this Vehicle.
//! Oracle: Crew 2
//! Set: DFT #83 — Aetherdrift | Scryfall ID: 4aad569e-4acb-4416-9d4f-64e6991de3ed | Oracle ID: 88075828-a76e-412d-b738-182f50e3a133
// IMPLEMENTED — written by hand from the Oracle text.

use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

card!(
    index = index::DEMONIC_JUNKER,
    oracle_id = "88075828-a76e-412d-b738-182f50e3a133",
    scryfall_id = "4aad569e-4acb-4416-9d4f-64e6991de3ed",
    color_identity = ColorSet::from_slice(&[Color::Black]),
    coverage = Coverage::Implemented,
    faces = &[face!(
        name = "Demonic Junker",
        mana_cost = mana!("{6}{B}"),
        types = TypeSet::ARTIFACT,
        subtypes = &[subtypes::artifact::VEHICLE],
        power = Some(4),
        toughness = Some(3),
        cost_reduction = Some(CostReduction::PerCount {
            amount: Amount::CountOf {
                filter: &Filter::YOUR_ARTIFACT,
                zone: ZoneSel::Battlefield
            },
            each: 1
        }),
    ),],
    abilities = &[
        triggered!(
            Trigger::ETB,
            &[
                Effect::destroy(TargetSpec::Object(&Filter::CREATURE)),
                Effect::IfCondition {
                    condition: Condition::AmountAtLeast(
                        Amount::ThisWayBy {
                            what: ThisWay::Destroyed(&Filter::CREATURE),
                            who: PlayerRel::You
                        },
                        1
                    ),
                    then: &[Effect::AddCounterFilter {
                        filter: &Filter::This,
                        kind: CounterKind::P1P1,
                        amount: Amount::Fixed(2)
                    }],
                    otherwise: &[]
                }
            ],
            targets = Some(
                TargetReq::up_to_one(TargetSpec::Object(&Filter::CREATURE))
                    .with_constraint(TargetConstraint::OnePerPlayer)
            )
        ),
        crew!(2),
    ],
);
