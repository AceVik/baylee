//! Dueling Coach as rules revision 7 holds it: its target had to be the
//! player's own, though the card does not say whose. Fixed in revision 8
//! (`COMPAT(rules_revision 8)`). A verbatim copy of the definition from before
//! the fix, so a record from before it replays with the hashes it holds. Never
//! edit.

use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

static COUNTERS1: Filter = Filter::And(&[
    Filter::CREATURE,
    Filter::ControlledByYou,
    Filter::CountersAtLeast(CounterKind::P1P1, 1),
]);

card!(
    index = index::DUELING_COACH,
    oracle_id = "aae4dd38-3b35-4c92-a0d4-5d37cfd93df8",
    scryfall_id = "45b3dbb0-0d68-4351-bfc9-a09c50454bf7",
    color_identity = ColorSet::from_slice(&[Color::White]),
    coverage = Coverage::Generated,
    faces = &[face!(
        name = "Dueling Coach",
        mana_cost = mana!("{3}{W}"),
        types = TypeSet::CREATURE,
        subtypes = &[subtypes::creature::HUMAN, subtypes::creature::MONK],
        power = Some(2),
        toughness = Some(2),
    ),],
    abilities = &[
        triggered!(
            Trigger::ETB,
            &[Effect::AddCounter {
                kind: CounterKind::P1P1,
                amount: Amount::Fixed(1)
            }],
            targets = Some(TargetReq::one(TargetSpec::Object(&Filter::YOUR_CREATURE)))
        ),
        activated!(
            cost!("{4}{W}", TapSelf),
            &[Effect::AddCounterFilter {
                filter: &COUNTERS1,
                kind: CounterKind::P1P1,
                amount: Amount::Fixed(1)
            }]
        ),
    ],
);
