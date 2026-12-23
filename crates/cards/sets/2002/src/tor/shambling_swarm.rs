//! Shambling Swarm — {1}{B}{B}{B} — Creature — Horror
//! Oracle: When this creature dies, distribute three -1/-1 counters among one, two, or three target creatures. For each -1/-1 counter you put on a creature this way, remove a -1/-1 counter from that creature at the beginning of the next end step.
//! Set: TOR #82 — Torment | Scryfall ID: b5b93715-985f-4719-a3c3-044c2a150e96 | Oracle ID: 7807122e-917f-4a79-876e-d1c10f7a38ed
// IMPLEMENTED — written by hand from the Oracle text.

use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

static TAKE_THEM_BACK: Effect = Effect::RemoveCounters {
    subject: RemoveCounterSubject::Filter(&Filter::Reference),
    kind: Some(CounterKind::M1M1),
    count: RemoveCounterCount::Exact(Amount::Fixed(1)),
};

card!(
    index = index::SHAMBLING_SWARM,
    oracle_id = "7807122e-917f-4a79-876e-d1c10f7a38ed",
    scryfall_id = "b5b93715-985f-4719-a3c3-044c2a150e96",
    color_identity = ColorSet::from_slice(&[Color::Black]),
    coverage = Coverage::Implemented,
    faces = &[face!(
        name = "Shambling Swarm",
        mana_cost = mana!("{1}{B}{B}{B}"),
        types = TypeSet::CREATURE,
        subtypes = &[subtypes::creature::HORROR],
        power = Some(3),
        toughness = Some(3),
    ),],
    abilities = &[triggered!(
        Trigger::Dies(&Filter::This),
        &[
            Effect::PutCountersDivided {
                kind: CounterKind::M1M1,
                amount: Amount::Fixed(3)
            },
            Effect::RegisterDelayedTrigger {
                when: DelayedTriggerWhen::AtStep {
                    step: DelayedStep::EndStep,
                    whose: None,
                    this_turn_only: false,
                    recurring: false
                },
                condition: None,
                targets: None,
                remember: TriggerRemember::EachCounterPut(CounterKind::M1M1),
                effects: &[Effect::ForEachRemembered {
                    filter: &Filter::Any,
                    effects: &[TAKE_THEM_BACK]
                }]
            },
        ],
        targets = Some(TargetReq {
            min: 1,
            ..TargetReq::up_to(TargetSpec::Object(&Filter::CREATURE), 3)
        })
    )],
);
