//! Fatal Frenzy as rules revision 5 holds it: "sacrifice it" was done by
//! whoever controlled the permanent by then. Fixed in revision 6
//! (`COMPAT(rules_revision 6)`). A verbatim copy of the definition from before
//! the fix, so a record from before it replays with the hashes it holds. Never
//! edit.

use baylee_cards_dsl::prelude::*;

card!(
    index = index::FATAL_FRENZY,
    oracle_id = "332ccaac-e3f2-4c49-824b-ebbef8a81447",
    scryfall_id = "4e2fe87d-e886-4e30-8ff2-3886199f0461",
    color_identity = ColorSet::from_slice(&[Color::Red]),
    coverage = Coverage::Implemented,
    faces = &[face!(
        name = "Fatal Frenzy",
        mana_cost = mana!("{2}{R}"),
        types = TypeSet::INSTANT,
    ),],
    abilities = &[spell!(
        &[
            Effect::PumpTarget {
                power: Amount::TargetPower,
                toughness: Amount::Fixed(0),
                keywords: KeywordSet::TRAMPLE,
                duration: Duration::UntilEndOfTurn
            },
            Effect::AtNextEndStep {
                effects: &[Effect::SacrificeEvent]
            }
        ],
        targets = Some(TargetReq::one(TargetSpec::Object(&Filter::YOUR_CREATURE)))
    ),],
);
