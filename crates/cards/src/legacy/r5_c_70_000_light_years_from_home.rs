//! 70,000 Light-Years from Home as rules revision 5 holds it: it searches
//! without asking whether to, and a search declined still counts as one. Fixed
//! in revision 6 (`COMPAT(rules_revision 6)`). A verbatim copy of the
//! definition from before the fix, so a record from before it replays with the
//! hashes it holds. Never edit.

use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

static TARGET1: Filter = Filter::Or(&[
    Filter::CREATURE,
    Filter::HasSubtype(subtypes::artifact::SPACECRAFT),
]);

static SEARCH2: Filter = Filter::And(&[Filter::LAND, Filter::HasSupertype(SupertypeSet::BASIC)]);

card!(
    index = index::C_70_000_LIGHT_YEARS_FROM_HOME,
    oracle_id = "9356aee1-3d2b-4d17-8863-663e1ddf56f3",
    scryfall_id = "02080f42-863a-471b-992b-67e35ef1b7b7",
    color_identity = ColorSet::from_slice(&[Color::White]),
    coverage = Coverage::Generated,
    faces = &[face!(
        name = "70,000 Light-Years from Home",
        mana_cost = mana!("{1}{W}"),
        types = TypeSet::SORCERY,
    ),],
    abilities = &[spell!(
        &[
            Effect::exile(TargetSpec::Object(&TARGET1)),
            Effect::SearchLibraryOf {
                library: PlayerRel::ControllerOfTarget,
                owner_searches: true,
                filter: &SEARCH2,
                mana_value: None,
                finds: &[Find::HAND],
                optional: true
            }
        ],
        targets = Some(TargetReq::one(TargetSpec::Object(&TARGET1)))
    ),],
);
