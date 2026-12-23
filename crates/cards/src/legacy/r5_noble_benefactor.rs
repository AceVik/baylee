//! Noble Benefactor as rules revision 5 holds it: it searches without asking
//! whether to, and a search declined still counts as one. Fixed in revision 6
//! (`COMPAT(rules_revision 6)`). A verbatim copy of the definition from before
//! the fix, so a record from before it replays with the hashes it holds. Never
//! edit.

use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

card!(
    index = index::NOBLE_BENEFACTOR,
    oracle_id = "78c1d6fe-38e4-40c4-9252-87ff272247ad",
    scryfall_id = "bd221f30-1773-4e05-a40f-022a9306ef89",
    color_identity = ColorSet::from_slice(&[Color::Blue]),
    coverage = Coverage::Implemented,
    faces = &[face!(
        name = "Noble Benefactor",
        mana_cost = mana!("{2}{U}"),
        types = TypeSet::CREATURE,
        subtypes = &[subtypes::creature::HUMAN, subtypes::creature::CLERIC],
        power = Some(2),
        toughness = Some(2),
    ),],
    abilities = &[triggered!(
        Trigger::Dies(&Filter::This),
        &[Effect::RepeatEach {
            domain: RepeatDomain::EachPlayer,
            effects: &[Effect::SearchLibraryOf {
                library: PlayerRel::EventPlayer,
                owner_searches: true,
                filter: &Filter::Any,
                mana_value: None,
                finds: &[Find::HAND],
                optional: true
            }]
        }]
    ),],
);
