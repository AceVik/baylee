//! Thelonite Hermit before the revision 9 correction. `COMPAT(rules_revision 9)`

use crate::generated_tokens;
use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

card!(
    index = index::THELONITE_HERMIT,
    oracle_id = "69d2e5f3-2f4d-4a36-bcd5-181164ecd894",
    scryfall_id = "4271f5b2-32ca-4349-9a09-afffbdacf636",
    color_identity = ColorSet::from_slice(&[Color::Green]),
    coverage = Coverage::Implemented,
    faces = &[face!(
        name = "Thelonite Hermit",
        mana_cost = mana!("{3}{G}"),
        types = TypeSet::CREATURE,
        subtypes = &[subtypes::creature::ELF, subtypes::creature::SHAMAN],
        power = Some(1),
        toughness = Some(1),
        morph = Some(mana!("{3}{G}{G}")),
    ),],
    abilities = &[
        static_ability!(
            Filter::And(&[
                Filter::CREATURE,
                Filter::HasSubtype(subtypes::creature::SAPROLING)
            ]),
            Modifier::ModifyPT(1, 1)
        ),
        triggered!(
            Trigger::TurnedFaceUp,
            &[Effect::CreateTokenN {
                token: &generated_tokens::SAPROLING_1_1_GREEN,
                amount: Amount::Fixed(4)
            }]
        ),
    ],
);
