//! Armored Kincaller — {2}{G} — Creature — Dinosaur
//! Oracle: When this creature enters, you may reveal a Dinosaur card from your hand. If you do or if you control another Dinosaur, you gain 3 life.
//! Set: J25 #630 — Foundations Jumpstart | Scryfall ID: 223a1876-e413-4f07-ac39-c52d29384bef | Oracle ID: 6aad6906-96ec-4994-bfc3-9a76f893bc8c
// IMPLEMENTED — written by hand from the Oracle text.

use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

static DINOSAUR: Filter = Filter::HasSubtype(subtypes::creature::DINOSAUR);

static ANOTHER_DINOSAUR: Filter = Filter::And(&[
    Filter::HasSubtype(subtypes::creature::DINOSAUR),
    Filter::Another,
    Filter::ControlledByYou,
]);

card!(
    index = index::ARMORED_KINCALLER,
    oracle_id = "6aad6906-96ec-4994-bfc3-9a76f893bc8c",
    scryfall_id = "223a1876-e413-4f07-ac39-c52d29384bef",
    color_identity = ColorSet::from_slice(&[Color::Green]),
    coverage = Coverage::Implemented,
    faces = &[face!(
        name = "Armored Kincaller",
        mana_cost = mana!("{2}{G}"),
        types = TypeSet::CREATURE,
        subtypes = &[subtypes::creature::DINOSAUR],
        power = Some(3),
        toughness = Some(3),
    ),],
    abilities = &[triggered!(
        Trigger::ETB,
        &[
            Effect::RevealFromHand {
                who: PlayerRel::You,
                filter: &DINOSAUR,
                min: 0,
                max: Amount::Fixed(1),
                if_revealed: &[]
            },
            Effect::IfCondition {
                condition: Condition::Any(&[
                    Condition::AmountAtLeast(Amount::ThisWay(ThisWay::Revealed(&Filter::Any)), 1),
                    Condition::ControlCount(&ANOTHER_DINOSAUR, 1)
                ]),
                then: &[Effect::gain_life(3)],
                otherwise: &[]
            }
        ]
    ),],
);
