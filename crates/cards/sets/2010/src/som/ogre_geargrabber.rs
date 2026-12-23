//! Ogre Geargrabber — {4}{R}{R} — Creature — Ogre Warrior
//! Oracle: Whenever this creature attacks, gain control of target Equipment an opponent controls until end of turn. Attach it to this creature. When you lose control of that Equipment, unattach it.
//! Set: SOM #99 — Scars of Mirrodin | Scryfall ID: f0f6e2c3-0e0d-47ff-9d92-afc86a8c8aac | Oracle ID: a483b1fd-751a-447e-8e4f-a54b1c194d2c
// IMPLEMENTED — written by hand from the Oracle text.

use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

static THEIR_EQUIPMENT: TargetSpec = TargetSpec::Object(&Filter::And(&[
    Filter::HasSubtype(subtypes::artifact::EQUIPMENT),
    Filter::ControlledByOpponent,
]));

card!(
    index = index::OGRE_GEARGRABBER,
    oracle_id = "a483b1fd-751a-447e-8e4f-a54b1c194d2c",
    scryfall_id = "f0f6e2c3-0e0d-47ff-9d92-afc86a8c8aac",
    color_identity = ColorSet::from_slice(&[Color::Red]),
    coverage = Coverage::Implemented,
    faces = &[face!(
        name = "Ogre Geargrabber",
        mana_cost = mana!("{4}{R}{R}"),
        types = TypeSet::CREATURE,
        subtypes = &[subtypes::creature::OGRE, subtypes::creature::WARRIOR],
        power = Some(4),
        toughness = Some(4),
    ),],
    abilities = &[triggered!(
        Trigger::Attacks(&Filter::This),
        &[
            Effect::GainControlEx {
                target: THEIR_EQUIPMENT,
                to: PlayerRel::You,
                duration: Duration::UntilEndOfTurn,
                untap: false,
                haste_until_eot: false
            },
            Effect::AttachSlot {
                object: TargetSlot::First,
                to: TargetSlot::This,
                optional: false
            },
            Effect::RegisterDelayedTrigger {
                when: DelayedTriggerWhen::OnObservation {
                    watch: TriggerRemember::FirstTarget,
                    observation: DelayedObservation::YouLoseControl,
                    this_turn_only: false
                },
                condition: None,
                targets: None,
                remember: TriggerRemember::FirstTarget,
                effects: &[Effect::Unattach {
                    target: TargetSpec::EventObject
                }]
            }
        ],
        targets = Some(TargetReq::one(THEIR_EQUIPMENT))
    ),],
);
