//! Guidelight Pathmaker as rules revision 5 holds it: it searches without
//! asking whether to, and a search declined still counts as one. Fixed in
//! revision 6 (`COMPAT(rules_revision 6)`). A verbatim copy of the definition
//! from before the fix, so a record from before it replays with the hashes it
//! holds. Never edit.

use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

static SEARCH_COND1: Filter = Filter::CmcAtMost(2);

card!(
    index = index::GUIDELIGHT_PATHMAKER,
    oracle_id = "f8103865-5086-4f16-a35a-a56acdab1547",
    scryfall_id = "b2e00cd7-925e-4bab-b064-c96aa2935f8c",
    color_identity = ColorSet::from_slice(&[Color::Blue, Color::White]),
    keywords = KeywordSet::VIGILANCE,
    coverage = Coverage::Generated,
    faces = &[face!(
        name = "Guidelight Pathmaker",
        mana_cost = mana!("{4}{W}{U}"),
        types = TypeSet::ARTIFACT,
        subtypes = &[subtypes::artifact::VEHICLE],
        power = Some(6),
        toughness = Some(5),
    ),],
    abilities = &[
        crew!(2),
        triggered!(
            Trigger::ETB,
            &[Effect::SearchLibrary {
                filter: &Filter::ARTIFACT,
                finds: &[Find::HAND.when_matching(&SEARCH_COND1, &Find::BATTLEFIELD)],
                optional: true
            }]
        ),
    ],
);
