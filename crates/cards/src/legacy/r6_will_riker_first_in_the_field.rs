//! Will Riker, First in the Field as rules revision 6 holds it: one delayed
//! trigger for each of the two lands. Fixed in revision 7
//! (`COMPAT(rules_revision 7)`). A verbatim copy of the definition from before
//! the fix, so a record from before it replays with the hashes it holds. Never
//! edit.

use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

card!(
    index = index::WILL_RIKER_FIRST_IN_THE_FIELD,
    oracle_id = "7c1fd7c6-2f3d-496f-9f09-660a13ef923f",
    scryfall_id = "9422d025-9460-44b6-8071-d896f20b87ea",
    color_identity = ColorSet::from_slice(&[Color::Red]),
    commander = CommanderRule::Legendary,
    coverage = Coverage::Implemented,
    faces = &[face!(
        name = "Will Riker, First in the Field",
        mana_cost = mana!("{3}{R}"),
        types = TypeSet::CREATURE,
        supertypes = SupertypeSet::LEGENDARY,
        subtypes = &[subtypes::creature::HUMAN, subtypes::creature::OFFICER],
        power = Some(4),
        toughness = Some(3),
    ),],
    abilities = &[triggered!(
        Trigger::StepBegin {
            step: StepKind::CombatBegin,
            whose: PlayerRel::You
        },
        &[Effect::RevealUntilThen {
            library: PlayerRel::You,
            filter: &Filter::LAND,
            count: Amount::Fixed(2),
            max_revealed: None,
            exile_while_revealing: false,
            found: RevealUntilFound::Battlefield {
                tapped: false,
                under_your_control: true
            },
            rest: RevealUntilRest::BottomRandom,
            then: &[Effect::RepeatEachObject {
                zone: ZoneSel::Battlefield,
                filter: &Filter::Any,
                only_found: true,
                then: &[Effect::RegisterDelayedTrigger {
                    when: DelayedTriggerWhen::AtStep {
                        step: DelayedStep::EndStep,
                        whose: Some(PlayerRel::You),
                        this_turn_only: false,
                        recurring: false
                    },
                    condition: None,
                    targets: None,
                    remember: TriggerRemember::EventObject,
                    effects: &[Effect::IfEventObjectMatches {
                        filter: &Filter::ControlledByYou,
                        then: &[Effect::SacrificeEvent]
                    }]
                }]
            }]
        }]
    ),],
);
