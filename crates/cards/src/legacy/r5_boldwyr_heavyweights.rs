//! Boldwyr Heavyweights as rules revision 5 holds it: it searches without
//! asking whether to, and a search declined still counts as one. Fixed in
//! revision 6 (`COMPAT(rules_revision 6)`). A verbatim copy of the definition
//! from before the fix, so a record from before it replays with the hashes it
//! holds. Never edit.

use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

card!(
    index = index::BOLDWYR_HEAVYWEIGHTS,
    oracle_id = "6fb45c80-0b6a-4283-a8e6-185b8e4bc756",
    scryfall_id = "88d90bc4-7f70-4203-b554-800c70c775ef",
    color_identity = ColorSet::from_slice(&[Color::Red]),
    keywords = KeywordSet::TRAMPLE,
    coverage = Coverage::Implemented,
    faces = &[face!(
        name = "Boldwyr Heavyweights",
        mana_cost = mana!("{2}{R}{R}"),
        types = TypeSet::CREATURE,
        subtypes = &[subtypes::creature::GIANT, subtypes::creature::WARRIOR],
        power = Some(8),
        toughness = Some(8),
    ),],
    abilities = &[triggered!(
        Trigger::ETB,
        &[Effect::RepeatEach {
            domain: RepeatDomain::EachOpponent,
            effects: &[Effect::SearchLibraryOf {
                library: PlayerRel::EventPlayer,
                owner_searches: true,
                filter: &Filter::CREATURE,
                mana_value: None,
                finds: &[Find::BATTLEFIELD],
                optional: true
            }]
        }]
    ),],
);
