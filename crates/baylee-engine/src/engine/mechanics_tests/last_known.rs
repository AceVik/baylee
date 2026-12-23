//! What a permanent was as it left the battlefield, asked after it is gone
//! (`eval::last_known`, CR 603.10a, 608.2h).

use super::*;
use baylee_cards_dsl::{
    Amount, Condition, CounterKind, Filter, ReflexiveWhen, TargetSpec, Trigger, TriggerRemember,
    triggered,
};
use baylee_core::generated::subtypes::{artifact::EQUIPMENT, enchantment::AURA};

const WATCHER: u32 = 99_810;
const BEAR: u32 = 99_811;
const SWORD: u32 = 99_812;
const CURSE: u32 = 99_813;
const TOOL: u32 = 99_814;
const WELL: u32 = 99_815;

static GAIN_ONE: &[Effect] = &[Effect::GainLife {
    amount: Amount::Fixed(1),
}];
static GAIN_TEN: &[Effect] = &[Effect::GainLife {
    amount: Amount::Fixed(10),
}];
/// "Whenever an equipped creature dies, gain 1. Whenever an enchanted
/// creature dies, gain 10."
static WATCHES: &[AbilityDef] = &[
    triggered!(
        Trigger::Dies(&Filter::And(&[Filter::CREATURE, Filter::Equipped])),
        GAIN_ONE
    ),
    triggered!(
        Trigger::Dies(&Filter::And(&[Filter::CREATURE, Filter::Enchanted])),
        GAIN_TEN
    ),
];
const DESTROY: u32 = 0;
const SWEEP: u32 = 1;
static TOOLS: &[AbilityDef] = &[
    free(
        &[Effect::Destroy {
            target: TargetSpec::Object(&Filter::Any),
            no_regen: false,
        }],
        Some(TargetReq::one(TargetSpec::Object(&Filter::Any))),
    ),
    free(
        &[Effect::DestroyAll {
            filter: &Filter::Or(&[Filter::CREATURE, Filter::HasSubtype(EQUIPMENT)]),
            no_regen: false,
        }],
        None,
    ),
];
/// "{0}: Put a charge counter on this. When you do, if it has a charge
/// counter on it, gain 1" and "... destroy target creature with mana value
/// equal to the number of charge counters on this."
static WELLS: &[AbilityDef] = &[
    free(
        &[
            Effect::AddCounter {
                kind: CounterKind::Charge,
                amount: Amount::Fixed(1),
            },
            Effect::ReflexiveTrigger {
                when: ReflexiveWhen::Always,
                once: true,
                condition: Some(&Condition::SourceMatches(&Filter::HasCounters(Some(
                    CounterKind::Charge,
                )))),
                targets: None,
                remember: TriggerRemember::None,
                effects: GAIN_ONE,
            },
        ],
        None,
    ),
    free(
        &[
            Effect::AddCounter {
                kind: CounterKind::Charge,
                amount: Amount::Fixed(2),
            },
            Effect::ReflexiveTrigger {
                when: ReflexiveWhen::Always,
                once: true,
                condition: None,
                targets: Some(TargetReq::one(TargetSpec::Object(&BY_COUNTERS))),
                remember: TriggerRemember::None,
                effects: &[Effect::Destroy {
                    target: TargetSpec::Object(&BY_COUNTERS),
                    no_regen: false,
                }],
            },
        ],
        None,
    ),
];
static BY_COUNTERS: Filter = Filter::And(&[
    Filter::CREATURE,
    Filter::CmcEqualsCountersOnSource(CounterKind::Charge),
]);

/// The table; the Bear wears what `worn` names.
fn board(revision: u16, worn: &[u32]) -> Bench {
    let thing = |index, name, subtypes, types, abilities| {
        card(
            index,
            FaceDef {
                subtypes,
                ..face(name, "{0}", types)
            },
            KeywordSet::EMPTY,
            abilities,
        )
    };
    let artifact = TypeSet::ARTIFACT;
    let cards = vec![
        thing(WATCHER, "Watcher", &[], artifact, WATCHES),
        thing(SWORD, "Sword", &[EQUIPMENT], artifact, &[]),
        thing(CURSE, "Curse", &[AURA], TypeSet::ENCHANTMENT, &[]),
        thing(TOOL, "Tool", &[], artifact, TOOLS),
        thing(WELL, "Well", &[], artifact, WELLS),
        card(
            BEAR,
            creature_face("Bear", "{1}{G}", 2, 2),
            KeywordSet::EMPTY,
            &[],
        ),
    ];
    let mut mine = vec![WATCHER, TOOL, WELL];
    // The Sword comes before the Bear, so a sweep that takes them one after
    // the other takes the Sword first.
    mine.extend(worn.iter().filter(|card| **card == SWORD));
    mine.push(BEAR);
    let mut engine = bench_at(revision, 810, cards, [Seat::with(&mine), Seat::with(&[])]);
    let bear = the(&engine, ZoneLocation::Battlefield, BEAR);
    for &index in worn.iter().filter(|card| **card == SWORD) {
        let sword = the(&engine, ZoneLocation::Battlefield, index);
        engine
            .state
            .object_mut(sword)
            .expect("the Sword")
            .attached_to = Some(bear);
    }
    engine.state.refresh_characteristics();
    to_main(&mut engine, me());
    engine
}

#[track_caller]
fn destroy(engine: &mut Bench, index: u32) {
    let tool = the(engine, ZoneLocation::Battlefield, TOOL);
    let doomed = the(engine, ZoneLocation::Battlefield, index);
    activate(engine, me(), tool, DESTROY);
    engine
        .apply(
            me(),
            PlayerAction::ChooseTargets {
                objects: vec![doomed],
                players: vec![],
            },
        )
        .expect("a target");
}

/// The Sword falls off as the Bear dies, and is still what it wore.
#[test]
fn an_equipped_creature_dies_equipped() {
    let after = |revision, worn: &[u32]| {
        let mut engine = board(revision, worn);
        destroy(&mut engine, BEAR);
        settle(&mut engine, me());
        life(&engine, me())
    };
    let now = baylee_core::preset::RULES_REVISION;
    assert_eq!(after(now, &[SWORD]), 21);
    assert_eq!(after(now, &[]), 20, "a Bear that wore nothing");
    // COMPAT(rules_revision 6): below it nothing triggered.
    assert_eq!(after(5, &[SWORD]), 20);
}

/// The Sword goes at the same time, and the Bear still wore it.
#[test]
fn an_equipped_creature_dies_with_its_equipment() {
    let mut engine = board(baylee_core::preset::RULES_REVISION, &[SWORD]);
    let tool = the(&engine, ZoneLocation::Battlefield, TOOL);
    activate(&mut engine, me(), tool, SWEEP);
    settle(&mut engine, me());
    assert!(objects(&engine, ZoneLocation::Battlefield, SWORD).is_empty());
    assert_eq!(life(&engine, me()), 21);
}

/// Resolves the Well's ability and stops with its "when you do" waiting.
fn when_you_do(engine: &mut Bench, index: u32) {
    let well = the(engine, ZoneLocation::Battlefield, WELL);
    activate(engine, me(), well, index);
    walk_until(engine, |e| {
        matches!(e.pending(), Pending::ChooseTargets { .. })
            || (e.state().zones.list(ZoneLocation::Stack).len() == 1
                && e.state()
                    .object(well)
                    .is_some_and(|w| w.counters.get(CounterKind::Charge) > 0)
                && matches!(e.pending(), Pending::Priority { player, .. } if *player == me()))
    });
}

/// The Well leaves with its counter while the trigger waits: "if it has a
/// counter on it" is asked of the Well as it was.
#[test]
fn a_source_that_left_is_asked_as_it_was() {
    let after = |revision| {
        let mut engine = board(revision, &[]);
        when_you_do(&mut engine, 0);
        destroy(&mut engine, WELL);
        settle(&mut engine, me());
        assert!(objects(&engine, ZoneLocation::Battlefield, WELL).is_empty());
        life(&engine, me())
    };
    assert_eq!(after(baylee_core::preset::RULES_REVISION), 21);
    // COMPAT(rules_revision 6): below it the card in the graveyard was asked.
    assert_eq!(after(5), 20);
}

/// "Mana value equal to the number of counters on this" stays true for the
/// target when the source is gone.
#[test]
fn a_target_chosen_by_the_sources_counters_stays_legal() {
    let bears = |revision| {
        let mut engine = board(revision, &[]);
        when_you_do(&mut engine, 1);
        let bear = the(&engine, ZoneLocation::Battlefield, BEAR);
        engine
            .apply(
                me(),
                PlayerAction::ChooseTargets {
                    objects: vec![bear],
                    players: vec![],
                },
            )
            .expect("two counters, mana value 2");
        destroy(&mut engine, WELL);
        settle(&mut engine, me());
        objects(&engine, ZoneLocation::Battlefield, BEAR).len()
    };
    assert_eq!(bears(baylee_core::preset::RULES_REVISION), 0);
    // COMPAT(rules_revision 6): below it the target was no longer legal.
    assert_eq!(bears(5), 1);
}
