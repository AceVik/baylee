//! Hex Parasite — {1} — Artifact Creature — Phyrexian Insect
//! Oracle: {X}{B/P}: Remove up to X counters from target permanent. For each counter removed this way, this creature gets +1/+0 until end of turn. ({B/P} can be paid with either {B} or 2 life.)
//! Set: NPH #137 — New Phyrexia | Scryfall ID: 43502078-5349-4e29-8e7d-277654a9a71e | Oracle ID: c180f21b-f553-4839-80c7-a3ce2fae9b5a
// IMPLEMENTED — written by hand from the Oracle text.

use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

card!(
    index = index::HEX_PARASITE,
    oracle_id = "c180f21b-f553-4839-80c7-a3ce2fae9b5a",
    scryfall_id = "43502078-5349-4e29-8e7d-277654a9a71e",
    color_identity = ColorSet::from_slice(&[Color::Black]),
    coverage = Coverage::Implemented,
    faces = &[face!(
        name = "Hex Parasite",
        mana_cost = mana!("{1}"),
        types = TypeSet::ARTIFACT.union(TypeSet::CREATURE),
        subtypes = &[subtypes::creature::PHYREXIAN, subtypes::creature::INSECT],
        power = Some(1),
        toughness = Some(1),
    ),],
    abilities = &[activated!(
        cost!("{X}{B/P}"),
        &[
            Effect::RemoveCounters {
                subject: RemoveCounterSubject::Targets,
                kind: None,
                count: RemoveCounterCount::UpTo(Amount::X)
            },
            Effect::PumpFilter {
                filter: &Filter::This,
                controlled_by: None,
                power: Amount::ThisWay(ThisWay::CountersRemovedAny),
                toughness: Amount::Fixed(0),
                keywords: KeywordSet::EMPTY,
                duration: Duration::UntilEndOfTurn
            }
        ],
        targets = Some(TargetReq::one(TargetSpec::Object(&Filter::Any)))
    ),],
);
