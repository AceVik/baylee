//! What a waiting ability still knows of its source once that has left
//! (`Filter::CmcEqualsCountersOnSource`, comparisons with a number of the
//! source, CR 113.7a, 608.2h), and what a card in a graveyard is asked that
//! was a permanent before (CR 400.7).

use super::*;
use baylee_cards_dsl::{
    Amount, Condition, CounterKind, Duration, Filter, Modifier, PlayerRel, ReflexiveWhen,
    TargetReq, TargetSpec, ThisWay, TriggerRemember, activated,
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

const AS_MANY_BY_AMOUNT: TargetSpec = TargetSpec::Object(&Filter::And(&[
    Filter::CREATURE,
    Filter::CmcEqualsAmount(&Amount::CountersOnSource(CounterKind::Charge)),
]));

/// "Put a charge counter on this. When you do, destroy target creature with
/// mana value equal to the number of charge counters on this."
const fn well(req: TargetReq, effects: &'static [Effect]) -> Effect {
    Effect::ReflexiveTrigger {
        when: ReflexiveWhen::ThisWay(ThisWay::CountersPut(CounterKind::Charge)),
        once: true,
        condition: None,
        targets: Some(req),
        remember: TriggerRemember::None,
        effects,
    }
}
const A_COUNTER: Effect = Effect::AddCounter {
    kind: CounterKind::Charge,
    amount: Amount::Fixed(1),
};
static WELLS: &[AbilityDef] = &[
    activated!(
        Cost::FREE,
        &[
            A_COUNTER,
            well(
                TargetReq::one(AS_MANY_AS_COUNTERS),
                &[Effect::destroy(AS_MANY_AS_COUNTERS)]
            ),
        ]
    ),
    activated!(
        Cost::FREE,
        &[
            A_COUNTER,
            well(
                TargetReq::one(AS_MANY_BY_AMOUNT),
                &[Effect::destroy(AS_MANY_BY_AMOUNT)]
            ),
        ]
    ),
];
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

/// Uses the Well's ability `asks`, aims its trigger at `aim` and answers with
/// `reply` on the Well itself, if any. Whether the target is still there
/// afterwards.
fn survives(revision: u16, asks: u32, aim: u32, reply: Option<u32>) -> bool {
    let none = KeywordSet::EMPTY;
    let mut engine = bench_at(
        revision,
        u64::from(asks) + 1,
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
    activate(&mut engine, me(), well, asks);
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
    for asks in [0, 1] {
        assert!(!survives(6, asks, ONE, None));
        assert!(!survives(5, asks, ONE, None));
        for reply in [DESTROY, BLINK] {
            assert!(
                !survives(6, asks, ONE, Some(reply)),
                "ability {asks}, reply {reply}"
            );
            assert!(
                survives(5, asks, ONE, Some(reply)),
                "as older games went: ability {asks}, reply {reply}"
            );
        }
    }
}

const IDOL: u32 = 99_988;
const EATER: u32 = 99_989;
const A_BURIED_CARD: TargetSpec = TargetSpec::CardInGraveyard(&Filter::Any, PlayerRel::You);
const IF_IT_WAS_A_CREATURE_CARD: Effect = Effect::IfCondition {
    condition: Condition::ObjectMatches {
        what: &TargetSpec::Object(&Filter::Any),
        filter: &Filter::CREATURE,
    },
    then: &[Effect::gain_life(3)],
    otherwise: &[],
};

/// "This artifact becomes a 1/1 creature until end of turn."
static IDOLS: &[AbilityDef] = &[activated!(
    Cost::FREE,
    &[
        Effect::continuous(
            &Filter::This,
            Modifier::AddType(TypeSet::CREATURE),
            Duration::UntilEndOfTurn
        ),
        Effect::continuous(
            &Filter::This,
            Modifier::SetPT(1, 1),
            Duration::UntilEndOfTurn
        ),
    ]
)];
/// "Exile target card from your graveyard. If it was a creature card, you gain
/// 3 life", and the same without the exile.
static EATERS: &[AbilityDef] = &[
    activated!(
        Cost::FREE,
        &[Effect::exile(A_BURIED_CARD), IF_IT_WAS_A_CREATURE_CARD],
        target = Some(A_BURIED_CARD)
    ),
    activated!(
        Cost::FREE,
        &[IF_IT_WAS_A_CREATURE_CARD],
        target = Some(A_BURIED_CARD)
    ),
];

/// A card in a graveyard is a creature card by what is printed on it, whatever
/// the permanent it had been was.
#[test]
fn a_card_in_a_graveyard_is_not_the_permanent_it_was() {
    let none = KeywordSet::EMPTY;
    let gained = |revision: u16, eats: u32, animate: bool| {
        let mut engine = bench_at(
            revision,
            3,
            vec![
                card(IDOL, face("Idol", "{0}", TypeSet::ARTIFACT), none, IDOLS),
                card(
                    EATER,
                    face("Eater", "{0}", TypeSet::ENCHANTMENT),
                    none,
                    EATERS,
                ),
                card(
                    TOOLS,
                    face("Tools", "{0}", TypeSet::ENCHANTMENT),
                    none,
                    TOOL,
                ),
            ],
            [Seat::with(&[IDOL, EATER, TOOLS]), Seat::with(&[])],
        );
        to_main(&mut engine, me());
        let before = life(&engine, me());
        let idol = the(&engine, ZoneLocation::Battlefield, IDOL);
        if animate {
            activate(&mut engine, me(), idol, 0);
            settle(&mut engine, me());
        }
        let tools = the(&engine, ZoneLocation::Battlefield, TOOLS);
        activate(&mut engine, me(), tools, DESTROY);
        choose(&mut engine, idol);
        settle(&mut engine, me());
        let idol = the(&engine, ZoneLocation::Graveyard(me()), IDOL);
        let eater = the(&engine, ZoneLocation::Battlefield, EATER);
        activate(&mut engine, me(), eater, eats);
        choose(&mut engine, idol);
        settle(&mut engine, me());
        life(&engine, me()) - before
    };
    for eats in [0, 1] {
        assert_eq!(gained(6, eats, true), 0, "an artifact card, ability {eats}");
        assert_eq!(gained(6, eats, false), 0, "ability {eats}");
    }
    // Older games asked the permanent, but for a card the same ability had
    // moved on: that one was another object to them too.
    assert_eq!(gained(5, 0, true), 0, "exiled first");
    assert_eq!(gained(5, 1, true), 3, "as older games went");
}
