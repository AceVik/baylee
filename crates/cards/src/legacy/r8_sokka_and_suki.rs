//! Sokka and Suki before the revision 9 correction. `COMPAT(rules_revision 9)`

use crate::generated_tokens;
use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

static TRIGGER1: Filter = Filter::Or(&[
    Filter::This,
    Filter::And(&[
        Filter::CREATURE,
        Filter::Another,
        Filter::HasSubtype(subtypes::creature::ALLY),
        Filter::ControlledByYou,
    ]),
]);

static TARGET2: Filter = Filter::And(&[
    Filter::HasSubtype(subtypes::artifact::EQUIPMENT),
    Filter::ControlledByYou,
]);

static TRIGGER3: Filter = Filter::And(&[
    Filter::HasSubtype(subtypes::artifact::EQUIPMENT),
    Filter::ControlledByYou,
]);

card!(
    index = index::SOKKA_AND_SUKI,
    oracle_id = "e84becc0-6e15-4a74-aec0-9746b86ab5cc",
    scryfall_id = "d3b0800f-23c3-4aad-8b62-3ea3d4d5b591",
    color_identity = ColorSet::from_slice(&[Color::Red, Color::Blue, Color::White]),
    commander = CommanderRule::Legendary,
    coverage = Coverage::Generated,
    faces = &[face!(
        name = "Sokka and Suki",
        mana_cost = mana!("{U}{R}{W}"),
        types = TypeSet::CREATURE,
        supertypes = SupertypeSet::LEGENDARY,
        subtypes = &[
            subtypes::creature::HUMAN,
            subtypes::creature::WARRIOR,
            subtypes::creature::ALLY
        ],
        power = Some(3),
        toughness = Some(3),
    ),],
    abilities = &[
        triggered!(
            Trigger::EntersBattlefield(&TRIGGER1),
            &[Effect::AttachObject {
                object: TargetSpec::Object(&TARGET2),
                to: TargetSpec::EventObject,
                optional: false
            }],
            targets = Some(TargetReq::up_to_one(TargetSpec::Object(&TARGET2)))
        ),
        triggered!(
            Trigger::EntersBattlefield(&TRIGGER3),
            &[Effect::CreateToken {
                token: &generated_tokens::ALLY_1_1_WHITE
            }]
        ),
    ],
);
