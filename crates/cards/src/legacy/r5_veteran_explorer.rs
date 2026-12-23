//! Veteran Explorer as rules revision 5 holds it: it searches without asking
//! whether to, and a search declined still counts as one. Fixed in revision 6
//! (`COMPAT(rules_revision 6)`). A verbatim copy of the definition from before
//! the fix, so a record from before it replays with the hashes it holds. Never
//! edit.

use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

static SEARCH1: Filter = Filter::And(&[Filter::LAND, Filter::HasSupertype(SupertypeSet::BASIC)]);

card!(
    index = index::VETERAN_EXPLORER,
    oracle_id = "fa9677d2-1535-4c57-baa8-c0408e15da47",
    scryfall_id = "1a6c19cc-6469-4958-a547-1d0fe97c70e8",
    color_identity = ColorSet::from_slice(&[Color::Green]),
    coverage = Coverage::Implemented,
    faces = &[face!(
        name = "Veteran Explorer",
        mana_cost = mana!("{G}"),
        types = TypeSet::CREATURE,
        subtypes = &[
            subtypes::creature::HUMAN,
            subtypes::creature::SOLDIER,
            subtypes::creature::SCOUT
        ],
        power = Some(1),
        toughness = Some(1),
    ),],
    abilities = &[triggered!(
        Trigger::Dies(&Filter::This),
        &[Effect::RepeatEach {
            domain: RepeatDomain::EachPlayer,
            effects: &[Effect::SearchLibraryOf {
                library: PlayerRel::EventPlayer,
                owner_searches: true,
                filter: &SEARCH1,
                mana_value: None,
                finds: &[Find::BATTLEFIELD, Find::BATTLEFIELD],
                optional: true
            }]
        }]
    ),],
);
