//! Sandworm as rules revision 5 holds it: it searches without asking whether
//! to, and a search declined still counts as one. Fixed in revision 6
//! (`COMPAT(rules_revision 6)`). A verbatim copy of the definition from before
//! the fix, so a record from before it replays with the hashes it holds. Never
//! edit.

use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

static SEARCH1: Filter = Filter::And(&[Filter::LAND, Filter::HasSupertype(SupertypeSet::BASIC)]);

card!(
    index = index::SANDWORM,
    oracle_id = "e92185f8-579c-4645-9cb8-ef5deb9eebc8",
    scryfall_id = "a6e021da-2397-4ad3-a07b-65c701df531a",
    color_identity = ColorSet::from_slice(&[Color::Red]),
    keywords = KeywordSet::HASTE,
    coverage = Coverage::Generated,
    faces = &[face!(
        name = "Sandworm",
        mana_cost = mana!("{4}{R}"),
        types = TypeSet::CREATURE,
        subtypes = &[subtypes::creature::WORM],
        power = Some(5),
        toughness = Some(4),
    ),],
    abilities = &[triggered!(
        Trigger::ETB,
        &[
            Effect::destroy(TargetSpec::Object(&Filter::LAND)),
            Effect::SearchLibraryOf {
                library: PlayerRel::ControllerOfTarget,
                owner_searches: true,
                filter: &SEARCH1,
                mana_value: None,
                finds: &[Find::BATTLEFIELD_TAPPED],
                optional: true
            }
        ],
        targets = Some(TargetReq::one(TargetSpec::Object(&Filter::LAND)))
    ),],
);
