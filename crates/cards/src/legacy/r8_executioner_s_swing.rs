//! Executioner's Swing as rules revision 8 holds it: The creature received
//! damage this turn instead of dealing it. Fixed in revision 9
//! (`COMPAT(rules_revision 9)`). A verbatim copy of the definition from before
//! the fix, so a record from before it replays with the hashes it holds. Never
//! edit.

use baylee_cards_dsl::prelude::*;

static TARGET1: Filter = Filter::And(&[Filter::CREATURE, Filter::DealtDamageThisTurn]);

card!(
    index = index::EXECUTIONER_S_SWING,
    oracle_id = "bd9ab645-d8ed-4cdd-8d8e-53383b5501ba",
    scryfall_id = "2122586d-9b23-47c2-8b00-e673aa0310f0",
    color_identity = ColorSet::from_slice(&[Color::Black, Color::White]),
    coverage = Coverage::Generated,
    faces = &[face!(
        name = "Executioner's Swing",
        mana_cost = mana!("{W}{B}"),
        types = TypeSet::INSTANT,
    ),],
    abilities = &[spell!(
        &[Effect::PumpTarget {
            power: Amount::NegXFixed(5),
            toughness: Amount::NegXFixed(5),
            keywords: KeywordSet::EMPTY,
            duration: Duration::UntilEndOfTurn
        }],
        targets = Some(TargetReq::one(TargetSpec::Object(&TARGET1)))
    ),],
);
