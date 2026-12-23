//! Spellseeker as rules revision 5 holds it: it searches without asking whether
//! to, and a search declined still counts as one. Fixed in revision 6
//! (`COMPAT(rules_revision 6)`). A verbatim copy of the definition from before
//! the fix, so a record from before it replays with the hashes it holds. Never
//! edit.

use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes::creature;

static CHEAP_SPELL: Filter = Filter::And(&[
    Filter::Or(&[
        Filter::HasType(TypeSet::INSTANT),
        Filter::HasType(TypeSet::SORCERY),
    ]),
    Filter::CmcAtMost(2),
]);

card!(
    index = index::SPELLSEEKER,
    oracle_id = "47a785ed-8095-4685-8daa-02c4e2b0ffcd",
    scryfall_id = "a749c591-2fbe-41d8-ac5b-56ebce82d33e",
    faces = &[face!(
        name = "Spellseeker",
        mana_cost = mana!("{2}{U}"),
        types = TypeSet::CREATURE,
        subtypes = &[creature::HUMAN, creature::WIZARD],
        power = Some(1),
        toughness = Some(1),
    )],
    color_identity = ColorSet::from_slice(&[Color::Blue]),
    coverage = Coverage::Implemented,
    abilities = &[triggered!(
        Trigger::ETB,
        &[Effect::SearchLibrary {
            filter: &CHEAP_SPELL,
            finds: &[Find::HAND],
            optional: true,
        }]
    )],
);
