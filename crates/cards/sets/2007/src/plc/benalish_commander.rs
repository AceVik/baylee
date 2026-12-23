//! Benalish Commander — {3}{W} — Creature — Human Soldier
//! Oracle: Benalish Commander's power and toughness are each equal to the number of Soldiers you control.
//! Oracle: Suspend X—{X}{W}{W}. X can't be 0.
//! Oracle: Whenever a time counter is removed from this card while it's exiled, create a 1/1 white Soldier creature token.
//! Set: TSR #8 — Time Spiral Remastered | Scryfall ID: 9a8d57fb-abe1-483b-8b94-85d39a1c31e1 | Oracle ID: 3a1e85fe-7064-4df7-bc3b-24131cd15d06
// IMPLEMENTED — written by hand from the Oracle text.

use crate::generated_tokens;
use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

static YOUR_SOLDIERS: Filter = Filter::And(&[
    Filter::HasSubtype(subtypes::creature::SOLDIER),
    Filter::ControlledByYou,
]);

card!(
    index = index::BENALISH_COMMANDER,
    oracle_id = "3a1e85fe-7064-4df7-bc3b-24131cd15d06",
    scryfall_id = "9a8d57fb-abe1-483b-8b94-85d39a1c31e1",
    color_identity = ColorSet::from_slice(&[Color::White]),
    coverage = Coverage::Implemented,
    faces = &[face!(
        name = "Benalish Commander",
        mana_cost = mana!("{3}{W}"),
        types = TypeSet::CREATURE,
        subtypes = &[subtypes::creature::HUMAN, subtypes::creature::SOLDIER],
        power = Some(0),
        toughness = Some(0),
    ),],
    abilities = &[
        static_ability!(
            Filter::This,
            Modifier::CharacteristicPT {
                count: PtCount::YouControl(&YOUR_SOLDIERS),
                toughness_plus: 0
            }
        ),
        activated!(
            cost!("{X}{W}{W}", ExileSelf),
            &[Effect::SuspendWithX],
            x_value = ActivationX::AtLeast(1),
            zone = ActivationZone::Hand
        ),
        triggered!(
            Trigger::TimeCounterRemoved(None),
            &[Effect::CreateToken {
                token: &generated_tokens::SOLDIER_1_1_WHITE
            }],
            zone = TriggerZone::Exile
        ),
    ],
);
