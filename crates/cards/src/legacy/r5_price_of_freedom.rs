//! Price of Freedom as rules revision 5 holds it: it searches without asking
//! whether to, and a search declined still counts as one. Fixed in revision 6
//! (`COMPAT(rules_revision 6)`). A verbatim copy of the definition from before
//! the fix, so a record from before it replays with the hashes it holds. Never
//! edit.

use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

static TARGET1: Filter = Filter::Or(&[
    Filter::And(&[Filter::ARTIFACT, Filter::ControlledByOpponent]),
    Filter::And(&[Filter::LAND, Filter::ControlledByOpponent]),
]);

static SEARCH2: Filter = Filter::And(&[Filter::LAND, Filter::HasSupertype(SupertypeSet::BASIC)]);

card!(
    index = index::PRICE_OF_FREEDOM,
    oracle_id = "5e6faa98-cf55-430d-87ce-8085f68aa20a",
    scryfall_id = "9fbe94e9-a71d-4a31-9210-c599abe08e3f",
    color_identity = ColorSet::from_slice(&[Color::Red]),
    coverage = Coverage::Generated,
    faces = &[face!(
        name = "Price of Freedom",
        mana_cost = mana!("{1}{R}"),
        types = TypeSet::SORCERY,
        subtypes = &[subtypes::spell::LESSON],
    ),],
    abilities = &[spell!(
        &[
            Effect::destroy(TargetSpec::Object(&TARGET1)),
            Effect::SearchLibraryOf {
                library: PlayerRel::ControllerOfTarget,
                owner_searches: true,
                filter: &SEARCH2,
                mana_value: None,
                finds: &[Find::BATTLEFIELD_TAPPED],
                optional: true
            },
            Effect::draw(1)
        ],
        targets = Some(TargetReq::one(TargetSpec::Object(&TARGET1)))
    ),],
);
