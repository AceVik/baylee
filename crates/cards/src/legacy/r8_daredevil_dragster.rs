//! Daredevil Dragster before the revision 9 correction. `COMPAT(rules_revision 9)`

use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

card!(
    index = index::DAREDEVIL_DRAGSTER,
    oracle_id = "6aa96a6e-9a88-4662-aa26-b4c16c0ef650",
    scryfall_id = "19bbbc98-0806-4226-8fd1-16b812334cee",
    coverage = Coverage::Generated,
    faces = &[face!(
        name = "Daredevil Dragster",
        mana_cost = mana!("{3}"),
        types = TypeSet::ARTIFACT,
        subtypes = &[subtypes::artifact::VEHICLE],
        power = Some(4),
        toughness = Some(4),
    ),],
    abilities = &[
        crew!(2),
        triggered!(
            Trigger::StepBegin {
                step: StepKind::CombatEnd,
                whose: PlayerRel::EachPlayer
            },
            &[
                Effect::AddCounter {
                    kind: counters::VELOCITY,
                    amount: Amount::Fixed(1)
                },
                Effect::IfCondition {
                    condition: Condition::CountersOnSelf(counters::VELOCITY, 2),
                    then: &[Effect::CaptureAffected {
                        first: &[Effect::SacrificeSelf],
                        then: &[Effect::IfCondition {
                            condition: Condition::AmountCompare {
                                left: &Amount::RememberedCount,
                                op: AmountCmp::AtLeast,
                                right: &Amount::Fixed(1)
                            },
                            then: &[Effect::draw(2)],
                            otherwise: &[]
                        }]
                    }],
                    otherwise: &[]
                }
            ],
            condition = Some(Condition::TriggerOnly(
                &Condition::AttackedOrBlockedThisCombat
            ))
        ),
    ],
);
