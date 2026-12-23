//! White Orchid Phantom as rules revision 5 holds it: it searches without
//! asking whether to, and a search declined still counts as one. Fixed in
//! revision 6 (`COMPAT(rules_revision 6)`). A verbatim copy of the definition
//! from before the fix, so a record from before it replays with the hashes it
//! holds. Never edit.

use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

static SEARCH1: Filter = Filter::And(&[Filter::LAND, Filter::HasSupertype(SupertypeSet::BASIC)]);

card!(
    index = index::WHITE_ORCHID_PHANTOM,
    oracle_id = "6edd2a36-3d65-4bf9-bd82-b6d03a7e8fea",
    scryfall_id = "e6cebc57-d7b0-4e86-bc9e-ebb1de58f932",
    color_identity = ColorSet::from_slice(&[Color::White]),
    keywords = KeywordSet::FLYING.union(KeywordSet::FIRST_STRIKE),
    coverage = Coverage::Generated,
    faces = &[face!(
        name = "White Orchid Phantom",
        mana_cost = mana!("{W}{W}"),
        types = TypeSet::CREATURE,
        subtypes = &[subtypes::creature::SPIRIT, subtypes::creature::KNIGHT],
        power = Some(2),
        toughness = Some(2),
    ),],
    abilities = &[triggered!(
        Trigger::ETB,
        &[
            Effect::destroy(TargetSpec::Object(&Filter::NONBASIC_LAND)),
            Effect::SearchLibraryOf {
                library: PlayerRel::ControllerOfTarget,
                owner_searches: true,
                filter: &SEARCH1,
                mana_value: None,
                finds: &[Find::BATTLEFIELD_TAPPED],
                optional: false
            }
        ],
        targets = Some(TargetReq::up_to_one(TargetSpec::Object(
            &Filter::NONBASIC_LAND
        )))
    ),],
);
