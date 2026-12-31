//! At Knifepoint before the revision 9 correction. `COMPAT(rules_revision 9)`

use crate::generated_tokens;
use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

card!(
    index = index::AT_KNIFEPOINT,
    oracle_id = "bddb2064-afdb-4184-ae4a-633745e64a3c",
    scryfall_id = "897d594d-b5b0-43dc-b877-b483942416ce",
    color_identity = ColorSet::from_slice(&[Color::Black, Color::Red]),
    coverage = Coverage::Generated,
    faces = &[face!(
        name = "At Knifepoint",
        mana_cost = mana!("{1}{B}{R}"),
        types = TypeSet::ENCHANTMENT,
    ),],
    abilities = &[
        static_ability!(
            Filter::And(&[
                Filter::CREATURE,
                Filter::Or(&[
                    Filter::HasSubtype(subtypes::creature::ASSASSIN),
                    Filter::HasSubtype(subtypes::creature::MERCENARY),
                    Filter::HasSubtype(subtypes::creature::PIRATE),
                    Filter::HasSubtype(subtypes::creature::ROGUE),
                    Filter::HasSubtype(subtypes::creature::WARLOCK)
                ]),
                Filter::ControlledByYou
            ]),
            Modifier::AddKeyword(KeywordSet::FIRST_STRIKE),
            condition = Some(Condition::YourTurn)
        ),
        triggered!(
            Trigger::COMMITTED_CRIME_ONCE_PER_TURN,
            &[Effect::CreateToken {
                token: &generated_tokens::MERCENARY_1_1_RED_A7F82B7A6
            }]
        ),
    ],
);
