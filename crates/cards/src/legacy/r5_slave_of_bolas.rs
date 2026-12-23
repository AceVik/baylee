//! Slave of Bolas as rules revision 5 holds it: "sacrifice it" was done by
//! whoever controlled the permanent by then. Fixed in revision 6
//! (`COMPAT(rules_revision 6)`). A verbatim copy of the definition from before
//! the fix, so a record from before it replays with the hashes it holds. Never
//! edit.

use baylee_cards_dsl::prelude::*;

card!(
    index = index::SLAVE_OF_BOLAS,
    oracle_id = "07190a8b-2a59-45b3-9fbf-505161698a9c",
    scryfall_id = "b3947ce7-0a14-41d0-9b8f-ee6d62c460fa",
    color_identity = ColorSet::from_slice(&[Color::Black, Color::Red, Color::Blue]),
    coverage = Coverage::Generated,
    faces = &[face!(
        name = "Slave of Bolas",
        mana_cost = mana!("{3}{U/R}{B}"),
        types = TypeSet::SORCERY,
    ),],
    abilities = &[spell!(
        &[
            Effect::continuous(&Filter::This, Modifier::GainControl, Duration::Indefinitely),
            Effect::UntapTarget,
            Effect::PumpTarget {
                power: Amount::Fixed(0),
                toughness: Amount::Fixed(0),
                keywords: KeywordSet::HASTE,
                duration: Duration::UntilEndOfTurn
            },
            Effect::AtNextEndStep {
                effects: &[Effect::SacrificeEvent]
            }
        ],
        targets = Some(TargetReq::one(TargetSpec::Object(&Filter::CREATURE)))
    ),],
);
