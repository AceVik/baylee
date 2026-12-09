//! Gemini Engine as rules revision 0 plays it.
//! The token it makes is sacrificed at the delayed time by whoever controls
//! it then (fixed in revision 1: only by the ability's controller, while
//! they control it, CR 701.21a). A verbatim copy of the definition from
//! before the fix, so a record from before it replays with the hashes it
//! holds. Never edit.

use crate::generated_tokens;
use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

card!(
    index = index::GEMINI_ENGINE,
    oracle_id = "eab4241d-a0d8-4914-85a4-56bc4ff718f2",
    scryfall_id = "2e03e05b-011b-4695-950b-98dd7643b8a0",
    coverage = Coverage::Generated,
    faces = &[face!(
        name = "Gemini Engine",
        mana_cost = mana!("{6}"),
        types = TypeSet::ARTIFACT.union(TypeSet::CREATURE),
        subtypes = &[subtypes::creature::CONSTRUCT],
        power = Some(3),
        toughness = Some(4),
    ),],
    abilities = &[triggered!(
        Trigger::Attacks(&Filter::This),
        &[
            Effect::CreateTokenSized {
                token: &generated_tokens::TWIN_ARTIFACT_X_X,
                amount: Amount::Fixed(1),
                power: Amount::SourcePower,
                toughness: Amount::SourceToughness,
                who: PlayerRel::You,
                tapped: false,
                attacking: true,
                haste_until_eot: false,
                cleanup: CopyCleanup::None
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
    ),],
);
