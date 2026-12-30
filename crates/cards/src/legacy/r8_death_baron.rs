//! Death Baron before the revision 9 correction. `COMPAT(rules_revision 9)`

use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

card!(
    index = index::DEATH_BARON,
    oracle_id = "99024aa8-5687-4d38-8a4b-feef42d6c1ff",
    scryfall_id = "34a27142-cf45-4164-9e10-373e5c8bf7c6",
    color_identity = ColorSet::from_slice(&[Color::Black]),
    coverage = Coverage::Implemented,
    faces = &[face!(
        name = "Death Baron",
        mana_cost = mana!("{1}{B}{B}"),
        types = TypeSet::CREATURE,
        subtypes = &[subtypes::creature::ZOMBIE, subtypes::creature::WIZARD],
        power = Some(2),
        toughness = Some(2),
    ),],
    abilities = &[
        static_ability!(
            Filter::Or(&[
                Filter::And(&[
                    Filter::CREATURE,
                    Filter::HasSubtype(subtypes::creature::ZOMBIE),
                    Filter::Another,
                    Filter::ControlledByYou
                ]),
                Filter::And(&[
                    Filter::CREATURE,
                    Filter::HasSubtype(subtypes::creature::SKELETON),
                    Filter::ControlledByYou
                ])
            ]),
            Modifier::ModifyPT(1, 1)
        ),
        static_ability!(
            Filter::Or(&[
                Filter::And(&[
                    Filter::CREATURE,
                    Filter::HasSubtype(subtypes::creature::ZOMBIE),
                    Filter::Another,
                    Filter::ControlledByYou
                ]),
                Filter::And(&[
                    Filter::CREATURE,
                    Filter::HasSubtype(subtypes::creature::SKELETON),
                    Filter::ControlledByYou
                ])
            ]),
            Modifier::AddKeyword(KeywordSet::DEATHTOUCH)
        ),
    ],
);
