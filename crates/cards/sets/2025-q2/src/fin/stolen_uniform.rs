//! Stolen Uniform — {U} — Instant
//! Oracle: Choose target creature you control and target Equipment. Gain control of that Equipment until end of turn. Attach it to the chosen creature. When you lose control of that Equipment this turn, if it's attached to a creature you control, unattach it.
//! Set: FIN #75 — Final Fantasy | Scryfall ID: 0d80c511-2f4d-4f77-8143-7b49b2b19fae | Oracle ID: 17c0cf45-a031-40e8-a37f-eda98a8f785b
// IMPLEMENTED — written by hand from the Oracle text.

use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

static EQUIPMENT: Filter = Filter::HasSubtype(subtypes::artifact::EQUIPMENT);

static ON_YOUR_CREATURE: Filter = Filter::AttachedTo(&Filter::YOUR_CREATURE);

card!(
    index = index::STOLEN_UNIFORM,
    oracle_id = "17c0cf45-a031-40e8-a37f-eda98a8f785b",
    scryfall_id = "0d80c511-2f4d-4f77-8143-7b49b2b19fae",
    color_identity = ColorSet::from_slice(&[Color::Blue]),
    coverage = Coverage::Implemented,
    faces = &[face!(
        name = "Stolen Uniform",
        mana_cost = mana!("{U}"),
        types = TypeSet::INSTANT,
    ),],
    abilities = &[spell!(
        &[
            Effect::WithSecondTarget(&[Effect::GainControlEx {
                target: TargetSpec::Object(&EQUIPMENT),
                to: PlayerRel::You,
                duration: Duration::UntilEndOfTurn,
                untap: false,
                haste_until_eot: false
            }]),
            Effect::AttachSlot {
                object: TargetSlot::Second,
                to: TargetSlot::First,
                optional: false
            },
            Effect::WithSecondTarget(&[Effect::RegisterDelayedTrigger {
                when: DelayedTriggerWhen::OnObservation {
                    watch: TriggerRemember::FirstTarget,
                    observation: DelayedObservation::YouLoseControl,
                    this_turn_only: true
                },
                condition: Some(&Condition::ObjectMatches {
                    what: &TargetSpec::EventObject,
                    filter: &ON_YOUR_CREATURE
                }),
                targets: None,
                remember: TriggerRemember::FirstTarget,
                effects: &[Effect::Unattach {
                    target: TargetSpec::EventObject
                }]
            }])
        ],
        targets = Some(TargetReq::one(TargetSpec::Object(&Filter::YOUR_CREATURE))),
        second_targets = Some(TargetReq::one(TargetSpec::Object(&EQUIPMENT)))
    ),],
);
