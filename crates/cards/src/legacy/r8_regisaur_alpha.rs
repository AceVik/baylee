//! Regisaur Alpha before the revision 9 correction. `COMPAT(rules_revision 9)`

use crate::generated_tokens;
use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

card!(
    index = index::REGISAUR_ALPHA,
    oracle_id = "0673f4e0-66ff-458c-b4ba-eb067e560cce",
    scryfall_id = "2a3c6780-8ac2-489c-a347-19dbe977df43",
    color_identity = ColorSet::from_slice(&[Color::Green, Color::Red]),
    coverage = Coverage::Generated,
    faces = &[face!(
        name = "Regisaur Alpha",
        mana_cost = mana!("{3}{R}{G}"),
        types = TypeSet::CREATURE,
        subtypes = &[subtypes::creature::DINOSAUR],
        power = Some(4),
        toughness = Some(4),
    ),],
    abilities = &[
        static_ability!(
            Filter::And(&[
                Filter::CREATURE,
                Filter::HasSubtype(subtypes::creature::DINOSAUR),
                Filter::Another,
                Filter::ControlledByYou
            ]),
            Modifier::AddKeyword(KeywordSet::HASTE)
        ),
        triggered!(
            Trigger::ETB,
            &[Effect::CreateToken {
                token: &generated_tokens::DINOSAUR_3_3_GREEN_TRAMPLE
            }]
        ),
    ],
);
