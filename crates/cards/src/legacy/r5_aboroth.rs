//! Aboroth as rules revision 5 holds it: only in part. Fixed in revision 6
//! (`COMPAT(rules_revision 6)`). A verbatim copy of the definition from before
//! the fix, so a record from before it replays with the hashes it holds. Never
//! edit.

use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

card!(
    index = index::ABOROTH,
    oracle_id = "28f70f86-19a9-4811-bc10-423a05842d39",
    scryfall_id = "8c72ac67-e4fb-49a1-b1e5-cd2e414bec28",
    color_identity = ColorSet::from_slice(&[Color::Green]),
    coverage = Coverage::Partial(
        "puts an age counter on itself at the beginning of your upkeep and puts a -1/-1 counter on itself for each age counter; optionally declining the cumulative upkeep payment to sacrifice this creature instead is not yet modeled",
    ),
    faces = &[face!(
        name = "Aboroth",
        mana_cost = mana!("{4}{G}{G}"),
        types = TypeSet::CREATURE,
        subtypes = &[subtypes::creature::ELEMENTAL],
        power = Some(9),
        toughness = Some(9),
    ),],
    abilities = &[triggered!(
        Trigger::StepBegin {
            step: StepKind::Upkeep,
            whose: PlayerRel::You,
        },
        &[
            Effect::AddCounter {
                kind: counters::AGE,
                amount: Amount::Fixed(1),
            },
            Effect::AddCounter {
                kind: CounterKind::M1M1,
                amount: Amount::CountersOnSource(counters::AGE),
            },
        ],
        condition = Some(Condition::SourceMatches(&Filter::InZone(
            ZoneRef::Battlefield
        ))),
    )],
);
