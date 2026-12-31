//! Twisted Sewer-Witch before the revision 9 correction. `COMPAT(rules_revision 9)`

use crate::generated_tokens;
use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

static REPEAT1: Filter = Filter::And(&[
    Filter::CREATURE,
    Filter::HasSubtype(subtypes::creature::RAT),
    Filter::ControlledByYou,
]);

card!(
    index = index::TWISTED_SEWER_WITCH,
    oracle_id = "99c9920a-f84b-4626-9fe5-d94cc62cd277",
    scryfall_id = "d6e3ddf7-582d-4923-be30-8428e52237e4",
    color_identity = ColorSet::from_slice(&[Color::Black]),
    coverage = Coverage::Generated,
    faces = &[face!(
        name = "Twisted Sewer-Witch",
        mana_cost = mana!("{3}{B}{B}"),
        types = TypeSet::CREATURE,
        subtypes = &[subtypes::creature::HUMAN, subtypes::creature::WARLOCK],
        power = Some(3),
        toughness = Some(4),
    ),],
    abilities = &[triggered!(
        Trigger::ETB,
        &[
            Effect::CreateToken {
                token: &generated_tokens::RAT_1_1_BLACK_AA6F088A4
            },
            Effect::RepeatEachObject {
                zone: ZoneSel::Battlefield,
                filter: &REPEAT1,
                only_found: false,
                then: &[Effect::CreateTokenAttached {
                    token: &generated_tokens::WICKED_ENCHANT_CREATURE_AAA10B008,
                    amount: Amount::Fixed(1),
                    host: AttachHost::Spec(TargetSpec::EventObject)
                }]
            }
        ]
    ),],
);
