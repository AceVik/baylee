//! Soulshriek as rules revision 5 holds it: "sacrifice it" was done by whoever
//! controlled the permanent by then. Fixed in revision 6
//! (`COMPAT(rules_revision 6)`). A verbatim copy of the definition from before
//! the fix, so a record from before it replays with the hashes it holds. Never
//! edit.

use baylee_cards_dsl::prelude::*;

card!(
    index = index::SOULSHRIEK,
    oracle_id = "77ae796e-fc56-47b9-b8a0-97e24fbd60f7",
    scryfall_id = "5c3bf717-2b88-4704-a7e9-f62dbb3d3d3d",
    color_identity = ColorSet::from_slice(&[Color::Black]),
    coverage = Coverage::Implemented,
    faces = &[face!(
        name = "Soulshriek",
        mana_cost = mana!("{B}"),
        types = TypeSet::INSTANT,
    ),],
    abilities = &[spell!(
        &[
            Effect::PumpTarget {
                power: Amount::CountOf {
                    filter: &Filter::CREATURE,
                    zone: ZoneSel::GraveyardYou,
                },
                toughness: Amount::Fixed(0),
                keywords: KeywordSet::EMPTY,
                duration: Duration::UntilEndOfTurn,
            },
            Effect::AtNextEndStep {
                effects: &[Effect::SacrificeEvent],
            },
        ],
        targets = Some(TargetReq::one(TargetSpec::Object(&Filter::YOUR_CREATURE))),
    )],
);
