//! The Millennium Calendar — {1} — Legendary Artifact
//! Oracle: Whenever you untap one or more permanents during your untap step, put that many time counters on The Millennium Calendar.
//! Oracle: {2}, {T}: Double the number of time counters on The Millennium Calendar.
//! Oracle: When there are 1,000 or more time counters on The Millennium Calendar, sacrifice it and each opponent loses 1,000 life.
//! Set: LCI #257 — The Lost Caverns of Ixalan | Scryfall ID: deabba7f-05ef-41cf-ae3a-d950d051cf1e | Oracle ID: 1f250443-8d5e-46c9-920e-8e9373780e32
// IMPLEMENTED — written by hand from the Oracle text.

use baylee_cards_dsl::prelude::*;

card!(
    index = index::THE_MILLENNIUM_CALENDAR,
    oracle_id = "1f250443-8d5e-46c9-920e-8e9373780e32",
    scryfall_id = "deabba7f-05ef-41cf-ae3a-d950d051cf1e",
    coverage = Coverage::Implemented,
    faces = &[face!(
        name = "The Millennium Calendar",
        mana_cost = mana!("{1}"),
        types = TypeSet::ARTIFACT,
        supertypes = SupertypeSet::LEGENDARY,
    ),],
    abilities = &[
        triggered!(
            Trigger::AtOnce {
                what: AtOnce::UntappedInUntapStep(PlayerRel::You),
                filter: &Filter::Any
            },
            &[Effect::AddCounterSource {
                kind: CounterKind::Time,
                amount: Amount::EventAmount
            }]
        ),
        activated!(
            cost!("{2}", TapSelf),
            &[Effect::MultiplyCounters {
                subject: CounterSubject::Source,
                kind: Some(CounterKind::Time),
                factor: 2
            }]
        ),
        triggered!(
            Trigger::State(&Condition::AmountAtLeast(
                Amount::CountersOnSource(CounterKind::Time),
                1000
            )),
            &[
                Effect::SacrificeSelf,
                Effect::LoseLife {
                    amount: Amount::Fixed(1000),
                    target: PlayerRel::EachOpponent
                },
            ]
        ),
    ],
);
