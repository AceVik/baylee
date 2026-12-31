//! Ogre Slumlord before the revision 9 correction. `COMPAT(rules_revision 9)`

use crate::generated_tokens;
use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

static TRIGGER1: Filter = Filter::And(&[
    Filter::CREATURE,
    Filter::Not(&Filter::IsToken),
    Filter::Another,
]);

card!(
    index = index::OGRE_SLUMLORD,
    oracle_id = "0a5e3748-2e58-4e53-9653-8af4e21cf223",
    scryfall_id = "76995067-81a3-41c5-bc95-bfa5a953700d",
    color_identity = ColorSet::from_slice(&[Color::Black]),
    coverage = Coverage::Implemented,
    faces = &[face!(
        name = "Ogre Slumlord",
        mana_cost = mana!("{3}{B}{B}"),
        types = TypeSet::CREATURE,
        subtypes = &[subtypes::creature::OGRE, subtypes::creature::ROGUE],
        power = Some(3),
        toughness = Some(3),
    ),],
    abilities = &[
        triggered!(
            Trigger::Dies(&TRIGGER1),
            &[Effect::MayDo {
                effects: &[Effect::CreateToken {
                    token: &generated_tokens::RAT_1_1_BLACK
                }]
            }]
        ),
        static_ability!(
            Filter::And(&[
                Filter::CREATURE,
                Filter::HasSubtype(subtypes::creature::RAT),
                Filter::ControlledByYou
            ]),
            Modifier::AddKeyword(KeywordSet::DEATHTOUCH)
        ),
    ],
);
