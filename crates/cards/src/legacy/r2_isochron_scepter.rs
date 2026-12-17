//! Isochron Scepter as rules revision 2 holds it: the definition the reader
//! wrote before reader rules this file had not been regenerated through, until
//! the full run of 17.12.2026. Fixed in revision 3 (`COMPAT(rules_revision
//! 3)`). A verbatim copy of the definition from before the fix, so a record
//! from before it replays with the hashes it holds. Never edit.

use baylee_cards_dsl::prelude::*;

static IMPRINT1: Filter = Filter::And(&[Filter::HasType(TypeSet::INSTANT), Filter::CmcAtMost(2)]);

card!(
    index = index::ISOCHRON_SCEPTER,
    oracle_id = "ddd649f4-dbaf-48ec-8ff7-95581257772d",
    scryfall_id = "2aa24fe0-e275-4307-b26c-2a656068a451",
    coverage = Coverage::Implemented,
    faces = &[face!(
        name = "Isochron Scepter",
        mana_cost = mana!("{2}"),
        types = TypeSet::ARTIFACT,
    ),],
    abilities = &[
        triggered!(
            Trigger::ETB,
            &[Effect::MayDo {
                effects: &[Effect::ExileChosenFromHandWithSource(&IMPRINT1)]
            }]
        ),
        activated!(cost!("{2}", TapSelf), &[Effect::MayCopyCastLinkedExile]),
    ],
);
