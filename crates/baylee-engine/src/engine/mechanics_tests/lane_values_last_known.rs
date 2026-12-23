//! What a waiting ability still knows of its source once that has left
//! (`Filter::CmcEqualsCountersOnSource`, CR 113.7a, 608.2h).

use super::*;
use baylee_cards_dsl::{
    Amount, CounterKind, Filter, ReflexiveWhen, TargetReq, TargetSpec, ThisWay, TriggerRemember,
    activated,
};

const WELL: u32 = 99_990;
const TOOLS: u32 = 99_991;
const ONE: u32 = 99_992;
const TWO: u32 = 99_993;

const AN_ARTIFACT: TargetSpec = TargetSpec::Object(&Filter::HasType(TypeSet::ARTIFACT));
const AS_MANY_AS_COUNTERS: TargetSpec = TargetSpec::Object(&Filter::And(&[
    Filter::CREATURE,
    Filter::CmcEqualsCountersOnSource(CounterKind::Charge),
]));

/// "Put a charge counter on this. When you do, destroy target creature with
/// mana value equal to the number of charge counters on this."
static WELLS: &[AbilityDef] = &[activated!(
    Cost::FREE,
    &[
        Effect::AddCounter {
            kind: CounterKind::Charge,
            amount: Amount::Fixed(1),
        },
        Effect::ReflexiveTrigger {
            when: ReflexiveWhen::ThisWay(ThisWay::CountersPut(CounterKind::Charge)),
            once: true,
            condition: None,
            targets: Some(TargetReq::one(AS_MANY_AS_COUNTERS)),
            remember: TriggerRemember::None,
            effects: &[Effect::destroy(AS_MANY_AS_COUNTERS)],
        },
    ]
)];
const DESTROY: u32 = 0;
const BLINK: u32 = 1;
static TOOL: &[AbilityDef] = &[
    activated!(
        Cost::FREE,
        &[Effect::destroy(AN_ARTIFACT)],
        target = Some(AN_ARTIFACT)
    ),
    activated!(
        Cost::FREE,
        &[Effect::blink_to_owner(AN_ARTIFACT)],
        target = Some(AN_ARTIFACT)
    ),
];

fn choose(engine: &mut Bench, target: ObjectId) {
    engine
        .apply(
            me(),
            PlayerAction::ChooseTargets {
                objects: vec![target],
                players: vec![],
            },
        )
        .expect("a legal target");
}

/// Uses the Well, aims its trigger at `aim` and answers with `reply` on the
/// Well itself, if any. Whether the target is still there afterwards.
fn survives(revision: u16, seed: u64, aim: u32, reply: Option<u32>) -> bool {
    let none = KeywordSet::EMPTY;
    let mut engine = bench_at(
        revision,
        seed,
        vec![
            card(WELL, face("Well", "{0}", TypeSet::ARTIFACT), none, WELLS),
            card(
                TOOLS,
                face("Tools", "{0}", TypeSet::ENCHANTMENT),
                none,
                TOOL,
            ),
            card(ONE, creature_face("One", "{1}", 1, 1), none, &[]),
            card(TWO, creature_face("Two", "{2}", 2, 2), none, &[]),
        ],
        [Seat::with(&[WELL, TOOLS]), Seat::with(&[ONE, TWO])],
    );
    to_main(&mut engine, me());
    let well = the(&engine, ZoneLocation::Battlefield, WELL);
    let target = the(&engine, ZoneLocation::Battlefield, aim);
    activate(&mut engine, me(), well, 0);
    walk_until(&mut engine, |e| {
        matches!(e.pending(), Pending::ChooseTargets { .. })
    });
    let Pending::ChooseTargets { options, .. } = engine.pending() else {
        unreachable!("just waited for it");
    };
    assert_eq!(options, &[target], "one counter, so mana value 1");
    choose(&mut engine, target);
    if let Some(reply) = reply {
        let tools = the(&engine, ZoneLocation::Battlefield, TOOLS);
        activate(&mut engine, me(), tools, reply);
        choose(&mut engine, well);
    }
    settle(&mut engine, me());
    !objects(&engine, ZoneLocation::Battlefield, aim).is_empty()
}

/// The number of counters is the one the source had when it was last seen,
/// whether it is gone or has come back as another object.
#[test]
fn a_source_that_left_still_has_its_counters() {
    assert!(!survives(6, 1, ONE, None));
    for reply in [DESTROY, BLINK] {
        assert!(!survives(6, 2, ONE, Some(reply)), "reply {reply}");
        assert!(survives(5, 2, ONE, Some(reply)), "as older games went");
    }
}
