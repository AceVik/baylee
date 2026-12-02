//! Shirei, Shizo's Caretaker — {4}{B} — Legendary Creature — Spirit
//! Oracle: Whenever a creature with power 1 or less is put into your graveyard from the battlefield, you may return that card to the battlefield at the beginning of the next end step if Shirei is still on the battlefield.
//! Set: CMM #186 — Commander Masters | Scryfall ID: 69848ec1-dba7-419f-a5f9-f934bebeeaa6 | Oracle ID: 7b5c3d28-6d8b-488b-b088-567b24faadc7
// IMPLEMENTED — transcoded from the card's rules, adopted from `xtask codegen`.

use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

static TRIGGER1: Filter =
    Filter::And(&[Filter::CREATURE, Filter::PowerAtMost(1), Filter::OwnedByYou]);

card!(
    index = index::SHIREI_SHIZO_S_CARETAKER,
    oracle_id = "7b5c3d28-6d8b-488b-b088-567b24faadc7",
    scryfall_id = "69848ec1-dba7-419f-a5f9-f934bebeeaa6",
    color_identity = ColorSet::from_slice(&[Color::Black]),
    commander = CommanderRule::Legendary,
    coverage = Coverage::Generated,
    faces = &[face!(
        name = "Shirei, Shizo's Caretaker",
        mana_cost = mana!("{4}{B}"),
        types = TypeSet::CREATURE,
        supertypes = SupertypeSet::LEGENDARY,
        subtypes = &[subtypes::creature::SPIRIT],
        power = Some(2),
        toughness = Some(2),
    ),],
    abilities = &[triggered!(
        Trigger::Dies(&TRIGGER1),
        &[Effect::RegisterDelayedTrigger {
            when: DelayedTriggerWhen::AtStep {
                step: DelayedStep::EndStep,
                whose: None,
                this_turn_only: false,
                recurring: false
            },
            condition: Some(&Condition::SourceInZone(ZoneRef::Battlefield)),
            targets: None,
            remember: TriggerRemember::EventObject,
            effects: &[Effect::MayDo {
                effects: &[Effect::GraveyardToBattlefield {
                    target: TargetSpec::EventObject,
                    owner_control: true,
                    counters: None
                }]
            }]
        }]
    ),],
);
