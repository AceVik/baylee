//! The War Doctor — {2}{R}{W} — Legendary Creature — Time Lord Doctor
//! Oracle: Whenever one or more other permanents phase out and whenever one or more other cards are put into exile from anywhere, put a time counter on The War Doctor.
//! Oracle: Whenever The War Doctor attacks, it deals damage equal to the number of time counters on it to any target. If a creature dealt damage this way would die this turn, exile it instead.
//! Set: WHO #167 — Doctor Who | Scryfall ID: 7a51472c-b61f-4d31-8753-a9ec90d12889 | Oracle ID: d97553bf-6763-4a7b-8d82-1b438a22aa62
// IMPLEMENTED — written by hand from the Oracle text.

use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

static OTHER_CARDS: Filter = Filter::Not(&Filter::IsToken);

card!(
    index = index::THE_WAR_DOCTOR,
    oracle_id = "d97553bf-6763-4a7b-8d82-1b438a22aa62",
    scryfall_id = "7a51472c-b61f-4d31-8753-a9ec90d12889",
    color_identity = ColorSet::from_slice(&[Color::Red, Color::White]),
    commander = CommanderRule::Legendary,
    coverage = Coverage::Implemented,
    faces = &[face!(
        name = "The War Doctor",
        mana_cost = mana!("{2}{R}{W}"),
        types = TypeSet::CREATURE,
        supertypes = SupertypeSet::LEGENDARY,
        subtypes = &[subtypes::creature::TIME_LORD, subtypes::creature::DOCTOR],
        power = Some(3),
        toughness = Some(5),
    ),],
    abilities = &[
        triggered!(
            Trigger::AnyOf(&[
                Trigger::AtOnce {
                    what: AtOnce::PhaseOut,
                    filter: &Filter::Another
                },
                Trigger::ChangesZoneAll {
                    origin: None,
                    destination: Some(ZoneRef::Exile),
                    filter: &OTHER_CARDS,
                    exclude_self: true
                },
            ]),
            &[Effect::AddCounterSource {
                kind: CounterKind::Time,
                amount: Amount::Fixed(1)
            }]
        ),
        triggered!(
            Trigger::Attacks(&Filter::This),
            &[
                Effect::DealDamage {
                    amount: Amount::CountersOnSource(CounterKind::Time),
                    target: TargetSpec::AnyTarget
                },
                Effect::IfTargetMatches {
                    filter: &Filter::CREATURE,
                    then: &[Effect::ExileDamagedThisWayIfDies]
                },
            ],
            targets = Some(TargetReq::one(TargetSpec::AnyTarget))
        ),
    ],
);
