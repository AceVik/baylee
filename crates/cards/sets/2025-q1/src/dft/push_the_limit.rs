//! Push the Limit — {5}{R}{R} — Sorcery
//! Oracle: Return all Mount and Vehicle cards from your graveyard to the battlefield. Sacrifice them at the beginning of the next end step.
//! Oracle: Vehicles you control become artifact creatures until end of turn. Creatures you control gain haste until end of turn.
//! Set: DFT #143 — Aetherdrift | Scryfall ID: 21de84a2-2654-4e1a-a569-bf385bb43685 | Oracle ID: 62e54c6d-d775-4597-bd4d-dc38460b33ec
// IMPLEMENTED — written by hand from the Oracle text.

use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

static MOUNTS_AND_VEHICLES: Filter = Filter::Or(&[
    Filter::HasSubtype(subtypes::creature::MOUNT),
    Filter::HasSubtype(subtypes::artifact::VEHICLE),
]);
static YOUR_VEHICLES: Filter = Filter::And(&[
    Filter::HasSubtype(subtypes::artifact::VEHICLE),
    Filter::ControlledByYou,
]);
static YOUR_REMEMBERED: Filter = Filter::And(&[Filter::IsRemembered, Filter::ControlledByYou]);

card!(
    index = index::PUSH_THE_LIMIT,
    oracle_id = "62e54c6d-d775-4597-bd4d-dc38460b33ec",
    scryfall_id = "21de84a2-2654-4e1a-a569-bf385bb43685",
    color_identity = ColorSet::from_slice(&[Color::Red]),
    coverage = Coverage::Implemented,
    faces = &[face!(
        name = "Push the Limit",
        mana_cost = mana!("{5}{R}{R}"),
        types = TypeSet::SORCERY,
    ),],
    abilities = &[spell!(&[
        Effect::CaptureAffected {
            first: &[Effect::YourGraveyardToBattlefield {
                filter: &MOUNTS_AND_VEHICLES,
                tapped: false
            }],
            then: &[Effect::RegisterDelayedTrigger {
                when: DelayedTriggerWhen::AtStep {
                    step: DelayedStep::EndStep,
                    whose: None,
                    this_turn_only: false,
                    recurring: false
                },
                condition: None,
                targets: None,
                remember: TriggerRemember::AllMatching(&Filter::IsRemembered),
                effects: &[Effect::SacrificeAll {
                    filter: &YOUR_REMEMBERED
                }]
            }]
        },
        Effect::continuous(
            &YOUR_VEHICLES,
            Modifier::AddType(TypeSet::CREATURE),
            Duration::UntilEndOfTurn
        ),
        Effect::continuous(
            &YOUR_VEHICLES,
            Modifier::AddType(TypeSet::ARTIFACT),
            Duration::UntilEndOfTurn
        ),
        Effect::PumpFilter {
            filter: &Filter::YOUR_CREATURE,
            controlled_by: None,
            power: Amount::Fixed(0),
            toughness: Amount::Fixed(0),
            keywords: KeywordSet::HASTE,
            duration: Duration::UntilEndOfTurn
        },
    ])],
);
