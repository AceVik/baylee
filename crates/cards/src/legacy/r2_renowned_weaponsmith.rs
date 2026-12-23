//! Renowned Weaponsmith as rules revision 2 holds it: the definition the reader
//! wrote before reader rules this file had not been regenerated through, until
//! the full run of 17.12.2026. Fixed in revision 3
//! (`COMPAT(rules_revision 3)`). A verbatim copy of the definition from before
//! the fix, so a record from before it replays with the hashes it holds. Never
//! edit.

use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

static SEARCH1: Filter = Filter::Or(&[
    Filter::Named("Heart-Piercer Bow"),
    Filter::Named("Vial of Dragonfire"),
]);

card!(
    index = index::RENOWNED_WEAPONSMITH,
    oracle_id = "40c1375b-1d15-4525-894a-16b7a0ac02b4",
    scryfall_id = "5a397298-9d7d-495f-983a-1683291a7b9f",
    color_identity = ColorSet::from_slice(&[Color::Blue]),
    coverage = Coverage::Generated,
    faces = &[face!(
        name = "Renowned Weaponsmith",
        mana_cost = mana!("{1}{U}"),
        types = TypeSet::CREATURE,
        subtypes = &[subtypes::creature::HUMAN, subtypes::creature::ARTIFICER],
        power = Some(1),
        toughness = Some(3),
    ),],
    abilities = &[
        mana_ability!(&[Effect::mana(ManaColor::Colorless, 2).restricted_for(
            &Filter::ARTIFACT,
            SpendRider::None,
            ManaUse::SpellsOrAbilities
        )]),
        activated!(
            cost!("{U}", TapSelf),
            &[Effect::SearchLibrary {
                filter: &SEARCH1,
                finds: &[Find::HAND],
                optional: false
            }]
        ),
    ],
);
