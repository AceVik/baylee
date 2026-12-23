//! Assassin's Trophy as rules revision 5 holds it: it searches without asking
//! whether to, and a search declined still counts as one. Fixed in revision 6
//! (`COMPAT(rules_revision 6)`). A verbatim copy of the definition from before
//! the fix, so a record from before it replays with the hashes it holds. Never
//! edit.

use baylee_cards_dsl::prelude::*;

card!(
    index = index::ASSASSIN_S_TROPHY,
    oracle_id = "ac10d218-f9a6-4058-9cda-a15ca1b0b7b5",
    scryfall_id = "aaf258fc-3ba4-4b83-bdbf-10a07e0b6c03",
    color_identity = ColorSet::from_slice(&[Color::Black, Color::Green]),
    faces = &[face!(
        name = "Assassin's Trophy",
        mana_cost = mana!("{B}{G}"),
        types = TypeSet::INSTANT,
    ),],
    coverage = Coverage::Implemented,
    abilities = &[spell!(
        &[
            Effect::destroy(TargetSpec::Object(&Filter::ControlledByOpponent)),
            Effect::SearchLibraryOf {
                library: PlayerRel::ControllerOfTarget,
                owner_searches: true,
                filter: &Filter::BASIC_LAND,
                mana_value: None,
                finds: &[Find::BATTLEFIELD],
                optional: true,
            },
        ],
        targets = Some(TargetReq::one(TargetSpec::Object(
            &Filter::ControlledByOpponent
        )))
    )],
);
