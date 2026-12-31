//! Myriad Construct before the revision 9 correction. `COMPAT(rules_revision 9)`

use crate::generated_tokens;
use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

static COUNT1: Filter = Filter::And(&[
    Filter::LAND,
    Filter::Not(&Filter::HasSupertype(SupertypeSet::BASIC)),
    Filter::ControlledByOpponent,
]);

card!(
    index = index::MYRIAD_CONSTRUCT,
    oracle_id = "f54111c8-9c20-4a73-a7c4-24d216e7de07",
    scryfall_id = "fe102126-9aee-4b50-8bc6-1e979132eb3e",
    coverage = Coverage::Generated,
    faces = &[face!(
        name = "Myriad Construct",
        mana_cost = mana!("{4}"),
        types = TypeSet::ARTIFACT.union(TypeSet::CREATURE),
        subtypes = &[subtypes::creature::CONSTRUCT],
        power = Some(4),
        toughness = Some(4),
        enter_modifiers = &[EnterModifier::WithCountersIf {
            kind: CounterKind::P1P1,
            count: Amount::CountOf {
                filter: &COUNT1,
                zone: ZoneSel::Battlefield
            },
            condition: Condition::KickedWith(0)
        }],
        additional_costs = &[cost!("{3}")],
    ),],
    abilities = &[triggered!(
        Trigger::BecomesTargetEx {
            target: Some(&Filter::This),
            you: false,
            any_player: false,
            source: TargetSourceKind::Spell,
            source_controller: None,
            first_time_each_turn: false
        },
        &[Effect::SacrificeSelfThen {
            then: &[Effect::CreateTokenN {
                token: &generated_tokens::CONSTRUCT_ARTIFACT_1_1,
                amount: Amount::SacrificedTotalPower
            }]
        }]
    ),],
);
