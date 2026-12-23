//! Abeyance as rules revision 5 holds it: played in part, with a printed
//! sentence missing. Fixed in revision 6 (`COMPAT(rules_revision 6)`). A
//! verbatim copy of the definition from before the fix, so a record from before
//! it replays with the hashes it holds. Never edit.

use baylee_cards_dsl::prelude::*;

card!(
    index = index::ABEYANCE,
    oracle_id = "6300de53-6e71-4f0e-87e1-b0acd25c59a8",
    scryfall_id = "125a355d-bfcf-4125-aa6c-35e7dea6f63e",
    color_identity = ColorSet::from_slice(&[Color::White]),
    coverage = Coverage::Partial(
        "targets a player and draws a card; preventing that player from casting instant or sorcery spells or activating non-mana abilities until end of turn is not yet modeled",
    ),
    faces = &[face!(
        name = "Abeyance",
        mana_cost = mana!("{1}{W}"),
        types = TypeSet::INSTANT,
    ),],
    abilities = &[spell!(
        &[Effect::draw(1)],
        targets = Some(TargetReq::one(TargetSpec::AnyPlayer)),
    )],
);
