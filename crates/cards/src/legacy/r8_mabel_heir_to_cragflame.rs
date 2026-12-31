//! Mabel, Heir to Cragflame before the revision 9 correction. `COMPAT(rules_revision 9)`

use crate::generated_tokens;
use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

card!(
    index = index::MABEL_HEIR_TO_CRAGFLAME,
    oracle_id = "4b11e435-5888-4e3b-a255-db817392163f",
    scryfall_id = "be6627fd-729d-44f2-b6bf-5299f49d1e3d",
    color_identity = ColorSet::from_slice(&[Color::Red, Color::White]),
    commander = CommanderRule::Legendary,
    coverage = Coverage::Generated,
    faces = &[face!(
        name = "Mabel, Heir to Cragflame",
        mana_cost = mana!("{1}{R}{W}"),
        types = TypeSet::CREATURE,
        supertypes = SupertypeSet::LEGENDARY,
        subtypes = &[subtypes::creature::MOUSE, subtypes::creature::SOLDIER],
        power = Some(3),
        toughness = Some(3),
    ),],
    abilities = &[
        static_ability!(
            Filter::And(&[
                Filter::CREATURE,
                Filter::HasSubtype(subtypes::creature::MOUSE),
                Filter::Another,
                Filter::ControlledByYou
            ]),
            Modifier::ModifyPT(1, 1)
        ),
        triggered!(
            Trigger::ETB,
            &[Effect::CreateToken {
                token: &generated_tokens::CRAGFLAME_LEGENDARY_ARTIFACT_EQUIP_2_ABC95D015
            }]
        ),
    ],
);
