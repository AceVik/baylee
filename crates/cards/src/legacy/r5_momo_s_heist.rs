//! Momo's Heist as rules revision 5 holds it: "sacrifice it" was done by
//! whoever controlled the permanent by then. Fixed in revision 6
//! (`COMPAT(rules_revision 6)`). A verbatim copy of the definition from before
//! the fix, so a record from before it replays with the hashes it holds. Never
//! edit.

use baylee_cards_dsl::prelude::*;

card!(
    index = index::MOMO_S_HEIST,
    oracle_id = "b8f05217-1f61-4d6d-be17-7fb15f1d1e32",
    scryfall_id = "bfc80abe-c36e-4a96-82d5-4d4c1a793ae4",
    color_identity = ColorSet::from_slice(&[Color::Red]),
    coverage = Coverage::Generated,
    faces = &[face!(
        name = "Momo's Heist",
        mana_cost = mana!("{2}{R}"),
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
                duration: Duration::Indefinitely
            },
            Effect::AtNextEndStep {
                effects: &[Effect::SacrificeEvent]
            }
        ],
        targets = Some(TargetReq::one(TargetSpec::Object(&Filter::ARTIFACT)))
    ),],
);
