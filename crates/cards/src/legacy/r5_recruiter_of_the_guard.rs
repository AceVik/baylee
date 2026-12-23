//! Recruiter of the Guard as rules revision 5 holds it: it searches without
//! asking whether to, and a search declined still counts as one. Fixed in
//! revision 6 (`COMPAT(rules_revision 6)`). A verbatim copy of the definition
//! from before the fix, so a record from before it replays with the hashes it
//! holds. Never edit.

use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes::creature;

static TOUGH_CREATURE: Filter = Filter::And(&[Filter::CREATURE, Filter::ToughnessAtMost(2)]);

card!(
    index = index::RECRUITER_OF_THE_GUARD,
    oracle_id = "d521a329-a53a-4962-810a-2abed80df260",
    scryfall_id = "8e4c6ba1-1abc-478f-9b7c-97e9e3c92fb0",
    faces = &[face!(
        name = "Recruiter of the Guard",
        mana_cost = mana!("{2}{W}"),
        types = TypeSet::CREATURE,
        subtypes = &[creature::HUMAN, creature::SOLDIER],
        power = Some(1),
        toughness = Some(1),
    )],
    color_identity = ColorSet::from_slice(&[Color::White]),
    coverage = Coverage::Implemented,
    abilities = &[triggered!(
        Trigger::ETB,
        &[Effect::SearchLibrary {
            filter: &TOUGH_CREATURE,
            finds: &[Find::HAND],
            optional: true,
        }]
    )],
);
