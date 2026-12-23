//! Solemn Simulacrum as rules revision 5 holds it: its target, count or token
//! takes in what the card leaves out, or it does unasked what it may do. Fixed
//! in revision 6 (`COMPAT(rules_revision 6)`). A verbatim copy of the
//! definition from before the fix, so a record from before it replays with the
//! hashes it holds. Never edit.

use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes::creature;

card!(
    index = index::SOLEMN_SIMULACRUM,
    oracle_id = "00c0543c-2a1f-4425-8283-4062d74a1637",
    scryfall_id = "daafd816-f7c1-4630-9e5c-a1e5db570a35",
    faces = &[face!(
        name = "Solemn Simulacrum",
        mana_cost = mana!("{4}"),
        types = TypeSet::CREATURE.union(TypeSet::ARTIFACT),
        subtypes = &[creature::GOLEM],
        power = Some(2),
        toughness = Some(2),
    )],
    coverage = Coverage::Implemented,
    abilities = &[
        triggered!(
            Trigger::ETB,
            &[Effect::SearchLibrary {
                filter: &Filter::BASIC_LAND,
                finds: &[Find::BATTLEFIELD_TAPPED],
                optional: true,
            }]
        ),
        triggered!(Trigger::Dies(&Filter::This), &[Effect::draw(1)]),
    ],
);
