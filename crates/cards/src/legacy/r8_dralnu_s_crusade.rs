//! Dralnu's Crusade before the revision 9 correction. `COMPAT(rules_revision 9)`

use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

card!(
    index = index::DRALNU_S_CRUSADE,
    oracle_id = "ff48cf80-4950-4ae4-9f7c-8d826b2f26f7",
    scryfall_id = "844976c7-c8f7-435a-9bd4-1fea3c635030",
    color_identity = ColorSet::from_slice(&[Color::Black, Color::Red]),
    coverage = Coverage::Implemented,
    faces = &[face!(
        name = "Dralnu's Crusade",
        mana_cost = mana!("{1}{B}{R}"),
        types = TypeSet::ENCHANTMENT,
    ),],
    abilities = &[
        static_ability!(
            Filter::And(&[
                Filter::CREATURE,
                Filter::HasSubtype(subtypes::creature::GOBLIN)
            ]),
            Modifier::ModifyPT(1, 1)
        ),
        static_ability!(
            Filter::HasSubtype(subtypes::creature::GOBLIN),
            Modifier::AddSubtype(subtypes::creature::ZOMBIE)
        ),
        static_ability!(
            Filter::HasSubtype(subtypes::creature::GOBLIN),
            Modifier::SetColor(ColorSet::from_slice(&[Color::Black]))
        ),
    ],
);
