//! Horn of Plenty — {6} — Artifact
//! Oracle: Whenever a player casts a spell, they may pay {1}. If the player does, they draw a card at the beginning of the next end step.
//! Set: MMQ #298 — Mercadian Masques | Scryfall ID: d5e04462-1d10-47df-b456-211dd0a87891 | Oracle ID: 72d3b499-dbff-4631-b6e3-0a292b39d527
// IMPLEMENTED — written by hand from the Oracle text.

use baylee_cards_dsl::prelude::*;

card!(
    index = index::HORN_OF_PLENTY,
    oracle_id = "72d3b499-dbff-4631-b6e3-0a292b39d527",
    scryfall_id = "d5e04462-1d10-47df-b456-211dd0a87891",
    coverage = Coverage::Implemented,
    faces = &[face!(
        name = "Horn of Plenty",
        mana_cost = mana!("{6}"),
        types = TypeSet::ARTIFACT,
    ),],
    abilities = &[triggered!(
        Trigger::SpellCast(&Filter::Any),
        &[Effect::PlayerMayPayThen {
            player: PlayerRel::EventPlayer,
            mana: Amount::Fixed(1),
            effects: &[Effect::RegisterDelayedTrigger {
                when: DelayedTriggerWhen::AtStep {
                    step: DelayedStep::EndStep,
                    whose: None,
                    this_turn_only: false,
                    recurring: false
                },
                condition: None,
                targets: None,
                remember: TriggerRemember::EventObject,
                effects: &[Effect::DrawCardsFor {
                    amount: Amount::Fixed(1),
                    who: PlayerRel::EventPlayer
                }]
            }]
        }]
    ),],
);
