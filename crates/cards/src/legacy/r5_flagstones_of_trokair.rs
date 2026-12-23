//! Flagstones of Trokair as rules revision 5 holds it: it searches without
//! asking whether to, and a search declined still counts as one. Fixed in
//! revision 6 (`COMPAT(rules_revision 6)`). A verbatim copy of the definition
//! from before the fix, so a record from before it replays with the hashes it
//! holds. Never edit.

use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes::land;

static PLAINS: Filter = Filter::HasSubtype(land::PLAINS);

card!(
    index = index::FLAGSTONES_OF_TROKAIR,
    oracle_id = "f73979bb-91a5-4388-b70b-0cd7a4e14291",
    scryfall_id = "a0acea27-88de-4d27-8da2-8f82439526a1",
    color_identity = ColorSet::from_slice(&[Color::White]),
    coverage = Coverage::Implemented,
    faces = &[face!(
        name = "Flagstones of Trokair",
        types = TypeSet::LAND,
        supertypes = SupertypeSet::LEGENDARY,
    ),],
    abilities = &[
        mana_ability!(&[Effect::mana(ManaColor::White, 1)]),
        triggered!(
            Trigger::Dies(&Filter::This),
            &[Effect::SearchLibrary {
                filter: &PLAINS,
                finds: &[Find::BATTLEFIELD_TAPPED],
                optional: true,
            }],
        ),
    ],
);
