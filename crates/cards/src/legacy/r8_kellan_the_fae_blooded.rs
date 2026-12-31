//! Kellan, the Fae-Blooded // Birthright Boon before the revision 9 correction. `COMPAT(rules_revision 9)`

use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

static COUNTED1: Filter = Filter::Or(&[
    Filter::And(&[
        Filter::HasSubtype(subtypes::artifact::EQUIPMENT),
        Filter::AttachedToSource,
    ]),
    Filter::And(&[
        Filter::HasSubtype(subtypes::enchantment::AURA),
        Filter::AttachedToSource,
    ]),
]);

static SEARCH2: Filter = Filter::Or(&[
    Filter::HasSubtype(subtypes::enchantment::AURA),
    Filter::HasSubtype(subtypes::artifact::EQUIPMENT),
]);

card!(
    index = index::KELLAN_THE_FAE_BLOODED,
    oracle_id = "10c48d19-d91f-4674-b186-477acaf08e5a",
    scryfall_id = "ec5e2680-8b42-4571-ab45-4936aec51901",
    color_identity = ColorSet::from_slice(&[Color::Red, Color::White]),
    commander = CommanderRule::Legendary,
    coverage = Coverage::Generated,
    faces = &[
        face!(
            name = "Kellan, the Fae-Blooded",
            mana_cost = mana!("{2}{R}"),
            types = TypeSet::CREATURE,
            supertypes = SupertypeSet::LEGENDARY,
            subtypes = &[subtypes::creature::HUMAN, subtypes::creature::FAERIE],
            power = Some(2),
            toughness = Some(2),
            keywords = KeywordSet::DOUBLE_STRIKE,
            abilities = &[static_ability!(
                Filter::And(&[Filter::CREATURE, Filter::Another, Filter::ControlledByYou]),
                Modifier::ModifyPTPerCount {
                    filter: &COUNTED1,
                    p: 1,
                    t: 0
                }
            ),],
        ),
        face!(
            name = "Birthright Boon",
            mana_cost = mana!("{1}{W}"),
            types = TypeSet::SORCERY,
            subtypes = &[subtypes::spell::ADVENTURE],
            abilities = &[spell!(&[Effect::SearchLibrary {
                filter: &SEARCH2,
                finds: &[Find::HAND],
                optional: false
            }]),],
            adventure = true,
        ),
    ],
);
