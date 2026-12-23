//! Experimental Lab // Staff Room — {3}{G} — Enchantment — Room // Enchantment — Room
//! Oracle: When you unlock this door, manifest dread, then put two +1/+1 counters and a trample counter on that creature.
//! Oracle: (You may cast either half. That door unlocks on the battlefield. As a sorcery, you may pay the mana cost of a locked door to unlock it.)
//! Oracle: Whenever a creature you control deals combat damage to a player, turn that creature face up or put a +1/+1 counter on it.
//! Oracle: (You may cast either half. That door unlocks on the battlefield. As a sorcery, you may pay the mana cost of a locked door to unlock it.)
//! Set: DSC #33 — Duskmourn: House of Horror Commander | Scryfall ID: 0ee64079-76f2-49da-bd62-3d22dc1ec0c0 | Oracle ID: 8869df0c-fe84-4964-8d38-a8ecefa9c252
//! Face: Experimental Lab — {3}{G} — Enchantment — Room
//! Face: Staff Room — {2}{G} — Enchantment — Room
// IMPLEMENTED — written by hand from the Oracle text.

use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

const COUNTER_ON_IT: Effect = Effect::AddCounterFilter {
    filter: &Filter::Reference,
    kind: CounterKind::P1P1,
    amount: Amount::Fixed(1),
};

const LAB: AbilityDef = triggered!(
    Trigger::UnlockThisDoor(0),
    &[Effect::CaptureAffected {
        first: &[Effect::ManifestDread],
        then: &[
            Effect::AddCounterFilter {
                filter: &Filter::IsRemembered,
                kind: CounterKind::P1P1,
                amount: Amount::Fixed(2)
            },
            Effect::AddCounterFilter {
                filter: &Filter::IsRemembered,
                kind: CounterKind::Trample,
                amount: Amount::Fixed(1)
            }
        ]
    }]
);

// A creature that is face up already has nothing to turn, so the counter is
// all that is left to choose.
const STAFF_ROOM: AbilityDef = triggered!(
    Trigger::DealsCombatDamageToPlayer(&Filter::YOUR_CREATURE),
    &[Effect::IfCondition {
        condition: Condition::ObjectMatches {
            what: &TargetSpec::EventObject,
            filter: &Filter::FaceDown
        },
        then: &[Effect::ChooseOne {
            choices: &[
                Effect::TurnFaceUp {
                    target: TargetSpec::EventObject
                },
                COUNTER_ON_IT
            ]
        }],
        otherwise: &[COUNTER_ON_IT]
    }]
);

card!(
    index = index::EXPERIMENTAL_LAB,
    oracle_id = "8869df0c-fe84-4964-8d38-a8ecefa9c252",
    scryfall_id = "0ee64079-76f2-49da-bd62-3d22dc1ec0c0",
    color_identity = ColorSet::from_slice(&[Color::Green]),
    coverage = Coverage::Implemented,
    faces = &[
        face!(
            name = "Experimental Lab",
            mana_cost = mana!("{3}{G}"),
            types = TypeSet::ENCHANTMENT,
            subtypes = &[subtypes::enchantment::ROOM],
            abilities = &[LAB],
        ),
        face!(
            name = "Staff Room",
            mana_cost = mana!("{2}{G}"),
            types = TypeSet::ENCHANTMENT,
            subtypes = &[subtypes::enchantment::ROOM],
            abilities = &[STAFF_ROOM],
        ),
    ],
    abilities = &[LAB, STAFF_ROOM],
);
