//! Sworn Defender as rules revision 2 holds it: the definition the reader wrote
//! before reader rules this file had not been regenerated through, until the
//! full run of 17.12.2026. Fixed in revision 3 (`COMPAT(rules_revision 3)`). A
//! verbatim copy of the definition from before the fix, so a record from before
//! it replays with the hashes it holds. Never edit.

use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

static TARGET1: Filter = Filter::Or(&[
    Filter::And(&[Filter::CREATURE, Filter::BlockedBySource]),
    Filter::And(&[Filter::CREATURE, Filter::BlockingSource]),
]);

card!(
    index = index::SWORN_DEFENDER,
    oracle_id = "02197d14-8d9f-4b1f-9ee0-ce8ef690843c",
    scryfall_id = "328e6ceb-30f7-415e-93b4-7075af0fed89",
    color_identity = ColorSet::from_slice(&[Color::White]),
    coverage = Coverage::Generated,
    faces = &[face!(
        name = "Sworn Defender",
        mana_cost = mana!("{2}{W}{W}"),
        types = TypeSet::CREATURE,
        subtypes = &[subtypes::creature::HUMAN, subtypes::creature::KNIGHT],
        power = Some(1),
        toughness = Some(3),
    ),],
    abilities = &[activated!(
        cost!("{1}"),
        &[
            Effect::PumpTarget {
                power: Amount::Fixed(0),
                toughness: Amount::Fixed(0),
                keywords: KeywordSet::EMPTY,
                duration: Duration::UntilEndOfTurn
            },
            Effect::SetDynamicPT {
                subject: TargetSpec::ThisObject,
                power: Some(Amount::TargetToughness),
                toughness: Some(Amount::TargetPower),
                power_offset: -1,
                toughness_offset: 1,
                duration: Duration::UntilEndOfTurn
            }
        ],
        target = Some(TargetSpec::Object(&TARGET1))
    ),],
);
