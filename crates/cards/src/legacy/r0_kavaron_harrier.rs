//! Kavaron Harrier as rules revision 0 plays it.
//! The token it makes is sacrificed at the delayed time by whoever controls
//! it then (fixed in revision 1: only by the ability's controller, while
//! they control it, CR 701.21a). A verbatim copy of the definition from
//! before the fix, so a record from before it replays with the hashes it
//! holds. Never edit.

use crate::generated_tokens;
use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

card!(
    index = index::KAVARON_HARRIER,
    oracle_id = "1972e0db-e595-4ec2-b97c-902561bb275b",
    scryfall_id = "1da2a740-e4ff-4661-ba57-39b15c58e26e",
    color_identity = ColorSet::from_slice(&[Color::Red]),
    coverage = Coverage::Generated,
    faces = &[face!(
        name = "Kavaron Harrier",
        mana_cost = mana!("{R}"),
        types = TypeSet::ARTIFACT.union(TypeSet::CREATURE),
        subtypes = &[subtypes::creature::ROBOT, subtypes::creature::SOLDIER],
        power = Some(2),
        toughness = Some(1),
    ),],
    abilities = &[triggered!(
        Trigger::Attacks(&Filter::This),
        &[Effect::PlayerMayPayThen {
            player: PlayerRel::You,
            mana: Amount::Fixed(2),
            effects: &[
                Effect::CreateTokenAttacking {
                    token: &generated_tokens::ROBOT_ARTIFACT_2_2,
                    amount: Amount::Fixed(1),
                    sacrifice_at_next_end_step: false
                },
                Effect::RegisterDelayedTrigger {
                    when: DelayedTriggerWhen::AtStep {
                        step: DelayedStep::CombatEnd,
                        whose: None,
                        this_turn_only: true,
                        recurring: false
                    },
                    condition: None,
                    targets: None,
                    remember: TriggerRemember::EachCreatedToken,
                    effects: &[Effect::SacrificeEvent]
                }
            ]
        }]
    ),],
);
