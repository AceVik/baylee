//! Kolodin, Triumph Caster — {R}{W} — Legendary Creature — Human Pilot
//! Oracle: Mounts and Vehicles you control have haste.
//! Oracle: Whenever a Mount you control enters, it becomes saddled until end of turn.
//! Oracle: Whenever a Vehicle you control enters, it becomes an artifact creature until end of turn.
//! Set: DFT #210 — Aetherdrift | Scryfall ID: 36bcd476-a236-4434-b191-5c8b6fa7be7b | Oracle ID: 45682055-d02a-450c-a41d-aa67162ff015
// IMPLEMENTED — written by hand from the Oracle text.

use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

static YOUR_MOUNT: Filter = Filter::And(&[
    Filter::HasSubtype(subtypes::creature::MOUNT),
    Filter::ControlledByYou,
]);
static YOUR_VEHICLE: Filter = Filter::And(&[
    Filter::HasSubtype(subtypes::artifact::VEHICLE),
    Filter::ControlledByYou,
]);

card!(
    index = index::KOLODIN_TRIUMPH_CASTER,
    oracle_id = "45682055-d02a-450c-a41d-aa67162ff015",
    scryfall_id = "36bcd476-a236-4434-b191-5c8b6fa7be7b",
    color_identity = ColorSet::from_slice(&[Color::White, Color::Red]),
    commander = CommanderRule::Legendary,
    coverage = Coverage::Implemented,
    faces = &[face!(
        name = "Kolodin, Triumph Caster",
        mana_cost = mana!("{R}{W}"),
        types = TypeSet::CREATURE,
        supertypes = SupertypeSet::LEGENDARY,
        subtypes = &[subtypes::creature::HUMAN, subtypes::creature::PILOT],
        power = Some(2),
        toughness = Some(3),
    ),],
    abilities = &[
        static_ability!(
            Filter::Or(&[YOUR_MOUNT, YOUR_VEHICLE]),
            Modifier::AddKeyword(KeywordSet::HASTE)
        ),
        triggered!(
            Trigger::EntersBattlefield(&YOUR_MOUNT),
            &[Effect::SetState {
                subject: StateSubject::EventObject,
                transition: StateTransition::BecomeSaddled,
                if_cant: &[]
            }]
        ),
        triggered!(
            Trigger::EntersBattlefield(&YOUR_VEHICLE),
            &[Effect::AddTempModifier {
                target: TargetSpec::EventObject,
                modifier: Modifier::AddType(TypeSet::ARTIFACT.union(TypeSet::CREATURE)),
                duration: Duration::UntilEndOfTurn
            }]
        ),
    ],
);
