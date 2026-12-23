//! Thunderous Velocipede — {1}{G}{G} — Artifact — Vehicle
//! Oracle: Trample
//! Oracle: Each other Vehicle and creature you control enters with an additional +1/+1 counter on it if its mana value is 4 or less. Otherwise, it enters with three additional +1/+1 counters on it.
//! Oracle: Crew 3
//! Set: DFT #183 — Aetherdrift | Scryfall ID: 98a79557-8ed6-4d9a-b4e1-cece05664984 | Oracle ID: 899007b5-6a07-4491-9104-bb537106b07d
// IMPLEMENTED — written by hand from the Oracle text.

use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

const VEHICLE_OR_CREATURE: Filter = Filter::Or(&[
    Filter::HasSubtype(subtypes::artifact::VEHICLE),
    Filter::CREATURE,
]);

static OTHER_CHEAP: Filter = Filter::And(&[
    VEHICLE_OR_CREATURE,
    Filter::Another,
    Filter::ControlledByYou,
    Filter::CmcAtMost(4),
]);

static OTHER_DEAR: Filter = Filter::And(&[
    VEHICLE_OR_CREATURE,
    Filter::Another,
    Filter::ControlledByYou,
    Filter::Not(&Filter::CmcAtMost(4)),
]);

card!(
    index = index::THUNDEROUS_VELOCIPEDE,
    oracle_id = "899007b5-6a07-4491-9104-bb537106b07d",
    scryfall_id = "98a79557-8ed6-4d9a-b4e1-cece05664984",
    color_identity = ColorSet::from_slice(&[Color::Green]),
    keywords = KeywordSet::TRAMPLE,
    coverage = Coverage::Implemented,
    faces = &[face!(
        name = "Thunderous Velocipede",
        mana_cost = mana!("{1}{G}{G}"),
        types = TypeSet::ARTIFACT,
        subtypes = &[subtypes::artifact::VEHICLE],
        power = Some(5),
        toughness = Some(5),
    ),],
    abilities = &[
        static_ability!(
            OTHER_CHEAP,
            Modifier::AdditionalCounterOnEntryByCount {
                kind: CounterKind::P1P1,
                count: PtCount::Fixed(1)
            }
        ),
        static_ability!(
            OTHER_DEAR,
            Modifier::AdditionalCounterOnEntryByCount {
                kind: CounterKind::P1P1,
                count: PtCount::Fixed(3)
            }
        ),
        crew!(3),
    ],
);
