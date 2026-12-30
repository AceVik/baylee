//! Ravenous Demon // Archdemon of Greed before the revision 9 correction. `COMPAT(rules_revision 9)`

use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

static COST1: Filter = Filter::And(&[
    Filter::HasSubtype(subtypes::creature::HUMAN),
    Filter::ControlledByYou,
]);

static SAC2: Filter = Filter::And(&[
    Filter::CREATURE,
    Filter::HasSubtype(subtypes::creature::HUMAN),
]);

card!(
    index = index::RAVENOUS_DEMON,
    oracle_id = "18932bb9-e054-4ad6-80c8-d2f177312da0",
    scryfall_id = "6aef77b3-4b38-4902-9f7a-dc18b5bb9da9",
    color_identity = ColorSet::from_slice(&[Color::Black]),
    coverage = Coverage::Generated,
    faces = &[
        face!(
            name = "Ravenous Demon",
            mana_cost = mana!("{3}{B}{B}"),
            types = TypeSet::CREATURE,
            subtypes = &[subtypes::creature::DEMON],
            power = Some(4),
            toughness = Some(4),
            abilities = &[activated!(
                cost!(Sacrifice(&COST1)),
                &[Effect::TransformSource],
                timing = ActivationTiming::SorcerySpeed
            ),],
        ),
        face!(
            name = "Archdemon of Greed",
            types = TypeSet::CREATURE,
            subtypes = &[subtypes::creature::DEMON],
            power = Some(9),
            toughness = Some(9),
            color_indicator = ColorSet::from_slice(&[Color::Black]),
            keywords = KeywordSet::FLYING.union(KeywordSet::TRAMPLE),
            abilities = &[triggered!(
                Trigger::StepBegin {
                    step: StepKind::Upkeep,
                    whose: PlayerRel::You
                },
                &[Effect::IfCondition {
                    condition: Condition::CanSacrifice(&SAC2),
                    then: &[Effect::SacrificeFilter {
                        who: PlayerRel::You,
                        filter: &SAC2
                    }],
                    otherwise: &[
                        Effect::TapSelf,
                        Effect::DealDamage {
                            amount: Amount::Fixed(9),
                            target: TargetSpec::Player(PlayerRel::You)
                        }
                    ]
                }]
            ),],
            castable_from_hand = false,
        ),
    ],
);
