//! Sanctuary Wall — {1}{W} — Artifact Creature — Wall
//! Oracle: Defender
//! Oracle: {2}{W}, {T}: Tap target creature. You may put a stun counter on it. If you do, put a stun counter on this creature. (If a permanent with a stun counter would become untapped, remove one from it instead.)
//! Set: MKM #32 — Murders at Karlov Manor | Scryfall ID: 4a009ba2-c7b9-4cf6-bb90-9d6fd589e932 | Oracle ID: 83856c3a-652e-4afc-9dc0-0072324ac36f
// IMPLEMENTED — written by hand from the Oracle text.

use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

card!(
    index = index::SANCTUARY_WALL,
    oracle_id = "83856c3a-652e-4afc-9dc0-0072324ac36f",
    scryfall_id = "4a009ba2-c7b9-4cf6-bb90-9d6fd589e932",
    color_identity = ColorSet::from_slice(&[Color::White]),
    keywords = KeywordSet::DEFENDER,
    coverage = Coverage::Implemented,
    faces = &[face!(
        name = "Sanctuary Wall",
        mana_cost = mana!("{1}{W}"),
        types = TypeSet::ARTIFACT.union(TypeSet::CREATURE),
        subtypes = &[subtypes::creature::WALL],
        power = Some(0),
        toughness = Some(4),
    ),],
    abilities = &[activated!(
        cost!("{2}{W}", TapSelf),
        &[
            Effect::TapTarget,
            Effect::MayDo {
                effects: &[
                    Effect::AddCounter {
                        kind: CounterKind::Stun,
                        amount: Amount::Fixed(1)
                    },
                    Effect::AddCounterFilter {
                        filter: &Filter::This,
                        kind: CounterKind::Stun,
                        amount: Amount::Fixed(1)
                    }
                ]
            }
        ],
        target = Some(TargetSpec::Object(&Filter::CREATURE))
    ),],
);
