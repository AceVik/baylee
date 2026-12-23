//! Reptilian Recruiter — {3}{R}{R} — Creature — Lizard Warrior
//! Oracle: Trample
//! Oracle: When this creature enters, choose target creature. If that creature's power is 2 or less or if you control another Lizard, gain control of that creature until end of turn, untap it, and it gains haste until end of turn.
//! Set: BLB #149 — Bloomburrow | Scryfall ID: 81dec453-c9d7-42cb-980a-c82f82bede76 | Oracle ID: a12a66b5-ea4a-4a58-b0f0-13152598b7e6
// IMPLEMENTED — written by hand from the Oracle text.

use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

static ANOTHER_LIZARD: Filter = Filter::And(&[
    Filter::HasSubtype(subtypes::creature::LIZARD),
    Filter::Another,
    Filter::ControlledByYou,
]);

card!(
    index = index::REPTILIAN_RECRUITER,
    oracle_id = "a12a66b5-ea4a-4a58-b0f0-13152598b7e6",
    scryfall_id = "81dec453-c9d7-42cb-980a-c82f82bede76",
    color_identity = ColorSet::from_slice(&[Color::Red]),
    keywords = KeywordSet::TRAMPLE,
    coverage = Coverage::Implemented,
    faces = &[face!(
        name = "Reptilian Recruiter",
        mana_cost = mana!("{3}{R}{R}"),
        types = TypeSet::CREATURE,
        subtypes = &[subtypes::creature::LIZARD, subtypes::creature::WARRIOR],
        power = Some(4),
        toughness = Some(2),
    ),],
    abilities = &[triggered!(
        Trigger::ETB,
        &[Effect::IfCondition {
            condition: Condition::Any(&[
                Condition::ObjectMatches {
                    what: &TargetSpec::Object(&Filter::Any),
                    filter: &Filter::PowerAtMost(2)
                },
                Condition::ControlCount(&ANOTHER_LIZARD, 1)
            ]),
            then: &[
                Effect::continuous(
                    &Filter::This,
                    Modifier::GainControl,
                    Duration::UntilEndOfTurn
                ),
                Effect::UntapTarget,
                Effect::PumpTarget {
                    power: Amount::Fixed(0),
                    toughness: Amount::Fixed(0),
                    keywords: KeywordSet::HASTE,
                    duration: Duration::UntilEndOfTurn
                }
            ],
            otherwise: &[]
        }],
        targets = Some(TargetReq::one(TargetSpec::Object(&Filter::CREATURE)))
    ),],
);
