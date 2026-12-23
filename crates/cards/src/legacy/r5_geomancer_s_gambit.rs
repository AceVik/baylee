//! Geomancer's Gambit as rules revision 5 holds it: it searches without asking
//! whether to, and a search declined still counts as one. Fixed in revision 6
//! (`COMPAT(rules_revision 6)`). A verbatim copy of the definition from before
//! the fix, so a record from before it replays with the hashes it holds. Never
//! edit.

use baylee_cards_dsl::prelude::*;

static SEARCH1: Filter = Filter::And(&[Filter::LAND, Filter::HasSupertype(SupertypeSet::BASIC)]);

card!(
    index = index::GEOMANCER_S_GAMBIT,
    oracle_id = "33bb4aff-6476-4787-b3fe-028b1b1bd1bc",
    scryfall_id = "23b67031-76b8-4511-a6dc-433d9450496e",
    color_identity = ColorSet::from_slice(&[Color::Red]),
    coverage = Coverage::Generated,
    faces = &[face!(
        name = "Geomancer's Gambit",
        mana_cost = mana!("{2}{R}"),
        types = TypeSet::SORCERY,
    ),],
    abilities = &[spell!(
        &[
            Effect::destroy(TargetSpec::Object(&Filter::LAND)),
            Effect::SearchLibraryOf {
                library: PlayerRel::ControllerOfTarget,
                owner_searches: true,
                filter: &SEARCH1,
                mana_value: None,
                finds: &[Find::BATTLEFIELD],
                optional: true
            },
            Effect::draw(1)
        ],
        targets = Some(TargetReq::one(TargetSpec::Object(&Filter::LAND)))
    ),],
);
