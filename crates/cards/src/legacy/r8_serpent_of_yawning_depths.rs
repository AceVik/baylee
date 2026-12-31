//! Serpent of Yawning Depths before the revision 9 correction. `COMPAT(rules_revision 9)`

use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

static BLOCKER1: Filter = Filter::And(&[
    Filter::CREATURE,
    Filter::Not(&Filter::HasSubtype(subtypes::creature::KRAKEN)),
    Filter::Not(&Filter::HasSubtype(subtypes::creature::LEVIATHAN)),
    Filter::Not(&Filter::HasSubtype(subtypes::creature::OCTOPUS)),
    Filter::Not(&Filter::HasSubtype(subtypes::creature::SERPENT)),
]);

card!(
    index = index::SERPENT_OF_YAWNING_DEPTHS,
    oracle_id = "d31c6043-e005-4efe-9aa7-d82cb122eebe",
    scryfall_id = "a4ac18ae-0d1e-43f5-9cc9-722fa6e36fe5",
    color_identity = ColorSet::from_slice(&[Color::Blue]),
    coverage = Coverage::Implemented,
    faces = &[face!(
        name = "Serpent of Yawning Depths",
        mana_cost = mana!("{4}{U}{U}"),
        types = TypeSet::ENCHANTMENT.union(TypeSet::CREATURE),
        subtypes = &[subtypes::creature::SERPENT],
        power = Some(6),
        toughness = Some(6),
    ),],
    abilities = &[static_ability!(
        Filter::Or(&[
            Filter::And(&[
                Filter::CREATURE,
                Filter::HasSubtype(subtypes::creature::KRAKEN),
                Filter::ControlledByYou
            ]),
            Filter::And(&[
                Filter::CREATURE,
                Filter::HasSubtype(subtypes::creature::LEVIATHAN),
                Filter::ControlledByYou
            ]),
            Filter::And(&[
                Filter::CREATURE,
                Filter::HasSubtype(subtypes::creature::OCTOPUS),
                Filter::ControlledByYou
            ]),
            Filter::And(&[
                Filter::CREATURE,
                Filter::HasSubtype(subtypes::creature::SERPENT),
                Filter::ControlledByYou
            ])
        ]),
        Modifier::CantBeBlockedBy(&BLOCKER1)
    ),],
);
