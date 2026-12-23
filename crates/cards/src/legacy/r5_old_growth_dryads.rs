//! Old-Growth Dryads as rules revision 5 holds it: it searches without asking
//! whether to, and a search declined still counts as one. Fixed in revision 6
//! (`COMPAT(rules_revision 6)`). A verbatim copy of the definition from before
//! the fix, so a record from before it replays with the hashes it holds. Never
//! edit.

use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

static SEARCH1: Filter = Filter::And(&[Filter::LAND, Filter::HasSupertype(SupertypeSet::BASIC)]);

card!(
    index = index::OLD_GROWTH_DRYADS,
    oracle_id = "aa125d1c-ab8f-48ff-a6eb-d8fc2154322c",
    scryfall_id = "06458882-94c8-4d92-a21c-955e9d70f0d4",
    color_identity = ColorSet::from_slice(&[Color::Green]),
    coverage = Coverage::Generated,
    faces = &[face!(
        name = "Old-Growth Dryads",
        mana_cost = mana!("{G}"),
        types = TypeSet::CREATURE,
        subtypes = &[subtypes::creature::DRYAD],
        power = Some(3),
        toughness = Some(3),
    ),],
    abilities = &[triggered!(
        Trigger::ETB,
        &[Effect::RepeatEach {
            domain: RepeatDomain::EachOpponent,
            effects: &[Effect::SearchLibraryOf {
                library: PlayerRel::EventPlayer,
                owner_searches: true,
                filter: &SEARCH1,
                mana_value: None,
                finds: &[Find::BATTLEFIELD_TAPPED],
                optional: true
            }]
        }]
    ),],
);
